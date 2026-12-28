//! Windows-only extras (feature `windows`).
//!
//! Window corners are rounded by a round-rect window region
//! (`CreateRoundRectRgn` + `SetWindowRgn`), radius 8 DIP scaled by the window
//! DPI. DWM rounding is still requested at HWND creation, but the region is
//! what rounds the corners on hosts where DWM rounds nothing (no hardware
//! GPU: VMs, basic display adapters).
//!
//! `FrameConfig::corners` (default `Classic`) can hand the corners to DWM
//! instead: `Smooth` always, `Auto` on Windows 11 with a hardware display
//! adapter. DWM then draws anti-aliased corners plus the Windows 11 shadow
//! and border, with no region.
//!
//! `FrameConfig::backdrop` / `set_window_backdrop` set the DWM backdrop for
//! Liquid Glass; `should_reduce_transparency` reads the OS accessibility
//! settings to detect Reduce Transparency preference.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Native frame geometry, in logical pixels. Keep caption geometry in sync
/// with TitleBar; `clickable` holds the controls inside the drag strip.
#[derive(Clone, Debug)]
pub struct FrameConfig {
    pub radius: i32,
    pub caption_height: i32,
    pub button_width: i32,
    /// Height of the caption buttons, pinned to the top edge. `0` (default)
    /// means the full `caption_height`, the 0.4 behavior. A unified title
    /// row (52) uses 36: below the buttons the strip stays a drag surface,
    /// so a click under the close glyph never closes the window.
    pub button_height: i32,
    /// Who rounds the corners. `Classic` (default) is the GDI region
    /// contract. `Smooth` hands them to DWM. `Auto` picks `Smooth` only
    /// where DWM can round: Windows 11 and a hardware display adapter.
    pub corners: CornerMode,
    /// Windows 11 DWM system backdrop (`None` default for Cinder; `ClearGlass`
    /// recommended for Liquid Glass — `CrystalAcrylic`, `Acrylic`, `Mica`,
    /// `Tabbed` also work). Use with `CornerMode::Smooth` or `Auto` so DWM
    /// owns the rounded frame.
    pub backdrop: BackdropMode,
    pub minimize: bool,
    pub maximize: bool,
    pub resizable: bool,
    /// No longer read: the strip drags inside these too. They were the loose
    /// bounds of a whole menu and took most of the strip with them. Use
    /// [`FrameConfig::clickable`], one rectangle per control.
    pub exclusions: Vec<[i32; 4]>,
    /// Controls inside the title row that take clicks instead of dragging the
    /// window: left, top, right, bottom. A negative left, or a right of 0 or
    /// less, counts from the window's right edge, so it holds while the window
    /// is resized. Resize edges and caption buttons win over these.
    pub clickable: Vec<[i32; 4]>,
    pub dark: bool,
}

/// Windows 11 DWM backdrop material.
///
/// `ClearGlass` and `CrystalAcrylic` use `SetWindowCompositionAttribute` so
/// the window stays truly see-through without Windows 11's ~80%-opaque
/// `DWMSBT_TRANSIENTWINDOW` luminosity coat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BackdropMode {
    #[default]
    None,
    Mica,
    Acrylic,
    Tabbed,
    /// Real-time clear glass blur (`ACCENT_ENABLE_BLURBEHIND`): see-through,
    /// zero grey luminosity fog, smooth during drag.
    ClearGlass,
    /// Custom low-alpha acrylic (`ACCENT_ENABLE_ACRYLICBLURBEHIND`).
    CrystalAcrylic,
}

impl BackdropMode {
    pub fn dwm_value(self) -> i32 {
        match self {
            BackdropMode::None | BackdropMode::ClearGlass | BackdropMode::CrystalAcrylic => {
                DWMSBT_NONE
            }
            BackdropMode::Mica => DWMSBT_MAINWINDOW,
            BackdropMode::Acrylic => DWMSBT_TRANSIENTWINDOW,
            BackdropMode::Tabbed => DWMSBT_TABBEDWINDOW,
        }
    }

    /// True when this mode uses legacy `SetWindowCompositionAttribute`
    /// (`WCA_ACCENT_POLICY`) rather than `DWMWA_SYSTEMBACKDROP_TYPE`.
    fn uses_accent_policy(self) -> bool {
        matches!(self, BackdropMode::ClearGlass | BackdropMode::CrystalAcrylic)
    }
}

/// Whether `WCA_ACCENT_POLICY` (`ACCENT_DISABLED`) must be sent *before*
/// `DWMWA_SYSTEMBACKDROP_TYPE` when transitioning from `prev` to `next`.
///
/// Sending `ACCENT_DISABLED` *after* `DWMWA_SYSTEMBACKDROP_TYPE` wipes out
/// Windows 11 Mica/Acrylic/Tabbed backdrops while `DwmSetWindowAttribute` still
/// returns `S_OK`, leaving the window completely transparent. Clearing it only
/// when leaving an accent-policy mode (or when the previous mode is unknown)
/// also avoids clobbering an active Mica backdrop on dark/light toggles.
fn should_clear_accent_before_dwm(prev: Option<BackdropMode>, next: BackdropMode) -> bool {
    !next.uses_accent_policy() && prev.is_none_or(BackdropMode::uses_accent_policy)
}

/// Whether an active `WCA_ACCENT_POLICY` blur (`ClearGlass` / `CrystalAcrylic`)
/// should be suspended because the window is hidden (e.g. in the system tray)
/// or minimized. Keeping legacy `SetWindowCompositionAttribute` blur surfaces
/// alive on hidden or minimized HWNDs can interfere with Windows 11 DWM/MPO
/// video composition in other apps.
fn should_suspend_accent_policy(mode: BackdropMode, visible: bool, iconic: bool) -> bool {
    mode.uses_accent_policy() && (!visible || iconic)
}

/// Corner strategy for a kit frame window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CornerMode {
    /// GDI round-rect region: aliased edge, no DWM shadow, works on every
    /// host including VMs and the basic display adapter.
    #[default]
    Classic,
    /// No region: DWM draws anti-aliased corners plus the Windows 11 shadow
    /// and border. Square corners where DWM rounds nothing (no GPU, Win10).
    Smooth,
    /// `Smooth` on Windows 11 with a hardware display adapter, else
    /// `Classic`. Decided once per window when the chrome is applied.
    Auto,
}

/// PCI vendors of virtual or fallback display adapters, where DWM does not
/// round windows: Microsoft (basic display, Hyper-V), VMware, VirtualBox,
/// Parallels, QEMU std VGA, Red Hat virtio-gpu.
const VIRTUAL_DISPLAY_VENDORS: [&str; 6] = ["1414", "15AD", "80EE", "1AB8", "1234", "1AF4"];

/// True when a display `DeviceID` (`PCI\VEN_10DE&DEV_...`) names a
/// hardware adapter. Non-PCI ids (remote sessions, indirect displays) and
/// the virtual vendors above count as no hardware GPU.
fn is_hardware_display(device_id: &str) -> bool {
    let id = device_id.to_ascii_uppercase();
    let Some(rest) = id.strip_prefix("PCI\\VEN_") else {
        return false;
    };
    let vendor = rest.get(..4).unwrap_or("");
    vendor.len() == 4 && !VIRTUAL_DISPLAY_VENDORS.contains(&vendor)
}

/// The primary display adapter is a hardware GPU (see `is_hardware_display`).
fn primary_display_is_hardware() -> bool {
    use windows_sys::Win32::Graphics::Gdi::{
        DISPLAY_DEVICE_PRIMARY_DEVICE, DISPLAY_DEVICEW, EnumDisplayDevicesW,
    };
    let mut index = 0;
    loop {
        // SAFETY: plain out-struct with its size set, as the API requires.
        let mut device: DISPLAY_DEVICEW = unsafe { std::mem::zeroed() };
        device.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
        if unsafe { EnumDisplayDevicesW(std::ptr::null(), index, &mut device, 0) } == 0 {
            return false;
        }
        if device.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE != 0 {
            let len = device.DeviceID.iter().position(|&c| c == 0).unwrap_or(device.DeviceID.len());
            return is_hardware_display(&String::from_utf16_lossy(&device.DeviceID[..len]));
        }
        index += 1;
    }
}

impl Default for FrameConfig {
    fn default() -> Self {
        Self {
            radius: CORNER_RADIUS_DIP,
            caption_height: 44,
            button_width: 46,
            button_height: 0,
            corners: CornerMode::Classic,
            backdrop: BackdropMode::None,
            minimize: true,
            maximize: true,
            resizable: true,
            exclusions: Vec::new(),
            clickable: Vec::new(),
            dark: false,
        }
    }
}

/// Style bits every kit frame window carries: the full overlapped set
/// (caption, system menu, thick frame, minimize/maximize boxes). The
/// frameless look comes from WM_NCCALCSIZE/NCPAINT suppression in the
/// subclass, not from stripping style bits, so Snap, resize borders and
/// the native system menu all stay available.
pub fn kit_window_style(style: isize) -> isize {
    use windows_sys::Win32::UI::WindowsAndMessaging::WS_OVERLAPPEDWINDOW;
    style | WS_OVERLAPPEDWINDOW as isize
}

/// Show the native system menu at a screen point and dispatch the chosen
/// command. Returns false when the window has no system menu (no
/// WS_SYSMENU), so callers can fall through to default handling.
/// Map a WM_SYSCOMMAND state command to its ShowWindow verb. winit does
/// not forward SC_RESTORE/SC_MAXIMIZE/SC_MINIMIZE to DefWindowProc, so a
/// posted sysmenu command would otherwise never change window state.
pub fn syscommand_show_verb(command: usize) -> Option<i32> {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    match command & 0xFFF0 {
        c if c == SC_RESTORE as usize => Some(SW_RESTORE),
        c if c == SC_MAXIMIZE as usize => Some(SW_MAXIMIZE),
        c if c == SC_MINIMIZE as usize => Some(SW_MINIMIZE),
        _ => None,
    }
}

/// System-menu item enablement for a window state. GetSystemMenu returns
/// a copy whose item states are only refreshed by DefWindowProc on
/// WM_INITMENUPOPUP, which winit does not forward; without this the copy
/// keeps its initial (normal-window) state forever, Restore stays greyed
/// after maximize, and its mnemonic is inert.
pub fn sysmenu_item_enabled(command: u32, zoomed: bool, iconic: bool) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    match command {
        c if c == SC_RESTORE => zoomed || iconic,
        c if c == SC_MAXIMIZE => !zoomed,
        c if c == SC_MINIMIZE => !iconic,
        c if c == SC_MOVE || c == SC_SIZE => !zoomed && !iconic,
        _ => true,
    }
}

fn show_system_menu(hwnd: windows_sys::Win32::Foundation::HWND, x: i32, y: i32) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        let menu = GetSystemMenu(hwnd, 0);
        if menu.is_null() {
            return false;
        }
        let zoomed = IsZoomed(hwnd) != 0;
        let iconic = IsIconic(hwnd) != 0;
        for command in [SC_RESTORE, SC_MOVE, SC_SIZE, SC_MINIMIZE, SC_MAXIMIZE] {
            let flags = if sysmenu_item_enabled(command, zoomed, iconic) {
                MF_BYCOMMAND | MF_ENABLED
            } else {
                MF_BYCOMMAND | MF_GRAYED
            };
            let _ = EnableMenuItem(menu, command, flags);
        }
        frame_trace(format!(
            "SYSMENU zoomed={zoomed} iconic={iconic} restore_enabled={}",
            sysmenu_item_enabled(SC_RESTORE, zoomed, iconic)
        ));
        let _ = SetForegroundWindow(hwnd);
        let command = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN,
            x,
            y,
            0,
            hwnd,
            std::ptr::null(),
        );
        frame_trace(format!("SYSMENU TrackPopupMenu -> {command:#x}"));
        if command != 0 {
            PostMessageW(hwnd, WM_SYSCOMMAND, command as usize, 0);
        }
        true
    }
}

/// Install native caption, Snap Layouts and resize semantics on the HWND's
/// owning UI thread. Repeated calls update the layout without adding a subclass.
/// Close commands follow winit's existing close-request route.
pub fn apply_window_frame(hwnd: isize, config: FrameConfig) -> Result<(), ChromeError> {
    apply_frame_core(hwnd, None, Some(config))
}

/// Apply an opt-in native frame after Slint has resolved its lazy HWND.
pub fn apply_frame_when_ready<C: slint::ComponentHandle + 'static>(ui: &C, config: FrameConfig) {
    use slint::winit_030::WinitWindowAccessor;
    let weak = ui.as_weak();
    let _ = slint::spawn_local(async move {
        let Some(ui) = weak.upgrade() else { return };
        if ui.window().winit_window().await.is_ok() {
            if let Some(hwnd) = crate::window::win32_handle(ui.window()) {
                let _ = apply_window_frame(hwnd, config);
            }
        }
    });
}

