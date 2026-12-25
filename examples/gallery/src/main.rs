//! The cino-ui gallery. `cargo run -p cino-ui-gallery`
//!
//! Capture (step 15):
//!   cargo run -p cino-ui-gallery -- --page chrome --theme dark --lang en
//!       --size 1280x800 --freeze --out shot.png
//!   --capture-os forces the PowerShell window screenshot.
//!   --selftest dlg runs DLG-02b and DLG-05b.
//!   --selftest focus runs the tab-order characterization.

mod png;
#[cfg(test)]
mod a11y_tests;
#[cfg(test)]
mod keyboard_tests;
#[cfg(test)]
mod layout_tests;
#[cfg(test)]
mod font_tests;
#[cfg(test)]
mod chart_tests;
#[cfg(test)]
mod logo_tests;
#[cfg(test)]
mod material_tests;
#[cfg(test)]
mod windows_tests;
#[cfg(test)]
mod data_parts_tests;
#[cfg(test)]
mod mobile_parts_tests;
#[cfg(test)]
mod mobile_tests;

slint::include_modules!();

use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

fn main() -> Result<(), slint::PlatformError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--selftest") {
        let which = arg_value(&args, "--selftest").unwrap_or_else(|| "dlg".into());
        let code = if which == "focus" {
            selftest_focus()?
        } else {
            selftest_dlg()?
        };
        std::process::exit(code);
    }
    if let Some(dir) = arg_value(&args, "--render") {
        return render_pages(&args, Path::new(&dir));
    }
    if let Some(dir) = arg_value(&args, "--showcase") {
        return render_showcase(&args, Path::new(&dir));
    }
    if arg_value(&args, "--out").is_some() {
        if has_flag(&args, "--gallery") {
            return capture_gallery(&args);
        }
        return capture(&args);
    }
    interactive()
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn capture(args: &[String]) -> Result<(), slint::PlatformError> {
    let page = arg_value(args, "--page").unwrap_or_else(|| "chrome".into());
    let theme_name = arg_value(args, "--theme").unwrap_or_else(|| "dark".into());
    let lang = arg_value(args, "--lang").unwrap_or_else(|| "vi".into());
    let accent =
        arg_value(args, "--accent").unwrap_or_else(|| cino_ui::color::DEFAULT_ACCENT.into());
    let size = arg_value(args, "--size").unwrap_or_else(|| "1280x800".into());
    #[cfg(windows)]
    cino_ui::windows::select_backend();
    let out = arg_value(args, "--out").unwrap();
    let (width, height) = parse_size(&size);
    let dark = theme_name != "light";
    let english = lang == "en";
    let freeze = has_flag(args, "--freeze");
    let use_os = has_flag(args, "--capture-os") || (cfg!(windows) && !has_flag(args, "--snapshot"));
    let close_hover = has_flag(args, "--close-hover");
    let show_ring = !has_flag(args, "--pointer");

    let ui = ProbeWindow::new()?;
    let theme = ui.global::<Theme>();
    theme.set_dark(dark);
    if let Some(c) = cino_ui::color::parse_slint(&accent) {
        theme.set_accent(c);
    }
    ui.global::<Lang>().set_english(english);
    if freeze {
        ui.global::<Motion>().set_reduced(true);
    }
    ui.set_probe(page.clone().into());
    ui.set_close_hover(close_hover);
    ui.set_show_ring(show_ring && page == "focus");
    ui.window()
        .set_size(slint::LogicalSize::new(width as f32, height as f32));

    let weak = ui.as_weak();
    let out_path = PathBuf::from(&out);
    let logical_w = width;
    let status = Rc::new(Cell::new(0i32));
    let status_timer = status.clone();
    ui.show()?;
    #[cfg(windows)]
    {
        cino_ui::windows::apply_chrome_when_ready(&ui);
    }
    slint::Timer::single_shot(std::time::Duration::from_millis(500), move || {
        let Some(ui) = weak.upgrade() else {
            status_timer.set(1);
            let _ = slint::quit_event_loop();
            return;
        };
        let scale = ui.window().scale_factor();
        let ok = if use_os {
            os_capture("cino-ui-probe", &out_path, logical_w)
        } else {
            match ui.window().take_snapshot() {
                Ok(buf) => match png::save_png(&out_path, &buf) {
                    Ok(()) => {
                        let metadata_ok =
                            write_meta(&out_path, scale, buf.width(), buf.height(), 0, "snapshot");
                        println!(
                            "snapshot {}x{} scale {scale} -> {}",
                            buf.width(),
                            buf.height(),
                            out_path.display()
                        );
                        metadata_ok
                    }
                    Err(err) => {
                        eprintln!("snapshot save failed: {err}");
                        os_capture("cino-ui-probe", &out_path, logical_w)
                    }
                },
                Err(err) => {
                    eprintln!("snapshot api failed: {err}");
                    os_capture("cino-ui-probe", &out_path, logical_w)
                }
            }
        };
        status_timer.set(if ok { 0 } else { 1 });
        let _ = slint::quit_event_loop();
    });
    ui.run()?;
    if status.get() != 0 {
        std::process::exit(status.get());
    }
    Ok(())
}

fn write_meta(out: &Path, scale: f32, phys_w: u32, phys_h: u32, _margin: i32, _kind: &str) -> bool {
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/shot_metadata.py");
    std::process::Command::new("python")
        .arg(script)
        .arg("--out")
        .arg(out)
        .arg("--commit")
        .arg(env!("CINO_UI_CAPTURE_COMMIT"))
        .arg("--kit-version")
        .arg(env!("CINO_UI_CAPTURE_VERSION"))
        .arg("--width")
        .arg(phys_w.to_string())
        .arg("--height")
        .arg(phys_h.to_string())
        .arg("--scale")
        .arg(scale.to_string())
        .status()
        .is_ok_and(|status| status.success())
}

