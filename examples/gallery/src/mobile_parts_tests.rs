//! Mobile parts (0.14.2): Android's Back, sub-pages, swipe rows, long press,
//! pull to refresh, search, codes, pickers and the keyboard space.

use crate::{CalendarDate, Haptics, Lang, MobileProbe};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, SharedString};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

fn probe(sect: i32) -> MobileProbe {
    i_slint_backend_testing::init_no_event_loop();
    let ui = MobileProbe::new().unwrap();
    ui.global::<Lang>().set_english(true);
    ui.set_sect(sect);
    ui.window().set_size(slint::LogicalSize::new(360., 760.));
    ui.show().unwrap();
    settle();
    ui
}

fn wait(ms: u64) {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(ms));
}

fn settle() {
    for _ in 0..3 {
        wait(300);
    }
}

fn press(ui: &MobileProbe, key: impl Into<SharedString>) {
    let text: SharedString = key.into();
    ui.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    ui.window().dispatch_event(WindowEvent::KeyReleased { text });
    settle();
}

fn type_text(ui: &MobileProbe, text: &str) {
    for c in text.chars() {
        press(ui, c);
    }
}

fn find(ui: &MobileProbe, role: AccessibleRole, label: &str) -> ElementHandle {
    ElementQuery::from_root(ui)
        .match_descendants()
        .match_accessible_role(role)
        .match_accessible_label(label)
        .find_first()
        .unwrap_or_else(|| panic!("no {role:?} {label:?}"))
}

fn tap(ui: &MobileProbe, role: AccessibleRole, label: &str) {
    find(ui, role, label).mock_single_click(PointerEventButton::Left);
    settle();
}

fn center(e: &ElementHandle) -> (f32, f32) {
    let (p, s) = (e.absolute_position(), e.size());
    (p.x + s.width / 2., p.y + s.height / 2.)
}

/// A finger from `from` by (dx, dy), in small steps.
fn drag(ui: &MobileProbe, from: (f32, f32), dx: f32, dy: f32) {
    let (w, b) = (ui.window(), PointerEventButton::Left);
    let at = |t: f32| LogicalPosition::new(from.0 + dx * t, from.1 + dy * t);
    w.dispatch_event(WindowEvent::PointerPressed { position: at(0.), button: b });
    for i in 1..=10 {
        wait(16);
        w.dispatch_event(WindowEvent::PointerMoved { position: at(i as f32 / 10.) });
    }
    w.dispatch_event(WindowEvent::PointerReleased { position: at(1.), button: b });
    settle();
}

fn row(ui: &MobileProbe, name: &str) -> (f32, f32) {
    center(&find(ui, AccessibleRole::ListItem, name))
}

#[test]
fn back_closes_the_innermost_overlay_then_the_page_then_the_tab() {
    let ui = probe(0);
    ui.set_tab(2);
    ui.set_detail(true);
    settle();
    ui.set_sheet(true);
    settle();
    press(&ui, Key::Back);
    assert!(!ui.get_sheet() && ui.get_detail(), "the sheet first");
    press(&ui, Key::Back);
    assert!(!ui.get_detail(), "then the sub-page");
    assert_eq!(ui.get_tab(), 2);
    press(&ui, Key::Back);
    assert_eq!(ui.get_tab(), 0, "then the app's own step");
    assert_eq!(ui.get_log(), "detail-closed;back;");
    // Nothing left: the key passes through, so Android closes the app.
    press(&ui, Key::Back);
    assert_eq!(ui.get_log(), "detail-closed;back;");
}

#[test]
fn back_works_from_a_field_inside_the_page() {
    let ui = probe(0);
    ui.set_tab(1);
    ui.set_detail(true);
    settle();
    tap(&ui, AccessibleRole::TextInput, "Name");
    press(&ui, "a");
    press(&ui, Key::Back);
    assert!(!ui.get_detail());
    assert_eq!(ui.get_tab(), 1);
}

#[test]
fn sub_page_closes_by_button_and_by_swipe() {
    let ui = probe(0);
    ui.set_detail(true);
    settle();
    tap(&ui, AccessibleRole::Button, "Back");
    assert!(!ui.get_detail());
    ui.set_detail(true);
    settle();
    drag(&ui, (20., 500.), 60., 0.);
    assert!(ui.get_detail(), "a short swipe springs back");
    drag(&ui, (20., 500.), 250., 0.);
    assert!(!ui.get_detail());
}