/// Per-window presentation state for `WindowFrame` in chrome.slint.
/// Hit codes are from the installed native hit-test, including the controls in the title row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameVisualState {
    pub native: bool,
    pub active: bool,
    pub maximized: bool,
    pub hover_hit: i32,
    pub pressed_hit: i32,
    /// DWM rounds this window's corners (`CornerMode::Smooth`, or `Auto` on
    /// Windows 11 with a hardware display). Map it to `WindowFrame.smooth` so
    /// `WindowShell` draws a square body and leaves the curve to DWM.
    pub smooth: bool,
}

impl FrameVisualState {
    fn observed(active: bool, maximized: bool, hit: i32, down: bool, smooth: bool) -> Self {
        Self {
            native: true,
            active,
            maximized,
            hover_hit: hit,
            pressed_hit: if down { hit } else { 0 },
            smooth,
        }
    }
}

/// Whether the frame applied to `hwnd` resolved to DWM-drawn corners.
fn frame_is_smooth(hwnd: HWND) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetPropW;
    // SAFETY: the property holds the FrameState Rc installed by
    // apply_window_chrome_with; the subclass keeps one strong count for the
    // window's lifetime, so a shared borrow on this thread is valid here.
    unsafe {
        let data = GetPropW(hwnd, FRAME_STATE_PROPERTY.as_ptr()) as *const FrameState;
        !data.is_null() && (*data).smooth.get()
    }
}

/// Bind one Slint window to the native frame and its presentation state.
/// Keep the returned timer alive until the window closes. The callback maps
/// config + state to the generated Slint `WindowFrame` property. Configuration
/// is fixed for this binding; drop/rebind to change caption geometry or flags.
/// The frame goes on again when Slint gives the component a new window.
/// A lazy HWND is retried; native failures are logged and leave Slint callbacks
/// usable (`native == false`). DWM hint failures never disable required clipping.
#[must_use = "keep the binding timer alive for the lifetime of the window"]
pub fn bind_frame<C: slint::ComponentHandle + 'static>(
    ui: &C,
    config: FrameConfig,
    mut changed: impl FnMut(&C, &FrameConfig, FrameVisualState) + 'static,
) -> slint::Timer {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetActiveWindow, GetAsyncKeyState, VK_LBUTTON,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, IsIconic, IsWindowVisible, IsZoomed, SendMessageW, WindowFromPoint,
        WM_NCHITTEST,
    };
    let weak = ui.as_weak();
    let timer = slint::Timer::default();
    let mut fitted = Fitted::default();
    let mut previous = None;
    let mut repaint = Repaint::default();
    changed(
        ui,
        &config,
        FrameVisualState {
            active: true,
            ..Default::default()
        },
    );
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(16),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let Some(raw) = crate::window::win32_handle(ui.window()) else {
                fitted = Fitted::default();
                return;
            };
            let hwnd = raw as HWND;
            if fitted.due(raw, || has_frame(hwnd)) {
                fitted.ok = apply_window_frame(raw, config.clone()).is_ok();
                repaint = Repaint::default();
            }
            let seen = unsafe { IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 };
            if repaint.due(seen) {
                ui.window().request_redraw();
            }
            if !fitted.ok {
                return;
            }
            // Skip cursor/hit-test polling while the window is hidden (tray)
            // or minimized so background windows stay idle.
            let state = unsafe {
                if !seen {
                    FrameVisualState::observed(false, false, 0, false, frame_is_smooth(hwnd))
                } else {
                    let mut point = POINT { x: 0, y: 0 };
                    let hit = if GetCursorPos(&mut point) != 0 && WindowFromPoint(point) == hwnd {
                        let position = ((point.y as u32 & 0xffff) << 16) | (point.x as u32 & 0xffff);
                        SendMessageW(hwnd, WM_NCHITTEST, 0, position as isize) as i32
                    } else {
                        0
                    };
                    FrameVisualState::observed(
                        GetActiveWindow() == hwnd,
                        IsZoomed(hwnd) != 0,
                        hit,
                        GetAsyncKeyState(VK_LBUTTON as i32) < 0,
                        frame_is_smooth(hwnd),
                    )
                }
            };
            if previous != Some(state) {
                changed(&ui, &config, state);
                previous = Some(state);
            }
        },
    );
    timer
}

/// Whether a window of Windows carries the frame of the kit.
fn has_frame(hwnd: HWND) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetPropW;
    // SAFETY: reads a property; a window that is gone has none.
    !unsafe { GetPropW(hwnd, FRAME_STATE_PROPERTY.as_ptr()) }.is_null()
}

/// The window the frame was put on last. An app may give its window back to Windows
/// while it rests in the tray; Slint then opens a new one, which needs the frame again.
#[derive(Default)]
struct Fitted {
    on: Option<isize>,
    ok: bool,
}

impl Fitted {
    /// Whether to put the frame on. A window that refused it is not asked twice. Windows
    /// may give a new window the number of an old one, so the frame itself is looked for.
    fn due(&mut self, window: isize, framed: impl FnOnce() -> bool) -> bool {
        let due = self.on != Some(window) || (self.ok && !framed());
        self.on = Some(window);
        due
    }
}

/// Slint draws the first frame while the window is still hidden, and Windows
/// may throw away what is drawn into a hidden window. Slint asks for no other
/// frame, so a window at rest could stay empty, which is see-through where its
/// background is `transparent`. This asks again once the window is seen: at
/// once, then twice more for a driver that is slow to take the new window.
#[derive(Default)]
struct Repaint {
    /// Ticks of 16 ms since the window came into sight.
    ticks: u32,
}

impl Repaint {
    const AT: [u32; 3] = [1, 8, 40];

    fn due(&mut self, seen: bool) -> bool {
        self.ticks = if seen { self.ticks.saturating_add(1) } else { 0 };
        Self::AT.contains(&self.ticks)
    }
}

// Numeric values are the Win32 HT* contract. Corners/edges take precedence,
// as in UDM; then the caption buttons, then the controls the app put in the row.
fn frame_hit_test(c: &FrameConfig, w: i32, h: i32, x: i32, y: i32, zoomed: bool) -> isize {
    if x < 0 || y < 0 || x >= w || y >= h {
        return 1;
    }
    if c.resizable && !zoomed {
        let l = x < 16;
        let r = x >= w - 16;
        let t = y < 16;
        let b = y >= h - 16;
        if t && l {
            return 13;
        }
        if t && r {
            return 14;
        }
        if b && l {
            return 16;
        }
        if b && r {
            return 17;
        }
        if y < 8 {
            return 12;
        }
        if y >= h - 8 {
            return 15;
        }
        if x < 8 {
            return 10;
        }
        if x >= w - 8 {
            return 11;
        }
    }
    if y >= c.caption_height {
        return 1;
    }
    let button_height = if c.button_height > 0 {
        c.button_height.min(c.caption_height)
    } else {
        c.caption_height
    };
    let client = c.clickable.iter().any(|&[left, top, right, bottom]| {
        let left = if left < 0 { w + left } else { left };
        let right = if right <= 0 { w + right } else { right };
        (left..right).contains(&x) && (top..bottom).contains(&y)
    });
    let strip = if client { 1 } else { 2 };
    if y >= button_height {
        return strip;
    }
    let bw = c.button_width.max(0);
    if x >= w - bw {
        return 20;
    }
    let mut slots = 1;
    if c.maximize {
        slots += 1;
        if x >= w - slots * bw {
            return 9;
        }
    }
    if c.minimize {
        slots += 1;
        if x >= w - slots * bw {
            return 8;
        }
    }
    // `exclusions` stay unread: they are coarse menu-cluster bounds and must
    // not swallow the whole strip (center-top probe returned HTCLIENT,
    // SC_MOVE never dispatched).
    strip
}

/// DWMNCRP_ENABLED: DWM renders the non-client area. Disabling it
/// (788d323, for the L8 shadow) is the prime suspect for dead edge-drag
/// and maximize in Jayce run21 (L4/L5), and the L8 shadow measurement
/// was METHOD-invalid (control also 999), so the shadow was never proven
/// a blocker. Tradeoff: the exterior DWM shadow may return; that is
/// accepted until a valid measurement says otherwise.
fn nc_rendering_policy() -> i32 {
    2
}

/// Kit-owned NC dispatch: map a frame hit code to the WM_SYSCOMMAND
/// wparam that starts the native modal size/move loop. Edge/caption
/// WM_NCLBUTTONDOWN otherwise falls through winit, which never posts
/// SC_SIZE/SC_MOVE, so synthetic and real drags die when DWM NC
/// routing is not driving them (L4/L5 dispatch-not-reached).
/// SC_SIZE low nibble is WMSZ_* (1=left..8=bottomright); SC_MOVE
/// carries HTCAPTION in the low nibble (0xF012 drag trick).
fn nc_dispatch_command(hit: usize) -> Option<usize> {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    Some(match hit {
        x if x == HTLEFT as usize => SC_SIZE as usize | 1,
        x if x == HTRIGHT as usize => SC_SIZE as usize | 2,
        x if x == HTTOP as usize => SC_SIZE as usize | 3,
        x if x == HTTOPLEFT as usize => SC_SIZE as usize | 4,
        x if x == HTTOPRIGHT as usize => SC_SIZE as usize | 5,
        x if x == HTBOTTOM as usize => SC_SIZE as usize | 6,
        x if x == HTBOTTOMLEFT as usize => SC_SIZE as usize | 7,
        x if x == HTBOTTOMRIGHT as usize => SC_SIZE as usize | 8,
        x if x == HTCAPTION as usize => SC_MOVE as usize | HTCAPTION as usize,
        _ => return None,
    })
}

fn frame_trace_enabled() -> bool {
    std::env::var_os("CINO_UI_FRAME_TRACE").is_some()
}

fn frame_trace(msg: String) {
    if frame_trace_enabled() {
        eprintln!("[cino-ui frame] {msg}");
    }
}

/// `CornerMode` to "DWM rounds, no region". The GPU probe runs only for
/// `Auto` on Windows 11.
fn resolve_smooth(mode: CornerMode, windows11: bool, hardware_gpu: impl FnOnce() -> bool) -> bool {
    match mode {
        CornerMode::Classic => false,
        CornerMode::Smooth => true,
        CornerMode::Auto => windows11 && hardware_gpu(),
    }
}

fn corner_preference(radius: i32) -> i32 {
    match radius {
        8 => 2,
        4 => 3,
        _ => 1,
    } // ROUND, ROUNDSMALL, DONOTROUND
}

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow, GetSystemMetricsForDpi};
use windows_sys::Win32::UI::WindowsAndMessaging::{SM_CXICON, SM_CXSMICON};

/// Why chrome was not applied. The window is already up. Callers log this
/// and continue. Nothing here aborts the process.
#[derive(Debug)]
#[must_use = "chrome errors are fail-open: log them, do not abort"]
pub enum ChromeError {
    /// No live HWND yet (not shown, or not a Win32 window).
    NoWindow,
    /// `DwmSetWindowAttribute` rejected the corner preference.
    Corner(i32),
    /// `DwmSetWindowAttribute` rejected the backdrop type.
    Backdrop(i32),
    /// The required native operation failed; the existing window stays usable.
    Native(&'static str),
}

impl std::fmt::Display for ChromeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ChromeError::NoWindow => write!(f, "no win32 window"),
            ChromeError::Corner(code) => write!(f, "dwm corner HRESULT {code}"),
            ChromeError::Backdrop(code) => write!(f, "dwm backdrop HRESULT {code}"),
            ChromeError::Native(op) => write!(f, "win32 {op} failed"),
        }
    }
}

/// Selects the winit backend with the Windows 11 round corner preference set
/// at HWND creation, so DWM reads `DWMWCP_ROUND` from the first frame on
/// hosts where DWM rounds windows at all. The window region applied by
/// `apply_chrome` is what makes the corners round everywhere, including
/// hosts where DWM rounds nothing (no hardware GPU).
///
/// With `renderer-femtovg-wgpu` the window is drawn through Direct3D 12, or on the CPU
/// where no graphics card takes it. `SLINT_BACKEND` and `WGPU_BACKEND` still win.
/// Without it a PC named by [`safe_renderer`] draws on the CPU. Must run before
/// the first Slint component is created; on failure Slint falls back to its
/// default.
pub fn select_backend() {
    use slint::winit_030::winit::platform::windows::{
        CornerPreference, WindowAttributesExtWindows,
    };
    let backend = || {
        slint::BackendSelector::new().with_winit_window_attributes_hook(|attrs| {
            attrs.with_corner_preference(CornerPreference::Round)
        })
    };
    #[cfg(feature = "renderer-femtovg-wgpu")]
    if std::env::var_os("SLINT_BACKEND").is_none() {
        let on_card = graphics().is_some_and(|card| backend().require_wgpu_30(card).select().is_ok());
        if on_card || backend().renderer_name("software".into()).select().is_ok() {
            return;
        }
    }
    if let Some(name) = safe_renderer() {
        // Fails in an app built without the software renderer.
        if backend().renderer_name(name.into()).select().is_ok() {
            return;
        }
    }
    let _ = backend().select();
}

