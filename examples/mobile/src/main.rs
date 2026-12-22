//! Desktop preview of the mobile app: resize the window to see the tab bar
//! (under 600px), the rail (600px) and the open rail (840px).
//!
//! With the `render` feature, `--render <dir>` draws every screen at phone
//! (390 x 844) and tablet (1000 x 700) size in light/dark x vi/en, headless;
//! a word after it picks the screens whose name has it (`tablet`).

fn main() -> Result<(), slint::PlatformError> {
    #[cfg(feature = "render")]
    {
        let args: Vec<String> = std::env::args().collect();
        if let Some(i) = args.iter().position(|a| a == "--render") {
            let dir = args.get(i + 1).map(String::as_str).unwrap_or("shots");
            let only = args.get(i + 2).map(String::as_str).unwrap_or("");
            return render(std::path::Path::new(dir), only);
        }
    }
    cino_ui_mobile::run(cino_ui::prefs::default_path(cino_ui_mobile::APP_ID))
}

#[cfg(feature = "render")]
fn render(dir: &std::path::Path, only: &str) -> Result<(), slint::PlatformError> {
    use cino_ui_mobile::{AppWindow, Lang, Motion, Theme};
    use slint::ComponentHandle;
    cino_ui::render::init()?;
    let meta = cino_ui::render::Meta {
        app: "cino-ui-mobile".into(),
        app_version: env!("CARGO_PKG_VERSION").into(),
        ..Default::default()
    };
    // (screen, tab, what is open, width, height)
    let screens = [
        ("phone-home", 0, "", 390, 844),
        ("phone-downloads", 1, "undo", 390, 844),
        ("phone-detail", 1, "detail", 390, 844),
        ("phone-menu", 1, "menu", 390, 844),
        ("phone-search", 0, "search", 390, 844),
        ("phone-library", 2, "", 390, 844),
        ("phone-settings", 3, "", 390, 844),
        ("phone-sheet", 1, "sheet", 390, 844),
        ("phone-schedule", 3, "schedule", 390, 844),
        ("phone-intro", 0, "intro", 390, 844),
        ("tablet-home", 0, "", 1000, 700),
        ("tablet-downloads", 1, "detail", 1000, 700),
        ("fold-downloads", 1, "", 700, 800),
    ];
    for (screen, tab, open, w, h) in screens.into_iter().filter(|s| s.0.contains(only)) {
        for v in cino_ui::render::VARIANTS {
            let ui = AppWindow::new()?;
            let _kit = cino_ui_mobile::wire(&ui, None);
            ui.global::<Theme>().set_dark(v.dark);
            ui.global::<Lang>().set_english(v.english);
            ui.set_tab(tab);
            ui.global::<Motion>().set_reduced(true);
            ui.set_intro(open == "intro");
            ui.set_adding(open == "sheet");
            ui.set_planning(open == "schedule");
            ui.set_searching(open == "search");
            if open == "detail" || open == "menu" {
                ui.set_picked(1);
            }
            ui.set_detail(open == "detail");
            ui.set_menu(open == "menu");
            if open == "undo" {
                ui.invoke_remove(4);
            }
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
