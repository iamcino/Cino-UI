//! Cinder: a hearth on ash. It is laid, the work lights it from the middle outwards until
//! it burns evenly, and in the end ash is laid over it for the night. The drawing is that
//! of `themes/cinder/hearth.svg`, which the web kit is drawn from.

use super::art::{clear, paint, solid};
use super::shape::{hex, Place, Shapes};
use super::tet::path;
use super::{Canvas, HEIGHT, WIDTH};
use crate::draw::cinder::dust;
use crate::draw::material::{fbm, m3, noise, sm, Px, V};
use std::f32::consts::PI;

type P = [f32; 2];

/// Where the drawing lies in the window: right of the words, under the arm of the mark.
const SIZE: f32 = 0.36;
const AT: P = [262.0, 156.0];
const HOME: Place = Place { at: AT, turn: 0.0, size: SIZE, alpha: 1.0 };
fn window(p: P) -> P {
    [AT[0] + p[0] * SIZE, AT[1] + p[1] * SIZE]
}
/// The middle of the fire, in the window.
fn heart() -> P {
    window([1090.0, 822.0])
}

struct Tone {
    sky: V,
    hills: [[V; 2]; 2],
    ash: V,
    shadow: (V, f32),
    coal: [V; 2],
    iron: [V; 3],
    steam: V,
    fan: [V; 3],
    /// What burns, from the edge of the bed to its middle, and what it throws on the ash.
    fire: [V; 3],
    glow: (V, f32),
}

fn tone(dark: bool) -> Tone {
    if dark {
        Tone {
            sky: hex(0x242120),
            hills: [[hex(0x2f2b29), hex(0x272322)], [hex(0x292523), hex(0x1f1c1b)]],
            ash: hex(0x46413d),
            shadow: (hex(0x080707), 0.58),
            coal: [hex(0x100f0f), hex(0x1c1a19)],
            iron: [hex(0x0c0b0b), hex(0x1b1816), hex(0x3a3531)],
            steam: hex(0xb8aea6),
            fan: [hex(0x4b4138), hex(0x3b332c), hex(0x2c2622)],
            fire: [hex(0x8f2410), hex(0xd9501a), hex(0xff8a3c)],
            glow: (hex(0xff5a1c), 0.55),
        }
    } else {
        Tone {
            sky: hex(0xece8e3),
            hills: [[hex(0xe0dcd6), hex(0xebe8e2)], [hex(0xece9e3), hex(0xf8f6f2)]],
            ash: hex(0xfffdf9),
            shadow: (hex(0x8d857b), 0.28),
            coal: [hex(0x2c2927), hex(0x413d3a)],
            iron: [hex(0x2a2827), hex(0x3a3735), hex(0x5c5752)],
            steam: hex(0xa39a90),
            fan: [hex(0xc9ae86), hex(0xb3966c), hex(0x8e7550)],
            fire: [hex(0xa8351a), hex(0xe0602a), hex(0xff9a55)],
            glow: (hex(0xff8a3c), 0.40),
        }
    }
}

/// Drifts of fine ash, and nothing else.
pub(crate) fn ground(dark: bool) -> impl Fn(f32, f32) -> Px + Sync {
    let t = tone(dark);
    move |x, y| {
        let grain = dust(x, y) * if dark { 0.018 } else { 0.014 };
        let mut c = t.sky;
        for (i, [top, low]) in t.hills.iter().enumerate() {
            let k = i as f32;
            let wave = |step: f32, seed: u32| noise(x / step + k * 7.3 + 1.6, 0.5, seed) - 0.5;
            let ridge = 306.0 + 66.0 * k + 74.0 * wave(230.0, 51) + 12.0 * wave(80.0, 52);
            let below = y - ridge;
            c = m3(c, m3(*top, *low, (below / 150.0).clamp(0.0, 1.0)), sm(-0.8, 0.8, below));
        }
        solid(c.map(|v| v + grain))
    }
}

/// 1 in the middle of an ellipse, 0 at its edge and beyond.
fn pool(x: f32, y: f32, at: P, r: P) -> f32 {
    let far = ((x - at[0]) / r[0]).hypot((y - at[1]) / r[1]);
    (1.0 - far).clamp(0.0, 1.0)
}

fn fill(s: &mut Shapes, d: &str, c: V) {
    for part in path(d) {
        s.soft(&HOME, &part, c, 0.35);
    }
}