/// The graphics card for an app with a `BackendSelector` of its own: pass it to
/// `require_wgpu_30`, and on `None` ask for the renderer `software`. [`select_backend`]
/// does both. The card is asked for through Direct3D 12 unless `WGPU_BACKEND` names
/// something else, and it has started when this returns, so a driver that cannot is
/// known before the window opens. `None` also for a card named by [`safe_renderer`]. All windows share it, and it stays until the program
/// ends. An app that rests in the tray takes [`graphics_when_shown`] instead.
#[cfg(feature = "renderer-femtovg-wgpu")]
pub fn graphics() -> Option<slint::wgpu_30::WGPUConfiguration> {
    use slint::wgpu_30::wgpu::Backends;
    if safe_renderer().is_some() {
        return None;
    }
    crate::gpu::open(Backends::from_env().unwrap_or(Backends::DX12), std::env::var_os("SLINT_WGPU_CPU").is_some())
}

/// As [`graphics`], but the card starts with each window and is given back when the window
/// goes, for an app that rests in the tray. Pass it to `require_wgpu_30`. Create the
/// component when its window is first opened: Slint makes the window of a hidden one too,
/// as soon as the event loop runs, and the card starts with it. A driver that
/// does not start is found out only then: showing the window or running the event loop
/// returns an error. Ask [`safe_renderer`] first: on a name, take that renderer instead.
/// See the chapter on the tray in `docs/windows.en.md`.
#[cfg(feature = "renderer-femtovg-wgpu")]
pub fn graphics_when_shown() -> slint::wgpu_30::WGPUConfiguration {
    use slint::wgpu_30::{wgpu::Backends, WGPUConfiguration, WGPUSettings};
    let mut settings = WGPUSettings::default();
    settings.backends = Backends::from_env().unwrap_or(Backends::DX12);
    WGPUConfiguration::Automatic(settings)
}

/// The renderer to ask for on this PC, or `None` to leave the choice to Slint.
///
/// It names cards that draw wrong without an error, so that Slint cannot fall back by
/// itself. The app needs Slint's `renderer-software`.
///
/// With `renderer-femtovg-wgpu`: `Some("software")` where the first card is Intel's with a
/// driver older than 31.0.101.3000, as for the graphics up to the tenth generation of its
/// processors. A window was seen squeezed to the left there, with an empty strip at its
/// right side: 440 pixels drawn as if they were 512. `None` when `WGPU_BACKEND` is set.
///
/// With OpenGL (`renderer-femtovg`): `Some("software")` where a screen runs on the graphics of AMD's Phoenix and
/// Hawk Point processors (Radeon 740M, 760M, 780M). Such windows were seen to stay empty
/// there (780M, Ryzen 7 7840HS). Direct3D 12 and Vulkan do work on them, and of other AMD
/// graphics the same is not known.
///
/// Always `None` when `SLINT_BACKEND` is set: whoever names a renderer gets it.
///
/// [`select_backend`] asks this already. An app with a `BackendSelector` of its
/// own passes the name to `renderer_name`.
pub fn safe_renderer() -> Option<&'static str> {
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayDevicesW, DISPLAY_DEVICEW, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP,
    };
    if std::env::var_os("SLINT_BACKEND").is_some() {
        return None;
    }
    if cfg!(feature = "renderer-femtovg-wgpu") {
        let named = std::env::var_os("WGPU_BACKEND").is_some();
        return (!named && first_card_squeezes()).then_some("software");
    }
    (0..)
        .map_while(|index| {
            let mut device = DISPLAY_DEVICEW {
                cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            // SAFETY: the pointer is to a local whose size is set.
            let found = unsafe { EnumDisplayDevicesW(std::ptr::null(), index, &mut device, 0) };
            (found != 0).then_some(device)
        })
        .filter(|device| device.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP != 0)
        .any(|device| {
            leaves_windows_empty(&String::from_utf16_lossy(&device.DeviceID))
        })
        .then_some("software")
}

/// Asks DXGI for the card Slint would take, without starting its driver.
#[cfg(feature = "renderer-femtovg-wgpu")]
fn first_card_squeezes() -> bool {
    use ::windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIDevice, IDXGIFactory1};
    use ::windows::core::Interface;
    // SAFETY: COM objects that count their owners, used on this thread only.
    unsafe {
        let Ok(adapter) = CreateDXGIFactory1::<IDXGIFactory1>().and_then(|dxgi| dxgi.EnumAdapters1(0)) else {
            return false;
        };
        let driver = adapter.CheckInterfaceSupport(&IDXGIDevice::IID).ok();
        adapter.GetDesc1().is_ok_and(|card| squeezes_windows(card.VendorId, driver))
    }
}

#[cfg(not(feature = "renderer-femtovg-wgpu"))]
fn first_card_squeezes() -> bool {
    false
}

/// `driver` is a version of four numbers, 16 bits each. Intel's drivers for its older
/// graphics end at 31.0.101.2xxx, those for the newer ones went on from 31.0.101.3xxx.
#[cfg_attr(not(feature = "renderer-femtovg-wgpu"), allow(dead_code))]
fn squeezes_windows(vendor: u32, driver: Option<i64>) -> bool {
    const INTEL: u32 = 0x8086;
    const FIRST_GOOD: i64 = 31 << 48 | 101 << 16 | 3000;
    vendor == INTEL && driver.is_none_or(|driver| driver < FIRST_GOOD)
}

/// Phoenix 1 and 2, Hawk Point 1 and 2, by PCI id. The name would not do: some
/// drivers say only "AMD Radeon(TM) Graphics".
fn leaves_windows_empty(device_id: &str) -> bool {
    let id = device_id.to_ascii_uppercase();
    id.contains("VEN_1002")
        && ["DEV_15BF", "DEV_15C8", "DEV_1900", "DEV_1901"]
            .iter()
            .any(|chip| id.contains(chip))
}

/// Applies the window chrome as soon as the winit window exists. Slint
/// creates the HWND lazily once the event loop runs, so at the first
/// `show()` there may be no HWND yet and a direct `apply_chrome` call is a
/// no-op. This calls it immediately, then again once the winit window
/// resolves, plus two bounded timer retries: on a slow first frame even the
/// deferred call can land before the HWND exists, and without a retry the
/// window would keep square corners (and backend clip bleed) with no region
/// for the rest of its life. Call after `show()`, and again after showing
/// it from the tray.
pub fn apply_chrome_when_ready(ui: &(impl slint::ComponentHandle + 'static)) {
    use slint::winit_030::WinitWindowAccessor;
    let _ = apply_chrome(ui.window(), None);
    let weak = ui.as_weak();
    let _ = slint::spawn_local(async move {
        let Some(ui) = weak.upgrade() else { return };
        if ui.window().winit_window().await.is_ok() {
            let _ = apply_chrome(ui.window(), None);
        }
    });
    retry_chrome(ui.as_weak(), 2);
}

/// Bounded re-application for a slow first frame. Stops at the first success
/// (or when the component is gone); never polls forever.
fn retry_chrome<C>(weak: slint::Weak<C>, attempts: u8)
where
    C: slint::ComponentHandle + 'static,
{
    if attempts == 0 {
        return;
    }
    slint::Timer::single_shot(std::time::Duration::from_millis(200), move || {
        let done = weak
            .upgrade()
            .map(|ui| apply_chrome(ui.window(), None).is_ok())
            .unwrap_or(true);
        if !done {
            retry_chrome(weak, attempts - 1);
        }
    });
}

/// Frameless-window chrome, and (when `icon_resource` is the id of an icon
/// embedded with a .rc file, usually 1) the title-bar/taskbar icons at the
/// sizes Windows wants at this DPI, so they are never scaled. Call after
/// `show()`, and again after showing it from the tray. Prefer
/// `apply_chrome_when_ready` (plus `select_backend` before component
/// creation) so the chrome lands even when the HWND does not exist yet.
///
/// Fail-open: a missing HWND or required Win32 setup failure returns `Err`.
/// Rejected DWM hints are logged and never prevent GDI clipping.
/// The window stays up. The corners are cut by an 8px window region that
/// follows the arc of the 1px shell border Slint draws (`Theme.r-window`).
/// `DWMWCP_ROUND` stays as the corner preference and keeps taskbar
/// thumbnails sane. The backdrop type is `DWMSBT_NONE` (unless an earlier `apply_window_frame` set
/// `FrameConfig.backdrop`). Mica would paint behind the corner cut. The window background stays opaque
/// (`Theme.window-bg`); do not rely on a transparent window background
/// for the corners.
pub fn apply_chrome(window: &slint::Window, icon_resource: Option<u16>) -> Result<(), ChromeError> {
    let Some(hwnd) = crate::window::win32_handle(window) else {
        return fail(ChromeError::NoWindow);
    };
    apply_window_chrome_with(hwnd, icon_resource)
}

/// Corner preference and backdrop on an HWND the caller already holds.
/// `0` is not a window: returns `Err` and does not call DWM.
pub fn apply_window_chrome(hwnd: isize) -> Result<(), ChromeError> {
    apply_window_chrome_with(hwnd, None)
}

/// `apply_window_chrome` plus the optional title-bar icon resource.
/// A missing icon or rejected DWM hint is logged and skipped. Required
/// Win32 setup failures return `Err`; the existing window stays usable.
pub fn apply_window_chrome_with(
    hwnd: isize,
    icon_resource: Option<u16>,
) -> Result<(), ChromeError> {
    apply_frame_core(hwnd, icon_resource, None)
}

fn apply_frame_core(
    hwnd: isize,
    icon_resource: Option<u16>,
    config: Option<FrameConfig>,
) -> Result<(), ChromeError> {
    if hwnd == 0
        || unsafe { windows_sys::Win32::UI::WindowsAndMessaging::IsWindow(hwnd as HWND) } == 0
    {
        return fail(ChromeError::NoWindow);
    }
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_NCRENDERING_POLICY,
        DWMWA_SYSTEMBACKDROP_TYPE,
        DWMWA_WINDOW_CORNER_PREFERENCE,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::SetWindowSubclass;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        LoadImageW, SendMessageW, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, WM_SETICON,
    };
    // Compile-time only. A windows-sys bump that renumbers these attributes
    // fails the build here. These are not a runtime DWM failure path.
    const _: () = assert!(DWMWA_SYSTEMBACKDROP_TYPE == 38);
    const _: () = assert!(DWMWA_WINDOW_CORNER_PREFERENCE == 33);

    let hwnd = hwnd as HWND;
    // SAFETY: `hwnd` is either the live window of this process or an explicit
    // probe value. Every pointer passed points at a local of the size given.
    // A rejected call returns HRESULT and does not unwind.
    unsafe {
        if let Some(id) = icon_resource {
            let dpi = GetDpiForWindow(hwnd);
            let module = GetModuleHandleW(std::ptr::null());
            for (kind, metric) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
                let size = GetSystemMetricsForDpi(metric, dpi);
                let icon = LoadImageW(
                    module,
                    id as usize as *const u16,
                    IMAGE_ICON,
                    size,
                    size,
                    LR_DEFAULTCOLOR,
                );
                if icon.is_null() {
                    eprintln!("window chrome fail-open: icon {id} kind {kind} not loaded");
                } else {
                    SendMessageW(hwnd, WM_SETICON, kind as usize, icon as isize);
                }
            }
        }
        // The subclass keeps the region in step with every size and DPI
        // change. The same id updates in place when chrome is applied again
        // (tray show); DefSubclassProc keeps winit's proc in the chain.
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetPropW, SetPropW};
        let mut data = GetPropW(hwnd, FRAME_STATE_PROPERTY.as_ptr()) as usize;
        if data == 0 {
            data = Rc::into_raw(Rc::new(FrameState {
                region_key: Cell::new(None),
                caption_pressed: Cell::new(0),
                config: RefCell::new(None),
                radius: Cell::new(CORNER_RADIUS_DIP),
                corners: Cell::new(CornerMode::Classic),
                backdrop: Cell::new(BackdropMode::None),
                dark: Cell::new(false),
                accent_suspended: Cell::new(false),
                smooth: Cell::new(false),
            })) as usize;
            // GetWindowSubclass is absent as a named export in comctl32 v5.
            // A window property locates the same dwRefData allocation without
            // requiring every consumer/test harness to embed a v6 manifest.
            if SetPropW(hwnd, FRAME_STATE_PROPERTY.as_ptr(), data as *mut _) == 0 {
                drop(Rc::from_raw(data as *const FrameState));
                return fail(ChromeError::Native("SetPropW"));
            }
            if SetWindowSubclass(hwnd, Some(corners_subclass_proc), CORNERS_SUBCLASS_ID, data) == 0
            {
                drop(Rc::from_raw(data as *const FrameState));
                windows_sys::Win32::UI::WindowsAndMessaging::RemovePropW(
                    hwnd,
                    FRAME_STATE_PROPERTY.as_ptr(),
                );
                return fail(ChromeError::Native("SetWindowSubclass"));
            }
        }
        Rc::increment_strong_count(data as *const FrameState);
        let state = Rc::from_raw(data as *const FrameState);
        if let Some(config) = config {
            state.radius.set(config.radius.clamp(0, 32767));
            state.corners.set(config.corners);
            state.backdrop.set(config.backdrop);
            state.dark.set(config.dark);
            *state.config.borrow_mut() = Some(config);
            use windows_sys::Win32::Foundation::{GetLastError, SetLastError};
            use windows_sys::Win32::UI::WindowsAndMessaging::*;
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            SetLastError(0);
            let previous = SetWindowLongPtrW(hwnd, GWL_STYLE, kit_window_style(style));
            if previous == 0 && GetLastError() != 0 {
                state.config.replace(None);
                return fail(ChromeError::Native("SetWindowLongPtrW"));
            }
            let _ = SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }

        // Slint creates the winit window with `transparent: true`, and winit
        // enables blur-behind with an empty region. For Classic GDI-clipped
        // opaque windows, disable blur-behind; for Smooth/Auto windows keep
        // DWM composition intact and use DwmExtendFrameIntoClientArea so
        // runtime switching between Cinder and Liquid Glass never turns black.
        let backdrop_mode = state.backdrop.get();
        let mode = state.corners.get();
        // Always clear winit's empty-region DwmEnableBlurBehindWindow first:
        // leaving it enabled conflicts with Windows 11 DWMWA_SYSTEMBACKDROP_TYPE
        // (Mica/Acrylic/Tabbed) and flattens Mica to solid grey.
        disable_blur_behind(hwnd);
        if backdrop_mode != BackdropMode::None {
            extend_frame_into_client_area(hwnd, true);
        } else if mode != CornerMode::Classic {
            extend_frame_into_client_area(hwnd, false);
        }

        // The round corner preference, read from the first frame on hosts
        // where DWM rounds windows. The region below is what rounds the
        // corners everywhere else. The preference also keeps taskbar
        // thumbnails sane.
        let round = if mode == CornerMode::Classic {
            corner_preference(state.radius.get())
        } else {
            2 // DWMWCP_ROUND: smooth corners are DWM's alone.
        };
        let corner = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &round as *const _ as *const _,
            std::mem::size_of_val(&round) as u32,
        );
        // The corner preference only exists on Windows 11, so its HRESULT
        // doubles as the OS check for `Auto`.
        state.smooth.set(resolve_smooth(mode, corner == 0, primary_display_is_hardware));
        // DWM non-client rendering stays ENABLED: disabling it to remove
        // the exterior shadow is the prime suspect for dead edge-drag and
        // maximize (L4/L5), and the L8 shadow measurement was invalid.
        // The shadow may return; system menu, Snap and resize borders
        // need DWM NC handling alive.
        let nc_policy = nc_rendering_policy();
        let nc = DwmSetWindowAttribute(
            hwnd,
            DWMWA_NCRENDERING_POLICY as u32,
            &nc_policy as *const _ as *const _,
            std::mem::size_of_val(&nc_policy) as u32,
        );
        // No visible border line.
        let border_color = DWMWA_COLOR_NONE;
        let border = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as u32,
            &border_color as *const _ as *const _,
            std::mem::size_of_val(&border_color) as u32,
        );
        let backdrop_value = backdrop_mode.dwm_value();
        let backdrop = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE as u32,
            &backdrop_value as *const _ as *const _,
            std::mem::size_of_val(&backdrop_value) as u32,
        );
        if backdrop_mode.uses_accent_policy() {
            let visible = windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible(hwnd) != 0;
            let iconic = windows_sys::Win32::UI::WindowsAndMessaging::IsIconic(hwnd) != 0;
            if should_suspend_accent_policy(backdrop_mode, visible, iconic) {
                set_accent_policy(hwnd, ACCENT_DISABLED, 0, 0);
                state.accent_suspended.set(true);
            } else {
                apply_accent_policy_for_mode(hwnd, backdrop_mode, state.dark.get());
                state.accent_suspended.set(false);
            }
        } else {
            state.accent_suspended.set(false);
        }
        // GDI clipping must never be gated by a best-effort DWM attribute.
        update_corner_region(hwnd, &state, true);
        for (attribute, result) in [
            ("corner", corner),
            ("border", border),
            ("backdrop", backdrop),
            ("nc-rendering", nc),
        ] {
            if result != 0 {
                eprintln!("window chrome fail-open: dwm {attribute} HRESULT {result}");
            }
        }
    }
    Ok(())
}

