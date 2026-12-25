//! Christmas, knitted: the season's own material. A surface is counted in
//! stitches, so colour, pattern and light change stitch by stitch.

use crate::draw::material::{fbm, floor, hash, m3, mix, noise, sd, sm, Part, Px, Surface, PAD, V};

/// One point of a knitted cloth: which stitch, where its middle is, how light.
#[derive(Clone, Copy)]
pub(crate) struct Stitch {
    pub i: i32,
    pub j: i32,
    pub middle: [f32; 2],
    /// Around 1: below in the gaps between two threads, above on their backs.
    pub light: f32,
}

/// Plain knitting, columns of small Vs, each `w` wide.
pub(crate) fn knit(x: f32, y: f32, w: f32) -> Stitch {
    knit_at(x + pull(x, y, w), y, w)
}
/// Hands do not pull every row alike.
fn pull(x: f32, y: f32, w: f32) -> f32 {
    (noise(x / w * 0.35, y / w * 0.35, 71) - 0.5) * w * 0.16
}
fn knit_at(x: f32, y: f32, w: f32) -> Stitch {
    let h = w * 0.80;
    let i = floor(x / w);
    let across = x / w - i as f32 - 0.5;
    let t = y / h + across.abs() * 1.35;
    let j = floor(t);
    let at = |v: f32| ((v * TILE as f32) as usize).min(TILE - 1);
    let light = tile()[at(t - j as f32) * TILE + at(across + 0.5)];
    Stitch { i, j, middle: [(i as f32 + 0.5) * w, (j as f32 + 0.16) * h], light }
}
/// Every stitch takes the light alike, so it is worked out once: 64 KB instead of a sine
/// and a root for each point.
const TILE: usize = 128;
fn tile() -> &'static [f32] {
    static T: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mid = |k: usize| (k as f32 + 0.5) / TILE as f32 - 0.5;
        (0..TILE * TILE).map(|k| stitch(mid(k % TILE), mid(k / TILE))).collect()
    })
}
/// The light on one point of a stitch, both ways from its middle, -0.5 to 0.5.
fn stitch(across: f32, along: f32) -> f32 {
    let side = across.signum();
    let s = (across.abs() - 0.25) / 0.25;
    let round = (1. - s * s).max(0.).sqrt() * (1. - (along * 2.).powi(4) * 0.45);
    // Two plies, twisted.
    let ply = ((along * 1.6 + s * 0.42 * side) * std::f32::consts::TAU).sin();
    0.72 + 0.34 * round - 0.13 * s * side * 0.7 - 0.10 * along + 0.035 * ply * round
}
/// Loose hairs over the threads.
pub(crate) fn fuzz(x: f32, y: f32) -> f32 {
    (noise(x * 0.9, y * 0.35, 81) - 0.5) * 0.6 + (noise(x * 0.4, y * 1.1, 82) - 0.5) * 0.4
}
/// Yarn of colour `c` under that light; `deep` says how much the relief shows.
pub(crate) fn yarn(c: V, light: f32, deep: f32) -> V {
    let k = 1. + (light - 0.96) * deep;
    let v = c.map(|v| v * k);
    // The gaps are warmer than black, the backs paler than the thread.
    if light > 1. { m3(v, [1.; 3], (light - 1.) * deep * 0.5) } else { v }
}

const FIR: [&str; 11] = [
    ".....X.....", "....XXX....", "...XXXXX...", "....XXX....", "...XXXXX...", "..XXXXXXX..", "...XXXXX...",
    "..XXXXXXX..", ".XXXXXXXXX.", ".....X.....", ".....X.....",
];
const TALL_FIR: [&str; 17] = [
    "......X......", "......X......", ".....XXX.....", "....XXXXX....", ".....XXX.....", "....XXXXX....", "...XXXXXXX...",
    "..XXXXXXXXX..", "....XXXXX....", "...XXXXXXX...", "..XXXXXXXXX..", ".XXXXXXXXXXX.", "...XXXXXXX...", "..XXXXXXXXX..",
    ".XXXXXXXXXXX.", "XXXXXXXXXXXXX", "......X......",
];
const DEER: [&str; 13] = [
    "X.X.X.X......", ".XX.XX.......", "..XXX........", "..XXXX.......", "XXXXX........", "XXXXXX.......", "...XXX......X",
    "...XXXXXXXXX.", "...XXXXXXXXX.", "....XXXXXXXX.", "....X.X..X.X.", "....X.X..X.X.", "....X.X..X.X.",
];
const FLAKE: [&str; 7] = ["X..X..X", ".X.X.X.", "..XXX..", "XXXXXXX", "..XXX..", ".X.X.X.", "X..X..X"];