/// The ring of the trivet: its far half stands behind the kettle, the near half before it.
fn ring(near: bool, down: f32) -> Vec<P> {
    let side = if near { 25.0 } else { -25.0 };
    (0..=36).map(|i| (i as f32 / 36.0 * PI).sin_cos()).map(|(s, c)| [1090.0 - 174.0 * c, 728.0 + down + side * s]).collect()
}

/// The spout, from the shoulder round its tip and back along the side of the fire.
const SPOUT: &str = "M1187 615L1202 620L1222 618L1239 605L1258 585L1282 564L1295 555L1311 577L1302 586L1291 607L1284 631L1274 658L1254 688L1217 714L1193 721Z";

/// The iron: a cast kettle on an open trivet. What is at the `back` stands behind the coal.
fn iron(s: &mut Shapes, t: &Tone, back: bool) {
    let [deep, face, top] = t.iron;
    let light = m3(top, [1.0; 3], 0.16);
    if back {
        fill(s, "M1083 704L1085 800h10L1097 704Z", deep);
        s.line(&HOME, &ring(false, 0.0), 14.0, deep);
        return;
    }
    let moved = |line: &[P], by: P| -> Vec<P> { line.iter().map(|[x, y]| [x + by[0], y + by[1]]).collect() };
    let hoop: Vec<P> = (0..=32)
        .map(|i| {
            let t = i as f32 / 32.0;
            let (u, k) = (1.0 - t, 3.0 * t * (1.0 - t));
            [1000.0 * u * u * u + k * (986.0 * u + 1194.0 * t) + 1180.0 * t * t * t, 590.0 - 170.0 * k]
        })
        .collect();
    s.line(&HOME, &hoop, 13.0, deep);
    s.line(&HOME, &moved(&hoop, [-3.0, -2.5]), 2.5, top);
    // Rattan wound round the grip.
    let grip = path("M1042 477C1068 457 1112 457 1138 477").remove(0);
    s.line(&HOME, &grip, 23.0, t.fan[2]);
    s.line(&HOME, &moved(&grip, [-1.0, -3.0]), 13.0, t.fan[0]);
    fill(s, SPOUT, m3(deep, face, 0.55));
    let lip = Place { at: window([1303.0, 566.0]), turn: 0.94, ..HOME };
    s.disc(&lip, [0.0, 0.0], [14.0, 6.5], light, 20);
    s.disc(&lip, [1.0, 0.0], [10.5, 4.0], deep, 20);
    fill(s, "M1024 566C966 574 936 614 936 658C936 708 984 746 1044 750H1136C1196 746 1244 708 1244 658C1244 614 1214 574 1156 566Z", face);
    // Rows of small nails, closer together towards the sides, as on a round thing.
    for (row, (y, r)) in [(590.0, 124.0), (607.0, 138.0), (625.0, 146.0), (643.0, 150.0)].into_iter().enumerate() {
        for i in 0..14 {
            let turn = (i as f32 + (row % 2) as f32 * 0.5 - 6.75) * PI / 15.0;
            let (sin, cos) = turn.sin_cos();
            let at = [1090.0 + r * sin, y + 13.0 * cos];
            let lug = at[1] < 612.0 && ((at[0] - 1090.0).abs() - 90.0).abs() < 22.0;
            if turn.abs() < 1.32 && !lug {
                s.disc(&HOME, [at[0] + 1.4, at[1] + 1.8], [4.8 * cos.max(0.3), 4.4], deep, 10);
                s.disc(&HOME, at, [3.8 * cos.max(0.3), 3.6], light, 10);
            }
        }
    }
    let seam: Vec<P> = (0..=24).map(|i| (i as f32 / 24.0 * PI).sin_cos()).map(|(s, c)| [1090.0 - 152.0 * c, 670.0 + 21.0 * s]).collect();
    s.line(&HOME, &moved(&seam, [0.0, 3.0]), 5.0, deep);
    s.line(&HOME, &seam, 2.6, top);
    // The lid, and the lugs that hold the handle.
    s.disc(&HOME, [1090.0, 568.0], [72.0, 14.0], deep, 32);
    fill(s, "M1027 563C1036 538 1144 538 1153 563C1140 574 1040 574 1027 563Z", top);
    fill(s, "M1083 532H1097V546H1083Z", face);
    s.disc(&HOME, [1090.0, 527.0], [11.0, 11.0], m3(face, top, 0.6), 16);
    for x in [1000.0, 1180.0] {
        s.disc(&HOME, [x, 590.0], [15.0, 16.0], m3(deep, face, 0.6), 18);
        s.disc(&HOME, [x, 588.0], [4.5, 4.5], deep, 10);
    }
    for side in [1.0, -1.0] {
        let leg: Vec<P> = path("M929 734C929 790 898 830 895 874L898 881H910L913 874C915 830 947 790 947 734Z").remove(0);
        s.soft(&HOME, &leg.iter().map(|[x, y]| [1090.0 + side * (x - 1090.0), *y]).collect::<Vec<_>>(), face, 0.35);
    }
    s.line(&HOME, &ring(true, 0.0), 14.0, face);
    s.line(&HOME, &ring(true, -4.0), 2.6, top);
}

