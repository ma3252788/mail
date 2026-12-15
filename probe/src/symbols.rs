//! The real thing, on a Mac: every role's symbol drawn by the system and
//! shown by Slint, with what it costs.
//!
//! Pictures of symbols go to the private folder only, which the workflow seals
//! before anything leaves the runner. What is printed are names and numbers.

use crate::blend::{self, Difference};
use crate::mechanism::{Report, SCALES, SIZES};
use crate::stage::{self, Frame, Layout, Stage};
use crate::system_symbols;
use i_slint_core::graphics::{ImageInner, SharedImageBuffer};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

/// A row of the table: an icon the UI asks for by role, and its symbol.
pub(crate) struct Role {
    pub(crate) role: String,
    pub(crate) name: String,
}

pub(crate) fn roles(table: &Path) -> Vec<Role> {
    let text = std::fs::read_to_string(table).expect("the table of roles is read");
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields.len(), 4, "role, weight, source role, symbol: {line}");
            Role { role: fields[0].to_owned(), name: fields[3].to_owned() }
        })
        .collect()
}

/// What the renderer gets from an image at a size.
fn pixels(image: &Image, side: u32) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
    let inner: &ImageInner = image.into();
    match inner.render_to_buffer(Some([side, side].into())) {
        Some(SharedImageBuffer::RGBA8Premultiplied(buffer)) => Some(buffer),
        _ => None,
    }
}

/// Resident memory and the footprint Activity Monitor shows, in bytes.
fn memory() -> (u64, u64) {
    #[repr(C)]
    #[derive(Default)]
    struct RusageInfoV0 {
        uuid: [u8; 16],
        user_time: u64,
        system_time: u64,
        pkg_idle_wkups: u64,
        interrupt_wkups: u64,
        pageins: u64,
        wired_size: u64,
        resident_size: u64,
        phys_footprint: u64,
        proc_start_abstime: u64,
        proc_exit_abstime: u64,
    }
    unsafe extern "C" {
        fn proc_pid_rusage(pid: i32, flavor: i32, buffer: *mut RusageInfoV0) -> i32;
    }
    let mut info = RusageInfoV0::default();
    // SAFETY: flavour 0 fills a `rusage_info_v0`, which is the structure above.
    let status = unsafe { proc_pid_rusage(std::process::id() as i32, 0, &mut info) };
    if status != 0 {
        return (0, 0);
    }
    (info.resident_size, info.phys_footprint)
}

/// Resident memory as `ps` has it, in bytes, to check [`memory`] against.
fn memory_by_ps() -> u64 {
    let output = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output();
    output
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|text| text.trim().parse::<u64>().ok())
        .map_or(0, |kibibytes| kibibytes * 1024)
}

struct Memory {
    marks: Vec<(String, u64, u64)>,
}

impl Memory {
    fn mark(&mut self, what: &str) {
        let (resident, footprint) = memory();
        let mebibytes = |bytes: u64| bytes as f64 / 1048576.0;
        let (first_resident, first_footprint) =
            self.marks.first().map_or((resident, footprint), |(_, resident, footprint)| (*resident, *footprint));
        println!(
            "memory {what}: resident {:.2} MiB ({:+.2}), footprint {:.2} MiB ({:+.2})",
            mebibytes(resident),
            mebibytes(resident) - mebibytes(first_resident),
            mebibytes(footprint),
            mebibytes(footprint) - mebibytes(first_footprint),
        );
        self.marks.push((what.to_owned(), resident, footprint));
    }
}

/// Median, smallest and largest.
pub(crate) fn spread(values: &[f64]) -> (f64, f64, f64) {
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    if sorted.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    (sorted[sorted.len() / 2], sorted[0], sorted[sorted.len() - 1])
}

