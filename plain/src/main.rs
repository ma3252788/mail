//! Slint without the core's `drawn-images` feature, as the app builds it
//! today: it has to compile, and an SVG has to come out as it did.
//!
//! The workflow builds this twice with the app's release profile, once from
//! the patched core and once from the core as it was, and compares the two
//! programs byte for byte.

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, PlatformError, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, Image, PhysicalSize, Rgb8Pixel};
use std::rc::Rc;

slint::slint! {
    #[edition = "1.19"]
    export component Shown inherits Window {
        in property <image> picture;
        background: #ffffff;
        Image {
            x: 3px;
            y: 5px;
            width: 16px;
            height: 16px;
            source: root.picture;
            colorize: #1f6feb;
            image-fit: contain;
        }
    }
}

struct Headless(Rc<MinimalSoftwareWindow>);

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.0.clone())
    }
}

/// A triangle, so that a picture turned over or moved is another picture.
const SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><path d="M1 1h14L1 15z"/></svg>"#;

fn main() {
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Headless(window.clone()))).expect("the first platform");
    let shown = Shown::new().expect("the component");
    shown.set_picture(Image::load_from_svg_data(SVG).expect("the SVG"));
    shown.show().expect("shown");
    let mut failed = false;
    for scale in [1.0f32, 1.5, 2.0] {
        shown
            .window()
            .dispatch_event(WindowEvent::ScaleFactorChanged {
                scale_factor: scale,
            });
        let (width, height) = ((24.0 * scale) as u32, (26.0 * scale) as u32);
        shown.window().set_size(PhysicalSize::new(width, height));
        let mut pixels = vec![Rgb8Pixel::default(); (width * height) as usize];
        slint::platform::update_timers_and_animations();
        window.request_redraw();
        window.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, width as usize);
        });
        // FNV-1a over the frame: one number to compare two builds by.
        let mut hash = 0xcbf29ce484222325u64;
        for pixel in &pixels {
            for byte in [pixel.r, pixel.g, pixel.b] {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
        }
        let at =
            |x: f32, y: f32| pixels[((y * scale) as u32 * width + (x * scale) as u32) as usize];
        // Inside the triangle near its top left corner, and outside it at the bottom right.
        let (ink, paper) = (at(3.0 + 3.0, 5.0 + 3.0), at(3.0 + 13.0, 5.0 + 13.0));
        let right =
            ink == Rgb8Pixel::new(0x1f, 0x6f, 0xeb) && paper == Rgb8Pixel::new(255, 255, 255);
        failed |= !right;
        println!(
            "an SVG at scale {scale}: frame {width}x{height}, hash {hash:016x}, ink {ink:?}, paper {paper:?}: {}",
            if right { "ok" } else { "FAIL" }
        );
    }
    if failed {
        std::process::exit(1);
    }
}
