//! Thanh Hoa ware: a lotus scroll in cobalt. The line is drawn first, a wash is run
//! into it afterwards and stops short of the line, so a thin white margin stays.

use super::art::{clear, solid, H};
use crate::material::{fbm, m3, noise, sm, Px, V};
type P = (f32, f32);
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Stem,
    Leaf,
    Petal,
    Pod,
}
struct Sh {
    p: Vec<P>,
    w: f32,
    kind: Kind,
    at: f32,
    span: f32,
    lo: P,
    hi: P,
    id: u32,
    far: f32,
}
fn bez(a: P, c: P, b: P, t: f32) -> P {
    let u = 1. - t;
    (
        u * u * a.0 + 2. * u * t * c.0 + t * t * b.0,
        u * u * a.1 + 2. * u * t * c.1 + t * t * b.1,
    )
}
fn curve(a: P, c: P, b: P, n: usize) -> Vec<P> {
    (0..=n).map(|i| bez(a, c, b, i as f32 / n as f32)).collect()
}
/// Half the width along the spine.
fn wide(k: Kind, u: f32, w: f32) -> f32 {
    match k {
        Kind::Stem => w * (1. - 0.55 * u),
        Kind::Leaf => w * (u.powf(0.55) * (1. - u).powf(0.62) * 2.05).min(1.05),
        Kind::Petal => w * (u.powf(0.62) * (1. - u.powf(2.6)).powf(0.72) * 1.32),
        Kind::Pod => w * (1. - (2. * u - 1.).powi(2)).max(0.).sqrt(),
    }
}
pub struct Scroll(Vec<Sh>);
impl Scroll {
    fn put(&mut self, p: Vec<P>, w: f32, kind: Kind, at: f32, span: f32, far: f32) {
        let m = w + 4.;
        let lo = p
            .iter()
            .fold((9e9, 9e9), |a: P, b| (a.0.min(b.0 - m), a.1.min(b.1 - m)));
        let hi = p
            .iter()
            .fold((-9e9, -9e9), |a: P, b| (a.0.max(b.0 + m), a.1.max(b.1 + m)));
        let id = self.0.len() as u32;
        self.0.push(Sh {
            p,
            w,
            kind,
            at,
            span,
            lo,
            hi,
            id,
            far,
        });
    }
    fn leaf(&mut self, a: P, ang: f32, len: f32, bend: f32, w: f32, at: f32, far: f32) {
        let (s, c) = ang.sin_cos();
        let b = (a.0 + c * len, a.1 + s * len);
        let m = (
            a.0 + c * len * 0.5 - s * bend,
            a.1 + s * len * 0.5 + c * bend,
        );
        self.put(curve(a, m, b, 16), w, Kind::Leaf, at, 0.05, far);
    }
    /// Three lobes that curl one way, as the leaf of the scroll is always drawn.
    fn spray(&mut self, a: P, ang: f32, s: f32, side: f32, at: f32, far: f32) {
        self.leaf(
            a,
            ang - 0.95 * side,
            33. * s,
            11. * side * s,
            7.2 * s,
            at + 0.02,
            far,
        );
        self.leaf(
            a,
            ang + 0.75 * side,
            35. * s,
            -12. * side * s,
            7.4 * s,
            at + 0.03,
            far,
        );
        self.leaf(a, ang, 56. * s, 16. * side * s, 10. * s, at + 0.01, far);
    }
    fn curl(&mut self, a: P, ang: f32, r: f32, side: f32, at: f32, far: f32) {
        let mut p = vec![];
        let (mut x, mut y, mut t) = (a.0, a.1, ang);
        for i in 0..46 {
            p.push((x, y));
            let k = 1. / (r * (1.25 - i as f32 / 46. * 1.02));
            x += t.cos() * r * 0.115;
            y += t.sin() * r * 0.115;
            t += side * k * r * 0.115;
        }
        self.put(p, 2.0, Kind::Stem, at, 0.06, far);
    }
    fn lotus(&mut self, c: P, up: f32, s: f32, at: f32, far: f32) {
        let mut petal = |ang: f32, len: f32, w: f32, bend: f32, base: f32, t: f32| {
            let a = up + ang;
            let (sn, cs) = a.sin_cos();
            let o = (c.0 + cs * base * s, c.1 + sn * base * s);
            let b = (o.0 + cs * len * s, o.1 + sn * len * s);
            let m = (
                o.0 + cs * len * s * 0.5 - sn * bend * s,
                o.1 + sn * len * s * 0.5 + cs * bend * s,
            );
            self.put(curve(o, m, b, 16), w * s, Kind::Petal, at + t, 0.05, far);
        };
        for a in [-1.22f32, 1.22, -0.62, 0.62, 0.] {
            petal(
                a,
                56.,
                13.,
                a.signum() * 7. * (a.abs() > 0.1) as u8 as f32,
                8.,
                0.05,
            );
        }
        for a in [-1.62f32, 1.62, -0.94, 0.94, -0.31, 0.31] {
            petal(a, 44., 12., a.signum() * 8., 5., 0.035);
        }
        for a in [-2.25f32, 2.25] {
            petal(a, 34., 8.5, a.signum() * -13., 5., 0.02);
        }
        petal(-1.30, 30., 10., -6., 2., 0.015);
        petal(1.30, 30., 10., 6., 2., 0.015);
        petal(-0.62, 31., 11., -4., 2., 0.012);
        petal(0.62, 31., 11., 4., 2., 0.012);
        petal(0., 32., 11.5, 0., 1., 0.01);
        let (sn, cs) = up.sin_cos();
        let q = (c.0 + cs * 4. * s, c.1 + sn * 4. * s);
        self.put(
            vec![
                (q.0 + sn * 11. * s, q.1 - cs * 11. * s),
                q,
                (q.0 - sn * 11. * s, q.1 + cs * 11. * s),
            ],
            8. * s,
            Kind::Pod,
            at,
            0.03,
            far,
        );
    }
    pub fn new() -> Self {
        let mut z = Scroll(vec![]);
        // one stem in waves along the foot, a flower in every wave, then up the right side
        let key: [P; 15] = [
            (-30., 452.),
            (22., 398.),
            (96., 372.),
            (172., 404.),
            (222., 456.),
            (292., 482.),
            (362., 454.),
            (410., 402.),
            (478., 378.),
            (548., 404.),
            (598., 452.),
            (664., 470.),
            (722., 424.),
            (742., 352.),
            (726., 286.),
        ];
        let mut p: Vec<P> = vec![];
        for i in 0..key.len() - 1 {
            let g = |j: i32| key[j.clamp(0, key.len() as i32 - 1) as usize];
            let (a, b, c, d) = (
                g(i as i32 - 1),
                g(i as i32),
                g(i as i32 + 1),
                g(i as i32 + 2),
            );
            for s in 0..14 {
                let t = s as f32 / 14.;
                let f = |a: f32, b: f32, c: f32, d: f32| {
                    0.5 * (2. * b
                        + (c - a) * t
                        + (2. * a - 5. * b + 4. * c - d) * t * t
                        + (3. * b - a - 3. * c + d) * t * t * t)
                };
                p.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
            }
        }
        let n = p.len();
        let pi = std::f32::consts::PI;
        p.reverse();
        let p = p;
        z.put(p.clone(), 2.9, Kind::Stem, 0., 0.80, 0.);
        let on = |u: f32| {
            let i = (((1. - u) * n as f32) as usize).clamp(1, n - 1);
            let (a, b) = (p[i], p[i - 1]);
            (a, (b.1 - a.1).atan2(b.0 - a.0))
        };
        for (_, &(u, side, s)) in [
            (0.055f32, 1f32, 0.8f32),
            (0.15, -1., 0.95),
            (0.225, -1., 0.8),
            (0.30, 1., 0.95),
            (0.385, 1., 0.9),
            (0.47, 1., 0.8),
            (0.535, -1., 0.95),
            (0.61, -1., 0.9),
            (0.685, 1., 0.9),
            (0.775, 1., 0.95),
            (0.86, -1., 0.85),
            (0.925, 1., 0.9),
        ]
        .iter()
        .enumerate()
        {
            let (a, t) = on(u);
            z.spray(a, t + side * 0.85, s, side, (1. - u) * 0.80, 0.);
            {
                z.curl(
                    a,
                    t - side * 0.55,
                    15. * s,
                    -side,
                    (1. - u) * 0.80 + 0.01,
                    0.,
                );
            }
        }
        for &(u, c, up, s) in &[
            (0.115f32, (92f32, 446f32), pi * 1.5, 0.92f32),
            (0.345, (292., 420.), pi * 1.5, 1.02),
            (0.565, (474., 452.), pi * 1.5, 0.92),
            (0.765, (664., 408.), pi * 1.5, 0.98),
        ] {
            let (a, _) = on(u);
            let f = (c.0 - up.cos() * 0., c.1 + 6.);
            let m = ((a.0 + f.0) / 2. + 22., (a.1 + f.1) / 2.);
            z.put(
                curve(a, m, f, 14),
                2.4,
                Kind::Stem,
                (1. - u) * 0.80,
                0.03,
                0.,
            );
            z.lotus(c, up, s, (1. - u) * 0.80 + 0.03, 0.);
        }
        let (a, t) = on(0.995);
        z.spray(a, t, 1.05, -1., 0., 0.);
        z.0.sort_by_key(|s| (s.kind != Kind::Stem) as u8);
        z
    }
    /// Colour, cover, and when the brush was here.
    pub fn at(&self, x: f32, y: f32, dark: bool) -> (Px, f32) {
        let mut p = Px { c: [0.; 3], a: 0. };
        let mut when =
            0.52 + 0.46 * ((1. - x / 760.) * 0.8 + 0.2 * fbm(x * 0.02, y * 0.02, 71)).clamp(0., 1.);
        let (gx, gy) = (x * 2., y * 2.);
        let wob = (fbm(gx * 0.05, gy * 0.05, 31) - 0.5) * 1.6;
        let (qx, qy) = (x + wob, y - wob * 0.7);
        let (deep, pale, line): (V, V, V) = if dark {
            ([0.20, 0.36, 0.86], [0.050, 0.085, 0.200], [0.66, 0.79, 1.])
        } else {
            (
                [0.09, 0.23, 0.66],
                [0.955, 0.970, 0.992],
                [0.045, 0.155, 0.520],
            )
        };
        for s in &self.0 {
            if qx < s.lo.0 || qx > s.hi.0 || qy < s.lo.1 || qy > s.hi.1 {
                continue;
            }
            let n = s.p.len();
            let mut b = (9e9f32, 0f32, 0f32);
            for i in 0..n - 1 {
                let (a, c) = (s.p[i], s.p[i + 1]);
                let (dx, dy) = (c.0 - a.0, c.1 - a.1);
                let l2 = (dx * dx + dy * dy).max(1e-4);
                let raw = ((qx - a.0) * dx + (qy - a.1) * dy) / l2;
                let t = raw.clamp(0., 1.);
                let (ex, ey) = (qx - a.0 - dx * t, qy - a.1 - dy * t);
                let q = (ex * ex + ey * ey).sqrt();
                if q < b.0 {
                    b = (
                        q,
                        (i as f32 + t) / (n - 1) as f32,
                        (dx * ey - dy * ex).signum(),
                    );
                }
            }
            let (q, u, side) = b;
            let half = wide(s.kind, u.clamp(0.02, 0.985), s.w);
            let d = q - half;
            if d > 2.4 {
                continue;
            }
            let brush = 0.72 + 0.62 * noise(gx * 0.045, gy * 0.045, 60 + s.id);
            let lw = if s.kind == Kind::Stem {
                0.
            } else {
                0.95 * brush
            };
            let spot = sm(0.70, 0.90, fbm(gx * 0.030, gy * 0.030, 5));
            let ink = m3(line, line.map(|v| v * if dark { 1.05 } else { 0.55 }), spot);
            let cov = 1. - sm(-0.5, 0.6, d - 0.4);
            if s.kind == Kind::Stem {
                p.over(ink, cov * (0.78 + 0.22 * spot));
                if cov > 0.3 {
                    when = 0.48 * (s.at + s.span * u).min(1.);
                }
                continue;
            }
            p.over(pale, cov);
            if cov > 0.5 {
                when = 0.52
                    + 0.46 * (s.at * 0.94 + 0.05 * u + 0.04 * fbm(gx * 0.03, gy * 0.03, 8)).min(1.);
            }
            // the wash stops short of the line; it is deepest at the tip of a petal and on one side of a leaf
            let inn = -d - 2.0 * (0.8 + 0.4 * brush);
            let tone = match s.kind {
                Kind::Petal => 0.16 + 0.74 * sm(0.15, 0.95, u),
                Kind::Leaf => 0.52 + 0.34 * side * sm(0., 0.7, q / half.max(1.)),
                _ => 0.30,
            };
            let run = 0.80 + 0.45 * (fbm(gx * 0.022, gy * 0.022, 40 + s.id) - 0.4);
            let edge = (-(inn.max(0.) / 2.2)).exp() * 0.16;
            p.over(
                m3(deep, line, spot * 0.5),
                sm(-0.4, 0.8, inn)
                    * (tone * run + edge).clamp(0., 0.92)
                    * if dark { 0.80 } else { 0.90 },
            );
            let mut l = 1. - sm(-0.5, 0.6, (d + 0.6).abs() - lw);
            if s.kind == Kind::Leaf {
                l = l
                    .max((1. - sm(-0.4, 0.5, q - 0.55 * brush * (1. - u))) * sm(0.0, 0.1, u) * 0.8);
            }
            if s.kind == Kind::Petal && u > 0.25 && u < 0.86 {
                let v = q / half.max(1.);
                l = l.max(
                    (1. - sm(-0.4, 0.5, ((v - 0.46).abs() * half) - 0.38 * brush))
                        * 0.45
                        * sm(0.25, 0.4, u)
                        * (1. - sm(0.7, 0.86, u)),
                );
            }
            if s.kind == Kind::Pod {
                let g = (((qx * 0.42).fract() - 0.5).powi(2) + ((qy * 0.42).fract() - 0.5).powi(2))
                    .sqrt();
                l = l.max((1. - sm(0.22, 0.34, g)) * sm(1., 3., -d));
            }
            if l > 0.02 {
                p.over(ink, l * 0.95);
                if l > 0.35 {
                    when = 0.48 * (s.at + s.span * u).min(1.);
                }
            }
        }
        // two rings at the foot
        for (yy, w) in [(486f32, 1.5f32), (492., 0.7)] {
            let e = (y + wob * 0.6 - yy).abs() - w * (0.8 + 0.4 * noise(gx * 0.03, 1., 9));
            let l = 1. - sm(-0.4, 0.6, e);
            if l > 0.02 {
                p.over(line, l * 0.85);
                if l > 0.35 {
                    when = 0.48 * (1. - x / 760.);
                }
            }
        }
        (p, when)
    }
}

