//! Keyboard characterization (WCAG 2.1.1 keyboard, 2.4.3 focus order): drive
//! the gallery with key events on Slint's headless testing backend and check
//! what each key does. Focus itself is not observable here, so every test
//! ends in an effect a user would see (a choice made, a value changed).

use crate::{GalleryWindow, Lang, Material, Theme};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, Model, SharedString};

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
    ui.set_page(4);
    // The gallery turns the material off on this page as it opens.
    slint::platform::update_timers_and_animations();
    // The clarity slider shows with glass over the desktop.
    let material = ui.global::<Material>();
    material.set_bound(true);
    material.set_kind(1);
    material.set_see_through(true);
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

// ---- 0.12 controls (Inputs page) ----

fn inputs_page() -> GalleryWindow {
    let ui = english_gallery();
    // Tall enough that the whole page is inside the scroll view.
    ui.window().set_size(slint::LogicalSize::new(880., 1600.));
    ui.set_page(6);
    ui
}

#[test]
fn checkbox_space_toggles_and_select_all_follows() {
    let ui = inputs_page();
    ui.set_check_a(true);
    ui.set_check_b(false);
    let all = find(&ui, AccessibleRole::Checkbox, "Select all");
    assert_eq!(all.accessible_value().as_deref(), Some("Mixed"));
    find(&ui, AccessibleRole::Checkbox, "Open the folder when done").mock_single_click(PointerEventButton::Left);
    assert!(ui.get_check_b());
    press(&ui, Key::Space);
    assert!(!ui.get_check_b(), "Space turns it off again");
    // The mixed box ticks everything on the next press.
    find(&ui, AccessibleRole::Checkbox, "Select all").mock_single_click(PointerEventButton::Left);
    assert!(ui.get_check_a() && ui.get_check_b());
    assert_eq!(find(&ui, AccessibleRole::Checkbox, "Select all").accessible_checked(), Some(true));
    // A disabled box does not move.
    let off = find(&ui, AccessibleRole::Checkbox, "Disabled");
    off.mock_single_click(PointerEventButton::Left);
    assert_eq!(off.accessible_checked(), Some(true));
}

#[test]
fn combo_box_arrows_change_the_choice_while_closed() {
    let ui = inputs_page();
    ui.set_combo_pick(1);
    let combo = find(&ui, AccessibleRole::Combobox, "Language");
    assert_eq!(combo.accessible_value().as_deref(), Some("English"));
    assert_eq!(combo.accessible_expanded(), Some(false));
    // Focus it without opening: a click opens, Esc closes and keeps the choice.
    combo.mock_single_click(PointerEventButton::Left);
    press(&ui, Key::Escape);
    assert_eq!(ui.get_combo_pick(), 1);
    press(&ui, Key::DownArrow);
    assert_eq!(ui.get_combo_pick(), 2);
    assert_eq!(ui.get_status(), "日本語");
    press(&ui, Key::End);
    assert_eq!(ui.get_combo_pick(), 3);
    press(&ui, Key::DownArrow);
    assert_eq!(ui.get_combo_pick(), 3, "stops at the last entry");
    press(&ui, Key::Home);
    assert_eq!(ui.get_combo_pick(), 0);
}

#[test]
fn combo_box_list_picks_with_enter() {
    let ui = inputs_page();
    ui.set_combo_pick(0);
    let combo = find(&ui, AccessibleRole::Combobox, "Language");
    combo.mock_single_click(PointerEventButton::Left);
    assert_eq!(combo.accessible_expanded(), Some(true), "the click opens the list");
    press(&ui, Key::DownArrow);
    press(&ui, Key::DownArrow);
    assert_eq!(ui.get_combo_pick(), 0, "moving in the list changes nothing yet");
    press(&ui, Key::Return);
    assert_eq!(ui.get_combo_pick(), 2);
    assert_eq!(combo.accessible_expanded(), Some(false));
}

#[test]
fn search_box_escape_clears_the_text() {
    let ui = inputs_page();
    ui.set_search_text("report".into());
    let field = find(&ui, AccessibleRole::TextInput, "Search tasks");
    field.mock_single_click(PointerEventButton::Left);
    assert!(find(&ui, AccessibleRole::Button, "Clear search").accessible_label().is_some());
    press(&ui, Key::Escape);
    assert_eq!(ui.get_search_text(), "");
}

#[test]
fn number_box_steps_and_clamps() {
    let ui = inputs_page();
    ui.set_number(8.0);
    let field = i_slint_backend_testing::ElementQuery::from_root(&ui)
        .match_descendants()
        .match_accessible_role(AccessibleRole::Spinbox)
        .match_accessible_label("Download threads")
        .find_first()
        .expect("number box");
    assert_eq!(field.accessible_value_maximum(), Some(32.0));
    field.mock_single_click(PointerEventButton::Left);
    press(&ui, Key::UpArrow);
    assert_eq!(ui.get_number(), 9.0);
    press(&ui, Key::PageUp);
    assert_eq!(ui.get_number(), 19.0);
    press(&ui, Key::PageUp);
    press(&ui, Key::PageUp);
    assert_eq!(ui.get_number(), 32.0, "clamped at the maximum");
    find(&ui, AccessibleRole::Button, "Decrease").mock_single_click(PointerEventButton::Left);
    assert_eq!(ui.get_number(), 31.0);
}

