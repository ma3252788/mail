//! The Apple-style look on the systems it is made for: its icons are the
//! system's own symbols.
//!
//! `ui/looks/apple/symbols.tsv` names the symbol of each icon, and
//! `scripts/check-looks.py` writes `roles` from it. The look's own drawings
//! stay in the build: they show on other systems, and here for a symbol
//! this system lacks.

mod roles;

use crate::Icons;
use crate::platform::system_symbols;
use slint::{ComponentHandle, Global, Image};
use std::cell::RefCell;
use std::collections::HashMap;

/// An icon's size where the interface gives it none, in logical pixels.
/// The look's own drawings are that size.
const NATURAL_SIZE: u32 = 24;

thread_local! {
    /// The symbols asked for so far, by name: `None` for one this system
    /// lacks. Every window shows the same image of a symbol, which keeps
    /// what it drew.
    static SYMBOLS: RefCell<HashMap<&'static str, Option<Image>>> =
        RefCell::new(HashMap::new());
}

/// Show the system's symbols as `window`'s icons. Each window has icons of
/// its own, so each one calls this as it opens, before it draws.
pub(crate) fn show<'a, W>(window: &'a W)
where
    W: ComponentHandle,
    Icons<'a>: Global<'a, W>,
{
    roles::set(&Icons::get(window), symbol);
}

/// The image of the first of `names` that this system has.
fn symbol(names: &[&'static str]) -> Option<Image> {
    SYMBOLS.with_borrow_mut(|symbols| {
        names.iter().find_map(|&name| {
            symbols
                .entry(name)
                .or_insert_with(|| system_symbols::image(name, NATURAL_SIZE))
                .clone()
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AppWindow;
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use slint::platform::{Platform, WindowAdapter};
    use std::rc::Rc;

    struct Headless(Rc<MinimalSoftwareWindow>);

    impl Platform for Headless {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }

    #[test]
    fn a_window_shows_the_systems_symbols() {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(Headless(window))).unwrap();
        let app = AppWindow::new().unwrap();
        let icons = app.global::<Icons>();
        let own = icons.get_archive();

        show(&app);

        // Every system the app runs on has this symbol.
        let shown = icons.get_archive();
        assert!(shown != own);
        let size = shown.size();
        assert_eq!((size.width, size.height), (NATURAL_SIZE, NATURAL_SIZE));
        // The system draws it at the size asked.
        let pixels = shown.to_rgba8_premultiplied().unwrap();
        assert_eq!(
            (pixels.width(), pixels.height()),
            (NATURAL_SIZE, NATURAL_SIZE)
        );
        assert!(pixels.as_slice().iter().any(|pixel| pixel.a == 255));
        // A window that opens later shows the same image, and a name this
        // system lacks gives way to the next one.
        assert!(symbol(&["archivebox"]).is_some_and(|again| again == shown));
        assert!(symbol(&["no.such.symbol", "archivebox"]).is_some_and(|next| next == shown));
        assert!(symbol(&["no.such.symbol"]).is_none());
    }
}
