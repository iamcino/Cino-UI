//! Tết: the last night of the year by the pot of bánh chưng, under black lacquer.
//! The work polishes the lacquer away, coat after coat, until the picture is there.

use super::art::{clear, paint, solid};
use super::shape::{hex, Place, Shapes};
use super::{smooth, Canvas, HEIGHT, WIDTH};
use crate::draw::lacquer::{dust, leaf, shell};
use crate::draw::material::{fbm, hash, m3, noise, sm, Px, V};
use std::f32::consts::TAU;

type P = [f32; 2];

/// What a part of the picture is made of.
#[derive(Clone, Copy, PartialEq)]
enum Of {
    Lacquer,
    Gold,
    Egg,
}

/// The colours that differ between black lacquer, cinnabar lacquer and eggshell.
struct Tone {
    hills: [u32; 3],
    folds: [u32; 3],
    roof: u32,
    tiles: [u32; 2],
    yard: u32,
    pond: u32,
}
const NIGHT: Tone = Tone {
    hills: [0x6b1a0e, 0x46120b, 0x2a0c08],
    folds: [0xc5572a, 0xa03c1c, 0x7d2c14],
    roof: 0x7c1c10,
    tiles: [0xb43a1c, 0xd8622d],
    yard: 0x3a140a,
    pond: 0x160907,
};
const RED: Tone = Tone {
    hills: [0x7a120b, 0x5a0d08, 0x3a0906],
    folds: [0xd06a34, 0xb0451f, 0x8c3014],
    roof: 0x2e0a06,
    tiles: [0x8c3014, 0xc06a2a],
    yard: 0x2c0905,
    pond: 0x1c0604,
};
const SHELL: Tone = Tone {
    hills: [0xe8c690, 0xd98d52, 0xb03a20],
    folds: [0xf6e2b8, 0xf0b67c, 0xd9683a],
    roof: 0x97210f,
    tiles: [0xc24a26, 0xe08048],
    yard: 0x7c2414,
    pond: 0x4a140b,
};

const GOLD: u32 = 0xdda63c;
const CINNABAR: u32 = 0xb0251a;
const EGG: u32 = 0xefe3cb;
const AMBER: u32 = 0x7a3a12;
const DEEP: u32 = 0x5e130c;

/// The same picture twice: its colours, and what each part is made of.
struct Art {
    colour: Shapes,
    of: Shapes,
    at: Place,
    seed: u32,
}

impl Art {
    fn next(&mut self) -> f32 {
        self.seed = (self.seed as u64 * 16807 % 2_147_483_647) as u32;
        self.seed as f32 / 2_147_483_647.0
    }
    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
    fn both(&mut self, of: Of, alpha: f32, mut draw: impl FnMut(&mut Shapes, &Place, Option<V>)) {
        draw(&mut self.colour, &Place { alpha, ..self.at }, None);
        let what = [0.0, f32::from(of == Of::Egg), f32::from(of == Of::Gold)];
        draw(&mut self.of, &Place { alpha: if alpha > 0.5 { 1.0 } else { alpha }, ..self.at }, Some(what));
    }
    /// Fills the shapes of a path.
    fn fill(&mut self, d: &str, c: u32, of: Of, alpha: f32) {
        for part in path(d) {
            self.both(of, alpha, |s, at, what| s.soft(at, &part, what.unwrap_or(hex(c)), 0.35));
        }
    }
    /// Draws along a path with a line `wide` units wide.
    fn line(&mut self, d: &str, c: u32, wide: f32, of: Of, alpha: f32) {
        // A line thinner than a pixel of the window would come and go.
        let wide = wide.max(0.55 / self.at.size);
        for part in path(d) {
            self.both(of, alpha, |s, at, what| s.line(at, &part, wide, what.unwrap_or(hex(c))));
        }
    }
    fn disc(&mut self, at: P, r: P, turn: f32, c: u32, of: Of, alpha: f32) {
        self.both(of, alpha, |s, place, what| {
            s.disc(&place.then(at, turn), [0.0; 2], r, what.unwrap_or(hex(c)), if r[0] > 30.0 { 32 } else { 12 });
        });
    }
}

