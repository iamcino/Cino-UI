//! The four materials: text on every surface is readable, keys and rows work
//! from the keyboard, and screen readers get names and states.

use crate::{Drops, GalleryWindow, Lang, Material, Theme};
use cino_ui::material::{ground, surface, Kind, Part, Surface};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{Color, ComponentHandle, LogicalPosition, Rgba8Pixel, SharedPixelBuffer, SharedString};

fn page(index: i32) -> GalleryWindow {
    i_slint_backend_testing::init_no_event_loop();
    let ui = GalleryWindow::new().unwrap();
    ui.global::<Lang>().set_english(true);
    ui.window().set_size(slint::LogicalSize::new(1000., 3000.));
    ui.show().unwrap();
    ui.set_page(index);
    slint::platform::update_timers_and_animations();
    ui
}

fn press(ui: &GalleryWindow, key: impl Into<SharedString>) {
    let text: SharedString = key.into();
    ui.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    ui.window().dispatch_event(WindowEvent::KeyReleased { text });
    slint::platform::update_timers_and_animations();
}

fn all(ui: &GalleryWindow, role: AccessibleRole, label: &str) -> Vec<ElementHandle> {
    ElementQuery::from_root(ui).match_descendants().match_accessible_role(role).match_accessible_label(label).find_all()
}

fn first(ui: &GalleryWindow, role: AccessibleRole, label: &str) -> ElementHandle {
    all(ui, role, label).into_iter().next().unwrap_or_else(|| panic!("{role:?} {label:?} not found"))
}

fn luminance(c: [f32; 3]) -> f32 {
    let f = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}

