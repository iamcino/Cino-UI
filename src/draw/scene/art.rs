//! The pictures a scene is built from. They are painted once for a look, a size and
//! light or dark, on a thread of their own; after that a scene only moves them.

use super::shape::hex;
use super::mark::{picture, reached, Mark, MarkPart};
use super::{christmas, hearth, ink, porcelain, tet, Canvas, Look};
use crate::draw::material::{fibres, hash, Fibre, Px, V};

pub(crate) const W: f32 = super::WIDTH;
pub(crate) const H: f32 = super::HEIGHT;

pub(crate) fn clear() -> Px {
    Px { c: [0.; 3], a: 0. }
}
pub(crate) fn solid(c: V) -> Px {
    Px { c, a: 1. }
}

/// One picture and, for some, when each point of it is reached (0..255).
pub struct Picture {
    pub image: Canvas,
    pub when: Option<When>,
}
pub struct When {
    pub width: usize,
    pub height: usize,
    pub values: Vec<u8>,
}

type Net = [[u32; 7]; 5];
const GLASS: [Net; 2] = [
    [
    [0xf7fbff, 0xf5f8ff, 0xf1f6ff, 0xf0f5ff, 0xf0f5ff, 0xedf4ff, 0xecf1ff],
    [0xf5f8ff, 0xf1f6ff, 0xeff5ff, 0xf0f5ff, 0xf1f6ff, 0xf3f6ff, 0xf0f3ff],
    [0xf1f6ff, 0xedf4ff, 0xecf3fe, 0xecf3fe, 0xf2f5ff, 0xf4f5ff, 0xf2f2ff],
    [0xecf3fe, 0xe9f0fe, 0xe7f0ff, 0xeaf0fe, 0xeff1ff, 0xf1f1fe, 0xf0edfe],
    [0xe8f1fe, 0xe6effe, 0xe7edff, 0xe9ecff, 0xececfe, 0xeeeaff, 0xeee8ff],
    ],
    [
    [0x06091d, 0x080c24, 0x0a1031, 0x0d1643, 0x101b53, 0x121f5c, 0x151c57],
    [0x080b23, 0x090f2d, 0x0b143b, 0x101c54, 0x16266c, 0x192875, 0x1b236a],
    [0x090d29, 0x0b1033, 0x0d1643, 0x121f5a, 0x192671, 0x1d2979, 0x1e256e],
    [0x091030, 0x0a1238, 0x0d1644, 0x131a52, 0x1a1f61, 0x1e2066, 0x221e61],
    [0x0a1236, 0x0c143d, 0x101443, 0x161648, 0x1c1850, 0x201853, 0x251753],
    ],
];
const PAPER: [Net; 2] = [
    [
    [0xfdf1dc, 0xfcf2dc, 0xfcf2dc, 0xfcf1de, 0xfdf2df, 0xfdf2df, 0xfdf2df],
    [0xfbead2, 0xfcebd4, 0xfbedd6, 0xfdf1dc, 0xfdf2df, 0xfdf2df, 0xfff2dd],
    [0xfbe4c9, 0xfae5cc, 0xfce9d1, 0xfdeed9, 0xfef4e0, 0xfef6e1, 0xfff2dd],
    [0xf9d7b9, 0xf8d8bc, 0xf9dcc2, 0xfbe3ca, 0xfce9d2, 0xfdebd5, 0xfce7ce],
    [0xf8c9aa, 0xf7cbac, 0xf7cdad, 0xf8d1b3, 0xf9d4b8, 0xf9d5b8, 0xf9d2b6],
    ],
    [
    [0x1b0e09, 0x1c0f0b, 0x1f100a, 0x27130b, 0x2d170c, 0x2f180b, 0x2b160b],
    [0x2f160c, 0x32180c, 0x3c1c0e, 0x4f2613, 0x612f16, 0x663216, 0x592b13],
    [0x401e0e, 0x44200f, 0x542712, 0x6e3516, 0x89421b, 0x8f461d, 0x7c3c19],
    [0x5c2911, 0x602c13, 0x693014, 0x793918, 0x8a421a, 0x8e441c, 0x813e1a],
    [0x783616, 0x773615, 0x7b3818, 0x7f3a17, 0x843d18, 0x853e19, 0x823c18],
    ],
];

