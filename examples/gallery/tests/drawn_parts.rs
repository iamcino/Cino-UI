//! Checks that need real pixels or a real layout pass. They run in their own
//! process: the headless renderer and the testing backend of the unit tests
//! cannot share one.

include!(concat!(env!("OUT_DIR"), "/drawn_parts.rs"));

use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, Rgba8Pixel, SharedPixelBuffer};
use std::time::Duration;

const W: u32 = 320;
const H: u32 = 400;

fn probe() -> DrawnPartsProbe {
    cino_ui::render::init().unwrap();
    let ui = DrawnPartsProbe::new().unwrap();
    ui.global::<Motion>().set_reduced(true);
    ui.show().unwrap();
    ui
}

fn draw(ui: &DrawnPartsProbe) -> SharedPixelBuffer<Rgba8Pixel> {
    cino_ui::render::render(ui.window(), W, H, 1.0, Duration::from_millis(50)).unwrap()
}

/// The strip above the row, outside its own box, where the focus ring sits.
fn above_row(ui: &DrawnPartsProbe, image: &SharedPixelBuffer<Rgba8Pixel>) -> Vec<Rgba8Pixel> {
    let top = ui.get_row_y() as usize;
    let x = ui.get_row_x() as usize + 40;
    (top - 4..top)
        .map(|y| image.as_slice()[y * W as usize + x])
        .collect()
}

#[test]
fn tiles_without_a_height_are_as_tall_as_their_text() {
    let ui = probe();
    draw(&ui);
    let (dense, full) = (ui.get_dense_height(), ui.get_full_height());
    assert!(dense > 40.0 && dense <= 79.0, "dense tile: {dense}");
    assert!(full > 40.0, "full tile: {full}");
    assert!(ui.get_dense_row_height() >= dense);
}

#[test]
fn focus_ring_shows_outside_the_row_with_and_without_the_accent_bar() {
    for indicator in [false, true] {
        let ui = probe();
        ui.set_indicator(indicator);
        let before = above_row(&ui, &draw(&ui));
        assert!(!ui.get_row_focused());
        ui.window()
            .dispatch_event(WindowEvent::WindowActiveChanged(true));
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Tab.into(),
        });
        ui.window().dispatch_event(WindowEvent::KeyReleased {
            text: Key::Tab.into(),
        });
        let after = above_row(&ui, &draw(&ui));
        assert!(ui.get_row_focused(), "Tab reaches the row");
        assert_ne!(before, after, "no ring, indicator: {indicator}");
    }
}
