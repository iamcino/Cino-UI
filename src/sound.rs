//! Interface sounds computed from the material, no audio files. Mono, 48 kHz.
//! Behind the opt-in `materials` feature.
//!
//! One score for all four materials: what a sound means comes from its contour, taken from the
//! Vietnamese tones (sac rises, huyen falls, nang drops and stops, hoi dips and rises).
//! What it is made of comes from the material: how it is struck, which modes ring, how fast they die.
use std::f32::consts::{PI, TAU};
/// Samples per second.
pub const RATE: f32 = 48_000.;

/// What happened. In the order of `Material.sound`'s second argument in Slint.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(i32)]
pub enum Cue {
    Press,
    Release,
    On,
    Off,
    Select,
    Step,
    Open,
    Close,
    Vietnamese,
    Mixed,
    English,
    Lift,
    Drop,
    Delete,
    Success,
    Warning,
    Error,
    Notify,
    Update,
}
use crate::material::Kind::{self, *};
use Cue::*;
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }
    fn n(&mut self) -> f32 {
        self.next() * 2. - 1.
    }
}
struct Synth {
    b: Vec<f32>,
    m: Kind,
    r: Rng,
}
/// Band-pass (state variable), centre may move.
struct Band {
    l: f32,
    b: f32,
}
impl Band {
    fn go(&mut self, x: f32, f: f32, q: f32) -> f32 {
        let g = (PI * (f / RATE).min(0.45)).tan();
        let k = 1. / q;
        let h = (x - (k + g) * self.b - self.l) / (1. + g * (k + g));
        let v = g * h + self.b;
        let l = g * v + self.l;
        self.b = g * h + v;
        self.l = g * v + l;
        v * k
    }
}
impl Synth {
    fn at(&mut self, t: f32, dur: f32, mut f: impl FnMut(f32, &mut Rng) -> f32) {
        let i = (t * RATE) as usize;
        let n = (dur * RATE) as usize;
        if self.b.len() < i + n {
            self.b.resize(i + n, 0.);
        }
        for k in 0..n {
            let t = k as f32 / RATE;
            let v = f(t, &mut self.r);
            self.b[i + k] += v;
        }
    }
    /// Struck body. Every mode decays with te = 1 / (pi f tan phi); a longer contact dulls the high modes.
    #[allow(clippy::too_many_arguments)]
    fn modes(
        &mut self,
        t: f32,
        f: f32,
        v: f32,
        set: &[(f32, f32)],
        tan: f32,
        contact: f32,
        hold: f32,
    ) {
        for (i, (r, a)) in set.iter().enumerate() {
            let q = f * r * (1. + self.r.n() * 0.0025);
            if q > 15_000. {
                continue;
            }
            let te = 1. / (PI * q * tan);
            let x = q * contact;
            let a = a * v * self.r.next().mul_add(0.24, 0.88) / (1. + (x * 2.2).powi(2));
            let ph = self.r.next() * 0.6;
            let split = 1. + 0.0028 * (1. + i as f32 * 0.3);
            let dur = (te * 7.).min(hold);
            let up = contact * 0.6;
            self.at(t, dur, |t, _| {
                let e = (-t / te).exp() * (1. - (-t / up).exp()) * (1. - (t / dur).powi(3));
                e * a * ((TAU * q * t + ph).sin() * 0.68 + (TAU * q * split * t).sin() * 0.32)
            });
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn hiss(
        &mut self,
        t: f32,
        dur: f32,
        f0: f32,
        f1: f32,
        q: f32,
        v: f32,
        env: impl Fn(f32) -> f32,
    ) {
        let mut b = Band { l: 0., b: 0. };
        let mut c = Band { l: 0., b: 0. };
        self.at(t, dur, |t, r| {
            let u = t / dur;
            let f = f0 * (f1 / f0).powf(u);
            let x = b.go(r.n(), f, q);
            (x * 0.75 + c.go(x, f * 1.1, q) * 0.6) * v * env(u)
        });
    }
    /// Fibres letting go: many small clicks, few large ones (power law).
    #[allow(clippy::too_many_arguments)]
    fn crackle(&mut self, t: f32, dur: f32, n: usize, lo: f32, hi: f32, v: f32, skew: f32) {
        for _ in 0..n {
            let u = self.r.next().powf(skew);
            let a = (0.03 / (self.r.next() + 0.03)).powf(0.8) * v;
            let f = lo * (hi / lo).powf(self.r.next());
            let te = 0.0005 + 0.0014 * self.r.next();
            let s = if self.r.next() > 0.5 { 1. } else { -1. };
            self.at(t + u * dur, te * 7., |t, _| {
                (-t / te).exp() * (TAU * f * t).sin() * a * s
            });
        }
    }
    /// A bubble closing under a drop: f = f0 (1 + xi b t), damping grows with pitch.
    fn drop(&mut self, t: f32, f: f32, v: f32, xi: f32, damp: f32) {
        let b = (0.13 * f + 0.0072 * f.powf(1.5)) * 0.15 * damp;
        self.at(t, (7. / b).min(0.4), |t, _| {
            let e = (-b * t).exp() * (1. - (-t / 0.0011).exp());
            (TAU * f * (t + 0.5 * xi * b * t * t)).sin() * e * v
        });
    }
    /// A pitched touch.
    fn note(&mut self, t: f32, p: f32, v: f32, ring: f32) {
        match self.m {
            Porcelain => {
                self.modes(
                    t,
                    1174.7 * p,
                    v,
                    &[(1., 1.), (2.66, 0.50), (4.84, 0.26), (7.52, 0.12)],
                    0.0068 / ring,
                    0.00022,
                    0.55 * ring.max(1.),
                );
                self.modes(
                    t,
                    610. * p.sqrt(),
                    v * 0.45,
                    &[(1., 1.), (1.72, 0.4)],
                    0.05,
                    0.0006,
                    0.05,
                );
            }
            Glass => {
                self.modes(
                    t,
                    1318.5 * p,
                    v * 0.9,
                    &[(1., 1.), (2.32, 0.34), (4.25, 0.13), (6.63, 0.04)],
                    0.0030 / ring,
                    0.00042,
                    1.1 * ring.max(0.4),
                );
            }
            Paper => {
                self.modes(
                    t,
                    587.3 * p,
                    v * 1.1,
                    &[(1., 1.), (1.47, 0.55), (2.09, 0.42), (2.56, 0.25)],
                    0.060 / ring.min(1.6),
                    0.00055,
                    0.12,
                );
                self.hiss(t, 0.022, 3200. * p, 2100. * p, 0.8, v * 0.75, |u| {
                    (1. - u).powi(4)
                });
                self.crackle(t, 0.02, 5, 2200., 6000., v * 0.16, 2.);
            }
            Christmas => self.tongue(t, 1046.5 * p, v, 0.4),
            Tet | Cinder => self.zither(t, 587.3 * p, v, 0.5),
            Ink => {
                let d = 1.;
                self.hiss(t, 0.016, 1500., 900., 0.7, v * 0.28, |u| (1. - u).powi(3));
                self.drop(t + 0.004, 880. * p, v * 1.1, 0.10, d / ring.min(1.7));
                self.drop(t + 0.011, 1420. * p, v * 0.22, 0.13, d);
            }
        }
    }
    /// Weight settling: the low, short part.
    fn body(&mut self, t: f32, v: f32) {
        let (f, tan, c) = match self.m {
            Porcelain => (330., 0.075, 0.0009),
            Glass => (420., 0.09, 0.0012),
            Paper => (310., 0.12, 0.0016),
            Ink => (300., 0.15, 0.002),
            Christmas => (310., 0.12, 0.0016),
            Tet | Cinder => (240., 0.09, 0.0010),
        };
        self.modes(t, f, v, &[(1., 1.), (1.9, 0.5), (3.1, 0.22)], tan, c, 0.09);
    }
    /// Something moving over the surface. `up` true: it rises and opens.
    fn air(&mut self, t: f32, dur: f32, up: bool, v: f32) {
        let (a, b) = if up { (0.72, 1.3) } else { (1.3, 0.72) };
        let hump = |u: f32| (PI * u.powf(0.7)).sin().max(0.).powf(1.4);
        match self.m {
            Porcelain => {
                self.hiss(t, dur, 2600. * a, 2600. * b, 3.5, v * 0.55, hump);
                for (r, w) in [(1., 0.10), (2.66, 0.045)] {
                    self.hiss(
                        t,
                        dur,
                        1174.7 * r * a.sqrt(),
                        1174.7 * r * b.sqrt(),
                        38.,
                        v * w * 26.,
                        hump,
                    );
                }
            }
            Glass => {
                for (r, w) in [(1., 1.), (1.5, 0.6), (2.32, 0.4), (3.01, 0.2)] {
                    let f = 1318.5 * r;
                    let g = if up { 0. } else { 1. };
                    self.at(t, dur, |t, _| {
                        let u = t / dur;
                        let e = hump((u * 1.0 + (r - 1.) * 0.10 * (1. - 2. * g)).clamp(0., 1.));
                        (TAU * f * t).sin()
                            * e
                            * v
                            * 0.15
                            * w
                            * (1. + 0.3 * (TAU * (5. + r) * t).sin())
                    });
                }
            }
            Paper | Christmas | Tet | Cinder => {
                self.hiss(t, dur, 2300. * a, 3300. * b, 0.9, v * 0.62, |u| {
                    hump(u) * (0.75 + 0.25 * (u * 61.).sin())
                });
                self.crackle(t, dur * 0.8, 26, 1800., 6500., v * 0.18, 1.);
            }
            Ink => {
                self.hiss(t, dur, 1250. * a, 1500. * b, 1.1, v * 0.85, |u| {
                    (u / 0.18).min(1.).powf(0.8) * (1. - u).powf(0.8)
                });
                self.hiss(
                    t + dur * 0.35,
                    dur * 0.65,
                    3000.,
                    4200.,
                    1.2,
                    v * 0.16,
                    |u| (PI * u).sin() * (0.6 + 0.4 * (u * 90.).sin()),
                );
            }
        }
    }
    /// Little closed bells on a strap: many small beads, never two at once.
    fn jingle(&mut self, t: f32, v: f32, dur: f32, n: usize) {
        for k in 0..n {
            let u = self.r.next().powf(1.7) * dur;
            let f = 3300. + (k % 5) as f32 * 430. + self.r.n() * 130.;
            let a = v * (1. - 0.75 * u / dur) * (0.5 + 0.5 * self.r.next());
            self.ring(t + u, f, a, &[(1., 1., 0.17), (1.48, 0.7, 0.13), (2.09, 0.55, 0.10), (2.72, 0.35, 0.07)], 0.0004);
        }
    }
    /// A music box: a steel tongue over a small wooden box.
    fn tongue(&mut self, t: f32, f: f32, v: f32, d: f32) {
        self.ring(t, f, v, &[(1., 1., d), (2., 0.22, d * 0.6), (4.02, 0.2, d * 0.3), (6.7, 0.09, d * 0.14), (10.3, 0.05, 0.05)], 0.0008);
    }
    /// Modes as ratio, level and the seconds they take to fall by 60 dB.
    fn ring(&mut self, t: f32, f: f32, v: f32, set: &[(f32, f32, f32)], attack: f32) {
        for &(q, a, d) in set.iter().filter(|s| f * s.0 < 17_000.) {
            let ph = self.r.n() * 0.3;
            self.at(t, d, |t, _| {
                (-6.9 * t / d).exp() * (1. - (-t / attack).exp()) * (TAU * f * q * t + ph).sin() * a * v
            });
        }
    }
    /// Christmas: sleigh bells and a music box, in C major.
    fn bells(&mut self, c: Cue) {
        const C: f32 = 1046.5;
        const E: f32 = 1318.5;
        const G: f32 = 1568.;
        let thud = |u: f32| (1. - u).powi(4);
        match c {
            Press => self.jingle(0., 1., 0.05, 5),
            Release => self.jingle(0., 1., 0.04, 3),
            Select => {
                self.tongue(0., G, 1., 0.30);
                self.jingle(0.01, 0.25, 0.04, 3);
            }
            Step => self.tongue(0., C, 1., 0.42),
            On | Vietnamese => {
                self.tongue(0., E, 1., 0.4);
                self.tongue(0.08, G, 1., 0.5);
            }
            Off | Close => {
                self.tongue(0., E, 1., 0.4);
                self.tongue(0.1, 880., 1., 0.5);
            }
            Mixed => {
                self.tongue(0., C, 0.8, 0.35);
                self.tongue(0.08, 1174.7, 0.8, 0.35);
                self.tongue(0.16, G, 1., 0.5);
            }
            English => self.tongue(0., C, 1., 0.5),
            Open => {
                self.jingle(0., 1., 0.13, 12);
                self.jingle(0.21, 1., 0.13, 12);
            }
            Lift => self.jingle(0., 1., 0.16, 12),
            Drop => {
                self.hiss(0., 0.07, 600., 400., 0.7, 1., thud);
                self.jingle(0.01, 0.5, 0.05, 5);
            }
            Delete => {
                self.jingle(0., 0.7, 0.12, 9);
                self.tongue(0.10, 880., 0.8, 0.3);
            }
            Success => {
                for (i, f) in [C, E, G, 2. * C].into_iter().enumerate() {
                    self.tongue(i as f32 * 0.085, f, 0.8 + 0.1 * i as f32, 0.48);
                }
                self.jingle(0.27, 0.34, 0.20, 16);
            }
            Warning => {
                self.tongue(0., G, 0.8, 0.35);
                self.tongue(0.105, C, 0.8, 0.35);
                self.tongue(0.245, E, 1., 0.45);
            }
            Error => {
                self.tongue(0., 659.3, 1., 0.35);
                self.tongue(0.15, 466.2, 1.1, 0.24);
                self.hiss(0.15, 0.04, 500., 350., 0.7, 0.4, thud);
            }
            Notify => {
                self.jingle(0., 0.3, 0.10, 8);
                self.tongue(0.05, C, 0.9, 0.5);
                self.tongue(0.185, G, 1., 0.55);
            }
            Update => {
                self.jingle(0., 0.5, 0.14, 12);
                self.tongue(0.10, C, 0.8, 0.5);
                self.tongue(0.20, 2. * C, 0.9, 0.5);
            }
        }
    }
    /// A string of a zither, plucked, its pitch settling as the hand lets go.
    fn zither(&mut self, t: f32, f: f32, v: f32, d: f32) {
        for h in 1..=8 {
            let q = h as f32;
            let (a, d) = (v / q.powf(1.25), d / (1. + 0.38 * (q - 1.)));
            if f * q > 15_000. {
                break;
            }
            self.at(t, d, |t, _| {
                let bend = 0.0010 * (1. - (-t * 30.).exp());
                (-6.9 * t / d).exp() * (1. - (-t / 0.0009).exp()) * (TAU * f * q * (t - bend * 0.3)).sin() * a
            });
        }
        self.hiss(t, 0.010, 2600., 1800., 0.8, v * 0.35, |u| (1. - u).powi(3));
    }
    /// Knuckles on a lacquered box: a thin shell over dry wood.
    fn tap(&mut self, t: f32, f: f32, v: f32) {
        self.ring(t, f, v, &[(1., 1., 0.085), (2.32, 0.45, 0.055), (4.1, 0.20, 0.035)], 0.0004);
        self.hiss(t, 0.008, 3200., 2200., 0.8, v * 0.5, |u| (1. - u).powi(3));
    }
    /// A palm that polishes: a soft rub that opens.
    fn polish(&mut self, t: f32, dur: f32, v: f32) {
        self.hiss(t, dur, 1900., 3800., 0.8, v, |u| (PI * u).sin().max(0.).powf(1.4));
    }
    /// The drum of the festival, struck in the middle.
    fn drum(&mut self, t: f32, f: f32, v: f32, d: f32) {
        for (q, a, k) in [(1., 1., 1.), (1.59, 0.5, 0.55), (2.14, 0.32, 0.4), (2.65, 0.18, 0.3)] {
            let d = d * k;
            self.at(t, d, |t, _| {
                let glide = t + 0.0092 * (1. - (-t / 0.022).exp());
                (-6.9 * t / d).exp() * (1. - (-t / 0.0012).exp()) * (TAU * f * q * glide).sin() * a * v
            });
        }
        self.hiss(t, 0.04, 1400., 500., 0.6, v * 0.8, |u| (1. - u).powi(3));
    }
    /// Tết: lacquered wood, a zither in five notes, a drum and far firecrackers.
    fn festival(&mut self, c: Cue) {
        const D: f32 = 587.3;
        const E: f32 = 659.3;
        const G: f32 = 784.;
        const A: f32 = 880.;
        match c {
            Press => self.tap(0., 410., 1.),
            Release => self.tap(0., 560., 1.),
            Select => {
                self.tap(0., 520., 0.8);
                self.zither(0.012, A, 0.5, 0.32);
            }
            Step => self.zither(0., G, 1., 0.4),
            On | Vietnamese => {
                self.polish(0., 0.14, 0.5);
                self.zither(0.07, G, 0.8, 0.4);
                self.zither(0.15, 2. * D, 1., 0.5);
            }
            Off | Close => {
                self.zither(0., A, 0.9, 0.4);
                self.zither(0.09, D, 0.9, 0.45);
            }
            Mixed => {
                self.zither(0., D, 0.8, 0.35);
                self.zither(0.075, E, 0.8, 0.35);
                self.zither(0.15, A, 1., 0.5);
            }
            English => self.zither(0., D, 1., 0.5),
            Open => {
                self.polish(0., 0.22, 0.8);
                self.zither(0.14, A, 0.6, 0.45);
            }
            Lift => self.polish(0., 0.18, 1.),
            Drop => {
                self.tap(0., 300., 1.);
                self.tap(0.07, 330., 0.35);
            }
            Delete => {
                self.polish(0., 0.16, 0.7);
                self.zither(0.05, G, 0.6, 0.3);
                self.tap(0.13, 300., 0.8);
            }
            Success => {
                self.drum(0., 92., 0.9, 0.42);
                self.drum(0.14, 98., 0.7, 0.42);
                for (i, f) in [D, G, A, 2. * D].into_iter().enumerate() {
                    self.zither(0.16 + i as f32 * 0.075, f, 0.45 + 0.05 * i as f32, 0.36);
                }
                self.crackle(0.22, 0.42, 26, 900., 4200., 0.22, 0.8);
            }
            Warning => {
                self.zither(0., A, 0.8, 0.35);
                self.zither(0.105, G, 0.8, 0.35);
                self.zither(0.245, 2. * D, 1., 0.45);
            }
            Error => {
                self.drum(0., 110., 1., 0.3);
                self.drum(0.15, 82., 1., 0.34);
                self.tap(0.15, 260., 0.6);
            }
            Notify => {
                self.drum(0., 120., 0.35, 0.25);
                self.zither(0.05, D, 0.9, 0.5);
                self.zither(0.185, A, 1., 0.55);
            }
            Update => {
                self.polish(0., 0.18, 0.6);
                self.zither(0.10, D, 0.8, 0.5);
                self.zither(0.20, 2. * D, 0.9, 0.5);
            }
        }
    }
    /// The crust splits: a click of a few thousandths of a second, and the hollow lump behind it.
    fn split(&mut self, t: f32, pitch: f32, v: f32) {
        let (mut sharp, mut hollow) = (Band { l: 0., b: 0. }, Band { l: 0., b: 0. });
        let near = 0.9 + 0.2 * self.r.next();
        self.at(t, 0.05, |t, r| {
            let burst = r.n() * (-t / 0.0016).exp();
            (sharp.go(burst, 2900. * pitch * near, 1.6) + hollow.go(burst, 760. * pitch * near, 7.) * 2.2) * v
        });
    }
    /// Small splits here and there, fewer and fewer.
    fn splits(&mut self, t: f32, dur: f32, n: usize, v: f32) {
        for _ in 0..n {
            let at = self.r.next().powf(1.6);
            let pitch = 0.8 + 1.5 * self.r.next();
            let how = v * (0.25 + 0.75 * self.r.next()) * (1. - 0.6 * at);
            self.split(t + at * dur, pitch, how);
        }
    }
    /// The fire draws air: low, soft, without an edge.
    fn draught(&mut self, dur: f32, v: f32) {
        let mut b = Band { l: 0., b: 0. };
        self.at(0., dur, |t, r| {
            let swell = (PI * (t / dur).powf(0.7)).sin().powi(2);
            b.go(r.n(), 210. + 120. * swell, 0.9) * swell * v
        });
    }
    /// A warm note, as from an iron stove: a soft start and few overtones.
    fn stove(&mut self, t: f32, step: f32, dur: f32, v: f32) {
        let f = 262. * step;
        self.at(t, dur, |t, _| {
            let e = (1. - (-t / 0.012).exp()) * (-t / (dur * 0.26)).exp() * (1. - (t / dur).powi(3));
            let tone = (TAU * f * t).sin() + 0.34 * (TAU * f * 2. * t).sin() * (-t / 0.09).exp() + 0.12 * (TAU * f * 3.01 * t).sin() * (-t / 0.04).exp();
            tone * e * v
        });
    }
    /// Water on the coal.
    fn quench(&mut self, t: f32, dur: f32, v: f32) {
        let (mut high, mut low) = (Band { l: 0., b: 0. }, Band { l: 0., b: 0. });
        self.at(t, dur, |t, r| {
            let u = t / dur;
            let raw = r.n();
            let e = (u / 0.05).min(1.) * (1. - u).powi(2);
            (high.go(raw, 5200. * 0.28f32.powf(u), 0.8) + 0.7 * low.go(raw, 900. - 500. * u, 1.2)) * e * v
        });
    }
    /// Charcoal: dry splits, a low warm note when it burns well, a hiss when it is put out.
    fn fire(&mut self, c: Cue) {
        match c {
            Press | Select => self.split(0., 1., 1.),
            Release | Step => self.split(0., 1.5, 0.5),
            On | Lift | Open => {
                self.split(0., 0.9, 0.8);
                self.split(0.055, 1.5, 0.5);
                self.draught(0.22, 0.25);
            }
            Off | Drop | Close => {
                self.split(0., 1.2, 0.6);
                self.split(0.06, 0.6, 0.8);
            }
            Delete => {
                self.splits(0., 0.10, 5, 0.6);
                self.quench(0.03, 0.24, 0.35);
            }
            Success | Vietnamese | Mixed | English | Update => {
                self.draught(0.70, 0.45);
                self.splits(0., 0.42, 7, 0.55);
                self.stove(0.02, 1., 0.42, 0.22);
                self.stove(0.13, 1.26, 0.46, 0.24);
                self.stove(0.25, 1.5, 0.52, 0.30);
            }
            Notify => {
                self.split(0., 1., 0.7);
                self.splits(0.05, 0.25, 3, 0.35);
                self.stove(0.02, 1., 0.40, 0.28);
                self.stove(0.16, 1.5, 0.55, 0.34);
            }
            Warning => {
                self.split(0., 1.1, 1.);
                self.stove(0.01, 1.19, 0.30, 0.30);
                self.split(0.13, 0.9, 0.9);
                self.stove(0.14, 1., 0.42, 0.34);
            }
            Error => {
                self.split(0., 0.7, 0.9);
                self.stove(0., 0.84, 0.26, 0.40);
                self.quench(0.07, 0.52, 0.55);
                self.stove(0.12, 0.63, 0.42, 0.46);
            }
        }
    }
    fn play(&mut self, c: Cue) {
        let m = self.m;
        match m {
            Christmas => return self.bells(c),
            Tet => return self.festival(c),
            Cinder => return self.fire(c),
            _ => {}
        }
        match c {
            Press => {
                self.body(0., 0.8);
                self.note(0.001, 1., 0.55, 0.45);
            }
            Release => {
                self.note(0., 1.122, 0.4, 0.4);
            }
            Select => {
                self.note(0., 1.122, 0.6, 0.5);
                self.body(0., 0.25);
            }
            Step => {
                self.note(0., 1.335, 0.35, 0.22);
            }
            On => {
                self.note(0., 1., 0.45, 0.4);
                self.note(0.062, 1.5, 0.7, 0.6);
            }
            Off => {
                self.note(0., 1.335, 0.5, 0.4);
                self.note(0.062, 0.89, 0.55, 0.45);
                self.body(0.062, 0.3);
            }
            Open => {
                self.air(0., 0.20, true, 0.8);
                self.note(0.12, 1.5, 0.28, 0.6);
            }
            Close => {
                self.air(0., 0.15, false, 0.7);
                self.body(0.10, 0.5);
                self.note(0.10, 0.89, 0.16, 0.4);
            }
            Vietnamese => {
                if m == Ink {
                    // written in the order of the hand: down, up, then the acute
                    self.air(0., 0.12, false, 0.9);
                    self.air(0.115, 0.10, true, 0.7);
                    self.note(0.235, 1.5, 0.8, 1.2);
                } else {
                    self.note(0., 1., 0.5, 0.6);
                    self.note(0.075, 1.5, 0.8, 1.1);
                }
            }
            Mixed => {
                self.note(0., 1., 0.55, 0.5);
                self.note(0.075, 1.122, 0.6, 0.6);
                self.note(0.150, 1.5, 0.6, 0.9);
                if m == Ink {
                    self.air(0., 0.13, true, 0.35);
                }
            }
            English => {
                if m == Ink {
                    self.air(0., 0.13, true, 0.55);
                }
                self.note(if m == Ink { 0.12 } else { 0. }, 1., 0.7, 0.8);
            }
            Lift => {
                self.air(0., 0.09, true, 0.6);
                self.note(0., 1.19, 0.22, 0.3);
            }
            Drop => {
                self.body(0., 1.);
                self.note(0., 0.89, 0.4, 0.4);
                if m == Porcelain || m == Glass {
                    self.note(0.055, 0.93, 0.14, 0.3);
                    self.note(0.088, 0.95, 0.06, 0.3);
                }
                if m == Paper {
                    self.hiss(0., 0.06, 1400., 700., 0.7, 0.4, |u| (1. - u).powi(2));
                }
            }
            Delete => match m {
                Paper => {
                    self.hiss(0., 0.24, 1900., 3600., 0.8, 0.4, |u| {
                        (u / 0.1).min(1.) * (1. - u).powf(0.6)
                    });
                    self.crackle(0., 0.23, 150, 1500., 7000., 0.34, 1.);
                } // torn
                Ink => {
                    self.air(0., 0.24, false, 1.);
                    self.body(0.2, 0.2);
                }
                _ => {
                    self.air(0., 0.16, false, 0.6);
                    self.note(0.04, 1.19, 0.35, 0.35);
                    self.note(0.12, 0.79, 0.45, 0.35);
                }
            },
            Success => {
                self.note(0., 1., 0.55, 0.8);
                self.note(0.085, 1.26, 0.6, 0.9);
                self.note(0.170, 1.5, 0.8, 1.5);
                if m == Paper {
                    self.body(0.170, 1.1);
                }
                if m == Ink {
                    self.air(0., 0.17, true, 0.45);
                }
            }
            Warning => {
                self.note(0., 1.19, 0.65, 0.8);
                self.note(0.105, 1., 0.6, 0.7);
                self.note(0.245, 1.335, 0.75, 1.1);
            }
            Error => {
                self.note(0., 0.84, 0.8, 0.45);
                self.body(0., 0.5);
                self.note(0.115, 0.63, 0.85, 0.28);
                self.body(0.115, 1.);
            }
            Notify => {
                if m == Paper {
                    self.air(0., 0.12, true, 0.5);
                }
                if m == Ink {
                    self.air(0., 0.16, true, 0.5);
                }
                let t = if m == Paper || m == Ink { 0.10 } else { 0. };
                self.note(t, 1., 0.7, 1.4);
                self.note(t + 0.135, 1.5, 0.85, 1.9);
            }
            Update => {
                self.air(0., 0.18, true, 0.4);
                self.note(0.10, 1., 0.45, 1.);
                self.note(0.20, 2., 0.55, 1.6);
            }
        }
    }
}
/// How loud each kind is, in dB below full scale (loudest 60 ms, ear-weighted).
fn level(c: Cue) -> f32 {
    match c {
        Step => -39.,
        Release => -38.,
        Press | Select | Lift => -35.,
        On | Off | Drop | Open | Close => -32.5,
        Vietnamese | Mixed | English | Delete => -30.,
        Update | Success => -27.,
        Warning | Error | Notify => -25.,
    }
}
/// The loudest 60 ms, ear-weighted, in dB below full scale.
pub fn loudness(b: &[f32]) -> f32 {
    // high shelf and high pass of BS.1770 at 48 kHz, then the loudest 60 ms
    let bq = |b: &[f32], c: [f32; 5]| {
        let (mut x1, mut x2, mut y1, mut y2) = (0., 0., 0., 0.);
        b.iter()
            .map(|&x| {
                let y = c[0] * x + c[1] * x1 + c[2] * x2 - c[3] * y1 - c[4] * y2;
                x2 = x1;
                x1 = x;
                y2 = y1;
                y1 = y;
                y
            })
            .collect::<Vec<f32>>()
    };
    let k = bq(
        &bq(
            b,
            [
                1.535_124_9,
                -2.691_696_2,
                1.198_392_8,
                -1.690_659_3,
                0.732_480_8,
            ],
        ),
        [1., -2., 1., -1.990_047_5, 0.990_072_3],
    );
    let w = (0.06 * RATE) as usize;
    let mut s = 0f64;
    let mut best = 0f64;
    for i in 0..k.len() {
        s += (k[i] * k[i]) as f64;
        if i >= w {
            s -= (k[i - w] * k[i - w]) as f64;
        }
        best = best.max(s);
    }
    10. * ((best / w as f64) as f32).max(1e-12).log10()
}
/// `variant`: small differences between repeats, so a frequent sound never plays twice the same.
pub fn render(m: Kind, c: Cue, variant: u32) -> Vec<f32> {
    let mut s = Synth {
        b: vec![],
        m,
        r: Rng(0x9E37_79B9 ^ (variant * 7919 + c as u32 * 131 + m as u32 * 17 + 1)),
    };
    s.play(c);
    let dry = s.b.clone();
    s.b.resize(dry.len() + (0.03 * RATE) as usize, 0.);
    for (d, g) in [
        (0.0067, 0.075),
        (0.0113, 0.06),
        (0.0171, 0.045),
        (0.0233, 0.03),
    ] {
        let o = (d * RATE) as usize;
        for (i, v) in dry.iter().enumerate() {
            s.b[i + o] += v * g;
        }
    } // a desk and a near wall
    let mut b = s.b;
    let (mut x1, mut y1) = (0., 0.);
    for v in &mut b {
        let y = *v - x1 + 0.988 * y1;
        x1 = *v;
        y1 = y;
        *v = y;
    }
    if matches!(m, Paper | Ink | Christmas) {
        let soft = if m == Christmas { 9500. } else { 6500. };
        let k = 1. - (-TAU * soft / RATE).exp();
        let mut l = 0.;
        for v in &mut b {
            l += k * (*v - l);
            *v = l;
        }
    } // soft things have no edge to their sound
    let g = 10f32.powf((level(c) - loudness(&b)) / 20.);
    for v in &mut b {
        *v *= g;
    }
    let pk = b.iter().fold(0f32, |a, v| a.max(v.abs()));
    if pk > 0.25 {
        let k = 0.25 / pk;
        b.iter_mut().for_each(|v| *v *= k);
    }
    while b.len() > 480 && b[b.len() - 480..].iter().all(|v| v.abs() < 2.5e-4) {
        let n = b.len() - 240;
        b.truncate(n);
    }
    let n = b.len();
    for i in 0..480.min(n) {
        b[n - 1 - i] *= i as f32 / 480.;
    }
    for (i, s) in b.iter_mut().take(24).enumerate() {
        *s *= i as f32 / 24.;
    }
    b
}

const CUES: [Cue; 19] = [
    Press, Release, On, Off, Select, Step, Open, Close, Vietnamese, Mixed, English, Lift, Drop,
    Delete, Success, Warning, Error, Notify, Update,
];
impl Cue {
    /// The cue at an index, in the order above.
    pub fn from_index(i: i32) -> Option<Self> {
        CUES.get(usize::try_from(i).ok()?).copied()
    }
}
/// A sound as a 16-bit WAV file in memory.
pub fn wav(kind: Kind, cue: Cue, variant: u32) -> Vec<u8> {
    let b = render(kind, cue, variant);
    let n = b.len() as u32 * 2;
    let mut o = Vec::with_capacity(44 + n as usize);
    o.extend(b"RIFF");
    o.extend((36 + n).to_le_bytes());
    o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend((RATE as u32).to_le_bytes());
    o.extend((RATE as u32 * 2).to_le_bytes());
    o.extend(2u16.to_le_bytes());
    o.extend(16u16.to_le_bytes());
    o.extend(b"data");
    o.extend(n.to_le_bytes());
    for v in b {
        o.extend(((v.clamp(-1., 1.) * 32767.) as i16).to_le_bytes());
    }
    o
}
/// Plays a sound and returns at once; a new sound replaces the one before.
/// It goes to the system sounds slider of the Windows volume mixer. Returns
/// false where it cannot play: other systems, or without the `windows` feature.
pub fn play(kind: Kind, cue: Cue) -> bool {
    #[cfg(all(windows, feature = "windows"))]
    {
        use std::{
            collections::HashMap,
            sync::{
                atomic::{AtomicU32, Ordering},
                Mutex,
            },
        };
        use windows_sys::Win32::Media::Audio::{
            PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT, SND_SYSTEM,
        };
        static TURN: AtomicU32 = AtomicU32::new(0);
        type Made = HashMap<(Kind, Cue, u32), &'static [u8]>;
        static MADE: Mutex<Option<Made>> = Mutex::new(None);
        let variant = if matches!(cue, Press | Release | Select | Step) {
            TURN.fetch_add(1, Ordering::Relaxed) % 4
        } else {
            0
        };
        // Windows reads the memory while it plays, so a sound is never freed: one season at a time, at most 155 of them, under 4 MB in all.
        let Ok(mut made) = MADE.lock() else {
            return false;
        };
        let data: &'static [u8] = made
            .get_or_insert_with(HashMap::new)
            .entry((kind, cue, variant))
            .or_insert_with(|| Box::leak(wav(kind, cue, variant).into_boxed_slice()));
        // SAFETY: `data` is a whole WAV file that lives as long as the process.
        let played = unsafe {
            PlaySoundW(
                data.as_ptr().cast(),
                std::ptr::null_mut(),
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT | SND_SYSTEM,
            )
        };
        played != 0
    }
    #[cfg(not(all(windows, feature = "windows")))]
    {
        let _ = (kind, cue);
        false
    }
}
#[doc(hidden)]
pub fn slint_play(kind: i32, cue: i32) {
    if let Some(c) = Cue::from_index(cue) {
        play(Kind::from_index(kind), c);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const KINDS: [Kind; 6] = [Porcelain, Glass, Paper, Ink, Christmas, Tet];
    #[test]
    fn every_sound_is_short_and_never_harsh() {
        for k in KINDS {
            for c in CUES {
                let b = render(k, c, 0);
                assert!(
                    b.iter().all(|v| v.is_finite() && v.abs() <= 0.2501),
                    "{k:?} {c:?}"
                );
                assert!(b.len() < (0.8 * RATE) as usize, "{k:?} {c:?}");
                assert!(b[0].abs() < 1e-3 && b[b.len() - 1].abs() < 1e-3);
                let l = loudness(&b);
                assert!((-41. ..=-24.9).contains(&l), "{k:?} {c:?} {l}");
            }
        }
    }
    #[test]
    fn repeats_differ_and_a_wav_has_its_length() {
        assert_ne!(render(Paper, Press, 0), render(Paper, Press, 1));
        let w = wav(Glass, Notify, 0);
        assert_eq!(
            u32::from_le_bytes([w[40], w[41], w[42], w[43]]) as usize,
            w.len() - 44
        );
    }
    #[test]
    fn indexes_match() {
        for (i, c) in CUES.iter().enumerate() {
            assert_eq!(*c as i32, i as i32);
        }
        assert_eq!(Cue::from_index(19), None);
        assert_eq!(Cue::from_index(-1), None);
    }
}
