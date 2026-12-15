//! Apple's SF Symbols, drawn by the system at the pixels an icon takes.
//!
//! Apple licenses the symbols to apps for the system they run on, so none
//! of their artwork is in the build: the system draws each one while the
//! app runs, into a bitmap of exactly the device pixels the icon takes,
//! and Slint shows those pixels one to one. Qt draws them the same way
//! (`QAppleIconEngine`).
//!
//! A symbol is drawn as a template: black, with its shape in the alpha
//! channel, so the interface gives it the color of the text beside it.

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::cell::{OnceCell, RefCell};

#[cfg(target_os = "macos")]
mod appkit;
#[cfg(target_os = "macos")]
use appkit as system;
#[cfg(target_os = "ios")]
mod uikit;
#[cfg(target_os = "ios")]
use uikit as system;

/// The symbol's point size, as a share of the shorter side of its box. An
/// icon of 16 then holds a symbol of about 13, the size of a Mac's toolbars
/// and sidebars.
const POINT_SIZE_SHARE: f64 = 0.8;

/// How many sizes an image keeps drawn. An icon shows at a few sizes at
/// most, and a window that moves to a screen of another scale doubles them
/// for a moment.
const KEPT_SIZES: usize = 8;

/// A drawn symbol: premultiplied RGBA, the first row at the top.
type Pixels = SharedPixelBuffer<Rgba8Pixel>;

/// An image of the newest of `names` that this system has a symbol for,
/// `size` logical pixels wide and high where the interface gives it no
/// size. Apple adds symbols with each release, so a name newer than the
/// oldest system the app runs on is followed by an older one.
///
/// Nothing is asked of the system here: the image finds its symbol when it
/// is first drawn. Looking up every icon's symbol as a window opens takes
/// tens of milliseconds, most of them for icons the window never shows.
///
/// A renderer asks the image for its pixels at the size it takes, which may
/// be at every frame, so the image keeps what it drew: showing it again
/// costs a reference count. Windows that show the same image share that.
pub(crate) fn image(names: &'static [&'static str], size: u32) -> Image {
    let chosen = OnceCell::new();
    let kept = RefCell::new(Vec::<((u32, u32), Option<Pixels>)>::new());
    Image::from_drawn(size, size, move |width, height| {
        let name = (*chosen.get_or_init(|| newest(names)))?;
        let mut kept = kept.borrow_mut();
        // The size used last is at the end, and the one at the front goes first.
        if let Some(position) = kept.iter().position(|(size, _)| *size == (width, height)) {
            let entry = kept.remove(position);
            kept.push(entry);
        } else {
            if kept.len() == KEPT_SIZES {
                kept.remove(0);
            }
            kept.push(((width, height), draw(name, width, height)));
        }
        kept.last().and_then(|(_, pixels)| pixels.clone())
    })
}

/// The first of `names` that this system has. The last one is taken without
/// asking, as a call the oldest system has needs no check of the system's
/// version: `scripts/check-looks.py` holds the table of symbols to that.
fn newest(names: &'static [&'static str]) -> Option<&'static str> {
    let (oldest, newer) = names.split_last()?;
    let found = newer.iter().copied().find(|name| system::exists(name));
    Some(found.unwrap_or(oldest))
}

/// The symbol in a box of `width` x `height` pixels. Its point size is
/// `POINT_SIZE_SHARE` of the box's shorter side, at regular weight. It sits
/// on the box's center, and is drawn smaller only where it is wider or
/// taller than the box at that point size.
fn draw(name: &str, width: u32, height: u32) -> Option<Pixels> {
    if width == 0 || height == 0 {
        return None;
    }
    let mut pixels = system::draw(name, width, height)?;
    // Only the shape is the system's to decide: whatever color it drew
    // with, the template is black.
    for pixel in pixels.make_mut_slice() {
        (pixel.r, pixel.g, pixel.b) = (0, 0, 0);
    }
    Some(pixels)
}

