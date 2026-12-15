//! The symbols as AppKit draws them (macOS).

use super::Placed;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSColor, NSCompositingOperation, NSFontWeightRegular, NSGraphicsContext, NSImage,
    NSImageSymbolConfiguration, NSImageSymbolScale,
};
use objc2_core_graphics::CGContext;
use objc2_foundation::{NSArray, NSPoint, NSRect, NSSize, NSString};

/// Whether this system has a symbol of that name.
pub(super) fn exists(name: &str) -> bool {
    named(name).is_some()
}

/// A symbol at one point size, as the system draws it.
pub(super) struct Symbol(Retained<NSImage>);

impl Symbol {
    /// The symbol of that name at regular weight. `None` when this system
    /// has none.
    pub(super) fn new(name: &str, point_size: f64) -> Option<Self> {
        // SAFETY: the weight is a constant of AppKit.
        let regular = unsafe { NSFontWeightRegular };
        let black = NSArray::from_retained_slice(&[NSColor::blackColor()]);
        let configuration = NSImageSymbolConfiguration::configurationWithPointSize_weight_scale(
            point_size,
            regular,
            NSImageSymbolScale::Medium,
        )
        // A color of the app's own. Left to choose one, the system takes it
        // from the appearance it draws under, light or dark, and a few
        // symbols come out differently in the two.
        .configurationByApplyingConfiguration(
            &NSImageSymbolConfiguration::configurationWithPaletteColors(&black),
        )
        // Naming a color asks for a palette, which draws some symbols in
        // another way than the one color does, so the one color is asked
        // for after it. Qt's icon engine names its color the same way.
        .configurationByApplyingConfiguration(
            &NSImageSymbolConfiguration::configurationPreferringMonochrome(),
        );
        named(name)?
            .imageWithSymbolConfiguration(&configuration)
            .map(Self)
    }

    /// Its own box, which holds room around its ink.
    pub(super) fn size(&self) -> (f64, f64) {
        let size = self.0.size();
        (size.width, size.height)
    }

    /// Draw it at `placed` in a bitmap of `height` rows.
    pub(super) fn paint(&self, context: &CGContext, placed: &Placed, height: f64) {
        // AppKit counts rows from the bottom, as CoreGraphics does.
        let rect = NSRect::new(
            NSPoint::new(placed.x, height - placed.y - placed.height),
            NSSize::new(placed.width, placed.height),
        );
        let graphics = NSGraphicsContext::graphicsContextWithCGContext_flipped(context, false);
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&graphics));
        self.0.drawInRect_fromRect_operation_fraction(
            rect,
            NSRect::ZERO,
            NSCompositingOperation::SourceOver,
            1.0,
        );
        graphics.flushGraphics();
        NSGraphicsContext::restoreGraphicsState_class();
    }
}

fn named(name: &str) -> Option<Retained<NSImage>> {
    NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None)
}