/// How light falls on the iron: from the upper left, and up from the fire once it is `lit`.
fn shine(mut c: V, [x, y]: P, t: &Tone, lit: bool) -> V {
    let body = y > 560.0 && pool(x, y, [1090.0, 658.0], [196.0, 122.0]) > 0.0;
    if body {
        c = m3(c, t.iron[2].map(|v| v + 0.12), 0.75 * pool(x, y, [1010.0, 604.0], [104.0, 58.0]));
        c = m3(c, t.iron[0], 0.6 * sm(1130.0, 1250.0, x).max(sm(640.0, 750.0, y)));
    }
    if lit {
        c = m3(c, t.fire[1], 0.34 * sm(610.0, 752.0, y));
        if body {
            c = m3(c, t.fire[1], 0.75 * pool(x, y, [1090.0, 772.0], [205.0, 104.0]));
            // The edge that faces the fire catches it.
            let side = 1.0 - ((x - 1090.0) / 154.0).powi(2);
            let foot = 750.0 - 92.0 * (1.0 - side.max(0.0).sqrt());
            c = m3(c, t.fire[2], 0.7 * sm(foot - 12.0, foot, y) * (1.0 - sm(foot, foot + 3.0, y)) * sm(660.0, 720.0, y));
        }
    }
    c
}

/// Steam at the spout, 0..1.
fn steam([x, y]: P) -> f32 {
    let up = 552.0 - y;
    if !(0.0..140.0).contains(&up) {
        return 0.0;
    }
    let off = (x - 1318.0 - up * 0.14 - 9.0 * (up / 21.0).sin()) / (10.0 + up * 0.08);
    (-off * off).exp() * sm(0.0, 26.0, up) * (1.0 - sm(70.0, 138.0, up)) * 0.42
}

/// A bamboo fan, to wake a fire with. It lies on the ash, so it is seen at a slant.
fn fan(s: &mut Shapes, t: &Tone) {
    let (sin, cos) = (-14.0f32).to_radians().sin_cos();
    let lies = |[x, y]: P| [590.0 + 1.12 * (x * cos - y * sin), 900.0 + 0.5 * (x * sin + y * cos)];
    let [leaf, weave, rim] = t.fan;
    let edge: Vec<P> = path("M-128 26C-140 -86 -48 -118 20 -112C88 -106 140 -52 128 34C112 92 -104 96 -128 26Z").remove(0);
    let part = |k: f32| -> Vec<P> { edge.iter().map(|[x, y]| lies([x * k, (y + 14.0) * k - 14.0])).collect() };
    s.soft(&HOME, &part(1.04), rim, 0.35);
    s.soft(&HOME, &part(0.965), leaf, 0.35);
    for i in 0..7 {
        for j in 0..4 {
            let (x, y) = (-113.0 + 33.0 * i as f32, -122.0 + 56.0 * j as f32 + if i % 2 == 0 { 0.0 } else { 28.0 });
            let box_ = [[x, y], [x + 31.0, y], [x + 31.0, y + 26.0], [x, y + 26.0]];
            // Only strips that lie wholly inside the rim.
            if box_.iter().all(|[x, y]| (x / 124.0).hypot((y + 14.0) / 92.0) < 1.0) {
                s.soft(&HOME, &box_.map(lies), weave, 0.3);
            }
        }
    }
    s.line(&HOME, &[lies([-250.0, 40.0]), lies([124.0, 30.0])], 11.0, rim);
}