/// Reads the path words M L H V Q C and Z, large ones absolute, small ones relative.
pub(crate) fn path(d: &str) -> Vec<Vec<P>> {
    let mut words = Vec::new();
    let mut at = 0;
    let bytes = d.as_bytes();
    while at < bytes.len() {
        let b = bytes[at];
        if b.is_ascii_alphabetic() {
            words.push(Err(b));
            at += 1;
        } else if b == b' ' || b == b',' {
            at += 1;
        } else {
            let from = at;
            at += 1;
            while at < bytes.len() && (bytes[at].is_ascii_digit() || bytes[at] == b'.') {
                at += 1;
            }
            words.push(Ok(d[from..at].parse::<f32>().unwrap_or(0.0)));
        }
    }
    let mut all: Vec<Vec<P>> = Vec::new();
    let (mut pen, mut how, mut i) = ([0.0f32; 2], b'M', 0);
    while i < words.len() {
        if let Err(word) = words[i] {
            how = word;
            i += 1;
            if word.eq_ignore_ascii_case(&b'z') {
                continue;
            }
        }
        let small = how.is_ascii_lowercase();
        let n = match how.to_ascii_uppercase() {
            b'H' | b'V' => 1,
            b'Q' => 4,
            b'C' => 6,
            _ => 2,
        };
        let v: Vec<f32> = words[i..].iter().take(n).map_while(|w| w.ok()).collect();
        if v.len() < n {
            break;
        }
        i += n;
        let from = if small { pen } else { [0.0; 2] };
        let point = |k: usize| [from[0] + v[k], from[1] + v[k + 1]];
        match how.to_ascii_uppercase() {
            b'M' => {
                pen = point(0);
                all.push(vec![pen]);
                how = if small { b'l' } else { b'L' };
                continue;
            }
            b'H' => pen[0] = from[0] + v[0],
            b'V' => pen[1] = from[1] + v[0],
            b'Q' | b'C' => {
                let a = pen;
                let end = point(n - 2);
                let (b, c) = if n == 4 {
                    let q = point(0);
                    let near = |e: P| [0, 1].map(|k| e[k] + (q[k] - e[k]) * 2.0 / 3.0);
                    (near(a), near(end))
                } else {
                    (point(0), point(2))
                };
                for s in 1..10 {
                    let t = s as f32 / 10.0;
                    let u = 1.0 - t;
                    let p = [0, 1].map(|k| u * u * u * a[k] + 3.0 * u * u * t * b[k] + 3.0 * u * t * t * c[k] + t * t * t * end[k]);
                    all.last_mut().map(|l| l.push(p));
                }
                pen = end;
            }
            _ => pen = point(0),
        }
        if let Some(l) = all.last_mut() {
            l.push(pen);
        }
    }
    all
}

/// The land: hills, hedge, house, yard, pole, pot, family and the peach tree. In
/// units of the drawing, 1600 x 900, most of it placed at `HOME`.
const HOME: Place = Place { at: [50.0, 140.0], turn: 0.0, size: 0.4, alpha: 1.0 };
const POLE: Place = Place { at: [233.0, 221.0], turn: 0.0, size: 0.3, alpha: 1.0 };
const TREE: Place = Place { at: [656.0, 176.0], turn: 0.0, size: 0.36, alpha: 1.0 };
/// The fire, in the window.
const FIRE: P = [502.0, 456.0];

