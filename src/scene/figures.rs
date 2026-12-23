//! The figures that move through a scene: the crane, the geese, the sleigh.

use super::shape::{bend, hex, Place, Shapes};
use super::sleigh::{FRONT, SANTA, SLEIGH};
use super::{mix, smooth};
use std::f32::consts::TAU;

type P = [f32; 2];

fn chance(n: f32) -> f32 {
    let v = (n * 127.1).sin() * 43758.547;
    v - v.floor()
}

// ---- The crane ----

type Face = [(f32, f32); 3];
const fn square(k: f32) -> [Face; 9] {
    let a = 36. * k;
    let (l, r) = ((-a, 0.), (a, 0.));
    let (o, u, d) = ((0., 0.), (0., -a), (0., a));
    [
        [l, o, u],
        [r, o, u],
        [l, o, d],
        [o, r, d],
        [(4. * k, 18. * k), (18. * k, 18. * k), d],
        [l, o, d],
        [r, o, d],
        [l, o, u],
        [r, o, u],
    ]
}
/// Far wing, tail, neck, head, body, near wing.
const STEPS: [[Face; 9]; 5] = [
    square(1.75),
    square(1.),
    [
        [(-20., 2.), (0., 2.), (0., -60.)],
        [(20., 2.), (0., 2.), (0., -60.)],
        [(-19., 0.), (0., 3.), (-5., 56.)],
        [(0., 3.), (19., 0.), (5., 56.)],
        [(4., 34.), (11., 30.), (5., 56.)],
        [(-20., 0.), (0., 0.), (0., 22.)],
        [(20., 0.), (0., 0.), (0., 22.)],
        [(-20., 2.), (0., 4.), (0., -62.)],
        [(20., 2.), (0., 4.), (0., -62.)],
    ],
    [
        [(-14., 0.), (6., 2.), (10., -56.)],
        [(22., 0.), (6., 2.), (10., -56.)],
        [(-17., 14.), (-4., 3.), (-58., -34.)],
        [(5., 4.), (17., 15.), (52., -40.)],
        [(52., -40.), (45., -32.), (68., -28.)],
        [(-22., 0.), (2., 4.), (0., 26.)],
        [(24., 0.), (2., 4.), (0., 26.)],
        [(-20., 2.), (2., 6.), (-2., -58.)],
        [(22., 2.), (2., 6.), (-2., -58.)],
    ],
    [
        [(-10., 0.), (8., 2.), (42., -60.)],
        [(24., 0.), (8., 2.), (42., -60.)],
        [(-17., 14.), (-4., 3.), (-60., -30.)],
        [(5., 4.), (17., 15.), (54., -36.)],
        [(54., -36.), (47., -28.), (70., -24.)],
        [(-22., 0.), (2., 4.), (0., 26.)],
        [(24., 0.), (2., 4.), (0., 26.)],
        [(-20., 2.), (4., 7.), (-44., -56.)],
        [(22., 2.), (4., 7.), (-44., -56.)],
    ],
];
/// How much light each face gets at each step.
const LIGHT: [[f32; 9]; 5] = [
    [0.97; 9],
    [0.90, 0.84, 0.93, 0.82, 0.82, 0.93, 0.82, 1., 0.90],
    [0.86, 0.80, 0.88, 0.78, 0.74, 0.95, 0.84, 1., 0.88],
    [0.80, 0.72, 0.86, 0.80, 0.70, 0.96, 0.80, 1., 0.86],
    [0.82, 0.74, 0.88, 0.82, 0.70, 0.97, 0.78, 1., 0.88],
];

/// A crane folded from one square: `step` 0 is the flat sheet, 4 spread wings.
pub(crate) fn crane(out: &mut Shapes, place: &Place, step: f32, colour: [f32; 3]) {
    let step = step.clamp(0.0, 4.0);
    let i = (step as usize).min(3);
    let f = step - i as f32;
    for n in 0..9 {
        let light = mix(LIGHT[i][n], LIGHT[i + 1][n], f);
        let face: [P; 3] = std::array::from_fn(|k| {
            let (a, b) = (STEPS[i][n][k], STEPS[i + 1][n][k]);
            [mix(a.0, b.0, f), mix(a.1, b.1, f)]
        });
        out.polygon(place, &face, colour.map(|c| c * light));
    }
    // The creases, before the first fold.
    let marks = 1.0 - step * 1.6;
    if marks > 0.0 {
        let k = 36.0 * (1.75 - 0.75 * step);
        let h = k / 2.0;
        let faint = Place {
            alpha: place.alpha * marks * 0.38,
            ..*place
        };
        for (a, b) in [([-k, 0.0], [k, 0.0]), ([0.0, -k], [0.0, k]), ([-h, -h], [h, h]), ([h, -h], [-h, h])] {
            for d in 0..8 {
                let at = |t: f32| [mix(a[0], b[0], t), mix(a[1], b[1], t)];
                let t = d as f32 / 8.0;
                out.line(&faint, &[at(t), at(t + 0.075)], 1.0, hex(0xb57150));
            }
        }
    }
}

