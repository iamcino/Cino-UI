//! Cut crystal in the round, after Bohemian glass: small solids that ride along the
//! ribbon. Every facet bends the light a little differently for red, green and blue.

use super::raster::{triangle, Band};
use super::ribbon::path;
use super::{over, smooth};
use crate::material::{sm, V};
use std::f32::consts::TAU;
use std::sync::OnceLock;

struct Solid {
    points: Vec<V>,
    faces: &'static [[usize; 3]],
    /// Where on the ribbon, and how far below its middle.
    along: f32,
    below: f32,
    size: f32,
    alpha: f32,
    axis: V,
    turn: f32,
    speed: f32,
}
const FOUR: [[usize; 3]; 4] = [[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]];
const EIGHT: [[usize; 3]; 8] = [
    [0, 2, 3],
    [0, 3, 4],
    [0, 4, 5],
    [0, 5, 2],
    [1, 3, 2],
    [1, 4, 3],
    [1, 5, 4],
    [1, 2, 5],
];
struct Dice(u64);
impl Dice {
    fn next(&mut self) -> f32 {
        self.0 = self.0 * 16807 % 2147483647;
        (self.0 as f64 / 2147483647.) as f32
    }
    fn within(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}
/// A spike of four faces, or a drop of eight.
fn cut(d: &mut Dice) -> (Vec<V>, &'static [[usize; 3]]) {
    if d.next() < 0.5 {
        let mut v = vec![
            [0., -1.25, 0.],
            [-0.85, 0.55, d.within(0.2, 0.7)],
            [0.9, d.within(0.2, 0.7), 0.35],
            [d.within(-0.2, 0.3), 0.35, -0.9],
        ];
        for x in v.iter_mut().flatten() {
            *x *= d.within(0.75, 1.25);
        }
        return (v, &FOUR);
    }
    let l = d.within(1.1, 1.7);
    let w = d.within(0.38, 0.62);
    let v = vec![
        [0., -l, 0.],
        [0., l * d.within(0.5, 0.8), 0.],
        [w, 0., w],
        [-w, d.within(-0.2, 0.2), w],
        [-w, 0., -w],
        [w, d.within(-0.2, 0.2), -w],
    ];
    (v, &EIGHT)
}
fn solids() -> &'static [Solid] {
    static ALL: OnceLock<Vec<Solid>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut d = Dice(11);
        let mut all = Vec::new();
        let mut put = |d: &mut Dice, along: f32, below: f32, size: f32, alpha: f32| {
            let (points, faces) = cut(d);
            all.push(Solid {
                points,
                faces,
                along,
                below,
                size,
                alpha,
                axis: [d.within(-1., 1.), d.within(-1., 1.), d.within(-1., 1.)],
                turn: d.within(0., 6.3),
                speed: d.within(1.2, 2.6) * if d.next() < 0.5 { -1. } else { 1. },
            });
            // The number that once was a delay: the next solids depend on it.
            d.next();
        };
        for (s, o, z) in [
            (0.13, -96., 30.),
            (0.20, 104., 21.),
            (0.30, -92., 40.),
            (0.335, -130., 15.),
            (0.40, 96., 34.),
            (0.46, 128., 14.),
            (0.55, -84., 28.),
            (0.60, 78., 19.),
            (0.68, -70., 20.),
            (0.76, -58., 13.),
            (0.84, -52., 16.),
        ] {
            put(&mut d, s, o, z, 1.);
        }
        for _ in 0..26 {
            let s = d.within(0.08, 0.9);
            let side = if d.next() < 0.5 { -1. } else { 1. };
            let o = side * d.within(60., 135.);
            let (z, a) = (d.within(1.8, 5.), d.within(0.5, 0.95));
            put(&mut d, s, o, z, a);
        }
        all
    })
}

/// Where the glass is in its story, as for the ribbon.
pub use super::ribbon::Pose;

/// x, y, distance to each side (3), the same but far away for a side that is not on
/// the outline (3), normal (3), at the back, alpha, flash, place inside the solid (2).
pub(crate) type Corner = [f32; 16];

fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(v: V) -> V {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    v.map(|c| c / l)
}
/// Every facet in this pose, back to front.
pub(crate) fn mesh(pose: &Pose) -> Vec<Corner> {
    let u = pose.flow;
    let mut out = Vec::new();
    for k in solids() {
        let go = if u <= 1. { smooth((u * 1.12 - k.along - 0.02) / 0.22) } else { 1. };
        let bye = if u > 1. { smooth((u - 1.) * 1.25 - k.along * 0.8) } else { 0. };
        let alpha = k.alpha * (go * 2.5).min(1.) * (1. - bye);
        if alpha < 0.01 {
            continue;
        }
        let [x, y] = path(k.along - 0.10 * (1. - go));
        let y = y + k.below * go + bye * 60.;
        let flash = if pose.ring > 0. {
            let d = (x - 650.).hypot(y - 130.);
            (-((d - pose.ring * 620.) / 90.).powi(2)).exp()
        } else {
            0.
        };
        let an = k.turn + k.speed * (go * 1.5 + bye * 1.5 + u * 0.8);
        let [a, b, c] = unit(k.axis);
        let (s, co) = an.sin_cos();
        let e = 1. - co;
        let turn = |p: &V| -> V {
            [
                p[0] * (co + a * a * e) + p[1] * (a * b * e - c * s) + p[2] * (a * c * e + b * s),
                p[0] * (b * a * e + c * s) + p[1] * (co + b * b * e) + p[2] * (b * c * e - a * s),
                p[0] * (c * a * e - b * s) + p[1] * (c * b * e + a * s) + p[2] * (co + c * c * e),
            ]
        };
        let v: Vec<V> = k.points.iter().map(turn).collect();
        let mid = [0, 1, 2].map(|i| v.iter().map(|p| p[i]).sum::<f32>() / v.len() as f32);
        let faces: Vec<([usize; 3], V, bool)> = k
            .faces
            .iter()
            .map(|t| {
                let [p, r, s] = t.map(|i| v[i]);
                let sub = |a: V, b: V| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
                let mut n = unit(cross(sub(r, p), sub(s, p)));
                let out: f32 = (0..3)
                    .map(|i| n[i] * ((p[i] + r[i] + s[i]) / 3. - mid[i]))
                    .sum();
                if out < 0. {
                    n = n.map(|c| -c);
                }
                (*t, n, n[2] > 0.)
            })
            .collect();
        for front in [false, true] {
            for (t, n, _) in faces.iter().filter(|f| f.2 == front) {
                let p = t.map(|i| (x + v[i][0] * k.size, y + v[i][1] * k.size));
                let area = ((p[1].0 - p[0].0) * (p[2].1 - p[0].1)
                    - (p[2].0 - p[0].0) * (p[1].1 - p[0].1))
                    .abs();
                if area < 0.5 {
                    continue;
                }
                let n = if front { *n } else { n.map(|c| -c) };
                for i in 0..3 {
                    let mut c = [0.; 16];
                    (c[0], c[1]) = p[i];
                    for j in 0..3 {
                        let (q, r) = (t[(j + 1) % 3], t[(j + 2) % 3]);
                        // A side is on the outline when the face behind it looks the other way.
                        let rim = faces
                            .iter()
                            .find(|w| w.0 != *t && w.0.contains(&q) && w.0.contains(&r))
                            .is_none_or(|w| w.2 != front);
                        let (q, r) = (p[(j + 1) % 3], p[(j + 2) % 3]);
                        let reach = area / (q.0 - r.0).hypot(q.1 - r.1).max(1e-3);
                        c[2 + j] = if i == j { reach } else { 0. };
                        c[5 + j] = if rim { c[2 + j] } else { 999. };
                    }
                    c[8..11].copy_from_slice(&n);
                    c[11] = if front { 0. } else { 1. };
                    c[12] = alpha;
                    c[13] = flash;
                    c[14] = v[t[i]][0];
                    c[15] = v[t[i]][1];
                    out.push(c);
                }
            }
        }
    }
    out
}

