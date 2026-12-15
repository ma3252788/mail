//! The mechanism without Apple: sources that draw known pixels, and whether
//! the window shows exactly those.

use crate::blend::{self, Difference};
use crate::stage::{self, Frame, Layout, Place, Stage};
use i_slint_core::graphics::{ImageInner, SharedImageBuffer};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::cell::RefCell;
use std::rc::Rc;

/// The icon sizes of the app's design system, in logical pixels.
pub const SIZES: [u32; 5] = [14, 16, 18, 20, 24];
pub const SCALES: [f32; 3] = [1.0, 1.5, 2.0];

const INK: [u8; 3] = [31, 111, 235];
const PAPER: [u8; 3] = [250, 248, 240];

pub struct Report {
    pub failures: u32,
}

impl Report {
    pub fn check(&mut self, passed: bool, what: impl std::fmt::Display) {
        if passed {
            println!("ok    {what}");
        } else {
            self.failures += 1;
            println!("FAIL  {what}");
        }
    }
}

/// Alpha 255 and 0 by turns, along rows and columns. Moved, stretched or
/// smoothed by a single pixel, it is another picture.
fn checkerboard(x: u32, y: u32) -> u8 {
    if (x + y) % 2 == 0 { 255 } else { 0 }
}

/// Every alpha from 0 to 255, in an order that tells every row and column apart.
fn gradient(x: u32, y: u32) -> u8 {
    ((x * 37 + y * 101 + 5) % 256) as u8
}

fn template(width: u32, height: u32, alpha: fn(u32, u32) -> u8) -> SharedPixelBuffer<Rgba8Pixel> {
    let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
    for (index, pixel) in buffer.make_mut_slice().iter_mut().enumerate() {
        let index = index as u32;
        *pixel = Rgba8Pixel { r: 0, g: 0, b: 0, a: alpha(index % width, index / width) };
    }
    buffer
}

/// The gradient in a colour of its own, premultiplied.
fn coloured(width: u32, height: u32) -> SharedPixelBuffer<Rgba8Pixel> {
    let mut buffer = template(width, height, gradient);
    for pixel in buffer.make_mut_slice() {
        let alpha = u16::from(pixel.a);
        let part = |full: u16| (full * alpha / 255) as u8;
        (pixel.r, pixel.g, pixel.b) = (part(200), part(80), part(20));
    }
    buffer
}

type Paint = fn(u32, u32) -> Option<SharedPixelBuffer<Rgba8Pixel>>;

/// An image with a source of ours, and the sizes the renderer asked it for.
struct Fake {
    image: Image,
    natural: (u32, u32),
    asked: Rc<RefCell<Vec<(u32, u32)>>>,
    /// What it shows at a size, or `None` when it shows nothing.
    paint: Paint,
    shows: bool,
}

fn fake(natural: (u32, u32), shows: bool, paint: Paint) -> Fake {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let log = asked.clone();
    let image = Image::from_drawn(natural.0, natural.1, move |width, height| {
        log.borrow_mut().push((width, height));
        paint(width, height)
    });
    Fake { image, natural, asked, paint, shows }
}

impl Fake {
    fn calls(&self) -> usize {
        self.asked.borrow().len()
    }
}

/// The part of the frame that belongs to a box: from its left and top edge to
/// the next box's.
fn cell(layout: &Layout, index: usize, scale: f32) -> [i32; 4] {
    let (left, top) = layout.origin(index);
    let edge = |value: u32| (value as f32 * scale + 0.5).floor() as i32;
    [edge(left), edge(top), edge(left + layout.pitch), edge(top + layout.pitch)]
}

fn compare(frame: &Frame, layout: &Layout, index: usize, fake: &Fake, scale: f32, ink: Option<[u8; 3]>) -> (Place, Difference) {
    let place = stage::place(layout, index, fake.natural, scale);
    let source = if fake.shows { (fake.paint)(place.asked.0, place.asked.1) } else { None };
    let difference =
        blend::compare(frame, &place, cell(layout, index, scale), source.as_ref(), ink, PAPER);
    (place, difference)
}

/// An image's natural size, in logical pixels.
fn size_of(image: &Image) -> (u32, u32) {
    let size = image.size();
    (size.width, size.height)
}