/// `DWM_BLURBEHIND` flags. `DWM_BB_ENABLE` alone, with `fEnable` false, clears
/// the blur-behind state winit installed for a transparent window.
const DWM_BB_ENABLE: u32 = 1;

#[repr(C, packed(1))]
struct BlurBehind {
    dw_flags: u32,
    f_enable: i32,
    h_rgn_blur: isize,
    f_transition_on_maximized: i32,
}

fn blur_behind_off() -> (u32, i32) {
    (DWM_BB_ENABLE, 0)
}

fn disable_blur_behind(hwnd: HWND) {
    // Edition 2024 requires the extern block itself to be unsafe.
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmEnableBlurBehindWindow(hwnd: HWND, blur: *const BlurBehind) -> i32;
    }
    let (flags, enable) = blur_behind_off();
    let blur = BlurBehind {
        dw_flags: flags,
        f_enable: enable,
        h_rgn_blur: 0,
        f_transition_on_maximized: 0,
    };
    unsafe {
        let _ = DwmEnableBlurBehindWindow(hwnd, &blur);
    }
}

#[repr(C)]
struct Margins {
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
}

fn extend_frame_into_client_area(hwnd: HWND, all: bool) {
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmExtendFrameIntoClientArea(hwnd: HWND, pmar_inset: *const Margins) -> i32;
    }
    let v = if all { -1 } else { 0 };
    let margins = Margins { left: v, right: v, top: v, bottom: v };
    unsafe {
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
    }
}

#[repr(C)]
struct AccentPolicy {
    accent_state: i32,
    accent_flags: i32,
    gradient_color: u32,
    animation_id: i32,
}

#[repr(C)]
struct WindowCompositionAttribData {
    attrib: u32,
    pv_data: *mut std::ffi::c_void,
    cb_data: usize,
}

const WCA_ACCENT_POLICY: u32 = 19;
const ACCENT_DISABLED: i32 = 0;
const ACCENT_ENABLE_BLURBEHIND: i32 = 3;
const ACCENT_ENABLE_ACRYLICBLURBEHIND: i32 = 4;

fn set_accent_policy(hwnd: HWND, accent_state: i32, accent_flags: i32, gradient_color: u32) {
    use windows_sys::Win32::System::LibraryLoader::{
        GetModuleHandleW, GetProcAddress, LoadLibraryW,
    };
    let lib: Vec<u16> = "user32.dll\0".encode_utf16().collect();
    unsafe {
        let mut user32 = GetModuleHandleW(lib.as_ptr());
        if user32.is_null() {
            user32 = LoadLibraryW(lib.as_ptr());
        }
        if user32.is_null() {
            return;
        }
        let proc = GetProcAddress(user32, c"SetWindowCompositionAttribute".as_ptr() as *const u8);
        let Some(proc) = proc else { return };
        let set_wca: unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> i32 =
            std::mem::transmute(proc);
        let mut policy = AccentPolicy {
            accent_state,
            accent_flags,
            gradient_color,
            animation_id: 0,
        };
        let mut data = WindowCompositionAttribData {
            attrib: WCA_ACCENT_POLICY,
            pv_data: (&mut policy as *mut AccentPolicy).cast(),
            cb_data: std::mem::size_of::<AccentPolicy>(),
        };
        let _ = set_wca(hwnd, &mut data);
    }
}

fn apply_accent_policy_for_mode(hwnd: HWND, mode: BackdropMode, dark: bool) {
    match mode {
        BackdropMode::ClearGlass => {
            set_accent_policy(hwnd, ACCENT_ENABLE_BLURBEHIND, 0, 0);
        }
        BackdropMode::CrystalAcrylic => {
            // 0xAABBGGRR: ultra-low alpha so desktop/windows behind remain clearly visible.
            let tint = if dark { 0x10_140e0a } else { 0x1a_ffffff };
            set_accent_policy(hwnd, ACCENT_ENABLE_ACRYLICBLURBEHIND, 2, tint);
        }
        _ => {
            set_accent_policy(hwnd, ACCENT_DISABLED, 0, 0);
        }
    }
}

/// Suspends `WCA_ACCENT_POLICY` blur while `hwnd` is hidden (e.g. minimized to
/// tray) or minimized, and restores it as soon as the window becomes visible
/// again. Prevents hidden Liquid Glass windows from holding DWM blur surfaces
/// that can stall hardware video overlays in other apps.
unsafe fn sync_accent_policy_visibility(hwnd: HWND, state: &FrameState) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible};
    let mode = state.backdrop.get();
    if !mode.uses_accent_policy() {
        state.accent_suspended.set(false);
        return;
    }
    let visible = unsafe { IsWindowVisible(hwnd) } != 0;
    let iconic = unsafe { IsIconic(hwnd) } != 0;
    if should_suspend_accent_policy(mode, visible, iconic) {
        if !state.accent_suspended.get() {
            set_accent_policy(hwnd, ACCENT_DISABLED, 0, 0);
            state.accent_suspended.set(true);
        }
    } else if state.accent_suspended.get() {
        apply_accent_policy_for_mode(hwnd, mode, state.dark.get());
        state.accent_suspended.set(false);
    }
}

/// Updates the Windows 11 DWM backdrop (`ClearGlass` / `CrystalAcrylic` /
/// `Tabbed` / `Acrylic` / `Mica` / `None`) and dark-mode hint at runtime without
/// disabling DWM alpha composition.
pub fn set_window_backdrop(
    window: &slint::Window,
    mode: BackdropMode,
    dark: bool,
) -> Result<(), ChromeError> {
    let Some(hwnd) = crate::window::win32_handle(window) else {
        return fail(ChromeError::NoWindow);
    };
    let hwnd = hwnd as HWND;
    if unsafe { windows_sys::Win32::UI::WindowsAndMessaging::IsWindow(hwnd) } == 0 {
        return fail(ChromeError::NoWindow);
    }
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetPropW, SetWindowPos, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SWP_NOZORDER,
    };
    const DWMWA_USE_IMMERSIVE_DARK_MODE_ATTR: u32 = 20;
    unsafe {
        let data = GetPropW(hwnd, FRAME_STATE_PROPERTY.as_ptr()) as *const FrameState;
        let prev_mode = if !data.is_null() {
            let prev = (*data).backdrop.get();
            (*data).backdrop.set(mode);
            (*data).dark.set(dark);
            Some(prev)
        } else {
            None
        };
        // Clear legacy DwmEnableBlurBehindWindow and WCA blur *before* applying
        // DWMWA_SYSTEMBACKDROP_TYPE: leaving either active overrides or wipes
        // out Windows 11 Mica/Acrylic/Tabbed while DwmSetWindowAttribute still
        // reports S_OK.
        if !mode.uses_accent_policy() {
            disable_blur_behind(hwnd);
        }
        if should_clear_accent_before_dwm(prev_mode, mode) {
            set_accent_policy(hwnd, ACCENT_DISABLED, 0, 0);
            if mode != BackdropMode::None {
                let none = DWMSBT_NONE;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_SYSTEMBACKDROP_TYPE as u32,
                    &none as *const _ as *const _,
                    std::mem::size_of_val(&none) as u32,
                );
            }
        }
        // Keep the DWM client frame extended on smooth DWM windows even when
        // switching back to BackdropMode::None: WindowShell is opaque in solid
        // Cinder, so avoiding MARGINS -1 <-> 0 eliminates the black flash.
        let smooth_dwm = !data.is_null() && (*data).smooth.get();
        let mode_changed = prev_mode != Some(mode);
        extend_frame_into_client_area(hwnd, mode != BackdropMode::None || smooth_dwm);
        let dark_val: i32 = if dark { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE_ATTR,
            &dark_val as *const _ as *const _,
            std::mem::size_of_val(&dark_val) as u32,
        );
        let backdrop_value = mode.dwm_value();
        let hr = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE as u32,
            &backdrop_value as *const _ as *const _,
            std::mem::size_of_val(&backdrop_value) as u32,
        );
        if mode.uses_accent_policy() {
            let visible = windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible(hwnd) != 0;
            let iconic = windows_sys::Win32::UI::WindowsAndMessaging::IsIconic(hwnd) != 0;
            if should_suspend_accent_policy(mode, visible, iconic) {
                set_accent_policy(hwnd, ACCENT_DISABLED, 0, 0);
                if !data.is_null() {
                    (*data).accent_suspended.set(true);
                }
            } else {
                apply_accent_policy_for_mode(hwnd, mode, dark);
                if !data.is_null() {
                    (*data).accent_suspended.set(false);
                }
            }
        } else if !data.is_null() {
            (*data).accent_suspended.set(false);
        }
        if mode_changed || !smooth_dwm {
            let _ = SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
        if hr != 0 {
            return fail(ChromeError::Backdrop(hr));
        }
    }
    Ok(())
}

