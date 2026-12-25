//! Adaptive shell: NavigationView modes by window width, the pane toggle and
//! overlay, Splitter limits, and a Sidebar that fills the window height
//! without a filler of its own. Runs on Slint's headless testing backend.

use crate::{NavPaneMode, NavProbe, RevealProbe, SidebarFillerProbe, SidebarStretchProbe};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, SharedString};

fn settle() {
    slint::platform::update_timers_and_animations();
}

fn press(win: &slint::Window, key: impl Into<SharedString>) {
    let text: SharedString = key.into();
    win.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    win.dispatch_event(WindowEvent::KeyReleased { text });
    settle();
}

fn all(root: &impl i_slint_backend_testing::ElementRoot, role: AccessibleRole, label: &str) -> Vec<ElementHandle> {
    ElementQuery::from_root(root)
        .match_descendants()
        .match_accessible_role(role)
        .match_accessible_label(label)
        .find_all()
}

fn first(root: &impl i_slint_backend_testing::ElementRoot, role: AccessibleRole, label: &str) -> ElementHandle {
    all(root, role, label)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("{role:?} {label:?} not found"))
}

fn nav(width: f32) -> NavProbe {
    i_slint_backend_testing::init_no_event_loop();
    let ui = NavProbe::new().unwrap();
    ui.global::<crate::Lang>().set_english(true);
    ui.window().set_size(LogicalSize::new(width, 600.));
    ui.show().unwrap();
    settle();
    ui
}

#[test]
fn sidebar_fills_height_without_filler() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = SidebarStretchProbe::new().unwrap();
    ui.window().set_size(LogicalSize::new(600., 900.));
    ui.show().unwrap();
    settle();
    let pane = ElementQuery::from_root(&ui)
        .match_descendants()
        .match_accessible_role(AccessibleRole::Navigation)
        .find_first()
        .expect("sidebar");
    assert_eq!(pane.size().height, 900.);
    // Its own entries must not cap the window's height (0.11 starter: the
    // window stopped at 420px).
    assert!(ui.get_sidebar_max() > 10_000., "max-height {}", ui.get_sidebar_max());
    // Entries stay at the top, in order.
    let one = first(&ui, AccessibleRole::ListItem, "One").absolute_position().y;
    let two = first(&ui, AccessibleRole::ListItem, "Two").absolute_position().y;
    assert!(one < two && two < 100., "one {one} two {two}");
}

#[test]
fn sidebar_filler_still_pushes_to_bottom() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = SidebarFillerProbe::new().unwrap();
    ui.window().set_size(LogicalSize::new(600., 700.));
    ui.show().unwrap();
    settle();
    let bottom = first(&ui, AccessibleRole::ListItem, "Bottom");
    let end = bottom.absolute_position().y + bottom.size().height;
    assert!(end > 650. && end <= 700., "bottom entry ends at {end}");
}

#[test]
fn pane_mode_follows_window_width() {
    let ui = nav(1100.);
    for (w, mode, pane) in [
        (1100., NavPaneMode::Expanded, 220.),
        (1008., NavPaneMode::Expanded, 220.),
        (800., NavPaneMode::Compact, 48.),
        (641., NavPaneMode::Compact, 48.),
        (500., NavPaneMode::Minimal, 0.),
    ] {
        ui.window().set_size(LogicalSize::new(w, 600.));
        settle();
        assert_eq!(ui.get_mode(), mode, "width {w}");
        assert_eq!(ui.get_pane_width(), pane, "width {w}");
    }
}

#[test]
fn fixed_pane_mode_ignores_width() {
    let ui = nav(500.);
    ui.set_pane_mode(NavPaneMode::Expanded);
    settle();
    assert_eq!(ui.get_pane_width(), 220.);
}

#[test]
fn toggle_folds_expanded_pane_to_rail() {
    let ui = nav(1100.);
    first(&ui, AccessibleRole::Button, "Open or close navigation").invoke_accessible_default_action();
    settle();
    assert!(ui.get_collapsed());
    assert_eq!(ui.get_mode(), NavPaneMode::Compact);
    assert!(!ui.get_overlay_open(), "expanded windows fold, they do not overlay");
    // The rail still names every entry for screen readers.
    assert!(!all(&ui, AccessibleRole::ListItem, "Sent").is_empty());
}

#[test]
fn overlay_opens_picks_and_closes() {
    let ui = nav(500.);
    first(&ui, AccessibleRole::Button, "Open navigation").invoke_accessible_default_action();
    settle();
    assert!(ui.get_overlay_open());
    first(&ui, AccessibleRole::ListItem, "Drafts").invoke_accessible_default_action();
    settle();
    assert_eq!(ui.get_selected(), 2);
    assert!(!ui.get_overlay_open());
}

#[test]
fn overlay_closes_on_escape() {
    let ui = nav(800.);
    first(&ui, AccessibleRole::Button, "Open or close navigation").invoke_accessible_default_action();
    settle();
    assert!(ui.get_overlay_open());
    press(ui.window(), Key::Escape);
    assert!(!ui.get_overlay_open());
}

#[test]
fn footer_entry_index_follows_items() {
    let ui = nav(1100.);
    first(&ui, AccessibleRole::ListItem, "Settings").invoke_accessible_default_action();
    settle();
    assert_eq!(ui.get_selected(), 3);
}

#[test]
fn splitter_stays_in_limits() {
    let ui = nav(1100.);
    let split = first(&ui, AccessibleRole::Slider, "Resize pane");
    assert_eq!(split.accessible_value().as_deref(), Some("300"));
    for _ in 0..20 {
        split.invoke_accessible_increment_action();
    }
    settle();
    assert_eq!(ui.get_list_width(), 400.);
    for _ in 0..20 {
        split.invoke_accessible_decrement_action();
    }
    settle();
    assert_eq!(ui.get_list_width(), 240.);
    // Dragging moves it by the pointer's travel, inside the limits.
    let at = split.absolute_position();
    let size = split.size();
    let target = LogicalPosition::new(at.x + size.width / 2. + 60., at.y + size.height / 2.);
    split.mock_drag(target, PointerEventButton::Left);
    settle();
    let w = ui.get_list_width();
    assert!((295.0..=305.0).contains(&w), "dragged to {w}");
}

#[test]
fn a_page_follows_a_part_that_unfolds() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = RevealProbe::new().unwrap();
    ui.window().set_size(LogicalSize::new(600., 400.));
    ui.show().unwrap();
    settle();
    let run = || {
        for _ in 0..60 {
            i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(16));
        }
    };
    ui.invoke_unfold();
    run();
    assert_eq!(ui.get_part_height(), 200.);
    let end = ui.get_part_top() + ui.get_part_height();
    assert!(end <= 400. && end > 360., "the part ends at {end}");
    // Already in view: nothing moves.
    let top = ui.get_part_top();
    ui.invoke_unfold();
    run();
    assert_eq!(ui.get_part_top(), top);
    // Above the view: the page comes back down to it.
    assert!(ui.get_first_top() < 0.);
    ui.invoke_back();
    run();
    assert!(ui.get_first_top() >= 0., "{}", ui.get_first_top());
}
