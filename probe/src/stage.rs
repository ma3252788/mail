//! A window that is never shown: Slint's software renderer draws it into
//! memory, as the app's tests do, and the probe reads the pixels.

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, PlatformError, WindowAdapter, WindowEvent};
use slint::{Color, ComponentHandle, Image, ModelRc, PhysicalSize, Rgb8Pixel, VecModel};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

slint::slint! {
    #[edition = "1.19"]
    // Icons the way the app shows them: a box of a size, the image fitted into
    // it, and the colour of the text around it.
    export component Grid inherits Window {
        in property <[image]> icons;
        in property <length> box-width: 16px;
        in property <length> box-height: 16px;
        in property <length> pitch: 24px;
        in property <length> margin: 4px;
        in property <int> columns: 16;
        in property <color> ink: #000000;
        in property <color> paper: #ffffff;
        background: root.paper;
        for icon[index] in root.icons: Image {
            x: root.margin + mod(index, root.columns) * root.pitch;
            y: root.margin + floor(index / root.columns) * root.pitch;
            width: root.box-width;
            height: root.box-height;
            source: icon;
            colorize: root.ink;
            image-fit: contain;
        }
    }
}

thread_local! {
    /// Whether the next window keeps its buffer between frames, as the app's does.
    static KEEPS_BUFFER: Cell<bool> = const { Cell::new(false) };
    static LATEST: RefCell<Option<Rc<MinimalSoftwareWindow>>> = const { RefCell::new(None) };
}

struct Headless;

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        let kind = if KEEPS_BUFFER.get() {
            RepaintBufferType::ReusedBuffer
        } else {
            RepaintBufferType::NewBuffer
        };
        let window = MinimalSoftwareWindow::new(kind);
        LATEST.with(|latest| *latest.borrow_mut() = Some(window.clone()));
        Ok(window)
    }
}

/// Once, before the first stage.
pub fn install() {
    slint::platform::set_platform(Box::new(Headless)).expect("no platform was set before this one");
}

/// Where the boxes are, in logical pixels.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub box_width: u32,
    pub box_height: u32,
    /// From one box's left edge to the next one's, and the same downwards.
    pub pitch: u32,
    pub margin: u32,
    pub columns: u32,
}

impl Layout {
    pub fn square(side: u32, pitch: u32, margin: u32, columns: u32) -> Self {
        Self { box_width: side, box_height: side, pitch, margin, columns }
    }

    /// The left and top edge of a box.
    pub fn origin(&self, index: usize) -> (u32, u32) {
        let index = index as u32;
        (self.margin + index % self.columns * self.pitch, self.margin + index / self.columns * self.pitch)
    }

    /// The window that holds `count` boxes, in logical pixels.
    fn window(&self, count: usize) -> (u32, u32) {
        let rows = (count as u32).div_ceil(self.columns).max(1);
        (2 * self.margin + self.columns * self.pitch, 2 * self.margin + rows * self.pitch)
    }
}

/// The device pixels an image takes in its box, as the software renderer
/// works them out (`fit` in the core, `draw_image_impl` in the renderer), for
/// an image of `natural` logical pixels that is fitted whole into the box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    /// The size the renderer asks the image's source for.
    pub asked: (u32, u32),
}

pub fn place(layout: &Layout, index: usize, natural: (u32, u32), scale: f32) -> Place {
    let (left, top) = layout.origin(index);
    let (box_width, box_height) = (layout.box_width as f32 * scale, layout.box_height as f32 * scale);
    let (natural_width, natural_height) = (natural.0 as f32, natural.1 as f32);
    let ratio = f32::min(box_width / natural_width, box_height / natural_height);
    let (mut width, mut height) = (natural_width * ratio, natural_height * ratio);
    let (mut x, mut y) = (left as f32 * scale, top as f32 * scale);
    if natural_width > box_width / ratio {
        width = box_width;
    } else if natural_width < box_width / ratio {
        x += (box_width - natural_width * ratio) / 2.0;
    }
    if natural_height > box_height / ratio {
        height = box_height;
    } else if natural_height < box_height / ratio {
        y += (box_height - natural_height * ratio) / 2.0;
    }
    // The renderer rounds the rectangle's edges, each to the nearest pixel.
    let edge = |value: f32| (value + 0.5).floor() as i32;
    Place {
        x: edge(x),
        y: edge(y),
        width: edge(x + width) - edge(x),
        height: edge(y + height) - edge(y),
        asked: ((natural_width * ratio).round() as u32, (natural_height * ratio).round() as u32),
    }
}

