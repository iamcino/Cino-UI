//! Screen-reader characterization (WCAG 4.1.2 name, role, value): open every
//! gallery page and overlay on Slint's headless testing backend and check
//! that each control a screen reader can reach has a role and a name, plus
//! the specific names the kit derives itself.

use crate::{GalleryWindow, Lang};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use slint::ComponentHandle;

const INTERACTIVE: [AccessibleRole; 6] = [
    AccessibleRole::Button,
    AccessibleRole::Switch,
    AccessibleRole::Slider,
    AccessibleRole::RadioButton,
    AccessibleRole::Checkbox,
    AccessibleRole::TextInput,
];

fn interactive_count(ui: &GalleryWindow) -> usize {
    i_slint_backend_testing::ElementQuery::from_root(ui)
        .match_descendants()
        .match_predicate(|e| e.accessible_role().is_some_and(|r| INTERACTIVE.contains(&r)))
        .find_all()
        .len()
}

fn unnamed(ui: &GalleryWindow) -> Vec<String> {
    let mut out = Vec::new();
    for e in i_slint_backend_testing::ElementQuery::from_root(ui)
        .match_descendants()
        .match_predicate(|e| e.accessible_role().is_some_and(|r| INTERACTIVE.contains(&r)))
        .find_all()
    {
        let label = e.accessible_label().unwrap_or_default();
        if label.trim().is_empty() {
            out.push(format!("{:?} {:?}", e.accessible_role(), e.type_name()));
        }
    }
    out
}

fn labelled(ui: &GalleryWindow, role: AccessibleRole, label: &str) -> Option<ElementHandle> {
    i_slint_backend_testing::ElementQuery::from_root(ui)
        .match_descendants()
        .match_accessible_role(role)
        .match_accessible_label(label)
        .find_first()
}

#[test]
fn every_reachable_control_has_a_name() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.show().unwrap();
    let mut missing = Vec::new();
    for page in 0..5 {
        ui.set_page(page);
        if page == 0 {
            // The controls page alone has well over 20: the check is not vacuous.
            assert!(interactive_count(&ui) > 20, "found {}", interactive_count(&ui));
        }
        missing.extend(unnamed(&ui).into_iter().map(|m| format!("page {page}: {m}")));
    }
    ui.set_page(2);
    ui.set_dialog_open(true);
    missing.extend(unnamed(&ui).into_iter().map(|m| format!("dialog: {m}")));
    ui.set_dialog_open(false);
    ui.set_sheet_open(true);
    missing.extend(unnamed(&ui).into_iter().map(|m| format!("sheet: {m}")));
    assert!(missing.is_empty(), "controls without a name: {missing:#?}");
}

#[test]
fn kit_names_its_own_controls() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.global::<Lang>().set_english(true);
    ui.show().unwrap();

    // Caption buttons.
    for name in ["Minimize", "Close"] {
        assert!(labelled(&ui, AccessibleRole::Button, name).is_some(), "caption {name}");
    }
    // Appearance page: segments are radio buttons, swatches carry colour names.
    ui.set_page(4);
    let english = labelled(&ui, AccessibleRole::RadioButton, "English").expect("language segment");
    assert_eq!(english.accessible_checked(), Some(true));
    assert!(labelled(&ui, AccessibleRole::RadioGroup, "Language").is_some(), "segmented group name");
    for name in ["Blue", "Green", "Orange", "Pink", "Purple"] {
        assert!(labelled(&ui, AccessibleRole::RadioButton, name).is_some(), "swatch {name}");
    }
    // The dark-mode switch in a ToggleRow takes the row title.
    assert!(labelled(&ui, AccessibleRole::Switch, "Dark mode").is_some(), "dark mode switch");
}
