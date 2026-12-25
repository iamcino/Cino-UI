//! Frameless window helpers for the chrome in `ui/chrome.slint` (winit
//! backend). Wire the callbacks of TitleBar / Sidebar / ResizeFrame to these.
//!
//! ```ignore
//! let w = ui.as_weak();
//! ui.on_drag_window(move || { if let Some(ui) = w.upgrade() { cino_ui::window::drag(ui.window()) } });
//! let w = ui.as_weak();
//! ui.on_resize_window(move |edge| { if let Some(ui) = w.upgrade() { cino_ui::window::resize(ui.window(), edge) } });
//! ```

use slint::winit_030::winit::window::ResizeDirection;
use slint::winit_030::WinitWindowAccessor;

/// Starts moving the window with the mouse (call on left button down).
pub fn drag(window: &slint::Window) {
    window.with_winit_window(|w| {
        let _ = w.drag_window();
    });
}

/// Starts resizing from an edge code of `ResizeEdge` / `ResizeFrame`:
/// 0 top, 1 bottom, 2 left, 3 right, 4 top-left, 5 top-right, 6 bottom-left,
/// 7 bottom-right.
pub fn resize(window: &slint::Window, edge: i32) {
    let direction = match edge {
        0 => ResizeDirection::North,
        1 => ResizeDirection::South,
        2 => ResizeDirection::West,
        3 => ResizeDirection::East,
        4 => ResizeDirection::NorthWest,
        5 => ResizeDirection::NorthEast,
        6 => ResizeDirection::SouthWest,
        _ => ResizeDirection::SouthEast,
    };
    window.with_winit_window(|w| {
        let _ = w.drag_resize_window(direction);
    });
}

/// Minimizes to the taskbar.
pub fn minimize(window: &slint::Window) {
    window.set_minimized(true);
}

/// Brings the window back (from the tray or minimized) and focuses it.
pub fn bring_to_front(window: &slint::Window) {
    let _ = window.show();
    window.set_minimized(false);
    window.with_winit_window(|w| w.focus_window());
}

/// The native Win32 window handle (`HWND` as isize), once the window exists.
pub fn win32_handle(window: &slint::Window) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    window
        .with_winit_window(|w| match w.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
            _ => None,
        })
        .flatten()
}

/// How many times a second the screen that shows the window draws anew, once the window
/// exists and if its driver says so.
pub fn refresh_rate(window: &slint::Window) -> Option<f32> {
    let milli = window.with_winit_window(|w| w.current_monitor()?.refresh_rate_millihertz())??;
    Some(milli as f32 / 1000.0)
}
