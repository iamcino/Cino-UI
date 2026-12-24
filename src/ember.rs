//! Charcoal with a fire in it: the material of UDM's own theme, given back to the kit.
//!
//! The coal is matt and gives no light back. Its light comes from inside, through the
//! cracks, and the colour of that light says how hot it is there. By day the coal is
//! covered in pale ash. The accent is the colour of the flame. Nothing here moves by
//! itself: every picture depends only on what it is asked for.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::material::{hash, m3, sd, sm, Part, Px, Surface, PAD, V};

const fn hex(v: u32) -> V {
    [(v >> 16 & 255) as f32 / 255.0, (v >> 8 & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
}

/// Smooth noise that repeats after `wrap` steps.
fn loops(x: f32, y: f32, wrap: i32, seed: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - i), ease(y - j));
    let at = |a: i32, b: i32| hash((i as i32 + a).rem_euclid(wrap), (j as i32 + b).rem_euclid(wrap), seed);
    let up = at(0, 0) + (at(1, 0) - at(0, 0)) * u;
    let down = at(0, 1) + (at(1, 1) - at(0, 1)) * u;
    up + (down - up) * v
}

/// Side of the piece of coal that is drawn once and laid side by side.
const SIDE: f32 = 256.0;

/// A crust of charcoal, in pixels of one screen scale.
struct Crust {
    side: usize,
    /// Distance to the nearest crack, 0 to 255 for 0 to 12.
    crack: Vec<u8>,
    /// How much the lump faces the light, with its grain.
    face: Vec<u8>,
    /// How well a lump burns, and slow noise for the patches of fire.
    burns: Vec<u8>,
    patch: Vec<u8>,
}

impl Crust {
    fn new(scale: f32) -> Self {
        let side = (SIDE * scale).round().max(16.0) as usize;
        let empty = || Vec::with_capacity(side * side);
        let (mut crack, mut face) = (empty(), empty());
        let (mut burns, mut patch) = (empty(), empty());
        // Burnt wood splits in blocks that are wider than they are tall.
        let (across, down) = (11, 17);
        let (cw, ch) = (SIDE / across as f32, SIDE / down as f32);
        let grain = (SIDE / 1.6) as i32;
        for j in 0..side {
            for i in 0..side {
                let (x, y) = (i as f32 / scale, j as f32 / scale);
                // Cracks run crooked.
                let bend = 13.0 * (loops(x / 16.0, y / 16.0, 16, 5) - 0.5)
                    + 3.4 * (loops(x / 4.0, y / 4.0, 64, 6) - 0.5);
                let sway = 11.0 * (loops(x / 16.0, y / 16.0, 16, 7) - 0.5)
                    + 3.4 * (loops(x / 4.0, y / 4.0, 64, 8) - 0.5);
                let (px, py) = (x + bend, y + sway);
                let (ci, cj) = ((px / cw).floor() as i32, (py / ch).floor() as i32);
                let (mut near, mut next) = ((f32::MAX, 0.0, 0.0, 0.0, 0.0), (f32::MAX, 0.0, 0.0));
                for b in cj - 1..=cj + 1 {
                    for a in ci - 1..=ci + 1 {
                        let (wa, wb) = (a.rem_euclid(across), b.rem_euclid(down));
                        let sx = (a as f32 + 0.02 + 0.96 * hash(wa, wb, 1)) * cw;
                        let sy = (b as f32 + 0.02 + 0.96 * hash(wa, wb, 2)) * ch;
                        let far = (px - sx).powi(2) + (py - sy).powi(2);
                        if far < near.0 {
                            next = (near.0, near.1, near.2);
                            near = (far, sx, sy, hash(wa, wb, 3), hash(wa, wb, 4));
                        } else if far < next.0 {
                            next = (far, sx, sy);
                        }
                    }
                }
                let apart = (next.1 - near.1).hypot(next.2 - near.2).max(0.1);
                let edge = (next.0 - near.0) / (2.0 * apart);
                crack.push((edge * 255.0 / 12.0).clamp(0.0, 255.0) as u8);
                // The light comes from the upper left.
                let lit = -((px - near.1) * 0.5 + (py - near.2) * 0.9) / ch;
                let speck = loops(x * 0.625, y * 0.625, grain, 9) - 0.5;
                let rough = loops(x / 2.0, y / 2.0, 128, 10) - 0.5;
                let v = 0.45 + 0.26 * lit + 0.42 * (near.3 - 0.5) + 0.16 * speck + 0.20 * rough;
                face.push((v.clamp(0.0, 1.0) * 255.0) as u8);
                burns.push((near.4 * 255.0) as u8);
                let wide = 0.6 * loops(x / 25.6, y / 25.6, 10, 11)
                    + 0.4 * loops(x / 10.24, y / 10.24, 25, 12);
                patch.push((wide * 255.0) as u8);
            }
        }
        Self {
            side,
            crack,
            face,
            burns,
            patch,
        }
    }