#[test]
fn swipe_row_fires_past_the_threshold_only() {
    let ui = probe(0);
    let one = row(&ui, "one");
    drag(&ui, one, -50., 0.);
    assert_eq!(ui.get_log(), "", "a short swipe does nothing, not even a tap");
    drag(&ui, one, -150., 0.);
    assert_eq!(ui.get_log(), "delete-one;");
    assert!(ui.get_snack());
    tap(&ui, AccessibleRole::Button, "Undo");
    assert_eq!(ui.get_log(), "delete-one;undo;");
    assert!(!ui.get_snack());
    ui.set_log("".into());
    drag(&ui, row(&ui, "two"), 150., 0.);
    assert_eq!(ui.get_log(), "share-two;");
}

#[test]
fn swipe_row_tap_long_press_and_selection() {
    let ui = probe(0);
    let taps = Rc::new(RefCell::new(Vec::new()));
    let sink = taps.clone();
    ui.global::<Haptics>().on_play(move |k| sink.borrow_mut().push(k));
    tap(&ui, AccessibleRole::ListItem, "one");
    assert_eq!(ui.get_log(), "click-one;");
    ui.set_log("".into());
    let (x, y) = row(&ui, "two");
    let position = LogicalPosition::new(x, y);
    let button = PointerEventButton::Left;
    ui.window().dispatch_event(WindowEvent::PointerPressed { position, button });
    settle();
    ui.window().dispatch_event(WindowEvent::PointerReleased { position, button });
    settle();
    assert_eq!(ui.get_log(), "held-two;", "a long press is not also a tap");
    assert_eq!(*taps.borrow(), [1], "one long-press tick");
    ui.set_log("".into());
    ui.set_selecting(true);
    settle();
    drag(&ui, row(&ui, "one"), -150., 0.);
    assert!(!ui.get_log().contains("delete"), "no swipes while selecting");
}

#[test]
fn snackbar_hides_by_itself() {
    let ui = probe(0);
    ui.set_snack(true);
    for _ in 0..7 {
        wait(1000);
    }
    assert!(!ui.get_snack());
}

#[test]
fn pulling_the_page_down_refreshes_once() {
    let ui = probe(0);
    drag(&ui, (180., 600.), 0., 30.);
    assert_eq!(ui.get_log(), "", "a short pull does nothing");
    drag(&ui, (180., 400.), 0., 250.);
    assert_eq!(ui.get_log(), "refresh;");
    drag(&ui, (180., 400.), 0., 250.);
    assert_eq!(ui.get_log(), "refresh;", "not again while refreshing");
}

#[test]
fn action_sheet_picks_and_skips_disabled_entries() {
    let ui = probe(0);
    ui.set_sheet(true);
    settle();
    tap(&ui, AccessibleRole::Button, "Off");
    assert!(ui.get_sheet());
    tap(&ui, AccessibleRole::Button, "Remove");
    assert!(!ui.get_sheet());
    assert_eq!(ui.get_log(), "pick-2;");
}

#[test]
fn search_focuses_its_field_and_reuses_history() {
    let ui = probe(0);
    ui.set_search(true);
    settle();
    type_text(&ui, "x");
    assert_eq!(ui.get_query(), "x");
    press(&ui, Key::Backspace);
    tap(&ui, AccessibleRole::Button, "Remove from history: beta");
    tap(&ui, AccessibleRole::Button, "alpha");
    assert_eq!(ui.get_query(), "alpha");
    assert!(ui.get_log().ends_with("forget-1;edited-alpha;"), "{}", ui.get_log());
    press(&ui, Key::Back);
    assert!(!ui.get_search());
}

#[test]
fn otp_takes_digits_only_keeps_leading_zeros_and_completes() {
    let ui = probe(1);
    tap(&ui, AccessibleRole::TextInput, "Verification code");
    type_text(&ui, "0a0-4.12");
    assert_eq!(ui.get_code(), "00412");
    press(&ui, "9");
    assert_eq!(ui.get_code(), "004129");
    assert_eq!(ui.get_log(), "done-004129;");
    press(&ui, "7");
    assert_eq!(ui.get_code(), "004129", "no seventh digit");
    assert_eq!(ui.get_log(), "done-004129;");
    press(&ui, Key::Backspace);
    assert_eq!(ui.get_code(), "00412");
}

#[test]
fn the_keyboard_moves_the_code_page_up() {
    let ui = probe(1);
    let before = find(&ui, AccessibleRole::TextInput, "Verification code").absolute_position().y;
    ui.set_keyboard(300.);
    settle();
    let e = find(&ui, AccessibleRole::TextInput, "Verification code");
    assert!(e.absolute_position().y < before - 100.);
    assert!(e.absolute_position().y + e.size().height <= 460.);
}

