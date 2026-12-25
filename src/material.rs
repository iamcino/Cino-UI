//! The four materials: porcelain, glass, paper and ink, drawn per pixel.
//!
//! Behind the opt-in `materials` feature. Each surface is worked out from its
//! shape (a rounded box), a height, and how the material treats light from one
//! lamp at the upper left. Nothing is loaded from a file. A surface is computed
//! once for its size, scale and colours and then kept, so a window at rest costs
//! nothing; only a key that is changing is drawn again.
//!
//! `.slint` side: `Material` and the parts in `ui/material.slint`. Rust side:
//! one call, [`bind_materials!`](crate::bind_materials), after the window is made.
//!
//! The painter runs in the app's own profile. With `opt-level = "z"` add
//! `[profile.release.package.cino-ui] opt-level = 3` to the workspace root.

use crate::cinder;
use crate::lacquer;
use crate::scene::foot;
use crate::wool;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

/// Which material, in the order of `Material.kind` in Slint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Porcelain,
    Glass,
    Paper,
    Ink,
    /// A season: knitted wool and sleigh bells.
    Christmas,
    /// A season: lacquer that is polished down to gold leaf and eggshell, drum and zither.
    Tet,
    /// Coal banked under ash: dark and still until a hand or a task warms it.
    Cinder,
}
impl Kind {
    #[deprecated(note = "it is `Cinder` now")]
    #[allow(non_upper_case_globals)]
    pub const Ember: Self = Self::Cinder;
    /// `0` porcelain, `1` glass, `2` paper, `3` ink, `4` Christmas, `5` Tết, `6` Cinder; anything else is porcelain.
    pub fn from_index(i: i32) -> Self {
        match i {
            1 => Self::Glass,
            2 => Self::Paper,
            3 => Self::Ink,
            4 => Self::Christmas,
            5 => Self::Tet,
            6 => Self::Cinder,
            _ => Self::Porcelain,
        }
    }
}
/// What the surface is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    /// A key or button: raised, takes the accent when on.
    Key,
    /// A card or panel that holds content.
    Card,
    /// A sunk place: the tray under the keys, the row that is chosen.
    Well,
    /// The painting on the top card: waves under porcelain glaze, hills in ink wash.
    /// With no corner radius the waves fade at the foot. `on` shows it half made and
    /// `press` only its bare material: see [`Surface::stage`].
    Scene,
    /// Only the shadow around a floating panel, nothing inside it.
    Frame,
}
impl Part {
    fn from_index(i: i32) -> Self {
        match i {
            1 => Self::Card,
            2 => Self::Well,
            3 => Self::Scene,
            4 => Self::Frame,
            _ => Self::Key,
        }
    }
}
/// One surface. Lengths are logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub kind: Kind,
    pub part: Part,
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub dark: bool,
    /** Colour of a key that is on. */
    pub accent: [u8; 3],
    /** 0 off to 1 on: how far the colour has spread from `touch`. */
    pub on: f32,
    /** 0 up to 1 pushed in. */
    pub press: f32,
    /** Light inside glass, wetness of ink, 0 to 1. */
    pub glow: f32,
    /** Where the finger landed. */
    pub touch: (f32, f32),
    /** Differs between neighbours, so no two keys share their grain. */
    pub seed: u32,
}
impl Surface {
    /// How much of a scene is there: 2 all of it, 1 half of it, 0 the bare material.
    pub(crate) fn stage(&self) -> usize {
        if self.press > 0.5 {
            0
        } else {
            1 + usize::from(self.on <= 0.5)
        }
    }
    /// The middle of a surface at rest, where neither its edge nor a shadow reaches and the
    /// material has no grain: glaze and glass are one even colour there.
    fn even(&self, s: f32, w: u32, h: u32) -> Option<Even> {
        if self.on > 0. || self.glow > 0. {
            return None;
        }
        let thin = self.width.min(self.height);
        let edge = match (self.kind, self.part) {
            (Kind::Porcelain, Part::Key) => (thin * 0.36).max(6.) + 2.,
            (Kind::Porcelain | Kind::Glass, _) => 10.5,
            (_, Part::Frame) if !matches!(self.kind, Kind::Christmas | Kind::Tet) => 2.,
            _ => return None,
        };
        let m = ((edge.max(self.radius) + PAD + 1.) * s).ceil() as u32;
        Some((m, m, w.checked_sub(m)?, h.checked_sub(m)?))
    }
    fn fill(&self) -> V {
        self.accent.map(|v| v as f32 / 255.)
    }
}
/// The picture is larger than the surface by this much on every side, for the shadow.
pub const PAD: f32 = 24.;
/// Grain is sized for a 200% screen and keeps its size on others.
const GRAIN: f32 = 2.;
pub(crate) type V = [f32; 3];

pub(crate) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub(crate) fn m3(a: V, b: V, t: f32) -> V {
    [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
}
pub(crate) fn sm(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub(crate) fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x27d4eb2d)
        ^ (y as u32).wrapping_mul(0x165667b1)
        ^ s.wrapping_mul(0x9e3779b9);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2ae35);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}