fn os_capture(title: &str, out: &Path, logical_width: u32) -> bool {
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/os_capture.py");
    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut command = std::process::Command::new("python");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW: no capture-console occlusion
    }
    let result = command
        .arg(&script)
        .arg("-Title")
        .arg(title)
        .arg("-Out")
        .arg(out)
        .arg("-LogicalWidth")
        .arg(logical_width.to_string())
        .arg("-Commit")
        .arg(env!("CINO_UI_CAPTURE_COMMIT"))
        .arg("-KitVersion")
        .arg(env!("CINO_UI_CAPTURE_VERSION"))
        .status();
    match result {
        Ok(status) if status.success() => {
            println!("os-capture -> {}", out.display());
            true
        }
        Ok(status) => {
            eprintln!("os-capture exit {}", status.code().unwrap_or(1));
            false
        }
        Err(err) => {
            eprintln!("os-capture spawn failed: {err}");
            false
        }
    }
}

// Capture the same GalleryWindow used by the interactive entry point.
fn capture_gallery(args: &[String]) -> Result<(), slint::PlatformError> {
    #[cfg(windows)]
    cino_ui::windows::select_backend();
    let ui = GalleryWindow::new()?;
    ui.set_version(cino_ui::VERSION.into());
    cino_ui::bind_materials!(ui.global::<Material>());
    // The pages before "Materials" show the kit as it is without one.
    ui.global::<Material>().set_bound(false);
    let _charts = cino_ui::bind_charts!(ui, Charts);
    ui.global::<Theme>()
        .set_dark(arg_value(args, "--theme").as_deref() != Some("light"));
    ui.global::<Lang>()
        .set_english(arg_value(args, "--lang").as_deref() == Some("en"));
    ui.global::<Motion>()
        .set_reduced(has_flag(args, "--freeze"));
    // Liquid Glass shots: --glass, --icon-style line|clear|color.
    if has_flag(args, "--glass") {
        ui.global::<Theme>().set_family(1);
    }
    if let Some(style) = arg_value(args, "--icon-style") {
        let index = match style.as_str() {
            "clear" => 1,
            "color" => 2,
            _ => 0,
        };
        ui.global::<Theme>().set_glass_icon_style(index);
    }
    let page = arg_value(args, "--page").unwrap_or_else(|| "controls".into());
    let (page_index, dialog, sheet) = gallery_capture_state(&page);
    ui.set_page(page_index);
    ui.set_dialog_open(dialog);
    ui.set_sheet_open(sheet);
    ui.set_mobile_sheet_open(page == "mobile-sheet");
    let (width, height) =
        parse_size(&arg_value(args, "--size").unwrap_or_else(|| "880x620".into()));
    ui.window()
        .set_size(slint::LogicalSize::new(width as f32, height as f32));
    ui.show()?;
    #[cfg(windows)]
    let _frame_binding = apply_gallery_frame(&ui, false);
    let out = PathBuf::from(arg_value(args, "--out").unwrap());
    let status = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let result = status.clone();
    let weak = ui.as_weak();
    let activate = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(300), move || {
        if let Some(ui) = activate.upgrade() {
            cino_ui::window::bring_to_front(ui.window());
        }
    });
    let use_os = cfg!(windows) && !has_flag(args, "--snapshot");
    slint::Timer::single_shot(std::time::Duration::from_millis(700), move || {
        if !use_os {
            // Off Windows (or with --snapshot): the renderer's own picture.
            let ok = weak.upgrade().is_some_and(|ui| match ui.window().take_snapshot() {
                Ok(buf) => png::save_png(&out, &buf).is_ok(),
                Err(err) => {
                    eprintln!("snapshot api failed: {err}");
                    false
                }
            });
            result.store(ok, std::sync::atomic::Ordering::Relaxed);
            let _ = slint::quit_event_loop();
            return;
        }
        if weak.upgrade().is_some() {
            // Keep the UI event loop running while foreground activation and
            // DWM composition settle. A blocking helper can capture the prior
            // desktop contents even when GetForegroundWindow is correct.
            std::thread::spawn(move || {
                result.store(
                    os_capture("Cino UI gallery", &out, width),
                    std::sync::atomic::Ordering::Relaxed,
                );
                let _ = slint::invoke_from_event_loop(|| {
                    let _ = slint::quit_event_loop();
                });
            });
        } else {
            let _ = slint::quit_event_loop();
        }
    });
    ui.run()?;
    if !status.load(std::sync::atomic::Ordering::Relaxed) {
        std::process::exit(1);
    }
    Ok(())
}

fn gallery_capture_state(page: &str) -> (i32, bool, bool) {
    let index = match page {
        "lists" | "sheet" => 1,
        "dialog" | "dialogs" => 2,
        "icons" => 3,
        "appearance" => 4,
        "layouts" => 5,
        "inputs" => 6,
        "mobile" | "mobile-sheet" => 7,
        "materials" | "glass" | "paper" | "ink" => 8,
        "live" => 9,
        "charts" => 10,
        "windows" => 11,
        "parts" => 12,
        _ => 0,
    };
    (index, page == "dialog", page == "sheet")
}

