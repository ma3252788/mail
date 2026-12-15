//! Only the probe has this file. It measures what the app's code beside it
//! does with every symbol of the look's table, on the system it runs on, and
//! prints one line for each answer.

use super::*;
use std::time::{Duration, Instant};

/// The boxes an icon takes: 16, 20, 22 and 24 logical pixels, at one device
/// pixel each and at two.
const BOXES: [u32; 8] = [16, 20, 22, 24, 32, 40, 44, 48];

/// Ink beyond its box that would show as cut: half a pixel covered. Every
/// pixel of `INK` or more out there is printed.
const CUT: u8 = 128;

fn timed<T>(work: impl FnOnce() -> T) -> (T, Duration) {
    let started = Instant::now();
    let done = work();
    (done, started.elapsed())
}

fn spread(times: &mut [Duration]) -> String {
    times.sort();
    match (times.first(), times.last()) {
        (Some(least), Some(most)) => format!(
            "median {:?} ({least:?} to {most:?}, n = {})",
            times[times.len() / 2],
            times.len()
        ),
        _ => "none".to_string(),
    }
}

#[test]
fn every_list_of_names_has_a_symbol_here() {
    autoreleasepool(|_| {
        let (mut older, mut none) = (Vec::new(), Vec::new());
        for names in LISTS {
            let chosen = newest(names).unwrap();
            if chosen != names[0] {
                older.push(format!("{} shows {chosen}", names[0]));
            }
            if !system::exists(chosen) {
                none.push(chosen);
            }
        }
        println!(
            "NAMES {} lists; first choice not on this system: [{}]; without a symbol: [{}]",
            LISTS.len(),
            older.join(", "),
            none.join(", ")
        );
        assert!(none.is_empty(), "{none:?}");
    });
}

#[test]
fn which_symbols_are_drawn_smaller() {
    autoreleasepool(|_| {
        let mut all_cut = Vec::new();
        for side in BOXES {
            let within = (f64::from(side), f64::from(side));
            let (mut smaller, mut between, mut beyond) = (Vec::new(), Vec::new(), Vec::new());
            let (mut drawn, mut measured, mut parts) = (0, 0, 0);
            for names in LISTS {
                let name = newest(names).unwrap();
                let point_size = POINT_SIZE_SHARE * f64::from(side);
                let Some(symbol) = system::Symbol::new(name, point_size) else {
                    continue;
                };
                let own = symbol.size();
                let Some(at) = placed(&symbol, within) else {
                    continue;
                };
                drawn += 1;
                if own.0 > within.0 || own.1 > within.1 {
                    measured += 1;
                }
                if own.0.fract() != 0.0 || own.1.fract() != 0.0 {
                    parts += 1;
                }
                let factor = at.width / own.0;
                if factor < 1.0 {
                    smaller.push(format!("{name} {factor:.3}"));
                } else if at.x.fract() != 0.0 || at.y.fract() != 0.0 {
                    between.push(name);
                }
                // The same drawing with room around the icon's box: ink out
                // there is what the box would cut off.
                let room = 8;
                let outer = side + 2 * room;
                let moved = Placed {
                    x: at.x + f64::from(room),
                    y: at.y + f64::from(room),
                    width: at.width,
                    height: at.height,
                };
                let Some(pixels) = bitmap(outer, outer, |context| {
                    symbol.paint(context, &moved, f64::from(outer));
                }) else {
                    continue;
                };
                let inside = room..room + side;
                let most = pixels
                    .as_slice()
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| {
                        let (x, y) = (*index as u32 % outer, *index as u32 / outer);
                        !(inside.contains(&x) && inside.contains(&y))
                    })
                    .map(|(_, pixel)| pixel.a)
                    .max()
                    .unwrap_or(0);
                if most >= INK {
                    beyond.push(format!("{name} {most}"));
                }
                if most >= CUT {
                    all_cut.push(format!("{name} at {side}: alpha {most}"));
                }
            }
            println!(
                "TABLE box {side}: {drawn} drawn, {measured} measured by their ink, \
                 {parts} with a size that is no whole number; {} drawn smaller [{}]; \
                 {} between pixels [{}]; alpha of {INK} or more beyond the box [{}]",
                smaller.len(),
                smaller.join(", "),
                between.len(),
                between.join(", "),
                beyond.join(", ")
            );
        }
        assert!(all_cut.is_empty(), "{all_cut:?}");
    });
}