// ---- The river ----

/// Seven geese in a line and the rings behind a boat. `p` 0..1; `boat` is where
/// the boat is and how much of it shows.
pub(crate) fn river(out: &mut Shapes, p: f32, boat: (f32, f32), alpha: f32, dark: bool) {
    if p <= 0.0 {
        return;
    }
    let ink = if dark { hex(0xe2e6f0) } else { hex(0x14161c) };
    for i in 0..7 {
        let n = i as f32 - 3.0;
        let q = smooth((p - n.abs() * 0.035) / 0.92);
        if q <= 0.0 {
            continue;
        }
        let r = 1.0 - q;
        let x = r * r * -60.0
            + 2.0 * r * q * 400.0
            + q * q * (430.0 - n.abs() * 17.0 + if n > 0.0 { 6.0 } else { 0.0 });
        let y = r * r * 330.0
            + 2.0 * r * q * 340.0
            + q * q * (60.0 + n * 12.0 * if n > 0.0 { 1.0 } else { 0.55 } + n.abs() * 3.0);
        let place = Place {
            at: [x, y],
            size: (0.62 + 0.10 * (i as f32 * 5.0).sin()) * (0.7 + 0.3 * q),
            alpha: 0.82 * (q * 5.0).min(1.0) * alpha,
            turn: 0.0,
        };
        let f = (p * 54.0 + i as f32 * 1.4).sin() * (1.0 - smooth((p - 0.8) / 0.2)) + 0.35;
        let h = 9.0 * f;
        let mut stroke = |a: P, c: P, b: P, w: f32| {
            let mut line = bend(a, [c[0], c[1] - w * 0.5], b, 5);
            line.extend(bend(b, [c[0], c[1] + w], a, 5).into_iter().skip(1).take(4));
            out.soft(&place, &line, ink, 0.5);
        };
        stroke([0.0, 0.0], [-7.0, -h - 3.0], [-15.0, -h * 0.5 + 2.0], 3.0);
        stroke([0.0, 0.0], [7.0, -h - 3.0], [15.0, -h * 0.5 + 2.0], 3.0);
        stroke([-3.0, 1.0], [1.0, 2.0], [7.0, 0.0], 2.6);
    }
    let (x, shown) = boat;
    for i in 0..5 {
        let s = (p * 3.2 + i as f32 / 5.0).fract();
        let place = Place {
            alpha: (1.0 - s) * 0.36 * shown * alpha,
            ..Place::HOME
        };
        let line: Vec<P> = (0..=14)
            .map(|k| {
                let a = mix(0.15, 2.99, k as f32 / 14.0);
                [
                    x + 282.0 - s * 46.0 + (22.0 + s * 46.0) * a.cos(),
                    421.0 + s * 9.0 + (2.0 + s * 4.5) * a.sin(),
                ]
            })
            .collect();
        out.line(&place, &line, 1.1 * (1.0 - s) + 0.3, ink);
    }
}

// ---- Christmas ----

fn faces(out: &mut Shapes, place: &Place, list: &[(u32, &[P])]) {
    for (colour, points) in list {
        out.polygon(place, points, hex(*colour));
    }
}

fn bar(out: &mut Shapes, place: &Place, a: P, b: P, wa: f32, wb: f32, colour: u32) {
    let len = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-4);
    let n = [(a[1] - b[1]) / len, (b[0] - a[0]) / len];
    let at = |p: P, w: f32| [p[0] + n[0] * w, p[1] + n[1] * w];
    out.polygon(place, &[at(a, wa), at(b, wb), at(b, -wb), at(a, -wa)], hex(colour));
}

/// Hip, knee, hoof. The angles are of the thigh and the shin, from straight down.
fn leg(out: &mut Shapes, place: &Place, hip: P, thigh: f32, shin: f32, colour: [u32; 2]) {
    let go = |p: P, a: f32, l: f32| [p[0] + a.sin() * l, p[1] + a.cos() * l];
    let knee = go(hip, thigh, 21.0);
    let foot = go(knee, shin, 21.0);
    bar(out, place, hip, knee, 6.6, 3.2, colour[0]);
    bar(out, place, knee, foot, 3.0, 1.9, colour[1]);
    bar(out, place, foot, go(foot, shin, 6.0), 2.3, 2.9, 0x2a1a16);
}

