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
            iron: [hex(0x0c0b0b), hex(0x161413), hex(0x3a3531)],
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
            iron: [hex(0x2a2827), hex(0x3a3735), hex(0x4a4643)],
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

/// The iron: a kettle on its trivet. The leg at the `back` stands behind the coal.
fn iron(s: &mut Shapes, t: &Tone, back: bool) {
    let [deep, face, top] = t.iron;
    if back {
        fill(s, "M1084 742L1087 800h10L1100 742Z", deep);
        return;
    }
    fill(s, "M918 742L884 872C884 878 888 880 893 880h8L940 742ZM1262 742L1296 872C1296 878 1292 880 1287 880h-8L1240 742Z", face);
    let ring = |y: f32, h: f32| (0..=24).map(move |i| (i as f32 / 24.0 * PI).sin_cos()).map(move |(s, c)| [1090.0 + 186.0 * c, y + h * s]);
    let band: Vec<P> = ring(736.0, 24.0).chain(ring(748.0, 26.0).rev()).collect();
    s.soft(&HOME, &band, deep, 0.35);
    s.disc(&HOME, [1090.0, 736.0], [186.0, 24.0], face, 40);
    fill(s, "M1198 640C1250 628 1266 588 1296 546L1322 556C1302 616 1274 676 1208 696Z", deep);
    let mut handle = vec![[984.0, 596.0]];
    handle.extend((0..=36).map(|i| (i as f32 / 36.0 * PI).sin_cos()).map(|(s, c)| [1090.0 - 109.0 * c, 556.0 - 110.0 * s]));
    handle.push([1196.0, 596.0]);
    s.line(&HOME, &handle, 13.0, deep);
    s.line(&HOME, &path("M1028 446C1060 432 1120 432 1152 446")[0], 19.0, t.fan[1]);
    fill(s, "M956 640C956 570 1020 540 1090 540C1160 540 1224 570 1224 640C1224 700 1202 736 1182 742H998C978 736 956 700 956 640Z", face);
    fill(s, "M962 618C974 566 1028 543 1090 543C1152 543 1202 566 1216 612C1160 588 1014 588 962 618Z", top);
    s.disc(&HOME, [1090.0, 546.0], [62.0, 13.0], deep, 24);
    fill(s, "M1036 543C1046 524 1134 524 1144 543Z", top);
    s.disc(&HOME, [1090.0, 522.0], [11.0, 11.0], deep, 14);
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
            let at = [0, 1].map(|k| lump.iter().map(|p| p[k]).sum::<f32>() / 6.0);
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
        let mut c = read(&stands, x, y);
        if lit {
            // Iron takes the light of the fire on the side that faces it.
            let near = sm(AT[1] + 600.0 * SIZE, AT[1] + 752.0 * SIZE, y);
            c.c = m3(c.c, t.fire[1], near * 0.34);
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
const COALS: [[[P; 6]; 2]; 13] = [
    [[[972.0, 822.0], [965.0, 840.0], [923.0, 842.0], [909.0, 828.0], [919.0, 811.0], [961.0, 813.0]], [[966.0, 822.0], [960.0, 825.0], [926.0, 825.0], [915.0, 825.0], [923.0, 813.0], [956.0, 814.0]]],
    [[[1033.0, 805.0], [1012.0, 826.0], [977.0, 826.0], [956.0, 812.0], [969.0, 791.0], [1011.0, 788.0]], [[1025.0, 805.0], [1008.0, 807.0], [981.0, 807.0], [964.0, 807.0], [974.0, 793.0], [1008.0, 791.0]]],
    [[[1092.0, 804.0], [1083.0, 817.0], [1028.0, 814.0], [1010.0, 794.0], [1042.0, 775.0], [1070.0, 778.0]], [[1084.0, 797.0], [1078.0, 797.0], [1033.0, 797.0], [1018.0, 795.0], [1045.0, 778.0], [1067.0, 781.0]]],
    [[[1166.0, 803.0], [1135.0, 822.0], [1097.0, 816.0], [1081.0, 798.0], [1110.0, 776.0], [1149.0, 781.0]], [[1157.0, 797.0], [1133.0, 797.0], [1102.0, 797.0], [1090.0, 797.0], [1113.0, 778.0], [1144.0, 783.0]]],
    [[[1218.0, 804.0], [1209.0, 826.0], [1170.0, 827.0], [1152.0, 810.0], [1167.0, 792.0], [1214.0, 792.0]], [[1211.0, 804.0], [1204.0, 808.0], [1173.0, 808.0], [1159.0, 808.0], [1171.0, 794.0], [1209.0, 794.0]]],
    [[[1271.0, 828.0], [1254.0, 843.0], [1225.0, 844.0], [1205.0, 826.0], [1217.0, 812.0], [1254.0, 811.0]], [[1264.0, 826.0], [1251.0, 826.0], [1228.0, 826.0], [1212.0, 826.0], [1222.0, 814.0], [1251.0, 813.0]]],
    [[[1012.0, 846.0], [996.0, 860.0], [950.0, 859.0], [931.0, 844.0], [950.0, 829.0], [994.0, 823.0]], [[1005.0, 841.0], [991.0, 841.0], [955.0, 841.0], [940.0, 841.0], [955.0, 830.0], [990.0, 825.0]]],
    [[[1090.0, 836.0], [1068.0, 857.0], [1019.0, 856.0], [1000.0, 841.0], [1022.0, 818.0], [1064.0, 817.0]], [[1080.0, 836.0], [1063.0, 837.0], [1024.0, 837.0], [1009.0, 837.0], [1027.0, 820.0], [1060.0, 819.0]]],
    [[[1164.0, 844.0], [1150.0, 858.0], [1105.0, 862.0], [1075.0, 844.0], [1098.0, 818.0], [1150.0, 823.0]], [[1156.0, 839.0], [1144.0, 839.0], [1108.0, 839.0], [1084.0, 839.0], [1102.0, 821.0], [1144.0, 825.0]]],
    [[[1230.0, 840.0], [1206.0, 862.0], [1176.0, 860.0], [1160.0, 839.0], [1181.0, 821.0], [1214.0, 826.0]], [[1222.0, 840.0], [1204.0, 841.0], [1180.0, 841.0], [1167.0, 840.0], [1184.0, 824.0], [1210.0, 828.0]]],
    [[[1049.0, 869.0], [1031.0, 879.0], [994.0, 882.0], [981.0, 866.0], [995.0, 851.0], [1022.0, 848.0]], [[1042.0, 865.0], [1027.0, 865.0], [997.0, 865.0], [987.0, 865.0], [998.0, 853.0], [1020.0, 850.0]]],
    [[[1126.0, 873.0], [1108.0, 887.0], [1074.0, 888.0], [1053.0, 868.0], [1066.0, 854.0], [1102.0, 851.0]], [[1118.0, 869.0], [1104.0, 869.0], [1077.0, 869.0], [1061.0, 869.0], [1071.0, 856.0], [1099.0, 853.0]]],
    [[[1200.0, 868.0], [1187.0, 880.0], [1152.0, 884.0], [1131.0, 867.0], [1145.0, 852.0], [1188.0, 852.0]], [[1193.0, 865.0], [1182.0, 865.0], [1155.0, 865.0], [1138.0, 865.0], [1148.0, 854.0], [1183.0, 854.0]]],
];