const FULL_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><rect width="16" height="16" fill="#000"/></svg>"##;

pub fn run() -> u32 {
    let mut report = Report { failures: 0 };
    sizes_and_scales(&mut report);
    own_colours(&mut report);
    boxes_that_are_not_square(&mut report);
    asked_without_a_size(&mut report);
    a_window_that_keeps_its_buffer(&mut report);
    sizes_that_are_not_whole_pixels();
    println!();
    println!("mechanism: {} failures", report.failures);
    report.failures
}

/// The app's five icon sizes at three scales: the window has to show each
/// source's pixels untouched, and ask for exactly the box in device pixels.
fn sizes_and_scales(report: &mut Report) {
    println!("== every size at every scale ==");
    let mut calls_per_frame = Vec::new();
    let mut total = Difference::default();
    for &scale in &SCALES {
        for &side in &SIZES {
            // A margin of 3 and a pitch that is odd for some sizes put boxes on
            // odd logical pixels, which are half device pixels at 1.5.
            let layout = Layout::square(side, side + 7, 3, 4);
            let fakes = [
                fake((side, side), true, |width, height| Some(template(width, height, checkerboard))),
                fake((24, 24), true, |width, height| Some(template(width, height, checkerboard))),
                fake((side, side), true, |width, height| Some(template(width, height, gradient))),
                fake((24, 24), true, |width, height| Some(template(width, height, gradient))),
                fake((side, side), false, |_, _| None),
                fake((side, side), false, |width, height| Some(template(width + 1, height, checkerboard))),
                fake((16, 16), true, |width, height| Some(template(width, height, checkerboard))),
            ];
            let svg = Image::load_from_svg_data(FULL_SVG).expect("the SVG is read");
            let mut images: Vec<Image> = fakes.iter().map(|fake| fake.image.clone()).collect();
            images.push(svg.clone());

            let stage = Stage::new(false);
            stage.arrange(&images, &layout, scale, Some(INK), PAPER);
            let frame = stage.draw();
            let after_one: Vec<usize> = fakes.iter().map(Fake::calls).collect();
            let again = stage.draw();
            let after_two: Vec<usize> = fakes.iter().map(Fake::calls).collect();

            let wanted = (side as f32 * scale).round() as u32;
            let mut here = Difference::default();
            let mut asked_right = true;
            for (index, fake) in fakes.iter().enumerate() {
                let (place, difference) = compare(&frame, &layout, index, fake, scale, Some(INK));
                here.add(difference);
                asked_right &= place.asked == (wanted, wanted)
                    && (place.width, place.height) == (wanted as i32, wanted as i32)
                    && fake.asked.borrow().iter().all(|asked| *asked == (wanted, wanted));
                if !difference.none() {
                    println!("      image {index} at {place:?}: {difference:?}");
                }
            }
            // The SVG is a square that fills its box: all of it is ink.
            let place = stage::place(&layout, fakes.len(), (16, 16), scale);
            let filled = template(place.asked.0, place.asked.1, |_, _| 255);
            let svg_difference = blend::compare(
                &frame,
                &place,
                cell(&layout, fakes.len(), scale),
                Some(&filled),
                Some(INK),
                PAPER,
            );
            let same_again = frame.pixels == again.pixels;
            total.add(here);
            report.check(
                here.none() && asked_right && svg_difference.none() && same_again && size_of(&svg) == (16, 16),
                format!(
                    "{side} px at {scale}: asked {wanted}x{wanted}, {} pixels differ, {} spilled, from the exact blend at most {:.2}; SVG {} differ; second frame {}",
                    here.not_as_renderer,
                    here.spilled,
                    here.from_exact,
                    svg_difference.not_as_renderer + svg_difference.spilled,
                    if same_again { "the same" } else { "DIFFERENT" },
                ),
            );
            calls_per_frame.push((after_one, after_two));
        }
    }
    let first: Vec<usize> = calls_per_frame.iter().flat_map(|(one, _)| one.iter().copied()).collect();
    let second: Vec<usize> =
        calls_per_frame.iter().flat_map(|(one, two)| two.iter().zip(one).map(|(two, one)| two - one)).collect();
    println!(
        "      calls to a source in the first frame: {} to {}; in a second frame of the same window: {} to {}",
        first.iter().min().unwrap(),
        first.iter().max().unwrap(),
        second.iter().min().unwrap(),
        second.iter().max().unwrap(),
    );
    report.check(
        first.iter().all(|calls| *calls == 1) && second.iter().all(|calls| *calls == 1),
        "a window that paints all of each frame asks every source once a frame, also one that answers nothing or the wrong size",
    );
    println!(
        "      over all sizes and scales: largest difference from the renderer's own steps {}, from the exact blend {:.2}",
        total.from_renderer, total.from_exact
    );
}

