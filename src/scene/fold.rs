//! The ground as one sheet of paper: it lies flat with its creases marked, then
//! it draws together and stands up as mountains.

use super::raster::{triangle, Band};
use super::{mix, over, smooth};

/// x, y, distance to each side (3), place on the sheet (2), colour (3), how far
/// folded, and what each side is: 0 no crease, 1 a ridge, 2 a valley (3).
pub(crate) type Corner = [f32; 14];

struct Range {
    foot: f32,
    low: f32,
    /// Where each peak stands, how high, how wide.
    peaks: [[f32; 3]; 5],
}

const NONE: [f32; 3] = [0.0, 0.0, 1.0];
const RANGES: [Range; 3] = [
    Range {
        foot: 372.0,
        low: 26.0,
        peaks: [[570.0, 300.0, 132.0], [756.0, 214.0, 84.0], [392.0, 150.0, 84.0], [250.0, 70.0, 70.0], NONE],
    },
    Range {
        foot: 428.0,
        low: 20.0,
        peaks: [[684.0, 190.0, 96.0], [470.0, 136.0, 84.0], [300.0, 60.0, 70.0], [60.0, 46.0, 80.0], NONE],
    },
    Range {
        foot: 492.0,
        low: 24.0,
        peaks: [[772.0, 150.0, 92.0], [596.0, 84.0, 76.0], [392.0, 58.0, 76.0], [-20.0, 82.0, 110.0], [190.0, 34.0, 70.0]],
    },
];
/// Range, how much of its height, y when folded, shift of the columns.
const ROWS: [(usize, f32, f32, f32); 10] = [
    (0, 1.0, 356.0, 0.0),
    (0, 0.46, 374.0, 0.5),
    (0, 0.0, 398.0, 0.0),
    (1, 1.0, 412.0, 0.0),
    (1, 0.46, 430.0, 0.5),
    (1, 0.0, 454.0, 0.0),
    (2, 1.0, 476.0, 0.0),
    (2, 0.46, 494.0, 0.5),
    (2, 0.0, 518.0, 0.0),
    (2, -0.6, 566.0, 0.5),
];
const COLUMNS: usize = 17;
const LIGHT: [f32; 3] = [-0.52, -0.50, 0.69];

fn chance(i: usize, j: usize) -> f32 {
    let v = (i as f64 * 127.1 + j as f64 * 311.7).sin() * 43758.5453;
    (v - v.floor()) as f32
}

fn crest(range: &Range, x: f32) -> f32 {
    range.peaks.iter().fold(range.low, |h, [c, a, w]| {
        h.max(a * (1.0 - (x - c).abs() / (w * 1.75)).max(0.0) + range.low * 0.4)
    })
}

#[derive(Clone, Copy)]
struct Knot {
    /// On the flat sheet.
    sheet: [f32; 2],
    y: f32,
    z: f32,
    deep: f32,
    folded: f32,
    range: usize,
    height: f32,
}