    /// Crack distance and light at a pixel.
    fn at(&self, i: usize, j: usize) -> (f32, f32) {
        let k = (j % self.side) * self.side + i % self.side;
        (
            f32::from(self.crack[k]) * (12.0 / 255.0),
            f32::from(self.face[k]) / 255.0,
        )
    }

    /// Where the fire sits: some coals burn, their neighbours are dead. The
    /// patches go by another measure than the lumps, so nothing repeats.
    fn fire(&self, i: usize, j: usize) -> f32 {
        let lump = self.burns[(j % self.side) * self.side + i % self.side];
        let (a, b) = (i * 5 / 13 % self.side, j * 5 / 13 % self.side);
        let wide = f32::from(self.patch[b * self.side + a]) / 255.0;
        let own = f32::from(lump) / 255.0 - 0.5;
        ((wide - 0.34) / 0.36 + 0.5 * own).clamp(0.0, 1.0)
    }
}

/// The crust for a screen scale, made once and shared by the threads that draw.
fn crust(scale: f32) -> Arc<Crust> {
    static MADE: Mutex<Option<HashMap<u32, Arc<Crust>>>> = Mutex::new(None);
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    let made = made.get_or_insert_with(HashMap::new);
    // A window that moves between screens needs two; more are not worth their memory.
    if made.len() > 2 && !made.contains_key(&scale.to_bits()) {
        made.clear();
    }
    made.entry(scale.to_bits()).or_insert_with(|| Arc::new(Crust::new(scale))).clone()
}

/// The light of the fire by its heat, 0 to 1: dark red, red, orange, amber. Another
/// flame colour goes through its own steps the same way, as a picture does that is
/// exposed for longer.
pub(crate) fn flame(accent: V, heat: f32) -> V {
    let most = accent.into_iter().fold(1.0 / 255.0, f32::max);
    let least = accent.into_iter().fold(1.0, f32::min) * 0.85;
    // The accent for a dark window is pale; a flame is not.
    let pure = accent.map(|c| ((c - least) / (most - least).max(1.0 / 255.0)).clamp(0.0, 1.0).powf(1.12));
    let heat = heat.clamp(0.0, 1.2);
    // Green is much brighter to the eye than blue or red.
    let bright: f32 = pure.iter().zip([0.30, 0.59, 0.11]).map(|(c, w)| c * w).sum();
    let gain = (0.42 + 1.25 * heat) * (0.60 / bright.max(0.1)).min(1.0);
    let pale = ((heat - 0.62) * 0.75).max(0.0);
    pure.map(|c| {
        let lit = (c * gain).min(1.0);
        lit + (1.0 - lit) * pale
    })
}

/// `e` to the minus `x`, near enough for light and many times quicker.
fn decay(x: f32) -> f32 {
    let t = (1.0 - x * 0.125).max(0.0);
    let t = t * t;
    let t = t * t;
    t * t
}

fn cold(dark: bool) -> (V, V) {
    if dark { (hex(0x0b0a0a), hex(0x45403c)) } else { (hex(0x7d7670), hex(0xf3efe8)) }
}

/// The painter of one surface, by the place in the picture in logical pixels.
pub(crate) fn painter(q: &Surface, scale: f32) -> impl Fn(f32, f32) -> Px + Sync {
    let (q, crust) = (*q, crust(scale));
    let shift = q.seed as usize * 37;
    move |sx, sy| {
        let (i, j) = ((sx * scale) as usize, (sy * scale) as usize);
        let (gap, face) = crust.at(i + shift * 5, j + shift * 11);
        let (x, y) = (sx - PAD, sy - PAD);
        match q.part {
            Part::Key => key(&q, scale, x, y, gap, face),
            Part::Card => card(&q, scale, x, y, gap, face),
            Part::Well => well(&q, scale, x, y, gap, face),
            Part::Scene => embers(&q, scale, x, y, gap, face, crust.fire(i + shift * 3, j + shift * 5)),
            Part::Frame => frame(&q, scale, x, y),
        }
    }
}