/// `f32::floor` is a call into a library on plain x86-64, and this runs for every pixel.
pub(crate) fn floor(x: f32) -> i32 {
    let i = x as i32;
    i - i32::from(x < i as f32)
}
pub(crate) fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (i, j) = (floor(x), floor(y));
    let f = |t: f32| t * t * (3. - 2. * t);
    let (u, v) = (f(x - i as f32), f(y - j as f32));
    mix(
        mix(hash(i, j, s), hash(i + 1, j, s), u),
        mix(hash(i, j + 1, s), hash(i + 1, j + 1, s), u),
        v,
    )
}
pub(crate) fn fbm(x: f32, y: f32, s: u32) -> f32 {
    let mut a = 0.;
    let mut k = 0.5;
    let mut f = 1.;
    for o in 0..4 {
        a += k * noise(x * f, y * f, s + o);
        k *= 0.5;
        f *= 2.03;
    }
    a / 0.9375
}
/// distance to a rounded box, negative inside
pub(crate) fn sd(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let qx = (x - w / 2.).abs() - w / 2. + r;
    let qy = (y - h / 2.).abs() - h / 2. + r;
    (qx.max(0.).powi(2) + qy.max(0.).powi(2)).sqrt() + qx.max(qy).min(0.) - r
}
/// soft shadow of the box, by the distance alone
fn shade(d: f32, blur: f32) -> f32 {
    1. - sm(-blur, blur, d)
}
/// Long fibres of bast paper: thin curved hairs on a wrapping tile.
pub(crate) struct Fibre(Vec<f32>);
const T: usize = 512;
impl Fibre {
    fn new(n: usize) -> Self {
        let mut v = vec![0f32; T * T];
        for k in 0..n {
            let h = |i| hash(k as i32, i, 77);
            let (mut x, mut y, mut a) = (
                h(1) * T as f32,
                h(2) * T as f32,
                h(3) * std::f32::consts::TAU,
            );
            let c = (h(4) - 0.5) * 0.05;
            let d = 0.25 + 0.75 * h(5) * h(5);
            let len = 50 + (h(6) * 130.) as i32;
            for i in 0..len {
                let e = d * (i.min(len - i) as f32 / 14.).min(1.);
                for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (fx, fy) = (x - x.floor(), y - y.floor());
                    let k =
                        (if ox == 0 { 1. - fx } else { fx }) * (if oy == 0 { 1. - fy } else { fy });
                    let p = &mut v[((y as i32 + oy).rem_euclid(T as i32) as usize) * T
                        + (x as i32 + ox).rem_euclid(T as i32) as usize];
                    *p = (*p + e * k * 0.8).min(1.);
                }
                x += a.cos();
                y += a.sin();
                a += c + (hash(k as i32, i, 9) - 0.5) * 0.12;
            }
        }
        Fibre(v)
    }
    pub fn at(&self, x: f32, y: f32) -> f32 {
        self.0[(y as i32).rem_euclid(T as i32) as usize * T
            + (x as i32).rem_euclid(T as i32) as usize]
    }
}
const L: V = [-0.46, -0.66, 0.594];
pub(crate) struct Px {
    pub c: V,
    pub a: f32,
}
impl Px {
    pub(crate) fn clear() -> Self {
        Px { c: [0.; 3], a: 0. }
    }
}
impl Px {
    pub fn over(&mut self, c: V, a: f32) {
        let a = a.clamp(0., 1.);
        let o = a + self.a * (1. - a);
        if o > 0. {
            for (to, from) in self.c.iter_mut().zip(c) {
                *to = (from * a + *to * self.a * (1. - a)) / o;
            }
        }
        self.a = o;
    }
}
/// What a polished surface mirrors: a window behind a thin curtain, and a pale room above it.
/// The edges are soft on purpose: on a 40 px key a sharp pane with bars reads as a scratch.
fn mirror(n: V) -> (f32, f32) {
    let r = [2. * n[2] * n[0], 2. * n[2] * n[1], 2. * n[2] * n[2] - 1.];
    let (u, v) = (r[0] * 0.80 - r[1] * 0.60, r[0] * 0.60 + r[1] * 0.80); // v runs away from the window
    let win = sm(-1.05, -0.84, v) * (1. - sm(-0.74, -0.42, v)) * (1. - sm(0.22, 0.66, u.abs()));
    (win, sm(0.35, -0.9, r[1]))
}
/// How strongly heavy crystal bends red, green and blue.
const GLASS: V = [1.46, 1.55, 1.68];
/// Light laid over a pixel: white where the three colours meet, coloured where they part.
fn spectrum(p: &mut Px, light: V, a: f32) {
    let most = light.iter().fold(0f32, |m, &v| m.max(v));
    if most > 0.004 && a > 0. {
        p.over(light.map(|v| mix(v / most, 1., 0.22)), a * most);
    }
}
/// One pixel of a surface; `sx`, `sy` count logical pixels from the corner of the picture.
fn surface_at(q: &Surface, fib: &Fibre, s: f32, sx: f32, sy: f32) -> Px {
    if q.kind == Kind::Christmas {
        return wool::surface_at(q, s, sx, sy);
    }
    if q.kind == Kind::Tet {
        return lacquer::surface_at(q, s, sx, sy);
    }
    let ox = (q.seed as f32 * 37.) % 300.;
    let on = q.on;
    let dark = q.dark;
    let small = q.height < 40.;
    let fill = q.fill();
    let (x, y) = (sx - PAD, sy - PAD);
    let mut p = Px::clear();
    let f = |x: f32, y: f32| sd(x, y, q.width, q.height, q.radius);
    let d = f(x, y);
    if d > PAD {
        return p;
    }
    let cov = |d: f32| (0.5 - d * s).clamp(0., 1.);
    let e = 0.5;
    let g = [
        (f(x + e, y) - f(x - e, y)) / (2. * e),
        (f(x, y + e) - f(x, y - e)) / (2. * e),
    ];
    let (tx, ty) = (x - q.touch.0, y - q.touch.1);
    let td = (tx * tx + ty * ty).sqrt();
    let reach = (q.width.max(q.height)) * 1.25;
    let (gx, gy) = (sx * GRAIN + ox, sy * GRAIN + ox * 0.7);
    match (q.kind, q.part) {
        // Drawn by `scene::foot`.
        (_, Part::Scene) => {}
        // ---- the shadow around a floating panel ------------------------------------------
        (_, Part::Frame) => {
            let out = 1. - cov(d);
            let c = [0.03, 0.04, 0.08];
            let (far, near) = if dark { (0.80, 0.60) } else { (0.42, 0.26) };
            p.over(c, out * shade(f(x, y - 5.), 17.) * far);
            p.over(c, out * shade(f(x, y - 1.), 3.) * near);
        }
        // ---- porcelain: a hard white body under a clear glaze -------------------------
        (Kind::Porcelain, Part::Key) | (Kind::Porcelain, Part::Card) => {
            let key = q.part == Part::Key;
            let b = if key {
                q.height.min(q.width) * 0.36
            } else {
                8.
            };
            let hh = if key { b * 0.62 } else { 3.0 };
            let dn = q.press * if small { 0.8 } else { 1.6 };
            let up = 1. - 0.5 * q.press;
            let sc: V = if dark {
                [0., 0., 0.]
            } else {
                [0.16, 0.23, 0.38]
            };
            let (o1, b1, a1) = if key {
                (4.5 * up, 6. * up + 2., 0.30)
            } else {
                (9., 14., 0.12)
            };
            // The glaze hides the shadow, and past the edge there is only the shadow.
            let (under, d) = (d, f(x, y - dn));
            if d > -1. {
                p.over(
                    sc,
                    shade(f(x - o1 * 0.35, y - o1) + 1., b1) * if dark { a1 * 2.2 } else { a1 },
                );
                p.over(
                    sc,
                    shade(f(x, y - 1.2), 1.6) * if dark { 0.7 } else { 0.28 },
                );
            }
            if d > 1. && under > 1. {
                return p;
            }
            let y = y - dn;
            let g = [
                (f(x + e, y) - f(x - e, y)) / (2. * e),
                (f(x, y + e) - f(x, y - e)) / (2. * e),
            ];
            let s = (-d / b).clamp(0.02, 1.);
            let slope = hh / b * (1. - s) / (1. - (1. - s) * (1. - s)).sqrt().max(0.12);
            let mut n = [g[0] * slope, g[1] * slope, 1.];
            let k = 1. / (n[0] * n[0] + n[1] * n[1] + 1.).sqrt();
            for c in &mut n {
                *c *= k;
            }
            // light wraps round because it travels inside the body
            let dl = ((n[0] * L[0] + n[1] * L[1] + n[2] * L[2]) + 0.55) / 1.55;
            let lit = ((dl - 0.42) / 0.335).clamp(0., 1.);
            let body = if dark {
                m3(
                    [0.060, 0.085, 0.165],
                    if key {
                        [0.215, 0.280, 0.440]
                    } else {
                        [0.098, 0.130, 0.235]
                    },
                    lit * lit,
                )
            } else {
                m3([0.70, 0.765, 0.86], [0.995, 0.996, 1.], lit.powf(0.75))
            };
            // the glaze runs off the rim (paler) and gathers at the foot (bluer)
            let foot = 1. - sm(0., if key { 2.2 } else { 1.8 }, -d);
            let rim = sm(1., 2.6, -d) * (1. - sm(2.6, 6., -d));
            let mut c = body;
            c = m3(
                c,
                if dark {
                    [0.03, 0.06, 0.13]
                } else {
                    [0.56, 0.68, 0.86]
                },
                foot * if key { 0.55 } else { 0.42 },
            );
            c = m3(c, [1.; 3], rim * if dark { 0.05 } else { 0.5 });
            if key && on > 0. {
                // colour under the glaze: stops short of the rim, soft edge, gathers in places
                let inn = if small { 2.0 } else { 3.0 };
                let wob = (fbm(gx * 0.05, gy * 0.05, 3) - 0.5) * 1.0;
                let edge = sm(inn - 0.6, inn + 1.1, -d + wob);
                let front = 1. - sm(reach * on - 6., reach * on + 1., td);
                let pool = 1. - sm(inn, inn + 5., -d);
                let gr = fbm(gx * 0.09, gy * 0.09, 5) - 0.5;
                let spots = sm(0.70, 0.80, noise(gx * 0.33, gy * 0.33, 8)) * 0.10;
                let mut t = fill.map(|v| v * (0.88 + 0.20 * lit));
                let dk = fill.map(|v| v * 0.55);
                t = m3(t, dk, (pool * 0.45 + gr * 0.22 + spots).clamp(0., 1.));
                if dark {
                    t = m3(t, [1.; 3], 0.04);
                }
                c = m3(c, t, edge * front);
            }
            // mirror image of the window, sharp, over everything
            let fr = 0.04 + 0.96 * (1. - n[2]).powi(5);
            let (win, room) = mirror(n);
            let a = cov(d);
            p.over(c, a);
            p.over(
                [1.; 3],
                a * (win
                    * if key {
                        if on > 0.5 {
                            0.62
                        } else if dark {
                            0.34
                        } else {
                            0.98
                        }
                    } else if dark {
                        0.16
                    } else {
                        0.9
                    }
                    + room * fr * if dark { 0.5 } else { 0.9 }),
            );
        }
        (Kind::Porcelain, Part::Well) => {
            let c = cov(d); // a sunk dish: glaze is deepest at the wall
            let wall = 1. - sm(0., 7., -d);
            let top = (-g[1] * 0.75 - g[0] * 0.5).clamp(-1., 1.);
            let base = if dark {
                [0.030, 0.046, 0.105]
            } else {
                [0.875, 0.912, 0.958]
            };
            let deep = if dark {
                [0.015, 0.025, 0.055]
            } else {
                [0.60, 0.70, 0.85]
            };
            p.over(m3(base, deep, wall * (0.45 + 0.45 * top)), c);
            let line = (1. - ((d + 0.9).abs() / 0.8)).clamp(0., 1.);
            p.over(
                fill.map(|v| v * 0.9),
                line * (0.30 + 0.25 * noise(gx * 0.05, gy * 0.05, 4)) * c,
            );
            p.over(
                [1.; 3],
                (1. - ((d - 0.4).abs() / 0.8)).clamp(0., 1.)
                    * (-top).max(0.)
                    * if dark { 0.18 } else { 0.95 },
            );
        }
        // ---- glass: no colour of its own, all of it is in the edge and the shadow ------
        (Kind::Glass, Part::Key | Part::Card) => {
            let card = q.part == Part::Card;
            let a = cov(d);
            let out = 1. - a;
            let up = 1. - 0.6 * q.press;
            let k = if small { 0.6 } else { 1. };
            // How wide the round shoulder is; the middle is flat and bends nothing.
            // A card is a thin pane, a key a thick piece of crystal.
            let thin = q.width.min(q.height);
            let b = f32::min(if card { 7. } else if small { 6. } else { 9. }, thin * 0.42);
            let li = -(g[0] * 0.57 + g[1] * 0.82); // 1 facing the lamp
            let away = (-li).max(0.);
            if out > 0. {
                p.over(
                    [0.03, 0.05, 0.14],
                    out * if card {
                        shade(f(x - 2., y - 8.), 14.) * if dark { 0.26 } else { 0.12 }
                    } else {
                        shade(f(x - 1.5 * k, y - 4. * up * k), 6. * k) * if dark { 0.36 } else { 0.25 }
                    },
                );
            }
            // The light that went through lands in its own shadow, in the colour of the
            // glass, and further out where the rim threw it apart into its colours.
            let cc = m3([1.; 3], m3(fill, [1.; 3], 0.25), on);
            if out > 0. && !card && thin > 16. {
                let pool = shade(
                    sd(x - q.width * 0.06, y - q.height * 0.80, q.width * 0.88, q.height * 0.26, q.height * 0.13),
                    9. * k,
                );
                // It thins out to both ends, so it has no corner of its own.
                let wide = (-((x / q.width - 0.55) / 0.36).powi(2)).exp();
                p.over(cc, out * pool * wide * mix(if dark { 0.12 } else { 0.50 }, 0.75, on));
            }
            if d > 0. {
                let reach = if card { 0.9 } else { k * mix(0.45, 1., up) };
                let ring = [3.4, 4.9, 6.6].map(|at| (-((d / reach - at) / 1.5).powi(2)).exp());
                spectrum(&mut p, ring, out * away.powi(3) * if card { 0.12 } else if small { 0.17 } else { 0.27 } * (1. - 0.3 * on));
            }
            if d > 1. {
                return p;
            }
            // The body: almost nothing, or coloured glass that is deeper where the way
            // through it is longer.
            p.over(
                if dark { [0.05, 0.07, 0.12] } else { [1.; 3] },
                a * if card { if dark { 0.10 } else { 0.30 } } else if dark { 0.22 } else { 0.30 },
            );
            let front = 1. - sm(reach * on - 10., reach * on + 2., td);
            if on > 0. {
                let v = y / q.height;
                let t = m3(fill.map(|c| c * 0.84), m3(fill, [1.; 3], 0.17), v);
                p.over(t, a * front * 0.90);
            }
            let glow = |p: &mut Px| {
                if q.glow > 0. {
                    p.over([1.; 3], a * q.glow * 0.62 * (-(td / (q.width * 0.42)).powi(2)).exp());
                }
            };
            // Behind the shoulder the glass is flat: no light to bend, nothing to work out.
            if d < -b - 1. {
                glow(&mut p);
                return p;
            }
            // Snell: how far each colour is bent on the shoulder, red least, blue most.
            let u = (-d / b).clamp(0., 1.);
            let slope = 1. - u;
            let tilt = slope.atan2((1. - slope * slope).max(1e-4).sqrt());
            let bent = GLASS.map(|n| (tilt - (tilt.sin() / n).asin()).tan());
            // Rays from the dark side of the room reach the eye through the steep part.
            p.over(
                if on > 0.5 {
                    fill.map(|c| c * 0.42)
                } else if dark {
                    [0., 0.02, 0.05]
                } else {
                    [0.13, 0.25, 0.42]
                },
                a * slope.powi(2)
                    * (1. - 0.7 * away)
                    * if card { 0.5 } else { 1. }
                    * if on > 0.5 { 0.60 } else if dark { 0.36 } else { 0.30 },
            );
            // The lamp is seen again opposite, gathered by the shoulder: each colour
            // where it is bent by the same angle, so they lie side by side.
            let lamp = |at: f32, wide: f32| bent.map(|t| (-((t - at) / wide).powi(2)).exp());
            let calm = if card { 0.42 } else if thin < 16. { 0.5 } else { 1. };
            spectrum(&mut p, lamp(0.26, 0.10), a * away.powf(1.3) * calm * 0.78);
            // Some light comes back from below on the near side, weaker and reversed.
            spectrum(&mut p, lamp(0.34, 0.14), a * li.max(0.).powi(2) * calm * 0.22);
            // Fresnel: at the very rim glass is a mirror.
            let bright = if card && dark { 0.62 } else { 1. };
            let line = sm(0., 0.5, -d) * (1. - sm(0.7, 1.5, -d));
            p.over(
                [1.; 3],
                a * line * bright * (0.20 + 0.80 * li.max(0.).powf(1.3) + 0.62 * away.powi(2)),
            );
            p.over([1.; 3], a * slope.powi(2) * li.max(0.).powi(2) * 0.30 * calm);
            // On a light ground a fine line holds the edge.
            if !dark {
                p.over([0.10, 0.18, 0.36], (1. - ((d + 0.1).abs() / 0.8)).clamp(0., 1.) * (0.22 - 0.16 * li.abs()));
            }
            glow(&mut p);
        }
        (Kind::Glass, Part::Well) => {
            let a = cov(d);
            let top = (-g[1] * 0.8 - g[0] * 0.4).max(0.);
            let low = (g[1] * 0.8 + g[0] * 0.4).max(0.);
            p.over(
                [0.04, 0.07, 0.18],
                a * (if dark { 0.30 } else { 0.09 }
                    + (1. - sm(0., 6., -d)) * top * if dark { 0.35 } else { 0.16 }),
            );
            // A groove is a lens the other way round: its lower wall catches the lamp.
            let wall = [1.6, 2.5, 3.6].map(|at| (-((-d - at) / 1.1).powi(2)).exp());
            spectrum(&mut p, wall, a * low.powi(2) * 0.26);
            p.over(
                [1.; 3],
                (1. - ((d + 0.4).abs() / 0.8)).clamp(0., 1.) * low * if dark { 0.35 } else { 0.9 },
            );
        }
        // ---- paper: every fibre scatters, so there is no mirror image at all ------------
        (Kind::Paper | Kind::Christmas | Kind::Tet | Kind::Cinder, _) => {
            let key = q.part == Part::Key;
            let d0 = d;
            // The torn edge, the shadow and the cut show near the edge only.
            let flat = d0 < -7.;
            let rough = if flat || d0 > 3. {
                0.
            } else {
                (fbm(gx * 0.21, gy * 0.21, q.seed + 1) - 0.5) * if key { 1.1 } else { 1.3 }
            };
            let fb = fib.at(gx, gy);
            let fbs = fb - fib.at(gx + 2., gy + 2.);
            // Below the sheet there is only its shadow; a well has no clouds.
            let bare = q.part == Part::Well || d0 > 1.5;
            let cloud = if bare { 0. } else { fbm(gx * 0.018, gy * 0.018, 21) - 0.5 };
            if q.part == Part::Well {
                // a window cut in the top sheet
                let d = d0 + rough * 0.35;
                let a = cov(d);
                let row = q.height < 50.;
                let base = if row {
                    if dark {
                        [0.108, 0.084, 0.058]
                    } else {
                        [0.942, 0.900, 0.832]
                    }
                } else if dark {
                    [0.085, 0.066, 0.045]
                } else {
                    [0.868, 0.80, 0.70]
                };
                let dd = f(x - 2.6, y - 4.2);
                let sh = 1. - shade(dd, 5.);
                p.over(
                    m3(
                        base,
                        if dark {
                            [0.02, 0.012, 0.005]
                        } else {
                            [0.46, 0.34, 0.24]
                        },
                        sh * if row { 0.36 } else { 0.62 },
                    ),
                    a,
                );
                p.over(
                    [1., 0.985, 0.95],
                    (1. - ((d - 0.5).abs() / 0.7)).clamp(0., 1.)
                        * (g[1] * 0.8 + g[0] * 0.5).max(0.)
                        * if dark { 0.16 } else { 0.95 },
                );
            } else {
                let up = if key { 1. - on.max(q.press) * 0.86 } else { 1. };
                let lift = if key {
                    if small {
                        2.0
                    } else {
                        3.2
                    }
                } else {
                    3.
                } * up;
                let corner = {
                    let cx = ((x / q.width - 0.5).abs() * 2.).min(1.);
                    let cy = (y / q.height).clamp(0., 1.);
                    cx.powi(4) * sm(0.3, 1., cy)
                }; // the corners stand up a little
                if flat {
                } else if !(dark && on > 0.4) {
                    let sc: V = if dark {
                        [0., 0., 0.]
                    } else {
                        [0.30, 0.19, 0.10]
                    };
                    let lf = lift * (1. + corner * if key { 0.35 } else { 0.7 });
                    p.over(
                        sc,
                        shade(f(x - lf * 0.6, y - lf * 1.25), lift * 1.6 + 0.8)
                            * if dark { 0.55 } else { 0.34 },
                    );
                } else {
                    let gl = (-(d0.max(0.) / 11.).powi(1)).exp() * on;
                    p.over(fill, gl * 0.42 * sm(24., 6., d0));
                } // lantern light on what is around it
                let d = d0 + rough * if key { 0.35 } else { 0.25 };
                let a = cov(d);
                if a <= 0. {
                    return p;
                }
                let mut c = if dark {
                    if key {
                        [0.330, 0.185, 0.100]
                    } else {
                        [0.205, 0.108, 0.058]
                    }
                } else if key {
                    [0.995, 0.975, 0.93]
                } else {
                    [0.988, 0.962, 0.912]
                };
                if dark {
                    let gl = 1.
                        - ((x / q.width - 0.5).powi(2) * 1.6 + (y / q.height - 0.55).powi(2) * 1.8);
                    c = c.map(|v| v * (0.80 + 0.32 * gl));
                }
                if !key && !dark {
                    // the pine-needle brush leaves streaks of crushed shell
                    let wv = gy + (noise(gx * 0.006, gy * 0.01, 30) - 0.5) * 14.;
                    let st = noise(gx * 0.012, wv * 0.16, 31) * 0.55
                        + noise(gx * 0.02, wv * 0.55, 32) * 0.45;
                    let sp = sm(0.86, 0.97, hash((gx / 1.6) as i32, (gy / 1.6) as i32, 40))
                        * sm(0.52, 0.72, st);
                    c = m3(c, [1.; 3], sm(0.45, 0.8, st) * 0.24);
                    c = m3(
                        c,
                        if (gx as i32 / 3) % 2 == 0 {
                            [1., 0.93, 0.97]
                        } else {
                            [0.90, 0.98, 1.]
                        },
                        sp * 0.60,
                    );
                    c = c.map(|v| v * (1. - 0.012 * (1. - st)));
                }
                c = c.map(|v| {
                    v * (1.
                        + cloud * if dark { 0.16 } else { 0.035 }
                        + fbs * if dark { 0.20 } else { 0.045 })
                });
                c = m3(
                    c,
                    if dark {
                        [0.36, 0.28, 0.19]
                    } else {
                        [0.62, 0.48, 0.32]
                    },
                    fb * if dark { 0.22 } else { 0.20 },
                );
                if key && on > 0. {
                    // stamped: pigment sits in the fibres, thin where they are high, and the sheet is pushed in
                    let inn = if dark {
                        -2.
                    } else if small {
                        0.6
                    } else {
                        1.0
                    };
                    let ed = sm(inn - 0.4, inn + 0.7, -d0 + rough * 1.0);
                    let cover =
                        1. - sm(0.60, 0.86, fbm(gx * 0.16, gy * 0.16, 51)) * 0.20 - fb * 0.10;
                    let mut t = if dark {
                        let r = ((x / q.width - 0.5).powi(2) + (y / q.height - 0.5).powi(2)) * 2.;
                        m3(
                            m3(fill, [1., 0.86, 0.62], 0.42 * (1. - r)),
                            fill.map(|v| v * 0.72),
                            r * 0.8,
                        )
                    } else {
                        fill.map(|v| v * (1. + cloud * 0.18))
                    };
                    if dark {
                        t = t.map(|v| v * (1. - fb * 0.16));
                    }
                    c = m3(c, t, ed * if dark { 1. } else { cover } * on);
                }
                if flat {
                    return Px { c, a: 1. };
                }
                p.over(c, a);
                let li = -(g[0] * 0.55 + g[1] * 0.83);
                let line = (1. - ((d + 0.45).abs() / 0.6)).clamp(0., 1.); // the cut edge of the sheet
                if !(key && on > 0.5 && dark) {
                    p.over(
                        [1., 0.99, 0.96],
                        a * line * li.max(0.) * up * if dark { 0.22 } else { 0.9 },
                    );
                    p.over([0.35, 0.22, 0.12], a * line * (-li).max(0.) * up * 0.38);
                }
                if key {
                    let k = on.max(q.press);
                    p.over(
                        [0.10, 0.03, 0.],
                        a * k * (1. - sm(0., 3.4, -d)) * li.max(0.) * if dark { 0. } else { 0.42 },
                    );
                }
            }
        }
        // ---- ink: takes in almost all light, and moves along the fibres while wet -------
        (Kind::Ink, Part::Key) => {
            // At rest there is only the ring, so nothing to work out away from it.
            if on == 0. && !(-6. ..=3.).contains(&d) {
                if d < 0. && q.press > 0. {
                    p.over(if dark { [0.93, 0.935, 0.945] } else { [0.075, 0.08, 0.095] }, cov(d + 3.) * 0.05 * q.press);
                }
                return p;
            }
            let n1 = fbm(gx * 0.045, gy * 0.045, q.seed + 60) - 0.5;
            let n2 = fbm(gx * 0.19, gy * 0.19, q.seed + 61) - 0.5;
            let n3 = fib.at(gx * 1.3, gy * 1.3);
            let k = if small { 0.55 } else { 1. };
            let ink: V = if dark {
                [0.93, 0.935, 0.945]
            } else {
                [0.075, 0.08, 0.095]
            };
            let paper: V = if dark { [0.05, 0.052, 0.06] } else { [1.; 3] };
            // resting: one turn of an almost dry brush
            let ang = (y - q.height / 2.).atan2(x - q.width / 2.);
            let run = (ang + 2.5).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
            let wd = mix(1.9, 0.95, run) * mix(1., 0.8, 1. - k);
            let ro = d + 2.6 * k + n1 * 1.8 * k;
            let ring = (1. - (ro.abs() - wd * 0.5).max(0.) * 1.7).clamp(0., 1.);
            let dry = sm(0.36, 0.56, noise(run * 90., ro * 2.2, 5) + 0.16 + (1. - run) * 0.5);
            p.over(ink, ring * dry * mix(0.92, 0.66, run) * (1. - on));
            if q.press > 0. && on < 0.5 {
                p.over(ink, cov(d + 3.) * 0.05 * q.press);
            }
            if on > 0. {
                let r = reach * on;
                let fr = td - r + (n1 * 16. + n2 * 7.) * k * (0.35 + 0.65 * on);
                let dd = d + 1.6 * k + n1 * 4.2 * k + n2 * 3.0 * k;
                let e = dd.max(fr);
                let bleed = (1. - sm(-0.8, 4.6 * k, e - n3 * 3.6 * k - n2 * 2.4)) * 0.34;
                p.over(ink, bleed); // pale water runs ahead of the soot
                let core = 1. - sm(-1.0, 0.7, e);
                let rim = sm(-5.5 * k, -1.2, e);
                let tone = 0.90 + 0.06 * rim + (n1 * 0.10 + n2 * 0.05);
                p.over(m3(paper, ink, tone.clamp(0., 1.)), core);
                // still wet: a soft grey sheen that goes as it dries
                if q.glow > 0. {
                    let room = (1. - (y / q.height)).clamp(0., 1.);
                    p.over(
                        if dark { [1.; 3] } else { [0.62, 0.66, 0.80] },
                        core * q.glow * 0.34 * room * room,
                    );
                }
            }
        }
        // A group is a pale wash: water carries the soot outwards and leaves it at the edge
        // where it dries last, so the edge is the darkest part and never quite straight.
        (Kind::Ink, Part::Card) => {
            if d > 3. {
                return p;
            }
            let ink: V = if dark { [0.86, 0.88, 0.94] } else { [0.10, 0.11, 0.14] };
            let uneven = if d > -12. {
                (noise(gx * 0.007, gy * 0.007, q.seed + 70) - 0.5) * 3.4 + (noise(gx * 0.035, gy * 0.035, q.seed + 71) - 0.5) * 1.1
            } else {
                0.
            };
            let in_wash = d + 1.4 + uneven;
            let body = 1. - sm(-1.2, 1.2, in_wash);
            let dried = body * (sm(-2.6, -0.4, in_wash) + 0.3 * sm(-14., -1., in_wash));
            let cloud = noise(gx * 0.008, gy * 0.011, q.seed + 72) - 0.5;
            p.over(ink, body * (0.036 + 0.016 * cloud) + dried * if dark { 0.13 } else { 0.15 });
        }
        (Kind::Ink, _) => {}
    }
    p
}
/// The window ground: unglazed clay, paper, or absorbent paper / the face of an ink stick.
fn ground_at(m: Kind, dark: bool, fib: &Fibre, x: f32, y: f32, u: f32, v: f32) -> Px {
    if m == Kind::Christmas {
        return wool::ground_at(dark, x, y, v);
    }
    if m == Kind::Tet {
        return lacquer::ground_at(dark, x, y, u, v);
    }
    let (x, y) = (x * GRAIN, y * GRAIN);
    let g = hash(x as i32, y as i32, 3) - 0.5;
    let cl = fbm(x * 0.012, y * 0.012, 9) - 0.5;
    let fb = fib.at(x, y);
    let c: V = match m {
        Kind::Porcelain => {
            let b: V = if dark {
                m3([0.050, 0.076, 0.155], [0.022, 0.034, 0.080], v)
            } else {
                m3([0.962, 0.974, 0.992], [0.890, 0.925, 0.972], v)
            };
            b.map(|c| c + g * 0.008)
        }
        Kind::Paper | Kind::Christmas | Kind::Tet | Kind::Cinder => {
            let b: V = if dark {
                m3([0.088, 0.046, 0.028], [0.170, 0.074, 0.034], v)
            } else {
                m3([0.980, 0.925, 0.835], [0.965, 0.855, 0.735], v)
            };
            let mut c = b.map(|c| c * (1. + cl * 0.09 + g * 0.012));
            c = m3(
                c,
                if dark {
                    [0.25, 0.19, 0.13]
                } else {
                    [0.70, 0.56, 0.40]
                },
                fb * if dark { 0.18 } else { 0.22 },
            );
            c
        }
        // seen only when the window cannot be see-through: a clean cool sheet, no fibres
        Kind::Glass => {
            let sh = (-(((u - 0.18) * 0.8 + v * 0.8 - 0.06) / 0.42).powi(2)).exp();
            if dark {
                m3(m3([0.020, 0.030, 0.095], [0.060, 0.040, 0.190], v), [0.055, 0.100, 0.290], sh * 0.6).map(|c| c + g * 0.006)
            } else {
                m3(m3([0.930, 0.955, 1.], [0.940, 0.905, 0.985], v), [0.985, 0.992, 1.], sh).map(|c| c + g * 0.004)
            }
        }
        Kind::Ink => {
            if dark {
                let sh = (-(((u - 0.22) * 0.9 + v * 0.75 - 0.10) / 0.30).powi(2)).exp();
                m3([0.052, 0.053, 0.060], [0.155, 0.155, 0.215], sh * 0.62).map(|c| c + g * 0.008)
            } else {
                let b: V = [0.972, 0.970, 0.962];
                m3(
                    b.map(|c| c * (1. + cl * 0.03 + g * 0.008)),
                    [0.72, 0.71, 0.68],
                    fb * 0.13,
                )
            }
        }
    };
    Px { c, a: 1. }
}
/// A line between rows, as each material would show one.
fn rule_at(m: Kind, dark: bool, seed: u32, x: f32, y: f32, u: f32) -> Px {
    if m == Kind::Christmas {
        return wool::rule_at(dark, seed, x, y);
    }
    if m == Kind::Tet {
        return lacquer::rule_at(dark, seed, x, y, u);
    }
    if m == Kind::Cinder {
        return cinder::rule_at(dark, seed, x, y, u);
    }
    let (x, y) = (x * GRAIN, (y * GRAIN).floor() - 3.);
    let mut p = Px::clear();
    match m {
        Kind::Porcelain => {
            if (0. ..2.).contains(&y) {
                p.over(
                    if dark { [0.; 3] } else { [0.36, 0.52, 0.76] },
                    if dark { 0.5 } else { 0.24 },
                );
            }
            if (2. ..3.).contains(&y) {
                p.over([1.; 3], if dark { 0.07 } else { 1. });
            }
        }
        Kind::Glass => {
            if (0. ..2.).contains(&y) {
                p.over(
                    if dark { [1.; 3] } else { [0.08, 0.12, 0.28] },
                    if dark { 0.13 } else { 0.11 },
                );
            }
        }
        Kind::Paper | Kind::Christmas | Kind::Tet | Kind::Cinder => {
            if (0. ..1.).contains(&y) {
                p.over(
                    if dark { [0.; 3] } else { [0.42, 0.29, 0.17] },
                    if dark { 0.6 } else { 0.34 },
                );
            }
            if (1. ..3.).contains(&y) {
                p.over([1.; 3], if dark { 0.055 } else { 0.85 });
            }
        }
        Kind::Ink => {
            let c = 0.6 + (fbm(x * 0.006, seed as f32, 7) - 0.5) * 2.2;
            let wd = mix(2.2, 1.0, u) * (0.7 + 0.6 * noise(x * 0.02, 1., seed));
            let a = (1. - ((y - c).abs() - wd * 0.5).max(0.) * 1.2).clamp(0., 1.);
            let dry = sm(
                0.18,
                0.5,
                noise(x * 0.10, y * 0.9, seed + 3) + (1. - u) * 0.55,
            );
            p.over(
                if dark { [0.9; 3] } else { [0.08; 3] },
                a * dry * mix(0.66, 0.42, u) * sm(0., 0.01, u) * sm(1., 0.96, u),
            );
        }
    }
    p
}

