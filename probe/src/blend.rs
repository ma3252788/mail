//! What a pixel of an image becomes in the window, to compare a frame with.

use crate::stage::{Frame, Place};
use slint::{Rgba8Pixel, SharedPixelBuffer};

/// A template pixel of alpha `alpha`, coloured `ink`, over `paper`, with the
/// software renderer's own integer steps (`blend_coverage`, `premultiply` and
/// `blend` in its draw_functions.rs): each product is cut, not rounded.
pub fn as_renderer(ink: [u8; 3], paper: [u8; 3], alpha: u8) -> [u8; 3] {
    match alpha {
        0 => paper,
        255 => ink,
        alpha => {
            let (alpha, rest) = (u16::from(alpha), 255 - u16::from(alpha));
            std::array::from_fn(|channel| {
                (u16::from(paper[channel]) * rest / 255) as u8
                    + (u16::from(ink[channel]) * alpha / 255) as u8
            })
        }
    }
}

/// The same pixel blended without cutting anything.
pub fn exact(ink: [u8; 3], paper: [u8; 3], alpha: u8) -> [f64; 3] {
    let share = f64::from(alpha) / 255.0;
    std::array::from_fn(|channel| {
        f64::from(ink[channel]) * share + f64::from(paper[channel]) * (1.0 - share)
    })
}

/// A premultiplied pixel shown in its own colours over `paper`, with the
/// renderer's steps (`blend_premultiplied`).
pub fn own_colours(pixel: Rgba8Pixel, paper: [u8; 3]) -> [u8; 3] {
    match pixel.a {
        0 => paper,
        255 => [pixel.r, pixel.g, pixel.b],
        alpha => {
            let rest = 255 - u16::from(alpha);
            let own = [pixel.r, pixel.g, pixel.b];
            std::array::from_fn(|channel| (u16::from(paper[channel]) * rest / 255) as u8 + own[channel])
        }
    }
}

/// How a frame differs from an image's own pixels where the image is.
#[derive(Clone, Copy, Debug, Default)]
pub struct Difference {
    /// Pixels inside the image's place that are not what the renderer's steps give.
    pub not_as_renderer: u32,
    /// The largest difference of a channel from the renderer's steps.
    pub from_renderer: u8,
    /// The largest difference of a channel from the blend without cutting.
    pub from_exact: f64,
    /// Pixels of the box's cell outside the image's place that are not paper.
    pub spilled: u32,
    /// The place has another size than the image's pixels, so they cannot be
    /// one to one.
    pub resized: bool,
}

impl Difference {
    pub fn none(&self) -> bool {
        self.not_as_renderer == 0 && self.spilled == 0 && !self.resized
    }

    pub fn add(&mut self, other: Difference) {
        self.not_as_renderer += other.not_as_renderer;
        self.from_renderer = self.from_renderer.max(other.from_renderer);
        self.from_exact = self.from_exact.max(other.from_exact);
        self.spilled += other.spilled;
        self.resized |= other.resized;
    }
}

/// Compares the frame with `source` at `place`. `cell` is the part of the
/// frame that belongs to the box, as left, top, right and bottom: outside the
/// place it has to be paper. `ink` is the colour the image is given, or
/// `None` when it is shown in its own.
pub fn compare(
    frame: &Frame,
    place: &Place,
    cell: [i32; 4],
    source: Option<&SharedPixelBuffer<Rgba8Pixel>>,
    ink: Option<[u8; 3]>,
    paper: [u8; 3],
) -> Difference {
    let mut difference = Difference::default();
    let inside = |x: i32, y: i32| {
        x >= place.x && x < place.x + place.width && y >= place.y && y < place.y + place.height
    };
    if let Some(source) = source {
        difference.resized =
            source.width() as i32 != place.width || source.height() as i32 != place.height;
    }
    for y in cell[1]..cell[3] {
        for x in cell[0]..cell[2] {
            if !frame.holds(x, y) {
                continue;
            }
            let shown = frame.at(x, y);
            let source = source.filter(|_| inside(x, y) && !difference.resized);
            let Some(source) = source else {
                if shown != paper {
                    difference.spilled += 1;
                }
                continue;
            };
            let (column, row) = ((x - place.x) as u32, (y - place.y) as u32);
            let pixel = source.as_slice()[(row * source.width() + column) as usize];
            let (wanted, ideal) = match ink {
                Some(ink) => (as_renderer(ink, paper, pixel.a), exact(ink, paper, pixel.a)),
                None => {
                    let wanted = own_colours(pixel, paper);
                    let share = 1.0 - f64::from(pixel.a) / 255.0;
                    let own = [pixel.r, pixel.g, pixel.b];
                    (wanted, std::array::from_fn(|channel| f64::from(own[channel]) + f64::from(paper[channel]) * share))
                }
            };
            if shown != wanted {
                difference.not_as_renderer += 1;
            }
            for channel in 0..3 {
                difference.from_renderer =
                    difference.from_renderer.max(shown[channel].abs_diff(wanted[channel]));
                difference.from_exact =
                    difference.from_exact.max((f64::from(shown[channel]) - ideal[channel]).abs());
            }
        }
    }
    difference
}