const CORNERS_SUBCLASS_ID: usize = 0x5947_1234;
const FRAME_STATE_PROPERTY: &[u16] = &[
    67, 105, 110, 111, 85, 73, 46, 70, 114, 97, 109, 101, 46, 83, 116, 97, 116, 101, 0,
];

/// `DWM_SYSTEMBACKDROP_TYPE` constants.
const DWMSBT_NONE: i32 = 1;
const DWMSBT_MAINWINDOW: i32 = 2;
const DWMSBT_TRANSIENTWINDOW: i32 = 3;
const DWMSBT_TABBEDWINDOW: i32 = 4;

/// Corner radius in device-independent pixels. Matches the Windows 11 window
/// radius (`DWMWCP_ROUND`) and `Theme.r-window`, so the region cut follows the
/// arc of the 1px shell border Slint draws.
const CORNER_RADIUS_DIP: i32 = 8;

/// What the current window region was built for, to rebuild it only when the
/// window size, DPI or maximized state actually changed. `SetWindowRgn` itself
/// sends `WM_WINDOWPOSCHANGED`, so this also stops the update re-entering.
/// `ox`/`oy` is where the visible window starts inside the window rect and
/// `width`/`height` is the visible size: on hosts where DWM pads
/// `GetWindowRect` with invisible borders, the arcs must center on the
/// visible corners, not the padded rect. Where both agree (VMs, basic
/// display) the offsets are zero and the size is the rect size.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct RegionKey {
    ox: i32,
    oy: i32,
    width: i32,
    height: i32,
    dpi: u32,
    zoomed: bool,
}

struct FrameState {
    caption_pressed: Cell<usize>,
    region_key: Cell<Option<RegionKey>>,
    config: RefCell<Option<FrameConfig>>,
    radius: Cell<i32>,
    /// `FrameConfig::corners` as requested.
    corners: Cell<CornerMode>,
    /// Active Windows 11 DWM backdrop mode.
    backdrop: Cell<BackdropMode>,
    /// Current dark-mode hint for restoring `CrystalAcrylic` tint.
    dark: Cell<bool>,
    /// True while `WCA_ACCENT_POLICY` blur is suspended for a hidden/minimized HWND.
    accent_suspended: Cell<bool>,
    /// Resolved: DWM rounds, no GDI region.
    smooth: Cell<bool>,
}

/// The `CreateRoundRectRgn` arguments for a window of this size, or `None`
/// when the window gets no region (maximized: square against the screen edge,
/// like every Windows 11 window; or not a real size yet). The right/bottom
/// bounds are exclusive in GDI regions, hence `+ 1`; the last two arguments
/// are the corner ellipse diameter. The rect starts at the visible origin
/// (`ox`/`oy`), so the arcs center on the visible corners.
#[cfg(test)]
fn corner_region_args(key: RegionKey) -> Option<(i32, i32, i32, i32, i32, i32)> {
    corner_region_args_with_radius(key, CORNER_RADIUS_DIP)
}

fn corner_region_args_with_radius(
    key: RegionKey,
    radius: i32,
) -> Option<(i32, i32, i32, i32, i32, i32)> {
    if key.zoomed || key.width <= 0 || key.height <= 0 {
        return None;
    }
    let dpi = if key.dpi == 0 { 96 } else { key.dpi };
    let radius =
        ((radius.clamp(0, 32767) as i64 * dpi as i64 + 48) / 96).min(i32::MAX as i64 / 2) as i32;
    let diameter = (radius * 2).min(key.width).min(key.height);
    Some((
        key.ox,
        key.oy,
        key.ox + key.width + 1,
        key.oy + key.height + 1,
        diameter,
        diameter,
    ))
}

/// Where the visible window sits inside the window rect. Reads
/// `DWMWA_EXTENDED_FRAME_BOUNDS` (screen coordinates) and converts to a
/// window-relative origin plus visible size. On any failure the window rect
/// itself is the visible rect (offsets zero), which is exactly the old
/// behavior. Pure: unit-tested below.
fn visible_box(
    rect_left: i32,
    rect_top: i32,
    rect_w: i32,
    rect_h: i32,
    bounds_left: i32,
    bounds_top: i32,
    bounds_w: i32,
    bounds_h: i32,
) -> (i32, i32, i32, i32) {
    if bounds_w <= 0 || bounds_h <= 0 {
        return (0, 0, rect_w, rect_h);
    }
    let ox = (bounds_left - rect_left).max(0);
    let oy = (bounds_top - rect_top).max(0);
    if ox >= rect_w || oy >= rect_h {
        // Bounds escaped the rect entirely: not a usable visible box, keep
        // the full rect rather than collapsing the window to a nub.
        return (0, 0, rect_w, rect_h);
    }
    let width = bounds_w.min(rect_w - ox).max(1);
    let height = bounds_h.min(rect_h - oy).max(1);
    (ox, oy, width, height)
}

/// The visible window origin and size in window coordinates. Prefers
/// `DWMWA_EXTENDED_FRAME_BOUNDS` (what DWM actually shows) over the window
/// rect: with caption bits set, `GetWindowRect` can include invisible DWM
/// padding on GPU hosts, and a region built from the padded rect centers
/// its arcs off the visible corners. Falls back to the rect itself when DWM
/// has no bounds for the window (plain VMs), which reproduces the old
/// geometry exactly.
fn visible_box_for(
    hwnd: HWND,
    rect: &windows_sys::Win32::Foundation::RECT,
) -> (i32, i32, i32, i32) {
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
    const _: () = assert!(DWMWA_EXTENDED_FRAME_BOUNDS == 9);
    let rect_w = rect.right - rect.left;
    let rect_h = rect.bottom - rect.top;
    // SAFETY: plain attribute read into a stack RECT of the size given.
    let bounds = unsafe {
        let mut bounds: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            &mut bounds as *mut _ as *mut _,
            std::mem::size_of_val(&bounds) as u32,
        );
        if hr != 0 {
            return (0, 0, rect_w, rect_h);
        }
        bounds
    };
    visible_box(
        rect.left,
        rect.top,
        rect_w,
        rect_h,
        bounds.left,
        bounds.top,
        bounds.right - bounds.left,
        bounds.bottom - bounds.top,
    )
}

/// Clips the window to a round rect matching its current size and DPI.
/// The region is in window coordinates; the window has no non-client area
/// (winit returns 0 from `WM_NCCALCSIZE`), so it equals the client area.
/// Minimized windows keep their region untouched. `force` rebuilds even when
/// nothing changed (chrome re-applied after a show).
unsafe fn update_corner_region(hwnd: HWND, state: &FrameState, force: bool) {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::{CreateRoundRectRgn, DeleteObject, SetWindowRgn};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsIconic, IsZoomed};

    unsafe {
        if IsIconic(hwnd) != 0 {
            return;
        }
        let mut rect: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return;
        }
        let (ox, oy, vw, vh) = visible_box_for(hwnd, &rect);
        let key = RegionKey {
            ox,
            oy,
            width: vw,
            height: vh,
            dpi: GetDpiForWindow(hwnd),
            zoomed: IsZoomed(hwnd) != 0,
        };
        if !force && state.region_key.get() == Some(key) {
            return;
        }
        // Record first: SetWindowRgn below re-enters through WM_WINDOWPOSCHANGED.
        state.region_key.set(Some(key));
        let args = if state.smooth.get() {
            // DWM owns the (anti-aliased) corners; clear any old region.
            None
        } else {
            corner_region_args_with_radius(key, state.radius.get())
        };
        match args {
            Some((l, t, r, b, w, h)) => {
                let rgn = CreateRoundRectRgn(l, t, r, b, w, h);
                if rgn.is_null() {
                    state.region_key.set(None);
                    return;
                }
                // On success the system owns the region and frees it when
                // it is replaced or the window is destroyed; it must not be
                // deleted here. Only a failed call leaves it ours to free.
                if SetWindowRgn(hwnd, rgn, 1) == 0 {
                    DeleteObject(rgn);
                    state.region_key.set(None);
                }
            }
            None => {
                if SetWindowRgn(hwnd, std::ptr::null_mut(), 1) == 0 {
                    state.region_key.set(None);
                }
            }
        }
    }
}