#[test]
fn expander_header_folds_with_the_keyboard() {
    let ui = inputs_page();
    ui.set_expander_open(true);
    let header = find(&ui, AccessibleRole::Button, "Speed limit");
    assert_eq!(header.accessible_expanded(), Some(true));
    header.mock_single_click(PointerEventButton::Left);
    assert!(!ui.get_expander_open());
    press(&ui, Key::Return);
    assert!(ui.get_expander_open());
}

#[test]
fn selector_bar_follows_arrow_keys() {
    let ui = english_gallery();
    ui.window().set_size(slint::LogicalSize::new(880., 3000.));
    ui.set_page(5);
    ui.set_tab_pick(0);
    find(&ui, AccessibleRole::Tab, "Network").mock_single_click(PointerEventButton::Left);
    assert_eq!(ui.get_tab_pick(), 1);
    press(&ui, Key::RightArrow);
    assert_eq!(ui.get_tab_pick(), 2);
    press(&ui, Key::End);
    assert_eq!(ui.get_tab_pick(), 3);
    press(&ui, Key::RightArrow);
    assert_eq!(ui.get_tab_pick(), 3, "no wrap");
    press(&ui, Key::Home);
    assert_eq!(ui.get_tab_pick(), 0);
    assert_eq!(find(&ui, AccessibleRole::Tab, "General").accessible_item_selected(), Some(true));
}

#[test]
fn side_pane_closes_with_its_button() {
    let ui = english_gallery();
    ui.window().set_size(slint::LogicalSize::new(880., 3000.));
    ui.set_page(5);
    ui.set_pane_open(true);
    find(&ui, AccessibleRole::Button, "Close pane").mock_single_click(PointerEventButton::Left);
    assert!(!ui.get_pane_open());
    find(&ui, AccessibleRole::Button, "Properties").mock_single_click(PointerEventButton::Left);
    assert!(ui.get_pane_open());
}

#[test]
fn wizard_buttons_move_between_steps() {
    let ui = english_gallery();
    ui.window().set_size(slint::LogicalSize::new(880., 3000.));
    ui.set_page(5);
    ui.set_wizard_step(0);
    let steps = i_slint_backend_testing::ElementQuery::from_root(&ui)
        .match_descendants()
        .match_accessible_role(AccessibleRole::ProgressIndicator)
        .match_accessible_label("Step 1 of 3")
        .find_first()
        .expect("wizard steps");
    assert_eq!(steps.accessible_value().as_deref(), Some("Pick a folder"));
    find(&ui, AccessibleRole::Button, "Next").mock_single_click(PointerEventButton::Left);
    assert_eq!(ui.get_wizard_step(), 1);
    find(&ui, AccessibleRole::Button, "Back").mock_single_click(PointerEventButton::Left);
    assert_eq!(ui.get_wizard_step(), 0);
}

#[test]
fn data_table_moves_activates_and_sorts() {
    let ui = english_gallery();
    ui.window().set_size(slint::LogicalSize::new(880., 3000.));
    crate::wire_table(&ui);
    ui.set_page(1);
    let row = |label: &str| find(&ui, AccessibleRole::ListItem, label);
    row("notes.md").mock_single_click(PointerEventButton::Left);
    assert_eq!(ui.get_table_pick(), 3);
    assert_eq!(row("notes.md").accessible_item_selected(), Some(true));
    press(&ui, Key::DownArrow);
    assert_eq!(ui.get_table_pick(), 4);
    press(&ui, Key::End);
    assert_eq!(ui.get_table_pick(), 5);
    press(&ui, Key::DownArrow);
    assert_eq!(ui.get_table_pick(), 5, "no wrap");
    press(&ui, Key::Home);
    assert_eq!(ui.get_table_pick(), 0);
    press(&ui, Key::Return);
    assert_eq!(ui.get_status(), "Open report-2027.pdf");

    // Size sorts by bytes, ascending first, then flips; the picked row
    // stays picked.
    let size = find(&ui, AccessibleRole::Button, "Size");
    size.mock_single_click(PointerEventButton::Left);
    let first = |ui: &GalleryWindow| ui.get_table_rows().row_data(0).unwrap().row_data(0).unwrap();
    assert_eq!(first(&ui), "notes.md");
    assert_eq!(ui.get_table_sort_order(), crate::SortOrder::Ascending);
    assert_eq!(find(&ui, AccessibleRole::Button, "Size").accessible_description().as_deref(), Some("Sorted ascending"));
    find(&ui, AccessibleRole::Button, "Size").mock_single_click(PointerEventButton::Left);
    assert_eq!(first(&ui), "photos.zip");
    assert_eq!(ui.get_table_sort_order(), crate::SortOrder::Descending);
    let picked = ui.get_table_rows().row_data(ui.get_table_pick() as usize).unwrap().row_data(0).unwrap();
    assert_eq!(picked, "report-2027.pdf");
}