/// Without a colour to take, the image shows its own.
fn own_colours(report: &mut Report) {
    println!("== an image in its own colours ==");
    for &scale in &SCALES {
        let layout = Layout::square(16, 23, 3, 4);
        let fakes = [fake((16, 16), true, |width, height| Some(coloured(width, height)))];
        let stage = Stage::new(false);
        stage.arrange(&[fakes[0].image.clone()], &layout, scale, None, PAPER);
        let frame = stage.draw();
        let (place, difference) = compare(&frame, &layout, 0, &fakes[0], scale, None);
        report.check(
            difference.none(),
            format!(
                "16 px at {scale}, asked {:?}: {} pixels differ, from the exact blend at most {:.2}",
                place.asked, difference.not_as_renderer, difference.from_exact
            ),
        );
    }
}

/// The app fits an icon into its box whole. In a box that is not square the
/// source is asked for the fitted square, not for the box.
fn boxes_that_are_not_square(report: &mut Report) {
    println!("== boxes that are not square ==");
    for (box_width, box_height) in [(24, 16), (16, 24)] {
        for &scale in &SCALES {
            let layout = Layout { box_width, box_height, pitch: 31, margin: 3, columns: 4 };
            let fakes = [
                fake((16, 16), true, |width, height| Some(template(width, height, checkerboard))),
                fake((24, 24), true, |width, height| Some(template(width, height, gradient))),
            ];
            let images: Vec<Image> = fakes.iter().map(|fake| fake.image.clone()).collect();
            let stage = Stage::new(false);
            stage.arrange(&images, &layout, scale, Some(INK), PAPER);
            let frame = stage.draw();
            let wanted = (16.0 * scale).round() as u32;
            let mut passed = true;
            let mut places = Vec::new();
            for (index, fake) in fakes.iter().enumerate() {
                let (place, difference) = compare(&frame, &layout, index, fake, scale, Some(INK));
                passed &= difference.none()
                    && fake.asked.borrow().iter().all(|asked| *asked == (wanted, wanted))
                    && fake.calls() == 1;
                places.push(format!("{}x{} at {},{}", place.width, place.height, place.x, place.y));
            }
            report.check(
                passed,
                format!("a box of {box_width}x{box_height} at {scale}: asked {wanted}x{wanted}, shown {}", places.join(" and ")),
            );
        }
    }
}

/// Asked for its pixels without a size, an image gives its natural size.
fn asked_without_a_size(report: &mut Report) {
    println!("== asked without a size ==");
    let one = fake((20, 12), true, |width, height| Some(template(width, height, gradient)));
    let pixels = one.image.to_rgba8_premultiplied();
    let right = pixels.as_ref().is_some_and(|pixels| {
        (pixels.width(), pixels.height()) == (20, 12)
            && pixels.as_slice() == template(20, 12, gradient).as_slice()
    });
    report.check(
        right && *one.asked.borrow() == [(20, 12)] && size_of(&one.image) == (20, 12),
        format!("an image of 20x12 is asked for {:?} and gives its pixels", one.asked.borrow()),
    );

    let inner: &ImageInner = (&one.image).into();
    let nothing = fake((20, 12), false, |_, _| None);
    let nothing_inner: &ImageInner = (&nothing.image).into();
    let empty = match nothing_inner.render_to_buffer(Some([7, 5].into())) {
        Some(SharedImageBuffer::RGBA8Premultiplied(buffer)) => {
            (buffer.width(), buffer.height()) == (7, 5) && buffer.as_slice().iter().all(|pixel| pixel.a == 0)
        }
        _ => false,
    };
    report.check(empty, "a source that answers nothing gives a transparent buffer of the asked size");
    let none_asked = match inner.render_to_buffer(Some([0, 9].into())) {
        Some(buffer) => buffer.width() == 0 && one.calls() == 1,
        None => false,
    };
    report.check(none_asked, "a size without pixels is answered without asking the source");

    let copy = one.image.clone();
    let other = fake((20, 12), true, |width, height| Some(template(width, height, gradient)));
    report.check(
        copy == one.image && other.image != one.image,
        "a copy of an image is the same image, and another source is another image",
    );
}

