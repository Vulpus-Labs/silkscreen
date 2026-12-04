//! Showing the editor's mouse cursor.
//!
//! baseview applies a cursor only while it believes the pointer is inside
//! the view, which it learns from `mouseEntered:`. `AppKit` sends that only
//! when the pointer crosses into the view while its window is key, so a
//! plugin window that becomes key with the pointer already over it (open
//! it, then click in it) never hears it, and every cursor is dropped. On
//! macOS the host therefore also sets the cursor itself, on each pointer
//! event the view receives: one is proof the pointer is over it, or held
//! there in a drag.
//!
//! The DAW's window sets a cursor too: baseview passes each `mouseMoved:`
//! up to it after we have seen the event, and the window shows its arrow.
//! So the cursor is set twice: at once, and again when the run loop next
//! turns, after the event has gone up the chain.

use silkscreen::core::MouseCursor;

/// baseview's cursor for `cursor`.
pub(crate) fn baseview(cursor: MouseCursor) -> baseview::MouseCursor {
    match cursor {
        MouseCursor::Hand => baseview::MouseCursor::Hand,
        MouseCursor::Grabbing => baseview::MouseCursor::HandGrabbing,
        MouseCursor::Vertical => baseview::MouseCursor::NsResize,
        MouseCursor::Horizontal => baseview::MouseCursor::EwResize,
        MouseCursor::DiagonalNwSe => baseview::MouseCursor::NwseResize,
        MouseCursor::DiagonalNeSw => baseview::MouseCursor::NeswResize,
        MouseCursor::Text => baseview::MouseCursor::Text,
        _ => baseview::MouseCursor::Default,
    }
}

/// Show `cursor` now, the pointer being over the view. Only macOS needs
/// this; elsewhere baseview's own cursor is enough.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)] // AppKit FFI: NSCursor's class methods
pub(crate) fn show(cursor: MouseCursor) {
    use objc2::rc::Retained;
    use objc2::runtime::{NSObject, Sel};
    use objc2::{ClassType, msg_send, sel};
    use objc2_app_kit::NSCursor;
    use objc2_foundation::{NSArray, NSObjectNSDelayedPerforming, NSRunLoopCommonModes};

    /// One of `AppKit`'s undocumented cursors, as baseview loads them; the
    /// arrow if this macOS lacks it.
    fn private(name: Sel) -> Retained<NSCursor> {
        let class = NSCursor::class();
        // SAFETY: `respondsToSelector:` takes a selector and returns BOOL.
        let has: bool = unsafe { msg_send![class, respondsToSelector: name] };
        if !has {
            return NSCursor::arrowCursor();
        }
        // SAFETY: the selector names a class method taking nothing and
        // returning an autoreleased NSCursor.
        let raw: *mut NSCursor = unsafe { msg_send![class, performSelector: name] };
        // SAFETY: `raw` is null or a live NSCursor.
        unsafe { Retained::retain(raw) }.unwrap_or_else(NSCursor::arrowCursor)
    }

    #[allow(deprecated)] // the resize cursors: AppKit still has them
    let ns = match cursor {
        MouseCursor::Hand => NSCursor::pointingHandCursor(),
        MouseCursor::Grabbing => NSCursor::closedHandCursor(),
        MouseCursor::Vertical => NSCursor::resizeUpDownCursor(),
        MouseCursor::Horizontal => NSCursor::resizeLeftRightCursor(),
        MouseCursor::DiagonalNwSe => private(sel!(_windowResizeNorthWestSouthEastCursor)),
        MouseCursor::DiagonalNeSw => private(sel!(_windowResizeNorthEastSouthWestCursor)),
        MouseCursor::Text => NSCursor::IBeamCursor(),
        _ => NSCursor::arrowCursor(),
    };
    ns.set();
    // Again once this event is done (see the module docs). The run loop
    // retains `ns` until then; requests run in order, so the newest wins.
    // SAFETY: `set` takes no argument; the modes constant is AppKit's.
    unsafe {
        NSObject::cancelPreviousPerformRequestsWithTarget(&ns);
        let modes = NSArray::from_slice(&[NSRunLoopCommonModes]);
        ns.performSelector_withObject_afterDelay_inModes(sel!(set), None, 0.0, &modes);
    }
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn show(_: MouseCursor) {}
