//! Cut crystal in the round, after Bohemian glass: small solids on one stream, every facet
//! bends the light a little differently for red, green and blue.

use super::{over, smooth, Band};
use crate::material::{sm, V};
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// How far the lamp has gone round when the work is done.
pub const LAMP: f32 = 4.2;

struct Solid {
    points: Vec<V>,
    faces: &'static [[usize; 3]],
    at: (f32, f32),
    size: f32,
    blur: f32,
    alpha: f32,
    /// Where on the stream, 0 the lower left to 1 the upper right.
    along: f32,
    axis: V,
    turn: f32,
    speed: f32,
    late: f32,
    /// There from the start.
    early: bool,
    /// A flat spot of light with this hue, not a solid.
    disc: Option<f32>,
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
/// The stream: from the lower left, behind the mark, up to the upper right.
fn way(s: f32) -> (f32, f32) {
    (
        -90. + s * 900.,
        470. - s * 70. - s.powf(2.1) * 400. + (s * 7.).sin() * 22.,
    )
}
fn solids() -> &'static [Solid] {
    static ALL: OnceLock<Vec<Solid>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut d = Dice(11);
        let mut all = Vec::new();
        let mut put = |d: &mut Dice, s: f32, off: f32, size, blur, alpha, early, disc| {
            let (points, faces) = cut(d);
            let (x, y) = way(s);
            all.push(Solid {
                points,
                faces,
                at: (x, y + off),
                size,
                blur,
                alpha,
                along: s,
                axis: [d.within(-1., 1.), d.within(-1., 1.), d.within(-1., 1.)],
                turn: d.within(0., 6.3),
                speed: d.within(1.2, 2.6) * if d.next() < 0.5 { -1. } else { 1. },
                late: d.within(0., 0.32),
                early,
                disc,
            });
        };
        for (s, o, z, b, e) in [
            (0.90, 56., 46., 0., true),
            (0.79, 22., 32., 0., true),
            (0.80, -78., 24., 0.6, true),
            (0.985, 150., 34., 0., false),
            (0.655, 64., 27., 0., false),
            (0.40, -52., 19., 0., false),
            (0.53, 74., 24., 0., false),
            (0.24, -4., 24., 0., false),
            (0.335, 66., 20., 0., false),
            (0.70, -34., 30., 0., false),
            (0.61, 34., 40., 0., false),
            (0.50, -24., 25., 0., false),
            (0.44, 34., 33., 0., false),
            (0.36, -8., 22., 0.4, false),
            (0.30, 30., 27., 0., false),
            (0.93, 128., 18., 0., false),
            (0.75, 86., 20., 0.4, false),
            (0.56, 70., 18., 0., false),
        ] {
            put(&mut d, s, o, z, b, 1., e, None);
        }
        for _ in 0..54 {
            let s = d.within(0.12, 0.92);
            let o = (d.next() + d.next() + d.next() - 1.5) * 105.;
            let (z, a) = (d.within(2.5, 9.), d.within(0.6, 1.));
            let e = d.next() < 0.15 && s > 0.6;
            put(&mut d, s, o, z, 0., a, e, None);
        }
        for _ in 0..26 {
            let s = d.within(0.14, 0.98);
            let o = (d.next() + d.next() - 1.) * 120.;
            let (z, a) = (d.within(4., 17.), d.within(0.10, 0.32));
            let hue = d.next();
            put(&mut d, s, o, z, 0., a, false, Some(hue));
        }
        for (s, o, z, a) in [
            (0.2, 10., 120., 0.22),
            (0.38, 0., 150., 0.30),
            (0.55, 10., 160., 0.34),
            (0.72, 20., 170., 0.36),
            (0.9, 60., 150., 0.26),
        ] {
            let hue = d.next();
            put(&mut d, s, o, z, 1., a, false, Some(hue));
        }
        // three close to the eye, out of focus
        for (x, y, z, b, a, e) in [
            (772., 318., 96., 20., 0.50, false),
            (452., 474., 74., 17., 0.42, false),
            (640., -14., 50., 14., 0.34, true),
        ] {
            put(&mut d, 0.8, 0., z, b, a, e, None);
            if let Some(s) = all_last(&mut all) {
                s.at = (x, y);
            }
        }
        all.sort_by(|a, b| {
            (a.disc.is_none(), -a.blur)
                .partial_cmp(&(b.disc.is_none(), -b.blur))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        all
    })
}
fn all_last(all: &mut [Solid]) -> Option<&mut Solid> {
    all.last_mut()
}