#[cfg(windows)]
fn apply_gallery_frame(ui: &GalleryWindow, start_glass: bool) -> slint::Timer {
    let backdrop = if start_glass && !cino_ui::windows::should_reduce_transparency() {
        cino_ui::windows::BackdropMode::Acrylic
    } else {
        cino_ui::windows::BackdropMode::None
    };
    let config = cino_ui::windows::FrameConfig {
        // Theme owns the radius token; Rust receives the very same value.
        radius: ui.global::<Theme>().get_r_window() as i32,
        corners: cino_ui::windows::CornerMode::Auto,
        backdrop,
        ..Default::default()
    };
    cino_ui::windows::bind_frame(ui, config, |ui, config, state| {
        ui.set_frame(WindowFrame {
            native: state.native,
            active: state.active,
            maximized: state.maximized,
            resizable: config.resizable,
            minimize: config.minimize,
            maximize: config.maximize,
            radius: config.radius as f32,
            caption_height: config.caption_height as f32,
            button_width: config.button_width as f32,
            button_height: config.button_height as f32,
            hover_hit: state.hover_hit,
            pressed_hit: state.pressed_hit,
            smooth: state.smooth,
        });
    })
}

/// Backdrop for the current family and the Frosted background setting.
/// Cinder gets Mica only when frosted is on and DWM rounds the corners;
/// `Theme.mica-active` turns true only after Mica was applied, so a failed
/// call leaves Cinder solid instead of see-through.
#[cfg(windows)]
fn apply_gallery_backdrop(ui: &GalleryWindow) {
    use cino_ui::windows::{set_window_backdrop, should_reduce_transparency, BackdropMode};
    let theme = ui.global::<Theme>();
    let dark = theme.get_dark();
    let reduce = should_reduce_transparency();
    let want_mica = theme.get_family() == 0
        && theme.get_frosted()
        && !reduce
        && ui.get_frame().native
        && ui.get_frame().smooth;
    let mode = if theme.get_family() == 1 && !reduce {
        if theme.get_frosted() {
            // Frosted ON: dense Windows 11 Acrylic veil for maximum legibility on busy backgrounds.
            BackdropMode::Acrylic
        } else {
            // Frosted OFF: real-time ClearGlass blur without Windows' heavy luminosity coat,
            // so Regular (45%), Clear (20%), and Crystal (5%) step cleanly from frosted to crystal-clear.
            BackdropMode::ClearGlass
        }
    } else if want_mica {
        BackdropMode::Mica
    } else {
        BackdropMode::None
    };
    let applied = set_window_backdrop(ui.window(), mode, dark).is_ok();
    if std::env::var_os("GALLERY_DIAGNOSTICS").is_some() {
        eprintln!("KIT_BACKDROP {applied}");
    }
    theme.set_mica_active(want_mica && applied);
}

#[cfg(test)]
mod capture_tests {
    use super::gallery_capture_state;

    #[test]
    fn gallery_capture_opens_the_requested_overlay_only() {
        assert_eq!(gallery_capture_state("dialog"), (2, true, false));
        assert_eq!(gallery_capture_state("dialogs"), (2, false, false));
        assert_eq!(gallery_capture_state("sheet"), (1, false, true));
        assert_eq!(gallery_capture_state("lists"), (1, false, false));
        assert_eq!(gallery_capture_state("controls"), (0, false, false));
        assert_eq!(gallery_capture_state("appearance"), (4, false, false));
        assert_eq!(gallery_capture_state("icons"), (3, false, false));
    }
}

fn parse_size(size: &str) -> (u32, u32) {
    let mut parts = size.split('x');
    let w = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1280);
    let h = parts.next().and_then(|s| s.parse().ok()).unwrap_or(800);
    (w, h)
}

fn selftest_dlg() -> Result<i32, slint::PlatformError> {
    let mut failed = false;

    let pill = Dlg05bProbe::new()?;
    let weak = pill.as_weak();
    let pill_code = Rc::new(Cell::new(1i32));
    let pill_code_timer = pill_code.clone();
    pill.show()?;
    slint::Timer::single_shot(std::time::Duration::from_millis(40), move || {
        let Some(ui) = weak.upgrade() else {
            let _ = slint::quit_event_loop();
            return;
        };
        let initial = ui.get_fires();
        ui.set_left(0);
        let weak2 = weak.clone();
        let code2 = pill_code_timer.clone();
        slint::Timer::single_shot(std::time::Duration::from_millis(40), move || {
            let Some(ui) = weak2.upgrade() else {
                let _ = slint::quit_event_loop();
                return;
            };
            let _once = ui.get_fires();
            ui.set_left(0);
            let weak3 = weak2.clone();
            let code3 = code2.clone();
            slint::Timer::single_shot(std::time::Duration::from_millis(40), move || {
                let Some(ui) = weak3.upgrade() else {
                    let _ = slint::quit_event_loop();
                    return;
                };
                let twice = ui.get_fires();
                ui.set_left(4);
                let weak4 = weak3.clone();
                let code4 = code3.clone();
                slint::Timer::single_shot(std::time::Duration::from_millis(40), move || {
                    let Some(ui) = weak4.upgrade() else {
                        let _ = slint::quit_event_loop();
                        return;
                    };
                    ui.set_left(0);
                    let weak5 = weak4.clone();
                    let code5 = code4.clone();
                    slint::Timer::single_shot(std::time::Duration::from_millis(40), move || {
                        let Some(ui) = weak5.upgrade() else {
                            let _ = slint::quit_event_loop();
                            return;
                        };
                        let rearmed = ui.get_fires();
                        let once = 1;
                        let ok = initial == 0 && rearmed == 2;
                        if ok {
                            println!("PASS DLG-05b rearm {rearmed} (edge, second 0 ignored)");
                        } else {
                            println!("FAIL DLG-05b initial {initial} mid {once} twice-check rearm {rearmed}");
                        }
                        let _ = twice;
                        code5.set(if ok { 0 } else { 1 });
                        let _ = slint::quit_event_loop();
                    });
                });
            });
        });
    });
    pill.run()?;
    if pill_code.get() != 0 {
        failed = true;
    }

    let bare = Dlg02bProbe::new()?;
    bare.window().set_size(slint::LogicalSize::new(480.0, 80.0));
    bare.show()?;
    let _ = bare.window().take_snapshot();
    let right_gap = bare.get_footer_w() - (bare.get_button_x() + bare.get_button_w());
    let bare_ok = bare.get_button_x() > bare.get_footer_w() * 0.5 && right_gap.abs() <= 2.0;
    if bare_ok {
        println!(
            "PASS DLG-02b no-hint x {} w {} footer {} gap {right_gap}",
            bare.get_button_x(),
            bare.get_button_w(),
            bare.get_footer_w()
        );
    } else {
        println!(
            "FAIL DLG-02b no-hint x {} w {} footer {} gap {right_gap}",
            bare.get_button_x(),
            bare.get_button_w(),
            bare.get_footer_w()
        );
        failed = true;
    }
    let _ = bare.hide();

    let hinted = Dlg02bProbe::new()?;
    hinted.set_hint("Con han".into());
    hinted
        .window()
        .set_size(slint::LogicalSize::new(480.0, 80.0));
    hinted.show()?;
    let _ = hinted.window().take_snapshot();
    let gap = hinted.get_footer_w() - (hinted.get_button_x() + hinted.get_button_w());
    let hint_ok = hinted.get_button_x() > hinted.get_footer_w() * 0.5 && gap.abs() <= 2.0;
    if hint_ok {
        println!(
            "PASS DLG-02b hint x {} w {} footer {} gap {gap}",
            hinted.get_button_x(),
            hinted.get_button_w(),
            hinted.get_footer_w()
        );
    } else {
        println!(
            "FAIL DLG-02b hint x {} w {} footer {} gap {gap}",
            hinted.get_button_x(),
            hinted.get_button_w(),
            hinted.get_footer_w()
        );
        failed = true;
    }
    let _ = hinted.hide();

    Ok(if failed { 1 } else { 0 })
}