fn deer(out: &mut Shapes, place: &Place, t: f32, run: f32, leader: bool) {
    let (s, c) = t.sin_cos();
    let a = |moving: f32, still: f32| moving * run + still * (1.0 - run);
    let far = [0x5b3626, 0x4a2b1f];
    let near = [0x8b5a3c, 0x6f452e];
    leg(out, place, [-28.0, 4.0], a(-0.55 + 0.65 * s, -0.10), a(-1.15 + 0.55 * c, 0.02), far);
    leg(out, place, [24.0, 6.0], a(0.75 - 0.60 * s, 0.10), a(0.05 - 0.76 * c, -0.02), far);
    let trunk: [(u32, &[P]); 8] = [
        (0xf0dfc6, &[[-40.0, -12.0], [-55.0, -22.0], [-45.0, -2.0]]),
        (0x8f5d3f, &[[-42.0, -10.0], [-26.0, -20.0], [4.0, -19.0], [26.0, -22.0], [36.0, -6.0], [24.0, 14.0], [-14.0, 11.0], [-36.0, 12.0]]),
        (0xab7450, &[[-42.0, -10.0], [-26.0, -20.0], [4.0, -19.0], [26.0, -22.0], [8.0, -8.0], [-22.0, -8.0]]),
        (0x6b422c, &[[-36.0, 12.0], [-14.0, 11.0], [24.0, 14.0], [8.0, 5.0], [-20.0, 3.0]]),
        (0x9a6545, &[[10.0, -20.0], [34.0, -52.0], [50.0, -42.0], [38.0, 2.0], [26.0, 12.0]]),
        (0xeedcc2, &[[50.0, -42.0], [38.0, 2.0], [26.0, 12.0], [36.0, -22.0]]),
        (0xb47c56, &[[10.0, -20.0], [34.0, -52.0], [36.0, -22.0]]),
        (0x7a4c33, &[[36.0, -54.0], [24.0, -62.0], [41.0, -60.0]]),
    ];
    faces(out, place, &trunk[..7]);
    let antler = |out: &mut Shapes, x: f32, y: f32, k: f32, colour: u32| {
        for (a, b, wa, wb) in [
            ([0.0, 0.0], [-9.0, -19.0], 2.2, 1.9),
            ([-9.0, -19.0], [-4.0, -37.0], 1.9, 1.2),
            ([-9.0, -19.0], [-22.0, -30.0], 1.7, 0.9),
            ([-3.0, -9.0], [10.0, -20.0], 1.6, 0.9),
            ([-6.0, -28.0], [6.0, -36.0], 1.4, 0.8),
        ] {
            let at = |p: P| [x + p[0] * k, y + p[1]];
            bar(out, place, at(a), at(b), wa, wb, colour);
        }
    };
    antler(out, 47.0, -56.0, 0.8, 0xc9a572);
    faces(out, place, &trunk[7..]);
    faces(
        out,
        place,
        &[
            (0xa26c4a, &[[33.0, -52.0], [42.0, -62.0], [56.0, -60.0], [78.0, -43.0], [78.0, -36.0], [70.0, -33.0], [48.0, -38.0]]),
            (0xbd865e, &[[42.0, -62.0], [56.0, -60.0], [78.0, -43.0], [56.0, -48.0]]),
            (0xeedcc2, &[[70.0, -33.0], [78.0, -36.0], [78.0, -43.0], [66.0, -42.0]]),
        ],
    );
    antler(out, 43.0, -59.0, 1.0, 0xecd2a0);
    out.disc(place, [56.0, -52.0], [2.1; 2], hex(0x24140f), 8);
    if leader {
        out.disc(place, [79.0, -41.0], [5.2; 2], hex(0xff3b30), 10);
        out.disc(place, [77.6, -42.8], [1.6; 2], hex(0xffc2b8), 8);
    } else {
        out.disc(place, [79.0, -41.0], [3.8; 2], hex(0x3a231c), 10);
    }
    faces(
        out,
        place,
        &[
            (0xc3271f, &[[20.0, -34.0], [42.0, -13.0], [39.0, -6.0], [15.0, -28.0]]),
            (0xf3c65f, &[[20.0, -34.0], [42.0, -13.0], [41.0, -10.5], [18.4, -32.0]]),
        ],
    );
    out.disc(place, [35.0, -8.0], [4.0; 2], hex(0xf3c65f), 10);
    bar(out, place, [-14.0, -20.0], [-10.0, 12.0], 2.2, 2.2, 0xc3271f);
    leg(out, place, [-33.0, 2.0], a(-0.35 + 0.65 * c, 0.06), a(-1.0 - 0.55 * s, -0.04), near);
    leg(out, place, [18.0, 6.0], a(0.95 - 0.60 * c, -0.08), a(0.25 + 0.75 * s, 0.03), near);
}