/// `stage` 0 is the hills and the pond, 1 adds the house in its bamboo, 2 the evening in the yard.
fn land(tone: &Tone, trees: bool, stage: usize) -> Art {
    let mut a = Art { colour: Shapes::default(), of: Shapes::default(), at: HOME, seed: 7 };
    use Of::*;
    // Each hill is the edge of one coat. They run past both sides of the window.
    for (k, (y, h, f, o)) in [(610.0, 170.0, 8.0, 0.4), (650.0, 110.0, 6.2, 2.6), (690.0, 70.0, 9.0, 4.4f32)].into_iter().enumerate() {
        let top = |x: f32| y - h * (0.5 + 0.32 * (x / 1600.0 * f + o).sin() + 0.18 * (x / 1600.0 * f * 2.7 + o * 2.0).sin());
        let ridge: Vec<P> = (0..=100).map(|i| -150.0 + i as f32 * 20.0).map(|x| [x, top(x)]).collect();
        let mut body = ridge.clone();
        body.extend([[1850.0, 910.0], [-150.0, 910.0]]);
        a.both(Lacquer, 1.0, |s, at, what| s.polygon(at, &body, what.unwrap_or(hex(tone.hills[k]))));
        a.both(Gold, 1.0, |s, at, what| s.line(at, &ridge, 3.2, what.unwrap_or(hex(GOLD))));
        for n in 1..4 {
            let n = n as f32;
            let fold: Vec<P> = ridge.iter().map(|[x, y]| [*x, y + n * 13.0 + n * n * 2.5 + 3.0 * (x * 0.02 + n).sin()]).collect();
            a.both(Lacquer, 0.55, |s, at, what| s.line(at, &fold, 1.8, what.unwrap_or(hex(tone.folds[k]))));
        }
    }
    a.fill("M-150 905V800C300 770 520 790 760 812C1000 834 1300 800 1850 786V905Z", tone.pond, Lacquer, 1.0);
    for i in 0..56 {
        let (x, y, l) = (a.between(-120.0, 1750.0), a.between(840.0, 896.0), a.between(30.0, 130.0));
        let (c, of) = if i % 3 > 0 { (AMBER, Lacquer) } else { (GOLD, Gold) };
        a.line(&format!("M{x} {y}h{l}"), c, 2.4, of, 0.8);
    }
    if stage == 0 {
        return a;
    }
    // Bamboo behind the house.
    for i in 0..40 {
        let (x, t) = (a.between(560.0, 1290.0), a.between(395.0, 520.0));
        let lean = a.between(-34.0, 34.0);
        a.line(&format!("M{x} 690Q{x} {} {} {t}", t + 90.0, x + lean), 0x2c1a08, 4.0, Lacquer, 1.0);
        for k in 0..10 {
            let at = [x + a.between(-44.0, 44.0), t + a.between(-14.0, 150.0)];
            let (r, turn) = (a.between(12.0, 20.0), a.between(-0.9, 0.9));
            let (c, of) = if (k + i) % 6 == 0 { (GOLD, Gold) } else if k % 2 == 0 { (0x54500f, Lacquer) } else { (0x3a3a10, Lacquer) };
            a.disc(at, [r, 3.6], turn, c, of, 1.0);
        }
    }
    // The house: a tiled roof with raised ends, eggshell walls, light inside.
    a.fill("M640 560H1180V716H640Z", EGG, Egg, 1.0);
    for x in [640, 742, 846, 972, 1076, 1168] {
        a.fill(&format!("M{x} 556h13v162h-13z"), CINNABAR, Lacquer, 1.0);
    }
    a.fill("M859 572H972V716H859Z", 0xf3b53e, Gold, 1.0);
    a.fill("M755 584H846V700H755ZM985 584H1076V700H985Z", 0xe09a30, Gold, 1.0);
    for x in [778, 800, 822, 1008, 1030, 1052] {
        a.line(&format!("M{x} 584V700"), DEEP, 5.0, Lacquer, 1.0);
    }
    a.line("M888 572V716M944 572V716M755 640h91M985 640h91", DEEP, 5.0, Lacquer, 1.0);
    a.fill("M872 580h11v96h-11zM950 580h11v96h-11z", CINNABAR, Lacquer, 1.0);
    a.fill("M592 566C640 556 676 520 706 444H1114C1144 520 1180 556 1228 566C1204 578 1180 576 1160 574H660C640 576 616 578 592 566Z", tone.roof, Lacquer, 1.0);
    for r in 0..7 {
        let r = r as f32;
        let y = 460.0 + r * 16.0;
        let wide = 204.0 + (y - 444.0) * 0.55 + (r - 4.0).max(0.0) * 13.0;
        for i in 0..34 {
            let x = 910.0 - wide + (i as f32 + 0.5 + (r % 2.0) * 0.5) * (2.0 * wide / 34.0);
            if x < 910.0 + wide - 8.0 {
                a.line(&format!("M{} {y}q8 13 16 0", x - 8.0), tone.tiles[usize::from(r as i32 % 3 == 0)], 2.6, Lacquer, 1.0);
            }
        }
    }
    a.line("M592 566C640 556 676 520 706 444H1114C1144 520 1180 556 1228 566", GOLD, 5.0, Gold, 1.0);
    a.line("M694 444C688 430 676 424 664 426M1126 444C1132 430 1144 424 1156 426", GOLD, 6.0, Gold, 1.0);
    a.line("M700 442H1120", GOLD, 10.0, Gold, 1.0);
    a.fill("M610 716H1212L1240 742H584Z", 0x8d5a24, Lacquer, 1.0);
    a.line("M610 717H1212M597 730H1226", GOLD, 2.4, Gold, 1.0);
    a.fill("M-150 770C260 724 500 730 640 738H1240C1420 738 1520 748 1850 762V822C1300 838 1040 852 760 832C480 812 260 790 -150 818Z", tone.yard, Lacquer, 1.0);
    for _ in 0..40 {
        let (x, y, l) = (a.between(-100.0, 1700.0), a.between(752.0, 812.0), a.between(14.0, 60.0));
        a.line(&format!("M{x} {y}h{l}"), 0x8a3a1a, 2.0, Lacquer, 0.6);
    }
    if stage == 1 {
        return a;
    }
    // The pole of the new year, with its leaves, clay bells and streamer.
    a.at = if trees { POLE } else { HOME };
    a.line("M1330 770C1326 600 1334 360 1348 214C1352 172 1378 150 1414 166", 0xc7912f, 7.0, Gold, 1.0);
    for k in 0..13 {
        let n = k as f32;
        let at = [1352.0 + n * 5.0, 182.0 - (n / 12.0 * 3.1).sin() * 22.0];
        let (r, turn) = (a.between(14.0, 24.0), a.between(-0.6, 1.2));
        a.disc(at, [r, 4.0], turn, if k % 2 == 0 { 0x8a7a18 } else { 0x6b6412 }, Lacquer, 1.0);
    }
    a.line("M1414 166V214", GOLD, 2.5, Gold, 1.0);
    a.fill("M1398 214h32l6 10l-6 92l-8 16l-8 -14l-8 14l-8 -16l-6 -92z", 0xc42a18, Lacquer, 1.0);
    a.line("M1398 214h32M1396 236h36M1398 306h32", GOLD, 3.0, Gold, 1.0);
    for (x, y) in [(1372, 200), (1386, 214), (1444, 196)] {
        a.line(&format!("M{x} 168V{y}"), AMBER, 2.0, Lacquer, 1.0);
        a.fill(&format!("M{} {y}h12l4 15h-20z", x - 6), EGG, Egg, 1.0);
    }
    a.at = HOME;
    // The pot on its bricks, wood and fire.
    a.line("M1038 814l74 -14M1164 818l70 -14M1070 824l96 -14", 0x6a3413, 11.0, Lacquer, 1.0);
    for (x, h, w) in [(1072.0, 46.0, 24.0), (1100.0, 76.0, 28.0), (1130.0, 58.0, 26.0), (1158.0, 80.0, 28.0), (1186.0, 50.0, 24.0f32)] {
        let flame = |k: f32| {
            let (h, w) = (h * k, w * k);
            format!(
                "M{} 812C{} {} {} {} {} {}C{} {} {} {} {} 812Z",
                x - w * 0.5, x - w, 796.0 - h * 0.3, x - 2.0, 796.0 - h * 0.45, x + 4.0, 796.0 - h,
                x + 8.0, 796.0 - h * 0.5, x + w, 796.0 - h * 0.2, x + w * 0.5
            )
        };
        a.fill(&flame(1.0), 0xd6441a, Lacquer, 1.0);
        a.fill(&flame(0.6), 0xffc84a, Gold, 1.0);
    }
    a.fill("M1056 776h18v40h-18zM1190 776h18v40h-18z", 0x8c3518, Lacquer, 1.0);
    a.fill("M1052 654h156l-9 112c-2 14 -12 18 -26 18h-86c-14 0 -24 -4 -26 -18z", 0x1c0f0b, Lacquer, 1.0);
    a.line("M1054 674h152M1060 750h140", AMBER, 3.0, Lacquer, 1.0);
    a.line("M1072 680l6 78", 0xa4552a, 5.0, Lacquer, 0.8);
    a.disc([1130.0, 653.0], [89.0, 15.0], 0.0, GOLD, Gold, 1.0);
    a.disc([1130.0, 653.0], [84.0, 11.0], 0.0, 0x2b1610, Lacquer, 1.0);
    a.disc([1130.0, 641.0], [13.0, 8.0], 0.0, GOLD, Gold, 1.0);
    a.line("M1050 684q-24 8 -10 32M1210 684q24 8 10 32", GOLD, 5.0, Gold, 1.0);
    for (x, k) in [(1096.0, 1.0), (1136.0, -1.0), (1170.0, 1.0f32)] {
        let steam = format!("M{x} 630c{} -34 {} -60 {} -96c{} -36 {} -50 {} -86", 26.0 * k, -28.0 * k, 4.0 * k, 32.0 * k, 30.0 * k, 2.0 * k);
        for w in [9.0, 4.0] {
            a.line(&steam, 0xf0d6a6, w, Lacquer, 0.16);
        }
    }
    // The cakes that wait: square, green, tied across.
    for (x, y) in [(1262, 788), (1312, 792), (1288, 746)] {
        a.fill(&format!("M{x} {y}h46v40h-46z"), 0x4d5c17, Lacquer, 1.0);
        a.fill(&format!("M{x} {y}l8 -9h46l-8 9z"), 0x76851f, Lacquer, 1.0);
        a.fill(&format!("M{} {y}l8 -9v40l-8 9z", x + 46), 0x333f0f, Lacquer, 1.0);
        a.line(&format!("M{} {y}v40M{} {y}v40M{x} {}h46M{x} {}h46", x + 15, x + 31, y + 14, y + 27), EGG, 2.6, Egg, 1.0);
    }
    // Grandmother and the child.
    a.fill("M944 838C932 790 946 742 986 734C1024 738 1040 778 1052 806C1060 826 1046 840 1026 840Z", 0x8a1c12, Lacquer, 1.0);
    a.line("M986 736C1012 752 1024 786 1052 806M966 838C964 800 972 770 986 748", GOLD, 3.0, Gold, 1.0);
    a.fill("M1006 768C1030 770 1050 778 1066 772L1068 782C1046 794 1022 790 1002 784Z", 0x9c2418, Lacquer, 1.0);
    a.disc([1071.0, 777.0], [7.0, 7.0], 0.0, EGG, Lacquer, 1.0);
    a.disc([996.0, 712.0], [23.0, 25.0], 0.0, EGG, Lacquer, 1.0);
    a.fill("M970 714C966 682 994 672 1016 686C1022 692 1020 698 1014 698C1000 696 988 704 986 726C980 730 972 726 970 714Z", 0x0d0706, Lacquer, 1.0);
    a.line("M974 698C988 682 1004 682 1016 690", CINNABAR, 6.0, Lacquer, 1.0);
    a.fill("M868 842C862 806 874 780 900 776C926 780 938 806 938 842Z", 0xc9942f, Gold, 1.0);
    a.line("M900 778V842", CINNABAR, 3.0, Lacquer, 1.0);
    a.disc([904.0, 756.0], [19.0, 20.0], 0.0, EGG, Lacquer, 1.0);
    a.fill("M884 756C882 734 902 728 918 738C924 744 922 748 916 748C904 746 898 752 896 764C890 768 885 764 884 756Z", 0x0d0706, Lacquer, 1.0);
    a.disc([898.0, 732.0], [6.0, 6.0], 0.0, CINNABAR, Lacquer, 1.0);
    if trees {
        a.at = TREE;
        tree(&mut a);
    }
    a
}