#[test]
fn what_a_first_drawing_costs() {
    // A 16 pixel icon on a screen of two device pixels to one, as the app
    // makes its images: each finds its symbol when it is first drawn.
    let side = 32;
    let images: Vec<Image> = LISTS.iter().map(|names| image(names, side)).collect();
    let (mut plain, mut by_ink, mut again) = (Vec::new(), Vec::new(), Vec::new());
    for (names, image) in LISTS.iter().zip(&images) {
        let (pixels, first) = timed(|| image.to_rgba8_premultiplied());
        again.push(timed(|| image.to_rgba8_premultiplied()).1);
        assert!(pixels.is_some());
        let wide = autoreleasepool(|_| {
            let name = newest(names)?;
            let own = system::Symbol::new(name, POINT_SIZE_SHARE * f64::from(side))?.size();
            Some(own.0 > f64::from(side) || own.1 > f64::from(side))
        });
        match wide {
            Some(true) => by_ink.push(first),
            Some(false) => plain.push(first),
            None => {}
        }
    }
    println!(
        "COST first drawing at 32x32 with its lookup, a symbol whose own box fits: {}",
        spread(&mut plain)
    );
    println!(
        "COST first drawing at 32x32 with its lookup, a symbol measured by its ink: {}",
        spread(&mut by_ink)
    );
    println!("COST shown again: {}", spread(&mut again));
    let (_, frame) = timed(|| {
        for image in images.iter().take(40) {
            std::hint::black_box(image.to_rgba8_premultiplied());
        }
    });
    println!("COST 40 icons shown again: {frame:?}");
}

/// How many pixels of two drawings differ in how much they cover.
fn differing(one: &Pixels, other: &Pixels) -> usize {
    one.as_slice()
        .iter()
        .zip(other.as_slice())
        .filter(|(one, other)| one.a != other.a)
        .count()
}