/// One frame of the window.
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Rgb8Pixel>,
}

impl Frame {
    pub fn at(&self, x: i32, y: i32) -> [u8; 3] {
        let pixel = self.pixels[y as usize * self.width as usize + x as usize];
        [pixel.r, pixel.g, pixel.b]
    }

    pub fn holds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as u32) < self.width && (y as u32) < self.height
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.pixels.iter().flat_map(|pixel| [pixel.r, pixel.g, pixel.b]).collect()
    }
}

pub struct Stage {
    grid: Grid,
    window: Rc<MinimalSoftwareWindow>,
    size: Cell<(u32, u32)>,
    /// The buffer a window that keeps its buffer draws into again.
    kept: RefCell<Vec<Rgb8Pixel>>,
}

impl Stage {
    /// `keeps_buffer` makes the renderer repaint only what changed since the
    /// frame before, into the same buffer, as it does in the app's window.
    pub fn new(keeps_buffer: bool) -> Self {
        KEEPS_BUFFER.set(keeps_buffer);
        let grid = Grid::new().expect("the grid is made");
        // The window is made when it is first asked for.
        let _ = grid.window();
        let window =
            LATEST.with(|latest| latest.borrow_mut().take()).expect("the grid has a window");
        grid.show().expect("the grid is shown");
        Self { grid, window, size: Cell::new((0, 0)), kept: RefCell::new(Vec::new()) }
    }

    /// `None` for the ink leaves the images their own colours.
    pub fn arrange(
        &self,
        icons: &[Image],
        layout: &Layout,
        scale: f32,
        ink: Option<[u8; 3]>,
        paper: [u8; 3],
    ) {
        self.grid.window().dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: scale });
        let (width, height) = layout.window(icons.len());
        let size = ((width as f32 * scale).ceil() as u32, (height as f32 * scale).ceil() as u32);
        self.grid.window().set_size(PhysicalSize::new(size.0, size.1));
        if self.size.replace(size) != size {
            *self.kept.borrow_mut() = vec![Rgb8Pixel::default(); (size.0 * size.1) as usize];
        }
        self.grid.set_box_width(layout.box_width as f32);
        self.grid.set_box_height(layout.box_height as f32);
        self.grid.set_pitch(layout.pitch as f32);
        self.grid.set_margin(layout.margin as f32);
        self.grid.set_columns(layout.columns as i32);
        self.set_colours(ink, paper);
        self.grid.set_icons(ModelRc::new(VecModel::from(icons.to_vec())));
    }

    pub fn set_colours(&self, ink: Option<[u8; 3]>, paper: [u8; 3]) {
        let ink = match ink {
            Some([red, green, blue]) => Color::from_rgb_u8(red, green, blue),
            None => Color::from_argb_u8(0, 0, 0, 0),
        };
        self.grid.set_ink(ink);
        self.grid.set_paper(Color::from_rgb_u8(paper[0], paper[1], paper[2]));
    }

    /// Draws a frame, whether or not anything changed.
    pub fn draw(&self) -> Frame {
        let (width, height) = self.size.get();
        slint::platform::update_timers_and_animations();
        self.window.request_redraw();
        let mut pixels = self.kept.borrow_mut();
        self.window.draw_if_needed(|renderer| {
            renderer.render(pixels.as_mut_slice(), width as usize);
        });
        Frame { width, height, pixels: pixels.clone() }
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = self.grid.hide();
    }
}