fn selftest_focus() -> Result<i32, slint::PlatformError> {
    #[cfg(windows)]
    cino_ui::windows::select_backend();
    let ui = ProbeWindow::new()?;
    ui.global::<Theme>().set_dark(true);
    if let Some(c) = cino_ui::color::parse_slint(cino_ui::color::DEFAULT_ACCENT) {
        ui.global::<Theme>().set_accent(c);
    }
    ui.global::<Lang>().set_english(true);
    ui.global::<Motion>().set_reduced(true);
    ui.set_probe("focus".into());
    ui.set_show_ring(false);
    ui.window().set_size(slint::LogicalSize::new(1280.0, 800.0));
    let weak = ui.as_weak();
    let status = Rc::new(Cell::new(1i32));
    let status_timer = status.clone();
    ui.show()?;
    #[cfg(windows)]
    {
        cino_ui::windows::apply_chrome_when_ready(&ui);
    }
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(400));
        let msg = send_tabs("{TAB}", 5);
        // The event loop must run after SendKeys returns, or the last tabs
        // are still queued when the log is read.
        std::thread::sleep(std::time::Duration::from_millis(700));
        let _ = tx.send(msg);
    });
    let weak_rev = weak.clone();
    // The helper can spend several seconds in EnumWindows on a busy desktop.
    // Recv on the UI thread before that returns deadlocks SendKeys, which
    // waits for this window to process the tabs. Wait long enough that the
    // helper has finished.
    slint::Timer::single_shot(std::time::Duration::from_millis(25000), move || {
        let sent = rx.recv().unwrap_or_else(|_| "no-send".into());
        println!("FOC-01 send {sent}");
        let Some(ui) = weak.upgrade() else {
            status_timer.set(1);
            let _ = slint::quit_event_loop();
            return;
        };
        let forward = ui.get_focus_log().to_string();
        println!("FOC-01 log {forward}");
        // Probe output, not a tracked screenshot: written under target/.
        let shot_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/probes");
        let _ = std::fs::create_dir_all(&shot_dir);
        let shot = shot_dir.join("focus-clipped-keyboard.png");
        if let Ok(buf) = ui.window().take_snapshot() {
            let _ = png::save_png(&shot, &buf);
            println!("FOC-04 snapshot {}", shot.display());
        }
        ui.set_focus_log("".into());
        let (tx2, rx2) = std::sync::mpsc::channel::<String>();
        std::thread::spawn(move || {
            let msg = send_tabs("+{TAB}", 4);
            std::thread::sleep(std::time::Duration::from_millis(700));
            let _ = tx2.send(msg);
        });
        let status_rev = status_timer.clone();
        slint::Timer::single_shot(std::time::Duration::from_millis(20000), move || {
            let sent = rx2.recv().unwrap_or_else(|_| "no-send".into());
            println!("FOC-02 send {sent}");
            let Some(ui) = weak_rev.upgrade() else {
                status_rev.set(1);
                let _ = slint::quit_event_loop();
                return;
            };
            let reverse = ui.get_focus_log().to_string();
            println!("FOC-02 log {reverse}");
            let forward_ok = forward == "switch,primary,field,secondary,clipped,";
            let reverse_ok = reverse == "secondary,field,primary,switch,";
            println!(
                "{}",
                if forward_ok {
                    "PASS FOC-01"
                } else {
                    "FAIL FOC-01"
                }
            );
            println!(
                "{}",
                if reverse_ok {
                    "PASS FOC-02"
                } else {
                    "FAIL FOC-02"
                }
            );
            status_rev.set(if forward_ok && reverse_ok { 0 } else { 1 });
            let _ = slint::quit_event_loop();
        });
    });
    ui.run()?;
    Ok(status.get())
}

fn send_tabs(key: &str, count: u32) -> String {
    // Real Tab keys. AppActivate loses the foreground lock when another
    // app is already in front, so the helper holds the probe on top
    // while the keys are sent. "{TAB}" and "+{TAB}" are passed as-is.
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/focus_sendkeys.py");
    match std::process::Command::new("python")
        .arg(&script)
        .arg("-Title")
        .arg("cino-ui-probe")
        .arg("-Key")
        .arg(key)
        .arg("-Count")
        .arg(count.to_string())
        .output()
    {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if text.is_empty() {
                String::from_utf8_lossy(&out.stderr).trim().to_string()
            } else {
                text
            }
        }
        Err(err) => format!("spawn {err}"),
    }
}