/// A soft ground from a net of colours. A little noise keeps it from showing steps.
fn soft(net: &Net) -> impl Fn(f32, f32) -> Px + Sync + '_ {
    move |x, y| {
        let (u, v) = ((x / W * 6.0).clamp(0.0, 5.999), (y / H * 4.0).clamp(0.0, 3.999));
        let (i, j) = (u as usize, v as usize);
        let (fu, fv) = (u - i as f32, v - j as f32);
        // Cubic through the net, so the net itself does not show.
        let cubic = |p: [f32; 4], t: f32| {
            p[1] + 0.5
                * t
                * (p[2] - p[0]
                    + t * (2.0 * p[0] - 5.0 * p[1] + 4.0 * p[2] - p[3]
                        + t * (3.0 * (p[1] - p[2]) + p[3] - p[0])))
        };
        let near = |i: usize, k: usize, max: usize| (i + k).saturating_sub(1).min(max);
        let grain = (hash((x * 2.0) as i32, (y * 2.0) as i32, 3) - 0.5) / 160.0;
        solid(std::array::from_fn(|k| {
            let row: [f32; 4] = std::array::from_fn(|b| {
                let line = &net[near(j, b, 4)];
                cubic(std::array::from_fn(|a| hex(line[near(i, a, 6)])[k]), fu)
            });
            cubic(row, fv) + grain
        }))
    }
}

pub(crate) fn paint(area: [f32; 2], scale: f32, at: impl Fn(f32, f32) -> Px + Sync) -> Canvas {
    let mut canvas = Canvas::new(area[0], area[1], scale);
    let width = canvas.width;
    canvas.bands(|band| {
        for (i, px) in band.rows.iter_mut().enumerate() {
            let (x, y) = (i % width, band.top + i / width);
            let p = at((x as f32 + 0.5) / scale, (y as f32 + 0.5) / scale);
            let c = |v: f32| (v.clamp(0., 1.) * p.a * 255. + 0.5) as u8;
            *px = [c(p.c[0]), c(p.c[1]), c(p.c[2]), (p.a * 255. + 0.5) as u8];
        }
    });
    canvas
}

fn times(area: [f32; 2], scale: f32, at: impl Fn(f32, f32) -> f32 + Sync) -> Option<When> {
    let c = paint(area, scale, |x, y| solid([at(x, y); 3]));
    Some(When {
        width: c.width,
        height: c.height,
        values: c.pixels.iter().map(|p| p[0]).collect(),
    })
}

/// Which picture is which. The scene has the first ones, the ground is 0.
pub(crate) mod slot {
    pub const WRAP: usize = 6;
    pub const MOLD: usize = 13;
    pub const BODY: usize = 14;
    pub const TIP: usize = 15;
    pub const HAT: usize = 16;
    pub const SNOW: usize = 17;
    pub const COUNT: usize = 18;
}

/// How wide the Christmas hills are painted, and how far left they start.
pub(crate) const HILLS: [f32; 4] = [-50.0, 0.0, 860.0, 500.0];
pub(crate) const BOAT: [f32; 4] = [232.0, 374.0, 120.0, 70.0];
pub(crate) const BOW: [f32; 4] = [388.0, 84.0, 320.0, 260.0];
/// The square a mark is drawn in; its hat uses the same one.
pub(crate) const MARK: [f32; 4] = [328.0, -1.0, 440.0, 440.0];

/// What to paint for a look, in the order it is needed.
pub(crate) fn list(look: Look) -> &'static [usize] {
    match look {
        Look::Glass => &[0],
        Look::Paper => &[0, 13, 14, 15],
        Look::Porcelain => &[0, 13, 2, 1, 14, 15],
        Look::Ink => &[0, 13, 1, 2, 3, 4, 5, 14, 15],
        Look::Cinder => &[0, 13, 1, 2, 3, 14, 15],
        // The coat is what shows first.
        Look::Tet => &[0, 13, 1, 14, 15],
        // The present is what shows first.
        Look::Christmas => &[6, 7, 8, 9, 10, 11, 12, 0, 13, 3, 2, 1, 14, 15, 16, 17],
    }
}

