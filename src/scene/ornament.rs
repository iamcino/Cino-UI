//! What a season sets on, under or behind a mark: a hat, a banh chung, the full moon.

use crate::material::{fbm, m3, noise, sd, sm, Fibre, Px, V};
type P = (f32, f32);
fn bez(a: P, c: P, b: P, t: f32) -> P {
    let u = 1. - t;
    (
        u * u * a.0 + 2. * u * t * c.0 + t * t * b.0,
        u * u * a.1 + 2. * u * t * c.1 + t * t * b.1,
    )
}
/// A cone of cloth along a bent spine: distance, how far along, which side.
fn cone(x: f32, y: f32) -> (f32, f32, f32) {
    let (a, c, b) = ((67., 56.), (72., 8.), (22., 29.));
    let mut best = (1e9, 0., 0.);
    for i in 0..=48 {
        let t = i as f32 / 48.;
        let q = bez(a, c, b, t);
        let q2 = bez(a, c, b, t + 0.02);
        let r = 31. * (1. - t).powf(0.85) + 5.5;
        let (dx, dy) = (x - q.0, y - q.1);
        let d = (dx * dx + dy * dy).sqrt() - r;
        if d < best.0 {
            let (tx, ty) = (q2.0 - q.0, q2.1 - q.1);
            let l = (tx * tx + ty * ty).sqrt();
            best = (d, t, (dx * ty - dy * tx) / l / r);
        }
    }
    (best.0.max(y - 56.), best.1, best.2)
}
fn caps(x: f32, y: f32, a: P, b: P, r: f32) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
    ((x - a.0 - dx * t).powi(2) + (y - a.1 - dy * t).powi(2)).sqrt() - r
}
fn brim(x: f32, y: f32) -> f32 {
    caps(x, y, (35., 61.), (99., 55.), 11.5)
}
fn pom(x: f32, y: f32) -> f32 {
    ((x - 21.).powi(2) + (y - 37.).powi(2)).sqrt() - 12.5
}
fn sheet(p: &mut Px, d: f32, ds: f32, col: V, x: f32, y: f32, z: f32, fib: &Fibre, sha: f32) {
    p.over([0.05, 0.02, 0.03], (1. - sm(-7., 9., ds)) * sha);
    let (gx, gy) = (x * 2.2 + 300., y * 2.2 + 90.);
    let f = fib.at(gx, gy);
    let fs = f - fib.at(gx + 2., gy + 2.);
    let cl = fbm(gx * 0.014, gy * 0.014, 9) - 0.5;
    let c = col.map(|v| v * (1. + cl * 0.10 + fs * 0.09));
    let cov = (0.5 - d / z).clamp(0., 1.);
    p.over(c, cov);
    p.over(
        [1., 0.96, 0.9],
        (1. - ((d + 1.2).abs() / 1.2)).clamp(0., 1.) * cov * 0.35,
    );
}
fn wear(p: &mut Px, se: u32, mode: u8, x: f32, y: f32, z: f32, fib: &Fibre) {
    let off = mode == 2;
    let (sx, sy) = if mode == 1 {
        (128. + (x - 172.1) / 0.52, 125. + (y - 125.) / 0.52)
    } else {
        (x, y)
    };
    let sz = if mode == 1 { z / 0.52 } else { z };
    let (x, y, z) = match mode {
        2 => ((x - 26.) * 1.10, (y - 1.) * 1.10, z),
        1 => (67. + (x - 55.) / 0.70, 58. + (y - 86.) / 0.70, z / 0.70),
        _ => (x, y, z),
    };
    let q = |c: V| {
        if off {
            let g = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15;
            m3(c, [g; 3], 0.35)
        } else {
            c
        }
    };
    match se {
        1 => {
            if !off {
                let (x, y) = (sx, sy);
                let n = (fbm(x * 0.10, y * 0.10, 5) - 0.5) * 3.;
                let d = cap(x, y) + n;
                let sh = 1. - 0.13 * sm(36., 58., y);
                sheet(
                    p,
                    d,
                    cap(x - 1., y - 5.) + 2.,
                    [0.965 * sh, 0.985 * sh, 1.0 * sh.sqrt()],
                    x,
                    y,
                    sz,
                    fib,
                    0.32,
                );
            }
            let (d, t, s) = cone(x, y);
            let b = cone(x - 2., y - 6.).0;
            let fold = 0.10 * (t * 21. + s * 1.6).sin() * sm(0.12, 0.5, t);
            let v = 1.08 - 0.30 * (s * 0.5 + 0.5) + fold;
            sheet(
                p,
                d,
                b,
                q([0.820 * v, 0.105 * v, 0.085 * v]),
                x,
                y,
                z,
                fib,
                0.40,
            );
            let fu = |x: f32, y: f32| (fbm(x * 0.16, y * 0.16, 7) - 0.5) * 6.;
            let li = |d: f32, x: f32, y: f32, f: &dyn Fn(f32, f32) -> f32| {
                0.90 + 0.09 * sm(-0.6, 0.8, (f(x + 3., y + 4.) - d) / 5.)
            };
            let w: V = [1.0, 0.985, 0.955];
            let d = pom(x, y);
            let l = li(d, x, y, &pom);
            sheet(
                p,
                d + fu(x, y),
                pom(x - 2., y - 5.),
                w.map(|v| v * l),
                x,
                y,
                z,
                fib,
                0.36,
            );
            let d = brim(x, y);
            let l = li(d, x, y, &brim);
            sheet(
                p,
                d + fu(x + 40., y),
                brim(x - 1.5, y - 5.),
                w.map(|v| v * l),
                x,
                y,
                z,
                fib,
                0.42,
            );
        }
        _ => {}
    }
}
/// A square sticky-rice cake in dong leaves: top seen from a little above, front below, tied twice each way with bamboo.
fn cake(p: &mut Px, x: f32, y: f32, z: f32, off: bool, fib: &Fibre) {
    let q = |c: V| {
        if off {
            let g = c[0] * 0.3 + c[1] * 0.6 + c[2] * 0.1;
            m3(c, [g; 3], 0.55)
        } else {
            c
        }
    };
    const X0: f32 = 34.;
    const X1: f32 = 222.;
    const T: f32 = 158.;
    const F: f32 = 187.;
    const B: f32 = 243.;
    const IN: f32 = 21.;
    let round =
        |x: f32, y: f32, l: f32, t: f32, r: f32, b: f32, k: f32| sd(x - l, y - t, r - l, b - t, k);
    let w = (noise(x * 0.09, y * 0.09, 13) - 0.5) * 2.2;
    let y = y + w;
    let ins = |y: f32| IN * ((F - y) / (F - T)).clamp(0., 1.);
    let side = |x: f32, y: f32| (X0 + ins(y) - x).max(x - X1 + ins(y)) * 0.86;
    let all = |x: f32, y: f32| {
        let f = round(x, y, X0, F - 12., X1, B, 9.);
        let t = side(x, y).max(T - y).max(y - F - 4.);
        f.min(t)
    };
    let d = all(x, y);
    p.over(
        [0.03, 0.05, 0.02],
        (1. - sm(-3., 14., round(x - 2., y - 8., X0, F, X1, B, 14.))) * 0.42,
    );
    let cov = (0.5 - d / z).clamp(0., 1.);
    if cov <= 0. {
        return;
    }
    let top = y < F;
    let u = if top {
        (x - 128.) / ((X1 - X0) / 2. - ins(y))
    } else {
        (x - 128.) / ((X1 - X0) / 2.)
    };
    // leaves: long veins, laid across on top and folded over the front
    let (a, b) = if top {
        (u * 94., (y - T) * 2.6)
    } else {
        (x, y)
    };
    let vein = noise(b * 0.55 + a * 0.02, a * 0.012, 21);
    let leaf = fbm(a * 0.03, b * 0.05, 22);
    let c: V = if top {
        [0.420, 0.560, 0.215]
    } else {
        [0.225, 0.385, 0.130]
    };
    let lit = 0.86
        + 0.26 * leaf
        + (vein - 0.5) * 0.24
        + if top {
            0.10 * sm(0.8, -0.8, u)
        } else {
            0.10 - 0.34 * sm(F, B, y)
        };
    let fold = if top {
        0.
    } else {
        (1. - ((x - 128. - (y - F) * 0.9).abs() / 1.2)).clamp(0., 1.) * sm(F, F + 6., y) * 0.35
    };
    p.over(q(c.map(|v| v * lit)), cov);
    p.over([0.05, 0.12, 0.03], fold * cov);
    p.over(
        [0.93, 1., 0.72],
        (1. - ((y - F).abs() / 1.6)).clamp(0., 1.) * cov * 0.42,
    );
    p.over(
        [1., 1., 0.8],
        (1. - ((d + 1.2).abs() / 1.3)).clamp(0., 1.) * cov * 0.22,
    );
    // the ties
    let tie = |p: &mut Px, e: f32, sh: f32, t: f32| {
        p.over([0.04, 0.07, 0.02], (1. - sm(-1., 4., sh)) * cov * 0.45);
        let k = (0.5 - e / z).clamp(0., 1.) * cov;
        p.over(q([0.930 * t, 0.850 * t, 0.560 * t]), k);
    };
    let hw = 3.6;
    if top {
        let v = (y - T) / (F - T);
        for g in [0.26f32, 0.74] {
            let e = ((v - g) * (F - T)).abs() - hw * 0.55;
            tie(p, e, e - 0.5, 0.94);
        }
    }
    for g in [-0.40f32, 0.40] {
        let e = ((u - g) * 94.).abs() - hw;
        tie(
            p,
            e,
            ((u - g) * 94. - 1.5).abs() - hw,
            if top { 1.04 } else { 0.90 - 0.18 * sm(F, B, y) },
        );
    }
    if !top {
        let e = (y - (F + B) / 2. - 1.).abs() - hw;
        tie(p, e, (y - (F + B) / 2. - 3.).abs() - hw, 0.90);
    }
}
/// The full moon: warm paper, lit from the upper left, with the soft grey seas.
pub fn moon(p: &mut Px, x: f32, y: f32, r: f32, z: f32, pale: bool, fib: &Fibre) {
    let q = (x * x + y * y).sqrt();
    if q > r + 24. {
        return;
    }
    let (u, v) = (x / r, y / r);
    let sea = sm(0.50, 0.66, fbm(u * 1.5 + 4.3, v * 1.5 + 1.7, 23));
    let li = sm(1.3, -0.9, u * 0.57 + v * 0.82);
    let c = m3([0.985, 0.760, 0.375], [1., 0.940, 0.740], li);
    let c = m3(c, [0.900, 0.640, 0.300], sea * 0.30);
    let c = m3(c, [1., 0.97, 0.86], sm(0.93, 1., q / r) * 0.5 * li);
    let c = if pale {
        let g = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15;
        m3([g * 0.985, g * 0.99, g * 1.02], c, 0.12)
    } else {
        c
    };
    sheet(
        p,
        q - r,
        ((x - 1.5).powi(2) + (y - 5.).powi(2)).sqrt() - r,
        c,
        x,
        y,
        z,
        fib,
        0.30,
    );
}
