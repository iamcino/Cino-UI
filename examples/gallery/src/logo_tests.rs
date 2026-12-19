//! AccentLogo follows the theme: a dark tip on a light tile, one colour in
//! high contrast, and the old fixed look when follow-theme is off.

use crate::{LogoProbe, Theme};
use slint::{Brush, Color, ComponentHandle};

fn probe() -> LogoProbe {
    i_slint_backend_testing::init_no_event_loop();
    let ui = LogoProbe::new().unwrap();
    ui.show().unwrap();
    ui
}

const LIGHT_TIP: Color = Color::from_rgb_u8(0x1b, 0x1e, 0x24);
const DARK_TIP: Color = Color::from_rgb_u8(0xf3, 0xf1, 0xea);

#[test]
fn tip_follows_dark_and_light() {
    let ui = probe();
    let t = ui.global::<Theme>();
    t.set_dark(true);
    assert_eq!(ui.get_tip(), DARK_TIP);
    t.set_dark(false);
    assert_eq!(ui.get_tip(), LIGHT_TIP);
    // Liquid Glass light keeps the dark tip too.
    t.set_family(1);
    assert_eq!(ui.get_tip(), LIGHT_TIP);
    assert!(!ui.get_mono());
}

#[test]
fn high_contrast_is_one_colour_on_the_window_colour() {
    let ui = probe();
    let t = ui.global::<Theme>();
    t.set_high_contrast(true);
    assert!(ui.get_mono());
    assert_eq!(ui.get_tile(), t.get_glass_icon_tile_bg());
}

#[test]
fn follow_theme_off_keeps_the_graphite_tile() {
    let ui = probe();
    let t = ui.global::<Theme>();
    t.set_dark(false);
    ui.set_follow(false);
    assert_eq!(ui.get_tip(), DARK_TIP);
    let Brush::LinearGradient(g) = ui.get_tile() else { panic!("tile should be a gradient") };
    assert_eq!(g.stops().next().unwrap().color, Color::from_rgb_u8(0x1b, 0x1e, 0x24));
}