/// The app's window keeps its buffer, and the renderer repaints what changed.
fn a_window_that_keeps_its_buffer(report: &mut Report) {
    println!("== a window that keeps its buffer between frames ==");
    let layout = Layout::square(16, 23, 3, 4);
    let fakes: Vec<Fake> = (0..8)
        .map(|_| fake((16, 16), true, |width, height| Some(template(width, height, checkerboard))))
        .collect();
    let images: Vec<Image> = fakes.iter().map(|fake| fake.image.clone()).collect();
    let stage = Stage::new(true);
    stage.arrange(&images, &layout, 2.0, Some(INK), PAPER);
    let calls = |fakes: &[Fake]| fakes.iter().map(Fake::calls).sum::<usize>();

    let first = stage.draw();
    let after_first = calls(&fakes);
    let second = stage.draw();
    let after_second = calls(&fakes);
    stage.set_colours(Some([200, 30, 30]), PAPER);
    let third = stage.draw();
    let after_third = calls(&fakes);
    println!(
        "      8 images: first frame {} calls, a frame with nothing changed {}, a frame after their colour changed {}",
        after_first,
        after_second - after_first,
        after_third - after_second
    );
    let mut differences = Difference::default();
    for (index, fake) in fakes.iter().enumerate() {
        let place = stage::place(&layout, index, fake.natural, 2.0);
        let source = (fake.paint)(place.asked.0, place.asked.1);
        differences.add(blend::compare(&third, &place, cell(&layout, index, 2.0), source.as_ref(), Some([200, 30, 30]), PAPER));
    }
    report.check(
        after_first == 8 && first.pixels == second.pixels && differences.none(),
        format!(
            "the first frame asks each image once, an unchanged frame shows the same, and the new colour is drawn right ({} pixels differ)",
            differences.not_as_renderer + differences.spilled
        ),
    );
}

/// Not a test: at a scale where a box is not a whole number of device pixels
/// the renderer rounds the box's edges, and what it asks the source for can
/// be a pixel more or less than where it draws. Apple's screens have whole
/// scales, so this is for the record.
fn sizes_that_are_not_whole_pixels() {
    println!("== for the record: boxes that are not whole device pixels ==");
    let cases: [(f32, &[u32]); 3] =
        [(1.25, &[14, 16, 18, 20, 24]), (1.75, &[14, 16, 18, 20, 24]), (1.5, &[15, 17, 19])];
    for (scale, sides) in cases {
        for &side in sides {
            let layout = Layout::square(side, side + 7, 3, 4);
            let fakes: Vec<Fake> = (0..8)
                .map(|_| fake((side, side), true, |width, height| Some(template(width, height, checkerboard))))
                .collect();
            let images: Vec<Image> = fakes.iter().map(|fake| fake.image.clone()).collect();
            let stage = Stage::new(false);
            stage.arrange(&images, &layout, scale, Some(INK), PAPER);
            let frame = stage.draw();
            let mut exact = 0;
            let mut notes = Vec::new();
            for (index, fake) in fakes.iter().enumerate() {
                let (place, difference) = compare(&frame, &layout, index, fake, scale, Some(INK));
                if difference.none() {
                    exact += 1;
                }
                let asked = fake.asked.borrow().first().copied().unwrap_or_default();
                let note = format!("asked {}x{} for {}x{}", asked.0, asked.1, place.width, place.height);
                if !notes.contains(&note) {
                    notes.push(note);
                }
            }
            println!(
                "      {side} px at {scale} ({} device pixels): {exact} of 8 boxes show the source pixel for pixel; {}",
                side as f32 * scale,
                notes.join(", ")
            );
        }
    }
}
