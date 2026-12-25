//! Screen-reader characterization (WCAG 4.1.2 name, role, value): open every
//! gallery page and overlay on Slint's headless testing backend and check
//! that each control a screen reader can reach has a role and a name, plus
//! the specific names the kit derives itself.

use crate::{ContrastColors, GalleryWindow, Lang};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use slint::ComponentHandle;

const INTERACTIVE: [AccessibleRole; 9] = [
    AccessibleRole::Combobox,
    AccessibleRole::Spinbox,
    AccessibleRole::Tab,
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
    for page in 0..13 {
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
    ui.set_sheet_open(false);
    ui.set_page(7);
    ui.set_mobile_sheet_open(true);
    ui.set_selecting(true);
    missing.extend(unnamed(&ui).into_iter().map(|m| format!("mobile: {m}")));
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
    // Tall enough that nothing is scrolled out of reach once the text is large.
    ui.window().set_size(slint::LogicalSize::new(1000., 3000.));
    ui.show().unwrap();
    // Let the page's entrance (a fade and an 8px rise) finish: the first
    // tick starts it, the second runs it to the end.
    for _ in 0..2 {
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(400));
    }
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
fn compact_density_shortens_controls_and_still_grows_with_text() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.global::<Lang>().set_english(true);
    // Tall enough that nothing is scrolled out of reach once the text is large.
    ui.window().set_size(slint::LogicalSize::new(1000., 3000.));
    ui.show().unwrap();
    for _ in 0..2 {
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(400));
    }
    let theme = ui.global::<crate::Theme>();
    let button = || labelled(&ui, AccessibleRole::Button, "Primary").expect("primary button");
    assert!((button().size().height - 32.0).abs() < 0.5);
    theme.set_compact(true);
    assert_eq!(theme.get_h_control(), 28.0);
    assert_eq!(theme.get_h_item(), 32.0);
    assert_eq!(theme.get_h_bar(), 36.0);
    let compact = button().size().height;
    // Never below the 28px hit-target floor (docs/DESIGN.md).
    assert!((compact - 28.0).abs() < 0.5, "compact: {compact}");
    // Text size still adds its growth on top of the compact height.
    theme.set_text_scale(2.0);
    let grown = button().size().height;
    assert!((grown - (28.0 + 18.2)).abs() < 0.5, "compact 200%: {grown}");
    // Body text keeps its size: density changes heights only.
    assert_eq!(theme.get_fs_body(), 28.0);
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
    assert_eq!(theme.get_label(), palette.window_text);
    assert_eq!(theme.get_group(), palette.window);
    assert_eq!(theme.get_window_bg(), palette.window);
    assert_eq!(theme.get_accent_fill(), palette.highlight);
    assert_eq!(theme.get_on_accent(), palette.highlight_text);
    assert_eq!(theme.get_accent_text(), palette.hotlight);
}

#[test]
fn text_field_takes_its_own_name() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.global::<Lang>().set_english(true);
    // Tall enough that the task-list frame is inside the scroll view.
    ui.window().set_size(slint::LogicalSize::new(1200., 2400.));
    ui.show().unwrap();
    ui.set_page(5);
    // The app's `label` wins over the placeholder.
    let field = labelled(&ui, AccessibleRole::TextInput, "Search tasks").expect("named text field");
    assert_eq!(field.accessible_placeholder_text().as_deref(), Some("Search"));
    // Without one, the placeholder names it.
    ui.set_page(0);
    assert!(labelled(&ui, AccessibleRole::TextInput, "Type, then Enter").is_some());
}

#[test]
fn glass_clarity_shows_only_where_the_desktop_shows_through() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.window().set_size(slint::LogicalSize::new(880., 1600.));
    ui.show().unwrap();
    ui.set_page(4);
    let material = ui.global::<crate::Material>();
    material.set_bound(true);
    material.set_kind(1);
    let row = || labelled(&ui, AccessibleRole::Slider, "Độ trong của kính").is_some();
    assert!(!row(), "a solid window has nothing to look through");
    material.set_see_through(true);
    assert!(row());
    assert!((material.get_ground_cover() - 0.70).abs() < 0.01 && material.get_card_cover() < 0.01);
    // A clearer ground is made up for by a denser card, so its text reads the same.
    material.set_clarity(1.0);
    let both = 1.0 - (1.0 - material.get_ground_cover()) * (1.0 - material.get_card_cover());
    assert!(material.get_ground_cover() < 0.5 && (both - 0.70).abs() < 0.01, "{both}");
    material.set_clarity(0.0);
    assert!((material.get_ground_cover() - 1.0).abs() < 1e-3);
    ui.global::<crate::Theme>().set_reduced_transparency(true);
    assert!(!row(), "the OS asked for less transparency");
}

/// Windows text at 225% in a window of 880px: a wide control goes below its label instead of
/// running out of the card, and side panes make room for longer words.
#[test]
fn the_largest_text_keeps_every_choice_in_the_window() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.global::<Lang>().set_english(true);
    ui.window().set_size(slint::LogicalSize::new(880., 3000.));
    ui.show().unwrap();
    let place = |label: &str| {
        let e = labelled(&ui, AccessibleRole::RadioButton, label).unwrap_or_else(|| panic!("{label} not found"));
        (e.absolute_position(), e.size())
    };
    let field = || labelled(&ui, AccessibleRole::TextInput, "Type, then Enter").expect("text field").absolute_position().y;
    let (before, _) = place("Auto");
    let theme = ui.global::<crate::Theme>();
    assert_eq!(theme.get_side_pane(), 220.);
    theme.set_text_scale(2.25);
    let (last, size) = place("Safe");
    assert!(last.x + size.width <= 880. - 24., "the last choice ends at {}", last.x + size.width);
    assert!(place("Auto").0.x < before.x, "the choices stay beside their label");
    assert!(field() > last.y + size.height, "the next row lies over the choices");
    assert_eq!(theme.get_side_pane(), 300.);
}
