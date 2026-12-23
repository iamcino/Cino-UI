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
    /// The season: paper in a snowy light, with a red accent and sleigh bells.
    Christmas,
}
impl Kind {
    /// `0` porcelain, `1` glass, `2` paper, `3` ink, `4` Christmas; anything else is porcelain.
    pub fn from_index(i: i32) -> Self {
        match i {
            1 => Self::Glass,
            2 => Self::Paper,
            3 => Self::Ink,
            4 => Self::Christmas,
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
    /// Clear in the other two. With no corner radius the waves fade at the foot.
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
    fn fill(&self) -> V {
        self.accent.map(|v| v as f32 / 255.)
    }
}
/// Paper seen by snow light: what was warm turns cool, white stays white.
fn snowy(c: V, dark: bool, much: f32) -> V {
    let light: V = if dark { [0.62, 1.22, 2.10] } else { [1.005, 1.085, 1.215] };
    std::array::from_fn(|i| mix(c[i], (c[i] * light[i]).min(1.), much))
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
pub(crate) fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let f = |t: f32| t * t * (3. - 2. * t);
    let (u, v) = (f(x - i), f(y - j));
    let (i, j) = (i as i32, j as i32);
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
    fn clear() -> Self {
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
/// Rows of wave scales as painted on blue and white ware, each row in front of the one above.
/// Returns how much cobalt is on this spot.
fn waves(q: &Surface, x: f32, y: f32, d: f32) -> f32 {
    const R: f32 = 31.;
    let step = R * 0.5;
    let first = q.height - R * 2.4;
    let mut line = 0.;
    let mut k = ((q.height + R - first) / step) as i32;
    while k >= 0 {
        let up = first + k as f32 * step - y;
        if (0. ..=R).contains(&up) {
            let shift = if k % 2 == 0 { 0. } else { R };
            let dx = (x - shift + R).rem_euclid(2. * R) - R;
            let r = (dx * dx + up * up).sqrt();
            if r <= R {
                for (i, ring) in [1., 0.76, 0.52, 0.28].into_iter().enumerate() {
                    let half = if i == 0 { 0.85 } else { 0.5 };
                    let off = (r - (R * ring - half)).abs() - half;
                    line = f32::max(line, 1. - sm(-0.35, 0.65, off));
                }
                break;
            }
        }
        k -= 1;
    }
    let rise = ((y - (q.height - 59.)) / 59.).clamp(0., 1.).powf(1.1);
    let side = (1.05 - x / q.width * 0.75).clamp(0., 1.);
    let foot = if q.radius > 0. {
        1.
    } else {
        ((q.height - y) / 26.).clamp(0., 1.).powf(1.2)
    };
    line * rise * side * foot * (0.55 + 0.9 * noise(x / 12., y / 12., 2)) * sm(1., 3., -d)
}
/// Three ridges in ink wash: dark along the crest, gone further down, mist between them.
fn hills(q: &Surface, x: f32, y: f32) -> f32 {
    let h = q.height;
    let mut out = 0.;
    for (i, (base, tone)) in [(0.60, 0.34), (0.74, 0.50), (0.89, 0.76)]
        .into_iter()
        .enumerate()
    {
        let peak = (-((x - q.width * 0.86) / (q.width * 0.17)).powi(2)).exp();
        let mut crest = h * base - h * 0.34 * peak * (1. - i as f32 * 0.36);
        for (j, (a, f)) in [
            (0.07, 75.),
            (0.07, 35.),
            (0.032, 16.5),
            (0.012, 7.5),
            (0.005, 3.5),
        ]
        .into_iter()
        .enumerate()
        {
            let turn = hash(i as i32, j as i32, 11) * std::f32::consts::TAU;
            crest -= h * a * (x / f + turn).sin();
        }
        let t = y - crest;
        let a = (t + 0.5).clamp(0., 1.) * (-t.max(0.) / (h * 0.26)).exp() * tone;
        out = out * (1. - (t / 4.).clamp(0., 1.) * 0.75) + a * (1. - out);
    }
    let foot = ((h - y) / 26.).clamp(0., 1.).powf(1.2);
    // it runs on past the card and thins out before the picture ends
    let out_x = (-x).max(x - q.width).max(0.);
    out * foot * (1. - sm(4., PAD - 1., out_x))
}
/// How much of a row of cut paper firs covers this spot; `ground` is their foot.
fn firs(q: &Surface, x: f32, y: f32, ground: f32, step: f32, tall: f32, s: f32, seed: u32) -> f32 {
    let k = (x / step).floor() as i32;
    let mut most = 0f32;
    for k in k - 1..=k + 1 {
        let h = |i| hash(k, i, seed);
        let middle = (k as f32 + 0.2 + 0.6 * h(1)) * step;
        // Low behind the words on the left, taller to the right.
        let height = tall * (0.45 + 0.55 * h(2)) * mix(0.35, 1., sm(0.25, 0.85, middle / q.width));
        let t = (y - ground + height) / height;
        if !(0. ..=1.).contains(&t) {
            continue;
        }
        let tier = (t * 3.).min(2.99);
        let half = height * 0.30 * (tier.floor() * 0.24 + tier.fract() * 0.52);
        most = most.max((half - (x - middle).abs()) * s + 0.5);
    }
    most.clamp(0., 1.)
}
/// A snowy wood at the foot of the card, cut from paper in three layers.
fn wood(p: &mut Px, q: &Surface, x: f32, y: f32, d: f32, s: f32) {
    let h = q.height;
    let tall = h.min(110.);
    // Without corners of its own it lies above other things and thins out below.
    let foot = if q.radius > 0. { (0.5 - d * s).clamp(0., 1.) } else { ((h - y) / 22.).clamp(0., 1.) };
    if foot <= 0. {
        return;
    }
    let (far, near, snow): (V, V, V) = if q.dark {
        ([0.13, 0.24, 0.31], [0.19, 0.36, 0.42], [0.50, 0.63, 0.76])
    } else {
        ([0.74, 0.85, 0.89], [0.36, 0.57, 0.58], [0.93, 0.965, 1.])
    };
    let drift = |base: f32, wave: f32, turn: f32| h - tall * (base + 0.035 * (x / wave + turn).sin() + 0.02 * (x / wave * 2.3 + turn).sin());
    let (back, front) = (drift(0.20, 61., 0.7), drift(0.11, 83., 2.9));
    p.over(far, firs(q, x, y, back + 3., 19., tall * 0.62, s, 21) * foot);
    p.over(m3(far, snow, 0.55), ((y - back) * s + 0.5).clamp(0., 1.) * foot);
    p.over(near, firs(q, x, y, front + 3., 34., tall * 0.72, s, 5) * foot);
    p.over(snow, ((y - front) * s + 0.5).clamp(0., 1.) * foot);
    // A few flakes, thinner to the left where the words are.
    let (i, j) = ((x / 23.).floor() as i32, (y / 19.).floor() as i32);
    let (fx, fy) = ((i as f32 + 0.2 + 0.6 * hash(i, j, 31)) * 23., (j as f32 + 0.2 + 0.6 * hash(i, j, 32)) * 19.);
    let r = 0.6 + 0.9 * hash(i, j, 33);
    let flake = ((r - (x - fx).hypot(y - fy)) * s + 0.5).clamp(0., 1.) * f32::from(hash(i, j, 34) > 0.55);
    let flakes: V = if q.dark { [0.85, 0.92, 1.] } else { [0.62, 0.76, 0.84] };
    p.over(flakes, flake * foot * 0.8 * sm(0.30, 0.65, x / q.width));
}
/// One pixel of a surface; `sx`, `sy` count logical pixels from the corner of the picture.
fn surface_at(q: &Surface, fib: &Fibre, s: f32, sx: f32, sy: f32) -> Px {
    if q.kind == Kind::Christmas && q.part == Part::Scene {
        let mut p = Px::clear();
        let (x, y) = (sx - PAD, sy - PAD);
        if x > -1. && y > -1. && x < q.width + 1. && y < q.height + 1. {
            wood(&mut p, q, x, y, sd(x, y, q.width, q.height, q.radius), s);
        }
        return p;
    }
    if q.kind == Kind::Christmas {
        let paper = Surface { kind: Kind::Paper, ..*q };
        let mut p = surface_at(&paper, fib, s, sx, sy);
        // The colour of a key that is on is given, so it is left as it is.
        let lit = if q.part == Part::Key { q.on.clamp(0., 1.) } else { 0. };
        p.c = snowy(p.c, q.dark, 1. - lit);
        if q.dark {
            // The lamp behind the paper pales the red; this keeps it deep under white words.
            let deep = [0.88, 0.58, 0.60];
            p.c = std::array::from_fn(|i| p.c[i] * mix(1., deep[i], lit));
        }
        return p;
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
        // ---- the painting on the top card ------------------------------------------------
        (Kind::Porcelain, Part::Scene) => {
            let c = if dark {
                m3(fill, [0.62, 0.84, 1.], 0.7)
            } else {
                fill
            };
            p.over(c, waves(q, x, y, d) * if dark { 0.26 } else { 0.36 });
        }
        (Kind::Ink, Part::Scene) => {
            let c = if dark { [1.; 3] } else { [0.08, 0.082, 0.094] };
            p.over(c, hills(q, x, y) * if dark { 0.17 } else { 0.34 });
        }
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
            p.over(
                sc,
                shade(f(x - o1 * 0.35, y - o1) + 1., b1) * if dark { a1 * 2.2 } else { a1 },
            );
            p.over(
                sc,
                shade(f(x, y - 1.2), 1.6) * if dark { 0.7 } else { 0.28 },
            );
            let (y, d) = (y - dn, f(x, y - dn));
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
                    [0.085, 0.10, 0.135],
                    if key {
                        [0.27, 0.295, 0.345]
                    } else {
                        [0.135, 0.145, 0.17]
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
                [0.055, 0.065, 0.09]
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
        (Kind::Glass, Part::Key) => {
            let up = 1. - 0.6 * q.press;
            let k = if small { 0.6 } else { 1. };
            let b = if small { 4.0 } else { 6.5 };
            p.over(
                [0.03, 0.05, 0.14],
                shade(f(x - 1.5 * k, y - 4. * up * k), 6. * k)
                    * (1. - cov(d))
                    * if dark { 0.36 } else { 0.27 },
            );
            // light gathered by the slab lands in its own shadow
            let sp = shade(
                sd(
                    x - q.width * 0.20,
                    y - q.height * 0.80,
                    q.width * 0.70,
                    q.height * 0.26,
                    q.height * 0.13,
                ),
                9. * k,
            ) * (1. - cov(d));
            let cc = m3([1.; 3], m3(fill, [1.; 3], 0.25), on);
            p.over(cc, sp * mix(if dark { 0.14 } else { 0.60 }, 0.75, on));
            let a = cov(d);
            let s = (-d / b).clamp(0., 1.);
            let sl = 1. - s;
            let li = -(g[0] * 0.57 + g[1] * 0.82); // 1 facing the light
            let front = 1. - sm(reach * on - 10., reach * on + 2., td);
            p.over(
                if dark { [0.05, 0.07, 0.12] } else { [1.; 3] },
                a * if dark { 0.22 } else { 0.30 },
            );
            if on > 0. {
                let v = y / q.height;
                let t = m3(fill.map(|c| c * 0.86), m3(fill, [1.; 3], 0.16), v);
                p.over(t, a * front * 0.90);
            }
            p.over(
                if on > 0.5 {
                    fill.map(|c| c * 0.45)
                } else if dark {
                    [0., 0.02, 0.05]
                } else {
                    [0.16, 0.34, 0.42]
                },
                a * sl
                    * sl
                    * (0.5 + 0.5 * li.abs().mul_add(-1., 1.))
                    * if on > 0.5 {
                        0.55
                    } else if dark {
                        0.34
                    } else {
                        0.50
                    },
            ); // long path at the edge: deeper
            let line = sm(0., 0.6, -d) * (1. - sm(0.9, 1.9, -d));
            p.over(
                [1.; 3],
                a * line * (0.16 + 0.84 * li.max(0.).powf(1.3) + 0.62 * (-li).max(0.).powi(2)),
            ); // in at one side, out at the other
            p.over(
                [1.; 3],
                a * sl.powi(2) * (li.max(0.).powi(2) * 0.34 + (-li).max(0.).powi(3) * 0.22),
            );
            if q.glow > 0. {
                p.over(
                    [1.; 3],
                    a * q.glow * 0.62 * (-(td / (q.width * 0.42)).powi(2)).exp(),
                );
            }
        }
        (Kind::Glass, Part::Card) => {
            let a = cov(d);
            p.over(
                [0.03, 0.05, 0.14],
                shade(f(x - 2., y - 8.), 14.) * (1. - a) * if dark { 0.30 } else { 0.16 },
            );
            let li = -(g[0] * 0.57 + g[1] * 0.82);
            let line = sm(0., 0.6, -d) * (1. - sm(0.9, 1.9, -d));
            p.over([1.; 3], a * if dark { 0.055 } else { 0.30 });
            p.over(
                [1.; 3],
                a * line
                    * (0.10 + 0.70 * li.max(0.).powf(1.3) + 0.34 * (-li).max(0.).powi(2))
                    * if dark { 0.55 } else { 1. },
            );
        }
        (Kind::Glass, Part::Well) => {
            let a = cov(d);
            let top = (-g[1] * 0.8 - g[0] * 0.4).max(0.);
            p.over(
                [0.04, 0.07, 0.18],
                a * (if dark { 0.30 } else { 0.09 }
                    + (1. - sm(0., 6., -d)) * top * if dark { 0.35 } else { 0.16 }),
            );
            p.over(
                [1.; 3],
                (1. - ((d + 0.4).abs() / 0.8)).clamp(0., 1.)
                    * (g[1] * 0.8 + g[0] * 0.4).max(0.)
                    * if dark { 0.35 } else { 0.9 },
            );
        }
        // ---- paper: every fibre scatters, so there is no mirror image at all ------------
        (Kind::Paper | Kind::Christmas, _) => {
            let key = q.part == Part::Key;
            let rough = (fbm(gx * 0.21, gy * 0.21, q.seed + 1) - 0.5) * if key { 1.1 } else { 1.3 };
            let d0 = d;
            let fb = fib.at(gx, gy);
            let fbs = fb - fib.at(gx + 2., gy + 2.);
            let cloud = fbm(gx * 0.018, gy * 0.018, 21) - 0.5;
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
                if !(dark && on > 0.4) {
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
                let mut c = if dark {
                    if key {
                        [0.235, 0.188, 0.135]
                    } else {
                        [0.142, 0.112, 0.078]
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
                if !key {
                    // the pine-needle brush leaves streaks of crushed shell
                    let wv = gy + (noise(gx * 0.006, gy * 0.01, 30) - 0.5) * 14.;
                    let st = noise(gx * 0.012, wv * 0.16, 31) * 0.55
                        + noise(gx * 0.02, wv * 0.55, 32) * 0.45;
                    let sp = sm(0.86, 0.97, hash((gx / 1.6) as i32, (gy / 1.6) as i32, 40))
                        * sm(0.52, 0.72, st);
                    c = m3(
                        c,
                        if dark { [0.32, 0.27, 0.21] } else { [1.; 3] },
                        sm(0.45, 0.8, st) * if dark { 0.0 } else { 0.24 },
                    );
                    c = m3(
                        c,
                        if (gx as i32 / 3) % 2 == 0 {
                            [1., 0.93, 0.97]
                        } else {
                            [0.90, 0.98, 1.]
                        },
                        sp * if dark { 0.0 } else { 0.60 },
                    );
                    if !dark {
                        c = c.map(|v| v * (1. - 0.012 * (1. - st)));
                    }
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
            let wd = mix(1.25, 0.45, run) * mix(1., 0.8, 1. - k);
            let ro = d + 2.6 * k + n1 * 1.8 * k;
            let ring = (1. - (ro.abs() - wd * 0.5).max(0.) * 1.7).clamp(0., 1.);
            let dry = sm(0.36, 0.56, noise(run * 90., ro * 2.2, 5) + (1. - run) * 0.5);
            p.over(ink, ring * dry * mix(0.62, 0.34, run) * (1. - on));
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
        (Kind::Ink, _) => {}
    }
    p
}
/// The window ground: unglazed clay, paper, or absorbent paper / the face of an ink stick.
fn ground_at(m: Kind, dark: bool, fib: &Fibre, x: f32, y: f32, u: f32, v: f32) -> Px {
    if m == Kind::Christmas {
        let p = ground_at(Kind::Paper, dark, fib, x, y, u, v);
        return Px { c: snowy(p.c, dark, 1.), ..p };
    }
    let (x, y) = (x * GRAIN, y * GRAIN);
    let g = hash(x as i32, y as i32, 3) - 0.5;
    let cl = fbm(x * 0.012, y * 0.012, 9) - 0.5;
    let fb = fib.at(x, y);
    let c: V = match m {
        Kind::Porcelain => {
            let b: V = if dark {
                [0.066, 0.07, 0.08]
            } else {
                [0.938, 0.943, 0.950]
            };
            b.map(|c| c + g * 0.010 + (0.5 - v) * 0.016)
        }
        Kind::Paper | Kind::Christmas => {
            let b: V = if dark {
                [0.082, 0.062, 0.042]
            } else {
                [0.925, 0.872, 0.79]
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
                m3([0.050, 0.058, 0.074], [0.105, 0.140, 0.200], sh * 0.6).map(|c| c + g * 0.006)
            } else {
                m3([0.925, 0.941, 0.962], [0.980, 0.987, 0.996], sh).map(|c| c + g * 0.004)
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
        Kind::Paper | Kind::Christmas => {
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
            let wd = mix(1.7, 0.5, u) * (0.7 + 0.6 * noise(x * 0.02, 1., seed));
            let a = (1. - ((y - c).abs() - wd * 0.5).max(0.) * 1.2).clamp(0., 1.);
            let dry = sm(
                0.18,
                0.5,
                noise(x * 0.10, y * 0.9, seed + 3) + (1. - u) * 0.55,
            );
            p.over(
                if dark { [0.9; 3] } else { [0.08; 3] },
                a * dry * mix(0.42, 0.22, u) * sm(0., 0.01, u) * sm(1., 0.96, u),
            );
        }
    }
    p
}

pub(crate) fn fibres() -> &'static Fibre {
    static F: OnceLock<Fibre> = OnceLock::new();
    F.get_or_init(|| Fibre::new(120))
}
/// Fills a picture, large ones on several threads.
fn fill(w: u32, h: u32, at: impl Fn(u32, u32) -> Px + Sync) -> SharedPixelBuffer<Rgba8Pixel> {
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(w.max(1), h.max(1));
    let (w, h) = (buf.width(), buf.height());
    let row = |j: u32, line: &mut [Rgba8Pixel]| {
        for (i, o) in line.iter_mut().enumerate() {
            let p = at(i as u32, j);
            let c = |v: f32| (v.clamp(0., 1.) * 255. + 0.5) as u8;
            *o = Rgba8Pixel {
                r: c(p.c[0]),
                g: c(p.c[1]),
                b: c(p.c[2]),
                a: c(p.a),
            };
        }
    };
    let px = buf.make_mut_slice();
    let n = if w * h < 60_000 {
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
    fill(px(q.width), px(q.height), |i, j| {
        surface_at(q, fib, s, (i as f32 + 0.5) / s, (j as f32 + 0.5) / s)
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
    fill(w, h, |i, j| {
        ground_at(
            kind,
            dark,
            fib,
            i as f32 / s,
            j as f32 / s,
            i as f32 / w as f32,
            j as f32 / h as f32,
        )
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
    fn on_takes_the_accent() {
        for k in [Kind::Porcelain, Kind::Glass, Kind::Paper] {
            let b = surface(&key(k, 1.), 2.);
            let p = b.as_slice()[(b.width() * (b.height() * 6 / 10) + b.width() / 2) as usize];
            assert!(p.b as i32 - p.r as i32 > 60, "{k:?} {p:?}");
        }
    }
    #[test]
    fn the_scene_is_drawn_in_porcelain_and_ink_only() {
        for (k, drawn) in [
            (Kind::Porcelain, true),
            (Kind::Glass, false),
            (Kind::Paper, false),
            (Kind::Ink, true),
        ] {
            let q = Surface {
                part: Part::Scene,
                width: 400.,
                height: 98.,
                radius: 18.,
                ..key(k, 0.)
            };
            let b = surface(&q, 1.);
            assert_eq!(b.as_slice().iter().any(|p| p.a > 20), drawn, "{k:?}");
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
