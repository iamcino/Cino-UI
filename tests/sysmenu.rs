#![cfg(all(windows, feature = "windows"))]

use cino_ui::windows::{apply_window_frame, kit_window_style, FrameConfig};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn create(style: u32) -> HWND {
    unsafe {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            std::ptr::null(),
            style,
            100,
            100,
            800,
            600,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null(),
        );
        assert!(!hwnd.is_null());
        hwnd
    }
}

#[test]
fn kit_window_style_carries_system_menu_bits() {
    let style = kit_window_style(WS_POPUP as isize);
    for bit in [
        WS_SYSMENU,
        WS_MINIMIZEBOX,
        WS_MAXIMIZEBOX,
        WS_CAPTION,
        WS_THICKFRAME,
    ] {
        assert_ne!(style & bit as isize, 0, "missing style bit {bit:#x}");
    }
    // Existing bits are preserved, not replaced.
    assert_ne!(style & WS_POPUP as isize, 0);
}

#[test]
fn kit_frame_window_has_system_menu() {
    unsafe {
        let hwnd = create(WS_POPUP);
        struct Owned(HWND);
        impl Drop for Owned {
            fn drop(&mut self) {
                unsafe {
                    DestroyWindow(self.0);
                }
            }
        }
        let _owned = Owned(hwnd);
        apply_window_frame(hwnd as isize, FrameConfig::default()).unwrap();
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        assert_ne!(style & WS_SYSMENU as isize, 0);
        assert_ne!(style & WS_MINIMIZEBOX as isize, 0);
        assert_ne!(style & WS_MAXIMIZEBOX as isize, 0);
        let menu = GetSystemMenu(hwnd, 0);
        assert!(!menu.is_null(), "kit window must expose a system menu");
        // Native entries exist: Move/Size/Close.
        assert_ne!(GetMenuState(menu, SC_MOVE, MF_BYCOMMAND), u32::MAX);
        assert_ne!(GetMenuState(menu, SC_SIZE, MF_BYCOMMAND), u32::MAX);
        assert_ne!(GetMenuState(menu, SC_CLOSE, MF_BYCOMMAND), u32::MAX);
    }
}

#[test]
fn window_without_sysmenu_style_has_no_menu() {
    // Negative case: guards against a vacuous menu assertion above.
    unsafe {
        let hwnd = create(WS_POPUP);
        struct Owned(HWND);
        impl Drop for Owned {
            fn drop(&mut self) {
                unsafe {
                    DestroyWindow(self.0);
                }
            }
        }
        let _owned = Owned(hwnd);
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        assert_eq!(style & WS_SYSMENU as isize, 0);
        assert!(
            GetSystemMenu(hwnd, 0).is_null(),
            "no WS_SYSMENU must mean no system menu"
        );
    }
}
