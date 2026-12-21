//! Desktop preview of the mobile app: resize the window to see the tab bar
//! (under 600px), the rail (600px) and the open rail (840px).
//!
//! With the `render` feature, `--render <dir>` draws every screen at phone
//! (390 x 844) and tablet (1000 x 700) size in light/dark x vi/en, headless.

fn main() -> Result<(), slint::PlatformError> {
    #[cfg(feature = "render")]
    {
        let args: Vec<String> = std::env::args().collect();
        if let Some(i) = args.iter().position(|a| a == "--render") {
            let dir = args.get(i + 1).map(String::as_str).unwrap_or("shots");
            return render(std::path::Path::new(dir));
        }
    }
    cino_ui_mobile::run(cino_ui::prefs::default_path(cino_ui_mobile::APP_ID))
}

#[cfg(feature = "render")]
fn render(dir: &std::path::Path) -> Result<(), slint::PlatformError> {
    use cino_ui_mobile::{AppWindow, Lang, Theme};
    use slint::ComponentHandle;
    cino_ui::render::init()?;
    let meta = cino_ui::render::Meta {
        app: "cino-ui-mobile".into(),
        app_version: env!("CARGO_PKG_VERSION").into(),
        ..Default::default()
    };
    // (screen, tab, picked row, sheet open, search text, width, height)
    let screens = [
        ("phone-home", 0, -1, false, "", 390, 844),
        ("phone-downloads", 1, 1, false, "", 390, 844),
        ("phone-search", 2, -1, false, "zip", 390, 844),
        ("phone-settings", 3, -1, false, "", 390, 844),
        ("phone-sheet", 1, -1, true, "", 390, 844),
        ("tablet-home", 0, -1, false, "", 1000, 700),
        ("fold-downloads", 1, -1, false, "", 700, 800),
    ];
    for (screen, tab, picked, sheet, query, w, h) in screens {
        for v in cino_ui::render::VARIANTS {
            let ui = AppWindow::new()?;
            let _kit = cino_ui_mobile::wire(&ui, None);
            ui.global::<Theme>().set_dark(v.dark);
            ui.global::<Lang>().set_english(v.english);
            ui.set_tab(tab);
            ui.set_picked(picked);
            ui.set_adding(sheet);
            ui.set_query(query.into());
            ui.invoke_search(query.into());
            ui.show()?;
            let path = dir.join(v.file_name(screen));
            let mut m = meta.with(v, w, h, 2.0);
            m.screen = screen.into();
            cino_ui::render::save(ui.window(), &path, &m).map_err(|e| slint::PlatformError::Other(e.to_string()))?;
            println!("{}", path.display());
            ui.hide()?;
        }
    }
    Ok(())
}
