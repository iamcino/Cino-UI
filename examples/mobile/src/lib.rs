//! A phone and tablet app on cino-ui. `run` is shared by the Android entry
//! point (`android_main`, below) and the desktop preview (`src/main.rs`).

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle, Model, SharedString, VecModel};

slint::include_modules!();

/// The app's id: names the settings folder on desktop.
pub const APP_ID: &str = "cino-ui-mobile";

/// Build the window, wire it and run it. `prefs` is where the Appearance
/// choices are saved (Android passes the app's internal data folder).
pub fn run(prefs: Option<PathBuf>) -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let _kit = wire(&ui, prefs);
    ui.run()
}

/// Everything `run` does before the event loop; tests call it too.
pub fn wire(ui: &AppWindow, prefs: Option<PathBuf>) -> cino_ui::prefs::Kit {
    let first_run = prefs.as_ref().is_none_or(|p| !p.exists());
    let kit = cino_ui::bootstrap!(ui, path: prefs);
    let theme = ui.global::<Theme>();
    // A touch app: 44px controls, 48px list items.
    theme.set_touch(true);
    // Until the person picks a mode, follow the system's light or dark.
    if first_run {
        theme.set_dark(ui.get_system_dark());
        ui.set_intro(true);
    }
    // Vibrates on Android, silent elsewhere.
    ui.global::<Haptics>().on_play(cino_ui::haptics::play);

    let downloads: Rc<VecModel<Download>> = Rc::new(VecModel::from_iter(ui.get_downloads().iter()));
    ui.set_downloads(downloads.clone().into());

    let weak = ui.as_weak();
    let list = downloads.clone();
    ui.on_search(move |text| {
        let Some(ui) = weak.upgrade() else { return };
        ui.set_results(filter(&list, &text).into());
    });

    let list = downloads.clone();
    ui.on_add_download(move |url| {
        let name = file_name(&url);
        if !name.is_empty() {
            list.insert(0, Download { name: name.into(), size: "-".into(), progress: 0.0, done: false });
        }
    });

    // The last removed row, for the snackbar's Undo.
    let removed: Rc<RefCell<Option<(usize, Download)>>> = Rc::default();
    let (list, last) = (downloads.clone(), removed.clone());
    ui.on_remove_download(move |i| {
        if i >= 0 && (i as usize) < list.row_count() {
            *last.borrow_mut() = Some((i as usize, list.remove(i as usize)));
        }
    });
    let list = downloads;
    ui.on_restore_download(move || {
        if let Some((i, row)) = removed.borrow_mut().take() {
            list.insert(i.min(list.row_count()), row);
        }
    });

    // A real app would re-read its list here.
    let weak = ui.as_weak();
    ui.on_refresh(move || {
        let weak = weak.clone();
        slint::Timer::single_shot(Duration::from_millis(1200), move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_refreshing(false);
            }
        });
    });

    let history: Rc<VecModel<SharedString>> = Rc::new(VecModel::from_iter(ui.get_history().iter()));
    ui.set_history(history.clone().into());
    ui.on_forget_search(move |i| {
        if i >= 0 && (i as usize) < history.row_count() {
            history.remove(i as usize);
        }
    });
    kit
}

/// Rows whose name contains `text`, ignoring case. Empty text finds none.
pub fn filter(list: &VecModel<Download>, text: &str) -> slint::ModelRc<Download> {
    let needle = text.trim().to_lowercase();
    let rows: Vec<Download> = if needle.is_empty() {
        Vec::new()
    } else {
        list.iter().filter(|d| d.name.to_lowercase().contains(&needle)).collect()
    };
    Rc::new(VecModel::from(rows)).into()
}

/// The last path part of a URL, without query or fragment.
pub fn file_name(url: &str) -> SharedString {
    let url = url.trim();
    let path = url.split(['?', '#']).next().unwrap_or("");
    let path = path.split_once("://").map_or(path, |(_, rest)| rest);
    let last = path.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    // A bare host ("example.com") is not a file name.
    if !path.contains('/') {
        return SharedString::default();
    }
    last.into()
}

/// Android entry point, called by NativeActivity on its own thread.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    let prefs = app.internal_data_path().map(|dir| dir.join(cino_ui::prefs::FILE_NAME));
    slint::android::init(app).expect("Slint could not start on Android");
    run(prefs).expect("the app stopped with an error");
}

#[cfg(test)]
mod tests {
    use super::*;
    use i_slint_backend_testing::{AccessibleRole, ElementQuery};
    use slint::platform::{PointerEventButton, WindowEvent};

