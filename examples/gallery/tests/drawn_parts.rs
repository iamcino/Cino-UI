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

/// The accent dot sits in the middle of its ring: seen once 0.5px off on dark
/// glass, where a second ring snapped to the pixel grid on its own.
#[test]
fn slider_dot_is_centred_in_its_ring() {
    cino_ui::render::init().unwrap();
    for scale in [1.0, 1.25, 1.5, 2.0] {
        for value in [0.3, 0.45, 0.5, 0.72] {
            let ui = ThumbProbe::new().unwrap();
            ui.global::<Theme>().set_family(1);
            ui.global::<Theme>().set_dark(true);
            ui.global::<Motion>().set_reduced(true);
            ui.set_value(value);
            ui.show().unwrap();
            let image =
                cino_ui::render::render(ui.window(), 170, 40, scale, Duration::from_millis(20))
                    .unwrap();
            let row = |y: f32, reach: f32, weight: &dyn Fn(Rgba8Pixel) -> f32| {
                // Centre of the drawn weight within `reach` of the thumb's middle.
                let middle = (10.0 + 9.0 + 130.0 * value) * scale;
                let line = (y * scale) as usize * image.width() as usize;
                let (mut sum, mut at) = (0.0, 0.0);
                for x in (middle - reach * scale) as usize..=(middle + reach * scale) as usize {
                    let w = weight(image.as_slice()[line + x]);
                    sum += w;
                    at += w * x as f32;
                }
                assert!(sum > 0.0, "nothing drawn at {scale}, {value}");
                at / sum
            };
            // The dot through the middle; the ring 6px higher, clear of the
            // track and the dot.
            let dot = row(20.0, 6.0, &|p| (p.b as f32 - p.r as f32 - 60.0).max(0.0));
            let ring = row(14.5, 11.0, &|p| (p.r as f32 - 90.0).max(0.0));
            let off = (dot - ring) / scale;
            assert!(
                off.abs() < 0.25,
                "dot {off}px off centre at scale {scale}, value {value}"
            );
        }
    }
}

/// The app sets the number itself, such as "Restore defaults", after the user
/// has edited it once. Seen in UDM: the box kept the old number.
#[test]
fn number_box_follows_the_app_after_an_edit() {
    cino_ui::render::init().unwrap();
    let ui = NumberProbe::new().unwrap();
    ui.global::<Motion>().set_reduced(true);
    ui.show().unwrap();
    let digit = || {
        // Change handlers run between two frames.
        let frame = || {
            cino_ui::render::render(ui.window(), 180, 60, 1.0, Duration::from_millis(50)).unwrap()
        };
        frame();
        frame();
        let image = frame();
        (22..46)
            .flat_map(|y| (16..34).map(move |x| (x, y)))
            .map(|(x, y)| image.as_slice()[y * 180 + x])
            .collect::<Vec<_>>()
    };
    let press = |text: slint::SharedString| {
        ui.window()
            .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        ui.window()
            .dispatch_event(WindowEvent::KeyReleased { text });
    };
    let five = digit();
    ui.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));

    // Set after the box has lost the keyboard.
    press(Key::Tab.into());
    assert!(ui.get_box_focused());
    press(Key::UpArrow.into());
    assert_eq!(ui.get_value(), 6.0);
    press(Key::Tab.into());
    assert!(!ui.get_box_focused());
    assert!(digit() != five, "the edit shows");
    ui.set_value(5.0);
    assert!(digit() == five, "the app's number shows");

    // Set while the box still has the keyboard: leaving it must not bring the
    // old number back.
    press(Key::Tab.into());
    press(Key::UpArrow.into());
    digit();
    ui.set_value(5.0);
    digit();
    press(Key::Tab.into());
    assert!(digit() == five, "the old number came back");
    assert_eq!(ui.get_value(), 5.0);

    // A number being typed is the user's: it stays and counts on leaving.
    press(Key::Tab.into());
    press(Key::End.into());
    press("7".into());
    digit();
    ui.set_value(4.0);
    digit();
    press(Key::Tab.into());
    digit();
    assert!(
        ui.get_value().to_string().ends_with('7'),
        "{}",
        ui.get_value()
    );
}

/// WCAG contrast of two opaque pixels.
fn contrast(a: Rgba8Pixel, b: Rgba8Pixel) -> f64 {
    let light = |p: Rgba8Pixel| {
        let f = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(p.r) + 0.7152 * f(p.g) + 0.0722 * f(p.b)
    };
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The fill of a secondary button is nearly the window's own colour in light
/// Cinder: its edge has to show where the button is.
#[test]
fn secondary_button_has_a_visible_edge() {
    cino_ui::render::init().unwrap();
    for (dark, high_contrast, floor) in [(false, false, 1.3), (true, false, 1.3), (true, true, 3.0)] {
        for scale in [1.0, 1.5, 2.0] {
            let ui = ButtonProbe::new().unwrap();
            ui.global::<Motion>().set_reduced(true);
            ui.global::<Theme>().set_dark(dark);
            ui.global::<Theme>().set_high_contrast(high_contrast);
            ui.show().unwrap();
            let image = cino_ui::render::render(ui.window(), 140, 80, scale, Duration::from_millis(50)).unwrap();
            let px = |v: f32| (v * scale) as usize;
            let row = &image.as_slice()[px(36.0) * image.width() as usize..];
            let best = (px(18.0)..px(23.0)).map(|x| contrast(row[x], row[px(10.0)])).fold(0.0, f64::max);
            assert!(best >= floor, "dark {dark}, high contrast {high_contrast}, scale {scale}: {best:.2}");
        }
    }
}

/// `Fluent.dark-theme` is two paths side by side: a solid left half and a thin
/// ring on the right. Both have to draw, without covering each other (a
/// translucent colour would turn darker there).
#[test]
fn half_disc_icon_draws_both_paths_without_overlap() {
    cino_ui::render::init().unwrap();
    for filled in [false, true] {
        let ui = HalfDiscProbe::new().unwrap();
        ui.set_filled(filled);
        ui.show().unwrap();
        // 8 pixels to one unit of the icon's 20-unit grid.
        let image = cino_ui::render::render(ui.window(), 20, 20, 8.0, Duration::from_millis(50)).unwrap();
        let at = |x: f32, y: f32| {
            image.as_slice()[(y * 8.0) as usize * image.width() as usize + (x * 8.0) as usize].r
        };
        let ink = at(5.0, 10.0);
        assert!((120..=135).contains(&ink), "left half: {ink}");
        assert!(at(17.5, 10.0).abs_diff(ink) <= 2, "ring: {}", at(17.5, 10.0));
        assert_eq!(at(13.0, 10.0), 255, "inside the ring");
        assert_eq!(at(19.0, 10.0), 255, "outside the ring");
        let darkest = image.as_slice().iter().map(|p| p.r).min().unwrap();
        assert!(darkest + 2 >= ink, "the paths overlap: {darkest} under {ink}");
    }
}
