//! The smallest app on cino-ui. `bootstrap!` loads the saved Appearance,
//! follows the OS accessibility settings and saves every change the user
//! makes in AppearanceGroup.

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    // Keep `kit` alive while the window runs: it watches the OS settings.
    let _kit = cino_ui::bootstrap!(ui, "cino-ui-starter");
    ui.run()
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::ComponentHandle;

    fn temp_file(name: &str) -> std::path::PathBuf {
        std::env::temp_dir()
            .join(format!("cino-ui-starter-{}-{name}", std::process::id()))
            .join(cino_ui::prefs::FILE_NAME)
    }

    #[test]
    fn bootstrap_restores_and_saves_appearance() {
        i_slint_backend_testing::init_no_event_loop();
        let path = temp_file("save");
        let saved = cino_ui::prefs::Appearance {
            material: Some(1),
            clarity: 0.25,
            dark: false,
            accent: "#34c759".into(),
            english: true,
            font: "Be Vietnam Pro".into(),
            compact: true,
            ..Default::default()
        };
        saved.save(&path).unwrap();

        let ui = AppWindow::new().unwrap();
        let kit = cino_ui::bootstrap!(ui, path: Some(path.clone()));
        let theme = ui.global::<Theme>();
        assert_eq!(kit.appearance, saved);
        assert_eq!(ui.global::<AppearanceEvents>().get_material(), 1);
        assert_eq!(ui.global::<AppearanceEvents>().get_clarity(), 0.25);
        assert!(!theme.get_dark());
        assert!(theme.get_compact());
        assert_eq!(theme.get_accent(), slint::Color::from_rgb_u8(0x34, 0xc7, 0x59));
        assert!(ui.global::<Lang>().get_english());
        assert_eq!(theme.get_font(), "Be Vietnam Pro");

        // A change in AppearanceGroup reaches the file.
        theme.set_dark(true);
        ui.global::<AppearanceEvents>().invoke_changed();
        assert!(cino_ui::prefs::Appearance::load(&path).dark);

        // A picked swatch becomes the accent and is saved.
        let pink = slint::Color::from_rgb_u8(0xff, 0x37, 0x5f);
        ui.global::<AppearanceEvents>().invoke_accent_picked(pink);
        assert_eq!(theme.get_accent(), pink);
        assert_eq!(cino_ui::prefs::Appearance::load(&path).accent, "#ff375f");
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn appearance_group_reports_changes() {
        // The real control, not the global: flip the dark mode switch on the
        // settings page and check the file.
        i_slint_backend_testing::init_no_event_loop();
        let path = temp_file("switch");
        let ui = AppWindow::new().unwrap();
        // Nothing to follow, on Windows too: the plain switch shows.
        cino_ui::prefs::Appearance::default().save(&path).unwrap();
        let _kit = cino_ui::bootstrap!(ui, path: Some(path.clone()));
        cino_ui::set_os_look!(ui.global::<AppearanceEvents>(), cino_ui::prefs::OsLook::default());
        ui.global::<Lang>().set_english(true);
        ui.set_page(1);
        ui.show().unwrap();
        let switch = i_slint_backend_testing::ElementQuery::from_root(&ui)
            .match_descendants()
            .match_accessible_role(i_slint_backend_testing::AccessibleRole::Switch)
            .match_accessible_label("Dark mode")
            .find_first()
            .expect("dark mode switch");
        assert!(ui.global::<Theme>().get_dark());
        switch.invoke_accessible_default_action();
        assert!(!ui.global::<Theme>().get_dark());
        assert!(!cino_ui::prefs::Appearance::load(&path).dark);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn no_path_saves_nothing() {
        i_slint_backend_testing::init_no_event_loop();
        let ui = AppWindow::new().unwrap();
        let kit = cino_ui::bootstrap!(ui, path: None);
        assert_eq!(kit.appearance, cino_ui::prefs::Appearance::first_run());
        ui.global::<AppearanceEvents>().invoke_changed();
    }

    /// Settings page of an app on a light, English system with a green accent.
    fn on_auto(path: &std::path::Path) -> (AppWindow, cino_ui::prefs::Kit) {
        i_slint_backend_testing::init_no_event_loop();
        let ui = AppWindow::new().unwrap();
        let kit = cino_ui::bootstrap!(ui, path: Some(path.to_path_buf()));
        system(&ui, false, true, [0x10, 0x7c, 0x10]);
        ui.set_page(1);
        ui.window().set_size(slint::LogicalSize::new(900., 900.));
        ui.show().unwrap();
        (ui, kit)
    }

    fn system(ui: &AppWindow, dark: bool, english: bool, accent: [u8; 3]) {
        let look = cino_ui::prefs::OsLook { dark: Some(dark), english: Some(english), accent: Some(accent) };
        let events = ui.global::<AppearanceEvents>();
        cino_ui::set_os_look!(&events, look);
        events.invoke_follow_os();
    }

    fn radio(ui: &AppWindow, group: &str, label: &str) -> i_slint_backend_testing::ElementHandle {
        use i_slint_backend_testing::{AccessibleRole, ElementQuery};
        ElementQuery::from_root(ui)
            .match_descendants()
            .match_accessible_role(AccessibleRole::RadioGroup)
            .match_accessible_label(group)
            .match_descendants()
            .match_accessible_role(AccessibleRole::RadioButton)
            .match_accessible_label(label)
            .find_first()
            .unwrap_or_else(|| panic!("no {group} / {label}"))
    }

    #[test]
    fn a_new_user_follows_the_system() {
        let path = temp_file("auto");
        let (ui, _kit) = on_auto(&path);
        let theme = ui.global::<Theme>();
        assert!(!theme.get_dark() && ui.global::<Lang>().get_english());
        assert_eq!(theme.get_accent(), slint::Color::from_rgb_u8(0x10, 0x7c, 0x10));
        for group in ["Colour mode", "Language", "Accent colour"] {
            assert_eq!(radio(&ui, group, "Auto").accessible_checked(), Some(true), "{group}");
        }

        // The system changes while the app runs; the app hears it once.
        let heard = std::rc::Rc::new(std::cell::Cell::new(0));
        ui.global::<AppearanceEvents>().on_os_changed({
            let heard = heard.clone();
            move || heard.set(heard.get() + 1)
        });
        system(&ui, true, false, [0xe8, 0x11, 0x23]);
        assert!(theme.get_dark() && !ui.global::<Lang>().get_english());
        assert_eq!(theme.get_accent(), slint::Color::from_rgb_u8(0xe8, 0x11, 0x23));
        assert_eq!(heard.get(), 1);
        system(&ui, true, false, [0xe8, 0x11, 0x23]);
        assert_eq!(heard.get(), 1, "same values, nothing to report");
    }

    #[test]
    fn a_choice_leaves_auto_and_auto_comes_back() {
        let path = temp_file("choice");
        let (ui, _kit) = on_auto(&path);
        let theme = ui.global::<Theme>();
        let saved = || cino_ui::prefs::Appearance::load(&path);

        radio(&ui, "Colour mode", "Dark").invoke_accessible_default_action();
        radio(&ui, "Accent colour", "Orange").invoke_accessible_default_action();
        radio(&ui, "Language", "English").invoke_accessible_default_action();
        assert!(theme.get_dark());
        let a = saved();
        assert!(a.dark && a.english && !a.auto_dark && !a.auto_accent && !a.auto_language);
        assert_eq!(a.accent, "#ff9500");
        // The system no longer decides.
        system(&ui, false, false, [0, 0, 0]);
        assert!(theme.get_dark() && ui.global::<Lang>().get_english());
        assert_eq!(cino_ui::color::slint_to_hex(theme.get_accent()), "#ff9500");

        for group in ["Colour mode", "Accent colour"] {
            radio(&ui, group, "Auto").invoke_accessible_default_action();
        }
        assert!(!theme.get_dark());
        assert_eq!(cino_ui::color::slint_to_hex(theme.get_accent()), "#000000");
        radio(&ui, "Language", "Auto").invoke_accessible_default_action();
        assert!(!ui.global::<Lang>().get_english());
        let a = saved();
        assert!(a.auto_dark && a.auto_accent && a.auto_language);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn the_rows_follow_a_change_made_elsewhere() {
        let path = temp_file("rows");
        let (ui, _kit) = on_auto(&path);
        radio(&ui, "Colour mode", "Dark").invoke_accessible_default_action();
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(50));
        ui.global::<Theme>().set_dark(false);
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(50));
        assert_eq!(radio(&ui, "Colour mode", "Light").accessible_checked(), Some(true));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
