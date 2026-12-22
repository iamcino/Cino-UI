//! Runs the checks of [`crate::prefs`] when Windows says a setting changed,
//! so an app that sits in the tray all day need not wake up to look.
//!
//! The listener is a hidden top-level window of its own on the UI thread:
//! Windows sends these messages to top-level windows only, and an app may be
//! in the tray before it has ever shown one. The app's event loop pumps it.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

type Check = dyn Fn();

thread_local! {
    static CHECKS: RefCell<Vec<Weak<Check>>> = const { RefCell::new(Vec::new()) };
}

/// Runs `check` after each change, for as long as the caller keeps it alive.
/// False: nothing tells about changes here, so the caller has to poll.
pub(crate) fn listen(check: &Rc<Check>) -> bool {
    let heard = start();
    if heard {
        add(check);
    }
    heard
}

fn add(check: &Rc<Check>) {
    CHECKS.with_borrow_mut(|checks| {
        checks.retain(|c| c.strong_count() > 0);
        checks.push(Rc::downgrade(check));
    });
}

#[cfg_attr(not(all(windows, feature = "windows")), allow(dead_code))]
fn run_checks() {
    // Taken out first: a check runs app code, which may start another watch.
    let live: Vec<_> =
        CHECKS.with_borrow(|checks| checks.iter().filter_map(Weak::upgrade).collect());
    for check in live {
        check();
    }
}

#[cfg(not(all(windows, feature = "windows")))]
fn start() -> bool {
    false
}

#[cfg(all(windows, feature = "windows"))]
use listener::start;

#[cfg(all(windows, feature = "windows"))]
mod listener {
    use std::cell::Cell;
    use std::time::Duration;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        ChangeWindowMessageFilterEx, CreateWindowExW, DefWindowProcW, RegisterClassW, MSGFLT_ALLOW,
        WM_DWMCOLORIZATIONCOLORCHANGED, WM_SETTINGCHANGE, WM_SYSCOLORCHANGE, WM_THEMECHANGED,
        WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
    };

    /// Dark mode, transparency and text size; contrast colours; contrast
    /// theme on or off; accent.
    const MESSAGES: [u32; 4] = [
        WM_SETTINGCHANGE,
        WM_SYSCOLORCHANGE,
        WM_THEMECHANGED,
        WM_DWMCOLORIZATIONCOLORCHANGED,
    ];

    /// One change sends many messages, some before the new value is stored:
    /// look once they have settled, and once more for a late value.
    const SETTLED: Duration = Duration::from_millis(100);
    const LATE: Duration = Duration::from_millis(1000);

    thread_local! {
        static WINDOW: Cell<HWND> = const { Cell::new(std::ptr::null_mut()) };
        static QUEUED: Cell<bool> = const { Cell::new(false) };
    }

    /// Creates this thread's listener once. It lives as long as the thread.
    pub(super) fn start() -> bool {
        if !WINDOW.get().is_null() {
            return true;
        }
        let class: Vec<u16> = "CinoUiSystemSettings\0".encode_utf16().collect();
        // SAFETY: NUL-terminated class name that outlives both calls, a window
        // procedure of the right signature, and no pointers handed over.
        let hwnd = unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let info = WNDCLASSW {
                lpfnWndProc: Some(procedure),
                hInstance: instance,
                lpszClassName: class.as_ptr(),
                ..std::mem::zeroed()
            };
            // Fails when another thread registered it: the class is there.
            RegisterClassW(&info);
            CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class.as_ptr(),
                std::ptr::null(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            )
        };
        if hwnd.is_null() {
            return false;
        }
        for message in MESSAGES {
            // An app running as administrator would otherwise not hear the
            // Settings app. All a message can do is cause a look.
            // SAFETY: our own live window; the last pointer may be null.
            unsafe {
                ChangeWindowMessageFilterEx(hwnd, message, MSGFLT_ALLOW, std::ptr::null_mut())
            };
        }
        WINDOW.set(hwnd);
        true
    }

    unsafe extern "system" fn procedure(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if MESSAGES.contains(&message) {
            queue();
        }
        // SAFETY: the arguments Windows passed in, unchanged.
        unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
    }

    /// Looks a little later, from the event loop: app code must not run
    /// inside the sender's call, and posting also wakes a sleeping loop.
    fn queue() {
        if QUEUED.replace(true) {
            return;
        }
        let posted = slint::invoke_from_event_loop(|| {
            slint::Timer::single_shot(SETTLED, || {
                QUEUED.set(false);
                super::run_checks();
            });
            slint::Timer::single_shot(LATE, super::run_checks);
        });
        if posted.is_err() {
            QUEUED.set(false);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetAncestor, IsWindow, IsWindowVisible, GA_PARENT,
        };

        #[test]
        fn the_listener_is_one_hidden_top_level_window() {
            assert!(start());
            let hwnd = WINDOW.get();
            assert!(start());
            assert_eq!(hwnd, WINDOW.get());
            // SAFETY: queries on this thread's own window.
            unsafe {
                assert_ne!(IsWindow(hwnd), 0);
                assert_eq!(IsWindowVisible(hwnd), 0);
                // A message-only window would have no desktop as its parent
                // and hear no broadcast.
                assert_eq!(
                    GetAncestor(hwnd, GA_PARENT),
                    windows_sys::Win32::UI::WindowsAndMessaging::GetDesktopWindow()
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn checks_run_until_their_owner_drops_them() {
        let runs = Rc::new(Cell::new(0));
        let check: Rc<Check> = {
            let runs = runs.clone();
            Rc::new(move || runs.set(runs.get() + 1))
        };
        add(&check);
        run_checks();
        assert_eq!(runs.get(), 1);
        drop(check);
        run_checks();
        assert_eq!(runs.get(), 1);
    }

    #[test]
    fn a_check_may_add_another() {
        let kept: Rc<RefCell<Vec<Rc<Check>>>> = Rc::default();
        let check: Rc<Check> = {
            let kept = kept.clone();
            Rc::new(move || {
                let new: Rc<Check> = Rc::new(|| {});
                add(&new);
                kept.borrow_mut().push(new);
            })
        };
        add(&check);
        run_checks();
        assert_eq!(kept.borrow().len(), 1);
    }
}