/// The peach tree in front, in thick strokes.
fn tree(a: &mut Art) {
    use Of::*;
    a.fill("M96 890C150 822 160 780 158 742L214 742C218 790 244 826 300 890Z", 0x1d0c06, Lacquer, 1.0);
    let mut ends: Vec<(P, u32)> = Vec::new();
    let mut grow = vec![([186.0, 770.0f32], -1.42f32, 150.0f32, 50.0f32, 4u32)];
    while let Some((from, turn, long, wide, n)) = grow.pop() {
        let turn = turn + a.between(-0.2, 0.2);
        let to = [from[0] + turn.cos() * long, from[1] + turn.sin() * long];
        let mid = [0, 1].map(|k| (from[k] + to[k]) / 2.0);
        let mid = [mid[0] + a.between(-0.14, 0.14) * long, mid[1] + a.between(-0.14, 0.14) * long];
        let bough = |k: f32| format!("M{} {}Q{} {} {} {}", from[0] - k, from[1] - k, mid[0] - k, mid[1] - k, to[0] - k, to[1] - k);
        a.line(&bough(0.0), 0x1d0c06, wide, Lacquer, 1.0);
        a.line(&bough(wide * 0.2), 0xa3591f, (wide * 0.15).max(1.4), Lacquer, 0.85);
        if n < 4 {
            ends.extend([(to, n), (mid, n)]);
        }
        if n > 0 {
            let many = if n > 1 { 3 } else { 2 };
            for i in 0..many {
                let open = (i as f32 - (many - 1) as f32 / 2.0) * a.between(0.5, 0.8);
                let long = long * a.between(0.62, 0.82);
                grow.push((to, turn + open, long, wide * 0.6, n - 1));
            }
        }
    }
    for (at, n) in ends {
        for _ in 0..if n < 2 { 2 } else { 1 } {
            let at = [at[0] + a.between(-20.0, 20.0), at[1] + a.between(-20.0, 20.0)];
            if a.next() < 0.3 {
                a.disc(at, [6.0, 6.0], 0.0, 0xcf3a2c, Lacquer, 1.0);
                continue;
            }
            let (r, turn, pale) = (a.between(14.0, 22.0), a.between(0.0, 6.0), a.next() < 0.55);
            for k in 0..5 {
                let (s, c) = (turn + k as f32 * TAU / 5.0).sin_cos();
                let petal = [at[0] + c * r * 0.58, at[1] + s * r * 0.58];
                a.disc(petal, [r * 0.5, r * 0.44], 0.0, if pale { 0xf8cdbb } else { 0xe9685a }, Lacquer, 1.0);
            }
            a.disc(at, [r * 0.22, r * 0.22], 0.0, GOLD, Gold, 1.0);
        }
    }
    for i in 0..14 {
        let at = [a.between(-60.0, 260.0), a.between(800.0, 880.0)];
        let turn = a.between(0.0, 3.0);
        a.disc(at, [7.0, 3.4], turn, if i % 2 == 0 { 0xe9685a } else { 0xf8cdbb }, Lacquer, 1.0);
    }
}