#[test]
fn calendar_arithmetic() {
    let ui = probe(2);
    // Checked against the civil calendar: 0 is Monday.
    for (y, m, d, w) in [(2000, 1, 1, 5), (2024, 2, 29, 3), (2026, 12, 22, 1), (2027, 1, 1, 4), (2100, 3, 1, 0)] {
        assert_eq!(ui.invoke_weekday(y, m, d), w, "{y}-{m}-{d}");
    }
    for (y, m, n) in [(2024, 2, 29), (2027, 2, 28), (2100, 2, 28), (2000, 2, 29), (2027, 4, 30), (2027, 12, 31)] {
        assert_eq!(ui.invoke_month_days(y, m), n, "{y}-{m}");
    }
}

#[test]
fn date_picker_keys_cross_months_and_respect_the_minimum() {
    let ui = probe(2);
    let date = |ui: &MobileProbe| {
        let d = ui.get_date();
        (d.year, d.month, d.day)
    };
    tap(&ui, AccessibleRole::Button, "January 31, 2028");
    press(&ui, Key::PageDown);
    assert_eq!(date(&ui), (2028, 2, 29), "the last day of a leap February");
    press(&ui, Key::RightArrow);
    assert_eq!(date(&ui), (2028, 3, 1));
    press(&ui, Key::LeftArrow);
    press(&ui, Key::UpArrow);
    assert_eq!(date(&ui), (2028, 2, 22));
    ui.set_date(CalendarDate { year: 2027, month: 1, day: 3 });
    settle();
    press(&ui, Key::UpArrow);
    assert_eq!(date(&ui), (2026, 12, 27));
    ui.set_minimum(CalendarDate { year: 2026, month: 12, day: 25 });
    press(&ui, Key::UpArrow);
    assert_eq!(date(&ui), (2026, 12, 27), "before the minimum");
}

#[test]
fn time_wraps_and_a_single_chip_stays_on() {
    let ui = probe(2);
    find(&ui, AccessibleRole::Spinbox, "Hour").invoke_accessible_increment_action();
    find(&ui, AccessibleRole::Spinbox, "Minute").invoke_accessible_increment_action();
    assert_eq!((ui.get_hour(), ui.get_minute()), (0, 0));
    find(&ui, AccessibleRole::Spinbox, "Hour").invoke_accessible_decrement_action();
    assert_eq!(ui.get_hour(), 23);
    let on = |ui: &MobileProbe| {
        use slint::Model;
        ui.get_chips().iter().map(|c| c.selected).collect::<Vec<_>>()
    };
    tap(&ui, AccessibleRole::Button, "Photos");
    assert_eq!(on(&ui), [false, true, false]);
    tap(&ui, AccessibleRole::Button, "PDF");
    assert_eq!(on(&ui), [false, false, true]);
    // The same chip as an earlier pick, after another one was on.
    tap(&ui, AccessibleRole::Button, "Photos");
    assert_eq!(on(&ui), [false, true, false]);
}

#[test]
fn onboarding_moves_by_button_swipe_and_back() {
    let ui = probe(3);
    tap(&ui, AccessibleRole::Button, "Next");
    assert_eq!(ui.get_page(), 1);
    drag(&ui, (300., 300.), -200., 0.);
    assert_eq!(ui.get_page(), 2);
    press(&ui, Key::Back);
    assert_eq!(ui.get_page(), 1);
    tap(&ui, AccessibleRole::Button, "Next");
    tap(&ui, AccessibleRole::Button, "Get started");
    assert_eq!(ui.get_log(), "onboarded;");
}

#[test]
fn cards_change_columns_with_the_width_and_the_now_bar_has_two_targets() {
    let ui = probe(4);
    assert_eq!(ui.get_columns(), 2);
    tap(&ui, AccessibleRole::ListItem, "b");
    tap(&ui, AccessibleRole::Button, "Stop");
    let (x, y) = center(&find(&ui, AccessibleRole::Button, "Now"));
    let position = LogicalPosition::new(x - 60., y);
    let button = PointerEventButton::Left;
    ui.window().dispatch_event(WindowEvent::PointerPressed { position, button });
    ui.window().dispatch_event(WindowEvent::PointerReleased { position, button });
    assert_eq!(ui.get_log(), "card-1;stop;now;");
    ui.window().set_size(slint::LogicalSize::new(900., 760.));
    settle();
    assert_eq!(ui.get_columns(), 4);
}