/// The hearth as it is laid (`lit` false), or burning, with its light on the ash.
pub(crate) fn hearth(dark: bool, lit: bool, scale: f32) -> Canvas {
    let t = tone(dark);
    let layer = |draw: &dyn Fn(&mut Shapes)| {
        let mut s = Shapes::default();
        draw(&mut s);
        let mut c = Canvas::new(WIDTH, HEIGHT, scale);
        c.bands(|b| s.draw(b));
        c
    };
    let coals = layer(&|s| {
        iron(s, &t, true);
        for (i, [lump, top]) in COALS.iter().enumerate() {
            let at = [0, 1].map(|k| lump.iter().map(|p| p[k]).sum::<f32>() / lump.len() as f32);
            // Each lump lies in the shade of the ones before it.
            let shade = if i > 5 { 0.45 } else { 0.3 };
            s.disc(&Place { alpha: shade, ..HOME }, [at[0], at[1] + 14.0], [44.0, 15.0], t.shadow.0.map(|v| v * 0.4), 16);
            if lit {
                // One even heat: only the outermost lumps are a little cooler.
                let far = ((at[0] - 1090.0) / 215.0).hypot((at[1] - 822.0) / 118.0).min(1.0);
                let heat = |k: f32| if k < 0.45 { m3(t.fire[2], t.fire[1], k / 0.45) } else { m3(t.fire[1], t.fire[0], (k - 0.45) / 0.55) };
                s.soft(&HOME, lump, m3(heat(far), t.fire[0], 0.38), 1.6);
                s.soft(&HOME, top, heat(far * 0.9), 1.0);
            } else {
                s.soft(&HOME, lump, t.coal[0], 1.2);
                s.soft(&HOME, top, t.coal[1], 0.5);
            }
        }
    });
    let stands = layer(&|s| {
        iron(s, &t, false);
        if !lit {
            fan(s, &t);
        }
    });
    let read = |c: &Canvas, x: f32, y: f32| {
        let i = ((y * scale) as usize).min(c.height - 1) * c.width + ((x * scale) as usize).min(c.width - 1);
        let p = c.pixels[i];
        let a = p[3] as f32;
        Px { c: [0, 1, 2].map(|k| p[k] as f32 / a.max(1.0)), a: a / 255.0 }
    };
    let (h, foot, lies) = (heart(), window([1090.0, 850.0]), window([604.0, 916.0]));
    paint([WIDTH, HEIGHT], scale, |x, y| {
        let mut p = clear();
        if lit {
            let far = pool(x, y, h, [215.0, 98.0]);
            p.over(t.glow.0, far * far * (3.0 - 2.0 * far) * t.glow.1);
        } else {
            for (at, r) in [(foot, [118.0, 34.0]), (lies, [66.0, 19.0])] {
                p.over(t.shadow.0, sm(0.0, 0.7, pool(x, y, at, r)) * t.shadow.1);
            }
            // The ash the coal lies on, pushed up around it.
            let bed = pool(x, y, foot, [98.0 + 5.0 * (noise(x * 0.06, y * 0.06, 53) - 0.5), 27.0]);
            p.over(t.ash.map(|v| v + dust(x, y) * 0.02), sm(0.0, 0.18, bed));
        }
        let c = read(&coals, x, y);
        p.over(c.c, c.a);
        // Where this is in the drawing.
        let at = [(x - AT[0]) / SIZE, (y - AT[1]) / SIZE];
        if lit {
            p.over(t.steam, steam(at));
        }
        let mut c = read(&stands, x, y);
        // The fan lies left of the iron.
        if at[0] > 860.0 {
            c.c = shine(c.c, at, &t, lit);
        }
        let grain = dust(x, y) * 0.02;
        p.over(c.c.map(|v| v + grain), c.a);
        p
    })
}