/// Lays gold leaf and eggshell where the drawing says so; its alpha is kept.
fn finish(art: &Art, scale: f32) -> impl Fn(f32, f32) -> Px + Sync {
    let layer = |s: &Shapes| {
        let mut c = Canvas::new(WIDTH, HEIGHT, scale);
        c.bands(|b| s.draw(b));
        c
    };
    let (colour, of) = (layer(&art.colour), layer(&art.of));
    move |x, y| {
        let i = ((y * scale) as usize).min(colour.height - 1) * colour.width + ((x * scale) as usize).min(colour.width - 1);
        let (c, o) = (colour.pixels[i], of.pixels[i]);
        if c[3] == 0 {
            return clear();
        }
        let v: V = [0, 1, 2].map(|k| c[k] as f32 / c[3] as f32);
        let (egg, gold) = (o[1] as f32 / 255.0, o[2] as f32 / 255.0);
        let light = (v[0] + v[1] + v[2]) / 3.0;
        let worn = leaf(x * 2.0, y * 2.0, 1.0, [0.885, 0.655, 0.270], [0.55, 0.16, 0.06], 0.8);
        let v = v.map(|v| v * (0.90 + 0.20 * fbm(x * 0.03, y * 0.03, 104)));
        let v = m3(v, worn.map(|w| w * (0.60 + 0.72 * light)), gold * 0.86);
        let v = m3(v, shell(x, y, 4.6, v, [0.33, 0.17, 0.10], 0.62), egg);
        Px { c: v, a: c[3] as f32 / 255.0 }
    }
}