fn key(q: &Surface, scale: f32, x: f32, y: f32, gap: f32, face: f32) -> Px {
    let (w, h, dark) = (q.width, q.height, q.dark);
    let r = q.radius.min(w / 2.0).min(h / 2.0);
    let mut p = Px::clear();
    let whole = sd(x, y, w, h, r);
    if whole > 14.0 {
        return p;
    }
    let (low, _) = cold(dark);
    let fill = q.accent.map(|c| f32::from(c) / 255.0);
    let (rest_low, rest_high) = if dark { (hex(0x201c1a), hex(0x38322e)) } else { (hex(0xefeae3), hex(0xfffdfa)) };
    // A coal has no even rim: it is chipped a little.
    let edge = whole + 0.7 * (face - 0.5);
    let inside = (0.5 - edge * scale).clamp(0.0, 1.0);
    let (heat, press) = (q.glow.max(0.55 * q.press), q.press);
    // Around it: its shadow, and the light of the fire when it is on.
    let away = 1.0 - whole.max(0.0) / 14.0;
    let drop = sd(x, y - 1.6 * (1.0 - press), w, h, r);
    p.over(if dark { [0.0; 3] } else { hex(0x2a1c12) }, if dark { 0.55 } else { 0.26 } * (-drop.max(0.0) / 2.6).exp() * away);
    let halo = q.on * if dark { 0.20 + 0.25 * heat } else { 0.08 + 0.22 * heat } * (-edge.max(0.0) / 5.0).exp() * away;
    p.over(flame(fill, 0.50), halo);
    if inside <= 0.0 {
        return p;
    }
    // The colour runs from where it was touched.
    let far = (x - q.touch.0).hypot(y - q.touch.1);
    let reach = w.hypot(h) * 1.05;
    let on = if q.on <= 0.0 || q.on >= 1.0 { q.on } else { sm(9.0, -9.0, far - q.on * (reach + 18.0) + 9.0 + 7.0 * (face - 0.5)) };
    // The fire is under the coal: it shows at the rim first, and under the finger. The
    // middle stays calm, letters lie there.
    let rimward = decay((-edge).max(0.0) / 5.5);
    let front = if q.on > 0.0 && q.on < 1.0 { decay((far - q.on * reach).abs() / 7.0) } else { 0.0 };
    let here = (heat * (0.95 * rimward + 0.55 * press * decay(far / 13.0)) + 0.8 * front).min(1.2);
    let rest = m3(rest_low, rest_high, 0.15 + 0.85 * (0.5 + 0.55 * (face - 0.5)));
    // Cracks at rest are only a little darker than the coal.
    let seam = (-(gap - 0.25).max(0.0) / 0.6).exp();
    let rest = m3(rest, low, seam * if dark { 0.35 } else { 0.07 });
    let warm = (-(gap - 0.3 - 0.7 * press).max(0.0) / (0.45 + 0.9 * here)).exp();
    let ember = flame(fill, 0.30 + 0.55 * here);
    let off = m3(rest, ember, ((0.35 + 0.75 * warm) * here).min(1.0));
    // On: the coal glows through. Letters lie on it, so the colour only moves a little,
    // and away from theirs.
    let deep = m3(fill, low, 0.09 * (1.0 - face) + 0.05 * seam);
    let live = m3(deep, ember, 0.75 * here.min(1.0) * rimward);
    let mut shade = m3(off, live, on);
    // The rim: ash that caught the light, or the fire behind it.
    let rim = (-(edge + 0.8).abs() / 0.55).exp();
    let side = (1.0 - y / h).clamp(0.0, 1.0);
    let ash = m3(shade, if dark { hex(0x6a615b) } else { hex(0xc9c1b7) }, 0.65 * side + 0.25);
    shade = m3(shade, m3(ash, ember, (on * 0.75 + here * 0.8).min(1.0)), rim * 0.85);
    p.over(shade.map(|c| c * (1.0 - 0.10 * press)), inside);
    p
}

