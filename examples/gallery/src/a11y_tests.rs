//! Screen-reader characterization (WCAG 4.1.2 name, role, value): open every
//! gallery page and overlay on Slint's headless testing backend and check
//! that each control a screen reader can reach has a role and a name, plus
//! the specific names the kit derives itself.

use crate::{ContrastColors, GalleryWindow, Lang};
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
    // Tall enough that the whole group is inside the scroll view (the
    // query skips what the page clips away).
    ui.window().set_size(slint::LogicalSize::new(880., 1600.));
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

#[test]
fn text_size_grows_controls_instead_of_clipping() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.global::<Lang>().set_english(true);
    ui.show().unwrap();
    let button = || labelled(&ui, AccessibleRole::Button, "Primary").expect("primary button");
    let at_100 = button().size().height;
    ui.global::<crate::Theme>().set_text_scale(2.0);
    let at_200 = button().size().height;
    // 32px at 100%; one line of body text grows by (2.0 - 1) * 14 * 1.3.
    assert!((at_100 - 32.0).abs() < 0.5, "100%: {at_100}");
    assert!((at_200 - (32.0 + 18.2)).abs() < 0.5, "200%: {at_200}");
    assert_eq!(ui.global::<crate::Theme>().get_fs_body(), 28.0);
    // Out-of-range values clamp to Windows' 100-225%.
    ui.global::<crate::Theme>().set_text_scale(4.0);
    assert_eq!(ui.global::<crate::Theme>().get_fs_body(), 14.0 * 2.25);
}

#[test]
fn contrast_theme_paints_with_the_system_palette() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    let theme = ui.global::<crate::Theme>();
    let palette = cino_ui::accessibility::ContrastPalette::from_rgb(
        cino_ui::accessibility::ContrastPalette::DESERT,
    );
    theme.set_contrast_colors(cino_ui::contrast_colors!(ContrastColors, palette));
    theme.set_high_contrast(true);
    for family in [0, 1] {
        theme.set_family(family);
        assert_eq!(theme.get_label(), palette.window_text, "family {family}");
        assert_eq!(theme.get_group(), palette.window, "family {family}");
        assert_eq!(theme.get_window_bg(), palette.window, "family {family}");
        assert_eq!(theme.get_accent_fill(), palette.highlight, "family {family}");
        assert_eq!(theme.get_on_accent(), palette.highlight_text, "family {family}");
        assert_eq!(theme.get_accent_text(), palette.hotlight, "family {family}");
        assert_eq!(theme.get_glass_blur(), 0.0, "family {family}");
    }
}