/// How the light stands: `u` 0.16 waiting, 1 done, 2 gone.
#[derive(Clone, Copy)]
pub struct Light {
    pub u: f32,
    pub lamp: f32,
    pub dark: bool,
    /// The ring that runs out from (650, 130): its radius, or a negative number.
    pub ring: f32,
}
/// One facet, or one spot of light, ready to fill.
pub struct Facet {
    /// Edge functions: 1 at a corner, 0 on the side across from it.
    edge: [[f32; 3]; 3],
    reach: [f32; 3],
    rim: [bool; 3],
    normal: V,
    /// Place inside the solid, at the three corners.
    own: [(f32, f32); 3],
    centre: (f32, f32),
    size: f32,
    blur: f32,
    back: bool,
    alpha: f32,
    flash: f32,
    disc: Option<f32>,
    rows: (f32, f32),
    cols: (f32, f32),
}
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
/// Everything the stream shows in this light, back to front.
pub fn facets(l: Light) -> Vec<Facet> {
    let mut out = Vec::new();
    for k in solids() {
        let (mut x, mut y) = k.at;
        let mut alpha = k.alpha;
        let go = if l.u <= 1. {
            smooth(((l.u - 0.16) / 0.84 - k.late) / 0.68)
        } else {
            1.
        };
        let bye = if l.u > 1. {
            smooth((l.u - 1. - k.late * 0.6) / 0.75)
        } else {
            0.
        };
        let m;
        if k.early {
            m = smooth(l.u / 0.16);
            alpha *= m;
            x += (1. - m) * 60. + (1. - go) * 26.;
            y -= (1. - m) * 40. + (1. - go) * 22.;
        } else {
            m = go;
            alpha *= (m * 3.).min(1.);
            x -= (1. - m) * 430.;
            y += (1. - m) * (150. + k.along * 70.) - (m * 3.14).sin() * 34.;
        }
        x += bye * 420.;
        y -= bye * 260.;
        alpha *= 1. - bye;
        if alpha < 0.01 {
            continue;
        }
        let flash = if l.ring > 0. {
            let d = ((x - 650.).powi(2) + (y - 130.).powi(2)).sqrt();
            (-((d - l.ring) / 90.).powi(2)).exp()
        } else {
            0.
        };
        if k.disc.is_some() {
            out.push(Facet {
                edge: [[0.; 3]; 3],
                reach: [0.; 3],
                rim: [false; 3],
                normal: [0., 0., 1.],
                own: [(0., 0.); 3],
                centre: (x, y),
                size: k.size,
                blur: k.blur,
                back: false,
                alpha,
                flash,
                disc: k.disc,
                rows: (y - k.size, y + k.size),
                cols: (x - k.size, x + k.size),
            });
            continue;
        }
        let an = k.turn + k.speed * (if k.early { m * 0.5 } else { 0. } + go * 1.5 + bye * 1.5);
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
                let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1)
                    - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
                if area.abs() < 0.5 {
                    continue;
                }
                let next = |i: usize| ((i + 1) % 3, (i + 2) % 3);
                let edge = [0, 1, 2].map(|i| {
                    let (q, r) = (p[next(i).0], p[next(i).1]);
                    [
                        (q.1 - r.1) / area,
                        (r.0 - q.0) / area,
                        (q.0 * r.1 - r.0 * q.1) / area,
                    ]
                });
                let reach = [0, 1, 2].map(|i| {
                    let (q, r) = (p[next(i).0], p[next(i).1]);
                    area.abs() / ((q.0 - r.0).powi(2) + (q.1 - r.1).powi(2)).sqrt()
                });
                // an edge is on the outline when the face behind it looks the other way
                let rim = [0, 1, 2].map(|i| {
                    let (a, b) = (t[next(i).0], t[next(i).1]);
                    faces
                        .iter()
                        .find(|w| w.0 != *t && w.0.contains(&a) && w.0.contains(&b))
                        .is_none_or(|w| w.2 != front)
                });
                let lo = |f: &dyn Fn((f32, f32)) -> f32| p.iter().map(|q| f(*q)).fold(9e9, f32::min);
                let hi =
                    |f: &dyn Fn((f32, f32)) -> f32| p.iter().map(|q| f(*q)).fold(-9e9, f32::max);
                out.push(Facet {
                    edge,
                    reach,
                    rim,
                    normal: if front { *n } else { n.map(|c| -c) },
                    own: t.map(|i| (v[i][0], v[i][1])),
                    centre: (x, y),
                    size: k.size,
                    blur: k.blur,
                    back: !front,
                    alpha,
                    flash,
                    disc: None,
                    rows: (lo(&|q| q.1), hi(&|q| q.1)),
                    cols: (lo(&|q| q.0), hi(&|q| q.0)),
                });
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
pub fn fill(band: &mut Band, all: &[Facet], l: Light) {
    let room = room();
    for f in all {
        let Some((rows, cols)) = band.cover(f.cols, f.rows) else {
            continue;
        };
        for j in rows {
            let y = band.y(j);
            for i in cols.clone() {
                let x = band.x(i);
                if let Some(h) = f.disc {
                    let (u, v) = ((x - f.centre.0) / f.size, (y - f.centre.1) / f.size);
                    let r = (u * u + v * v).sqrt();
                    if r >= 1. {
                        continue;
                    }
                    let soft = f.blur > 0.5;
                    let k = if soft {
                        (-r * r * 3.2).exp() * (1. - sm(0.8, 1., r))
                    } else {
                        sm(1., 0.86, r) * (0.55 + 0.45 * sm(0.55, 0.95, r))
                    };
                    let z = k * f.alpha * (1. + f.flash);
                    let t = if soft { 0.30 } else { 0.42 };
                    let c = hue(h * 6.3 + u * 1.2).map(|c| (1. + (c - 1.) * t) * z);
                    over(band.at(i, j), c, z * if l.dark { 0.25 } else { 0.80 });
                    continue;
                }
                let w = f.edge.map(|e| e[0] * x + e[1] * y + e[2]);
                if w.iter().any(|v| *v < 0.) {
                    continue;
                }
                let h = [0, 1, 2].map(|i| w[i] * f.reach[i]);
                let out = [0, 1, 2]
                    .map(|i| if f.rim[i] { h[i] } else { 999. })
                    .into_iter()
                    .fold(999., f32::min);
                let line = h[0].min(h[1]).min(h[2]);
                let cov = sm(0., 1.1 + f.blur, out);
                let own = (0..3).fold((0., 0.), |a, i| {
                    (a.0 + w[i] * f.own[i].0, a.1 + w[i] * f.own[i].1)
                });
                let n = unit([
                    f.normal[0] + own.0 * 0.42,
                    f.normal[1] + own.1 * 0.42,
                    f.normal[2],
                ]);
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
                let split = 0.075 + 0.05 * (own.0 * own.0 + own.1 * own.1).sqrt();
                let m = [2. * c0 * n[0], 2. * c0 * n[1], 2. * c0 * c0 - 1.];
                let edge = 1. - c0.abs();
                let skin = 0.10 + 0.75 * edge * edge * edge;
                let mut c = [
                    room.look(r, -split, l.lamp) + room.look(m, -0.03, l.lamp) * skin,
                    room.look(r, 0., l.lamp) + room.look(m, 0., l.lamp) * skin,
                    room.look(r, split, l.lamp) + room.look(m, 0.03, l.lamp) * skin,
                ];
                let lit = (-line * line / (1. + f.blur * f.blur * 0.4)).exp()
                    * (1. - (f.blur * 0.09).min(0.85));
                if lit > 0.004 {
                    let q = hue((own.0 - own.1) * 2.6 + f.normal[0] * 5. + l.lamp);
                    for i in 0..3 {
                        c[i] += lit * (0.75 + q[i] * 0.55);
                    }
                }
                let gain = (1. + f.flash * 1.6) * if f.back { 0.50 } else { 0.98 };
                let c = c.map(|v| v * gain);
                let body: V = if l.dark {
                    [0.30, 0.50, 1.]
                } else {
                    [0.17, 0.42, 0.90]
                };
                let ba = (if f.back { 0.10 } else { 0.13 } + 0.16 * edge * edge)
                    * if l.dark { 0.75 } else { 1.25 };
                let grey = (c[0] + c[1] + c[2]) * 0.33;
                let a = (ba + grey * 0.62).clamp(0., 1.);
                let z = cov * f.alpha;
                let rgb = [0, 1, 2].map(|i| {
                    let v = c[i] + (grey - c[i]) * 0.26;
                    (body[i] * ba + v * 0.74).min(1.05).min(a + 0.35) * z
                });
                over(band.at(i, j), rgb, a * z);
            }
        }
    }
}