fn drawn(motif: &[&str], i: i32, j: i32) -> bool {
    j >= 0 && i >= 0 && motif.get(j as usize).is_some_and(|row| row.as_bytes().get(i as usize) == Some(&b'X'))
}
/// Whether a fir covers the stitch `i` beside its trunk and `up` rows over its foot.
pub(crate) fn fir(tall: bool, i: i32, up: i32) -> bool {
    if tall { drawn(&TALL_FIR, i + 6, 16 - up) } else { drawn(&FIR, i + 5, 10 - up) }
}
/// The pattern of a Christmas jumper. Rows count up from the hem, 0 first.
/// 0 nothing, 1 fir, 2 deer, 3 snow.
pub(crate) fn pattern(i: i32, up: i32) -> u8 {
    match up {
        ..=1 => 3,
        2 => 3 * u8::from(i.rem_euclid(4) != 1),
        3 => 3 * u8::from(i.rem_euclid(4) == 3),
        5..=17 => {
            let k = i.rem_euclid(44);
            let (fir, deer) = (15 - up, 17 - up);
            if drawn(&FIR, k, fir) || drawn(&FIR, k - 30, fir) {
                1
            } else if drawn(&DEER, k - 14, deer) {
                2
            } else {
                0
            }
        }
        20..=26 => {
            let k = i.rem_euclid(44);
            3 * u8::from([2, 17, 32].iter().any(|at| drawn(&FLAKE, k - at, 26 - up)))
        },
        _ => 0,
    }
}