/// Where a buffer has ink: left, top, right and bottom margins in pixels, or
/// `None` when it has none.
fn margins(buffer: &SharedPixelBuffer<Rgba8Pixel>) -> Option<[u32; 4]> {
    let (width, height) = (buffer.width(), buffer.height());
    let (mut left, mut top, mut right, mut bottom) = (width, height, 0, 0);
    for (index, pixel) in buffer.as_slice().iter().enumerate() {
        if pixel.a != 0 {
            let (x, y) = (index as u32 % width, index as u32 / width);
            (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x), bottom.max(y));
        }
    }
    (left <= right).then(|| [left, top, width - 1 - right, height - 1 - bottom])
}

/// The row that the ink's weight rests on, as a share of the height from the top.
fn weight_row(buffer: &SharedPixelBuffer<Rgba8Pixel>) -> f64 {
    let width = buffer.width();
    let (mut sum, mut weight) = (0.0, 0.0);
    for (index, pixel) in buffer.as_slice().iter().enumerate() {
        let row = (index as u32 / width) as f64 + 0.5;
        sum += row * f64::from(pixel.a);
        weight += f64::from(pixel.a);
    }
    if weight == 0.0 { 0.5 } else { sum / weight / f64::from(buffer.height()) }
}

/// Runs `work` while AppKit's drawing appearance is the dark one.
fn in_the_dark(work: impl Fn() + 'static) -> bool {
    use objc2_app_kit::{NSAppearance, NSAppearanceNameDarkAqua};
    // SAFETY: the name is a constant of AppKit.
    let Some(dark) = NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua }) else {
        return false;
    };
    let block = block2::RcBlock::new(work);
    dark.performAsCurrentDrawingAppearance(&block);
    true
}

fn write_png(path: &Path, frame: &Frame) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).expect("the sheet's file is made"));
    let mut encoder = png::Encoder::new(file, frame.width, frame.height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("the sheet's header is written");
    writer.write_image_data(&frame.bytes()).expect("the sheet is written");
}

/// Shows every role's symbol in boxes of `side` at `scale`, twice, and
/// compares the frame with the symbols' own pixels at that size.
fn through_slint(
    report: &mut Report,
    roles: &[Role],
    images: &BTreeMap<String, Image>,
    shown: &[Image],
    side: u32,
    scale: f32,
) -> Difference {
    let ink = [0u8, 0, 0];
    let paper = [255u8, 255, 255];
    let layout = Layout::square(side, side + 8, 4, 16);
    let stage = Stage::new(false);
    stage.arrange(shown, &layout, scale, Some(ink), paper);
    let started = Instant::now();
    let frame = stage.draw();
    let first = started.elapsed().as_secs_f64() * 1e3;
    let started = Instant::now();
    let second = stage.draw();
    let next = started.elapsed().as_secs_f64() * 1e3;

    let wanted = (side as f32 * scale).round() as u32;
    let mut here = Difference::default();
    let mut touching = Vec::new();
    for (index, role) in roles.iter().enumerate() {
        let place = stage::place(&layout, index, (16, 16), scale);
        let source = images.get(&role.name).and_then(|image| pixels(image, wanted));
        let (left, top) = layout.origin(index);
        let edge = |value: u32| (value as f32 * scale + 0.5).floor() as i32;
        let cell = [edge(left), edge(top), edge(left + layout.pitch), edge(top + layout.pitch)];
        let difference = blend::compare(&frame, &place, cell, source.as_ref(), Some(ink), paper);
        if !difference.none() || place.asked != (wanted, wanted) {
            println!("      {} ({}) at {place:?}: {difference:?}", role.role, role.name);
            here.resized |= place.asked != (wanted, wanted);
        }
        here.add(difference);
        if source.as_ref().and_then(margins).is_some_and(|ink| ink.contains(&0)) && !touching.contains(&role.name) {
            touching.push(role.name.clone());
        }
    }
    report.check(
        here.none() && frame.pixels == second.pixels,
        format!(
            "{side} px at {scale} ({wanted}x{wanted}): {} pixels differ from the symbols' own, {} spilled, from the exact blend at most {:.2}; frame {first:.2} ms, again {next:.2} ms; ink at an edge: {}",
            here.not_as_renderer,
            here.spilled,
            here.from_exact,
            if touching.is_empty() { String::from("none") } else { touching.join(", ") },
        ),
    );
    here
}

