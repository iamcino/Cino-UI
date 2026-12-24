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
fn theme_switch_grows_with_its_label() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.window().set_size(slint::LogicalSize::new(880., 1600.));
    ui.show().unwrap();
    let theme = ui.global::<crate::Theme>();
    theme.set_family(1);
    theme.set_dark(false);
    ui.set_page(4);
    let switch = || labelled(&ui, AccessibleRole::Switch, "Chế độ tối").expect("theme switch");
    assert_eq!(switch().accessible_value().as_deref(), Some("Sáng"));
    assert!((switch().size().width - 100.0).abs() < 0.5, "100%: {}", switch().size().width);
    theme.set_text_scale(2.25);
    // "Sáng" at 27px semibold needs more than the 50px the old track left.
    assert!(switch().size().width > 110.0, "225%: {}", switch().size().width);
}

#[test]
fn glass_preset_names_follow_the_language() {
    use slint::Model;
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    let theme = ui.global::<crate::Theme>();
    let names = |m: slint::ModelRc<slint::SharedString>| m.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(names(theme.get_glass_styles()), ["Thường", "Trong", "Pha lê"]);
    assert_eq!(names(theme.get_glass_icon_styles()), ["Nét", "Trong", "Màu"]);
    ui.global::<Lang>().set_english(true);
    assert_eq!(names(theme.get_glass_styles()), ["Regular", "Clear", "Crystal"]);
    assert_eq!(names(theme.get_glass_icon_styles()), ["Line", "Clear", "Color"]);
    theme.set_glass_style(1);
    assert!((theme.get_glass_style_opacity() - 0.20).abs() < 1e-6);
}