    fn temp_prefs(name: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!("{APP_ID}-{}-{name}", std::process::id()))
            .join(cino_ui::prefs::FILE_NAME)
    }

    fn click(ui: &AppWindow, role: AccessibleRole, label: &str) {
        ElementQuery::from_root(ui)
            .match_descendants()
            .match_accessible_role(role)
            .match_accessible_label(label)
            .find_first()
            .unwrap_or_else(|| panic!("{role:?} {label:?}"))
            .mock_single_click(PointerEventButton::Left);
    }

    #[test]
    fn file_names_come_from_the_url_path() {
        assert_eq!(file_name("https://example.com/files/report.pdf?x=1#top"), "report.pdf");
        assert_eq!(file_name("  https://example.com/a/b/  "), "b");
        assert_eq!(file_name("https://example.com"), "");
        assert_eq!(file_name(""), "");
    }

    fn phone(name: &str) -> (AppWindow, cino_ui::prefs::Kit, PathBuf) {
        i_slint_backend_testing::init_no_event_loop();
        let ui = AppWindow::new().unwrap();
        let path = temp_prefs(name);
        let kit = wire(&ui, Some(path.clone()));
        ui.global::<Lang>().set_english(true);
        ui.window().set_size(slint::LogicalSize::new(390., 844.));
        ui.show().unwrap();
        (ui, kit, path)
    }

    fn settle() {
        for _ in 0..4 {
            i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(300));
        }
    }

    fn back(ui: &AppWindow) {
        let text: SharedString = slint::platform::Key::Back.into();
        ui.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        ui.window().dispatch_event(WindowEvent::KeyReleased { text });
        settle();
    }

    #[test]
    fn first_start_shows_the_introduction_once() {
        let (ui, _kit, path) = phone("intro");
        assert!(ui.get_intro());
        settle();
        click(&ui, AccessibleRole::Button, "Skip");
        assert!(!ui.get_intro());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn touch_density_tabs_search_and_new_downloads() {
        let (ui, _kit, path) = phone("tabs");
        ui.set_intro(false);
        assert_eq!(ui.global::<Theme>().get_h_control(), 44.0);
        click(&ui, AccessibleRole::Button, "Search");
        assert!(ui.get_searching());
        ui.invoke_search("ZIP".into());
        let names: Vec<_> = ui.get_results().iter().map(|d| d.name.to_string()).collect();
        assert_eq!(names, ["photos.zip", "fonts.zip"]);
        settle();
        back(&ui);
        assert!(!ui.get_searching());
        // Downloads: the FAB opens the sheet, and a new file lands on top.
        click(&ui, AccessibleRole::Tab, "Downloads");
        settle();
        click(&ui, AccessibleRole::Button, "Add");
        assert!(ui.get_adding());
        ui.invoke_add_download("https://example.com/new.iso".into());
        assert_eq!(ui.get_downloads().row_data(0).unwrap().name, "new.iso");
        settle();
        back(&ui);
        assert!(!ui.get_adding());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn back_leaves_the_file_then_the_tab() {
        let (ui, _kit, path) = phone("back");
        ui.set_intro(false);
        settle();
        click(&ui, AccessibleRole::Tab, "Downloads");
        settle();
        click(&ui, AccessibleRole::ListItem, "photos.zip");
        settle();
        assert!(ui.get_detail());
        back(&ui);
        assert!(!ui.get_detail());
        assert_eq!(ui.get_tab(), 1);
        // The page opens again after Back.
        click(&ui, AccessibleRole::ListItem, "photos.zip");
        settle();
        assert!(ui.get_detail());
        back(&ui);
        assert_eq!((ui.get_detail(), ui.get_tab()), (false, 1));
        back(&ui);
        assert_eq!(ui.get_tab(), 0);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn undo_puts_a_removed_file_back_in_place() {
        let (ui, _kit, path) = phone("undo");
        ui.set_intro(false);
        ui.set_tab(1);
        settle();
        click(&ui, AccessibleRole::ListItem, "photos.zip");
        settle();
        click(&ui, AccessibleRole::Button, "Delete");
        settle();
        assert_eq!(ui.get_downloads().row_data(1).unwrap().name, "podcast-07.mp3");
        assert!(!ui.get_detail() && ui.get_undoing());
        click(&ui, AccessibleRole::Button, "Undo");
        assert_eq!(ui.get_downloads().row_data(1).unwrap().name, "photos.zip");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_tablet_gets_the_rail() {
        i_slint_backend_testing::init_no_event_loop();
        let ui = AppWindow::new().unwrap();
        let path = temp_prefs("rail");
        let _kit = wire(&ui, Some(path.clone()));
        ui.global::<Lang>().set_english(true);
        ui.window().set_size(slint::LogicalSize::new(1000., 700.));
        ui.show().unwrap();
        // Expanded class (>= 840px): the rail opens with labels beside.
        let collapse = ElementQuery::from_root(&ui)
            .match_descendants()
            .match_accessible_role(AccessibleRole::Button)
            .match_accessible_label("Collapse navigation")
            .find_first();
        assert!(collapse.is_some(), "expanded rail");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