/// The faces at `fold` 0..1, far ones first.
pub(crate) fn mesh(fold: f32, dark: bool) -> Vec<Corner> {
    let spring = |x: f32| {
        let x = x.clamp(0.0, 1.0) - 1.0;
        1.0 + 1.55 * x * x * x + 0.55 * x * x
    };
    let last = (ROWS.len() - 1) as f32;
    let grid: Vec<Vec<Knot>> = ROWS
        .iter()
        .enumerate()
        .map(|(j, &(range, height, y, shift))| {
            (0..=COLUMNS)
                .map(|i| {
                    let x = -60.0 + (i as f32 + shift) * 52.0 + (chance(i, j) - 0.5) * 20.0;
                    let flat = -30.0 + j as f32 * (600.0 / last) + (chance(i + 9, j) - 0.5) * 18.0;
                    let late = 0.56 * (1.0 - j as f32 / last) + 0.32 * (x / 760.0).clamp(0.0, 1.0);
                    let a = if fold <= 0.0 { 0.0 } else { spring((fold * 1.62 - late) / 0.62) };
                    let pleat = if height == 1.0 {
                        if i % 2 == 1 { 1.0 } else { 0.60 + 0.22 * chance(i, j + 40) }
                    } else {
                        (if i % 2 == 1 { 0.62 } else { 1.12 }) + 0.3 * chance(i, j + 7)
                    };
                    let z = if height < 0.0 { 0.0 } else { crest(&RANGES[range], x) * height * pleat };
                    let y = y + (chance(i + 3, j + 5) - 0.5) * 8.0;
                    Knot {
                        sheet: [x, flat],
                        y: flat + (y - flat) * a - z * a,
                        z: z * a,
                        deep: flat * (1.0 - a) + (j as f32 * 34.0 + 120.0) * a,
                        folded: a,
                        range,
                        height,
                    }
                })
                .collect()
        })
        .collect();
    let (hills, plain): ([[f32; 3]; 3], [f32; 3]) = if dark {
        ([[0.700, 0.315, 0.130], [0.455, 0.180, 0.075], [0.235, 0.090, 0.042]], [0.150, 0.078, 0.046])
    } else {
        ([[0.985, 0.812, 0.640], [0.955, 0.560, 0.365], [0.800, 0.285, 0.165]], [0.978, 0.925, 0.835])
    };
    let mut out = Vec::with_capacity(ROWS.len() * COLUMNS * 6);
    let mut face = |q: [Knot; 3], sides: [f32; 3]| {
        let from = |k: Knot| {
            [k.sheet[0] - q[0].sheet[0], k.deep - q[0].deep, k.z - q[0].z]
        };
        let (e, h) = (from(q[1]), from(q[2]));
        let n = [
            e[1] * h[2] - e[2] * h[1],
            e[2] * h[0] - e[0] * h[2],
            e[0] * h[1] - e[1] * h[0],
        ];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
        let n = n.map(|v| v / if n[2] < 0.0 { -len } else { len });
        let lit = n[0] * LIGHT[0] - n[1] * LIGHT[1] + n[2] * LIGHT[2];
        let p = q.map(|k| [k.sheet[0], k.y]);
        let area = ((p[1][0] - p[0][0]) * (p[2][1] - p[0][1])
            - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]))
            .abs();
        if area < 1.0 {
            return;
        }
        let k = smooth(q.iter().map(|k| k.folded).sum::<f32>() / 3.0 * 1.15);
        let hill = hills[q.iter().map(|k| k.range).max().unwrap_or(0)];
        let shade = (1.0 + (lit - LIGHT[2]) * k * 0.85).clamp(0.58, 1.10);
        for i in 0..3 {
            let (a, b) = (p[(i + 1) % 3], p[(i + 2) % 3]);
            let reach = area / (a[0] - b[0]).hypot(a[1] - b[1]).max(1e-3);
            // The foot of a hill lies in shade, a crest catches the light.
            let foot = match q[i].height {
                h if h <= 0.0 => 1.0 - k * 0.20,
                1.0 => 1.0 + k * 0.05,
                _ => 1.0,
            };
            let c = [0, 1, 2].map(|m| mix(plain[m], hill[m], k) * shade * foot);
            let mut v = [0.0; 14];
            v[..2].copy_from_slice(&p[i]);
            v[2 + i] = reach;
            v[5..7].copy_from_slice(&q[i].sheet);
            v[7..10].copy_from_slice(&c);
            v[10] = k;
            v[11..].copy_from_slice(&sides);
            out.push(v);
        }
    };
    for j in 0..ROWS.len() - 1 {
        let (a, c) = (&grid[j], &grid[j + 1]);
        let up = if ROWS[j].1 == 1.0 { 1.0 } else { 2.0 };
        let down = if ROWS[j + 1].1 == 0.0 || ROWS[j + 1].1 != 1.0 { 2.0 } else { 1.0 };
        for i in 0..COLUMNS {
            if ROWS[j].3 < ROWS[j + 1].3 {
                face([a[i], a[i + 1], c[i]], [2.0, 1.0, up]);
                face([a[i + 1], c[i], c[i + 1]], [down, 1.0, 1.0]);
            } else {
                face([a[i], c[i], c[i + 1]], [down, 1.0, 1.0]);
                face([a[i], a[i + 1], c[i + 1]], [1.0, 1.0, up]);
            }
        }
    }
    out
}

/// Side of the washi tile in its own pixels; it covers half as many logical ones.
pub(crate) const TILE: usize = 512;

pub(crate) fn draw(band: &mut Band, corners: &[Corner], washi: &[u8], dark: bool, alpha: f32) {
    let line = if dark { [1.0, 0.62, 0.34] } else { [0.62, 0.33, 0.20] };
    let ridge = if dark { [1.0, 0.78, 0.50] } else { [1.0, 0.95, 0.86] };
    for t in corners.chunks_exact(3) {
        triangle(band, [&t[0], &t[1], &t[2]], |px, v| {
            let at = |x: f32| (x * 2.0).floor() as i32 as usize & (TILE - 1);
            let grain = washi[at(v[6]) * TILE + at(v[5])] as f32 / 255.0 - 0.5;
            let mut c = [v[7], v[8], v[9]].map(|c| c * (1.0 + grain * 0.13));
            let near = v[2].min(v[3]).min(v[4]);
            let side = (0..3).find(|i| v[2 + i] <= near + 0.001).unwrap_or(0);
            let kind = v[11 + side];
            let ink = 1.0 - smooth((near - 0.25) / 0.9);
            if kind > 0.5 && ink > 0.0 {
                let folded = v[10];
                // No creases where the text stands.
                let quiet = smooth((v[1] + (v[0] - 350.0).max(0.0) * 1.5 - 275.0) / 95.0);
                let gap = ((v[5] + v[6]) / 11.0).rem_euclid(1.0) < 0.42;
                let drawn = if kind > 1.5 && gap { 0.0 } else { ink * (1.0 - folded) * 0.42 * quiet };
                for k in 0..3 {
                    c[k] = mix(c[k], line[k], drawn);
                    c[k] = if kind > 1.5 {
                        mix(c[k], c[k] * 0.72, ink * folded * 0.5)
                    } else {
                        mix(c[k], ridge[k], ink * folded * 0.55)
                    };
                }
            }
            over(px, c.map(|c| c.min(1.0) * alpha), alpha);
        });
    }
}
