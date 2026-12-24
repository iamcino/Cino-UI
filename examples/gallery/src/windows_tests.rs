//! The large windows and the small parts: what the keys do, what the app is told, and
//! what a screen reader hears.

use crate::{GalleryWindow, Lang};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, SharedString};
use std::time::Duration;

fn page(index: i32) -> GalleryWindow {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.global::<Lang>().set_english(true);
    ui.window().set_size(slint::LogicalSize::new(1060., 3400.));
    ui.show().unwrap();
    ui.set_page(index);
    settle();
    ui
}

fn settle() {
    for _ in 0..12 {
        i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(60));
        slint::platform::update_timers_and_animations();
    }
}

fn down(ui: &GalleryWindow, key: impl Into<SharedString>) {
    ui.window().dispatch_event(WindowEvent::KeyPressed { text: key.into() });
    settle();
}

fn up(ui: &GalleryWindow, key: impl Into<SharedString>) {
    ui.window().dispatch_event(WindowEvent::KeyReleased { text: key.into() });
    settle();
}

fn press(ui: &GalleryWindow, key: impl Into<SharedString>) {
    let key: SharedString = key.into();
    down(ui, key.clone());
    up(ui, key);
}

fn find(ui: &GalleryWindow, role: AccessibleRole, label: &str) -> ElementHandle {
    ElementQuery::from_root(ui)
        .match_descendants()
        .match_accessible_role(role)
        .match_accessible_label(label)
        .find_first()
        .unwrap_or_else(|| panic!("no {role:?} {label:?}"))
}

fn click(ui: &GalleryWindow, role: AccessibleRole, label: &str) {
    find(ui, role, label).mock_single_click(PointerEventButton::Left);
    settle();
}

fn middle(e: &ElementHandle) -> LogicalPosition {
    let (p, s) = (e.absolute_position(), e.size());
    LogicalPosition::new(p.x + s.width / 2., p.y + s.height / 2.)
}

#[test]
fn three_columns_move_with_the_arrows() {
    let ui = page(11);
    click(&ui, AccessibleRole::ListItem, "GitHub");
    press(&ui, Key::DownArrow);
    assert_eq!(ui.get_status(), "thing-1");
    assert_eq!(find(&ui, AccessibleRole::ListItem, "Figma").accessible_item_selected(), Some(true));
    // Past the end it stays, and the other column starts at its first thing.
    press(&ui, Key::DownArrow);
    press(&ui, Key::DownArrow);
    assert_eq!(ui.get_status(), "thing-2");
    press(&ui, Key::LeftArrow);
    press(&ui, Key::DownArrow);
    assert_eq!(ui.get_status(), "place-1");
    assert_eq!(find(&ui, AccessibleRole::ListItem, "Wi-Fi").accessible_item_selected(), Some(true));
}

#[test]
fn a_stroke_down_the_rows_selects_all_of_them() {
    let ui = page(11);
    let at = |label: &str| middle(&find(&ui, AccessibleRole::ListItem, label));
    let on = |label: &str| find(&ui, AccessibleRole::ListItem, label).accessible_item_selected() == Some(true);
    let (first, fourth) = (at("family-film.mkv"), at("photos.zip"));
    let button = PointerEventButton::Left;
    ui.window().dispatch_event(WindowEvent::PointerMoved { position: first });
    ui.window().dispatch_event(WindowEvent::PointerPressed { position: first, button });
    // A quick hand skips two rows between one report and the next.
    ui.window().dispatch_event(WindowEvent::PointerMoved { position: fourth });
    ui.window().dispatch_event(WindowEvent::PointerReleased { position: fourth, button });
    settle();
    let rows = ["family-film.mkv", "ubuntu-26.04.iso", "workshop.mp4", "photos.zip"];
    assert!(rows.iter().all(|r| on(r)), "{:?}", rows.map(on));
    assert!(!on("lecture.mp4"));
    find(&ui, AccessibleRole::Groupbox, "4 files, 16.5 GB");
    press(&ui, Key::DownArrow);
    press(&ui, " ");
    assert!(on("lecture.mp4"), "Space selects the current row");
    press(&ui, Key::Escape);
    assert!(!rows.iter().any(|r| on(r)), "Esc clears");
}

#[test]
fn a_command_runs_with_enter_and_escape_clears_before_it_closes() {
    let ui = page(11);
    click(&ui, AccessibleRole::TextInput, "Search or type a command");
    press(&ui, Key::DownArrow);
    press(&ui, Key::Return);
    assert_eq!(ui.get_status(), "run-1");
    press(&ui, "g");
    assert_eq!(ui.get_status(), "typed-g");
    assert_eq!(find(&ui, AccessibleRole::ListItem, "GitHub").accessible_item_selected(), Some(true), "typing starts at the first");
    press(&ui, Key::Escape);
    assert_eq!(ui.get_status(), "typed-");
    press(&ui, Key::Escape);
    assert_eq!(ui.get_status(), "dismissed");
}

#[test]
fn a_shortcut_is_taken_by_pressing_it() {
    let ui = page(12);
    let name = "Shortcut that opens the window";
    let value = || find(&ui, AccessibleRole::Button, name).accessible_value().unwrap().to_string();
    assert_eq!(value(), "Ctrl Alt Z");
    click(&ui, AccessibleRole::Button, name);
    press(&ui, "k");
    assert_eq!(value(), "Ctrl Alt Z", "a letter alone is not a shortcut");
    down(&ui, Key::Control);
    down(&ui, Key::Shift);
    press(&ui, "K");
    up(&ui, Key::Shift);
    up(&ui, Key::Control);
    assert_eq!(value(), "Ctrl Shift K");
    press(&ui, Key::F9);
    assert_eq!(value(), "F9", "an F key counts alone, and the held keys were let go");
    press(&ui, Key::Backspace);
    assert_eq!(value(), "");
    let clash = find(&ui, AccessibleRole::Button, "Shortcut in use");
    assert_eq!(clash.accessible_description().unwrap(), "Another app uses this one.");
}

#[test]
fn a_secret_is_hidden_until_it_is_asked_for() {
    let ui = page(12);
    let shown = |text: &str| ElementQuery::from_root(&ui).match_descendants().match_accessible_label(text).find_first().is_some()
        || ElementHandle::find_by_accessible_label(&ui, text).next().is_some();
    assert!(!shown("tam-thoi") && !shown("tam-thoi-9217"), "a hidden value is not read out");
}

#[test]
fn the_tabs_of_a_window_follow_the_arrows() {
    let ui = page(12);
    click(&ui, AccessibleRole::Tab, "Finished, 128");
    assert_eq!(ui.get_status(), "tab-1");
    press(&ui, Key::RightArrow);
    assert_eq!(ui.get_status(), "tab-2");
    press(&ui, Key::Home);
    assert_eq!(ui.get_status(), "tab-0");
}
