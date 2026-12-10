//! The synchronous frame drawn when a window becomes key again.
//!
//! Upstream draws it on every activation after the first, to stop tab flicker
//! when switching between windows of a native tab group. On any other window
//! it only stalls the first visible frame behind a full synchronous draw, so
//! it is taken only for a window in a tab group.

use crate::window::MacWindowState;
use objc2::{msg_send, runtime::AnyObject};

/// The window's frame callback if it should draw synchronously on activation,
/// and `None` when it is not in a native tab group.
pub(crate) fn sync_frame(
    state: &mut MacWindowState,
) -> Option<Box<dyn FnMut(gpui::RequestFrameOptions)>> {
    // SAFETY: `native_window` is the window's live NSWindow.
    let in_native_tab_group = unsafe {
        let identifier: *mut AnyObject = msg_send![state.native_window, tabbingIdentifier];
        !identifier.is_null()
    };
    if in_native_tab_group {
        state.request_frame_callback.take()
    } else {
        None
    }
}
