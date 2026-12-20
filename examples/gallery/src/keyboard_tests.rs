//! Keyboard characterization (WCAG 2.1.1 keyboard, 2.4.3 focus order): drive
//! the gallery with key events on Slint's headless testing backend and check
//! what each key does. Focus itself is not observable here, so every test
//! ends in an effect a user would see (a choice made, a value changed).

use crate::{GalleryWindow, Lang, Theme};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, SharedString};

fn press(ui: &GalleryWindow, key: impl Into<SharedString>) {
    let text: SharedString = key.into();
    ui.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    ui.window().dispatch_event(WindowEvent::KeyReleased { text });
    // Change handlers (focus follow-ups) run with the next frame.
    slint::platform::update_timers_and_animations();
}

fn find(ui: &GalleryWindow, role: AccessibleRole, label: &str) -> ElementHandle {
    i_slint_backend_testing::ElementQuery::from_root(ui)
        .match_descendants()
        .match_accessible_role(role)
        .match_accessible_label(label)
        .find_first()
        .unwrap_or_else(|| panic!("{role:?} {label:?} not found"))
}

fn english_gallery() -> GalleryWindow {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.global::<Lang>().set_english(true);
    ui.show().unwrap();
    ui
}

#[test]
fn dialog_escape_answers_cancel() {
    let ui = english_gallery();
    ui.set_page(2);
    ui.set_dialog_open(true);
    press(&ui, Key::Escape);
    assert!(!ui.get_dialog_open());
    assert_eq!(ui.get_status(), "later");
}

#[test]
fn dialog_opens_on_primary_and_enter_takes_it() {
    let ui = english_gallery();
    ui.set_page(2);
    ui.set_dialog_open(true);
    press(&ui, Key::Return);
    assert!(!ui.get_dialog_open());
    assert_eq!(ui.get_status(), "update");
}

#[test]
fn dialog_tab_stays_inside() {
    let ui = english_gallery();
    ui.set_page(2);
    ui.set_dialog_open(true);
    // Focus starts on Update (the last button): Tab wraps to the link, a
    // second Tab reaches Later. Without the trap it would leave the dialog.
    press(&ui, Key::Tab);
    press(&ui, Key::Tab);
    press(&ui, Key::Return);
    assert!(!ui.get_dialog_open());
    assert_eq!(ui.get_status(), "later");
    // And back again: Shift+Tab from the first stop wraps to the last button.
    ui.set_dialog_open(true);
    press(&ui, Key::Tab); // Update -> link
    press(&ui, Key::Backtab); // link -> Update (normal order)
    press(&ui, Key::Backtab); // Update -> Later
    press(&ui, Key::Backtab); // Later -> link
    press(&ui, Key::Backtab); // link -> wraps to Update
    press(&ui, Key::Return);
    assert_eq!(ui.get_status(), "update");
}

#[test]
fn segmented_follows_arrow_keys() {
    let ui = english_gallery();
    ui.set_page(0);
    ui.set_segment(0);
    find(&ui, AccessibleRole::RadioButton, "Auto").mock_single_click(PointerEventButton::Left);
    press(&ui, Key::RightArrow);
    assert_eq!(ui.get_segment(), 1);
    press(&ui, Key::End);
    assert_eq!(ui.get_segment(), 2);
    press(&ui, Key::Home);
    assert_eq!(ui.get_segment(), 0);
    assert_eq!(find(&ui, AccessibleRole::RadioButton, "Auto").accessible_checked(), Some(true));
}

#[test]
fn slider_home_end_and_page_keys() {
    let ui = english_gallery();
    ui.global::<Theme>().set_family(1); // the opacity slider shows with Liquid Glass
    ui.set_page(4);
    let slider = i_slint_backend_testing::ElementQuery::from_root(&ui)
        .match_descendants()
        .match_accessible_role(AccessibleRole::Slider)
        .find_first()
        .expect("a slider on the appearance page");
    let min = slider.accessible_value_minimum().unwrap();
    let max = slider.accessible_value_maximum().unwrap();
    let value = |s: &ElementHandle| s.accessible_value().unwrap().parse::<f32>().unwrap();
    slider.mock_single_click(PointerEventButton::Left);
    press(&ui, Key::End);
    assert!((value(&slider) - max).abs() < 1e-3, "End -> {}", value(&slider));
    press(&ui, Key::Home);
    assert!((value(&slider) - min).abs() < 1e-3, "Home -> {}", value(&slider));
    press(&ui, Key::PageUp);
    assert!(value(&slider) >= min + (max - min) / 10.0 - 1e-3, "PageUp -> {}", value(&slider));
}

#[test]
fn accent_swatches_follow_arrow_keys() {
    let ui = english_gallery();
    // The gallery applies a picked accent in Rust; do the same here.
    let weak = ui.as_weak();
    ui.on_set_accent(move |c| weak.unwrap().global::<Theme>().set_accent(c));
    ui.set_page(4);
    find(&ui, AccessibleRole::RadioButton, "Blue").mock_single_click(PointerEventButton::Left);
    assert_eq!(find(&ui, AccessibleRole::RadioButton, "Blue").accessible_checked(), Some(true));
    press(&ui, Key::RightArrow);
    assert_eq!(find(&ui, AccessibleRole::RadioButton, "Green").accessible_checked(), Some(true));
    assert_eq!(find(&ui, AccessibleRole::RadioButton, "Blue").accessible_checked(), Some(false));
}

// Past the Dialog's own check (40ms) and the opener's wait (120ms).
// Steps of one frame, as real time passes.
fn settle_focus_return() {
    for _ in 0..13 {
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(16));
        slint::platform::update_timers_and_animations();
    }
}

#[test]
fn dialog_gives_the_focus_back_to_its_opener() {
    let ui = english_gallery();
    ui.set_page(2);
    find(&ui, AccessibleRole::Button, "Open").mock_single_click(PointerEventButton::Left);
    assert!(ui.get_dialog_open());
    press(&ui, Key::Escape);
    assert!(!ui.get_dialog_open());
    settle_focus_return();
    // The focus is back on "Open": Enter opens the dialog again.
    press(&ui, Key::Return);
    assert!(ui.get_dialog_open(), "Enter after close should reopen the dialog");
}

#[test]
fn dialog_kept_open_keeps_the_focus() {
    let ui = english_gallery();
    ui.set_page(2);
    ui.set_dialog_keep_open(true);
    find(&ui, AccessibleRole::Button, "Open").mock_single_click(PointerEventButton::Left);
    press(&ui, Key::Escape);
    assert!(ui.get_dialog_open());
    assert_eq!(ui.get_status(), "later");
    settle_focus_return();
    // Still inside the dialog: Enter takes its primary button.
    press(&ui, Key::Return);
    assert_eq!(ui.get_status(), "update");
}

#[test]
fn sheet_gives_the_focus_back_to_its_opener() {
    let ui = english_gallery();
    ui.set_page(1);
    find(&ui, AccessibleRole::Button, "Domain list").mock_single_click(PointerEventButton::Left);
    assert!(ui.get_sheet_open());
    press(&ui, Key::Escape);
    assert!(!ui.get_sheet_open());
    settle_focus_return();
    press(&ui, Key::Return);
    assert!(ui.get_sheet_open(), "Enter after close should reopen the sheet");
}
