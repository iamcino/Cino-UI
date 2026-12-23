//! Hills folded from sheets of paper, after Japanese origami.

use super::Look;
use crate::material::{fbm, hash, m3, sm, Fibre, Px, V};
/// Mountains folded from sheets of paper: every peak sends out creases, and each face between two creases has its own light.
const PK: [&[(f32, f32, f32, f32)]; 4] = [
    &[
        (545., 74., 0.92, 0.86),
        (742., 150., 0.8, 0.7),
        (330., 296., 0.62, 0.7),
    ],
    &[
        (438., 262., 0.80, 0.62),
        (668., 196., 0.78, 0.92),
        (150., 352., 0.40, 0.42),
    ],
    &[
        (256., 352., 0.50, 0.44),
        (566., 330., 0.55, 0.62),
        (764., 300., 0.70, 0.6),
        (30., 372., 0.4, 0.42),
    ],
    &[
        (104., 412., 0.36, 0.30),
        (402., 420., 0.32, 0.36),
        (690., 398., 0.40, 0.4),
    ],
];
fn sheet(b: usize, dark: bool, fib: &Fibre) -> impl Fn(f32, f32) -> Px + Sync {
    move |x, y| {
        let mut p = clear();
        let gx = x * 2.2 + b as f32 * 91.;
        let gy = y * 2.2;
        let near = |x: f32| {
            let mut best = (9e9f32, 0usize);
            for (i, q) in PK[b].iter().enumerate() {
                let h = q.1
                    + if x < q.0 {
                        (q.0 - x) * q.2
                    } else {
                        (x - q.0) * q.3
                    };
                if h < best.0 {
                    best = (h, i);
                }
            }
            best
        };
        let (h, i) = near(x);
        let q = PK[b][i];
        let k = if x < q.0 {
            1. / (1. + q.2 * q.2).sqrt()
        } else {
            1. / (1. + q.3 * q.3).sqrt()
        };
        let d = (h - y) * k + (fbm(gx * 0.16, gy * 0.16, 3) - 0.5) * 1.0;
        let ds = (near(x + 5.).0 - y - 9.) * k;
        p.over(
            if dark { [0.; 3] } else { [0.32, 0.12, 0.05] },
            (1. - sm(-16., 16., ds)) * if dark { 0.55 } else { 0.30 },
        );
        let id = 200 + (b * 10 + i) as u32;
        let (u, v) = (x - q.0, (y - q.1).max(0.5));
        let t = u / v;
        let bins = 5.;
        let span = 1. / q.2 + 1. / q.3;
        let a = ((t + 1. / q.2) / span).clamp(0., 0.999) * bins;
        let m = a.floor();
        let j0 = (hash(m as i32, 0, id) - 0.5) * 0.55;
        let j1 = (hash(m as i32 + 1, 0, id) - 0.5) * 0.55;
        let f = a - m;
        let (m, e) = if m > 0. && f < 0.28 + j0 {
            (m - 1., (f - 0.28 - j0).abs())
        } else if f > 0.72 + j1 + 0.28 {
            (m + 1., 0.)
        } else {
            (m, (f - 0.28 - j0).abs())
        };
        // a second crease crosses each face, so it reads as a sheet that was folded and opened again
        let cr = 46. + 70. * hash(m as i32, 2, id) + t * (60. * (hash(m as i32, 3, id) - 0.5));
        let low = (v > cr) as i32;
        let lit = 1.09 - 0.30 * (m / (bins - 1.)) + (hash(m as i32, 5 + low, id) - 0.5) * 0.15;
        let edge = (e * span / bins * v).min((v - cr).abs());
        let col: V = if dark {
            [
                [0.600, 0.265, 0.105],
                [0.395, 0.160, 0.070],
                [0.235, 0.095, 0.048],
                [0.125, 0.055, 0.032],
            ][b]
        } else {
            [
                [0.965, 0.760, 0.585],
                [0.915, 0.545, 0.360],
                [0.760, 0.290, 0.175],
                [0.440, 0.135, 0.090],
            ][b]
        };
        let fb = fib.at(gx, gy);
        let fs = fb - fib.at(gx + 2., gy + 2.);
        let cl = fbm(gx * 0.014, gy * 0.014, 9) - 0.5;
        let mut c = col.map(|w| {
            w * (lit + cl * 0.07 + fs * 0.08 + (hash(gx as i32, gy as i32, 4) - 0.5) * 0.02)
        });
        c = m3(
            c,
            [1., 0.9, 0.78],
            fb * 0.07 + (1. - sm(0., 1.3, edge)) * if dark { 0.10 } else { 0.22 },
        );
        let cov = 1. - sm(-0.5, 0.5, d);
        p.over(c, cov);
        let ln = (1. - ((d + 1.2).abs() / 1.2)).clamp(0., 1.);
        p.over([1., 0.93, 0.84], ln * cov * if dark { 0.35 } else { 0.70 });
        p
    }
}
fn giay_ground(dark: bool, fib: &Fibre) -> impl Fn(f32, f32) -> Px + Sync {
    move |x, y| {
        let gx = x * 2.2;
        let gy = y * 2.2;
        let f = fib.at(gx, gy);
        let fs = f - fib.at(gx + 2., gy + 2.);
        let cl = fbm(gx * 0.010, gy * 0.010, 9) - 0.5;
        let v = y / H;
        let mut c = if dark {
            m3(
                [0.075, 0.045, 0.030],
                [0.50, 0.225, 0.085],
                sm(60., 430., y) * (0.35 + 0.65 * sm(120., 560., x)),
            )
        } else {
            m3([0.982, 0.945, 0.870], [0.985, 0.870, 0.735], v)
        };
        c = c.map(|q| q * (1. + cl * 0.08 + fs * 0.06));
        c = m3(
            c,
            if dark {
                [0.9, 0.55, 0.28]
            } else {
                [0.70, 0.52, 0.36]
            },
            f * 0.12,
        );
        solid(c)
    }
}
