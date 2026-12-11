#![cfg(all(windows, feature = "windows"))]

use cino_ui::windows::{apply_window_frame, FrameConfig};
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

// Real framed HWNDs and native state, independent of shell focus and rendering.
#[test]
fn minimize_caption_click_minimizes_and_cancels() {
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
        let pack = |p: POINT| (((p.y as u32 & 0xffff) << 16) | (p.x as u32 & 0xffff)) as isize;
        let point = |offset| {
            let mut rect = std::mem::zeroed();
            assert_ne!(GetWindowRect(hwnd, &mut rect), 0);
            let dpi = windows_sys::Win32::UI::HiDpi::GetDpiForWindow(hwnd).max(96) as i32;
            POINT {
                x: rect.right - offset * dpi / 96,
                y: rect.top + 22 * dpi / 96,
            }
        };
        let drain = || {
            let mut msg = std::mem::zeroed();
            while PeekMessageW(&mut msg, hwnd, 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        };
        let down = || {
            let p = point(115);
            let hit = SendMessageW(hwnd, WM_NCHITTEST, 0, pack(p));
            assert_eq!(hit, HTMINBUTTON as isize);
            SendMessageW(hwnd, WM_NCLBUTTONDOWN, hit as usize, pack(p));
        };
        let up = |mut p: POINT| {
            assert_ne!(ScreenToClient(hwnd, &mut p), 0);
            SendMessageW(hwnd, WM_LBUTTONUP, 0, pack(p));
            drain();
        };
        // Control discriminates system command handling from caption dispatch.
        SendMessageW(hwnd, WM_SYSCOMMAND, SC_MINIMIZE as usize, 0);
        assert_ne!(IsIconic(hwnd), 0, "system-command control");
        SendMessageW(hwnd, WM_SYSCOMMAND, SC_RESTORE as usize, 0);
        assert_eq!(IsIconic(hwnd), 0);
        down();
        SendMessageW(hwnd, WM_NCLBUTTONUP, HTMINBUTTON as usize, pack(point(115)));
        drain();
        assert_ne!(IsIconic(hwnd), 0, "non-client release must minimize");
        SendMessageW(hwnd, WM_SYSCOMMAND, SC_RESTORE as usize, 0);
        assert_eq!(IsIconic(hwnd), 0, "restore after minimize");

        up(point(115));
        assert_eq!(IsIconic(hwnd), 0, "release without a press");
        down();
        up(POINT { x: -20, y: -20 });
        assert_eq!(IsIconic(hwnd), 0, "release outside cancels");
        down();
        up(point(69));
        assert_eq!(IsIconic(hwnd), 0, "release on maximize cancels minimize");
        assert_eq!(IsZoomed(hwnd), 0, "cross-button release must not maximize");
        down();
        SendMessageW(hwnd, WM_CANCELMODE, 0, 0);
        up(point(115));
        assert_eq!(IsIconic(hwnd), 0, "cancel mode cancels");
        down();
        ReleaseCapture();
        up(point(115));
        assert_eq!(IsIconic(hwnd), 0, "lost capture cancels");
        down();
        up(point(115));
        assert_ne!(
            IsIconic(hwnd),
            0,
            "client release after capture must minimize"
        );
        SendMessageW(hwnd, WM_SYSCOMMAND, SC_RESTORE as usize, 0);
        assert_eq!(IsIconic(hwnd), 0);

        // Close retains its existing system-command route.
        SendMessageW(hwnd, WM_SYSCOMMAND, SC_CLOSE as usize, 0);
        assert_eq!(IsWindow(hwnd), 0, "close still destroys the HWND");
    }
}
