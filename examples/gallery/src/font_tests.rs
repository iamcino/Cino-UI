//! Fonts and the type ramp: the Appearance font choice sets Theme.font,
//! and each family gets its size and line-height correction.

use crate::{GalleryWindow, Lang, Theme};
use i_slint_backend_testing::{AccessibleRole, ElementQuery};
use slint::ComponentHandle;

fn gallery() -> GalleryWindow {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.global::<Lang>().set_english(true);
    ui.show().unwrap();
    ui
}

#[test]
fn fluent_ramp_at_100_percent() {
    let ui = gallery();
    let t = ui.global::<Theme>();
    assert_eq!(t.get_font(), "Inter");
    for (got, want) in [
        (t.get_fs_caption(), 12.),
        (t.get_fs_body(), 14.),
        (t.get_fs_heading(), 14.),
        (t.get_fs_title(), 18.),
        (t.get_fs_subtitle(), 20.),
        (t.get_fs_display(), 28.),
        (t.get_fs_title_large(), 40.),
    ] {
        assert_eq!(got, want);
    }
}

#[test]
fn family_correction_and_text_scale_multiply() {
    let ui = gallery();
    let t = ui.global::<Theme>();
    t.set_font("IBM Plex Sans".into());
    assert!((t.get_fs_body() - 14.7).abs() < 0.01, "{}", t.get_fs_body());
    t.set_text_scale(2.0);
    assert!((t.get_fs_body() - 29.4).abs() < 0.01, "{}", t.get_fs_body());
    // Be Vietnam Pro's tall stacked capitals get more line height.
    t.set_font("Be Vietnam Pro".into());
    assert!((t.get_lh_body() - 1.38).abs() < 0.001);
    // A family the kit does not know is left as it is.
    t.set_text_scale(1.0);
    t.set_font("Some Font".into());
    assert_eq!(t.get_fs_body(), 14.);
    assert!((t.get_lh_body() - 1.3).abs() < 0.001);
}

#[test]
fn appearance_font_choice_sets_theme_font() {
    let ui = gallery();
    // Tall enough that every font choice is inside the scroll view.
    ui.window().set_size(slint::LogicalSize::new(880., 1600.));
    ui.set_page(4);
    slint::platform::update_timers_and_animations();
    let last = ElementQuery::from_root(&ui)
        .match_descendants()
        .match_accessible_role(AccessibleRole::RadioButton)
        .match_accessible_label("Segoe UI Variable Text")
        .find_first()
        .expect("last font choice");
    assert_eq!(last.accessible_checked(), Some(false));
    last.invoke_accessible_default_action();
    slint::platform::update_timers_and_animations();
    assert_eq!(ui.global::<Theme>().get_font(), "Segoe UI Variable Text");
    assert_eq!(last.accessible_checked(), Some(true));
}
