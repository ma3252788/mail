//! Apple's SF Symbols, drawn by the system at the pixels an icon takes.
//!
//! Apple's licence does not let an app carry the symbols' artwork, so nothing of
//! them is in the build: the system draws each one when the app runs, into a
//! bitmap of exactly the device pixels the icon occupies, as Qt's
//! `QAppleIconEngine` does. Slint then shows those pixels one to one.
//!
//! A symbol is drawn as a template: black, with the shape in the alpha channel,
//! so `colorize` gives it the colour of the text around it.

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::cell::RefCell;

/// The symbol's point size, as a share of the shorter side of its box. An
/// icon of 16 then holds a symbol of about 13, the size of a Mac's toolbars
/// and sidebars.
const POINT_SIZE_SHARE: f64 = 0.8;

/// How many sizes an image keeps drawn. An icon is shown at a few sizes at
/// most, and a window that moves to a screen of another scale doubles them
/// for a moment.
const KEPT_SIZES: usize = 8;

/// Whether this system has a symbol of that name. Apple adds symbols with
/// each release, so an older system lacks the newer names.
pub fn exists(name: &str) -> bool {
    system::exists(name)
}

/// The symbol as premultiplied RGBA of exactly `width` x `height` pixels, the
/// first row at the top: black, with the shape in the alpha channel.
///
/// Its point size is 0.8 of the box's shorter side, in pixels, at regular
/// weight. It sits on the box's centre, and is drawn smaller only when it is
/// wider or taller than the box at that point size.
pub fn draw(name: &str, width: u32, height: u32) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
    let mut buffer = draw_as_the_system_does(name, width, height)?;
    // Only the shape is the system's to decide. Whatever colour it used, the
    // template is black.
    for pixel in buffer.make_mut_slice() {
        (pixel.r, pixel.g, pixel.b) = (0, 0, 0);
    }
    Some(buffer)
}

/// What [`draw`] gets from the system, before it makes the template black.
pub fn draw_as_the_system_does(
    name: &str,
    width: u32,
    height: u32,
) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
    if width == 0 || height == 0 {
        return None;
    }
    system::draw(name, width, height)
}

/// Where [`draw`] puts a symbol in a box of `width` x `height` pixels.
pub fn placement(name: &str, width: u32, height: u32) -> Option<Placement> {
    if width == 0 || height == 0 {
        return None;
    }
    system::placement(name, width, height)
}

/// An image of the symbol for Slint, `size` logical pixels wide and high, or
/// `None` when this system has no symbol of that name.
///
/// The renderer asks for the symbol at the pixels it takes, which may be at
/// every frame, so the image keeps what it drew: showing it again costs a
/// reference count.
pub fn image(name: &str, size: u32) -> Option<Image> {
    if !exists(name) {
        return None;
    }
    let name = name.to_owned();
    let kept = RefCell::new(Vec::<(Size, Option<SharedPixelBuffer<Rgba8Pixel>>)>::new());
    Some(Image::from_drawn(size, size, move |width, height| {
        let mut kept = kept.borrow_mut();
        // The size used last is at the end, and the one at the front goes first.
        if let Some(position) = kept.iter().position(|(size, _)| *size == (width, height)) {
            let entry = kept.remove(position);
            kept.push(entry);
        } else {
            if kept.len() == KEPT_SIZES {
                kept.remove(0);
            }
            kept.push(((width, height), draw(&name, width, height)));
        }
        kept.last().and_then(|(_, buffer)| buffer.clone())
    }))
}

type Size = (u32, u32);

/// A symbol in its box, in pixels. The origin is the box's top left corner.
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    /// The point size the symbol was asked for.
    pub point_size: f64,
    /// The symbol's own size at that point size.
    pub own_width: f64,
    pub own_height: f64,
    /// Where it is drawn: `own` again, or smaller when that does not fit.
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Placement {
    /// A symbol of `own_width` x `own_height` at `point_size`, on the centre of
    /// a box of `width` x `height`.
    fn centred(point_size: f64, own_width: f64, own_height: f64, width: f64, height: f64) -> Option<Self> {
        if !(own_width > 0.0 && own_height > 0.0) {
            return None;
        }
        let fit = (width / own_width).min(height / own_height).min(1.0);
        let (drawn_width, drawn_height) = (own_width * fit, own_height * fit);
        Some(Self {
            point_size,
            own_width,
            own_height,
            x: (width - drawn_width) / 2.0,
            y: (height - drawn_height) / 2.0,
            width: drawn_width,
            height: drawn_height,
        })
    }

    /// Whether the symbol was too wide or tall for its box.
    pub fn shrunk(&self) -> bool {
        self.width < self.own_width || self.height < self.own_height
    }
}