/// The finished picture, over the whole window.
pub(crate) fn picture(dark: bool, scale: f32) -> Canvas {
    let land = finish(&land(if dark { &NIGHT } else { &RED }, true, 2), scale);
    paint([WIDTH, HEIGHT], scale, |x, y| {
        let v = y / HEIGHT;
        let mut sky: V = if dark {
            m3([0.040, 0.022, 0.018], m3([0.115, 0.042, 0.028], [0.470, 0.165, 0.055], sm(0.42, 0.74, v)), sm(0.05, 0.55, v))
        } else {
            m3([0.400, 0.052, 0.034], m3([0.560, 0.080, 0.046], [0.830, 0.330, 0.105], sm(0.44, 0.76, v)), sm(0.0, 0.5, v))
        };
        let m = fbm(x * 0.009, y * 0.009, 105) - 0.5;
        sky = sky.map(|c| c * (1.0 + m * 0.35));
        // Gold dust, thicker near the land and thin where the words are.
        let many = 0.010 + 0.10 * sm(0.15, 0.62, v) * sm(230.0, 430.0, x);
        sky = m3(sky, [0.95, 0.72, 0.34], dust(x, y, many));
        let mut p = solid(sky);
        let l = land(x, y);
        p.over(l.c, l.a);
        let fire = ((x - FIRE[0]).powi(2) + (y - FIRE[1]).powi(2)) / 5200.0;
        let glow = (-fire).exp() * 0.55;
        p.c = [p.c[0] + glow * 0.42, p.c[1] + glow * 0.17, p.c[2] + glow * 0.03];
        p
    })
}