/// A slab with ash on it. Words lie here, so it is calm; only its rim is coal.
fn card(q: &Surface, scale: f32, x: f32, y: f32, gap: f32, face: f32) -> Px {
    let mut p = Px::clear();
    let whole = sd(x, y, q.width, q.height, q.radius);
    if whole > PAD {
        return p;
    }
    let dark = q.dark;
    let soot = if dark { [0.0; 3] } else { hex(0x2a1c12) };
    p.over(soot, (1.0 - sm(-14.0, 14.0, sd(x, y - 7.0, q.width, q.height, q.radius))) * if dark { 0.42 } else { 0.13 });
    p.over(soot, (1.0 - sm(-1.8, 1.8, sd(x, y - 1.2, q.width, q.height, q.radius))) * if dark { 0.60 } else { 0.20 });
    let edge = whole + 0.8 * (face - 0.5);
    let inside = (0.5 - edge * scale).clamp(0.0, 1.0);
    if inside <= 0.0 {
        return p;
    }
    let (a, b) = if dark { (hex(0x211c19), hex(0x2a2420)) } else { (hex(0xfbf8f4), hex(0xfffefc)) };
    let mut c = m3(a, b, face);
    // Towards the rim the ash is thinner and the cracks show.
    let bare = decay((-edge).max(0.0) / 5.0);
    let seam = (-(gap - 0.25).max(0.0) / 0.6).exp();
    c = m3(c, cold(dark).0, seam * bare * if dark { 0.55 } else { 0.20 });
    let side = (1.0 - y / q.height).clamp(0.0, 1.0);
    let rim = (-(edge + 0.8).abs() / 0.6).exp();
    c = m3(c, if dark { hex(0x6a615b) } else { hex(0xcfc7bd) }, rim * (0.35 + 0.45 * side));
    p.over(c, inside);
    p
}

/// A hollow in the ash: darker, with its own shadow at the upper left.
fn well(q: &Surface, scale: f32, x: f32, y: f32, gap: f32, face: f32) -> Px {
    let mut p = Px::clear();
    let edge = sd(x, y, q.width, q.height, q.radius) + 0.5 * (face - 0.5);
    let inside = (0.5 - edge * scale).clamp(0.0, 1.0);
    if inside <= 0.0 {
        return p;
    }
    let dark = q.dark;
    let (a, b) = if dark { (hex(0x0f0d0c), hex(0x181413)) } else { (hex(0xe3dcd3), hex(0xece6de)) };
    let mut c = m3(a, b, face);
    let seam = (-(gap - 0.2).max(0.0) / 0.5).exp();
    c = m3(c, cold(dark).0, seam * if dark { 0.30 } else { 0.045 });
    let shade = 1.0 - sm(0.0, 5.0, -sd(x - 0.8, y - 1.8, q.width, q.height, q.radius));
    c = m3(c, if dark { [0.0; 3] } else { hex(0x5a4a3c) }, shade * if dark { 0.55 } else { 0.30 });
    let foot = (-(edge + 0.7).abs() / 0.5).exp() * (y / q.height).clamp(0.0, 1.0);
    c = m3(c, if dark { hex(0x4a423d) } else { [1.0; 3] }, foot * 0.7);
    p.over(c, inside);
    p
}

fn frame(q: &Surface, scale: f32, x: f32, y: f32) -> Px {
    let mut p = Px::clear();
    let out = 1.0 - (0.5 - sd(x, y, q.width, q.height, q.radius) * scale).clamp(0.0, 1.0);
    let (far, near) = if q.dark { (0.80, 0.60) } else { (0.40, 0.24) };
    let soft = |d: f32, blur: f32| 1.0 - sm(-blur, blur, d);
    p.over([0.07, 0.04, 0.02], out * soft(sd(x, y - 5.0, q.width, q.height, q.radius), 17.0) * far);
    p.over([0.07, 0.04, 0.02], out * soft(sd(x, y - 1.0, q.width, q.height, q.radius), 3.0) * near);
    p
}