/// Paints one picture of a look. Slow: run it on a thread of its own.
pub(crate) fn one(slot: usize, look: Look, dark: bool, scale: f32, mark: &Mark) -> Picture {
    let fib: &Fibre = fibres();
    let full = [W, H];
    let d = dark as usize;
    let plain = |image: Canvas| Picture { image, when: None };
    let side = (MARK[2] * scale).round();
    let here = &*mark.on(look);
    match (slot, look) {
        (slot::MOLD | slot::BODY | slot::TIP, _) => {
            let part = [MarkPart::Mold, MarkPart::Body, MarkPart::Tip][slot - slot::MOLD];
            let image = match &mark.paint {
                Some(paint) => paint(look, dark, part, side as usize),
                None => picture(here, look, dark, part, side as usize, fib),
            };
            let when = match part {
                // Knitting grows by whole stitches.
                MarkPart::Body if look == Look::Christmas => times([256.0; 2], 0.75, |x, y| {
                    let ([a, b], late) = here.stitch(x, y);
                    reached(&here.flow, a, b) + late
                }),
                MarkPart::Body => times([256.0; 2], 0.75, |x, y| reached(&here.flow, x, y)),
                MarkPart::Tip if look == Look::Ink => times([256.0; 2], 0.75, |x, y| {
                    // Not a true circle: the paper drinks unevenly.
                    let n = crate::draw::material::fbm(x * 0.05, y * 0.05, 31) - 0.5;
                    (((x - 189.0) / 1.1).hypot(y - 66.0) + n * 34.0) / 118.0
                }),
                _ => None,
            };
            Picture { image, when }
        }
        (slot::HAT | slot::SNOW, _) => {
            let at = christmas::hat();
            let k = 256.0 / MARK[2];
            let hat = slot == slot::HAT;
            // Both are one drawing; each picture shows its own side of it.
            plain(paint([MARK[2]; 2], scale, |x, y| {
                if (x * k < 126.0) == hat {
                    at(x * k, y * k, k / scale)
                } else {
                    clear()
                }
            }))
        }
        (0, Look::Glass) => plain(paint(full, scale, soft(&GLASS[d]))),
        (0, Look::Paper) => plain(paint(full, scale, soft(&PAPER[d]))),
        (0 | 1, Look::Porcelain) => plain(paint(full, scale, porcelain::ground(dark, slot == 1))),
        (_, Look::Porcelain) => {
            let pond = porcelain::Pond::new();
            Picture {
                image: paint(full, scale, |x, y| pond.at(x, y, dark).0),
                when: times(full, 1.0, |x, y| pond.at(x, y, false).1),
            }
        }
        (0, Look::Ink) => plain(paint(full, scale, ink::ground(dark, fib))),
        (1..=4, Look::Ink) => Picture {
            image: paint(full, scale, ink::mount(slot - 1, dark, fib)),
            when: times(full, 0.5, ink::mount_when(slot - 1, fib)),
        },
        (5, Look::Ink) => plain(paint([BOAT[2], BOAT[3]], scale, ink::boat(dark))),
        (0..=3, Look::Christmas) => {
            let at = christmas::night(slot, if dark { 2 } else { 0 });
            plain(paint([HILLS[2], HILLS[3]], scale, |x, y| at(x + HILLS[0], y)))
        }
        (6..=9, Look::Christmas) => plain(paint(full, scale, christmas::wrap(slot - 6, mark))),
        (10 | 11, Look::Christmas) => plain(paint(full, scale, christmas::band(slot == 11))),
        (12, Look::Christmas) => plain(paint([BOW[2], BOW[3]], scale, christmas::bow())),
        (0, Look::Tet) => plain(paint(full, scale, tet::coat(dark))),
        (1, Look::Tet) => Picture { image: tet::picture(dark, scale), when: times(full, 0.5, tet::when) },
        (0, Look::Cinder) => plain(paint(full, scale, hearth::ground(dark))),
        (1, Look::Cinder) => plain(hearth::hearth(dark, false, scale)),
        (2, Look::Cinder) => Picture { image: hearth::hearth(dark, true, scale), when: times(full, 0.5, hearth::when) },
        (3, Look::Cinder) => plain(paint(full, scale, hearth::banked(dark))),
        _ => plain(Canvas::new(1.0, 1.0, 1.0)),
    }
}

/// The grain of washi as a tile that repeats.
pub(crate) fn washi() -> &'static [u8] {
    static TILE: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    TILE.get_or_init(|| {
        let fib = fibres();
        let n = super::fold::TILE;
        (0..n * n)
            .map(|i| {
                let (x, y) = ((i % n) as f32, (i / n) as f32);
                let f = fib.at(x, y);
                let slope = f - fib.at(x + 2., y + 2.);
                let v = 0.44 + f * 0.30 + slope * 0.25 + (hash(x as i32, y as i32, 4) - 0.5) * 0.12;
                (v.clamp(0., 1.) * 255.) as u8
            })
            .collect()
    })
}

