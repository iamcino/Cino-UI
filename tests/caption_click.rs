#![cfg(all(windows, feature = "windows"))]

use cino_ui::windows::{apply_window_frame, FrameConfig};
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

// Exercise the installed subclass and real Win32 state, without a Slint
// callback, a fake zoom flag, foreground input, or a timing-dependent sleep.
#[test]
fn maximize_caption_click_zooms_and_restores() {
    unsafe {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            std::ptr::null(),
            WS_OVERLAPPEDWINDOW,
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

        // Control: this HWND can maximize through the ordinary system command.
        SendMessageW(hwnd, WM_SYSCOMMAND, SC_MAXIMIZE as usize, 0);
        assert_ne!(IsZoomed(hwnd), 0, "system-command control");
        SendMessageW(hwnd, WM_SYSCOMMAND, SC_RESTORE as usize, 0);
        assert_eq!(IsZoomed(hwnd), 0);

        let click = || {
            let mut rect = std::mem::zeroed();
            assert_ne!(GetClientRect(hwnd, &mut rect), 0);
            let dpi = windows_sys::Win32::UI::HiDpi::GetDpiForWindow(hwnd).max(96) as i32;
            let mut p = POINT {
                x: rect.right - 69 * dpi / 96,
                y: 22 * dpi / 96,
            };
            assert_ne!(ClientToScreen(hwnd, &mut p), 0);
            let pos = ((p.y as u32 & 0xffff) << 16 | (p.x as u32 & 0xffff)) as isize;
            let hit = SendMessageW(hwnd, WM_NCHITTEST, 0, pos);
            assert_eq!(hit, HTMAXBUTTON as isize);
            SendMessageW(hwnd, WM_NCLBUTTONDOWN, hit as usize, pos);
            SendMessageW(hwnd, WM_NCLBUTTONUP, hit as usize, pos);
            let mut msg = std::mem::zeroed();
            while PeekMessageW(&mut msg, hwnd, 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        };
        click();
        assert_ne!(IsZoomed(hwnd), 0, "maximize caption click must zoom");
        click();
        assert_eq!(IsZoomed(hwnd), 0, "second caption click must restore");
    }
}
