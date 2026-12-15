//! The symbols as AppKit draws them (macOS).

use super::{POINT_SIZE_SHARE, Pixels, Placed, bitmap, centered};
use objc2::rc::{Retained, autoreleasepool};
use objc2_app_kit::{
    NSCompositingOperation, NSFontWeightRegular, NSGraphicsContext, NSImage,
    NSImageSymbolConfiguration, NSImageSymbolScale,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

/// Whether this system has a symbol of that name.
pub(super) fn exists(name: &str) -> bool {
    autoreleasepool(|_| symbol(name).is_some())
}

/// The symbol in a box of `width` x `height` pixels, as the system draws it.
/// `None` when this system has no symbol of that name.
pub(super) fn draw(name: &str, width: u32, height: u32) -> Option<Pixels> {
    autoreleasepool(|_| {
        let (image, placed) = sized(name, width, height)?;
        bitmap(width, height, |context| {
            // AppKit's origin is at the bottom left as CoreGraphics' is, and
            // the symbol is on the center, so `y` is the same from either edge.
            let rect = NSRect::new(
                NSPoint::new(placed.x, placed.y),
                NSSize::new(placed.width, placed.height),
            );
            let graphics = NSGraphicsContext::graphicsContextWithCGContext_flipped(context, false);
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
        })
    })
}

/// The symbol of that name. `None` when this system has none.
fn symbol(name: &str) -> Option<Retained<NSImage>> {
    NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None)
}

/// The symbol at the box's point size, with where it goes in the box.
fn sized(name: &str, width: u32, height: u32) -> Option<(Retained<NSImage>, Placed)> {
    let within = (f64::from(width), f64::from(height));
    // SAFETY: the weight is a constant of AppKit.
    let regular = unsafe { NSFontWeightRegular };
    let configuration = NSImageSymbolConfiguration::configurationWithPointSize_weight_scale(
        POINT_SIZE_SHARE * within.0.min(within.1),
        regular,
        NSImageSymbolScale::Medium,
    );
    let image = symbol(name)?.imageWithSymbolConfiguration(&configuration)?;
    let own = image.size();
    let placed = centered((own.width, own.height), within)?;
    Some((image, placed))
}