pub(crate) fn fibres() -> &'static Fibre {
    static F: OnceLock<Fibre> = OnceLock::new();
    F.get_or_init(|| Fibre::new(120))
}
/// Threads are thinner than a pixel, so knitting takes the mean of four points.
fn fine(kind: Kind, at: impl Fn(f32, f32) -> Px) -> Px {
    if kind != Kind::Christmas {
        return at(0.5, 0.5);
    }
    let four = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)].map(|(a, b)| at(a, b));
    let a = four.iter().map(|p| p.a).sum::<f32>();
    let c = std::array::from_fn(|i| four.iter().map(|p| p.c[i] * p.a).sum::<f32>() / a.max(1e-6));
    Px { c, a: a / 4. }
}
/// Fills a picture, on several threads from the size of a key: a key is drawn anew for each
/// step of a press, so its time decides whether the press runs smoothly.
fn fill(w: u32, h: u32, at: impl Fn(u32, u32) -> Px + Sync) -> SharedPixelBuffer<Rgba8Pixel> {
    fill_around(w, h, None, at)
}
/// A box of pixels, from the first two up to the last two, that all have the colour of the
/// pixel in its corner.
type Even = (u32, u32, u32, u32);
fn byte(p: &Px) -> Rgba8Pixel {
    let c = |v: f32| (v.clamp(0., 1.) * 255. + 0.5) as u8;
    Rgba8Pixel { r: c(p.c[0]), g: c(p.c[1]), b: c(p.c[2]), a: c(p.a) }
}
/// [`fill`] that works out only one pixel of the part that is `even`.
fn fill_around(w: u32, h: u32, even: Option<Even>, at: impl Fn(u32, u32) -> Px + Sync) -> SharedPixelBuffer<Rgba8Pixel> {
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(w.max(1), h.max(1));
    let (w, h) = (buf.width(), buf.height());
    let even = even.filter(|e| e.0 < e.2 && e.1 < e.3 && e.2 <= w && e.3 <= h);
    let flat = even.map(|e| byte(&at(e.0, e.1)));
    let row = |j: u32, line: &mut [Rgba8Pixel]| {
        let mut run = |from: u32, to: u32| {
            for i in from..to {
                line[i as usize] = byte(&at(i, j));
            }
        };
        match (even, flat) {
            (Some(e), Some(flat)) if (e.1..e.3).contains(&j) => {
                run(0, e.0);
                run(e.2, w);
                line[e.0 as usize..e.2 as usize].fill(flat);
            }
            _ => run(0, w),
        }
    };
    let px = buf.make_mut_slice();
    let work = w * h - even.map_or(0, |e| (e.2 - e.0) * (e.3 - e.1));
    let n = if work < 16_000 {
        1
    } else {
        std::thread::available_parallelism().map_or(1, |n| n.get().min(8))
    } as u32;
    if n == 1 {
        for (j, line) in px.chunks_mut(w as usize).enumerate() {
            row(j as u32, line);
        }
        return buf;
    }
    let band = h.div_ceil(n);
    std::thread::scope(|s| {
        for (b, part) in px.chunks_mut((w * band) as usize).enumerate() {
            let row = &row;
            s.spawn(move || {
                for (j, line) in part.chunks_mut(w as usize).enumerate() {
                    row(b as u32 * band + j as u32, line);
                }
            });
        }
    });
    buf
}
/// Draws one surface at `scale` device pixels per logical pixel, with [`PAD`] around it.
pub fn surface(q: &Surface, scale: f32) -> SharedPixelBuffer<Rgba8Pixel> {
    let s = scale.clamp(0.5, 4.);
    let fib = fibres();
    let px = |l: f32| ((l + 2. * PAD) * s).round() as u32;
    if q.kind == Kind::Cinder {
        let coal = cinder::painter(q, s);
        return fill(px(q.width), px(q.height), |i, j| coal((i as f32 + 0.5) / s, (j as f32 + 0.5) / s));
    }
    if q.part == Part::Scene && q.kind != Kind::Christmas {
        let scene = foot::painter(q, s);
        return fill(px(q.width), px(q.height), |i, j| foot::at(&scene, (i as f32 + 0.5) / s, (j as f32 + 0.5) / s));
    }
    let (w, h) = (px(q.width), px(q.height));
    fill_around(w, h, q.even(s, w, h), |i, j| {
        if q.kind == Kind::Christmas {
            if let Some(p) = wool::easy(q, s, (i as f32 + 0.5) / s, (j as f32 + 0.5) / s) {
                return p;
            }
        }
        fine(q.kind, |a, b| surface_at(q, fib, s, (i as f32 + a) / s, (j as f32 + b) / s))
    })
}
/// The ground of a window: unglazed clay, paper, or the face of an ink stick. For
/// glass this is a plain pale sheet, for windows without a see-through backdrop.
pub fn ground(
    kind: Kind,
    width: f32,
    height: f32,
    dark: bool,
    scale: f32,
) -> SharedPixelBuffer<Rgba8Pixel> {
    let s = scale.clamp(0.5, 4.);
    let fib = fibres();
    let (w, h) = ((width * s).round() as u32, (height * s).round() as u32);
    if kind == Kind::Cinder {
        return fill(w, h, |i, j| cinder::ground_at(dark, i as f32 / s, j as f32 / s, j as f32 / h as f32));
    }
    fill(w, h, |i, j| {
        fine(kind, |a, b| {
            let (x, y) = (i as f32 + a - 0.5, j as f32 + b - 0.5);
            ground_at(kind, dark, fib, x / s, y / s, x / w as f32, y / h as f32)
        })
    })
}
/// The line between two rows, 4 logical pixels tall.
pub fn rule(
    kind: Kind,
    width: f32,
    dark: bool,
    seed: u32,
    scale: f32,
) -> SharedPixelBuffer<Rgba8Pixel> {
    let s = scale.clamp(0.5, 4.);
    let w = (width * s).round() as u32;
    fill(w, (4. * s).round() as u32, |i, j| {
        rule_at(
            kind,
            dark,
            seed,
            i as f32 / s,
            (j as f32 + 0.5) / s,
            i as f32 / w as f32,
        )
    })
}