/// The ash that keeps the fire in: a low heap over the coals, thin where the tops show.
pub(crate) fn banked(dark: bool) -> impl Fn(f32, f32) -> Px + Sync {
    let t = tone(dark);
    move |x, y| {
        let mut p = clear();
        let at = window([1090.0, 846.0]);
        let rough = fbm(x * 0.09, y * 0.16, 54) - 0.5;
        let heap = pool(x, y, at, [73.0, 25.0]);
        let over = heap + rough * 0.10;
        if heap <= 0.0 || over <= 0.0 {
            return p;
        }
        let thin = (0.72 + 0.24 * sm(-14.0, 8.0, y - at[1]) + rough * 0.36).clamp(0.0, 0.97);
        // It is lit from above, and a little from the fire below.
        let up = sm(-20.0, 22.0, y - at[1]) * if dark { 0.05 } else { 0.05 };
        let c = m3(t.ash, t.fire[1], if dark { 0.15 } else { 0.07 });
        p.over(c.map(|v| v - up + dust(x, y) * 0.03 + rough * 0.05), sm(0.0, 0.14, over.min(heap)) * thin);
        p
    }
}

/// When the heat reaches a place, 0..1: from the middle of the bed outwards.
pub(crate) fn when(x: f32, y: f32) -> f32 {
    let h = heart();
    let far = ((x - h[0]) / 215.0).hypot((y - h[1]) / 98.0);
    (0.04 + 0.80 * far + (fbm(x * 0.03, y * 0.05, 55) - 0.5) * 0.10).clamp(0.0, 1.0)
}

