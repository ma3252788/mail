//! Compiles the app's files for the Apple-style look's system symbols as the
//! app has them: `look/apple.rs` with the roles written from the table, and
//! `platform/system_symbols`. This file and the two beside it stand in for
//! the app's `main.rs`, `look.rs` and `platform/mod.rs`.

slint::include_modules!();

mod look;
mod platform;

/// The app's three kinds of window, each opened as the app opens it.
pub fn open_windows() -> Result<(AppWindow, ComposerWindow, ReaderWindow), slint::PlatformError> {
    let app = AppWindow::new()?;
    #[cfg(system_symbols)]
    look::apple::show(&app);
    let composer = ComposerWindow::new()?;
    #[cfg(system_symbols)]
    crate::look::apple::show(&composer);
    let reader = ReaderWindow::new()?;
    #[cfg(system_symbols)]
    crate::look::apple::show(&reader);
    Ok((app, composer, reader))
}

/// What the look leaves a window to pay as it opens, and what an icon's
/// first drawing costs. Only the probe has this: the numbers are those of an
/// unoptimized build, so each is an upper bound.
#[cfg(all(test, system_symbols))]
mod costs {
    use super::*;
    use slint::Image;
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use slint::platform::{Platform, WindowAdapter};
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    struct Headless;

    impl Platform for Headless {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
            Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
        }
    }

    fn timed<T>(work: impl FnOnce() -> T) -> (T, Duration) {
        let started = Instant::now();
        let done = work();
        (done, started.elapsed())
    }

    #[test]
    fn what_the_symbols_cost() {
        slint::platform::set_platform(Box::new(Headless)).unwrap();
        let (app, made) = timed(|| AppWindow::new().unwrap());
        let first = timed(|| look::apple::show(&app)).1;
        let composer = ComposerWindow::new().unwrap();
        let second = timed(|| look::apple::show(&composer)).1;
        let reader = ReaderWindow::new().unwrap();
        let third = timed(|| look::apple::show(&reader)).1;
        println!("COST window made in {made:?}");
        println!("COST icons set: first window {first:?}, second {second:?}, third {third:?}");

        let icons = app.global::<Icons>();
        let shown: [(&str, Image); 6] = [
            ("archive", icons.get_archive()),
            ("folder-move", icons.get_folder_move()),
            ("languages", icons.get_languages()),
            ("compose", icons.get_compose()),
            ("reply", icons.get_reply()),
            ("trash", icons.get_trash()),
        ];
        for (role, image) in &shown {
            let (pixels, first) = timed(|| image.to_rgba8_premultiplied().unwrap());
            let again = timed(|| image.to_rgba8_premultiplied().unwrap()).1;
            let inked = pixels
                .as_slice()
                .iter()
                .filter(|pixel| pixel.a != 0)
                .count();
            println!("COST {role}: first drawing {first:?}, again {again:?}, {inked} pixels inked");
            assert!(inked > 0, "{role} shows nothing");
        }
        // The other windows show the same images, already drawn.
        let same = composer.global::<Icons>().get_archive() == shown[0].1;
        assert!(same);
    }
}