unsafe extern "system" fn corners_subclass_proc(
    hwnd: HWND,
    umsg: u32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
    _uidsubclass: usize,
    dwrefdata: usize,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromRect, MONITORINFO, MONITOR_DEFAULTTONULL,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        WM_DPICHANGED, WM_NCACTIVATE, WM_NCCALCSIZE, WM_NCPAINT, WM_SHOWWINDOW,
        WM_WINDOWPOSCHANGED,
    };

    const WM_NCUAHDRAWCAPTION: u32 = 0x00AE;
    const WM_NCUAHDRAWFRAME: u32 = 0x00AF;

    use windows_sys::Win32::UI::WindowsAndMessaging::{WM_NCDESTROY, WM_NCHITTEST};
    if umsg == WM_NCDESTROY {
        // Remove first, then run the remaining chain; nested destruction cannot
        // reclaim the same allocation twice. State is never shared across HWNDs.
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::RemovePropW(
                hwnd,
                FRAME_STATE_PROPERTY.as_ptr(),
            );
            windows_sys::Win32::UI::Shell::RemoveWindowSubclass(
                hwnd,
                Some(corners_subclass_proc),
                CORNERS_SUBCLASS_ID,
            );
            let result = windows_sys::Win32::UI::Shell::DefSubclassProc(hwnd, umsg, wparam, lparam);
            if dwrefdata != 0 {
                drop(Rc::from_raw(dwrefdata as *const FrameState));
            }
            return result;
        }
    }
    if dwrefdata == 0 {
        return unsafe {
            windows_sys::Win32::UI::Shell::DefSubclassProc(hwnd, umsg, wparam, lparam)
        };
    }
    // Hold a callback-local strong reference across reentrant Win32 calls.
    let state = unsafe {
        Rc::increment_strong_count(dwrefdata as *const FrameState);
        Rc::from_raw(dwrefdata as *const FrameState)
    };
    // Caption hit codes describe our custom rectangles, not DWM's buttons.
    // DefWindowProc's built-in button tracker does not activate it after we
    // replace the entire non-client area. Own the click, retain the native hit
    // code for Snap Layouts, and send the normal system command on release.
    if state.config.borrow().is_some() {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            GetCapture, ReleaseCapture, SetCapture,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        if umsg == WM_NCLBUTTONDOWN || umsg == WM_NCLBUTTONDBLCLK {
            frame_trace(format!(
                "NCLBUTTON{} hit={wparam} fg={:?}",
                if umsg == WM_NCLBUTTONDBLCLK {
                    "DBLCLK"
                } else {
                    "DOWN"
                },
                unsafe { GetForegroundWindow() }
            ));
        }
        // Kit-own edge/caption dispatch: post SC_SIZE/SC_MOVE so the
        // native modal loop runs even when winit/DWM NC routing does
        // not forward the press. Caption double-click toggles zoom.
        if umsg == WM_NCLBUTTONDBLCLK && wparam == HTCAPTION as usize {
            let command = if unsafe { IsZoomed(hwnd) } != 0 {
                SC_RESTORE
            } else {
                SC_MAXIMIZE
            };
            frame_trace(format!("caption dblclk -> SC {command:#x}"));
            unsafe { PostMessageW(hwnd, WM_SYSCOMMAND, command as usize, lparam) };
            return 0;
        }
        if umsg == WM_NCLBUTTONDOWN {
            if let Some(command) = nc_dispatch_command(wparam) {
                if unsafe { GetCapture() } == hwnd {
                    unsafe { ReleaseCapture() };
                }
                frame_trace(format!("hit={wparam} -> SC {command:#x}"));
                unsafe { PostMessageW(hwnd, WM_SYSCOMMAND, command, lparam) };
                return 0;
            }
        }
        if (umsg == WM_NCLBUTTONDOWN || umsg == WM_NCLBUTTONDBLCLK)
            && (wparam == HTMAXBUTTON as usize
                || wparam == HTMINBUTTON as usize
                || wparam == HTCLOSE as usize)
        {
            state.caption_pressed.set(wparam);
            unsafe { SetCapture(hwnd) };
            return 0;
        }
        let pressed = if umsg == WM_LBUTTONUP || umsg == WM_NCLBUTTONUP {
            state.caption_pressed.replace(0)
        } else {
            0
        };
        if pressed != 0 {
            use windows_sys::Win32::Foundation::POINT;
            use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
            let mut point = POINT {
                x: lparam as i16 as i32,
                y: (lparam >> 16) as i16 as i32,
            };
            // Capture converts the physical release to a client mouse message.
            let mapped = umsg == WM_NCLBUTTONUP || unsafe { ClientToScreen(hwnd, &mut point) } != 0;
            let position = (((point.y as u32 & 0xffff) << 16) | (point.x as u32 & 0xffff)) as isize;
            let hit = if mapped {
                unsafe { SendMessageW(hwnd, WM_NCHITTEST, 0, position) }
            } else {
                HTNOWHERE as isize
            };
            // Clear before ReleaseCapture, which reenters through CAPTURECHANGED.
            let captured = unsafe { GetCapture() } == hwnd;
            if captured {
                unsafe { ReleaseCapture() };
            }
            if captured && hit == pressed as isize {
                let command = if pressed == HTCLOSE as usize {
                    SC_CLOSE
                } else if pressed == HTMINBUTTON as usize {
                    SC_MINIMIZE
                } else if unsafe { IsZoomed(hwnd) } != 0 {
                    SC_RESTORE
                } else {
                    SC_MAXIMIZE
                };
                frame_trace(format!("caption release hit={hit} -> SC {command:#x}"));
                unsafe { PostMessageW(hwnd, WM_SYSCOMMAND, command as usize, position) };
            }
            return 0;
        }
        if umsg == WM_NCLBUTTONUP
            && (wparam == HTMAXBUTTON as usize
                || wparam == HTMINBUTTON as usize
                || wparam == HTCLOSE as usize)
        {
            return 0;
        }
        if umsg == WM_CANCELMODE || umsg == WM_CAPTURECHANGED {
            state.caption_pressed.set(0);
            if umsg == WM_CANCELMODE && unsafe { GetCapture() } == hwnd {
                unsafe { ReleaseCapture() };
            }
        }
        // Keep the shell's non-client hover/leave path available to Snap
        // Layouts on HTMAXBUTTON only; swallowing HTMINBUTTON/HTCLOSE hover
        // prevents DefWindowProc from painting classic GDI caption buttons.
        if (umsg == WM_NCMOUSEMOVE && wparam == HTMAXBUTTON as usize) || umsg == WM_NCMOUSELEAVE {
            let mut result = 0;
            if unsafe {
                windows_sys::Win32::Graphics::Dwm::DwmDefWindowProc(
                    hwnd,
                    umsg,
                    wparam,
                    lparam,
                    &mut result,
                )
            } != 0
            {
                return result;
            }
        } else if umsg == WM_NCMOUSEMOVE
            && (wparam == HTMINBUTTON as usize || wparam == HTCLOSE as usize)
        {
            return 0;
        }
    }
    // Native system menu: Alt+Space arrives as WM_SYSCOMMAND/SC_KEYMENU
    // and title-bar right-click as WM_NCRBUTTONUP on HTCAPTION. winit does
    // not route either to DefWindowProc's menu, so show it here. Move/
    // Size/Close and state-correct Restore/Minimize/Maximize come from
    // the system menu itself.
    if state.config.borrow().is_some() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowRect, SC_KEYMENU, WM_NCRBUTTONUP, WM_SYSCOMMAND,
        };
        if umsg == WM_SYSCOMMAND {
            if let Some(verb) = syscommand_show_verb(wparam) {
                frame_trace(format!("SYSCOMMAND wparam={wparam:#x} -> ShowWindow {verb}"));
                unsafe {
                    windows_sys::Win32::UI::WindowsAndMessaging::ShowWindow(hwnd, verb)
                };
                return 0;
            }
        }
        if umsg == WM_SYSCOMMAND && (wparam & 0xFFF0) == SC_KEYMENU as usize {
            let mut rect: RECT = unsafe { std::mem::zeroed() };
            if unsafe { GetWindowRect(hwnd, &mut rect) } != 0
                && show_system_menu(hwnd, rect.left, rect.top)
            {
                return 0;
            }
        }
        if umsg == WM_NCRBUTTONUP
            && wparam == windows_sys::Win32::UI::WindowsAndMessaging::HTCAPTION as usize
        {
            let x = lparam as i16 as i32;
            let y = (lparam >> 16) as i16 as i32;
            if show_system_menu(hwnd, x, y) {
                return 0;
            }
        }
    }
    if umsg == WM_NCHITTEST {
        let config = state.config.borrow().clone();
        if let Some(config) = config {
            use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsZoomed};
            // Classify in window-rect coordinates, not client coordinates:
            // with WS_CAPTION/THICKFRAME the DWM invisible resize borders make
            // client origin/size differ from the window rect callers measure,
            // which shifted SE-corner points into the close-button zone
            // (HTCLOSE) and caption points below the caption strip (HTCLIENT).
            let mut rect: RECT = unsafe { std::mem::zeroed() };
            if unsafe { GetWindowRect(hwnd, &mut rect) } != 0 {
                let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96) as i64;
                let logical = |v: i32| ((v as i64 * 96).div_euclid(dpi)) as i32;
                let px = lparam as i16 as i32 - rect.left;
                let py = (lparam >> 16) as i16 as i32 - rect.top;
                let (w, h, x, y) = (
                    logical(rect.right - rect.left),
                    logical(rect.bottom - rect.top),
                    logical(px),
                    logical(py),
                );
                let hit = frame_hit_test(
                    &config,
                    w,
                    h,
                    x,
                    y,
                    unsafe { IsZoomed(hwnd) } != 0,
                );
                frame_trace(format!("NCHITTEST x={x} y={y} w={w} h={h} -> {hit}"));
                return hit;
            }
        }
    }

    // Suppress native non-client painting so the frameless window keeps its
    // custom caption: NC paint, NC activation repaint, and the undocumented
    // NCUAH caption/frame draw messages.
    if umsg == WM_NCPAINT || umsg == WM_NCUAHDRAWCAPTION || umsg == WM_NCUAHDRAWFRAME {
        return 0;
    }
    if umsg == WM_NCACTIVATE {
        return 1;
    }

    // winit 0.30.13 only returns 0 for WM_NCCALCSIZE when wparam != 0;
    // wparam == 0 falls through to DefWindowProc, which carves a native
    // caption strip. Make the client rect equal the window rect.
    if umsg == WM_NCCALCSIZE && (wparam == 0 || state.config.borrow().is_some()) {
        if lparam != 0 {
            let rect = unsafe { &mut *(lparam as *mut RECT) };
            let zoomed =
                unsafe { windows_sys::Win32::UI::WindowsAndMessaging::IsZoomed(hwnd) } != 0;
            let work_area = if zoomed {
                let monitor = unsafe { MonitorFromRect(rect, MONITOR_DEFAULTTONULL) };
                if !monitor.is_null() {
                    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
                    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                    if unsafe { GetMonitorInfoW(monitor, &mut info) } != 0 {
                        Some(info.rcWork)
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            };
            if rect.right > rect.left && rect.bottom > rect.top && zoomed {
                if let Some(work) = work_area {
                    if work.right > work.left && work.bottom > work.top {
                        rect.left = rect.left.max(work.left);
                        rect.top = rect.top.max(work.top);
                        rect.right = rect.right.min(work.right);
                        rect.bottom = rect.bottom.min(work.bottom);
                    }
                }
            }
        }
        return 0;
    }

    // Let winit handle the message first (it resizes on DPI change), then
    // bring the region in line with the result.
    let result =
        unsafe { windows_sys::Win32::UI::Shell::DefSubclassProc(hwnd, umsg, wparam, lparam) };
    if umsg == WM_WINDOWPOSCHANGED || umsg == WM_DPICHANGED {
        unsafe { update_corner_region(hwnd, &state, false) };
    }
    if umsg == WM_WINDOWPOSCHANGED || umsg == WM_SHOWWINDOW {
        unsafe { sync_accent_policy_visibility(hwnd, &state) };
    }
    result
}

fn fail(err: ChromeError) -> Result<(), ChromeError> {
    eprintln!("window chrome fail-open: {err}");
    Err(err)
}

/// The tray (small icon) size in px for the system DPI; pass it to
/// `TrayArt::pick`.
pub fn tray_icon_size() -> usize {
    // SAFETY: plain metric queries.
    unsafe { GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem()) }.max(16) as usize
}

/// Makes Windows draw the tray / context menus dark or light to match the app,
/// as EasyKey does: two undocumented uxtheme exports (by ordinal), there since
/// Windows 10 1903. Call at start and whenever Theme.dark changes.
pub fn set_menu_theme(dark: bool) {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    const SET_PREFERRED_APP_MODE: usize = 135;
    const FLUSH_MENU_THEMES: usize = 136;
    const FORCE_DARK: i32 = 2;
    const FORCE_LIGHT: i32 = 3;
    let name: Vec<u16> = "uxtheme.dll\0".encode_utf16().collect();
    // SAFETY: uxtheme stays loaded for the life of the process; the ordinals
    // have had these signatures since they were added and are checked first.
    unsafe {
        let uxtheme = LoadLibraryW(name.as_ptr());
        if uxtheme.is_null() {
            return;
        }
        let set = GetProcAddress(uxtheme, SET_PREFERRED_APP_MODE as *const u8);
        let flush = GetProcAddress(uxtheme, FLUSH_MENU_THEMES as *const u8);
        if let (Some(set), Some(flush)) = (set, flush) {
            let set: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(set);
            let flush: unsafe extern "system" fn() = std::mem::transmute(flush);
            set(if dark { FORCE_DARK } else { FORCE_LIGHT });
            flush();
        }
    }
}

/// Whether Windows apps are set to dark (`AppsUseLightTheme` = 0). For an
/// optional "Follow Windows" choice; re-check on WM_SETTINGCHANGE
/// ("ImmersiveColorSet") or every few seconds in an existing timer.
pub fn windows_prefers_dark() -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let key: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
        .encode_utf16()
        .collect();
    let name: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();
    let mut value: u32 = 1;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: NUL-terminated strings and a u32 out buffer of `size` bytes.
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut value as *mut _ as *mut _,
            &mut size,
        )
    };
    rc == 0 && value == 0
}

/// The accent colour chosen in Windows (Personalisation > Colours), as
/// `[r, g, b]`; `None` when Windows has not stored one.
pub fn windows_accent() -> Option<[u8; 3]> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let key: Vec<u16> = "Software\\Microsoft\\Windows\\DWM\0".encode_utf16().collect();
    let name: Vec<u16> = "AccentColor\0".encode_utf16().collect();
    let mut value: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: NUL-terminated strings and a u32 out buffer of `size` bytes.
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut value as *mut _ as *mut _,
            &mut size,
        )
    };
    (rc == 0).then(|| crate::color::from_abgr(value))
}

/// Whether the Windows display language is Vietnamese. The kit speaks
/// Vietnamese and English, so any other language counts as English.
pub fn windows_is_vietnamese() -> bool {
    // SAFETY: no arguments, no failure mode.
    let langid = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    crate::prefs::langid_is_vietnamese(langid)
}

/// Whether the taskbar and Start are light (`SystemUsesLightTheme` = 1), as
/// set under Personalisation > Colours > "Choose your default Windows mode".
/// Apps can be dark while the taskbar is light, so pick the tray art from
/// this, not from `windows_prefers_dark`. Pass it to
/// `tray::Taskbar::from_light`. Defaults to `false` (dark) when the value is
/// absent, as on Windows 10 before 1903.
pub fn taskbar_prefers_light() -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let key: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
        .encode_utf16()
        .collect();
    let name: Vec<u16> = "SystemUsesLightTheme\0".encode_utf16().collect();
    let mut value: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: NUL-terminated strings and a u32 out buffer of `size` bytes.
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut value as *mut _ as *mut _,
            &mut size,
        )
    };
    rc == 0 && value == 1
}

/// Whether Windows transparency effects (`EnableTransparency`) are enabled.
/// Defaults to `true` when the registry value is absent.
pub fn is_transparency_enabled() -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let key: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
        .encode_utf16()
        .collect();
    let name: Vec<u16> = "EnableTransparency\0".encode_utf16().collect();
    let mut value: u32 = 1;
    let mut size = std::mem::size_of::<u32>() as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut value as *mut _ as *mut _,
            &mut size,
        )
    };
    rc != 0 || value != 0
}

/// Whether Windows High Contrast mode (`HCF_HIGHCONTRASTON`) is active.
/// Defaults to `false` when the registry value is absent.
pub fn is_high_contrast_enabled() -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
    let key: Vec<u16> = "Control Panel\\Accessibility\\HighContrast\0"
        .encode_utf16()
        .collect();
    let name: Vec<u16> = "Flags\0".encode_utf16().collect();
    let mut buf = [0u16; 32];
    let mut size = std::mem::size_of_val(&buf) as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut _,
            &mut size,
        )
    };
    if rc != 0 {
        return false;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let flags: u32 = String::from_utf16_lossy(&buf[..len]).trim().parse().unwrap_or(0);
    (flags & 0x1) != 0
}