/// A window that shows `SetupLayout`: 0 install, 1 update with the season, 2 remove.
fn setup_window(from: &GalleryWindow, what: i32) -> Result<(SetupWindow, cino_ui::scene::stage::Stage), slint::PlatformError> {
    let setup = SetupWindow::new()?;
    cino_ui::bind_materials!(setup.global::<Material>());
    setup.global::<Theme>().set_dark(from.global::<Theme>().get_dark());
    setup.global::<Lang>().set_english(from.global::<Lang>().get_english());
    setup.global::<Motion>().set_reduced(from.global::<Motion>().get_reduced());
    let kind = if what == 1 { 4 } else { from.global::<Material>().get_kind() };
    setup.global::<Material>().set_kind(kind);
    setup.set_state(match what {
        1 => SetupState::Upgrade,
        2 => SetupState::Remove,
        _ => SetupState::Start,
    });
    let stage = cino_ui::bind_setup!(setup, SetupStage, cino_ui::scene::mark::Mark::default());
    let weak = setup.as_weak();
    setup.on_close(move || {
        if let Some(ui) = weak.upgrade() {
            let _ = ui.hide();
        }
    });
    let weak = setup.as_weak();
    setup.on_drag(move || {
        if let Some(ui) = weak.upgrade() {
            cino_ui::window::drag(ui.window());
        }
    });
    Ok((setup, stage))
}