/// Where a symbol goes in its box, in pixels from the box's corner.
struct Placed {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// A symbol of the size `own` on the center of a box of the size `within`,
/// smaller only where it doesn't fit. `None` for a symbol without a size.
fn centered(own: (f64, f64), within: (f64, f64)) -> Option<Placed> {
    if !(own.0 > 0.0 && own.1 > 0.0) {
        return None;
    }
    let fit = (within.0 / own.0).min(within.1 / own.1).min(1.0);
    let (width, height) = (own.0 * fit, own.1 * fit);
    Some(Placed {
        x: (within.0 - width) / 2.0,
        y: (within.1 - height) / 2.0,
        width,
        height,
    })
}

/// A bitmap of `width` x `height` pixels that `paint` draws into with
/// CoreGraphics: sRGB, premultiplied, one unit a pixel. CoreGraphics has
/// its origin at the bottom left and keeps the top row first in memory,
/// which is the order Slint reads.
fn bitmap(
    width: u32,
    height: u32,
    paint: impl FnOnce(&objc2_core_graphics::CGContext),
) -> Option<Pixels> {
    use objc2_core_graphics::{
        CGBitmapContextCreate, CGColorSpace, CGImageAlphaInfo, kCGColorSpaceSRGB,
    };

    let mut pixels = Pixels::new(width, height);
    // SAFETY: the name is a constant of CoreGraphics.
    let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
    let bytes = pixels.make_mut_bytes();
    debug_assert_eq!(bytes.len(), width as usize * height as usize * 4);
    // SAFETY: `bytes` are `height` rows of `width` pixels of four bytes,
    // which nothing else touches while the context lives. The context is
    // released below, before the pixels leave this function.
    let context = unsafe {
        CGBitmapContextCreate(
            bytes.as_mut_ptr().cast(),
            width as usize,
            height as usize,
            8,
            width as usize * 4,
            Some(&*space),
            // With the default byte order a pixel's bytes are R, G, B, A.
            CGImageAlphaInfo::PremultipliedLast.0,
        )
    }?;
    paint(&context);
    drop(context);
    Some(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_symbol_sits_on_the_center_of_its_box() {
        let placed = centered((20.0, 10.0), (32.0, 32.0)).unwrap();
        assert_eq!(
            (placed.x, placed.y, placed.width, placed.height),
            (6.0, 11.0, 20.0, 10.0)
        );
    }

    #[test]
    fn a_symbol_too_wide_for_its_box_is_drawn_smaller() {
        let placed = centered((40.0, 20.0), (32.0, 32.0)).unwrap();
        assert_eq!(
            (placed.x, placed.y, placed.width, placed.height),
            (0.0, 8.0, 32.0, 16.0)
        );
        assert!(centered((0.0, 20.0), (32.0, 32.0)).is_none());
    }

    /// What `draw` takes for granted about the bitmap: its first row is the
    /// top one, and a pixel's bytes are premultiplied R, G, B, A.
    #[test]
    fn the_bitmap_has_its_top_row_first_as_premultiplied_rgba() {
        use objc2_core_foundation::{CGPoint, CGRect, CGSize};
        use objc2_core_graphics::CGContext;

        let (width, height) = (8u32, 6u32);
        let pixels = bitmap(width, height, |context| {
            // Half-transparent red in the top left quarter. CoreGraphics
            // counts rows from the bottom, so the top half starts at half
            // the height.
            CGContext::set_rgb_fill_color(Some(context), 1.0, 0.0, 0.0, 0.5);
            CGContext::fill_rect(
                Some(context),
                CGRect::new(
                    CGPoint::new(0.0, f64::from(height) / 2.0),
                    CGSize::new(f64::from(width) / 2.0, f64::from(height) / 2.0),
                ),
            );
        })
        .unwrap();
        let pixel = |x: u32, y: u32| {
            let pixel = pixels.as_slice()[(y * width + x) as usize];
            [pixel.r, pixel.g, pixel.b, pixel.a]
        };
        let top_left = pixel(0, 0);
        assert!((127..=128).contains(&top_left[0]), "{top_left:?}");
        assert_eq!(top_left[1..3], [0, 0]);
        assert!((127..=128).contains(&top_left[3]), "{top_left:?}");
        assert_eq!(pixel(width - 1, 0), [0; 4]);
        assert_eq!(pixel(0, height - 1), [0; 4]);
    }

    #[test]
    fn the_system_draws_a_symbol_as_a_black_template() {
        assert!(draw("no.such.symbol", 32, 32).is_none());
        let pixels = draw("folder", 32, 32).unwrap();
        assert!(pixels.as_slice().iter().any(|pixel| pixel.a == 255));
        assert!(
            pixels
                .as_slice()
                .iter()
                .all(|pixel| (pixel.r, pixel.g, pixel.b) == (0, 0, 0))
        );
        // A folder is wider than it is tall, so the box's corner stays clear.
        assert_eq!(pixels.as_slice()[0].a, 0);
    }

    #[test]
    fn the_newest_name_the_system_has_is_chosen() {
        assert_eq!(newest(&["folder", "no.such.symbol"]), Some("folder"));
        assert_eq!(newest(&["no.such.symbol", "folder"]), Some("folder"));
        // The oldest name isn't asked about.
        assert_eq!(newest(&["no.such.symbol"]), Some("no.such.symbol"));
        assert_eq!(newest(&[]), None);
    }

    #[test]
    fn an_image_shows_the_newest_symbol_the_system_has() {
        let drawn = |image: Image| {
            let pixels = image.to_rgba8_premultiplied().unwrap();
            assert_eq!((pixels.width(), pixels.height()), (24, 24));
            pixels
        };
        let folder = drawn(image(&["folder"], 24));
        assert!(folder.as_slice().iter().any(|pixel| pixel.a == 255));
        let after_a_newer_name = drawn(image(&["no.such.symbol", "folder"], 24));
        assert!(after_a_newer_name.as_slice() == folder.as_slice());
        // A symbol the system lacks shows nothing.
        let none = drawn(image(&["no.such.symbol"], 24));
        assert!(none.as_slice().iter().all(|pixel| pixel.a == 0));
        let no_names = drawn(image(&[], 24));
        assert!(no_names.as_slice().iter().all(|pixel| pixel.a == 0));
    }
}
