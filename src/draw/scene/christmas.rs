//! Christmas: the window is the present, and behind it a village in the snow.

use super::art::clear;
use super::mark::Mark;
use crate::draw::material::{fbm, hash, m3, sd, sm, Px, V};
use crate::draw::wool::{fir, fuzz, knit, yarn};
use std::f32::consts::PI;
/// Knitted cloth over the shape `d`, its colour given for each stitch.
fn cloth(p: &mut Px, cover: f32, col: V, light: f32, deep: f32, x: f32, y: f32) {
    let c = yarn(col.map(|v| v * (1. + fuzz(x * 2., y * 2.) * 0.06)), light, deep);
    p.over(c, cover);
}
fn gold(x: f32, y: f32) -> V {
    let t = 0.5 + 0.5 * ((x * 0.8 + y * 1.1) * 0.012 + fbm(x * 0.02, y * 0.02, 4) * 2.2).sin();
    let g = (hash((x * 2.) as i32, (y * 2.) as i32, 6) - 0.5) * 0.07;
    m3([0.70, 0.45, 0.13], [1., 0.88, 0.56], t).map(|v| v + g)
}
pub fn wrap(q: usize, mark: &Mark) -> impl Fn(f32, f32) -> Px + Sync + '_ {
    move |x, y| {
        let mut p = clear();
        let (cx, cy) = (548., 214.);
        let dx = if q.is_multiple_of(2) { x - cx } else { cx - x };
        let dy = if q < 2 { y - cy } else { cy - y };
        let d = dx.max(dy);
        if d > 24. {
            return p;
        }
        p.over([0.06, 0.02, 0.02], (1. - sm(-15., 15., d - 6.)) * 0.45);
        let cov = 1. - sm(-0.5, 0.5, d);
        let at = knit(x, y, 7.);
        let cloud = 1. + (fbm(x * 0.012, y * 0.012, 9) - 0.5) * 0.30;
        cloth(&mut p, cov, [0.040, 0.235, 0.165].map(|v| v * cloud), at.light, 0.62, x, y);
        // The app's own mark, small and in gold: upright, in slanting rows.
        let (u, v) = (x * 0.906 + y * 0.423, -x * 0.423 + y * 0.906);
        let (i, j) = ((u / 58.).floor(), (v / 58.).floor());
        let (a, b) = (u - i * 58. - 29., v - j * 58. - 29.);
        // Faint where the title stands.
        let (cx, cy) = (x - a * 0.906 + b * 0.423, y - a * 0.423 - b * 0.906);
        let quiet = if cx < 345. && (36. ..132.).contains(&cy) { 0.16 } else { 1. };
        if ((i + j) as i32).rem_euclid(2) == 0 {
            const SIZE: f32 = 0.115;
            let (mx, my) = ((a * 0.906 - b * 0.423) / SIZE + 128., (a * 0.423 + b * 0.906) / SIZE + 128.);
            let e = mark.bars.iter().map(|bar| bar.at(mx, my, 6.).0).fold(f32::MAX, f32::min) * SIZE;
            p.over(gold(x, y), (1. - sm(-0.4, 0.5, e)) * cov * 0.85 * quiet);
        } else {
            let r = (a * a + b * b).sqrt() - 1.6;
            p.over(gold(x, y), (1. - sm(-0.4, 0.5, r)) * cov * 0.7 * quiet);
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
pub fn band(vert: bool) -> impl Fn(f32, f32) -> Px + Sync {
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
pub fn bow() -> impl Fn(f32, f32) -> Px + Sync {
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
pub fn night(b: usize, kind: usize) -> impl Fn(f32, f32) -> Px + Sync {
    // The hill, 0 the farthest; the sky, 0 of `b`, has none.
    let i = b.max(1) - 1;
    let base = [338., 386., 440.][i];
    let top = move |x: f32| {
        base + (fbm(
            x * [0.0042, 0.0050, 0.0055][i] + b as f32 * 3.1,
            0.4,
            90 + b as u32 + kind as u32 * 9,
        ) - 0.5)
            * [150., 120., 80.][i]
    };
    // Fir trees on the winter hills, and all of it counted in stitches.
    let w = [7., 9., 12.][i];
    let row = w * 0.80;
    let firs: Vec<(i32, i32, bool)> = (-1..14)
        .filter(|_| kind != 1 && i < 2)
        .map(|t| {
            let step = [15, 19][i];
            let at = t * step + (hash(t, i as i32, 44) * 6.) as i32 + 3 * i as i32;
            let x = at as f32 * w;
            // Small ones under the words.
            let tall = x > [380., 330.][i] && hash(t, i as i32, 45) > 0.3;
            (at, (top(x) / row) as i32 + 1, tall)
        })
        .collect();
    let filled = move |i: i32, j: i32| {
        top((i as f32 + 0.5) * w) < (j as f32 + 0.5) * row
            || firs.iter().any(|&(at, foot, tall)| fir(tall, i - at, foot - j))
    };
    move |x, y| {
        let mut p = clear();
        let (hi, lo, hill): (V, V, [V; 3]) = if kind == 0 {
            (
                [0.560, 0.760, 0.900],
                [1.000, 0.865, 0.780],
                [
                    [0.620, 0.745, 0.835],
                    [0.300, 0.500, 0.540],
                    [0.965, 0.978, 0.995],
                ],
            )
        } else if kind == 2 {
            (
                [0.022, 0.075, 0.150],
                [0.340, 0.250, 0.400],
                [
                    [0.130, 0.215, 0.340],
                    [0.055, 0.125, 0.185],
                    [0.720, 0.800, 0.930],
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
            p.over(m3(hi, lo, sm(0., 420., y)), 1.);
            if kind != 1 {
                let q = (((x - 560.) / 330.).powi(2) + ((y - 250.) / 250.).powi(2)).sqrt();
                let g = (-(q * 1.35).powi(2)).exp();
                p.over(
                    if kind == 0 {
                        [1., 0.965, 0.880]
                    } else {
                        [0.800, 0.690, 0.740]
                    },
                    g * if kind == 0 { 0.80 } else { 0.62 },
                );
                if kind == 2 {
                    let (i, j) = ((x / 30.).floor(), (y / 30.).floor());
                    let h = hash(i as i32, j as i32, 71);
                    if h > 0.55 && !(x < 420. && y < 270.) {
                        let (sx, sy) = (
                            x - i * 30. - 5. - 20. * hash(i as i32, j as i32, 72),
                            y - j * 30. - 5. - 20. * hash(i as i32, j as i32, 73),
                        );
                        let q = (sx * sx + sy * sy).sqrt();
                        p.over(
                            [1., 0.97, 0.90],
                            (1. - sm(0.4, 0.7 + h * 0.8, q))
                                * (1. - sm(180., 330., y))
                                * (1. - g)
                                * 0.8,
                        );
                    }
                }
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
        let at = knit(x, y, w);
        if filled(at.i, at.j) {
            // Every few rows one of another shade, as when the ball of wool changes.
            let ball = 1. + (hash(at.j / 3, 4, 50 + i as u32) - 0.5) * [0.05, 0.10, 0.025][i];
            // Snow on the tops of the firs: the first stitches under the air.
            let snowy = i < 2 && !filled(at.i, at.j - 1);
            let col = if snowy { m3(hill[i], [0.93, 0.96, 1.], [0.30, 0.42][i]) } else { hill[i].map(|v| v * ball) };
            cloth(&mut p, 1., col, at.light, [0.30, 0.42, 0.26][i], x, y);
        }
        p
    }
}

type P = (f32, f32);
fn bez(a: P, c: P, b: P, t: f32) -> P { let u = 1. - t; (u * u * a.0 + 2. * u * t * c.0 + t * t * b.0, u * u * a.1 + 2. * u * t * c.1 + t * t * b.1) }
/// A cone of cloth along a bent spine: distance, how far along, which side.
fn cone(x: f32, y: f32) -> (f32, f32, f32) { let (a, c, b) = ((67., 56.), (72., 8.), (22., 29.)); let mut best = (1e9, 0., 0.); for i in 0..=48 { let t = i as f32 / 48.; let q = bez(a, c, b, t); let q2 = bez(a, c, b, t + 0.02); let r = 31. * (1. - t).powf(0.85) + 5.5; let (dx, dy) = (x - q.0, y - q.1); let d = (dx * dx + dy * dy).sqrt() - r; if d < best.0 { let (tx, ty) = (q2.0 - q.0, q2.1 - q.1); let l = (tx * tx + ty * ty).sqrt(); best = (d, t, (dx * ty - dy * tx) / l / r); } } (best.0.max(y - 56.), best.1, best.2) }
fn caps(x: f32, y: f32, a: P, b: P, r: f32) -> f32 { let (dx, dy) = (b.0 - a.0, b.1 - a.1); let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0., 1.); ((x - a.0 - dx * t).powi(2) + (y - a.1 - dy * t).powi(2)).sqrt() - r }
fn brim(x: f32, y: f32) -> f32 { caps(x, y, (35., 61.), (99., 55.), 11.5) }
fn pom(x: f32, y: f32) -> f32 { ((x - 21.).powi(2) + (y - 37.).powi(2)).sqrt() - 12.5 }
/// Snow lying on the accent: round above, hanging in lobes below.
fn cap(x: f32, y: f32) -> f32 { let u = (x - 189.5) / 36.; let top = 34. + 6. * u * u + 1.5 * (x * 0.13).sin(); let bot = 50. - 5. * u * u + 6. * (x * 0.23 + 1.2).sin().max(-0.4) + 3. * (x * 0.10).sin(); caps(x, y, (161., 45.), (218., 45.), 11.5).min((top - y).max(y - bot).max((x - 189.5).abs() - 33.)) }
/// A soft thing over `d`, with its shadow; `light` is that of its threads or hair.
fn sheet(p: &mut Px, d: f32, ds: f32, col: V, light: f32, z: f32, sha: f32) {
    p.over([0.05, 0.02, 0.03], (1. - sm(-7., 9., ds)) * sha);
    p.over(yarn(col, light, 0.8), (0.5 - d / z).clamp(0., 1.));
}
/// The hat, and the snow on the accent beside it, in a square 256 wide. `z` is one pixel.
pub fn hat() -> impl Fn(f32, f32, f32) -> Px + Sync {
    move |x, y, z| {
        let mut px = clear();
        let p = &mut px;
        let n = (fbm(x * 0.10, y * 0.10, 5) - 0.5) * 3.;
        let sh = 1. - 0.13 * sm(36., 58., y);
        // Combed wool: tufts, not stitches.
        let tuft = 0.96 + (fbm(x * 0.34, y * 0.34, 8) - 0.5) * 0.34 + fuzz(x * 3., y * 3.) * 0.10;
        let hair = fuzz(x * 2.6, y * 2.6) * 2.2;
        sheet(p, cap(x, y) + n + hair, cap(x - 1., y - 5.) + 2., [0.965 * sh, 0.985 * sh, sh.sqrt()], tuft, z, 0.32);
        let (d, t, s) = cone(x, y);
        let fold = 0.10 * (t * 21. + s * 1.6).sin() * sm(0.12, 0.5, t);
        let v = 1.08 - 0.30 * (s * 0.5 + 0.5) + fold;
        let at = knit(s * 33., t * 92., 5.6);
        sheet(p, d + hair * 0.3, cone(x - 2., y - 6.).0, [0.800 * v, 0.100 * v, 0.080 * v], at.light, z, 0.40);
        let fur = |x: f32, y: f32| (fbm(x * 0.16, y * 0.16, 7) - 0.5) * 6.;
        let white = |d: f32, next: f32| {
            let l = 0.90 + 0.09 * sm(-0.6, 0.8, (next - d) / 5.);
            [1.0 * l, 0.985 * l, 0.955 * l]
        };
        let d = pom(x, y);
        sheet(p, d + fur(x, y) + hair, pom(x - 2., y - 5.), white(d, pom(x + 3., y + 4.)), tuft, z, 0.36);
        let d = brim(x, y);
        sheet(p, d + fur(x + 40., y) + hair, brim(x - 1.5, y - 5.), white(d, brim(x + 3., y + 4.)), tuft, z, 0.42);
        px
    }
}