/// So far from the edge no loose hair reaches.
const OUT: f32 = 1.5;
fn card(dark: bool) -> V {
    if dark { [0.090, 0.185, 0.160] } else { [0.985, 0.976, 0.955] }
}
/// One whole pixel where a single look is enough, or nothing where it takes the mean of
/// four points. Outside there is only a soft shadow; in the middle of a card only
/// knitting: no shadow, no roll, no loose hairs.
pub(crate) fn easy(q: &Surface, s: f32, sx: f32, sy: f32) -> Option<Px> {
    let (x, y) = (sx - PAD, sy - PAD);
    let d = sd(x, y, q.width, q.height, q.radius);
    if d > OUT {
        return Some(surface_at(q, s, sx, sy));
    }
    if q.part != Part::Card || d > -8. {
        return None;
    }
    let own = q.seed as f32 * 17.;
    let (x, y, e) = (x + own, y + own, 0.25 / s);
    let x = x + pull(x, y, 5.);
    let (c, deep) = (card(q.dark), if q.dark { 0.62 } else { 0.24 });
    let light = knit_at(x - e, y - e, 5.).light + knit_at(x + e, y - e, 5.).light
        + knit_at(x - e, y + e, 5.).light + knit_at(x + e, y + e, 5.).light;
    Some(Px { c: yarn(c, light * 0.25, deep), a: 1. })
}
/// One pixel of a surface of the season, like the other materials' `surface_at`.
pub(crate) fn surface_at(q: &Surface, s: f32, sx: f32, sy: f32) -> Px {
    let mut p = Px { c: [0.; 3], a: 0. };
    let (x, y) = (sx - PAD, sy - PAD);
    let box_at = |x: f32, y: f32| sd(x, y, q.width, q.height, q.radius);
    let d = box_at(x, y);
    if d > PAD {
        return p;
    }
    let dark = q.dark;
    let cover = |d: f32| (0.5 - d * s).clamp(0., 1.);
    let soft = |ox: f32, oy: f32, blur: f32| 1. - sm(-blur, blur, box_at(x - ox, y - oy));
    let night: V = if dark { [0.; 3] } else { [0.13, 0.17, 0.16] };
    let own = q.seed as f32 * 17.;
    match q.part {
        Part::Frame => {
            let out = 1. - cover(d);
            p.over([0.02, 0.05, 0.04], out * soft(0., 5., 17.) * if dark { 0.8 } else { 0.42 });
            p.over([0.02, 0.05, 0.04], out * soft(0., 1., 3.) * if dark { 0.6 } else { 0.26 });
        }
        Part::Scene => {
            if d > 0.5 {
                return p;
            }
            let w = 4.;
            let at = knit(x, y, w);
            let rows = (q.height / (w * 0.80)) as i32 - 1;
            let up = rows - at.j;
            // Counted from the right, so that the last fir there is a whole one.
            let i = at.i - (q.width / w) as i32 + 42;
            // A low card has words and keys there, so it gets one row of trim.
            let low = q.height < 100.;
            let what = match up {
                1..=3 if low => 2 * u8::from((up + i) % 2 == 0),
                _ if low => 0,
                // Clear of the words on the left, by whole motifs.
                5.. if (at.i - i.rem_euclid(44)) as f32 * w < q.width * 0.40 => 0,
                // The snow is knitted first, then the firs, then the deer.
                _ => match (pattern(i, up), q.stage()) {
                    (_, 0) if up > 3 => 0,
                    (2, 1) => 0,
                    (3, 1) if up > 3 => 0,
                    (what, _) => what,
                },
            };
            let colour: V = match (what, dark) {
                (1, false) => [0.13, 0.44, 0.33],
                (1, true) => [0.24, 0.55, 0.44],
                (2, false) => [0.74, 0.17, 0.13],
                (2, true) => [0.80, 0.25, 0.20],
                (_, false) => [0.72, 0.82, 0.84],
                (_, true) => [0.80, 0.88, 0.88],
            };
            if what > 0 {
                p.over(yarn(colour, at.light, 0.75), cover(d + if low { 1.5 } else { 0. }) * if up < 4 { 0.9 } else { 0.78 });
            }
        }
        Part::Well => {
            // Ribs, sunk between two cards.
            let rib = ((x / 5.).fract() - 0.5).abs() * 2.;
            let c: V = if dark { [0.045, 0.105, 0.090] } else { [0.845, 0.880, 0.862] };
            let lit = 0.93 + 0.09 * sm(1., 0.25, rib) + fuzz(sx * 2., sy * 2.) * 0.03;
            p.over(c.map(|v| v * lit), cover(d));
            let shade = 1. - soft(1.5, 4., 5.);
            p.over(night, shade * cover(d) * if dark { 0.5 } else { 0.16 });
        }
        Part::Card => {
            let w = 5.;
            // The cloth hides its own shadow.
            if d > -4. {
                p.over(night, soft(2., 7., 12.) * if dark { 0.5 } else { 0.15 });
                p.over(night, soft(0.6, 2., 3.) * if dark { 0.5 } else { 0.20 });
            }
            if d > OUT {
                return p;
            }
            let edge = d + fuzz(sx * 1.7, sy * 1.7) * 0.9;
            let at = knit(x + own, y + own, w);
            let c = card(dark);
            // The edge is rolled: light above, shade below.
            let roll = sm(-7., -0.5, d);
            let slope = (box_at(x, y + 0.5) - box_at(x, y - 0.5)) + 0.5 * (box_at(x + 0.5, y) - box_at(x - 0.5, y));
            let light = at.light - roll * slope * 0.16;
            p.over(yarn(c, light, if dark { 0.62 } else { 0.24 }), cover(edge));
        }
        Part::Key => key(&mut p, q, [x, y], [sx, sy], d, s, own),
    }
    p
}

