//! The cino-ui gallery. `cargo run -p cino-ui-gallery`
//!
//! Also the reference for the Rust wiring every app does: apply the saved
//! theme before the first show, save on change, Rust owns Theme.accent.

slint::include_modules!();

use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::rc::Rc;

fn main() -> Result<(), slint::PlatformError> {
    let ui = GalleryWindow::new()?;

    // A real app loads these from its config file (see README).
    let saved_dark = std::env::var("GALLERY_LIGHT").is_err();
    let saved_accent = std::env::var("GALLERY_ACCENT").unwrap_or_else(|_| cino_ui::color::DEFAULT_ACCENT.into());
    let theme = ui.global::<Theme>();
    theme.set_dark(saved_dark);
    if let Some(c) = cino_ui::color::parse_slint(&saved_accent) {
        theme.set_accent(c);
    }
    ui.global::<Lang>().set_english(std::env::var("GALLERY_EN").is_ok());
    if let Ok(p) = std::env::var("GALLERY_PAGE") {
        ui.set_page(p.parse().unwrap_or(0));
    }
    ui.set_dialog_open(std::env::var("GALLERY_DIALOG").is_ok());
    ui.set_sheet_open(std::env::var("GALLERY_SHEET").is_ok());

    // --- Window chrome ---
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

    // --- Appearance: save at once, no Apply button ---
    ui.on_set_dark(|on| {
        // Theme.dark already flipped through the binding; save it here.
        #[cfg(windows)]
        cino_ui::windows::set_menu_theme(on);
        println!("save dark = {on}");
    });
    let w = ui.as_weak();
    ui.on_set_accent(move |c| {
        println!("save accent = {}", cino_ui::color::slint_to_hex(c));
        if let Some(ui) = w.upgrade() {
            // Rust sets the global back: single source of truth.
            ui.global::<Theme>().set_accent(c);
        }
    });
    ui.on_set_language(|en| println!("save english = {en}"));

    // --- ListSheet: Rust validates ---
    let items = Rc::new(VecModel::from(vec![SharedString::from("example.com"), "*.cino.dev".into()]));
    ui.set_list_items(ModelRc::from(items.clone()));
    let w = ui.as_weak();
    let model = items.clone();
    ui.on_list_add(move |text| {
        let Some(ui) = w.upgrade() else { return };
        let t = text.trim().to_lowercase();
        let en = ui.global::<Lang>().get_english();
        if t.is_empty() || t.contains(' ') || !t.contains('.') {
            ui.set_list_error(if en { "Not a domain name" } else { "Không phải tên miền" }.into());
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

    ui.show()?;
    #[cfg(windows)]
    {
        cino_ui::windows::apply_chrome(ui.window(), None);
        cino_ui::windows::set_menu_theme(saved_dark);
    }
    ui.run()
}