/// A bitmap of `width` x `height` pixels that CoreGraphics draws into: sRGB,
/// premultiplied, one unit a pixel. CoreGraphics has its origin at the bottom
/// left and keeps the top row first in memory, which is the order Slint reads.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn bitmap(
    width: u32,
    height: u32,
    paint: impl FnOnce(&objc2_core_graphics::CGContext),
) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
    use objc2_core_graphics::{CGBitmapContextCreate, CGColorSpace, CGImageAlphaInfo, kCGColorSpaceSRGB};

    let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
    // SAFETY: the name is a constant of CoreGraphics.
    let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
    let bytes = buffer.make_mut_bytes();
    debug_assert_eq!(bytes.len(), width as usize * height as usize * 4);
    // SAFETY: `bytes` are `height` rows of `width` pixels of four bytes, which
    // nothing else touches while the context lives. The context is released
    // below, before the buffer leaves this function.
    let context = unsafe {
        CGBitmapContextCreate(
            bytes.as_mut_ptr().cast(),
            width as usize,
            height as usize,
            8,
            width as usize * 4,
            Some(&*space),
            // With the default byte order the bytes of a pixel are R, G, B, A.
            CGImageAlphaInfo::PremultipliedLast.0,
        )
    }?;
    paint(&*context);
    drop(context);
    Some(buffer)
}

#[cfg(target_os = "macos")]
mod system {
    use super::{POINT_SIZE_SHARE, Placement, bitmap};
    use objc2::rc::{Retained, autoreleasepool};
    use objc2_app_kit::{
        NSCompositingOperation, NSFontWeightRegular, NSGraphicsContext, NSImage,
        NSImageSymbolConfiguration, NSImageSymbolScale,
    };
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
    use slint::{Rgba8Pixel, SharedPixelBuffer};

    pub fn exists(name: &str) -> bool {
        autoreleasepool(|_| symbol(name).is_some())
    }

    fn symbol(name: &str) -> Option<Retained<NSImage>> {
        NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None)
    }

    /// The symbol at a point size, with where it goes in the box.
    fn placed(name: &str, width: u32, height: u32) -> Option<(Retained<NSImage>, Placement)> {
        let (width, height) = (f64::from(width), f64::from(height));
        let point_size = POINT_SIZE_SHARE * width.min(height);
        // SAFETY: the weight is a constant of AppKit.
        let regular = unsafe { NSFontWeightRegular };
        let configuration = NSImageSymbolConfiguration::configurationWithPointSize_weight_scale(
            point_size,
            regular,
            NSImageSymbolScale::Medium,
        );
        let image = symbol(name)?.imageWithSymbolConfiguration(&configuration)?;
        let own = image.size();
        let placement = Placement::centred(point_size, own.width, own.height, width, height)?;
        Some((image, placement))
    }

    pub fn placement(name: &str, width: u32, height: u32) -> Option<Placement> {
        autoreleasepool(|_| placed(name, width, height).map(|(_, placement)| placement))
    }

    pub fn draw(name: &str, width: u32, height: u32) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
        autoreleasepool(|_| {
            let (image, placement) = placed(name, width, height)?;
            bitmap(width, height, |context| {
                // AppKit's origin is at the bottom left as CoreGraphics' is, and
                // the symbol is centred, so `y` is the same from either edge.
                let rect = NSRect::new(
                    NSPoint::new(placement.x, placement.y),
                    NSSize::new(placement.width, placement.height),
                );
                let graphics = NSGraphicsContext::graphicsContextWithCGContext_flipped(context, false);
                NSGraphicsContext::saveGraphicsState_class();
                NSGraphicsContext::setCurrentContext(Some(&graphics));
                image.drawInRect_fromRect_operation_fraction(
                    rect,
                    NSRect::ZERO,
                    NSCompositingOperation::SourceOver,
                    1.0,
                );
                graphics.flushGraphics();
                NSGraphicsContext::restoreGraphicsState_class();
            })
        })
    }
}

#[cfg(target_os = "ios")]
mod system {
    use super::{POINT_SIZE_SHARE, Placement, bitmap};
    use objc2::rc::{Retained, autoreleasepool};
    use objc2_core_foundation::{CGPoint, CGRect, CGSize};
    use objc2_core_graphics::CGContext;
    use objc2_foundation::NSString;
    use objc2_ui_kit::{
        UIGraphicsPopContext, UIGraphicsPushContext, UIImage, UIImageConfiguration,
        UIImageSymbolConfiguration, UIImageSymbolScale, UIImageSymbolWeight,
    };
    use slint::{Rgba8Pixel, SharedPixelBuffer};