/// The coat that hides it: black lacquer, or cinnabar where the window is light.
pub(crate) fn coat(dark: bool) -> impl Fn(f32, f32) -> Px + Sync {
    move |x, y| {
        let (u, v) = (x / WIDTH, y / HEIGHT);
        let m = fbm(x * 0.0075 + 3.0, y * 0.0075, 108);
        let c = if dark {
            m3([0.036, 0.022, 0.019], [0.098, 0.036, 0.024], sm(0.42, 0.85, m * 0.8 + v * 0.25))
        } else {
            m3([0.500, 0.060, 0.038], [0.610, 0.086, 0.050], sm(0.25, 0.80, m))
        };
        // One wide, soft window of light in the polish.
        let window = (-(((u - 0.30) * 0.75 + (v - 0.05) * 0.66).powi(2)) * 34.0).exp() * if dark { 0.045 } else { 0.060 };
        let grain = (hash((x * 2.0) as i32, (y * 2.0) as i32, 3) - 0.5) * 0.008;
        solid(c.map(|c| c + window + grain))
    }
}

/// When the hand comes by a point, 0..1: to and fro, from the sky to the fire.
pub(crate) fn when(x: f32, y: f32) -> f32 {
    const ROWS: f32 = 6.0;
    let (u, v) = (x / WIDTH, y / HEIGHT * ROWS);
    let first = (0..ROWS as i32)
        .map(|i| {
            let run = if i % 2 == 0 { u } else { 1.0 - u };
            // A rubbed place has no edge, so the rows run into each other.
            (i as f32 + run * 0.75 + 0.55 * (v - i as f32 - 0.5).powi(2)) / ROWS
        })
        .fold(f32::MAX, f32::min);
    let rough = (fbm(x * 0.024, y * 0.024, 109) - 0.5) * 0.17 + (noise(x * 0.2, y * 0.2, 110) - 0.5) * 0.02;
    (0.04 + first * 0.92 + rough).clamp(0.0, 1.0)
}