pub fn run(table: &Path, private: &Path, upload: &Path) -> u32 {
    let mut report = Report { failures: 0 };
    std::fs::create_dir_all(private).expect("the private folder is made");
    std::fs::create_dir_all(upload).expect("the upload folder is made");

    // The app has an application object before it draws anything.
    let _application = objc2_app_kit::NSApplication::sharedApplication(
        objc2::MainThreadMarker::new().expect("the probe runs on the main thread"),
    );
    // Slint's own start is not the symbols' cost: draw a frame before measuring.
    {
        let stage = Stage::new(false);
        stage.arrange(&[], &Layout::square(16, 24, 4, 16), 2.0, Some([0, 0, 0]), [255, 255, 255]);
        let _ = stage.draw();
    }
    let mut memory = Memory { marks: Vec::new() };
    memory.mark("before any symbol");
    println!(
        "      resident by ps {:.2} MiB, to check the figure above against",
        memory_by_ps() as f64 / 1048576.0
    );

    println!("== the bitmap ==");
    match system_symbols::check_bitmap() {
        Ok(found) => report.check(true, format!("the first row is the top one and bytes are premultiplied R, G, B, A: {found}")),
        Err(found) => report.check(false, format!("the bitmap is not as taken for granted: {found}")),
    }

    let roles = roles(table);
    println!("== names ==");
    // Roles share symbols: an outline and its filled twin can be one name.
    let mut exists = BTreeMap::<String, bool>::new();
    let mut asking = Vec::new();
    for role in &roles {
        if !exists.contains_key(&role.name) {
            let started = Instant::now();
            let found = system_symbols::exists(&role.name);
            asking.push(started.elapsed().as_secs_f64() * 1e6);
            exists.insert(role.name.clone(), found);
        }
    }
    let missing: Vec<&Role> = roles.iter().filter(|role| !exists[&role.name]).collect();
    let present: Vec<&String> = exists.iter().filter(|(_, found)| **found).map(|(name, _)| name).collect();
    println!(
        "{} roles name {} symbols; this system has {} of them, and {} roles have none",
        roles.len(),
        exists.len(),
        present.len(),
        missing.len()
    );
    for role in &missing {
        println!("      missing: {} ({})", role.name, role.role);
    }
    let (median, least, most) = spread(&asking[1..]);
    println!(
        "asking whether a name exists: the first {:.0} us, then median {median:.1} us, {least:.1} to {most:.1} us",
        asking[0]
    );
    memory.mark("after asking for every name");

    println!("== drawing, 16 px at scale 2 (32x32 pixels) ==");
    let mut images = BTreeMap::<String, Image>::new();
    let mut first_draws = Vec::new();
    let mut again = Vec::new();
    let mut numbers = String::from(
        "name\troles\tfirst_draw_us\tshown_again_ns\tpoint_size\town_width\town_height\tshrunk\tmargin_left\tmargin_top\tmargin_right\tmargin_bottom\n",
    );
    let mut touching = Vec::new();
    let mut shrunk = Vec::new();
    let mut empty = Vec::new();
    for name in &present {
        let image = system_symbols::image(name, 16).expect("the symbol exists");
        let started = Instant::now();
        let drawn = pixels(&image, 32);
        let first = started.elapsed().as_secs_f64() * 1e6;
        const TIMES: u32 = 2000;
        let started = Instant::now();
        for _ in 0..TIMES {
            std::hint::black_box(pixels(std::hint::black_box(&image), 32));
        }
        let shown_again = started.elapsed().as_secs_f64() * 1e9 / f64::from(TIMES);
        first_draws.push(first);
        again.push(shown_again);

        let placement = system_symbols::placement(name, 32, 32);
        let ink = drawn.as_ref().and_then(margins);
        if let Some(ink) = ink {
            if ink.contains(&0) {
                touching.push(format!("{name} {ink:?}"));
            }
        } else {
            empty.push((*name).clone());
        }
        if let Some(placement) = placement.filter(|placement| placement.shrunk()) {
            shrunk.push(format!("{name} {:.1}x{:.1}", placement.own_width, placement.own_height));
        }
        let count = roles.iter().filter(|role| &role.name == *name).count();
        let _ = writeln!(
            numbers,
            "{name}\t{count}\t{first:.1}\t{shown_again:.1}\t{}\t{}",
            placement.map_or(String::from("\t\t\t"), |placement| format!(
                "{:.2}\t{:.2}\t{:.2}\t{}",
                placement.point_size,
                placement.own_width,
                placement.own_height,
                placement.shrunk()
            )),
            ink.map_or(String::from("\t\t\t"), |ink| format!("{}\t{}\t{}\t{}", ink[0], ink[1], ink[2], ink[3])),
        );
        images.insert((*name).clone(), image);
    }
    memory.mark("after drawing every symbol at 16 px, scale 2");
    let (median, least, most) = spread(&first_draws[1..]);
    println!(
        "the first drawing of a symbol: the very first {:.0} us, then median {median:.0} us, {least:.0} to {most:.0} us ({} symbols)",
        first_draws[0],
        first_draws.len()
    );
    let (median, least, most) = spread(&again);
    println!("shown again from what the image kept: median {median:.0} ns, {least:.0} to {most:.0} ns a time");
    println!(
        "symbols wider or taller than the box at 0.8 of its side, drawn smaller: {} of {}: {}",
        shrunk.len(),
        present.len(),
        shrunk.join(", ")
    );
    println!("symbols whose ink reaches an edge of the 32x32 box (left, top, right, bottom margins): {}: {}", touching.len(), touching.join(", "));
    report.check(empty.is_empty(), format!("every symbol has ink ({} have none: {})", empty.len(), empty.join(", ")));
    std::fs::write(upload.join("symbols.tsv"), numbers).expect("the numbers are written");

    println!("== the other four sizes at scale 2 ==");
    let started = Instant::now();
    for &side in &SIZES {
        for image in images.values() {
            let _ = pixels(image, side * 2);
        }
    }
    println!("drawing the four sizes not yet drawn, {} symbols each: {:.1} ms", images.len(), started.elapsed().as_secs_f64() * 1e3);
    memory.mark("after all five sizes at scale 2");
    let kept: u64 = SIZES.iter().map(|side| u64::from(side * 2).pow(2) * 4).sum::<u64>() * images.len() as u64;
    println!(
        "      the pixels kept for them are {:.2} MiB by count ({} symbols, five sizes); one size of 32x32 is {:.2} MiB",
        kept as f64 / 1048576.0,
        images.len(),
        (images.len() * 32 * 32 * 4) as f64 / 1048576.0
    );

    println!("== what the system draws ==");
    let mut colours = [0u8; 3];
    let mut coloured = Vec::new();
    for name in &present {
        if let Some(raw) = system_symbols::draw_as_the_system_does(name, 32, 32) {
            let mut most = [0u8; 3];
            for pixel in raw.as_slice() {
                most = [most[0].max(pixel.r), most[1].max(pixel.g), most[2].max(pixel.b)];
            }
            if most != [0, 0, 0] {
                coloured.push(format!("{name} {most:?}"));
            }
            colours = [colours[0].max(most[0]), colours[1].max(most[1]), colours[2].max(most[2])];
        }
    }
    println!(
        "the largest red, green and blue the system put into a symbol's pixels: {colours:?}; symbols not black: {}: {}",
        coloured.len(),
        coloured.iter().take(12).cloned().collect::<Vec<_>>().join(", ")
    );
    let names: Vec<String> = present.iter().map(|name| (*name).clone()).collect();
    let light: Vec<Option<Vec<Rgba8Pixel>>> = names
        .iter()
        .map(|name| system_symbols::draw_as_the_system_does(name, 32, 32).map(|buffer| buffer.as_slice().to_vec()))
        .collect();
    let differing = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let found = differing.clone();
    let ran = in_the_dark(move || {
        for (name, light) in names.iter().zip(&light) {
            let dark = system_symbols::draw_as_the_system_does(name, 32, 32).map(|buffer| buffer.as_slice().to_vec());
            if dark != *light {
                found.borrow_mut().push(name.clone());
            }
        }
    });
    println!(
        "under the dark appearance {}: {} symbols come out different from the light one: {}",
        if ran { "(ran)" } else { "(could not be set)" },
        differing.borrow().len(),
        differing.borrow().iter().take(12).cloned().collect::<Vec<_>>().join(", ")
    );
    if let (Some(up), Some(down)) = (system_symbols::draw("arrow.up", 32, 32), system_symbols::draw("arrow.down", 32, 32)) {
        let (up, down) = (weight_row(&up), weight_row(&down));
        report.check(
            up < 0.5 && down > 0.5,
            format!("arrow.up has its weight above the middle ({up:.3} of the height from the top) and arrow.down below ({down:.3})"),
        );
    }

    println!("== through Slint ==");
    let shown: Vec<Image> =
        roles.iter().map(|role| images.get(&role.name).cloned().unwrap_or_default()).collect();
    let mut total = Difference::default();
    // Scale 2 first: those sizes are drawn already, so its frames show what
    // the image kept. The other scales draw anew in their first frame.
    for scale in [SCALES[2], SCALES[0], SCALES[1]] {
        for &side in &SIZES {
            total.add(through_slint(&mut report, &roles, &images, &shown, side, scale));
        }
        if scale == SCALES[2] {
            memory.mark("after Slint showed all five sizes at scale 2");
        }
    }
    println!(
        "over all sizes and scales: largest difference from the renderer's own steps {}, from the exact blend {:.2}",
        total.from_renderer, total.from_exact
    );
    memory.mark("after every size at every scale");

    // Not in the app's five sizes and three scales: the Apple look's compact
    // toolbar has icons of 22 px, and an iPhone's screen has a scale of 3.
    println!("== for the record: 22 px, and a scale of 3 ==");
    let mut extra = Difference::default();
    for (side, scale) in [(22u32, 1.0f32), (22, 2.0), (14, 3.0), (16, 3.0), (18, 3.0), (20, 3.0), (22, 3.0), (24, 3.0)] {
        extra.add(through_slint(&mut report, &roles, &images, &shown, side, scale));
    }
    println!(
        "over these: largest difference from the renderer's own steps {}, from the exact blend {:.2}",
        extra.from_renderer, extra.from_exact
    );

    println!("== contact sheets (sealed) ==");
    let mut index = String::from("cell\trow\tcolumn\trole\tname\tin_this_system\n");
    for (cell, role) in roles.iter().enumerate() {
        let _ = writeln!(index, "{cell}\t{}\t{}\t{}\t{}\t{}", cell / 16, cell % 16, role.role, role.name, exists[&role.name]);
    }
    std::fs::write(upload.join("sheet-cells.tsv"), index).expect("the list of cells is written");
    for (side, scale) in [(16u32, 1.0f32), (20, 2.0), (24, 2.0)] {
        for (label, ink, paper) in [("dark-on-white", [0u8, 0, 0], [255u8, 255, 255]), ("white-on-accent", [255, 255, 255], [0, 122, 255])] {
            let layout = Layout::square(side, side + 12, 6, 16);
            let stage = Stage::new(false);
            stage.arrange(&shown, &layout, scale, Some(ink), paper);
            let frame = stage.draw();
            let file = format!("sheet-{side}px-at-{scale}-{label}.png");
            write_png(&private.join(&file), &frame);
            println!("{file}: {}x{} pixels, boxes of {side} px every {} px from {} px, 16 to a row", frame.width, frame.height, side + 12, 6);
        }
    }

    drop(shown);
    drop(images);
    memory.mark("after the images are dropped");
    println!();
    println!("symbols: {} failures", report.failures);
    report.failures
}