    pub fn exists(name: &str) -> bool {
        autoreleasepool(|_| UIImage::systemImageNamed(&NSString::from_str(name)).is_some())
    }

    /// The symbol at a point size, with where it goes in the box.
    fn placed(name: &str, width: u32, height: u32) -> Option<(Retained<UIImage>, Placement)> {
        let (width, height) = (f64::from(width), f64::from(height));
        let point_size = POINT_SIZE_SHARE * width.min(height);
        let configuration = UIImageSymbolConfiguration::configurationWithPointSize_weight_scale(
            point_size,
            UIImageSymbolWeight::Regular,
            UIImageSymbolScale::Medium,
        );
        let configuration: &UIImageConfiguration = &configuration;
        let image = UIImage::systemImageNamed_withConfiguration(
            &NSString::from_str(name),
            Some(configuration),
        )?;
        // SAFETY: nothing else has this image, which was made just above.
        let own = unsafe { image.size() };
        let placement = Placement::centred(point_size, own.width, own.height, width, height)?;
        Some((image, placement))
    }

    pub fn placement(name: &str, width: u32, height: u32) -> Option<Placement> {
        autoreleasepool(|_| placed(name, width, height).map(|(_, placement)| placement))
    }

    pub fn draw(name: &str, width: u32, height: u32) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
        autoreleasepool(|_| {
            let (image, placement) = placed(name, width, height)?;
            bitmap(width, height, |context| {
                // UIKit draws with the origin at the top left, so the bitmap's
                // rows are turned over for it.
                CGContext::translate_ctm(Some(context), 0.0, f64::from(height));
                CGContext::scale_ctm(Some(context), 1.0, -1.0);
                let rect = CGRect::new(
                    CGPoint::new(placement.x, placement.y),
                    CGSize::new(placement.width, placement.height),
                );
                // SAFETY: the context is pushed and popped on this thread, around
                // one drawing call.
                unsafe { UIGraphicsPushContext(context) };
                image.drawInRect(rect);
                // SAFETY: as above.
                unsafe { UIGraphicsPopContext() };
            })
        })
    }
}

/// Other systems have no SF Symbols, and a look that asks for them shows its
/// own icons there.
#[cfg(not(any(target_os = "macos", target_os = "ios")))]
mod system {
    use super::Placement;
    use slint::{Rgba8Pixel, SharedPixelBuffer};

    pub fn exists(_name: &str) -> bool {
        false
    }

    pub fn placement(_name: &str, _width: u32, _height: u32) -> Option<Placement> {
        None
    }

    pub fn draw(_name: &str, _width: u32, _height: u32) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
        None
    }
}

/// Checks what [`draw`] takes for granted about the bitmap: that its first row
/// is the top one, and that a pixel's bytes are premultiplied R, G, B, A. It
/// paints half-transparent red into the top left quarter and reads it back.
#[cfg(target_os = "macos")]
pub fn check_bitmap() -> Result<String, String> {
    use objc2_core_foundation::{CGPoint, CGRect, CGSize};
    use objc2_core_graphics::CGContext;

    let (width, height) = (8u32, 6u32);
    let buffer = bitmap(width, height, |context| {
        CGContext::set_rgb_fill_color(Some(context), 1.0, 0.0, 0.0, 0.5);
        // CoreGraphics counts rows from the bottom: the top half starts at half the height.
        CGContext::fill_rect(
            Some(context),
            CGRect::new(
                CGPoint::new(0.0, f64::from(height) / 2.0),
                CGSize::new(f64::from(width) / 2.0, f64::from(height) / 2.0),
            ),
        );
    })
    .ok_or("no bitmap")?;
    let pixel = |x: u32, y: u32| {
        let pixel = buffer.as_slice()[(y * width + x) as usize];
        [pixel.r, pixel.g, pixel.b, pixel.a]
    };
    let (top_left, top_right, bottom_left) = (pixel(0, 0), pixel(width - 1, 0), pixel(0, height - 1));
    let found = format!("top left {top_left:?}, top right {top_right:?}, bottom left {bottom_left:?}");
    let half = |value: u8| (127..=128).contains(&value);
    if half(top_left[0]) && top_left[1] == 0 && top_left[2] == 0 && half(top_left[3])
        && top_right == [0; 4]
        && bottom_left == [0; 4]
    {
        Ok(found)
    } else {
        Err(found)
    }
}