/// The sleigh with Father Christmas and two reindeer. `run` 1 galloping, 0 standing.
fn sleigh(out: &mut Shapes, place: &Place, t: f32, run: f32) {
    let b = t.sin() * 3.0 * run;
    let b1 = (t + 1.2).sin() * 5.0 * run;
    let b2 = (t + 0.2).sin() * 5.0 * run;
    let w = (t * 0.5).sin() * 2.0 * run;
    let rope = |out: &mut Shapes, a: P, c: P, e: P, width: f32, colour: u32| {
        out.line(place, &bend(a, c, e, 6), width, hex(colour));
    };
    rope(out, [74.0, -6.0], [110.0, 4.0], [150.0, -2.0 + b1], 2.0, 0x7a4a2c);
    deer(out, &place.then([165.0, -7.0 + b1], -0.05 * run), t + 1.5, run, false);
    rope(out, [176.0, -8.0 + b1], [225.0, 2.0], [270.0, -6.0 + b2], 2.0, 0x7a4a2c);
    deer(out, &place.then([285.0, -7.0 + b2], -0.07 * run), t, run, true);
    let body = place.then([0.0, b * 0.4], 0.0);
    let man = place.then([-2.0, 2.0 + b * 0.6], 0.0);
    faces(out, &body, SLEIGH);
    faces(out, &man, SANTA);
    faces(out, &body, FRONT);
    bar(out, &man, [6.0, -64.0], [24.0, -50.0 + w * 0.5], 8.0, 6.5, 0xe5493a);
    bar(out, &man, [24.0, -50.0 + w * 0.5], [42.0, -52.0 + w], 6.5, 5.5, 0xd9372c);
    bar(out, &man, [40.0, -52.0 + w], [45.0, -52.0 + w], 6.6, 6.6, 0xfffaf2);
    out.disc(&man, [50.0, -52.0 + w], [5.6; 2], hex(0x1d5c43), 12);
    rope(out, [48.0, -50.0 + w], [110.0, -34.0], [186.0, -31.0 + b1], 1.5, 0xf3c65f);
    rope(out, [186.0, -31.0 + b1], [250.0, -36.0], [306.0, -31.0 + b2], 1.5, 0xf3c65f);
}

/// Three houses with a light on.
fn houses(out: &mut Shapes, shown: f32, dark: bool) {
    let day = |a: u32, b: u32| if dark { b } else { a };
    for [x, y, size] in [[392.0, 424.0, 0.9], [436.0, 430.0, 1.1], [712.0, 440.0, 1.0]] {
        let place = Place {
            at: [x, y + (1.0 - shown) * 20.0],
            turn: 0.0,
            size,
            alpha: shown,
        };
        for i in 0..5 {
            // The glow, as rings that add up.
            let r = 26.0 - i as f32 * 5.0;
            let glow = Place {
                alpha: shown * if dark { 0.13 } else { 0.05 },
                ..place
            };
            out.disc(&glow, [-6.0, -8.0], [r; 2], hex(0xffc860), 20);
        }
        faces(
            out,
            &place,
            &[
                (day(0xa8503c, 0x4a2a2c), &[[-15.0, 0.0], [-15.0, -17.0], [15.0, -17.0], [15.0, 0.0]]),
                (day(0x8c3e2e, 0x38201f), &[[3.0, 0.0], [3.0, -17.0], [15.0, -17.0], [15.0, 0.0]]),
                (day(0x7c382a, 0x33201f), &[[9.0, -30.0], [14.0, -30.0], [14.0, -20.0], [9.0, -24.0]]),
                (day(0xffffff, 0xdfe8f8), &[[-20.0, -15.0], [0.0, -32.0], [20.0, -15.0]]),
                (day(0xdbe5f2, 0xb3c2de), &[[0.0, -32.0], [20.0, -15.0], [6.0, -15.0]]),
                (0xffd97a, &[[-10.0, -12.0], [-3.0, -12.0], [-3.0, -5.0], [-10.0, -5.0]]),
                (0xffcf6b, &[[6.0, 0.0], [6.0, -10.0], [11.5, -10.0], [11.5, 0.0]]),
            ],
        );
    }
}