/// Bright strips of a lit room, by angle: `(0.5 + 0.5 sin)^7` and `^14`.
struct Room([f32; 1024], [f32; 1024]);
fn room() -> &'static Room {
    static R: OnceLock<Room> = OnceLock::new();
    R.get_or_init(|| {
        let at = |i: usize| 0.5 + 0.5 * (i as f32 / 1024. * TAU).sin();
        Room(
            std::array::from_fn(|i| at(i).powi(7) * 0.95),
            std::array::from_fn(|i| at(i).powi(14) * 0.7),
        )
    })
}
impl Room {
    fn look(&self, d: V, k: f32, lamp: f32) -> f32 {
        let at = |t: &[f32; 1024], x: f32| t[(x * (1024. / TAU)) as i32 as usize & 1023];
        let s = d[0] * 0.82 + d[1] * 0.58 + k;
        // both angles are kept above zero, the table wraps
        at(&self.0, s * 7. + lamp * 1.7 + 8. * TAU)
            + at(&self.1, (d[1] * 0.8 - d[0] * 0.5 + k) * 11. - lamp * 1.1 + 2. + 8. * TAU)
            + 0.16 * (1. - d[1])
    }
}
fn hue(t: f32) -> V {
    [0., 2.1, 4.2].map(|p: f32| 0.5 + 0.5 * (p + t).cos())
}

/// Lays the facets over the rows of one band.
pub(crate) fn draw(band: &mut Band, corners: &[Corner], pose: &Pose) {
    let (room, lamp, dark) = (room(), pose.lamp, pose.dark);
    let body: V = if dark { [0.30, 0.50, 1.] } else { [0.17, 0.42, 0.90] };
    for t in corners.chunks_exact(3) {
        triangle(band, [&t[0], &t[1], &t[2]], |px, v| {
            let line = v[2].min(v[3]).min(v[4]);
            let cover = sm(0., 1.1, v[5].min(v[6]).min(v[7]));
            let (back, alpha, flash, own) = (v[11] > 0.5, v[12], v[13], (v[14], v[15]));
            let n = unit([v[8] + own.0 * 0.42, v[9] + own.1 * 0.42, v[10]]);
            // looking straight in: refraction (1 / 1.56) for the body, reflection for the skin
            let c0 = n[2];
            let k = 1. - 0.64 * 0.64 * (1. - c0 * c0);
            let g = 0.64 * c0 - k.max(0.).sqrt();
            let r = [n[0] * g, n[1] * g, -0.64 + n[2] * g];
            let r = [
                r[0] + (n[0] * 1.2 - r[0]) * 0.45,
                r[1] + (n[1] * 1.2 - r[1]) * 0.45,
                r[2],
            ];
            let split = 0.075 + 0.05 * own.0.hypot(own.1);
            let m = [2. * c0 * n[0], 2. * c0 * n[1], 2. * c0 * c0 - 1.];
            let edge = 1. - c0.abs();
            let skin = 0.10 + 0.75 * edge * edge * edge;
            let mut c = [
                room.look(r, -split, lamp) + room.look(m, -0.03, lamp) * skin,
                room.look(r, 0., lamp) + room.look(m, 0., lamp) * skin,
                room.look(r, split, lamp) + room.look(m, 0.03, lamp) * skin,
            ];
            let lit = (-line * line).exp();
            if lit > 0.004 {
                let q = hue((own.0 - own.1) * 2.6 + v[8] * 5. + lamp);
                for i in 0..3 {
                    c[i] += lit * (0.75 + q[i] * 0.55);
                }
            }
            let gain = (1. + flash * 1.6) * if back { 0.50 } else { 0.98 };
            let c = c.map(|v| v * gain);
            let ba = (if back { 0.10 } else { 0.13 } + 0.16 * edge * edge)
                * if dark { 0.75 } else { 1.25 };
            let grey = (c[0] + c[1] + c[2]) * 0.33;
            let a = (ba + grey * 0.62).clamp(0., 1.);
            let z = cover * alpha;
            let rgb = [0, 1, 2].map(|i| {
                let v = c[i] + (grey - c[i]) * 0.26;
                (body[i] * ba + v * 0.74).min(1.05).min(a + 0.35) * z
            });
            over(px, rgb, a * z);
        });
    }
}