fn interactive() -> Result<(), slint::PlatformError> {
    #[cfg(windows)]
    cino_ui::windows::select_backend();
    let ui = GalleryWindow::new()?;
    ui.set_version(cino_ui::VERSION.into());
    cino_ui::bind_materials!(ui.global::<Material>());
    // The pages before "Materials" show the kit as it is without one.
    ui.global::<Material>().set_bound(false);
    let charts = cino_ui::bind_charts!(ui, Charts);
    cino_ui::bind_drops!(ui, Drops, charts);

    let saved_dark = std::env::var("GALLERY_LIGHT").is_err();
    let start_glass = std::env::var("GALLERY_GLASS").is_ok();
    let saved_accent =
        std::env::var("GALLERY_ACCENT").unwrap_or_else(|_| cino_ui::color::DEFAULT_ACCENT.into());
    let theme = ui.global::<Theme>();
    theme.set_dark(saved_dark);
    if start_glass {
        theme.set_family(1);
    }
    #[cfg(windows)]
    theme.set_reduced_transparency(cino_ui::windows::should_reduce_transparency());
    let start_style = match std::env::var("GALLERY_GLASS_STYLE")
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "clear" | "1" => 1,
        "crystal" | "2" => 2,
        _ => 0,
    };
    theme.set_glass_style(start_style);
    if let Ok(op) = std::env::var("GALLERY_GLASS_OPACITY") {
        if let Ok(v) = op.parse::<f32>() {
            theme.set_glass_opacity(v.clamp(0.0, 1.0));
        }
    } else if std::env::var("GALLERY_GLASS_STYLE").is_ok() {
        let default_op = match start_style {
            1 => 0.20,
            2 => 0.05,
            _ => 0.45,
        };
        theme.set_glass_opacity(default_op);
    }
    if let Some(c) = cino_ui::color::parse_slint(&saved_accent) {
        theme.set_accent(c);
    }
    // GALLERY_FROSTED: start with the frosted background on (Liquid Glass
    // takes it at once; Cinder still waits for `mica-active`).
    if std::env::var("GALLERY_FROSTED").is_ok() {
        theme.set_frosted(true);
    }
    // Contrast theme and text size: the OS settings on Windows; for
    // screenshots anywhere, GALLERY_HC=dark (Aquatic) or light (Desert)
    // and GALLERY_TEXT_SCALE=1.0..2.25.
    #[cfg(windows)]
    {
        if let Some(p) = cino_ui::windows::contrast_palette() {
            theme.set_contrast_colors(cino_ui::contrast_colors!(ContrastColors, p));
            theme.set_high_contrast(true);
        }
        theme.set_text_scale(cino_ui::windows::text_scale_factor());
    }
    match std::env::var("GALLERY_HC").unwrap_or_default().as_str() {
        "" => {}
        hc => {
            use cino_ui::accessibility::ContrastPalette;
            let colors = if hc == "light" { ContrastPalette::DESERT } else { ContrastPalette::AQUATIC };
            theme.set_contrast_colors(cino_ui::contrast_colors!(
                ContrastColors,
                ContrastPalette::from_rgb(colors)
            ));
            theme.set_high_contrast(true);
        }
    }
    if let Some(v) = std::env::var("GALLERY_TEXT_SCALE").ok().and_then(|v| v.parse::<f32>().ok()) {
        theme.set_text_scale(v.clamp(1.0, 2.25));
    }
    // GALLERY_COMPACT=1 (or --compact) shows the compact density.
    if std::env::var("GALLERY_COMPACT").is_ok_and(|v| v == "1") || std::env::args().any(|a| a == "--compact") {
        theme.set_compact(true);
    }
    // GALLERY_TOUCH=1 (or --touch) shows the touch density (44px controls).
    if std::env::var("GALLERY_TOUCH").is_ok_and(|v| v == "1") || std::env::args().any(|a| a == "--touch") {
        theme.set_touch(true);
    }
    let showcase_cache: Rc<RefCell<HashMap<(bool, i32), slint::Image>>> = Default::default();
    let get_showcase = {
        let cache = showcase_cache.clone();
        move |dark: bool, style: i32| -> slint::Image {
            let mut map = cache.borrow_mut();
            map.entry((dark, style))
                .or_insert_with(|| {
                    cino_ui::glass::render_showcase_scene_styled(
                        640,
                        240,
                        dark,
                        cino_ui::glass::GlassMaterial::from_index(style),
                    )
                })
                .clone()
        }
    };
    ui.set_glass_showcase(get_showcase(saved_dark, start_style));
    ui.global::<Lang>()
        .set_english(std::env::var("GALLERY_EN").is_ok());
    // Auto for dark mode, language and accent, where the system tells them.
    let look = cino_ui::prefs::os_look();
    cino_ui::set_os_look!(ui.global::<AppearanceEvents>(), look);
    let w = ui.as_weak();
    let _look_watch = cino_ui::prefs::watch_look(look, move |look| {
        if let Some(ui) = w.upgrade() {
            let events = ui.global::<AppearanceEvents>();
            cino_ui::set_os_look!(&events, look);
            events.invoke_follow_os();
        }
    });
    // GALLERY_FONT="Be Vietnam Pro": start in another font family.
    if let Ok(font) = std::env::var("GALLERY_FONT") {
        ui.global::<Theme>().set_font(font.into());
    }
    if let Ok(p) = std::env::var("GALLERY_PAGE") {
        ui.set_page(p.parse().unwrap_or(0));
    }
    ui.set_dialog_open(std::env::var("GALLERY_DIALOG").is_ok());
    ui.set_sheet_open(std::env::var("GALLERY_SHEET").is_ok());

    let w = ui.as_weak();
    ui.on_close_window(move || {
        if let Some(ui) = w.upgrade() {
            let _ = ui.hide();
        }
    });
    let w = ui.as_weak();
    ui.on_minimize_window(move || {
        if let Some(ui) = w.upgrade() {
            cino_ui::window::minimize(ui.window());
        }
    });
    let w = ui.as_weak();
    let from = ui.as_weak();
    // The last setup window that was opened, and its scenes.
    let opened = RefCell::new(None);
    ui.on_open_setup(move |what| {
        let Some(ui) = from.upgrade() else { return };
        match setup_window(&ui, what) {
            Ok(setup) => {
                let _ = setup.0.show();
                opened.replace(Some(setup));
            }
            Err(e) => eprintln!("setup window: {e}"),
        }
    });
    ui.on_drag_window(move || {
        if let Some(ui) = w.upgrade() {
            cino_ui::window::drag(ui.window());
        }
    });
    let w = ui.as_weak();
    ui.on_resize_window(move |edge| {
        if let Some(ui) = w.upgrade() {
            cino_ui::window::resize(ui.window(), edge);
        }
    });

    let w = ui.as_weak();
    ui.on_set_family(move |idx| {
        if let Some(ui) = w.upgrade() {
            #[cfg(windows)]
            apply_gallery_backdrop(&ui);
            #[cfg(not(windows))]
            let _ = &ui;
        }
        println!("save family = {idx}");
    });
    let w = ui.as_weak();
    ui.on_set_frosted(move |on| {
        if let Some(ui) = w.upgrade() {
            #[cfg(windows)]
            apply_gallery_backdrop(&ui);
            #[cfg(not(windows))]
            let _ = &ui;
        }
        println!("save frosted = {on}");
    });
    let w = ui.as_weak();
    let get_showcase_style = get_showcase.clone();
    ui.on_set_glass_style(move |idx| {
        if let Some(ui) = w.upgrade() {
            #[cfg(windows)]
            apply_gallery_backdrop(&ui);
            let dark = ui.global::<Theme>().get_dark();
            ui.set_glass_showcase(get_showcase_style(dark, idx));
        }
        println!("save glass_style = {idx}");
    });
    ui.on_set_glass_opacity(|v| println!("save glass_opacity = {v:.2}"));
    let w = ui.as_weak();
    let get_showcase_dark = get_showcase.clone();
    ui.on_set_dark(move |on| {
        #[cfg(windows)]
        cino_ui::windows::set_menu_theme(on);
        if let Some(ui) = w.upgrade() {
            // Mica and Acrylic pick their light or dark tint when applied.
            #[cfg(windows)]
            if ui.global::<Theme>().get_mica_active() || ui.global::<Theme>().get_family() == 1 {
                apply_gallery_backdrop(&ui);
            }
            let style = ui.global::<Theme>().get_glass_style();
            ui.set_glass_showcase(get_showcase_dark(on, style));
        }
        println!("save dark = {on}");
    });
    let w = ui.as_weak();
    ui.on_set_accent(move |c| {
        println!("save accent = {}", cino_ui::color::slint_to_hex(c));
        if let Some(ui) = w.upgrade() {
            ui.global::<Theme>().set_accent(c);
        }
    });
    ui.on_set_language(|en| println!("save english = {en}"));

    let items = Rc::new(VecModel::from(vec![
        SharedString::from("example.com"),
        "*.cino.dev".into(),
    ]));
    ui.set_list_items(ModelRc::from(items.clone()));
    let w = ui.as_weak();
    let model = items.clone();
    ui.on_list_add(move |text| {
        let Some(ui) = w.upgrade() else { return };
        let t = text.trim().to_lowercase();
        let en = ui.global::<Lang>().get_english();
        if t.is_empty() || t.contains(' ') || !t.contains('.') {
            ui.set_list_error(
                if en {
                    "Not a domain name"
                } else {
                    "Không phải tên miền"
                }
                .into(),
            );
            return;
        }
        ui.set_list_error("".into());
        if !model.iter().any(|x| x == t.as_str()) {
            model.push(t.as_str().into());
        }
        ui.set_list_highlight(t.as_str().into());
    });
    let model = items.clone();
    ui.on_list_remove(move |text| {
        if let Some(i) = model.iter().position(|x| x == text) {
            model.remove(i);
        }
    });

    wire_table(&ui);

    ui.show()?;
    #[cfg(windows)]
    let _frame_binding = apply_gallery_frame(&ui, start_glass);
    #[cfg(windows)]
    {
        cino_ui::windows::set_menu_theme(saved_dark);
        if start_glass && !cino_ui::windows::should_reduce_transparency() {
            let w = ui.as_weak();
            slint::Timer::single_shot(std::time::Duration::from_millis(120), move || {
                if let Some(ui) = w.upgrade() {
                    apply_gallery_backdrop(&ui);
                }
            });
        }
    }
    #[cfg(windows)]
    if std::env::var_os("GALLERY_DIAGNOSTICS").is_some() {
        let weak = ui.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(500), move || {
            if let Some(ui) = weak.upgrade() {
                let t = ui.global::<Theme>();
                let c = t.get_accent();
                eprintln!(
                    "KIT_STATE {} {} {} {} {:.2} {} {} #{:02x}{:02x}{:02x}",
                    ui.get_page(), ui.global::<Lang>().get_english(), t.get_dark(),
                    t.get_glass_style(), t.get_glass_opacity(), t.get_family(),
                    t.get_reduced_transparency(), c.red(), c.green(), c.blue()
                );
            }
        });
    }
    // GALLERY_SNAPSHOT=<file.png>: render the window as configured by the
    // GALLERY_* variables above, save Slint's own snapshot (alpha kept, so a
    // Liquid Glass shot can be laid over any backdrop) and quit. Works on
    // any host, Linux under Xvfb included. GALLERY_SIZE=<w>x<h> sets the
    // window size for the shot.
    if let Ok(path) = std::env::var("GALLERY_SNAPSHOT") {
        if let Ok(size) = std::env::var("GALLERY_SIZE") {
            let (width, height) = parse_size(&size);
            ui.window()
                .set_size(slint::LogicalSize::new(width as f32, height as f32));
        }
        let w = ui.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(900), move || {
            if let Some(ui) = w.upgrade() {
                match ui.window().take_snapshot() {
                    Ok(buf) => match png::save_png(Path::new(&path), &buf) {
                        Ok(()) => println!("snapshot {}x{} -> {path}", buf.width(), buf.height()),
                        Err(err) => eprintln!("snapshot save failed: {err}"),
                    },
                    Err(err) => eprintln!("snapshot api failed: {err}"),
                }
            }
            let _ = slint::quit_event_loop();
        });
    }
    ui.run()
}

