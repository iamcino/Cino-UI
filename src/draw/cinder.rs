//! Cinder: coal banked under its own ash. themes/cinder/theory.md says why it looks so.
//!
//! Coal takes light in: no rim, no gloss, no highlight. A shape is seen by how dark it is
//! and by its cut edge. What lands on it becomes heat, and heat is one smooth field that
//! gives its own light: dark red, red, orange, nearly white, always in that order. By day
//! the coal is covered in white ash. Nothing here moves by itself: every picture depends
//! only on what it is asked for.

use crate::draw::material::{m3, noise, sd, sm, Part, Px, Surface, PAD, V};

const fn hex(v: u32) -> V {
    [(v >> 16 & 255) as f32 / 255.0, (v >> 8 & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
}

/// What burns: coal, strontium, copper, gas, potassium. Four steps of heat each. The same
/// numbers as in themes/cinder/theme.json; `theme.py check` compares them.
#[rustfmt::skip]
const FLAMES: [[V; 4]; 5] = [
    [hex(0x4a1206), hex(0xb8380a), hex(0xf0802a), hex(0xffd8a0)],
    [hex(0x450a0c), hex(0xa8141a), hex(0xef6052), hex(0xffcbbb)],
    [hex(0x06301f), hex(0x0d7048), hex(0x35b880), hex(0xc8f5da)],
    [hex(0x0a1c4c), hex(0x1c48b8), hex(0x649df6), hex(0xd6e7ff)],
    [hex(0x2a1048), hex(0x6a35a8), hex(0xb590ec), hex(0xeedfff)],
];
/// A key that is on, and a warm hand at its hottest.
const ON: f32 = 0.76;
const HAND: f32 = 0.58;

/// The flame whose working heat is nearest to a colour.
fn flame(accent: [u8; 3]) -> &'static [V; 4] {
    let c = accent.map(|v| f32::from(v) / 255.0);
    let far = |f: &[V; 4]| {
        let to = |s: &V| s.iter().zip(c).map(|(a, b)| (a - b) * (a - b)).sum::<f32>();
        to(&f[1]).min(to(&f[2]))
    };
    FLAMES.iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(&FLAMES[0])
}
/// The light of coal at a heat of 0 to 1.
fn fire(f: &[V; 4], t: f32) -> V {
    let t = t.clamp(0.0, 1.0);
    if t < 0.34 {
        f[0].map(|v| v * t / 0.34)
    } else if t < 0.56 {
        m3(f[0], f[1], (t - 0.34) / 0.22)
    } else if t < 0.8 {
        m3(f[1], f[2], (t - 0.56) / 0.24)
    } else {
        m3(f[2], f[3], (t - 0.8) / 0.2)
    }
}
/// Ash is a fine powder: hardly any grain at arm's length.
pub(crate) fn dust(x: f32, y: f32) -> f32 {
    noise(x * 1.7, y * 1.7, 61) * 0.5 + noise(x * 0.6 + 9.0, y * 0.6, 62) * 0.3 + noise(x * 0.05 + 3.0, y * 0.05, 63) * 0.5 - 0.65
}
/// What a face shows at a heat: by night its own light, by day a solid ember in white ash.
fn heated(f: &[V; 4], face: V, e: f32, dark: bool) -> V {
    if dark {
        let (cold, own) = (1.0 - sm(0.2, 0.7, e), fire(f, e));
        std::array::from_fn(|i| face[i] * cold + own[i])
    } else {
        m3(face, f[1], sm(0.0, 0.72, e))
    }
}
/// The warmth a hand leaves in a face that is not on.
fn warmed(f: &[V; 4], c: V, w: f32, dark: bool) -> V {
    if dark {
        let own = fire(f, w * HAND);
        std::array::from_fn(|i| c[i] + own[i] * 0.9)
    } else {
        let k = (w * 0.95).min(0.72);
        std::array::from_fn(|i| c[i] * (1.0 + (f[2][i] * 0.55 + 0.52).min(0.95) * k - k))
    }
}

/// The painter of one surface, by the place in the picture in logical pixels.
pub(crate) fn painter(q: &Surface, scale: f32) -> impl Fn(f32, f32) -> Px + Sync {
    let (q, f) = (*q, flame(q.accent));
    move |sx, sy| {
        let (x, y) = (sx - PAD, sy - PAD);
        match q.part {
            Part::Key => key(&q, f, scale, x, y),
            Part::Card => card(&q, scale, x, y),
            Part::Well => well(&q, scale, x, y),
            Part::Scene => bed(&q, f, scale, x, y),
            Part::Frame => frame(&q, scale, x, y),
        }
    }
}

/// The soft shadow of a piece that stands `up` on the ash.
fn shadow(p: &mut Px, q: &Surface, r: f32, x: f32, y: f32, up: f32) {
    let d = sd(x - 2.0 * up, y - 6.0 * up, q.width, q.height, r);
    p.over(if q.dark { [0.0; 3] } else { hex(0x2a1c12) }, (1.0 - sm(-9.0 * up, 15.0 * up, d)) * if q.dark { 0.46 } else { 0.20 });
}
/// Coal by night, ash by day, with the upper cut edge one step lighter.
fn body(q: &Surface, y: f32, d: f32, night: V, day: V) -> V {
    if !q.dark {
        return day;
    }
    let cut = sm(-2.2, -0.6, d) * ((q.height * 0.5 - y) / (q.height * 0.5)).max(0.0);
    night.map(|v| v + cut * 0.055)
}

fn key(q: &Surface, f: &[V; 4], scale: f32, x: f32, y: f32) -> Px {
    let (w, h, dark) = (q.width, q.height, q.dark);
    let r = q.radius.min(w / 2.0).min(h / 2.0);
    let mut p = Px::clear();
    let d = sd(x, y, w, h, r);
    if d > 20.0 {
        return p;
    }
    let far = (x - q.touch.0).hypot(y - q.touch.1);
    // Heat runs ahead a little where it was touched, but the whole piece takes it.
    let lead = far / (w.hypot(h) + 1.0) * 0.5;
    let on = if q.on <= 0.0 || q.on >= 1.0 { q.on } else { (q.on * 1.5 - lead).clamp(0.0, 1.0) };
    let inside = (0.5 - d * scale).clamp(0.0, 1.0);
    if inside < 1.0 {
        shadow(&mut p, q, r, x, y, 0.45 * (1.0 - 0.5 * q.press));
        // What burns warms the ash around it.
        let near = (1.0 - d.max(0.0) / 20.0).powi(2);
        p.over(f[if dark { 0 } else { 2 }], q.on * near * if dark { 0.62 } else { 0.16 });
        if inside <= 0.0 {
            return p;
        }
    }
    let grain = dust(x + q.seed as f32 * 31.0, y) * 0.010;
    let face = body(q, y, d, hex(0x1a1716).map(|v| v + grain), hex(0xf8f5f1).map(|v| v + grain));
    // Even right through, a shade cooler at the edge, where air takes the heat.
    let e = on * (ON + 0.08 * q.press) * (1.0 - 0.13 * sm(-5.0, 0.0, d));
    let mut c = heated(f, face, e, dark);
    if q.glow > 0.0 && on < 1.0 {
        let wide = (w.min(h) * 1.1).max(30.0);
        c = warmed(f, c, q.glow * (-(far * far) / (wide * wide)).exp() * (1.0 - on), dark);
    }
    p.over(c, inside);
    p
}

/// A piece of coal as large as a card. Words lie here, so there is next to nothing on it.
fn card(q: &Surface, scale: f32, x: f32, y: f32) -> Px {
    let mut p = Px::clear();
    let d = sd(x, y, q.width, q.height, q.radius);
    if d > PAD {
        return p;
    }
    let inside = (0.5 - d * scale).clamp(0.0, 1.0);
    if inside < 1.0 {
        shadow(&mut p, q, q.radius, x, y, 1.0);
        if inside <= 0.0 {
            return p;
        }
    }
    let grain = dust(x + q.seed as f32 * 31.0, y);
    let night = hex(0x110f0e).map(|v| v + grain * 0.007);
    let c = body(q, y, d, night, hex(0xfbf9f6).map(|v| v + grain * 0.012));
    if inside >= 1.0 {
        return Px { c, a: 1.0 };
    }
    p.over(c, inside);
    p
}

/// A hollow in the ash, with its own shadow at the upper left.
fn well(q: &Surface, scale: f32, x: f32, y: f32) -> Px {
    let mut p = Px::clear();
    let d = sd(x, y, q.width, q.height, q.radius);
    let inside = (0.5 - d * scale).clamp(0.0, 1.0);
    if inside <= 0.0 {
        return p;
    }
    let deep = sm(-7.0, 0.0, sd(x - 1.0, y - 3.0, q.width, q.height, q.radius));
    let c = if q.dark { hex(0x161413) } else { hex(0xdad5cf) };
    p.over(c.map(|v| v * (1.0 - deep * if q.dark { 0.30 } else { 0.07 })), inside);
    p
}

fn frame(q: &Surface, scale: f32, x: f32, y: f32) -> Px {
    let mut p = Px::clear();
    let out = 1.0 - (0.5 - sd(x, y, q.width, q.height, q.radius) * scale).clamp(0.0, 1.0);
    let (far, near) = if q.dark { (0.80, 0.60) } else { (0.36, 0.22) };
    let soft = |d: f32, blur: f32| 1.0 - sm(-blur, blur, d);
    p.over([0.07, 0.04, 0.02], out * soft(sd(x, y - 5.0, q.width, q.height, q.radius), 17.0) * far);
    p.over([0.07, 0.04, 0.02], out * soft(sd(x, y - 1.0, q.width, q.height, q.radius), 3.0) * near);
    p
}

/// The bed of the fire: drifts of ash, and one broad, even warmth that comes through the
/// front one. Low, it is a single drift.
fn bed(q: &Surface, f: &[V; 4], scale: f32, x: f32, y: f32) -> Px {
    let mut p = Px::clear();
    let (w, h, dark) = (q.width, q.height, q.dark);
    if !(0.0..w).contains(&x) || !(0.0..h).contains(&y) {
        return p;
    }
    let corner = if y > h - q.radius { sd(x, y, w, h, q.radius) } else { -1.0 };
    let cover = (0.5 - corner * scale).clamp(0.0, 1.0);
    let line = h < 100.0;
    let grain = dust(x, y) * 0.02;
    // The coals lie at a third from the right; their heat has no edge.
    let across = (x - w * 0.68) / (w * 0.30).max(60.0);
    // Cold ash, a fire that is catching, and one that burns through.
    let bed = (-across * across).exp() * [0.0, 0.42, 1.0][q.stage()];
    for b in if line { 2..3 } else { 0..3 } {
        let k = b as f32 / 2.0;
        let wave = |step: f32, seed: u32| noise(x / step + b as f32 * 7.3 + q.seed as f32, 0.5, seed) - 0.5;
        let top = if line { h - 9.0 - 8.0 * wave(120.0, 31) } else { h * (0.36 + 0.20 * b as f32) + h * 0.30 * wave(210.0, 33) + h * 0.05 * wave(60.0, 34) };
        let below = y - top;
        let on = (below * scale * 0.7 + 0.5).clamp(0.0, 1.0);
        if on <= 0.0 {
            continue;
        }
        let (night, day) = (m3(hex(0x26211f), hex(0x171413), k), m3(hex(0xebe7e2), hex(0xfaf8f5), k));
        let lit = (1.0 - below / (h * 0.5)).clamp(0.0, 1.0) * if dark { 0.018 } else { 0.012 };
        let c = if dark { night } else { day }.map(|v| v + lit + grain);
        let heat = bed * k * k * sm(0.0, if line { 8.0 } else { h * 0.34 }, below);
        let c = if dark { heated(f, c, heat * 0.62, true) } else { warmed(f, c, heat * 0.75, false) };
        p.over(c, on * cover);
    }
    p
}

/// What the window stands on: fine ash, dark by night and white by day.
pub(crate) fn ground_at(dark: bool, x: f32, y: f32, foot: f32) -> Px {
    let c = if dark { hex(0x242120) } else { hex(0xece8e3) };
    let k = dust(x, y) * if dark { 0.018 } else { 0.022 } - 0.012 * (foot - 0.5);
    Px { c: c.map(|v| v + k), a: 1.0 }
}

/// A line drawn in the ash with a stick: a groove, and the ash it pushed up below.
pub(crate) fn rule_at(dark: bool, seed: u32, x: f32, y: f32, u: f32) -> Px {
    let mut p = Px::clear();
    let bend = 0.3 * (noise(x / 38.0, seed as f32, 41) - 0.5);
    let line = |at: f32| (1.0 - (y - at - bend).abs() / 0.8).clamp(0.0, 1.0);
    let ends = sm(0.0, 0.02, u) * sm(1.0, 0.98, u);
    p.over(if dark { [0.0; 3] } else { hex(0x6d6058) }, line(1.4) * ends * if dark { 0.55 } else { 0.30 });
    p.over(if dark { hex(0xcfc4bb) } else { [1.0; 3] }, line(2.4) * ends * if dark { 0.17 } else { 0.55 });
    p
}

#[cfg(test)]
mod tests {
    use crate::draw::material::{surface, Kind, Part, Surface, PAD};
    use crate::draw::Pixels;

    fn key(on: f32, press: f32, glow: f32, accent: [u8; 3]) -> impl Fn(f32) -> [f32; 3] {
        let q = Surface { kind: Kind::Cinder, part: Part::Key, width: 200., height: 40., radius: 8., dark: true, accent, on, press, glow, touch: (40., 20.), seed: 3 };
        let picture = surface::<Pixels>(&q, 1.);
        // The mean colour of a stripe of 40 px, by its middle.
        move |x| {
            let (w, pad) = (picture.width as usize, PAD as usize);
            let mut sum = [0.; 3];
            for j in pad + 6..pad + 34 {
                for i in 0..40 {
                    let p = picture.data[j * w + pad + x as usize - 20 + i];
                    for (to, from) in sum.iter_mut().zip([p[0], p[1], p[2]]) {
                        *to += f32::from(from) / (28. * 40.);
                    }
                }
            }
            sum
        }
    }
    const ORANGE: [u8; 3] = [240, 128, 42];

    #[test]
    fn a_hand_warms_the_place_and_a_choice_the_whole_piece() {
        let (rest, near, on) = (key(0., 0., 0., ORANGE), key(0., 1., 1., ORANGE), key(1., 0., 0., ORANGE));
        assert!(near(40.)[0] > rest(40.)[0] + 25., "under the hand: {:?} against {:?}", near(40.), rest(40.));
        assert!((near(170.)[0] - rest(170.)[0]).abs() < 4., "not at the far end: {:?}", near(170.));
        assert!((on(40.)[0] - on(170.)[0]).abs() < 4., "even: {:?} and {:?}", on(40.), on(170.));
        assert!(rest(40.).iter().all(|v| *v < 32.), "cold coal has no colour of its own: {:?}", rest(40.));
    }

    #[test]
    fn any_accent_burns_as_the_nearest_flame() {
        let blue = key(1., 0., 0., [10, 122, 255])(100.);
        assert!(blue[2] > blue[1] && blue[1] > blue[0], "{blue:?}");
        let pink = key(1., 0., 0., [255, 45, 85])(100.);
        assert!(pink[0] > 150. && (pink[1] - pink[2]).abs() < 40., "red, not pink: {pink:?}");
    }
}