/// The land alone, at the foot of a window.
pub(crate) fn foot(stage: usize, dark: bool, scale: f32) -> Canvas {
    let land = finish(&land(if dark { &NIGHT } else { &SHELL }, false, stage), scale);
    paint([WIDTH, HEIGHT], scale, land)
}

/// Midnight: gold leaf goes up over the roof, `t` seconds after the first one.
pub(crate) fn sparks(s: &mut Shapes, t: f32) {
    for k in 0..9 {
        let n = k as f32;
        let t = t - n * 0.34;
        if !(0.0..2.6).contains(&t) {
            continue;
        }
        let at = [390.0 + 330.0 * hash(k, 1, 111), 60.0 + 150.0 * hash(k, 2, 111)];
        let colour = hex([0xffd070, 0xff7a4a, 0xffe6b0][k as usize % 3]);
        if t < 0.5 {
            // It climbs, quick at first.
            let up = 1.0 - (1.0 - t / 0.5).powi(2);
            let y = 330.0 + (at[1] - 330.0) * up;
            let tail = 26.0 * (1.0 - up) + 4.0;
            s.line(&Place { alpha: 0.9, ..Place::HOME }, &[[at[0], y], [at[0], y + tail]], 1.6, colour);
            continue;
        }
        let t = t - 0.5;
        let wide = (52.0 + 34.0 * hash(k, 3, 111)) * (1.0 - (-t * 3.0).exp());
        let fades = (1.0 - smooth(t / 2.1)).powf(1.3);
        for i in 0..28 {
            let (sin, cos) = ((i as f32 + 0.3 * hash(k, i, 112)) / 28.0 * TAU).sin_cos();
            let r = wide * (0.74 + 0.26 * hash(i, k, 113));
            let inner = r * smooth(0.25 + t * 0.55);
            let drop = 13.0 * t * t;
            let end = [at[0] + cos * r, at[1] + sin * r + drop];
            s.line(&Place { alpha: fades * 0.9, ..Place::HOME }, &[[at[0] + cos * inner, at[1] + sin * inner + drop * 0.6], end], 1.3, colour);
            s.disc(&Place { alpha: fades, ..Place::HOME }, end, [1.7; 2], [1.0, 0.95, 0.78], 6);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_read_as_it_is_written() {
        let p = path("M10 20h5v-5l-5 0ZM1 2Q3 4 5 2");
        assert_eq!(p[0], [[10.0, 20.0], [15.0, 20.0], [15.0, 15.0], [10.0, 15.0]]);
        assert_eq!((p.len(), p[1][0], p[1].last().copied()), (2, [1.0, 2.0], Some([5.0, 2.0])));
        assert!(path("M1").is_empty() && path("").is_empty());
    }

    #[test]
    fn the_polish_reaches_every_place_in_time() {
        let mut most = 0.0f32;
        for y in (0..HEIGHT as i32).step_by(10) {
            for x in (0..WIDTH as i32).step_by(10) {
                most = most.max(when(x as f32, y as f32));
            }
        }
        assert!(most <= 1.0 && when(10.0, 40.0) < 0.3 && when(700.0, 480.0) > 0.7);
    }
}