pub fn ground(dark: bool, clouds: bool) -> impl Fn(f32, f32) -> Px + Sync {
    move |x, y| {
        let gx = x * 2.;
        let gy = y * 2.;
        let n = fbm(gx * 0.006, gy * 0.006, 4) - 0.5;
        let v = y / H;
        let mut p = solid(if dark {
            m3([0.055, 0.085, 0.175], [0.020, 0.032, 0.075], v)
        } else {
            m3(
                [0.985, 0.991, 1.],
                [0.885, 0.922, 0.972],
                v * 0.9 + n * 0.12,
            )
        });
        if !clouds {
            return p;
        }
        p = clear();
        // clouds in cobalt: curls laid over one another, each drawn with one turn of the brush, and a tail of wind
        let (deep, pale): (V, V) = if dark {
            ([0.55, 0.70, 1.], [0.075, 0.125, 0.285])
        } else {
            ([0.13, 0.33, 0.78], [0.930, 0.955, 0.992])
        };
        let wob = (fbm(gx * 0.03, gy * 0.03, 8) - 0.5) * 3.;
        for &(cx, cy, s, a) in &[(424f32, 52f32, 0.56f32, 0.9f32)] {
            let (u, v) = ((x + wob - cx) / s, (y + wob - cy) / s);
            if u.abs() > 190. || v.abs() > 90. {
                continue;
            }
            for (k, &(w, len, dy)) in [(150f32, 62f32, 40f32), (-140., 50., 47.), (104., 40., 54.)]
                .iter()
                .enumerate()
            {
                let t = (u / w).clamp(0., 1.2);
                let e = (v - dy - (t * 5.).sin() * 2.5).abs() - 2.6 * (1. - t / 1.2).powf(0.7);
                if u * w.signum() > 0. && t < 1.2 && v > 44. {
                    p.over(
                        deep,
                        (1. - sm(-0.6, 0.8, e))
                            * a
                            * (0.72 - 0.12 * k as f32)
                            * (0.6 + 0.5 * noise(gx * 0.03, gy * 0.2, 6))
                            * sm(0., 0.10, t),
                    );
                }
                let _ = len;
            }
            for (k, &(lx, ly, lr)) in [
                (-46f32, 2f32, 34f32),
                (48., 4., 36.),
                (2., -24., 44.),
                (-80., 28., 24.),
                (86., 26., 25.),
                (-26., 28., 30.),
                (32., 30., 30.),
            ]
            .iter()
            .enumerate()
            {
                let (q, w) = (u - lx, v - ly);
                let r = (q * q + w * w).sqrt();
                if r > lr + 3. {
                    continue;
                }
                let cov = (1. - sm(-0.8, 0.8, (r - lr) * s)) * (1. - sm(42., 45., v));
                let dir = if lx < 0. { -1. } else { 1. };
                let th = (w.atan2(q * dir) + 0.9).rem_euclid(std::f32::consts::TAU)
                    / std::f32::consts::TAU;
                let wash = sm(0.45, 1., r / lr) * 0.42
                    + (fbm(gx * 0.02, gy * 0.02, 40 + k as u32) - 0.5) * 0.35;
                p.over(
                    m3(
                        pale,
                        deep,
                        wash.clamp(0., 0.6) * if dark { 0.35 } else { 0.5 },
                    ),
                    cov * a,
                );
                let pit = lr * 0.42;
                let e = ((r - (lr - 1.4) + th * pit).rem_euclid(pit) - 0.)
                    .min(pit - (r - (lr - 1.4) + th * pit).rem_euclid(pit));
                let lw = (1.0 + 0.9 * r / lr) * (0.75 + 0.55 * noise(gx * 0.05, gy * 0.05, 12));
                if r > lr * 0.10 {
                    p.over(
                        deep,
                        (1. - sm(-0.5, 0.6, (e - lw) * s))
                            * cov
                            * a
                            * if dark { 0.62 } else { 0.82 },
                    );
                }
            }
        }
        p
    }
}
