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