/// The alphas of the pixels that differ, the most frequent pairs first.
fn how(one: &Pixels, other: &Pixels) -> String {
    let mut pairs = std::collections::BTreeMap::new();
    for (one, other) in one.as_slice().iter().zip(other.as_slice()) {
        if one.a != other.a {
            *pairs.entry((one.a, other.a)).or_insert(0usize) += 1;
        }
    }
    let mut pairs: Vec<_> = pairs.into_iter().collect();
    pairs.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    pairs
        .iter()
        .take(5)
        .map(|((one, other), count)| format!("{one} to {other} in {count}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The most covered pixel, premultiplied: the color the system drew with.
fn color(pixels: &Pixels) -> String {
    pixels
        .as_slice()
        .iter()
        .max_by_key(|pixel| pixel.a)
        .map(|pixel| format!("{} {} {} {}", pixel.r, pixel.g, pixel.b, pixel.a))
        .unwrap_or_default()
}

/// A symbol is drawn at its own size on a sheet of this side, 8 pixels in.
const SHEET: u32 = 72;

/// Whichever appearance is the current one, the app draws the same pixels.
#[cfg(target_os = "macos")]
#[test]
fn a_symbol_is_drawn_the_same_under_either_appearance() {
    use objc2_app_kit::{
        NSAppearance, NSAppearanceName, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    };

    // SAFETY: the names are constants of AppKit.
    let (light, dark) = unsafe { (NSAppearanceNameAqua, NSAppearanceNameDarkAqua) };
    let under = |appearance: &NSAppearanceName, name: &str| {
        let appearance = NSAppearance::appearanceNamed(appearance).unwrap();
        let drawn = RefCell::new(None);
        let block = block2::RcBlock::new(|| {
            *drawn.borrow_mut() = draw(name, 32, 32);
        });
        appearance.performAsCurrentDrawingAppearance(&block);
        drop(block);
        drawn.into_inner()
    };
    let (mut compared, mut differ) = (0, Vec::new());
    for names in LISTS {
        let name = newest(names).unwrap();
        let (Some(in_light), Some(in_dark)) = (under(light, name), under(dark, name)) else {
            continue;
        };
        compared += 1;
        let pixels = in_light
            .as_slice()
            .iter()
            .zip(in_dark.as_slice())
            .filter(|(light, dark)| light != dark)
            .count();
        if pixels > 0 {
            differ.push(format!("{name} {pixels}"));
        }
    }
    println!(
        "APPEARANCE {compared} symbols drawn by the app under light and under dark; differ: [{}]",
        differ.join(", ")
    );
    assert!(compared > 100, "{compared}");
    assert!(differ.is_empty(), "{differ:?}");
}

/// What the system does by itself, without the app's code: the symbols it
/// has a second drawing of, which it takes under the dark appearance.
#[cfg(target_os = "macos")]
#[test]
fn which_symbols_the_system_draws_differently_in_the_dark() {
    use objc2_app_kit::{
        NSAppearance, NSAppearanceName, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
        NSCompositingOperation, NSFontWeightRegular, NSGraphicsContext, NSImage,
        NSImageSymbolConfiguration, NSImageSymbolScale,
    };
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

    // What it drew and the box it gave the symbol, with that appearance
    // the current one.
    let drawn = |image: &NSImage, appearance: &NSAppearanceName| {
        let appearance = NSAppearance::appearanceNamed(appearance).unwrap();
        let result = RefCell::new(None);
        let block = block2::RcBlock::new(|| {
            let size = image.size();
            let pixels = bitmap(SHEET, SHEET, |context| {
                let rect = NSRect::new(
                    NSPoint::new(8.0, f64::from(SHEET) - 8.0 - size.height),
                    NSSize::new(size.width, size.height),
                );
                let graphics =
                    NSGraphicsContext::graphicsContextWithCGContext_flipped(context, false);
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
            });
            *result.borrow_mut() = pixels.map(|pixels| (pixels, (size.width, size.height)));
        });
        appearance.performAsCurrentDrawingAppearance(&block);
        drop(block);
        result.into_inner()
    };

    // SAFETY: the names and the weight are constants of AppKit.
    let (light, dark, regular) = unsafe {
        (
            NSAppearanceNameAqua,
            NSAppearanceNameDarkAqua,
            NSFontWeightRegular,
        )
    };
    autoreleasepool(|_| {
        let (mut compared, mut second, mut boxes) = (0, Vec::new(), Vec::new());
        for names in LISTS {
            let name = newest(names).unwrap();
            let configuration = NSImageSymbolConfiguration::configurationWithPointSize_weight_scale(
                25.6,
                regular,
                NSImageSymbolScale::Medium,
            );
            // One image, made before either appearance is the current one.
            let both = NSImage::imageWithSystemSymbolName_accessibilityDescription(
                &NSString::from_str(name),
                None,
            )
            .and_then(|image| image.imageWithSymbolConfiguration(&configuration))
            .and_then(|image| Some((drawn(&image, light)?, drawn(&image, dark)?)));
            let Some(((in_light, box_light), (in_dark, box_dark))) = both else {
                continue;
            };
            compared += 1;
            if box_light != box_dark {
                boxes.push(format!("{name} {box_light:?} and {box_dark:?}"));
            }
            let pixels = differing(&in_light, &in_dark);
            if pixels > 0 {
                second.push(format!("{name} {pixels}"));
                println!(
                    "DARK {name}: drawn with {} under light and {} under dark; \
                     alpha from light to dark: {}",
                    color(&in_light),
                    color(&in_dark),
                    how(&in_light, &in_dark)
                );
            }
        }
        println!(
            "DARK {compared} symbols, each one image drawn under light and under dark; \
             the system draws {} differently [{}]; own box differs for {} [{}]",
            second.len(),
            second.join(", "),
            boxes.len(),
            boxes.join(", ")
        );
    });
}

/// Whichever style is the current one, as the app makes a symbol and as it
/// draws it, the app draws the same pixels.
#[cfg(target_os = "ios")]
#[test]
fn a_symbol_is_drawn_the_same_under_either_style() {
    use objc2_ui_kit::{UITraitCollection, UIUserInterfaceStyle};

    let under = |style: UIUserInterfaceStyle, name: &str| {
        let traits = UITraitCollection::traitCollectionWithUserInterfaceStyle(style);
        let drawn = RefCell::new(None);
        let block = block2::RcBlock::new(|| {
            *drawn.borrow_mut() = draw(name, 32, 32);
        });
        traits.performAsCurrentTraitCollection(&block);
        drop(block);
        drawn.into_inner()
    };
    let (mut compared, mut differ) = (0, Vec::new());
    for names in LISTS {
        let name = newest(names).unwrap();
        let in_light = under(UIUserInterfaceStyle::Light, name);
        let in_dark = under(UIUserInterfaceStyle::Dark, name);
        let (Some(in_light), Some(in_dark)) = (in_light, in_dark) else {
            continue;
        };
        compared += 1;
        let pixels = in_light
            .as_slice()
            .iter()
            .zip(in_dark.as_slice())
            .filter(|(light, dark)| light != dark)
            .count();
        if pixels > 0 {
            differ.push(format!("{name} {pixels}"));
        }
    }
    println!(
        "STYLE {compared} symbols drawn by the app under light and under dark; differ: [{}]",
        differ.join(", ")
    );
    assert!(compared > 100, "{compared}");
    assert!(differ.is_empty(), "{differ:?}");
}

/// What the system does by itself, without the app's code: the symbols it
/// draws differently for the dark style, and by which way the style
/// reaches a symbol.
#[cfg(target_os = "ios")]
#[test]
fn which_symbols_the_system_draws_differently_in_the_dark() {
    use objc2::rc::Retained;
    use objc2_core_foundation::{CGPoint, CGRect, CGSize};
    use objc2_foundation::NSString;
    use objc2_ui_kit::{
        UIGraphicsPopContext, UIGraphicsPushContext, UIImage, UIImageSymbolConfiguration,
        UIImageSymbolScale, UIImageSymbolWeight, UITraitCollection, UIUserInterfaceStyle,
    };

    const WAYS: [&str; 3] = [
        "named in the image's configuration",
        "the current one as the image is made",
        "the current one as the image is drawn",
    ];
    let traits = UITraitCollection::traitCollectionWithUserInterfaceStyle;
    // Run `work` with that style the current one.
    let current = |style: UIUserInterfaceStyle, work: &dyn Fn()| {
        let block = block2::RcBlock::new(work);
        traits(style).performAsCurrentTraitCollection(&block);
    };
    let made = |name: &str, style: Option<UIUserInterfaceStyle>| -> Option<Retained<UIImage>> {
        let sized = UIImageSymbolConfiguration::configurationWithPointSize_weight_scale(
            25.6,
            UIImageSymbolWeight::Regular,
            UIImageSymbolScale::Medium,
        );
        let name = NSString::from_str(name);
        match style {
            Some(style) => UIImage::systemImageNamed_withConfiguration(
                &name,
                Some(&sized.configurationWithTraitCollection(Some(&traits(style)))),
            ),
            None => UIImage::systemImageNamed_withConfiguration(&name, Some(&sized)),
        }
    };
    // What the system drew, and the box it gave the symbol.
    let painted = |image: &UIImage| {
        // SAFETY: nothing else has this image.
        let size = unsafe { image.size() };
        let pixels = bitmap(SHEET, SHEET, |context| {
            CGContext::save_g_state(Some(context));
            CGContext::translate_ctm(Some(context), 0.0, f64::from(SHEET));
            CGContext::scale_ctm(Some(context), 1.0, -1.0);
            let rect = CGRect::new(CGPoint::new(8.0, 8.0), CGSize::new(size.width, size.height));
            // SAFETY: the context is pushed and popped on this thread,
            // around one drawing call.
            unsafe { UIGraphicsPushContext(context) };
            image.drawInRect(rect);
            // SAFETY: as above.
            unsafe { UIGraphicsPopContext() };
            CGContext::restore_g_state(Some(context));
        })?;
        Some((pixels, (size.width, size.height)))
    };
    // The symbol under one style, the style reaching it by one of `WAYS`.
    let shown = |way: usize, name: &str, style: UIUserInterfaceStyle| match way {
        0 => painted(&*made(name, Some(style))?),
        1 => {
            let image = RefCell::new(None);
            current(style, &|| *image.borrow_mut() = made(name, None));
            painted(&*image.into_inner()?)
        }
        _ => {
            let image = made(name, None)?;
            let result = RefCell::new(None);
            current(style, &|| *result.borrow_mut() = painted(&image));
            result.into_inner()
        }
    };

    autoreleasepool(|_| {
        for (way, label) in WAYS.iter().enumerate() {
            let (mut compared, mut second, mut boxes) = (0, Vec::new(), Vec::new());
            let mut first = String::new();
            for names in LISTS {
                let name = newest(names).unwrap();
                let in_light = shown(way, name, UIUserInterfaceStyle::Light);
                let in_dark = shown(way, name, UIUserInterfaceStyle::Dark);
                let (Some((in_light, box_light)), Some((in_dark, box_dark))) = (in_light, in_dark)
                else {
                    continue;
                };
                compared += 1;
                if compared == 1 {
                    first = format!(
                        "{name} is drawn with {} under light and {} under dark",
                        color(&in_light),
                        color(&in_dark)
                    );
                }
                if box_light != box_dark {
                    boxes.push(format!("{name} {box_light:?} and {box_dark:?}"));
                }
                let pixels = differing(&in_light, &in_dark);
                if pixels > 0 {
                    second.push(format!("{name} {pixels}"));
                    println!(
                        "DARK the style {label}: {name}: alpha from light to dark: {}",
                        how(&in_light, &in_dark)
                    );
                }
            }
            println!(
                "DARK the style {label}: {compared} symbols; the system draws {} differently \
                 [{}]; own box differs for {} [{}]; {first}",
                second.len(),
                second.join(", "),
                boxes.len(),
                boxes.join(", ")
            );
        }
    });
}

/// The lists of names of ui/looks/apple/symbols.tsv, each once.
const LISTS: &[&[&str]] = &[
    &["person.crop.circle"],
    &["alarm"],
    &["exclamationmark.triangle"],
    &["exclamationmark.circle"],
    &["text.aligncenter"],
    &["text.alignleft"],
    &["text.alignright"],
    &["archivebox"],
    &["arrow.left"],
    &["nosign"],
    &["bell"],
    &["bell.fill"],
    &["bold"],
    &["book"],
    &["brain"],
    &["macwindow"],
    &["building.2"],
    &["calendar"],
    &["calendar.badge.plus"],
    &["checkmark"],
    &["checkmark.circle"],
    &["chevron.down"],
    &["chevron.left"],
    &["chevron.right"],
    &["chevron.up"],
    &["clock"],
    &["cloud"],
    &["arrow.triangle.2.circlepath.circle"],
    &["chevron.left.forwardslash.chevron.right"],
    &["square.and.pencil"],
    &["person.crop.rectangle.stack"],
    &["circle.lefthalf.filled"],
    &["doc.on.doc"],
    &["creditcard"],
    &["minus"],
    &["cylinder.split.1x2"],
    &["arrow.down.to.line"],
    &["doc"],
    &["arrow.up.forward.square"],
    &["eye"],
    &["eye.slash"],
    &["doc.badge.plus"],
    &["doc.zipper"],
    &["waveform"],
    &["folder"],
    &["photo"],
    &["tablecells"],
    &["doc.text"],
    &["film"],
    &["line.3.horizontal.decrease.circle"],
    &["folder.badge.plus"],
    &["arrow.up.folder", "folder"],
    &["textformat"],
    &["arrowshape.turn.up.right"],
    &["gearshape"],
    &["globe"],
    &["line.3.horizontal"],
    &["highlighter"],
    &["clock.arrow.circlepath"],
    &["tray"],
    &["tray.2"],
    &["tray.full"],
    &["info.circle"],
    &["italic"],
    &["ellipsis"],
    &["key"],
    &["keyboard"],
    &["translate", "character.bubble"],
    &["link"],
    &["line.3.horizontal.decrease"],
    &["text.badge.plus"],
    &["list.number"],
    &["list.bullet"],
    &["lock"],
    &["envelope"],
    &["checkmark.message"],
    &["envelope.open"],
    &["xmark.bin"],
    &["paperplane"],
    &["paperclip"],
    &["pencil"],
    &["person.2"],
    &["person.badge.plus"],
    &["plus"],
    &["printer"],
    &["qrcode"],
    &["text.quote"],
    &["arrow.uturn.forward"],
    &["eraser"],
    &["arrowshape.turn.up.left"],
    &["arrowshape.turn.up.left.2"],
    &["qrcode.viewfinder"],
    &["arrow.up.left.and.arrow.down.right"],
    &["arrow.down.right.and.arrow.up.left"],
    &["magnifyingglass"],
    &["square.and.arrow.up"],
    &["shield"],
    &["sidebar.left"],
    &["person.badge.key"],
    &["slider.horizontal.3"],
    &["sparkles"],
    &["square.stack.3d.up"],
    &["star"],
    &["star.fill"],
    &["strikethrough"],
    &["arrow.triangle.2.circlepath"],
    &["tag"],
    &["paintpalette"],
    &["textformat.size"],
    &["trash"],
    &["textformat.alt"],
    &["arrow.uturn.backward"],
    &["arrow.up.to.line"],
    &["xmark"],
    &["plus.magnifyingglass"],
    &["minus.magnifyingglass"],
];