/// Hills of coal that burn along their crest; low, one line of burnt edge.
fn embers(q: &Surface, scale: f32, x: f32, y: f32, gap: f32, face: f32, fire: f32) -> Px {
    let mut p = Px::clear();
    let (w, h, dark) = (q.width, q.height, q.dark);
    if !(0.0..w).contains(&x) || !(0.0..h).contains(&y) {
        return p;
    }
    let fill = q.accent.map(|c| f32::from(c) / 255.0);
    let corner = if y > h - q.radius { sd(x, y, w, h, q.radius) } else { -1.0 };
    let cover = (0.5 - corner * scale).clamp(0.0, 1.0);
    let line = h < 100.0;
    let (low, high) = cold(dark);
    for b in 0..if line { 1 } else { 3 } {
        let far = 1.0 - b as f32 / 3.0;
        let s = b as f32 * 7.3 + q.seed as f32;
        let wave = |step: f32, seed: u32| loops(x / step + s, 0.5, 4096, seed);
        let top = if line {
            h - 5.0 - 5.0 * wave(46.0, 31) - 2.0 * wave(9.0, 32)
        } else {
            h * (0.30 + 0.24 * b as f32) + h * 0.34 * (wave(170.0, 33) - 0.5) + h * 0.10 * (wave(41.0, 34) - 0.5)
        };
        let below = y - top + 1.2 * (face - 0.5);
        let on = (below * scale + 0.5).clamp(0.0, 1.0);
        if on <= 0.0 {
            continue;
        }
        // Hottest in front and at the right, where the air comes from.
        let heat = (0.42 + 0.50 * (1.0 - far)) * (0.55 + 0.45 * x / w) * (0.60 + 0.60 * decay(below / 26.0));
        let heat = heat * (0.20 + 0.95 * fire);
        let glow = decay((gap - 0.25).max(0.0) / (0.35 + 1.25 * heat));
        let crest = decay((below - 0.4).max(0.0) / 1.2) * (0.55 + 0.45 * (1.0 - far));
        let lit = (glow * (heat * 1.5).min(1.0) + (heat - 0.22).max(0.0) * decay(gap / 6.5)).max(crest).min(1.0);
        let ash = if dark { 0.20 * (1.0 - fire) } else { 0.60 * (1.0 - fire) - 0.10 };
        let ground = m3(low, high, (face * 0.85 + ash).clamp(0.0, 1.0));
        // Smoke lies between the hills.
        let ground = m3(ground, if dark { hex(0x1a1614) } else { hex(0xf4f0ea) }, 0.55 * far);
        let c = m3(ground, flame(fill, (heat * (0.42 + 0.58 * glow)).max(crest * 0.62)), lit * (1.0 - 0.35 * far));
        p.over(c, on * cover);
    }
    p
}

/// What the window stands on: raked ash by day, soot by night.
pub(crate) fn ground(dark: bool, scale: f32) -> impl Fn(u32, u32, f32) -> Px + Sync {
    let crust = crust(scale);
    let (low, high) = if dark { (hex(0x141110), hex(0x1e1a18)) } else { (hex(0xf0ece6), hex(0xf9f7f3)) };
    move |i, j, foot| {
        let (_, face) = crust.at(i as usize * 2 / 3, j as usize * 2 / 3);
        Px { c: m3(low, high, 0.5 + 0.42 * (face - 0.5) - 0.28 * (foot - 0.5)), a: 1.0 }
    }
}

/// A line drawn with a piece of charcoal: it skips where the ground is low.
pub(crate) fn rule_at(dark: bool, seed: u32, x: f32, y: f32, u: f32) -> Px {
    let mut p = Px::clear();
    let bend = 0.5 * (loops(x / 38.0, seed as f32, 4096, 41) - 0.5);
    let wide = 0.45 + 0.35 * loops(x / 11.0, seed as f32, 4096, 42);
    let on = 1.0 - sm(wide - 0.3, wide + 0.5, (y - 2.0 - bend).abs());
    let skip = 0.45 + 0.55 * sm(0.22, 0.5, loops(x / 1.7, y / 1.1, 4096, seed + 43));
    let ends = sm(0.0, 0.02, u) * sm(1.0, 0.98, u);
    p.over(if dark { hex(0x8a7f77) } else { hex(0x3a322d) }, on * skip * ends * if dark { 0.55 } else { 0.42 });
    p
}

#[cfg(test)]
mod tests {
    use crate::material::{surface, Kind, Part, Surface, PAD};

    fn key(on: f32, press: f32, glow: f32) -> impl Fn(f32) -> f32 {
        let q = Surface { kind: Kind::Ember, part: Part::Key, width: 200., height: 40., radius: 8., dark: true, accent: [255, 122, 26], on, press, glow, touch: (40., 20.), seed: 3 };
        let picture = surface(&q, 1.);
        // How much red light a stripe of 40 px gives, by its middle.
        move |x| {
            let (w, pad) = (picture.width() as usize, PAD as usize);
            let mut sum = 0.;
            for j in pad + 6..pad + 34 {
                for i in 0..40 {
                    let p = picture.as_slice()[j * w + pad + x as usize - 20 + i];
                    sum += f32::from(p.r) - f32::from(p.b);
                }
            }
            sum / (28. * 40.)
        }
    }

    #[test]
    fn coal_glows_where_it_is_touched_and_all_over_when_on() {
        let (rest, near, on) = (key(0., 0., 0.), key(0., 0.6, 0.6), key(1., 0., 0.));
        assert!(near(40.) > rest(40.) + 8., "under the hand: {} against {}", near(40.), rest(40.));
        let gain = |x| near(x) - rest(x);
        assert!(gain(40.) > 2. * gain(170.).abs(), "not at the far end: {} against {}", gain(40.), gain(170.));
        assert!(on(40.) > rest(40.) + 20. && on(170.) > rest(170.) + 20., "on: {} and {}", on(40.), on(170.));
    }
}
