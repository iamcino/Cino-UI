//! The charts work from the keyboard and with the pointer, and screen readers get
//! every number. The test window has no graphics card, so they are flat here.

use crate::{Band, ChartFrame, Charts, GalleryWindow, Lang};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, SharedString};

fn page() -> (GalleryWindow, impl Sized) {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    let charts = cino_ui::bind_charts!(ui, Charts);
    ui.global::<Lang>().set_english(true);
    ui.window().set_size(slint::LogicalSize::new(1000., 3000.));
    ui.show().unwrap();
    ui.set_page(10);
    slint::platform::update_timers_and_animations();
    (ui, charts)
}

fn first(ui: &GalleryWindow, role: AccessibleRole, label: &str) -> ElementHandle {
    let all = ElementQuery::from_root(ui).match_descendants().match_accessible_role(role).find_all();
    let found = all.into_iter().find(|e| e.accessible_label().is_some_and(|l| l.starts_with(label)));
    found.unwrap_or_else(|| panic!("{role:?} {label:?} not found"))
}

fn press(ui: &GalleryWindow, key: impl Into<SharedString>) {
    let text: SharedString = key.into();
    ui.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    ui.window().dispatch_event(WindowEvent::KeyReleased { text });
    slint::platform::update_timers_and_animations();
}

/// A place in an element, 0 to 1 across and down.
fn place(e: &ElementHandle, x: f32, y: f32) -> LogicalPosition {
    let (at, size) = (e.absolute_position(), e.size());
    LogicalPosition::new(at.x + size.width * x, at.y + size.height * y)
}

fn click(ui: &GalleryWindow, position: LogicalPosition) {
    let button = PointerEventButton::Left;
    ui.window().dispatch_event(WindowEvent::PointerMoved { position });
    ui.window().dispatch_event(WindowEvent::PointerPressed { position, button });
    ui.window().dispatch_event(WindowEvent::PointerReleased { position, button });
    slint::platform::update_timers_and_animations();
}

#[test]
fn a_tile_is_chosen_with_the_pointer_and_by_a_screen_reader() {
    let (ui, _charts) = page();
    let tile = |label| first(&ui, AccessibleRole::Checkbox, label);
    assert_eq!(tile("Blender, 3.1 GB").accessible_checked(), Some(false));
    click(&ui, place(&tile("Blender"), 0.5, 0.5));
    assert_eq!(ui.get_status(), "tile-3");
    assert_eq!(tile("Blender").accessible_checked(), Some(true));
    press(&ui, Key::Space);
    assert_eq!(tile("Blender").accessible_checked(), Some(false), "the keyboard goes on from the click");
    tile("film.mkv").invoke_accessible_default_action();
    assert_eq!(tile("film.mkv").accessible_checked(), Some(true));
    assert_eq!(tile("photos.zip").accessible_checked(), Some(false));
}

#[test]
fn a_band_is_named_and_answers_a_click() {
    let (ui, _charts) = page();
    let band = first(&ui, AccessibleRole::ListItem, "ubuntu-26.04.iso, 42.1 MB/s");
    assert_eq!(band.accessible_item_count(), Some(3));
    // At the foot of the chart only the lowest band is there.
    click(&ui, place(&band, 0.5, 0.97));
    assert_eq!(ui.get_status(), "band-0");
}

#[test]
fn a_row_of_numbers_opens_by_click_and_by_key_and_says_its_parts() {
    let (ui, _charts) = page();
    let row = |label| first(&ui, AccessibleRole::ListItem, label);
    assert_eq!(row("Chrome").accessible_label().as_deref(), Some("Chrome, 714 of 3,794, Ads 470 430, Tracker 540 284"));
    assert_eq!(row("Chrome").accessible_expanded(), Some(true));
    let closed = row("Windows").size().height;
    click(&ui, place(&row("Windows"), 0.5, 0.5));
    assert_eq!(ui.get_status(), "stat-1");
    assert_eq!(row("Windows").accessible_expanded(), Some(true));
    assert_eq!(row("Chrome").accessible_expanded(), Some(false), "one at a time");
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(400));
    assert!(row("Windows").size().height > closed + 40.);
    // The keyboard goes on from the click.
    press(&ui, Key::Space);
    assert_eq!(ui.get_status(), "stat--1");
    row("Chrome").invoke_accessible_default_action();
    assert_eq!(ui.get_status(), "stat-0");
    // A row with nothing behind it is no button.
    click(&ui, place(&row("Steam"), 0.5, 0.5));
    assert_eq!(ui.get_status(), "stat-0");
    assert_eq!(row("Steam").accessible_expandable(), Some(false));
}

#[test]
fn a_bead_stands_for_a_round_amount_that_follows_the_width() {
    let (ui, _charts) = page();
    let bead = |width: f32| {
        ui.window().set_size(slint::LogicalSize::new(width, 3000.));
        slint::platform::update_timers_and_animations();
        let all = ElementQuery::from_root(&ui).match_descendants().match_accessible_role(AccessibleRole::Text).find_all();
        let text = all.into_iter().filter_map(|e| e.accessible_label()).find(|l| l.starts_with("Each bead is"));
        text.expect("the note names the bead").to_string()
    };
    assert_eq!([bead(1100.), bead(820.), bead(560.)], ["Each bead is 20 GB", "Each bead is 50 GB", "Each bead is 100 GB"]);
}

#[test]
fn a_week_is_painted_by_dragging_and_with_the_arrows() {
    let (ui, _charts) = page();
    let week = first(&ui, AccessibleRole::Slider, "Mon, 0 h");
    let hour = |day: f32, hour: f32| place(&week, (hour + 0.4) / 24., (day + 0.4) / 7.);
    let button = PointerEventButton::Left;
    let send = |e| ui.window().dispatch_event(e);
    send(WindowEvent::PointerMoved { position: hour(0., 9.) });
    send(WindowEvent::PointerPressed { position: hour(0., 9.), button });
    assert_eq!(ui.get_status(), "hour-9");
    send(WindowEvent::PointerMoved { position: hour(1., 10.) });
    assert_eq!(ui.get_status(), "hour-34");
    send(WindowEvent::PointerReleased { position: hour(1., 10.), button });
    press(&ui, Key::RightArrow);
    press(&ui, Key::Space);
    assert_eq!(ui.get_status(), "hour-35");
    press(&ui, Key::DownArrow);
    press(&ui, Key::Space);
    assert_eq!(ui.get_status(), "hour-59");
    let now = first(&ui, AccessibleRole::Slider, "Wed, 11 h");
    assert_eq!(now.accessible_value().as_deref(), Some("Full speed"));
}