/// The night the sleigh comes, `p` 0..1: it crosses the sky far off, then slides in
/// over the snow and stops under the mark.
pub(crate) fn village(out: &mut Shapes, p: f32, alpha: f32, dark: bool) {
    if p <= 0.0 || alpha <= 0.0 {
        return;
    }
    houses(out, smooth(p * 5.0) * alpha, dark);
    if p < 0.52 {
        let q = p / 0.52;
        let at = |q: f32| {
            let r = 1.0 - q;
            [
                r * r * -190.0 + 2.0 * r * q * 400.0 + q * q * 960.0,
                r * r * 286.0 + 2.0 * r * q * 340.0 + q * q * 6.0,
            ]
        };
        for i in 0..46 {
            let n = i as f32;
            let age = (q - n / 46.0) * 3.2;
            if !(0.0..=1.0).contains(&age) {
                continue;
            }
            let [x, y] = at(n / 46.0);
            let z = (1.0 - age) * (1.2 + 2.2 * chance(n));
            let place = Place {
                at: [
                    x - 60.0 + (chance(n + 9.0) - 0.5) * 26.0,
                    y + 10.0 + (chance(n + 3.0) - 0.5) * 26.0 + age * 34.0,
                ],
                turn: 0.0,
                size: z,
                alpha: (1.0 - age) * 0.95 * alpha,
            };
            let star: [P; 8] = std::array::from_fn(|j| {
                let (s, c) = (j as f32 / 8.0 * TAU).sin_cos();
                let r = if j % 2 == 0 { 1.5 } else { 0.4 };
                [c * r, s * r]
            });
            let colour = if i % 3 == 0 { 0xfff6dc } else { 0xffd97a };
            out.polygon(&place, &star, hex(colour));
        }
        let ([x, y], [u, v]) = (at(q), at(q + 0.01));
        let place = Place {
            at: [x, y],
            turn: (v - y).atan2(u - x),
            size: 0.27 + 0.17 * q,
            alpha,
        };
        sleigh(out, &place, p * 62.0, 1.0);
        return;
    }
    let q = ((p - 0.52) / 0.48).min(1.0);
    let x = -300.0 + 712.0 * (1.0 - (1.0 - q).powf(2.6));
    let y = 430.0;
    let run = 1.0 - smooth((q - 0.55) / 0.4);
    let shade = Place {
        alpha: 0.30 * alpha,
        ..Place::HOME
    };
    let ground = hex(if dark { 0x0a1430 } else { 0x5a7596 });
    out.disc(&shade, [x + 85.0, y + 25.0], [180.0, 7.0], ground, 40);
    let place = Place {
        at: [x, y],
        turn: 0.0,
        size: 0.64,
        alpha,
    };
    sleigh(out, &place, p * 62.0, run);
    if run > 0.02 {
        for i in 0..22 {
            let n = i as f32;
            let w = (p * 7.0 + chance(n)).fract();
            let side = if i % 2 == 0 { 0.0 } else { 200.0 };
            let at = [
                x - 40.0 - w * 70.0 * run + chance(n + 5.0) * side,
                y + 24.0 - (w * std::f32::consts::PI).sin() * 20.0 * chance(n + 2.0),
            ];
            let puff = Place {
                alpha: (1.0 - w) * run * 0.9 * alpha,
                ..Place::HOME
            };
            out.disc(&puff, at, [1.2 + 2.6 * chance(n + 7.0); 2], [1.0; 3], 8);
        }
    }
}

/// Snow in front of everything, on the right where there is no text. `t` in seconds.
pub(crate) fn snow(out: &mut Shapes, t: f32) {
    for i in 0..64 {
        let n = i as f32;
        let long = 3.6 + (i % 6) as f32 * 0.62;
        let q = (t - n * 0.09) / long;
        if !(0.0..1.0).contains(&q) {
            continue;
        }
        let x = 760.0 * (0.46 + (n * 0.618).fract() * 0.54);
        let drift = mix(0.0, ((i % 5) as f32 - 2.0) * 34.0, (q / 0.6).min(1.0));
        let place = Place {
            alpha: ((1.0 - q) / 0.4).min(1.0),
            ..Place::HOME
        };
        let r = 1.0 + (i % 4) as f32 * 0.65;
        out.disc(&place, [x + drift, -24.0 + q * 560.0], [r; 2], [1.0; 3], 8);
    }
}