/// A knitted patch, sewn on with white thread. The colour of a key that goes on
/// runs from stitch to stitch.
fn key(p: &mut Px, q: &Surface, [x, y]: [f32; 2], [sx, sy]: [f32; 2], d: f32, s: f32, own: f32) {
    let dark = q.dark;
    let small = q.height < 40.;
    let box_at = |x: f32, y: f32| sd(x, y, q.width, q.height, q.radius);
    let cover = |d: f32| (0.5 - d * s).clamp(0., 1.);
    let down = q.on.max(q.press);
    let lift = if small { 2. } else { 3.4 } * (1. - down * 0.7);
    let night: V = if dark { [0.; 3] } else { [0.13, 0.15, 0.13] };
    if d > -4. {
        let shadow = 1. - sm(-lift * 1.8 - 1., lift * 1.8 + 1., box_at(x - lift * 0.4, y - lift));
        p.over(night, shadow * if dark { 0.60 } else { 0.30 });
    }
    if d > OUT {
        return;
    }
    let w = if small { 3.6 } else { 4.4 };
    let at = knit(x + own, y + own, w);
    let far = (at.middle[0] - own - q.touch.0).hypot(at.middle[1] - own - q.touch.1);
    let reach = q.width.hypot(q.height) + 14.;
    let on = f32::from(q.on >= 1. || far + 14. * hash(at.i, at.j, 5) < reach * q.on);
    let fill: V = q.accent.map(|v| v as f32 / 255.);
    let off: V = if dark { [0.165, 0.285, 0.250] } else { [0.990, 0.982, 0.962] };
    let c = m3(off, fill, on);
    let roll = sm(if small { -5. } else { -8. }, -0.5, d);
    let slope = (box_at(x, y + 0.5) - box_at(x, y - 0.5)) + 0.5 * (box_at(x + 0.5, y) - box_at(x - 0.5, y));
    let light = at.light - roll * slope * mix(0.20, 0.10, down) - q.press * 0.03;
    let deep = mix(if dark { 0.5 } else { 0.24 }, 0.62, on);
    let edge = d + fuzz(sx * 1.7, sy * 1.7) * 0.7;
    p.over(yarn(c, light, deep), cover(edge));
    if small {
        return;
    }
    // The thread that holds the patch.
    let side = (box_at(x + 0.5, y) - box_at(x - 0.5, y)).abs() > 0.72;
    let t = if side { y - q.height / 2. } else { x - q.width / 2. };
    let dash = ((t / 6.5).rem_euclid(1.) - 0.5).abs() * 6.5 - 2.;
    let thread = dash.max((d + 4.2).abs() - 0.65);
    let white: V = if dark { [0.86, 0.90, 0.86] } else { [1., 0.985, 0.95] };
    let colour = m3(if dark { [0.48, 0.62, 0.57] } else { [0.74, 0.20, 0.16] }, white, on);
    p.over(night, cover((dash - 0.2).max((d + 3.4).abs() - 0.8)) * 0.16);
    p.over(colour, cover(thread) * mix(0.62, 0.92, on));
}

/// The ground of a window: one large, quiet knitted blanket.
pub(crate) fn ground_at(dark: bool, x: f32, y: f32, v: f32) -> Px {
    let at = knit(x, y, 9.);
    let c: V = if dark { [0.048, 0.100, 0.088] } else { [0.868, 0.900, 0.884] };
    let cloud = (fbm(x * 0.012, y * 0.012, 9) - 0.5) * 0.05 + (0.5 - v) * 0.03 + fuzz(x * 2., y * 2.) * 0.02;
    Px { c: yarn(c.map(|q| q * (1. + cloud)), at.light, if dark { 0.55 } else { 0.20 }), a: 1. }
}

/// Between two rows: a running stitch.
pub(crate) fn rule_at(dark: bool, seed: u32, x: f32, y: f32) -> Px {
    let mut p = Px { c: [0.; 3], a: 0. };
    let t = (x + seed as f32 * 3.).rem_euclid(9.) - 4.5;
    let thread = (t.abs() - 2.6).max((y - 1.7).abs() - 0.55);
    let under = (t.abs() - 2.6).max((y - 2.5).abs() - 0.6);
    let cover = |d: f32| (0.5 - d * 1.6).clamp(0., 1.);
    p.over(if dark { [0.; 3] } else { [0.2, 0.3, 0.27] }, cover(under) * if dark { 0.35 } else { 0.10 });
    p.over(if dark { [0.42, 0.56, 0.51] } else { [0.58, 0.69, 0.64] }, cover(thread) * 0.75);
    p
}