/// Pictures already drawn. The oldest go when they take more than [`KEEP`] bytes.
#[derive(Default)]
struct Kept {
    map: HashMap<[i32; 14], (Image, usize, u64)>,
    bytes: usize,
    tick: u64,
}
/// Most memory the kept pictures may take, in bytes.
pub const KEEP: usize = 24 << 20;
thread_local! { static KEPT: RefCell<Kept> = RefCell::default(); }
fn kept(key: [i32; 14], draw: impl FnOnce() -> SharedPixelBuffer<Rgba8Pixel>) -> Image {
    KEPT.with(|k| {
        let k = &mut *k.borrow_mut();
        k.tick += 1;
        let now = k.tick;
        if let Some(v) = k.map.get_mut(&key) {
            v.2 = now;
            return v.0.clone();
        }
        let b = draw();
        let n = b.as_bytes().len();
        let img = Image::from_rgba8(b);
        k.map.insert(key, (img.clone(), n, now));
        k.bytes += n;
        while k.bytes > KEEP && k.map.len() > 1 {
            let Some(old) = k.map.iter().min_by_key(|(_, v)| v.2).map(|(k, _)| *k) else {
                break;
            };
            if let Some(v) = k.map.remove(&old) {
                k.bytes -= v.1;
            }
        }
        img
    })
}
/// Forgets every kept picture, for example after a window with materials closes.
pub fn forget() {
    KEPT.with(|k| *k.borrow_mut() = Kept::default());
}
fn cents(v: f32) -> i32 {
    (v * 100.).round() as i32
}
/// What `Material.surface` in Slint asks for. Steps of a change are drawn but not kept.
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn slint_surface(
    kind: i32,
    part: i32,
    width: f32,
    height: f32,
    radius: f32,
    dark: bool,
    accent: slint::Color,
    on: f32,
    press: f32,
    glow: f32,
    touch_x: f32,
    touch_y: f32,
    seed: i32,
    scale: f32,
) -> Image {
    if width <= 0. || height <= 0. || width > 4000. || height > 4000. {
        return Image::default();
    }
    let rest = |v: f32| {
        if v <= 0.004 {
            0.
        } else if v >= 0.996 {
            1.
        } else {
            v
        }
    };
    let (on, press, glow) = (rest(on), rest(press), rest(glow));
    let still = [on, press].iter().all(|v| v.fract() == 0.) && glow == 0.;
    let q = Surface {
        kind: Kind::from_index(kind),
        part: Part::from_index(part),
        width,
        height,
        radius,
        dark,
        accent: [accent.red(), accent.green(), accent.blue()],
        on,
        press,
        glow,
        touch: if still {
            (width / 2., height / 2.)
        } else {
            (touch_x, touch_y)
        },
        seed: seed.unsigned_abs(),
    };
    if !still {
        return Image::from_rgba8(surface(&q, scale));
    }
    let rgb = i32::from_be_bytes([0, q.accent[0], q.accent[1], q.accent[2]]);
    kept(
        [
            0,
            kind,
            part,
            cents(width),
            cents(height),
            cents(radius),
            dark as i32,
            rgb,
            cents(on),
            cents(press),
            0,
            0,
            seed,
            cents(scale),
        ],
        || surface(&q, scale),
    )
}
#[doc(hidden)]
pub fn slint_ground(kind: i32, width: f32, height: f32, dark: bool, scale: f32) -> Image {
    if width <= 0. || height <= 0. || width > 4000. || height > 4000. {
        return Image::default();
    }
    kept(
        [
            1,
            kind,
            cents(width),
            cents(height),
            dark as i32,
            cents(scale),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        || ground(Kind::from_index(kind), width, height, dark, scale),
    )
}
#[doc(hidden)]
pub fn slint_rule(kind: i32, width: f32, dark: bool, seed: i32, scale: f32) -> Image {
    if width <= 0. || width > 4000. {
        return Image::default();
    }
    kept(
        [
            2,
            kind,
            cents(width),
            dark as i32,
            seed,
            cents(scale),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        || {
            rule(
                Kind::from_index(kind),
                width,
                dark,
                seed.unsigned_abs(),
                scale,
            )
        },
    )
}

/// Connects the `Material` global of a window to the painter (and, with the
/// `sound` feature, to the sounds). Call it once, right after the window is made.
/// The app's main `.slint` must re-export the global: `export { Material } from "@cino-ui";`
///
/// `cino_ui::bind_materials!(ui.global::<Material>())`
#[macro_export]
macro_rules! bind_materials {
    ($m:expr) => {{
        let m = $m;
        m.on_surface(|k, p, w, h, r, d, a, on, press, glow, x, y, seed, s| {
            $crate::material::slint_surface(k, p, w, h, r, d, a, on, press, glow, x, y, seed, s)
        });
        m.on_ground(|k, w, h, d, s| $crate::material::slint_ground(k, w, h, d, s));
        m.on_rule(|k, w, d, seed, s| $crate::material::slint_rule(k, w, d, seed, s));
        m.on_sound(|k, c| $crate::sound::slint_play(k, c));
        m.set_bound(true);
    }};
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(kind: Kind, on: f32) -> Surface {
        Surface {
            kind,
            part: Part::Key,
            width: 48.,
            height: 47.,
            radius: 14.,
            dark: false,
            accent: [22, 80, 184],
            on,
            press: 0.,
            glow: 0.,
            touch: (24., 23.),
            seed: 3,
        }
    }
    #[test]
    fn a_surface_has_its_size_and_is_clear_outside() {
        for s in [1., 1.25, 1.5, 2., 3.] {
            for k in [Kind::Porcelain, Kind::Glass, Kind::Paper, Kind::Ink] {
                let b = surface(&key(k, 1.), s);
                assert_eq!(
                    (b.width(), b.height()),
                    ((96. * s).round() as u32, (95. * s).round() as u32)
                );
                let p = b.as_slice();
                assert_eq!(p[0].a, 0);
                assert!(
                    p[(b.width() * (b.height() / 2) + b.width() / 2) as usize].a > 200,
                    "{k:?} {s}"
                );
            }
        }
    }
    #[test]
    fn a_group_in_ink_is_a_pale_wash_that_dried_dark_at_the_edge() {
        for dark in [false, true] {
            let b = surface(&Surface { part: Part::Card, width: 300., height: 120., radius: 0., dark, ..key(Kind::Ink, 0.) }, 1.);
            let row = &b.as_slice()[(b.width() * b.height() / 2) as usize..][..b.width() as usize];
            let (middle, edge) = (row[row.len() / 2].a, row[..40].iter().map(|p| p.a).max().unwrap());
            assert!((4..=16).contains(&middle), "words need a quiet ground: {middle}");
            assert!(edge > middle * 2, "{edge} at the edge, {middle} inside");
        }
    }
    #[test]
    fn on_takes_the_accent() {
        for k in [Kind::Porcelain, Kind::Glass, Kind::Paper] {
            let b = surface(&key(k, 1.), 2.);
            let p = b.as_slice()[(b.width() * (b.height() * 6 / 10) + b.width() / 2) as usize];
            assert!(p.b as i32 - p.r as i32 > 60, "{k:?} {p:?}");
        }
    }
    #[test]
    fn every_material_has_a_scene_and_a_low_card_gets_only_a_trim() {
        for i in 0..6 {
            let kind = Kind::from_index(i);
            for dark in [false, true] {
                // How many pixels are painted in the part above the lowest 18.
                let above = |height: f32| {
                    let q = Surface { part: Part::Scene, width: 400., height, radius: 0., dark, ..key(kind, 0.) };
                    let b = surface(&q, 1.);
                    let all = b.as_slice().chunks(b.width() as usize);
                    let (over, foot) = all.enumerate().fold((0, 0), |(o, f), (y, row)| {
                        let n = row.iter().filter(|p| p.a > 20).count();
                        if (y as f32) < PAD + height - 18. { (o + n, f) } else { (o, f + n) }
                    });
                    assert!(height > 100. || foot > 200, "{kind:?} has nothing at its foot: {foot}");
                    over
                };
                assert!(above(110.) > 1500, "{kind:?}");
                assert_eq!(above(75.), 0, "{kind:?} draws where the words are");
            }
        }
    }
    #[test]
    fn a_scene_has_three_stages_and_none_is_cut_by_the_top_edge() {
        for i in 0..7 {
            let kind = Kind::from_index(i);
            for dark in [false, true] {
                let shots = [(0., 1.), (1., 0.), (0., 0.)].map(|(on, press)| {
                    let q = Surface { part: Part::Scene, width: 400., height: 120., radius: 0., dark, on, press, ..key(kind, 0.) };
                    let b = surface(&q, 1.);
                    let (w, pad) = (b.width() as usize, PAD as usize);
                    let top = &b.as_slice()[pad * w..(pad + 3) * w];
                    assert!(top.iter().all(|p| p.a < 40), "{kind:?} dark {dark}: cut at the top");
                    b
                });
                for (a, b) in [(0, 1), (1, 2), (0, 2)] {
                    let far = |a: u8, b: u8| a.abs_diff(b) > 12;
                    let n = shots[a].as_slice().iter().zip(shots[b].as_slice());
                    let n = n.filter(|(a, b)| far(a.r, b.r) || far(a.a, b.a) || far(a.b, b.b)).count();
                    assert!(n > 700, "{kind:?} dark {dark}: stages {a} and {b} differ in {n} places");
                }
            }
        }
    }
    #[test]
    fn the_glass_ground_has_no_fibres() {
        for dark in [false, true] {
            let b = ground(Kind::Glass, 240., 160., dark, 1.);
            let (w, p) = (b.width() as usize, b.as_slice());
            for (i, q) in p.iter().enumerate().skip(1).filter(|(i, _)| i % w != 0) {
                let d = p[i - 1].g.abs_diff(q.g);
                assert!(d <= 3, "a step of {d} at {i}, dark {dark}");
            }
        }
    }
    #[test]
    fn a_frame_is_empty_inside() {
        let q = Surface {
            part: Part::Frame,
            width: 200.,
            height: 100.,
            ..key(Kind::Glass, 0.)
        };
        let b = surface(&q, 1.);
        let at = |x: u32, y: u32| b.as_slice()[(y * b.width() + x) as usize].a;
        assert_eq!(at(124, 74), 0);
        assert!(at(124, 24 + 100 + 4) > 20);
        assert!(at(124, 147) < 8, "the shadow must end inside the picture");
    }
    /// How long one picture of each material takes, at 200 percent:
    /// `cargo test --release --lib paint_time -- --ignored --nocapture`.
    #[test]
    #[ignore = "measures, checks nothing"]
    fn paint_time() {
        let c = slint::Color::from_rgb_u8(0, 90, 200);
        for kind in 0..7 {
            let ms = [(0, 120., 36.), (1, 360., 100.), (1, 1000., 340.), (2, 400., 60.), (3, 400., 500.)].map(|(part, w, h)| {
                let mut best = f32::MAX;
                for _ in 0..5 {
                    forget();
                    let start = std::time::Instant::now();
                    slint_surface(kind, part, w, h, 12., true, c, 0., 0., 0., 0., 0., 1, 2.);
                    best = best.min(start.elapsed().as_secs_f32() * 1000.);
                }
                best
            });
            println!("material {kind}: key {:.2} ms, tile {:.2} ms, large card {:.2} ms, well {:.2} ms, frame {:.2} ms", ms[0], ms[1], ms[2], ms[3], ms[4]);
        }
        // The first frame of a settings page at 150 percent.
        for kind in 0..7 {
            let mut best = [f32::MAX; 3];
            for _ in 0..5 {
                forget();
                let ms = |work: &dyn Fn(i32), n: i32| {
                    let start = std::time::Instant::now();
                    (0..n).for_each(work);
                    start.elapsed().as_secs_f32() * 1000.
                };
                let now = [
                    ms(&|i| drop(slint_surface(kind, 1, 400., 150. + 10. * i as f32, 14., false, c, 0., 0., 0., 0., 0., i, 1.5)), 4),
                    ms(&|i| drop(slint_rule(kind, 370., false, i, 1.5)), 12),
                    ms(&|i| drop(slint_surface(kind, i % 2 * 2, 44. + i as f32, 24., 12., false, c, 0., 0., 0., 0., 0., i, 1.5)), 12),
                ];
                best = std::array::from_fn(|i| best[i].min(now[i]));
            }
            println!("page {kind}: 4 cards {:.1} ms, 12 rules {:.1} ms, 12 small parts {:.1} ms", best[0], best[1], best[2]);
        }
    }
    #[test]
    fn the_even_middle_is_the_same_as_working_out_every_pixel() {
        let mut checked = 0;
        for kind in 0..7 {
            for (part, w, h, radius) in [(0, 180., 90., 14.), (0, 120., 36., 9.), (1, 300., 220., 18.), (2, 200., 60., 10.), (3, 260., 200., 40.)] {
                for (dark, press, scale) in [(true, 0., 1.5), (false, 0., 1.), (false, 0.6, 2.), (true, 1., 1.25)] {
                    let q = Surface {
                        kind: Kind::from_index(kind),
                        part: Part::from_index(part),
                        width: w,
                        height: h,
                        radius,
                        dark,
                        accent: [0, 90, 200],
                        on: 0.,
                        press,
                        glow: 0.,
                        touch: (w / 2., h / 2.),
                        seed: 3,
                    };
                    let px = |l: f32| ((l + 2. * PAD) * scale).round() as u32;
                    let Some(e) = q.even(scale, px(w), px(h)) else { continue };
                    let fib = fibres();
                    let at = |i: u32, j: u32| {
                        byte(&fine(q.kind, |a, b| surface_at(&q, fib, scale, (i as f32 + a) / scale, (j as f32 + b) / scale)))
                    };
                    for j in e.1..e.3 {
                        for i in e.0..e.2 {
                            assert_eq!(at(i, j), at(e.0, e.1), "{kind} {part} {dark} {press} at {i}, {j}");
                            checked += 1;
                        }
                    }
                }
            }
        }
        assert!(checked > 100_000);
    }
    #[test]
    fn a_still_surface_is_kept_and_the_store_is_bounded() {
        forget();
        let c = slint::Color::from_rgb_u8(1, 2, 3);
        for w in 0..80 {
            slint_surface(
                0,
                1,
                200. + w as f32,
                200.,
                18.,
                false,
                c,
                0.,
                0.,
                0.,
                0.,
                0.,
                1,
                2.,
            );
        }
        KEPT.with(|k| {
            let k = k.borrow();
            assert!(k.bytes <= KEEP && k.map.len() > 4);
        });
        forget();
    }
    #[test]
    fn odd_sizes_do_not_panic() {
        let c = slint::Color::from_rgb_u8(1, 2, 3);
        for (w, h) in [(0., 10.), (-4., 5.), (1., 1.), (9000., 5.), (f32::NAN, 5.)] {
            slint_surface(3, 0, w, h, 8., true, c, 0.5, 0.5, 0.5, 0., 0., -4, 1.3);
        }
    }
}