/// The active contrast theme's colours (`GetSysColor`), or `None` when High
/// Contrast is off. Feed it to `Theme.contrast-colors` with
/// [`crate::contrast_colors!`] and set `Theme.high-contrast`. Re-read on
/// WM_SETTINGCHANGE / WM_SYSCOLORCHANGE: the user can switch themes while
/// the app runs.
pub fn contrast_palette() -> Option<crate::accessibility::ContrastPalette> {
    use windows_sys::Win32::Graphics::Gdi::{
        GetSysColor, COLOR_BTNFACE, COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT,
        COLOR_HIGHLIGHTTEXT, COLOR_HOTLIGHT, COLOR_WINDOW, COLOR_WINDOWTEXT,
    };
    if !is_high_contrast_enabled() {
        return None;
    }
    let ids = [
        COLOR_WINDOW,
        COLOR_WINDOWTEXT,
        COLOR_HOTLIGHT,
        COLOR_GRAYTEXT,
        COLOR_HIGHLIGHT,
        COLOR_HIGHLIGHTTEXT,
        COLOR_BTNFACE,
        COLOR_BTNTEXT,
    ];
    // SAFETY: GetSysColor takes a colour index and has no other inputs.
    let c = ids.map(|id| unsafe { GetSysColor(id) });
    Some(crate::accessibility::ContrastPalette::from_colorref(c))
}

/// Windows "Text size" (Settings > Accessibility) as a factor for
/// `Theme.text-scale`: `HKCU\Software\Microsoft\Accessibility`
/// `TextScaleFactor`, 100 to 225 percent. 1.0 when unset. Re-read on
/// WM_SETTINGCHANGE.
pub fn text_scale_factor() -> f32 {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let key: Vec<u16> = "Software\\Microsoft\\Accessibility\0".encode_utf16().collect();
    let name: Vec<u16> = "TextScaleFactor\0".encode_utf16().collect();
    let mut value: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: NUL-terminated strings and a u32 out buffer of `size` bytes.
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut value as *mut _ as *mut _,
            &mut size,
        )
    };
    crate::accessibility::text_scale_from_percent((rc == 0).then_some(value))
}

/// Whether "Animation effects" (Settings > Accessibility > Visual effects) is
/// on. True when Windows does not say. Re-read on WM_SETTINGCHANGE.
pub fn is_animation_enabled() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION};
    let mut on: windows_sys::core::BOOL = 1;
    // SAFETY: this action writes one BOOL to the pointer it is given.
    let ok = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut on as *mut _ as *mut _, 0) };
    ok == 0 || on != 0
}

