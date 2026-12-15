//! The symbols as UIKit draws them (iOS).

use super::Placed;
use objc2::rc::Retained;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGContext;
use objc2_foundation::NSString;
use objc2_ui_kit::{
    UIGraphicsPopContext, UIGraphicsPushContext, UIImage, UIImageSymbolConfiguration,
    UIImageSymbolScale, UIImageSymbolWeight, UITraitCollection, UIUserInterfaceStyle,
};

/// Whether this system has a symbol of that name.
pub(super) fn exists(name: &str) -> bool {
    UIImage::systemImageNamed(&NSString::from_str(name)).is_some()
}

/// A symbol at one point size, as the system draws it.
pub(super) struct Symbol(Retained<UIImage>);

impl Symbol {
    /// The symbol of that name at regular weight. `None` when this system
    /// has none.
    pub(super) fn new(name: &str, point_size: f64) -> Option<Self> {
        let configuration = UIImageSymbolConfiguration::configurationWithPointSize_weight_scale(
            point_size,
            UIImageSymbolWeight::Regular,
            UIImageSymbolScale::Medium,
        );
        // The drawing for the light style, whichever the system is in: an
        // image keeps what was drawn, and on a Mac the system has a second
        // drawing of a few symbols for the dark one (`appkit.rs`).
        let light =
            UITraitCollection::traitCollectionWithUserInterfaceStyle(UIUserInterfaceStyle::Light);
        let configuration = configuration.configurationWithTraitCollection(Some(&light));
        UIImage::systemImageNamed_withConfiguration(&NSString::from_str(name), Some(&configuration))
            .map(Self)
    }

    /// Its own box, which holds room around its ink.
    pub(super) fn size(&self) -> (f64, f64) {
        // SAFETY: nothing else has this image, which `new` made.
        let size = unsafe { self.0.size() };
        (size.width, size.height)
    }

    /// Draw it at `placed` in a bitmap of `height` rows.
    pub(super) fn paint(&self, context: &CGContext, placed: &Placed, height: f64) {
        // UIKit counts rows from the top, so the bitmap is turned over for it.
        CGContext::save_g_state(Some(context));
        CGContext::translate_ctm(Some(context), 0.0, height);
        CGContext::scale_ctm(Some(context), 1.0, -1.0);
        let rect = CGRect::new(
            CGPoint::new(placed.x, placed.y),
            CGSize::new(placed.width, placed.height),
        );
        // SAFETY: the context is pushed and popped on this thread, around
        // one drawing call.
        unsafe { UIGraphicsPushContext(context) };
        self.0.drawInRect(rect);
        // SAFETY: as above.
        unsafe { UIGraphicsPopContext() };
        CGContext::restore_g_state(Some(context));
    }
}
