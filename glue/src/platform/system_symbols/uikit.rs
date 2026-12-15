//! The symbols as UIKit draws them (iOS).

use super::{POINT_SIZE_SHARE, Pixels, Placed, bitmap, centered};
use objc2::rc::{Retained, autoreleasepool};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGContext;
use objc2_foundation::NSString;
use objc2_ui_kit::{
    UIGraphicsPopContext, UIGraphicsPushContext, UIImage, UIImageConfiguration,
    UIImageSymbolConfiguration, UIImageSymbolScale, UIImageSymbolWeight,
};

/// Whether this system has a symbol of that name.
pub(super) fn exists(name: &str) -> bool {
    autoreleasepool(|_| UIImage::systemImageNamed(&NSString::from_str(name)).is_some())
}

/// The symbol in a box of `width` x `height` pixels, as the system draws it.
/// `None` when this system has no symbol of that name.
pub(super) fn draw(name: &str, width: u32, height: u32) -> Option<Pixels> {
    autoreleasepool(|_| {
        let (image, placed) = sized(name, width, height)?;
        bitmap(width, height, |context| {
            // UIKit draws with the origin at the top left, so the bitmap's
            // rows are turned over for it.
            CGContext::translate_ctm(Some(context), 0.0, f64::from(height));
            CGContext::scale_ctm(Some(context), 1.0, -1.0);
            let rect = CGRect::new(
                CGPoint::new(placed.x, placed.y),
                CGSize::new(placed.width, placed.height),
            );
            // SAFETY: the context is pushed and popped on this thread, around
            // one drawing call.
            unsafe { UIGraphicsPushContext(context) };
            image.drawInRect(rect);
            // SAFETY: as above.
            unsafe { UIGraphicsPopContext() };
        })
    })
}

/// The symbol at the box's point size, with where it goes in the box.
fn sized(name: &str, width: u32, height: u32) -> Option<(Retained<UIImage>, Placed)> {
    let within = (f64::from(width), f64::from(height));
    let configuration = UIImageSymbolConfiguration::configurationWithPointSize_weight_scale(
        POINT_SIZE_SHARE * within.0.min(within.1),
        UIImageSymbolWeight::Regular,
        UIImageSymbolScale::Medium,
    );
    let configuration: &UIImageConfiguration = &configuration;
    let image = UIImage::systemImageNamed_withConfiguration(
        &NSString::from_str(name),
        Some(configuration),
    )?;
    // SAFETY: nothing else has this image, which was made just above.
    let own = unsafe { image.size() };
    let placed = centered((own.width, own.height), within)?;
    Some((image, placed))
}