fn contrast(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// The part of a surface where words stand, over `below`.
fn words_area(b: &SharedPixelBuffer<Rgba8Pixel>, pad: u32, below: [f32; 3]) -> Vec<[f32; 3]> {
    let (w, h) = (b.width(), b.height());
    let (iw, ih) = (w - 2 * pad, h - 2 * pad);
    let mut out = Vec::new();
    for y in (pad + ih * 3 / 10)..(pad + ih * 7 / 10) {
        for x in (pad + iw * 2 / 10)..(pad + iw * 8 / 10) {
            let p = b.as_slice()[(y * w + x) as usize];
            let a = p.a as f32 / 255.;
            let mix = |v: u8, i: usize| v as f32 / 255. * a + below[i] * (1. - a);
            out.push([mix(p.r, 0), mix(p.g, 1), mix(p.b, 2)]);
        }
    }
    out
}

fn mean(v: &[[f32; 3]]) -> [f32; 3] {
    let n = v.len() as f32;
    let mut m = [0.; 3];
    for c in v {
        for i in 0..3 {
            m[i] += c[i] / n;
        }
    }
    m
}

/// WCAG 1.4.3 on the drawn picture: 4.5:1 on average and at 95 of 100 pixels
/// no less than 4:1, so a fibre or a glint cannot eat a letter.
#[test]
fn text_reads_on_every_surface() {
    let ui = page(8);
    let m = ui.global::<Material>();
    m.set_bound(true);
    let mut bad = Vec::new();
    for (index, kind) in [Kind::Porcelain, Kind::Glass, Kind::Paper, Kind::Ink, Kind::Christmas, Kind::Tet, Kind::Cinder].into_iter().enumerate() {
        for dark in [false, true] {
            ui.global::<Theme>().set_dark(dark);
            m.set_kind(index as i32);
            let rgb = |c: Color| [c.red() as f32 / 255., c.green() as f32 / 255., c.blue() as f32 / 255.];
            let fill = m.get_fill();
            let base = ground(kind, 300., 200., dark, 1.);
            let floor = mean(&words_area(&base, 0, [0.; 3]));
            let draw = |part, width, height, on, press, below| {
                let q = Surface { kind, part, width, height, radius: 14., dark, accent: [fill.red(), fill.green(), fill.blue()], on, press, glow: 0., touch: (width / 2., height / 2.), seed: 3 };
                words_area(&surface(&q, 1.), 24, below)
            };
            let card = draw(Part::Card, 300., 120., 0., 0., floor);
            let sheet = mean(&card);
            let well = draw(Part::Well, 300., 44., 0., 0., sheet);
            let mut check = |what: &str, ink: Color, under: &[[f32; 3]]| {
                let average = contrast(rgb(ink), mean(under));
                let mut each: Vec<f32> = under.iter().map(|c| contrast(rgb(ink), *c)).collect();
                each.sort_by(f32::total_cmp);
                let low = each[each.len() / 20];
                if average < 4.5 || low < 4. {
                    bad.push(format!("{kind:?} dark {dark} {what}: {average:.2}, low {low:.2}"));
                }
            };
            check("text on a card", m.get_ink(), &card);
            check("quiet text on a card", m.get_ink2(), &card);
            check("accent text on a card", m.get_words(), &card);
            check("text on the ground", m.get_ink(), &words_area(&base, 0, floor));
            check("quiet text on the ground", m.get_ink2(), &words_area(&base, 0, floor));
            check("text in a well", m.get_ink(), &well);
            for (w, h) in [(48., 47.), (36., 32.), (200., 46.)] {
                check("a key that is off", m.get_ink(), &draw(Part::Key, w, h, 0., 0., sheet));
                check("a key that is on", m.get_on_fill(), &draw(Part::Key, w, h, 1., 1., sheet));
                check("a primary button", m.get_on_fill(), &draw(Part::Key, w, h, 1., 0., sheet));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn mode_keys_follow_the_arrows() {
    let ui = page(8);
    let key = |label: &str| first(&ui, AccessibleRole::RadioButton, label);
    key("Mixed").mock_single_click(PointerEventButton::Left);
    assert_eq!(ui.get_status(), "mode-1");
    assert_eq!(key("Mixed").accessible_checked(), Some(true));
    press(&ui, Key::RightArrow);
    assert_eq!(ui.get_status(), "mode-2");
    press(&ui, Key::Home);
    assert_eq!(ui.get_status(), "mode-0");
    assert_eq!(key("Mixed").accessible_checked(), Some(false));
    assert_eq!(key("Mixed").accessible_item_count(), Some(3));
}

#[test]
fn a_row_opens_in_place_and_escape_shuts_it() {
    let ui = page(8);
    let row = || first(&ui, AccessibleRole::Button, "Input method");
    assert_eq!(row().accessible_expanded(), Some(false));
    assert!(all(&ui, AccessibleRole::RadioButton, "VNI").is_empty(), "shut rows are not read");
    row().mock_single_click(PointerEventButton::Left);
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(400));
    assert_eq!(row().accessible_expanded(), Some(true));
    first(&ui, AccessibleRole::RadioButton, "VNI").mock_single_click(PointerEventButton::Left);
    assert_eq!(ui.get_status(), "method-VNI");
    assert_eq!(row().accessible_value().as_deref(), Some("VNI"));
    row().mock_single_click(PointerEventButton::Left);
    row().mock_single_click(PointerEventButton::Left);
    press(&ui, Key::Escape);
    assert_eq!(row().accessible_expanded(), Some(false));
    first(&ui, AccessibleRole::Button, "Shortcuts").invoke_accessible_default_action();
    assert_eq!(ui.get_status(), "method-VNI", "a disabled row does nothing");
}

#[test]
fn keys_buttons_and_switches_answer_the_keyboard() {
    let ui = page(8);
    first(&ui, AccessibleRole::Button, "Save").mock_single_click(PointerEventButton::Left);
    assert_eq!(ui.get_status(), "save");
    let busy = first(&ui, AccessibleRole::Button, "Saving");
    assert_eq!(busy.accessible_enabled(), Some(false));
    assert_eq!(busy.accessible_description().as_deref(), Some("Working, 46%"));
    let switch = || first(&ui, AccessibleRole::Switch, "Vietnamese typing");
    switch().mock_single_click(PointerEventButton::Left);
    assert_eq!(ui.get_status(), "switch-off");
    press(&ui, Key::Space);
    assert_eq!(ui.get_status(), "switch-on");
    assert_eq!(switch().accessible_checked(), Some(true));
    first(&ui, AccessibleRole::Button, "Settings").mock_single_click(PointerEventButton::Left);
    assert_eq!(ui.get_status(), "settings");
}

#[test]
fn the_tray_panel_closes_on_escape_and_updates_in_place() {
    let ui = page(8);
    let group = first(&ui, AccessibleRole::RadioGroup, "Typing mode in the tray");
    let english = group
        .query_descendants()
        .match_accessible_role(AccessibleRole::RadioButton)
        .match_accessible_label("English")
        .find_first()
        .unwrap();
    english.mock_single_click(PointerEventButton::Left);
    assert_eq!(ui.get_status(), "tray-1");
    press(&ui, Key::Escape);
    assert_eq!(ui.get_status(), "tray-closed");
    first(&ui, AccessibleRole::Button, "Update").mock_single_click(PointerEventButton::Left);
    assert!(!all(&ui, AccessibleRole::Text, "Downloading 1.2.3. Keep working, it runs in the background.").is_empty());
}

#[test]
fn a_button_asks_again_before_it_deletes() {
    let ui = page(9);
    first(&ui, AccessibleRole::Button, "Delete the file").mock_single_click(PointerEventButton::Left);
    assert_ne!(ui.get_status(), "deleted");
    press(&ui, Key::Escape);
    first(&ui, AccessibleRole::Button, "Delete the file").mock_single_click(PointerEventButton::Left);
    // The query names one element several times; they must all be this button.
    let asking = all(&ui, AccessibleRole::Button, "Really delete?");
    assert!(asking.iter().all(|b| b.absolute_position() == asking[0].absolute_position()));
    assert!(!asking.is_empty());
    press(&ui, Key::Return);
    assert_eq!(ui.get_status(), "deleted");
    // It takes the question back by itself.
    first(&ui, AccessibleRole::Button, "Delete the file").mock_single_click(PointerEventButton::Left);
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(4100));
    assert!(all(&ui, AccessibleRole::Button, "Really delete?").is_empty());
}

#[test]
fn numbers_are_read_whole() {
    let ui = page(9);
    first(&ui, AccessibleRole::Text, "Downloaded 1284 MB");
    first(&ui, AccessibleRole::Button, "More").mock_single_click(PointerEventButton::Left);
    first(&ui, AccessibleRole::Text, "Downloaded 1801 MB");
}

#[test]
fn a_setup_goes_from_one_button_to_the_app() {
    use crate::{SetupState, SetupWindow};
    i_slint_backend_testing::init_no_event_loop();
    let ui = SetupWindow::new().unwrap();
    ui.global::<Lang>().set_english(true);
    ui.show().unwrap();
    let find = |role, label: &str| {
        let query = ElementQuery::from_root(&ui).match_descendants().match_accessible_role(role);
        query.match_accessible_label(label).find_first()
    };
    // The four materials and the season, one of them chosen.
    let themes = ["Porcelain", "Glass", "Paper", "Ink", "Christmas"];
    let chosen = themes.map(|name| find(AccessibleRole::RadioButton, name).unwrap().accessible_checked());
    assert_eq!(chosen, [Some(true), Some(false), Some(false), Some(false), Some(false)]);
    // In the other season the fifth place is Tết, and choosing it gives its own number.
    let m = ui.global::<Material>();
    m.set_season(5);
    find(AccessibleRole::RadioButton, "Tết").unwrap().invoke_accessible_default_action();
    assert_eq!((m.get_kind(), find(AccessibleRole::RadioButton, "Tết").unwrap().accessible_checked()), (5, Some(true)));
    assert!(find(AccessibleRole::RadioButton, "Christmas").is_none());
    find(AccessibleRole::RadioButton, "Porcelain").unwrap().invoke_accessible_default_action();
    m.set_season(4);
    // The button has the focus, so Enter installs.
    ui.window().dispatch_event(WindowEvent::KeyPressed { text: Key::Return.into() });
    assert_eq!(ui.get_state(), SetupState::Working);
    assert!(find(AccessibleRole::Text, "Installing").is_some());
    assert!(find(AccessibleRole::Button, "Install").is_none());
    ui.set_state(SetupState::Done);
    assert!(find(AccessibleRole::Button, "Open Cino Notes").is_some());
    ui.set_state(SetupState::Failed);
    find(AccessibleRole::Button, "Try again").unwrap().invoke_accessible_default_action();
    assert_eq!(ui.get_state(), SetupState::Working);
    // Taking it off: the box is off until someone ticks it.
    ui.set_state(SetupState::Remove);
    let data = find(AccessibleRole::Checkbox, "Delete saved data too").unwrap();
    assert_eq!(data.accessible_checked(), Some(false));
    find(AccessibleRole::Button, "Remove").unwrap().invoke_accessible_default_action();
    assert_eq!(ui.get_state(), SetupState::Removing);
}

#[test]
fn the_drop_of_glass_is_dragged_to_a_choice_and_stays_away_when_it_should() {
    use std::{cell::RefCell, rc::Rc};
    let ui = page(8);
    let m = ui.global::<Material>();
    m.set_bound(true);
    m.set_kind(1);
    let (drops, seen) = (ui.global::<Drops>(), Rc::new(RefCell::new(Vec::new())));
    let to = seen.clone();
    drops.on_join(|| 5);
    drops.on_place(move |p| to.borrow_mut().push(p));
    drops.set_lit(true);
    let at = |label: &str| {
        let e = first(&ui, AccessibleRole::RadioButton, label);
        let (p, s) = (e.absolute_position(), e.size());
        LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0)
    };
    let send = |e: WindowEvent| {
        ui.window().dispatch_event(e);
        slint::platform::update_timers_and_animations();
    };
    let button = PointerEventButton::Left;
    let (from, to) = (at("Glass"), at("Porcelain"));
    send(WindowEvent::PointerMoved { position: from });
    send(WindowEvent::PointerPressed { position: from, button });
    let up = seen.borrow().last().cloned().expect("a press calls the drop");
    assert!(up.held && (up.x + up.width / 2.0 - from.x).abs() < 1.0);
    send(WindowEvent::PointerMoved { position: LogicalPosition::new((from.x + to.x) / 2.0, from.y) });
    let half = seen.borrow().last().cloned().unwrap();
    assert!(half.held && half.x < up.x, "it follows the finger");
    send(WindowEvent::PointerMoved { position: to });
    send(WindowEvent::PointerReleased { position: to, button });
    assert_eq!(m.get_kind(), 0, "where it is let go is chosen");

    // A key press in another material, or with reduced motion, calls no drop.
    seen.borrow_mut().clear();
    let press_at = |p| {
        send(WindowEvent::PointerMoved { position: p });
        send(WindowEvent::PointerPressed { position: p, button });
        send(WindowEvent::PointerReleased { position: p, button });
    };
    press_at(at("Paper"));
    m.set_kind(1);
    ui.global::<crate::Motion>().set_reduced(true);
    slint::platform::update_timers_and_animations();
    press_at(at("Ink"));
    assert_eq!(m.get_kind(), 3);
    assert!(seen.borrow().is_empty());
}

/// WCAG 1.4.11: how far a bar has come is told from its groove at 3:1, thin or thick, on a
/// card and on the ground.
#[test]
fn a_bar_is_told_from_its_groove() {
    let ui = page(8);
    let m = ui.global::<Material>();
    m.set_bound(true);
    let mut bad = Vec::new();
    let kinds = [Kind::Porcelain, Kind::Glass, Kind::Paper, Kind::Ink, Kind::Christmas, Kind::Tet, Kind::Cinder];
    for (index, kind) in kinds.into_iter().enumerate() {
        for dark in [false, true] {
            ui.global::<Theme>().set_dark(dark);
            m.set_kind(index as i32);
            let rgb = |c: Color| [c.red() as f32 / 255., c.green() as f32 / 255., c.blue() as f32 / 255.];
            let fill = m.get_fill();
            let floor = mean(&words_area(&ground(kind, 300., 200., dark, 1.), 0, [0.; 3]));
            let draw = |part, width, height, on, below| {
                let q = Surface { kind, part, width, height, radius: height / 2., dark, accent: [fill.red(), fill.green(), fill.blue()], on, press: 0., glow: 0., touch: (width / 2., height / 2.), seed: 3 };
                mean(&words_area(&surface(&q, 2.), 48, below))
            };
            let card = if kind == Kind::Ink { floor } else { draw(Part::Card, 300., 120., 0., floor) };
            for (place, below) in [("ground", floor), ("card", card)] {
                let groove = m.get_groove();
                let a = groove.alpha() as f32 / 255.;
                let flat = std::array::from_fn(|i| rgb(groove)[i] * a + below[i] * (1. - a));
                let thin = contrast(rgb(m.get_mark()), flat);
                // Ink draws a line instead of a groove.
                let well = if kind == Kind::Ink { below } else { draw(Part::Well, 200., 14., 0., below) };
                // By night the edge is drawn as a mark.
                let edge = if dark { contrast(rgb(m.get_mark()), well) } else { 1. };
                let thick = contrast(draw(Part::Key, 120., 14., 1., well), well).max(edge);
                for (what, ratio) in [("thin", thin), ("thick", thick)] {
                    if ratio < 3. {
                        bad.push(format!("{kind:?} dark {dark}, {what} bar on the {place}: {ratio:.2}"));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A platform that draws for real, on a clock the test moves.
fn drawing() -> (std::rc::Rc<slint::platform::software_renderer::MinimalSoftwareWindow>, std::rc::Rc<std::cell::Cell<std::time::Duration>>) {
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use std::{cell::Cell, rc::Rc, time::Duration};
    struct Drawing(Rc<MinimalSoftwareWindow>, Rc<Cell<Duration>>);
    impl slint::platform::Platform for Drawing {
        fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
        fn duration_since_start(&self) -> Duration {
            self.1.get()
        }
    }
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let clock = Rc::new(Cell::new(Duration::ZERO));
    slint::platform::set_platform(Box::new(Drawing(window.clone(), clock.clone()))).unwrap();
    (window, clock)
}

/// The scene at the foot goes from one stage to the next, is still again, and comes back
/// whole.
#[test]
fn the_foot_of_a_window_tells_the_mode() {
    use std::time::Duration;
    let (window, clock) = drawing();
    let ui = GalleryWindow::new().unwrap();
    ui.global::<Lang>().set_english(true);
    ui.global::<Material>().set_bound(true);
    // Each stage is one colour nothing else has, and every other piece is clear.
    ui.global::<Material>().on_surface(|_, part, _, height, _, _, _, on, press, _, _, _, _, _| {
        let stage = if part != 3 || height < 100. { [0; 4] } else if on >= 1. { [0, 255, 0, 255] } else if press >= 1. { [255, 0, 0, 255] } else { [0, 0, 255, 255] };
        slint::Image::from_rgba8(SharedPixelBuffer::clone_from_slice(&stage.repeat(16), 4, 4))
    });
    window.set_size(slint::PhysicalSize::new(1000, 2400));
    ui.show().unwrap();
    ui.set_page(8);
    let shot = |wait: u64| {
        for _ in 0..2 {
            clock.set(clock.get() + Duration::from_millis(wait / 2));
            slint::platform::update_timers_and_animations();
        }
        ui.window().take_snapshot().unwrap()
    };
    // How much of the window is the colour of each stage, red, green and blue.
    let seen = |ms: u64| {
        let picture = shot(ms);
        [[255, 0, 0], [0, 255, 0], [0, 0, 255]].map(|c| picture.as_slice().iter().filter(|p| [p.r, p.g, p.b] == c).count())
    };
    let pick = |name: &str| first(&ui, AccessibleRole::RadioButton, name).invoke_accessible_default_action();
    shot(1000);
    let whole = seen(1000);
    assert!(whole[2] > 50_000, "the whole scene is not there: {whole:?}");
    pick("Mixed");
    let between = seen(180);
    // A few points of the page itself have such a colour.
    assert!(between.iter().all(|n| *n < 100), "the scene jumps: {between:?}");
    let half = seen(1000);
    assert!(half[1] > 50_000 && half[0] + half[2] < 100, "{half:?}");
    pick("English");
    shot(1000);
    let bare = seen(1000);
    assert!(bare[0] > 50_000 && bare[1] + bare[2] < 100, "{bare:?}");
    assert!(!ui.window().has_active_animations(), "it is not still at rest");
    pick("Vietnamese");
    shot(1000);
    assert_eq!(seen(1000), whole, "it does not come back as it was");
}

/// Dragging the edge of a window must not paint its large pictures at every step, and must
/// end with sharp ones.
#[test]
fn a_window_that_is_dragged_wider_paints_when_it_rests() {
    use std::time::Duration;
    use std::{cell::RefCell, rc::Rc};
    let (window, clock) = drawing();
    let ui = GalleryWindow::new().unwrap();
    let painted: Rc<RefCell<Vec<f32>>> = Rc::default();
    ui.global::<Material>().set_bound(true);
    ui.global::<Material>().on_ground({
        let painted = painted.clone();
        move |_, width, _, _, _| {
            // The painter keeps what it painted, so only a new size costs anything.
            if !painted.borrow().contains(&width) {
                painted.borrow_mut().push(width);
            }
            slint::Image::from_rgba8(SharedPixelBuffer::new(4, 4))
        }
    });
    ui.show().unwrap();
    let frame = |width: u32, wait: u64| {
        clock.set(clock.get() + Duration::from_millis(wait));
        window.set_size(slint::PhysicalSize::new(width, 700));
        slint::platform::update_timers_and_animations();
        ui.window().take_snapshot().unwrap();
        slint::platform::update_timers_and_animations();
    };
    for _ in 0..4 {
        frame(1000, 200);
    }
    painted.borrow_mut().clear();
    for step in 1..=20 {
        frame(1000 + step * 10, 16);
    }
    let during = painted.borrow().clone();
    assert!(during.len() <= 3, "painted at {during:?} during 20 steps");
    for _ in 0..2 {
        frame(1200, 200);
    }
    assert_eq!(painted.borrow().last(), Some(&1200.), "the ground is not sharp at rest");
}
