//! What a season brings: the present, the red envelope, the lanterns, the moon.

use crate::material::{fbm, hash, m3, noise, sd, sm, Fibre, Px, V};
use std::f32::consts::{PI, TAU};
fn paper(
    p: &mut Px,
    d: f32,
    ds: f32,
    col: V,
    x: f32,
    y: f32,
    fib: &Fibre,
    sha: f32,
    id: f32,
) -> f32 {
    let gx = x * 2.2 + id * 91.;
    let gy = y * 2.2 + id * 57.;
    p.over([0.06, 0.02, 0.02], (1. - sm(-15., 15., ds)) * sha);
    let d = d + (fbm(gx * 0.16, gy * 0.16, 3) - 0.5) * 1.1;
    let f = fib.at(gx, gy);
    let fs = f - fib.at(gx + 2., gy + 2.);
    let cl = fbm(gx * 0.014, gy * 0.014, 9) - 0.5;
    let c = m3(
        col.map(|v| v * (1. + cl * 0.09 + fs * 0.08)),
        [1., 0.93, 0.84],
        f * 0.06,
    );
    let cov = 1. - sm(-0.5, 0.5, d);
    p.over(c, cov);
    p.over(
        [1., 0.95, 0.88],
        (1. - ((d + 1.1).abs() / 1.1)).clamp(0., 1.) * cov * 0.42,
    );
    cov
}
fn gold(x: f32, y: f32) -> V {
    let t = 0.5 + 0.5 * ((x * 0.8 + y * 1.1) * 0.012 + fbm(x * 0.02, y * 0.02, 4) * 2.2).sin();
    let g = (hash((x * 2.) as i32, (y * 2.) as i32, 6) - 0.5) * 0.07;
    m3([0.70, 0.45, 0.13], [1., 0.88, 0.56], t).map(|v| v + g)
}
/// Christmas: the window itself is the present. Four corners of wrapping paper, a ribbon, a bow.
fn wrap(q: usize, fib: &Fibre) -> impl Fn(f32, f32) -> Px + Sync {
    move |x, y| {
        let mut p = clear();
        let (cx, cy) = (548., 214.);
        let dx = if q % 2 == 0 { x - cx } else { cx - x };
        let dy = if q < 2 { y - cy } else { cy - y };
        let d = dx.max(dy);
        if d > 24. {
            return p;
        }
        let cov = paper(
            &mut p,
            d,
            d - 6.,
            [0.035, 0.215, 0.150],
            x,
            y,
            fib,
            0.45,
            q as f32,
        );
        // small key caps with letters' marks, printed in gold, set on a slant
        let (u, v) = (x * 0.906 + y * 0.423, -x * 0.423 + y * 0.906);
        let (i, j) = ((u / 58.).floor(), (v / 58.).floor());
        let (a, b) = (u - i * 58. - 29., v - j * 58. - 29.);
        if ((i + j) as i32).rem_euclid(2) == 0 {
            let e = sd(a + 9.5, b + 9.5, 19., 19., 5.5);
            let ln = 1. - sm(0.5, 1.1, e.abs());
            p.over(gold(x, y), ln * cov * 0.80);
            let ac = ((a * 0.55 + b * 0.83).abs() - 0.9).max((a * 0.83 - b * 0.55).abs() - 4.2);
            p.over(gold(x, y), (1. - sm(-0.3, 0.5, ac)) * cov * 0.85);
        } else {
            let r = (a * a + b * b).sqrt() - 1.6;
            p.over(gold(x, y), (1. - sm(-0.4, 0.5, r)) * cov * 0.7);
        }
        let g = (-(((x * 0.55 + y) - 230.) / 120.).powi(2)).exp();
        p.over([1.; 3], g * 0.07 * cov);
        p
    }
}
fn satin(p: &mut Px, t: f32, along: f32, hw: f32, cov: f32, k: f32) {
    let r: V = [0.80, 0.085, 0.075];
    let s = (t / hw).clamp(-1., 1.);
    let w = (along * 0.012 + s * 0.7).sin() * 0.5 + 0.5;
    let sheen = (-((s + 0.35) / 0.28).powi(2)).exp() * (0.35 + 0.4 * w);
    let thr = (hash((t * 7.) as i32, 3, 5) - 0.5) * 0.05;
    let c = m3(
        r.map(|v| v * (k * (1. - 0.32 * s.abs().powi(3)) + thr)),
        [1., 0.62, 0.52],
        sheen * 0.62 * k,
    );
    p.over(c, cov);
    p.over(
        [1., 0.80, 0.62],
        (1. - ((s.abs() - 0.90) * hw).abs() / 0.9).clamp(0., 1.) * cov * 0.5,
    );
}
fn ribbon(vert: bool) -> impl Fn(f32, f32) -> Px + Sync {
    move |x, y| {
        let mut p = clear();
        let (t, a) = if vert { (x - 548., y) } else { (y - 214., x) };
        let hw = 25.;
        let d = t.abs() - hw;
        p.over([0.; 3], (1. - sm(-9., 11., d - 2.)) * 0.42);
        satin(&mut p, t, a, hw, 1. - sm(-0.4, 0.4, d), 1.);
        p
    }
}
fn bow() -> impl Fn(f32, f32) -> Px + Sync {
    move |x, y| {
        let mut p = clear();
        let (x, y) = (x - 160., y - 130.);
        let tail = |p: &mut Px, sx: f32| {
            let (u, v) = {
                let a: f32 = 1.02;
                let xx = x * sx;
                (xx * a.cos() + y * a.sin(), -xx * a.sin() + y * a.cos())
            };
            let bend = (u * 0.022).sin() * 9.;
            let hw = 13. + u * 0.085;
            let end = 122. - (hw - (v - bend).abs()) * 0.55;
            let d = ((v - bend).abs() - hw).max(u - end).max(-u);
            p.over([0.; 3], (1. - sm(-8., 9., d - 1.)) * 0.36);
            let k = 0.80 + 0.22 * (u * 0.05 + 0.6).sin();
            satin(p, v - bend, u, hw, 1. - sm(-0.5, 0.5, d), k);
        };
        tail(&mut p, 1.);
        tail(&mut p, -1.);
        let lp = |p: &mut Px, sx: f32| {
            let a: f32 = -0.36;
            let xx = x * sx;
            let (u, v) = (xx * a.cos() + y * a.sin(), -xx * a.sin() + y * a.cos());
            let l = 132.;
            let t = (u / l).clamp(0., 1.);
            let hw = 10.
                + 47. * (t * PI * 0.80).sin().max(0.).powf(0.85) * (1. - (t - 0.72).max(0.) * 1.9);
            let d = (v.abs() - hw).max(u - l + (v / 30.).powi(2) * 9.).max(-u);
            p.over([0.; 3], (1. - sm(-10., 12., d - 3.)) * 0.38);
            let cov = 1. - sm(-0.6, 0.6, d);
            let s = v / hw.max(1.);
            let fold = (s * 5.2 + (1. - t) * s * 6.).sin() * (1. - t).powf(0.7);
            let round = (1. - s * s).max(0.).sqrt();
            let li = 0.62
                + 0.42 * (-(s + 0.45) * 0.9 + 0.35).clamp(-0.6, 0.8)
                + fold * 0.20
                + (t - 0.5) * 0.16;
            let mut c: V = [0.80, 0.085, 0.075];
            c = c.map(|q| q * li * (0.72 + 0.34 * round));
            c = m3(
                c,
                [1., 0.60, 0.50],
                ((-((s + 0.42) / 0.16).powi(2)).exp() * (t * PI).sin() * 0.55).clamp(0., 1.),
            );
            p.over(c, cov);
            // the hollow of the loop
            let (hx, hy) = (u - l * 0.80, v + 3.);
            let h = ((hx / 24.).powi(2) + (hy / 23.).powi(2)).sqrt() - 1.;
            p.over([0.27, 0.015, 0.020], (1. - sm(-0.05, 0.05, h)) * cov * 0.96);
            p.over(
                [0.62, 0.06, 0.05],
                (1. - sm(-0.05, 0.05, h)) * cov * sm(-0.2, 0.9, hy / 23.) * 0.75,
            );
            p.over(
                [1., 0.72, 0.60],
                (1. - (h.abs() / 0.055)).clamp(0., 1.) * cov * 0.55,
            );
        };
        lp(&mut p, -1.);
        lp(&mut p, 1.);
        let d = sd(x + 21., y + 19., 42., 38., 13.);
        p.over([0.; 3], (1. - sm(-7., 8., d - 1.)) * 0.45);
        let s = x / 21.;
        let li = 0.95 - 0.30 * s.powi(2) + (s * 7.).sin() * 0.07 - (y / 19.) * 0.12;
        p.over(
            [0.80, 0.085, 0.075].map(|q: f32| q * li),
            1. - sm(-0.5, 0.5, d),
        );
        p.over(
            [1., 0.66, 0.56],
            (-((x + 8.) / 4.).powi(2)).exp() * (1. - sm(-6., 0., d)) * 0.55,
        );
        p
    }
}
/// Five petals round a point, as an outline and a fill.
fn flower(x: f32, y: f32, cx: f32, cy: f32, r: f32, a0: f32) -> f32 {
    let (dx, dy) = (x - cx, y - cy);
    let q = (dx * dx + dy * dy).sqrt();
    let a = dy.atan2(dx) - a0;
    let c = TAU / 5.;
    let b = (a.rem_euclid(c) - c / 2.).abs();
    let rr = r * (0.52 + 0.48 * (1. - (b / (c / 2.)).powf(2.2)));
    q - rr
}
/// Tết: a red envelope with a gold flap.
fn lixi(b: usize, fib: &Fibre) -> impl Fn(f32, f32) -> Px + Sync {
    const FL: [(f32, f32, f32, f32); 9] = [
        (80., 452., 42., 0.3),
        (170., 410., 26., 1.1),
        (36., 372., 20., 0.8),
        (250., 466., 30., 0.1),
        (690., 440., 46., 0.6),
        (610., 474., 26., 0.2),
        (738., 366., 24., 1.4),
        (420., 484., 24., 0.9),
        (120., 330., 13., 0.5),
    ];
    move |x, y| {
        let mut p = clear();
        match b {
            0 => {
                let r = ((x - 548.).powi(2) + (y - 214.).powi(2)).sqrt();
                paper(
                    &mut p,
                    -99.,
                    99.,
                    m3([0.99, 0.78, 0.36], [0.56, 0.055, 0.045], sm(20., 400., r)),
                    x,
                    y,
                    fib,
                    0.,
                    1.,
                );
            }
            1 => {
                // the pocket
                let top = |x: f32| 312. - ((x - 380.) / 380.).abs().powi(16) * 300.;
                let sl = (top(x + 1.) - top(x - 1.)) / 2.;
                let d = (top(x) - y) / (1. + sl * sl).sqrt();
                let cov = paper(
                    &mut p,
                    d,
                    d + 7.,
                    [0.775, 0.070, 0.062],
                    x,
                    y,
                    fib,
                    0.55,
                    2.,
                );
                let g = gold(x, y);
                p.over(g, (1. - sm(0.9, 1.6, (d + 9.).abs())) * cov);
                for &(cx, cy, r, a) in FL.iter() {
                    let e = flower(x, y, cx, cy, r, a);
                    if e > 2. {
                        continue;
                    }
                    p.over(g, (1. - sm(0.6, 1.3, e.abs())) * cov);
                    p.over(g, (1. - sm(-0.6, 0.6, e)) * cov * 0.15);
                    let (dx, dy) = (x - cx, y - cy);
                    let q = (dx * dx + dy * dy).sqrt();
                    let aa = dy.atan2(dx) - a;
                    let st = ((aa * 7.).sin() * 0.5 + 0.5).powf(8.);
                    p.over(
                        g,
                        st * sm(r * 0.10, r * 0.16, q)
                            * (1. - sm(r * 0.40, r * 0.46, q))
                            * cov
                            * 0.95,
                    );
                    p.over(g, (1. - sm(r * 0.08, r * 0.12, q)) * cov);
                }
                let br = 392. + (x * 0.02).sin() * 12. + x * 0.10;
                let _ = br;
            }
            _ => {
                let top = |x: f32| {
                    let u = ((x - 380.) / 380.).abs().min(1.);
                    40. + 320. * (1. - u.powi(16)).max(0.).powf(0.35)
                };
                let e = 1.;
                let sl = (top(x + e) - top(x - e)) / 2.;
                let k = 1. / (1. + sl * sl).sqrt();
                let d = (y - top(x)) * k;
                let ds = (y - 8. - top(x - 3.)) * k;
                let cov = paper(&mut p, d, ds, [0.815, 0.085, 0.070], x, y, fib, 0.55, 3.);
                let g = gold(x, y);
                p.over(g, (1. - sm(0.9, 1.6, (d + 9.).abs())) * cov);
                p.over(g, (1. - sm(0.4, 0.9, (d + 14.).abs())) * cov * 0.8);
                let r = ((x - 380.).powi(2) + (y - 300.).powi(2)).sqrt();
                p.over(
                    [0.05, 0., 0.],
                    (1. - sm(
                        -7.,
                        9.,
                        ((x - 382.).powi(2) + (y - 305.).powi(2)).sqrt() - 39.,
                    )) * cov
                        * 0.4,
                );
                let li = ((x - 380.) * -0.57 + (y - 300.) * -0.82) / 39.;
                let seal = 1.
                    - sm(
                        -0.5,
                        0.5,
                        r - 39. - (((y - 300.).atan2(x - 380.)) * 26.).sin() * 1.1,
                    );
                p.over(g.map(|v| v * (0.92 + 0.12 * li)), seal);
                p.over(
                    [0.45, 0.25, 0.05],
                    (1. - sm(0.5, 1.2, (r - 31.).abs())) * seal * 0.7,
                );
                let e = flower(x, y, 380., 300., 24., 0.94);
                p.over(
                    [0.45, 0.25, 0.05],
                    (1. - sm(0.5, 1.3, e.abs())) * seal * 0.8,
                );
            }
        }
        p
    }
}
/// Mid-autumn: a star lantern of cellophane on a bamboo frame, off and lit.
fn star(lit: bool) -> impl Fn(f32, f32) -> Px + Sync {
    move |x, y| {
        let mut p = clear();
        let (x, y) = (x - 90., y - 92.);
        let r = (x * x + y * y).sqrt();
        let c = TAU / 5.;
        let a = (y.atan2(x) + 1.5708).rem_euclid(c);
        let b = (a - if a > c / 2. { c } else { 0. }).abs();
        let (px, py) = (r * b.cos(), r * b.sin());
        let (ro, ri) = (66f32, 27f32);
        let (tx, ty) = (ri * (c / 2.).cos(), ri * (c / 2.).sin());
        let (ex, ey) = (tx - ro, ty);
        let l = (ex * ex + ey * ey).sqrt();
        let d = -((px - ro) * ey - py * ex) / l * -1.;
        let d = (px - ro) * (ey / l) + py * (-ex / l);
        let ring = (r - 74.).abs() - 1.7;
        if lit {
            p.over(
                [1., 0.52, 0.18],
                (-(r / 52.).powi(2)).exp() * 0.8 * (1. - sm(60., 88., r)),
            );
        }
        let cov = 1. - sm(-0.6, 0.6, d);
        let seg = ((y.atan2(x) + 1.5708) / c).round().rem_euclid(5.) as usize;
        let col: V = [
            [0.93, 0.12, 0.10],
            [0.98, 0.66, 0.10],
            [0.10, 0.60, 0.36],
            [0.93, 0.12, 0.10],
            [0.98, 0.66, 0.10],
        ][seg % 5];
        let side = if a > c / 2. { 0.80 } else { 1.06 };
        let core = (-(r / 40.).powi(2)).exp();
        let c2 = if lit {
            m3(
                col.map(|v| (v * 1.12 + 0.05) * side),
                [1., 0.93, 0.70],
                (core * 0.95).clamp(0., 1.),
            )
        } else {
            col.map(|v| v * 0.40 * side + 0.02)
        };
        p.over(c2, cov * if lit { 0.97 } else { 0.90 });
        let cr = noise(x * 0.10 + y * 0.05, y * 0.12 - x * 0.04, 4);
        p.over(
            [1.; 3],
            sm(0.72, 0.80, cr) * cov * if lit { 0.22 } else { 0.10 },
        );
        let bam: V = if lit {
            [0.52, 0.25, 0.08]
        } else {
            [0.36, 0.25, 0.15]
        };
        p.over(bam, (1. - sm(-0.3, 0.9, d.abs() - 1.2)).clamp(0., 1.));
        p.over(bam, (1. - sm(-0.3, 0.8, ring)).clamp(0., 1.));
        p.over(bam, (1. - sm(0.5, 1.2, py.abs())) * cov * 0.8);
        if y < -72. {
            p.over(bam, 1. - sm(0.4, 1., x.abs()));
        }
        if y > 72. {
            let t = (y - 72.) / 46.;
            let w = 3. + t * 5.;
            let s = sm(-0.2, 0.6, noise(x * 1.2, y * 0.04, 9));
            p.over(
                [0.86, 0.14, 0.10].map(|v: f32| v * if lit { 1. } else { 0.5 }),
                (1. - sm(w - 1., w, x.abs())) * s * (1. - sm(0.9, 1., t)),
            );
        }
        p
    }
}
fn night(b: usize, kind: usize, fib: &Fibre) -> impl Fn(f32, f32) -> Px + Sync {
    move |x, y| {
        let mut p = clear();
        let (hi, lo, hill): (V, V, [V; 3]) = if kind == 0 {
            (
                [0.800, 0.890, 0.915],
                [0.955, 0.965, 0.955],
                [
                    [0.660, 0.800, 0.815],
                    [0.410, 0.610, 0.605],
                    [0.985, 0.988, 0.985],
                ],
            )
        } else {
            (
                [0.050, 0.062, 0.170],
                [0.205, 0.150, 0.330],
                [
                    [0.190, 0.165, 0.360],
                    [0.125, 0.110, 0.260],
                    [0.070, 0.062, 0.165],
                ],
            )
        };
        if b == 0 {
            paper(
                &mut p,
                -99.,
                99.,
                m3(hi, lo, sm(0., 420., y)),
                x,
                y,
                fib,
                0.,
                5.,
            );
            if kind == 0 {
                return p;
            }
            {
                let (i, j) = ((x / 36.).floor(), (y / 36.).floor());
                let h = hash(i as i32, j as i32, 71);
                if h > 0.62 && !(x < 410. && y < 270.) {
                    let (sx, sy) = (
                        x - i * 36. - 6. - 24. * hash(i as i32, j as i32, 72),
                        y - j * 36. - 6. - 24. * hash(i as i32, j as i32, 73),
                    );
                    let q = (sx * sx + sy * sy).sqrt();
                    p.over(
                        [1., 0.97, 0.88],
                        (1. - sm(0.6, 1.0 + h, q)) * (1. - sm(150., 330., y)) * 0.85,
                    );
                }
            }
            return p;
        }
        let i = b - 1;
        let base = [338., 386., 440.][i];
        let top = |x: f32| {
            base + (fbm(
                x * [0.0042, 0.0050, 0.0055][i] + b as f32 * 3.1,
                0.4,
                90 + b as u32 + kind as u32 * 9,
            ) - 0.5)
                * [150., 120., 80.][i]
        };
        let sl = (top(x + 1.) - top(x - 1.)) / 2.;
        let k = 1. / (1. + sl * sl).sqrt();
        // fir trees on the winter hills
        let mut d = (top(x) - y) * k;
        if kind == 0 && i < 2 {
            let step = [58., 84.][i];
            for t in -1..15 {
                let tx = t as f32 * step + hash(t, i as i32, 44) * step * 0.6;
                let calm = if tx < 400. { [0.42, 0.55][i] } else { 1. };
                let h = [236., 168.][i] * calm * (0.62 + 0.55 * hash(t, i as i32, 45));
                let ty = top(tx) + 8.;
                let v = (ty - y) / h;
                if (0. ..1.).contains(&v) {
                    let st = (v * 6.).fract();
                    let w = h * 0.25 * (1. - v) * (0.66 + 0.62 * (1. - st));
                    d = d.min(((x - tx).abs() - w) * 0.8);
                }
            }
        }
        paper(&mut p, d, d + 6., hill[i], x, y, fib, 0.42, b as f32 + 7.);
        p
    }
}
/// The rays by themselves, so that they can turn.
fn rays(x: f32, y: f32) -> Px {
    let mut p = clear();
    let (x, y) = (x - 600., y - 600.);
    let q = (x * x + y * y).sqrt();
    let a = y.atan2(x);
    p.over(
        [1., 0.92, 0.66],
        sm(0.0, 0.10, (a * 14.).sin() - 0.2) * (1. - sm(90., 400., q)) * 0.34
            + (-(q / 120.).powi(2)).exp() * 0.25,
    );
    p
}
/// The moon by itself, so that it can rise: a disc of 188 in a box of 640, the rest is its light.
fn luna(fib: &Fibre) -> impl Fn(f32, f32) -> Px + Sync {
    move |x, y| {
        let mut p = clear();
        let (x, y) = (x - 320., y - 320.);
        let q = (x * x + y * y).sqrt();
        p.over(
            [1., 0.80, 0.46],
            ((-(q / 205.).powi(2)).exp() * 0.52 * sm(318., 210., q)).max(0.),
        );
        mua::moon(&mut p, x, y, 188., 0.5, false, fib);
        p
    }
}