/// Sorts the DataTable demo when a header asks: the app owns the order.
fn wire_table(ui: &GalleryWindow) {
    let w = ui.as_weak();
    ui.on_table_sort(move |column, order| {
        let Some(ui) = w.upgrade() else { return };
        let rows = ui.get_table_rows();
        // Names are unique here, so the picked row is found again by name.
        let picked = rows.row_data(ui.get_table_pick().max(0) as usize).and_then(|r| r.row_data(0));
        let mut v: Vec<ModelRc<SharedString>> = rows.iter().collect();
        let key = |r: &ModelRc<SharedString>| -> (f64, String) {
            let cell = r.row_data(column as usize).unwrap_or_default().to_string();
            (table_sort_number(column, &cell), cell.to_lowercase())
        };
        v.sort_by(|a, b| {
            let (ka, kb) = (key(a), key(b));
            ka.0.partial_cmp(&kb.0).unwrap_or(std::cmp::Ordering::Equal).then(ka.1.cmp(&kb.1))
        });
        if order == SortOrder::Descending {
            v.reverse();
        }
        let pick = picked.and_then(|p| v.iter().position(|r| r.row_data(0).as_ref() == Some(&p)));
        ui.set_table_rows(ModelRc::new(VecModel::from(v)));
        ui.set_table_sort_column(column);
        ui.set_table_sort_order(order);
        if let Some(i) = pick {
            ui.set_table_pick(i as i32);
        }
    });
}

/// Size (column 2) sorts by bytes, date (column 3, dd/mm/yyyy) by day;
/// the other columns by text (0 here).
fn table_sort_number(column: i32, cell: &str) -> f64 {
    match column {
        2 => {
            let mut it = cell.split_whitespace();
            let n: f64 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0.0);
            let unit = match it.next().unwrap_or("") {
                "KB" => 1e3,
                "MB" => 1e6,
                "GB" => 1e9,
                _ => 1.0,
            };
            n * unit
        }
        3 => {
            let p: Vec<f64> = cell.split('/').filter_map(|x| x.parse().ok()).collect();
            if p.len() == 3 { p[2] * 10000.0 + p[1] * 100.0 + p[0] } else { 0.0 }
        }
        _ => 0.0,
    }
}

/// `--render <dir> [--pages controls,inputs] [--size 1100x760] [--scale 1]`:
/// every page in light/dark x vi/en through `cino_ui::render`, headless (no
/// display server), as `<page>-<light|dark>-<vi|en>.png` with sidecars.
/// The README and docs pictures: `--showcase <dir> [--only <name>]`.
/// `--phones <dir>` adds the phone picture from the screens that
/// `cino-ui-mobile --render <dir>` drew.
/// The setup window at the end of its work, in the season and in each material.
fn render_setups(only: &str, dir: &Path, meta: &cino_ui::render::Meta) -> Result<(), slint::PlatformError> {
    let looks = [("setup", 4), ("setup-porcelain", 0), ("setup-glass", 1), ("setup-paper", 2), ("setup-ink", 3), ("setup-tet", 5)];
    for (name, kind) in looks.into_iter().filter(|s| only.is_empty() || s.0 == only) {
        for v in cino_ui::render::VARIANTS {
            let ui = SetupWindow::new()?;
            ui.global::<Theme>().set_dark(v.dark);
            ui.global::<Lang>().set_english(v.english);
            ui.global::<Motion>().set_reduced(true);
            ui.global::<Material>().set_season(kind.max(4));
            ui.global::<Material>().set_kind(kind);
            ui.set_state(SetupState::Done);
            let stage = cino_ui::bind_setup!(ui, SetupStage, cino_ui::scene::mark::Mark::default());
            ui.window().dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: 1.5 });
            ui.show()?;
            stage.still();
            let path = dir.join(v.file_name(name));
            let mut m = meta.with(v, 760, 500, 1.5);
            m.screen = name.into();
            cino_ui::render::save(ui.window(), &path, &m).map_err(|e| slint::PlatformError::Other(e.to_string()))?;
            println!("{}", path.display());
            ui.hide()?;
        }
    }
    Ok(())
}

