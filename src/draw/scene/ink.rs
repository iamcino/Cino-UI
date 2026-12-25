//! Mountains in ink, after Chinese landscape painting: the brush sets the ridge down
//! dark, water pulls the ink towards the foot, mist takes the rest.

use super::art::{clear, solid, H, W};
use crate::draw::material::{fbm, hash, m3, mix, noise, sm, Fibre, Px, V};
const PEAK: [&[(f32, f32, f32)]; 4] = [
    &[
        (620., 236., 118.),
        (486., 120., 90.),
        (748., 176., 80.),
        (330., 74., 120.),
        (90., 92., 110.),
    ],
    &[
        (706., 208., 70.),
        (566., 92., 80.),
        (20., 96., 90.),
        (176., 44., 92.),
    ],
    &[(778., 214., 92.), (650., 84., 66.), (-20., 76., 80.)],
    &[(-20., 34., 90.), (760., 104., 96.), (640., 40., 70.)],
];
const FOOT: [f32; 4] = [330., 392., 446., 520.];
fn crest(b: usize, x: f32) -> f32 {
    let mut h = 0f32;
    for &(c, a, w) in PEAK[b] {
        let u = (x - c) / w;
        let v = a * (-(u.abs().powf(1.25)) * 1.05).exp();
        h = (h * h + v * v).sqrt();
    }
    let s = 80 + b as u32 * 11;
    FOOT[b]
        - h
        - (fbm(x * 0.021, 0.3, s) - 0.5) * (16. + h * 0.20)
        - (noise(x * 0.16, 0.7, s + 3) - 0.5) * (2. + h * 0.022)
}
pub fn mount(b: usize, dark: bool, fib: &Fibre) -> impl Fn(f32, f32) -> Px + Sync + '_ {
    // The ridge is asked for several times by every pixel, so it is looked up. It bends too
    // slowly for a step of a quarter to show.
    const FROM: f32 = -60.;
    let line: Vec<f32> = (0..=((W + 120.) * 4.) as usize).map(|i| crest(b, FROM + i as f32 / 4.)).collect();
    let ridge_at = move |x: f32| {
        let at = ((x - FROM) * 4.).clamp(0., line.len() as f32 - 1.001);
        let i = at as usize;
        mix(line[i], line[i + 1], at - i as f32)
    };
    move |x, y| {
        let mut p = clear();
        let gx = x * 2.2;
        let gy = y * 2.2;
        let s = 80 + b as u32 * 11;
        let bl = (fbm(gx * 0.05, gy * 0.05, s + 2) - 0.5) * 5.;
        let t = ridge_at(x + bl * 0.6);
        let sl = (ridge_at(x + 2.) - ridge_at(x - 2.)) / 4.;
        let d = (y - t) / (1. + sl * sl * 0.5).sqrt() + bl * 0.4;
        if d < -5. || (y - FOOT[b]) > 40. {
            return p;
        }
        let h = (FOOT[b] - t).max(8.);
        let den = [0.22, 0.44, 0.76, 1.0][b];
        let fall = (-(d.max(0.) / (h * 0.52 + 16.)).powf(1.15)).exp();
        let ridge = (-(d.max(0.) / (3.5 + 9. * noise(x * 0.035, 4., s + 6))).powi(2)).exp();
        // the side of a dry brush dragged down the slope, following it
        let along = x - d * (0.55 * sl.signum() + sl * 0.25);
        let cun = noise(
            along * 0.105 + fbm(gx * 0.02, gy * 0.02, 5) * 1.6,
            d * 0.017,
            s + 7,
        );
        let cun = sm(0.50, 0.80, cun) * sm(3., 20., d) * (1. - sm(h * 0.45, h * 0.95, d));
        let dots = if b == 0 {
            0.
        } else {
            let g = 6.5;
            let mut m = 0f32;
            for a in -1..=1 {
                for c in -1..=1 {
                    let (i, j) = ((x / g).floor() as i32 + a, (y / g).floor() as i32 + c);
                    if hash(i, j, s + 21) > 0.66 {
                        let (qx, qy) = (
                            (i as f32 + hash(i, j, s + 22)) * g,
                            (j as f32 + hash(i, j, s + 23)) * g,
                        );
                        let r = 1.1 + 1.5 * hash(i, j, s + 25);
                        let e = (((x - qx) / 1.35).powi(2) + (y - qy).powi(2)).sqrt() - r;
                        // Most dots lie elsewhere, and where the ridge runs is dear to ask.
                        if e >= 0.9 {
                            continue;
                        }
                        let dd = qy - ridge_at(qx);
                        let near = (1. - sm(3., 15. + 12. * noise(qx * 0.03, 2., s + 9), dd))
                            * sm(-3., 1., dd);
                        let grp = sm(0.48, 0.62, noise(qx * 0.026, 5., s + 24));
                        m = m.max((1. - sm(-0.7, 0.9, e)) * near * grp);
                    }
                }
            }
            m
        };
        let wash = 0.70 + 0.70 * (fbm(gx * 0.010, gy * 0.012, s + 5) - 0.42);
        let mist = 1.
            - sm(
                FOOT[b] - 52.,
                FOOT[b] + 16.,
                y + (fbm(x * 0.011, y * 0.03, s + 4) - 0.5) * 60.,
            );
        let a = sm(-1.4, 1.2, d)
            * den
            * mist
            * (fall * wash * 0.92 + ridge * 0.50 + cun * 0.42 + dots * 0.85)
            * (0.93 + 0.14 * fib.at(gx, gy));
        let ink: V = if dark {
            [0.80, 0.83, 0.91]
        } else {
            [0.070, 0.078, 0.098]
        };
        p.over(ink, (a * if dark { 0.60 } else { 1.0 }).clamp(0., 0.97));
        p.over(
            ink,
            sm(-5., 0., d) * (1. - sm(-1., 1., d)) * 0.16 * den * fib.at(gx, gy),
        );
        p
    }
}
/// Where the brush has been: it runs along the ridge, the water follows as the root of time.
pub fn mount_when(b: usize, fib: &Fibre) -> impl Fn(f32, f32) -> f32 + Sync + '_ {
    move |x, y| {
        let d = (y - crest(b, x)).max(0.);
        let run = if b.is_multiple_of(2) { 1. - x / 760. } else { x / 760. };
        run * 0.50
            + (d / 210.).sqrt() * 0.34
            + (fbm(x * 0.045, y * 0.045, 61 + b as u32) - 0.5) * 0.22
            + (fib.at(x * 2.2, y * 2.2) - 0.2) * -0.05
            + 0.04
    }
}
/// A boat, one stroke for the hull and three for the man in it.
pub fn boat(dark: bool) -> impl Fn(f32, f32) -> Px + Sync {
    move |x, y| {
        let mut p = clear();
        let ink: V = if dark {
            [0.86, 0.88, 0.94]
        } else {
            [0.08, 0.085, 0.105]
        };
        let (x, y) = (x - 60., y - 40.);
        let n = (fbm(x * 0.4, y * 0.4, 3) - 0.5) * 1.1;
        let u = x / 40.;
        let mut d = 99f32;
        if u.abs() < 1.05 {
            let c = 5. - 7.5 * u * u;
            let w = 2.8 * (1. - u.abs().powf(3.)).max(0.);
            d = (y - c - 0.6 * w).abs() - w;
        }
        let seg = |a: (f32, f32), b: (f32, f32), r0: f32, r1: f32| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
            ((x - a.0 - dx * t).powi(2) + (y - a.1 - dy * t).powi(2)).sqrt() - mix(r0, r1, t)
        };
        d = d
            .min(seg((14., 3.), (15., -9.), 3.4, 2.0))
            .min(seg((8.5, -11.5), (15.5, -15.5), 0.6, 1.5))
            .min(seg((15.5, -15.5), (22., -11.5), 1.5, 0.6))
            .min(seg((12., -5.), (34., 12.), 0.6, 0.5));
        p.over(
            ink,
            (1. - sm(-0.7, 0.7, d + n)) * if dark { 0.85 } else { 0.92 },
        );
        let q = (y - 15.) / 5.;
        p.over(ink, (-(q * q)).exp() * (-(x / 34.).powi(2)).exp() * 0.20);
        p
    }
}
pub fn ground(dark: bool, fib: &Fibre) -> impl Fn(f32, f32) -> Px + Sync + '_ {
    move |x, y| {
        let gx = x * 2.2;
        let gy = y * 2.2;
        let f = fib.at(gx, gy);
        let cl = fbm(gx * 0.008, gy * 0.008, 9) - 0.5;
        if dark {
            let sh = (-(((x / W - 0.72) * 0.9 + y / H * 0.5 - 0.14) / 0.42).powi(2)).exp();
            solid(
                m3([0.044, 0.045, 0.052], [0.105, 0.108, 0.136], sh * 0.8)
                    .map(|v| v * (1. + cl * 0.10 + f * 0.05)),
            )
        } else {
            solid(
                m3([0.972, 0.966, 0.950], [0.72, 0.70, 0.66], f * 0.13)
                    .map(|v| v * (1. + cl * 0.045)),
            )
        }
    }
}
