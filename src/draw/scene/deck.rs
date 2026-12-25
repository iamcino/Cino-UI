//! Writes the pictures of the presentation kit. Not part of the library: `tools/deck_art.py` runs it.

use super::cpu::{Cpu, Pictures};
use super::mark::Mark;
use super::story::Pose;
use super::{Canvas, Look, HEIGHT, WIDTH};
use crate::draw::Pixels;
use crate::draw::material::{ground, surface, Kind, Part, Surface};

/// Open sky over the scene, for words, in logical pixels. `tools/deck.py` knows it too.
const SKY: f32 = 280.;
const DAY: [u32; 7] = [0x1650b8, 0x0a58d8, 0xb23a22, 0x15161a, 0xb3221a, 0xa5190f, 0xae4c00];
const NIGHT: [u32; 7] = [0x2f62c4, 0x55adff, 0xf09a55, 0xeeeff2, 0xb8281f, 0xe2a745, 0xae4c00];

fn save(name: &str, w: u32, h: u32, bytes: &[u8]) {
    let folder = std::env::var("DECK_ART").expect("DECK_ART names a folder");
    std::fs::write(format!("{folder}/{name}-{w}x{h}.rgba"), bytes).unwrap();
}

#[test]
#[ignore = "writes the pictures of the presentation kit"]
fn deck_art() {
    std::thread::scope(|s| {
        for k in 0..7 {
            s.spawn(move || {
                for dark in [false, true] {
                    draw(k, dark);
                }
            });
        }
    });
}

fn draw(k: i32, dark: bool) {
    let (kind, d) = (Kind::from_index(k), dark as i32);
    // `fill` of the material in ui/material.slint.
    let fill = if dark { NIGHT[k as usize] } else { DAY[k as usize] };
    let accent = [(fill >> 16) as u8, (fill >> 8) as u8, fill as u8];
    let base = Surface {
        kind, part: Part::Scene, width: WIDTH, height: 270., radius: 0., dark, accent,
        on: 0., press: 0., glow: 0., touch: (0., 0.), seed: 5,
    };
    let g = ground::<Pixels>(kind, WIDTH, HEIGHT + SKY, dark, 4.);
    save(&format!("ground-{k}{d}"), g.width, g.height, g.data.as_flattened());
    if k == 6 {
        let f = surface::<Pixels>(&base, 4.);
        save(&format!("scene-{k}{d}"), f.width, f.height, f.data.as_flattened());
    }
    let pieces = [("key", 104., 104., 1., Part::Key), ("card", 860., 320., 0., Part::Card), ("bar", 90., 300., 1., Part::Key), ("off", 90., 300., 0., Part::Key)];
    for (name, width, height, on, part) in pieces {
        let radius = if width == 90. { 8. } else { 18. };
        let p = surface::<Pixels>(&Surface { part, width, height, radius, on, touch: (width / 2., height / 2.), ..base }, 2.);
        save(&format!("{name}-{k}{d}"), p.width, p.height, p.data.as_flattened());
    }
    if k < 6 {
        let look = Look::ALL[k as usize];
        let mark = Mark { bars: vec![], flow: vec![], hat: None, snow: None, ..Mark::default() };
        let scale = 4.;
        let mut pictures = Pictures::paint(look, dark, scale, &mark);
        if look != Look::Tet {
            pictures.0[0] = None;
        }
        let mut canvas = Canvas::new(WIDTH, HEIGHT, scale);
        Cpu::default().draw(&mut canvas, &Pose::finished(look, dark), &pictures, &mark);
        let bytes: Vec<u8> = canvas.pixels.iter().flatten().copied().collect();
        let w = 3040;
        save(&format!("scene-{k}{d}"), w, bytes.len() as u32 / 4 / w, &bytes);
    }
}