fn render_showcase(args: &[String], dir: &Path) -> Result<(), slint::PlatformError> {
    cino_ui::render::init()?;
    let only = arg_value(args, "--only").unwrap_or_default();
    let meta = cino_ui::render::Meta {
        app: "cino-ui-showcase".into(),
        app_version: env!("CARGO_PKG_VERSION").into(),
        commit: env!("CINO_UI_CAPTURE_COMMIT").into(),
        ..Default::default()
    };
    if only.is_empty() || only.starts_with("setup") {
        render_setups(&only, dir, &meta)?;
    }
    // (name, scene, Liquid Glass)
    let phones = arg_value(args, "--phones").map(PathBuf::from);
    let mut scenes = vec![("overview", 0, false), ("notes", 1, false), ("settings", 2, false), ("glass", 0, true), ("small", 4, false), ("small-tet", 4, false)];
    if phones.is_some() {
        scenes.push(("phones", 3, false));
    }
    for (name, scene, glass) in scenes.into_iter().filter(|s| only.is_empty() || s.0 == only) {
        for v in cino_ui::render::VARIANTS {
            let ui = ShowcaseWindow::new()?;
            let theme = ui.global::<Theme>();
            theme.set_dark(v.dark);
            theme.set_family(i32::from(glass));
            ui.global::<Lang>().set_english(v.english);
            ui.global::<Motion>().set_reduced(true);
            ui.set_scene(scene);
            let (width, height) = if scene == 4 { (960, 520) } else { (1360, 880) };
            if scene == 4 {
                cino_ui::bind_materials!(ui.global::<Material>());
                ui.global::<Material>().set_kind(if name == "small" { 4 } else { 5 });
            }
            if name == "settings" {
                theme.set_accent(slint::Color::from_rgb_u8(0xaf, 0x52, 0xde));
            }
            if let (3, Some(from)) = (scene, &phones) {
                let shots = ["phone-home", "phone-library", "phone-schedule"]
                    .map(|screen| slint::Image::load_from_path(&from.join(v.file_name(screen))));
                let shots = shots.into_iter().collect::<Result<Vec<_>, _>>();
                let shots = shots.map_err(|e| slint::PlatformError::Other(e.to_string()))?;
                ui.set_phones(slint::ModelRc::new(slint::VecModel::from(shots)));
            }
            ui.show()?;
            let path = dir.join(v.file_name(name));
            let mut m = meta.with(v, width, height, 1.5);
            m.screen = name.into();
            cino_ui::render::save(ui.window(), &path, &m)
                .map_err(|e| slint::PlatformError::Other(e.to_string()))?;
            println!("{}", path.display());
            ui.hide()?;
        }
    }
    Ok(())
}

fn render_pages(args: &[String], dir: &Path) -> Result<(), slint::PlatformError> {
    cino_ui::render::init()?;
    let pages = arg_value(args, "--pages")
        .unwrap_or_else(|| "controls,lists,dialogs,icons,appearance,layouts,inputs,mobile,materials,glass,paper,ink,live,charts".into());
    let (width, height) = parse_size(&arg_value(args, "--size").unwrap_or_else(|| "1100x760".into()));
    let scale: f32 = arg_value(args, "--scale").and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let meta = cino_ui::render::Meta {
        app: "cino-ui-gallery".into(),
        app_version: env!("CARGO_PKG_VERSION").into(),
        commit: env!("CINO_UI_CAPTURE_COMMIT").into(),
        ..Default::default()
    };
    for page in pages.split(',') {
        for v in cino_ui::render::VARIANTS {
            let ui = GalleryWindow::new()?;
            ui.global::<Theme>().set_dark(v.dark);
            ui.global::<Lang>().set_english(v.english);
            ui.global::<Motion>().set_reduced(true);
            ui.global::<Theme>().set_compact(has_flag(args, "--compact"));
            ui.global::<Theme>().set_touch(has_flag(args, "--touch"));
            cino_ui::bind_materials!(ui.global::<Material>());
            let _charts = cino_ui::bind_charts!(ui, Charts);
            ui.global::<Material>().set_kind(match page {
                "glass" => 1,
                "paper" => 2,
                "ink" => 3,
                _ => 0,
            });
            let (index, dialog, sheet) = gallery_capture_state(page);
            ui.set_page(index);
            ui.global::<Material>().set_bound(index >= 8);
            ui.set_dialog_open(dialog);
            ui.set_sheet_open(sheet);
            ui.set_mobile_sheet_open(page == "mobile-sheet");
            ui.show()?;
            let path = dir.join(v.file_name(page));
            let mut m = meta.with(v, width, height, scale);
            m.screen = page.into();
            cino_ui::render::save(ui.window(), &path, &m)
                .map_err(|e| slint::PlatformError::Other(e.to_string()))?;
            println!("{}", path.display());
            ui.hide()?;
        }
    }
    Ok(())
}
