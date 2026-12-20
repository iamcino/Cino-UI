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
            family: 1,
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
        assert_eq!(theme.get_family(), 1);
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
        ui.global::<Lang>().set_english(true);
        let _kit = cino_ui::bootstrap!(ui, path: Some(path.clone()));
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
        assert_eq!(kit.appearance, cino_ui::prefs::Appearance::default());
        ui.global::<AppearanceEvents>().invoke_changed();
    }
}