/// The lumps of coal, from the back to the front: the lump and its upper face.
const COALS: &[[&[P]; 2]] = &[
    [&[[993.0, 811.0], [965.0, 813.0], [939.0, 803.0], [948.0, 786.0], [977.0, 777.0], [999.0, 794.0]], &[[986.0, 803.0], [965.0, 804.0], [945.0, 797.0], [952.0, 785.0], [974.0, 779.0], [991.0, 791.0]]],
    [&[[1045.0, 770.0], [1068.0, 786.0], [1064.0, 806.0], [1030.0, 817.0], [1002.0, 801.0], [1014.0, 775.0]], &[[1041.0, 774.0], [1058.0, 784.0], [1055.0, 798.0], [1030.0, 806.0], [1008.0, 795.0], [1018.0, 777.0]]],
    [&[[1068.0, 778.0], [1091.0, 772.0], [1110.0, 781.0], [1107.0, 799.0], [1092.0, 806.0], [1066.0, 799.0]], &[[1071.0, 779.0], [1089.0, 774.0], [1103.0, 781.0], [1101.0, 793.0], [1089.0, 798.0], [1070.0, 793.0]]],
    [&[[1109.0, 770.0], [1138.0, 764.0], [1160.0, 771.0], [1162.0, 789.0], [1134.0, 802.0], [1113.0, 795.0], [1100.0, 782.0]], &[[1113.0, 770.0], [1136.0, 765.0], [1152.0, 770.0], [1154.0, 783.0], [1132.0, 792.0], [1116.0, 787.0], [1106.0, 779.0]]],
    [&[[1232.0, 784.0], [1225.0, 803.0], [1203.0, 806.0], [1183.0, 801.0], [1182.0, 782.0], [1215.0, 778.0]], &[[1224.0, 783.0], [1219.0, 796.0], [1203.0, 798.0], [1188.0, 795.0], [1187.0, 782.0], [1212.0, 778.0]]],
    [&[[961.0, 837.0], [923.0, 826.0], [922.0, 810.0], [947.0, 799.0], [980.0, 806.0], [989.0, 827.0]], &[[958.0, 827.0], [928.0, 819.0], [928.0, 808.0], [947.0, 800.0], [972.0, 805.0], [979.0, 820.0]]],
    [&[[1006.0, 839.0], [969.0, 831.0], [979.0, 796.0], [1010.0, 795.0], [1036.0, 819.0]], &[[1002.0, 828.0], [974.0, 822.0], [981.0, 797.0], [1005.0, 796.0], [1025.0, 814.0]]],
    [&[[1074.0, 800.0], [1081.0, 820.0], [1070.0, 828.0], [1037.0, 822.0], [1029.0, 807.0], [1050.0, 798.0]], &[[1069.0, 800.0], [1074.0, 815.0], [1066.0, 820.0], [1041.0, 816.0], [1035.0, 805.0], [1051.0, 799.0]]],
    [&[[1092.0, 795.0], [1123.0, 787.0], [1141.0, 792.0], [1152.0, 809.0], [1143.0, 821.0], [1104.0, 826.0], [1086.0, 814.0]], &[[1097.0, 794.0], [1120.0, 788.0], [1134.0, 792.0], [1142.0, 804.0], [1135.0, 813.0], [1106.0, 816.0], [1092.0, 808.0]]],
    [&[[1188.0, 825.0], [1170.0, 825.0], [1151.0, 807.0], [1168.0, 796.0], [1196.0, 798.0], [1210.0, 808.0]], &[[1185.0, 817.0], [1171.0, 817.0], [1157.0, 804.0], [1170.0, 797.0], [1191.0, 798.0], [1202.0, 805.0]]],
    [&[[1265.0, 826.0], [1243.0, 840.0], [1215.0, 831.0], [1200.0, 817.0], [1217.0, 797.0], [1247.0, 795.0], [1266.0, 802.0]], &[[1257.0, 819.0], [1240.0, 829.0], [1218.0, 822.0], [1208.0, 812.0], [1220.0, 798.0], [1243.0, 797.0], [1258.0, 802.0]]],
    [&[[975.0, 830.0], [997.0, 845.0], [989.0, 857.0], [962.0, 864.0], [939.0, 860.0], [930.0, 848.0], [940.0, 832.0]], &[[970.0, 831.0], [987.0, 842.0], [981.0, 850.0], [960.0, 855.0], [943.0, 853.0], [936.0, 844.0], [944.0, 833.0]]],
    [&[[1005.0, 835.0], [1026.0, 820.0], [1056.0, 822.0], [1074.0, 842.0], [1039.0, 859.0], [1016.0, 854.0]], &[[1011.0, 832.0], [1028.0, 822.0], [1050.0, 823.0], [1064.0, 837.0], [1038.0, 849.0], [1020.0, 846.0]]],
    [&[[1081.0, 845.0], [1081.0, 823.0], [1102.0, 816.0], [1121.0, 821.0], [1127.0, 835.0], [1101.0, 848.0]], &[[1084.0, 838.0], [1085.0, 822.0], [1101.0, 818.0], [1115.0, 821.0], [1119.0, 831.0], [1100.0, 840.0]]],
    [&[[1198.0, 824.0], [1204.0, 857.0], [1185.0, 866.0], [1144.0, 863.0], [1144.0, 832.0], [1172.0, 817.0]], &[[1190.0, 826.0], [1194.0, 849.0], [1180.0, 855.0], [1149.0, 853.0], [1148.0, 831.0], [1170.0, 821.0]]],
    [&[[1265.0, 850.0], [1249.0, 866.0], [1214.0, 870.0], [1190.0, 851.0], [1195.0, 829.0], [1227.0, 817.0], [1248.0, 820.0]], &[[1253.0, 844.0], [1241.0, 855.0], [1215.0, 858.0], [1196.0, 844.0], [1200.0, 829.0], [1224.0, 820.0], [1240.0, 823.0]]],
    [&[[1039.0, 860.0], [1032.0, 874.0], [1009.0, 882.0], [986.0, 875.0], [980.0, 859.0], [1000.0, 844.0], [1015.0, 846.0]], &[[1030.0, 858.0], [1025.0, 868.0], [1007.0, 873.0], [990.0, 868.0], [986.0, 857.0], [1000.0, 847.0], [1012.0, 848.0]]],
    [&[[1074.0, 878.0], [1042.0, 870.0], [1043.0, 852.0], [1063.0, 847.0], [1100.0, 855.0], [1091.0, 874.0]], &[[1072.0, 870.0], [1047.0, 864.0], [1048.0, 851.0], [1063.0, 848.0], [1091.0, 854.0], [1085.0, 867.0]]],
    [&[[1161.0, 849.0], [1177.0, 869.0], [1163.0, 885.0], [1133.0, 886.0], [1115.0, 878.0], [1116.0, 854.0], [1136.0, 844.0]], &[[1155.0, 850.0], [1167.0, 864.0], [1157.0, 876.0], [1134.0, 876.0], [1120.0, 871.0], [1121.0, 854.0], [1136.0, 846.0]]],
    [&[[1162.0, 862.0], [1183.0, 845.0], [1206.0, 851.0], [1213.0, 872.0], [1193.0, 883.0], [1166.0, 877.0]], &[[1167.0, 860.0], [1183.0, 848.0], [1201.0, 852.0], [1206.0, 866.0], [1190.0, 874.0], [1170.0, 870.0]]],
];