/// True when the OS asks for solid, high-contrast surfaces (either
/// `EnableTransparency == 0` or High Contrast mode is enabled).
pub fn should_reduce_transparency() -> bool {
    !is_transparency_enabled() || is_high_contrast_enabled()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_chips_that_leave_windows_empty_draw_on_the_cpu() {
        for (id, empty) in [
            (r"PCI\VEN_1002&DEV_15BF&SUBSYS_00000000&REV_C1", true), // Radeon 780M
            (r"PCI\VEN_1002&DEV_1900&SUBSYS_00000000&REV_C1", true), // its successor
            (r"PCI\VEN_1002&DEV_150E&SUBSYS_00000000&REV_C1", false), // Radeon 890M
            (r"PCI\VEN_1002&DEV_747E&SUBSYS_00000000&REV_C8", false), // a card
            (r"PCI\VEN_8086&DEV_1900&SUBSYS_00000000&REV_00", false), // not AMD
            ("", false),
        ] {
            assert_eq!(leaves_windows_empty(id), empty, "{id}");
        }
    }

    #[test]
    fn older_drivers_of_intel_leave_the_drawing_to_the_cpu() {
        const INTEL: u32 = 0x8086;
        let version = |[a, b, c, d]: [i64; 4]| Some(a << 48 | b << 32 | c << 16 | d);
        for old in [[20, 19, 15, 5171], [27, 20, 100, 9664], [31, 0, 101, 2141]] {
            assert!(squeezes_windows(INTEL, version(old)), "{old:?}");
        }
        for new in [[31, 0, 101, 4953], [32, 0, 101, 6987]] {
            assert!(!squeezes_windows(INTEL, version(new)), "{new:?}");
        }
        assert!(squeezes_windows(INTEL, None));
        assert!(!squeezes_windows(0x1002, version([31, 0, 101, 2141])));
        assert!(!squeezes_windows(0x10de, None));
        // Whatever this machine has, asking for it must not fail.
        println!("first card squeezes windows: {}", first_card_squeezes());
    }

    #[test]
    fn a_window_made_again_gets_its_frame_again() {
        let mut fitted = Fitted::default();
        assert!(fitted.due(7, || false), "the first window");
        fitted.ok = true;
        assert!(!fitted.due(7, || true), "it keeps its frame");
        assert!(fitted.due(9, || false), "another window");
        fitted.ok = true;
        assert!(fitted.due(9, || false), "a new window with the old number");
        fitted.ok = false;
        assert!(!fitted.due(9, || false), "a window that refused is left alone");
        assert!(fitted.due(11, || false), "the one after it is asked again");
    }

    #[test]
    fn a_window_that_comes_into_sight_is_drawn_again() {
        let mut repaint = Repaint::default();
        let mut asked = |seen, ticks| (0..ticks).filter(|_| repaint.due(seen)).count();
        assert_eq!(asked(false, 100), 0, "a hidden window stays idle");
        assert_eq!(asked(true, 1), 1, "at once");
        assert_eq!(asked(true, 1000), 2, "then twice, and at rest again");
        assert_eq!(asked(false, 1), 0);
        assert_eq!(asked(true, 1000), 3, "back from the tray");
    }

    fn key(width: i32, height: i32, dpi: u32, zoomed: bool) -> RegionKey {
        RegionKey {
            ox: 0,
            oy: 0,
            width,
            height,
            dpi,
            zoomed,
        }
    }

    #[test]
    fn frame_presentation_preserves_native_state_and_hits() {
        let state = FrameVisualState::observed(false, true, 9, true, false);
        assert!(state.native && state.maximized && !state.smooth);
        assert!(!state.active);
        assert_eq!((state.hover_hit, state.pressed_hit), (9, 9));
        let restored = FrameVisualState::observed(true, false, 20, false, true);
        assert!(restored.smooth);
        assert!(restored.active && !restored.maximized);
        assert_eq!((restored.hover_hit, restored.pressed_hit), (20, 0));
        assert_eq!(
            FrameVisualState::observed(true, false, 0, true, false).pressed_hit,
            0
        );
    }

    #[test]
    fn region_is_round_rect_over_whole_window_at_96_dpi() {
        // 8px radius -> 16px ellipse; exclusive right/bottom bounds.
        assert_eq!(
            corner_region_args(key(860, 600, 96, false)),
            Some((0, 0, 861, 601, 16, 16))
        );
    }

    #[test]
    fn region_radius_scales_with_dpi() {
        assert_eq!(
            corner_region_args(key(1290, 900, 144, false)).map(|a| a.4),
            Some(24)
        );
        assert_eq!(
            corner_region_args(key(1720, 1200, 192, false)).map(|a| a.4),
            Some(32)
        );
        // 125%: 8 * 1.25 = 10px radius.
        assert_eq!(
            corner_region_args(key(1075, 750, 120, false)).map(|a| a.4),
            Some(20)
        );
    }

    #[test]
    fn syscommand_state_verbs_map_and_others_pass() {
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        assert_eq!(syscommand_show_verb(SC_RESTORE as usize), Some(SW_RESTORE));
        assert_eq!(syscommand_show_verb(SC_MAXIMIZE as usize), Some(SW_MAXIMIZE));
        assert_eq!(syscommand_show_verb(SC_MINIMIZE as usize), Some(SW_MINIMIZE));
        assert_eq!(syscommand_show_verb(SC_CLOSE as usize), None);
        assert_eq!(syscommand_show_verb(SC_KEYMENU as usize), None);
        assert_eq!(syscommand_show_verb(SC_MOVE as usize), None);
    }

    #[test]
    fn sysmenu_restore_enabled_only_when_zoomed_or_iconic() {
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        // Maximized: Restore mnemonic must be live, Maximize/Move/Size not.
        assert!(sysmenu_item_enabled(SC_RESTORE, true, false));
        assert!(!sysmenu_item_enabled(SC_MAXIMIZE, true, false));
        assert!(!sysmenu_item_enabled(SC_MOVE, true, false));
        assert!(!sysmenu_item_enabled(SC_SIZE, true, false));
        assert!(sysmenu_item_enabled(SC_MINIMIZE, true, false));
        // Normal: negative case, Restore greyed, others live.
        assert!(!sysmenu_item_enabled(SC_RESTORE, false, false));
        assert!(sysmenu_item_enabled(SC_MAXIMIZE, false, false));
        assert!(sysmenu_item_enabled(SC_MOVE, false, false));
        // Iconic: Restore live, Minimize not.
        assert!(sysmenu_item_enabled(SC_RESTORE, false, true));
        assert!(!sysmenu_item_enabled(SC_MINIMIZE, false, true));
        assert!(sysmenu_item_enabled(SC_CLOSE, true, false));
    }

    #[test]
    fn region_treats_unknown_dpi_as_96() {
        assert_eq!(
            corner_region_args(key(860, 600, 0, false)),
            corner_region_args(key(860, 600, 96, false))
        );
    }

    #[test]
    fn maximized_or_empty_window_gets_no_region() {
        assert_eq!(corner_region_args(key(1920, 1040, 96, true)), None);
        assert_eq!(corner_region_args(key(0, 600, 96, false)), None);
        assert_eq!(corner_region_args(key(860, -1, 96, false)), None);
    }

    #[test]
    fn region_ellipse_never_exceeds_window() {
        let args = corner_region_args(key(10, 6, 192, false)).unwrap();
        assert_eq!((args.4, args.5), (6, 6));
    }

    #[test]
    fn corner_radius_matches_windows_11_round() {
        assert_eq!(CORNER_RADIUS_DIP, 8);
        assert!(include_str!("../ui/theme.slint").contains("r-window: 8px;"));
        assert!(include_str!("../ui/theme.slint").contains("r-window-small: 4px;"));
    }

    #[test]
    fn nc_rendering_not_disabled() {
        // Negative test: policy must never be DWMNCRP_DISABLED (1) again;
        // that value is the prime suspect for dead edge-drag/maximize
        // (L4/L5). DWMNCRP_ENABLED is 2.
        assert_ne!(nc_rendering_policy(), 1);
        assert_eq!(nc_rendering_policy(), 2);
    }

    #[test]
    fn nc_dispatch_maps_edges_caption() {
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        assert_eq!(
            nc_dispatch_command(HTLEFT as usize),
            Some(SC_SIZE as usize | 1)
        );
        assert_eq!(
            nc_dispatch_command(HTRIGHT as usize),
            Some(SC_SIZE as usize | 2)
        );
        assert_eq!(
            nc_dispatch_command(HTTOP as usize),
            Some(SC_SIZE as usize | 3)
        );
        assert_eq!(
            nc_dispatch_command(HTTOPLEFT as usize),
            Some(SC_SIZE as usize | 4)
        );
        assert_eq!(
            nc_dispatch_command(HTTOPRIGHT as usize),
            Some(SC_SIZE as usize | 5)
        );
        assert_eq!(
            nc_dispatch_command(HTBOTTOM as usize),
            Some(SC_SIZE as usize | 6)
        );
        assert_eq!(
            nc_dispatch_command(HTBOTTOMLEFT as usize),
            Some(SC_SIZE as usize | 7)
        );
        assert_eq!(
            nc_dispatch_command(HTBOTTOMRIGHT as usize),
            Some(SC_SIZE as usize | 8)
        );
        assert_eq!(
            nc_dispatch_command(HTCAPTION as usize),
            Some(SC_MOVE as usize | HTCAPTION as usize)
        );
    }

    #[test]
    fn nc_dispatch_ignores_client_and_buttons() {
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        // Negative: client area and caption buttons keep their own paths
        // (maximize button is owned separately, close/minimize native).
        assert_eq!(nc_dispatch_command(HTCLIENT as usize), None);
        assert_eq!(nc_dispatch_command(HTMAXBUTTON as usize), None);
        assert_eq!(nc_dispatch_command(HTMINBUTTON as usize), None);
        assert_eq!(nc_dispatch_command(HTCLOSE as usize), None);
        assert_eq!(nc_dispatch_command(HTNOWHERE as usize), None);
    }

    #[test]
    fn standard_small_and_custom_dwm_preferences() {
        assert_eq!(corner_preference(8), 2);
        assert_eq!(corner_preference(4), 3);
        for r in [0, 1, 7, 9, 20] {
            assert_eq!(corner_preference(r), 1);
        }
        assert_eq!(
            corner_region_args_with_radius(key(800, 600, 144, false), 4)
                .unwrap()
                .4,
            12
        );
    }

    #[test]
    fn corner_mode_resolution() {
        assert!(!resolve_smooth(CornerMode::Classic, true, || true));
        assert!(resolve_smooth(CornerMode::Smooth, false, || false));
        assert!(resolve_smooth(CornerMode::Auto, true, || true));
        assert!(!resolve_smooth(CornerMode::Auto, false, || panic!("no probe on Windows 10")));
        assert!(!resolve_smooth(CornerMode::Auto, true, || false));
        assert_eq!(FrameConfig::default().corners, CornerMode::Classic);
    }

    #[test]
    fn hardware_display_ids() {
        for id in [
            "PCI\\VEN_10DE&DEV_2684&SUBSYS_16F310DE",
            "PCI\\VEN_8086&DEV_A7A0",
            "pci\\ven_1002&dev_744c",
        ] {
            assert!(is_hardware_display(id), "{id}");
        }
        for id in [
            "PCI\\VEN_1414&DEV_008C",
            "PCI\\VEN_15AD&DEV_0405",
            "PCI\\VEN_80EE&DEV_BEEF",
            "PCI\\VEN_1234&DEV_1111",
            "PCI\\VEN_1AF4&DEV_1050",
            "RdpIdd_IndirectDisplay",
            "ROOT\\BasicDisplay",
            "PCI\\VEN_",
            "",
        ] {
            assert!(!is_hardware_display(id), "{id}");
        }
    }

    #[test]
    fn native_frame_hit_contract() {
        let mut c = FrameConfig::default();
        for (x, y, expected) in [
            (2, 2, 13),
            (898, 2, 14),
            (2, 598, 16),
            (898, 598, 17),
            (450, 2, 12),
            (450, 598, 15),
            (2, 300, 10),
            (898, 300, 11),
            (880, 22, 20),
            (830, 22, 9),
            (780, 22, 8),
            (300, 22, 2),
            (300, 44, 1),
            (-1, 20, 1),
        ] {
            assert_eq!(
                frame_hit_test(&c, 900, 600, x, y, false),
                expected,
                "{x},{y}"
            );
        }
        c.exclusions.push([80, 0, 200, 44]);
        assert_eq!(frame_hit_test(&c, 900, 600, 100, 22, false), 2);
        assert_eq!(frame_hit_test(&c, 900, 600, 100, 100, false), 1);
        assert_eq!(frame_hit_test(&c, 900, 600, 2, 2, true), 2);
        c.maximize = false;
        assert_eq!(frame_hit_test(&c, 900, 600, 830, 22, false), 8);
        c.resizable = false;
        assert_eq!(frame_hit_test(&c, 900, 600, 2, 2, false), 2);
    }

    #[test]
    fn udm_shaped_config_se_caption_edges() {
        // UDM main window: caption 26, coarse menu bounds 236..540, buttons 46.
        let c = FrameConfig {
            caption_height: 26,
            exclusions: vec![[236, 0, 540, 26]],
            ..FrameConfig::default()
        };
        // SE corner beats close-button zone; the caption drags.
        assert_eq!(frame_hit_test(&c, 900, 600, 898, 598, false), 17);
        assert_eq!(frame_hit_test(&c, 900, 600, 890, 590, false), 17);
        assert_eq!(frame_hit_test(&c, 900, 600, 100, 13, false), 2);
        assert_eq!(frame_hit_test(&c, 900, 600, 700, 13, false), 2);
        // Coarse bounds do not take the strip; buttons keep their path.
        assert_eq!(frame_hit_test(&c, 900, 600, 450, 16, false), 2);
        assert_eq!(frame_hit_test(&c, 900, 600, 450, 100, false), 1);
        assert_eq!(frame_hit_test(&c, 900, 600, 880, 13, false), 20);
        // Edges mid-span.
        assert_eq!(frame_hit_test(&c, 900, 600, 898, 300, false), 11);
        assert_eq!(frame_hit_test(&c, 900, 600, 450, 598, false), 15);
        // Unified title row: 52px caption, 36px buttons. Under the close
        // glyph the strip drags; inside it the button hits.
        let unified = FrameConfig {
            caption_height: 52,
            button_height: 36,
            ..Default::default()
        };
        assert_eq!(frame_hit_test(&unified, 900, 600, 880, 20, false), 20);
        assert_eq!(frame_hit_test(&unified, 900, 600, 880, 44, false), 2);
        assert_eq!(frame_hit_test(&unified, 900, 600, 830, 20, false), 9);
        assert_eq!(frame_hit_test(&unified, 900, 600, 830, 40, false), 2);
        assert_eq!(frame_hit_test(&unified, 900, 600, 400, 60, false), 1);
    }

    #[test]
    fn controls_in_the_title_row_take_clicks_from_either_edge() {
        let c = FrameConfig {
            caption_height: 52,
            button_height: 36,
            clickable: vec![[12, 10, 48, 42], [-190, 10, -150, 42], [0, 0, 0, 12]],
            ..FrameConfig::default()
        };
        for (w, x, y, expected) in [
            (900, 30, 26, 1),
            (900, 48, 26, 2),
            (900, 30, 46, 2),
            // The same control follows the right edge.
            (900, 720, 26, 1),
            (900, 750, 26, 2),
            (1400, 720, 26, 2),
            (1400, 1220, 26, 1),
            // Below the caption buttons, still inside the control.
            (900, 720, 40, 1),
            // Resize edges and caption buttons win over the full-width strip.
            (900, 400, 4, 12),
            (900, 400, 10, 1),
            (900, 860, 10, 20),
        ] {
            assert_eq!(frame_hit_test(&c, w, 600, x, y, false), expected, "{w}: {x},{y}");
        }
    }

    #[test]
    fn region_cache_is_per_window() {
        let a = FrameState {
            region_key: Cell::new(None),
            caption_pressed: Cell::new(0),
            config: RefCell::new(None),
            radius: Cell::new(8),
            corners: Cell::new(CornerMode::Classic),
            backdrop: Cell::new(BackdropMode::None),
            dark: Cell::new(false),
            accent_suspended: Cell::new(false),
            smooth: Cell::new(false),
        };
        let b = FrameState {
            region_key: Cell::new(None),
            caption_pressed: Cell::new(0),
            config: RefCell::new(None),
            radius: Cell::new(4),
            corners: Cell::new(CornerMode::Classic),
            backdrop: Cell::new(BackdropMode::None),
            dark: Cell::new(false),
            accent_suspended: Cell::new(false),
            smooth: Cell::new(false),
        };
        a.region_key.set(Some(key(800, 600, 96, false)));
        assert_eq!(b.region_key.get(), None);
        b.region_key.set(Some(key(800, 600, 192, false)));
        assert_eq!(a.region_key.get().unwrap().dpi, 96);
    }

    #[test]
    fn real_hwnds_resize_independently_and_reapply_without_v6_manifest() {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::Graphics::Gdi::{
            CreateRectRgn, DeleteObject, GetRgnBox, GetWindowRgn,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        unsafe {
            let make = || {
                CreateWindowExW(
                    0,
                    class.as_ptr(),
                    std::ptr::null(),
                    WS_OVERLAPPEDWINDOW,
                    50,
                    50,
                    800,
                    600,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                )
            };
            let a = make();
            let b = make();
            assert!(!a.is_null() && !b.is_null());
            for hwnd in [a, b] {
                apply_window_frame(hwnd as isize, FrameConfig::default()).unwrap();
            }
            let state = GetPropW(a, FRAME_STATE_PROPERTY.as_ptr());
            apply_window_frame(a as isize, FrameConfig::default()).unwrap();
            assert_eq!(GetPropW(a, FRAME_STATE_PROPERTY.as_ptr()), state);
            assert_ne!(GetPropW(b, FRAME_STATE_PROPERTY.as_ptr()), state);
            for hwnd in [a, b] {
                assert_ne!(
                    SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        0,
                        0,
                        900,
                        650,
                        SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE
                    ),
                    0
                );
                let region = CreateRectRgn(0, 0, 0, 0);
                assert_ne!(GetWindowRgn(hwnd, region), 0);
                let mut bounds: RECT = std::mem::zeroed();
                GetRgnBox(region, &mut bounds);
                assert_eq!(bounds.right - bounds.left, 900);
                assert_eq!(bounds.bottom - bounds.top, 650);
                DeleteObject(region);
            }
            for hwnd in [a, b] {
                assert_ne!(DestroyWindow(hwnd), 0);
            }
        }
    }

    #[test]
    fn region_rect_follows_visible_origin() {
        // DWM pads the rect with 7px invisible borders on the left, right
        // and bottom: the arcs center on the visible corners, not the padded
        // rect. The right/bottom bounds stay exclusive (+ 1).
        let key = RegionKey {
            ox: 7,
            oy: 0,
            width: 866,
            height: 620,
            dpi: 96,
            zoomed: false,
        };
        assert_eq!(corner_region_args(key), Some((7, 0, 874, 621, 16, 16)));
    }

    #[test]
    fn visible_box_matches_rect_when_dwm_agrees() {
        // Plain VMs: extended bounds equal the rect, so the region is exactly
        // what the old code built (offsets zero, full size).
        assert_eq!(
            visible_box(104, 104, 880, 620, 104, 104, 880, 620),
            (0, 0, 880, 620)
        );
    }

    #[test]
    fn visible_box_cuts_invisible_padding() {
        // GPU host: 7px invisible borders left/right/bottom, none on top.
        assert_eq!(
            visible_box(100, 100, 894, 620, 107, 100, 880, 620),
            (7, 0, 880, 620)
        );
    }

    #[test]
    fn visible_box_falls_back_without_bounds() {
        assert_eq!(
            visible_box(100, 100, 880, 620, 0, 0, 0, 0),
            (0, 0, 880, 620)
        );
        assert_eq!(
            visible_box(100, 100, 880, 620, 100, 100, -5, 620),
            (0, 0, 880, 620)
        );
    }

    #[test]
    fn visible_box_clamps_runaway_bounds() {
        // Bounds must never escape the rect: clamp origin and size.
        assert_eq!(
            visible_box(100, 100, 880, 620, 0, 0, 2000, 2000),
            (0, 0, 880, 620)
        );
        assert_eq!(
            visible_box(100, 100, 880, 620, 2000, 2000, 880, 620),
            (0, 0, 880, 620)
        );
    }

    #[test]
    fn blur_behind_disable_uses_enable_flag_cleared() {
        // DWM_BB_ENABLE is 1. fEnable false is 0, so only that flag is named
        // and no blur region or maximized transition is set.
        let (flags, enable) = blur_behind_off();
        assert_eq!(flags, DWM_BB_ENABLE);
        assert_eq!(enable, 0);
        assert_eq!(DWM_BB_ENABLE, 1);
    }

    #[test]
    fn backdrop_accent_policy_ordering() {
        assert!(BackdropMode::ClearGlass.uses_accent_policy());
        assert!(BackdropMode::CrystalAcrylic.uses_accent_policy());
        assert!(!BackdropMode::None.uses_accent_policy());
        assert!(!BackdropMode::Mica.uses_accent_policy());
        assert!(!BackdropMode::Acrylic.uses_accent_policy());
        assert!(!BackdropMode::Tabbed.uses_accent_policy());

        // Leaving Liquid Glass for Cinder (Mica or None) clears WCA before DWM.
        assert!(should_clear_accent_before_dwm(
            Some(BackdropMode::ClearGlass),
            BackdropMode::Mica
        ));
        assert!(should_clear_accent_before_dwm(
            Some(BackdropMode::ClearGlass),
            BackdropMode::None
        ));
        assert!(should_clear_accent_before_dwm(
            Some(BackdropMode::CrystalAcrylic),
            BackdropMode::Mica
        ));
        // Staying in Mica (e.g. dark/light toggle) or None -> Mica never sends ACCENT_DISABLED.
        assert!(!should_clear_accent_before_dwm(
            Some(BackdropMode::Mica),
            BackdropMode::Mica
        ));
        assert!(!should_clear_accent_before_dwm(
            Some(BackdropMode::None),
            BackdropMode::Mica
        ));
        // Switching into an accent-policy mode applies the new policy after DWMSBT_NONE.
        assert!(!should_clear_accent_before_dwm(
            Some(BackdropMode::Mica),
            BackdropMode::ClearGlass
        ));
        // Unknown previous state clears conservatively before DWM backdrop modes.
        assert!(should_clear_accent_before_dwm(None, BackdropMode::Mica));
        assert!(!should_clear_accent_before_dwm(None, BackdropMode::ClearGlass));
    }

    #[test]
    fn accent_policy_suspends_when_hidden_or_minimized() {
        for mode in [BackdropMode::ClearGlass, BackdropMode::CrystalAcrylic] {
            assert!(!should_suspend_accent_policy(mode, true, false));
            assert!(should_suspend_accent_policy(mode, false, false));
            assert!(should_suspend_accent_policy(mode, true, true));
            assert!(should_suspend_accent_policy(mode, false, true));
        }
        for mode in [
            BackdropMode::None,
            BackdropMode::Mica,
            BackdropMode::Acrylic,
            BackdropMode::Tabbed,
        ] {
            assert!(!should_suspend_accent_policy(mode, false, true));
            assert!(!should_suspend_accent_policy(mode, false, false));
        }
    }

    #[test]
    fn invalid_hwnd_returns_err() {
        let err = apply_window_chrome(0).expect_err("hwnd 0 is not a window");
        assert!(matches!(err, ChromeError::NoWindow));
        // The process is still here. A DWM rejection is also Err, not a panic.
        let dwm = apply_window_chrome(1);
        assert!(dwm.is_err(), "bogus hwnd must fail open, got {dwm:?}");
        eprintln!("forced-error probe hwnd 0: {err}");
        eprintln!("forced-error probe hwnd 1: {dwm:?}");
    }
}
