//! Mobile layouts (0.14.2): touch density, the bottom tab bar, the rail that
//! takes over from 600px, the bottom sheet and swipe-free keyboard use.

use crate::{GalleryWindow, Lang, Theme};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, SharedString};

fn press(ui: &GalleryWindow, key: impl Into<SharedString>) {
    let text: SharedString = key.into();
    ui.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    ui.window().dispatch_event(WindowEvent::KeyReleased { text });
    slint::platform::update_timers_and_animations();
}

// One handle per on-screen control: the query can return the same control
// more than once (nested component roots), so keep one per rectangle.
fn all(ui: &GalleryWindow, role: AccessibleRole, label: &str) -> Vec<ElementHandle> {
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for e in ElementQuery::from_root(ui)
        .match_descendants()
        .match_accessible_role(role)
        .match_accessible_label(label)
        .find_all()
    {
        let (p, s) = (e.absolute_position(), e.size());
        let key = (p.x.round() as i32, p.y.round() as i32, s.width.round() as i32, s.height.round() as i32);
        if !seen.contains(&key) {
            seen.push(key);
            out.push(e);
        }
    }
    out.sort_by(|a, b| {
        let (pa, pb) = (a.absolute_position(), b.absolute_position());
        (pa.y.round() as i32 / 400, pa.x as i32).cmp(&(pb.y.round() as i32 / 400, pb.x as i32))
    });
    out
}

fn settle() {
    for _ in 0..3 {
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(400));
    }
}

fn mobile_page() -> GalleryWindow {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.global::<Lang>().set_english(true);
    // Tall enough that both phones and the tablet frame are in view.
    ui.window().set_size(slint::LogicalSize::new(1200., 1600.));
    ui.show().unwrap();
    ui.set_page(7);
    settle();
    ui
}

#[test]
fn touch_density_gives_44px_controls_and_wins_over_compact() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.global::<Lang>().set_english(true);
    ui.show().unwrap();
    settle();
    let theme = ui.global::<Theme>();
    theme.set_touch(true);
    assert_eq!(theme.get_h_control(), 44.0);
    assert_eq!(theme.get_h_item(), 48.0);
    assert_eq!(theme.get_h_bar(), 52.0);
    theme.set_compact(true);
    assert_eq!(theme.get_h_control(), 44.0, "touch wins over compact");
    let button = all(&ui, AccessibleRole::Button, "Primary").remove(0);
    let h = button.size().height;
    assert!((h - 44.0).abs() < 0.5, "touch button: {h}");
    theme.set_text_scale(2.0);
    let grown = button.size().height;
    assert!((grown - (44.0 + 18.2)).abs() < 0.5, "touch 200%: {grown}");
}

#[test]
fn phones_get_a_tab_bar_and_the_tablet_a_rail() {
    let ui = mobile_page();
    // Three shells show "Downloads": two bars, one rail.
    let tabs = all(&ui, AccessibleRole::Tab, "Downloads");
    assert_eq!(tabs.len(), 3, "tabs: {}", tabs.len());
    // The floating bar has its search button apart from the tabs.
    assert_eq!(all(&ui, AccessibleRole::Button, "Search").len(), 1);
    // Only the rail (700px wide, medium class) has the expand button.
    assert_eq!(all(&ui, AccessibleRole::Button, "Expand navigation").len(), 1);
    // Tab state: the docked phone starts on Downloads.
    assert_eq!(tabs[1].accessible_item_selected(), Some(true));
    assert_eq!(tabs[0].accessible_item_selected(), Some(false));
    // Every tab is at least a 48px target.
    for t in all(&ui, AccessibleRole::Tab, "Library") {
        assert!(t.size().width >= 48.0 && t.size().height >= 48.0, "{:?}", t.size());
    }
}

#[test]
fn tapping_and_arrow_keys_move_between_tabs() {
    let ui = mobile_page();
    all(&ui, AccessibleRole::Tab, "Library")[0].mock_single_click(PointerEventButton::Left);
    assert_eq!(ui.get_phone_tab(), 2);
    press(&ui, Key::RightArrow);
    assert_eq!(ui.get_phone_tab(), 3);
    // Wraps around at the end.
    press(&ui, Key::RightArrow);
    assert_eq!(ui.get_phone_tab(), 0);
    press(&ui, Key::LeftArrow);
    assert_eq!(ui.get_phone_tab(), 3);
    // The rail on the tablet moves its own selection.
    all(&ui, AccessibleRole::Tab, "Library")[2].mock_single_click(PointerEventButton::Left);
    assert_eq!(ui.get_tablet_tab(), 2);
}

#[test]
fn rail_expands_from_its_menu_button() {
    let ui = mobile_page();
    let expand = all(&ui, AccessibleRole::Button, "Expand navigation").remove(0);
    expand.mock_single_click(PointerEventButton::Left);
    settle();
    assert_eq!(all(&ui, AccessibleRole::Button, "Collapse navigation").len(), 1);
}

#[test]
fn fab_opens_the_bottom_sheet_and_escape_closes_it() {
    let ui = mobile_page();
    assert!(!ui.get_mobile_sheet_open());
    // The docked phone's FAB (the rail's FAB is the second "Add").
    all(&ui, AccessibleRole::Button, "Add")[0].mock_single_click(PointerEventButton::Left);
    assert!(ui.get_mobile_sheet_open());
    settle();
    assert_eq!(all(&ui, AccessibleRole::Groupbox, "New download").len(), 1);
    press(&ui, Key::Escape);
    assert!(!ui.get_mobile_sheet_open());
}

#[test]
fn selection_swaps_the_fab_for_a_floating_toolbar() {
    let ui = mobile_page();
    ui.set_selecting(true);
    settle();
    assert_eq!(all(&ui, AccessibleRole::Groupbox, "Actions").len(), 1);
    for name in ["Share", "Copy", "Delete", "Clear selection"] {
        assert_eq!(all(&ui, AccessibleRole::Button, name).len(), 1, "{name}");
    }
    all(&ui, AccessibleRole::Button, "Clear selection")[0].mock_single_click(PointerEventButton::Left);
    assert!(!ui.get_selecting());
}
