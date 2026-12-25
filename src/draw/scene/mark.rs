//! The mark a setup builds: the app gives its shape, and pictures of it if it has
//! any. Without pictures the kit paints the shape in the material of the scene.

use super::art::{clear, paint};
use super::lens::Piece;
use super::{Canvas, Look};
use crate::draw::cinder::dust;
use crate::draw::lacquer::{leaf, shell};
use crate::draw::material::{fbm, hash, m3, mix, noise, sm, Fibre, V};
use crate::draw::wool::{fuzz, knit, yarn};
use std::borrow::Cow;
use std::sync::Arc;

/// One bar of the mark, in a square 256 wide.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub radius: f32,
    /// The bar exists only between these two heights.
    pub above: f32,
    pub below: f32,
    /// Its colour as glass, light and dark.
    pub tint: [V; 2],
}

/// What one picture of the mark shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkPart {
    /// The whole mark before it has any colour.
    Mold,
    /// All but the last bar.
    Body,
    /// The last bar, which falls into place.
    Tip,
}

type Paint = dyn Fn(Look, bool, MarkPart, usize) -> Canvas + Send + Sync;
type Adapt = dyn Fn(Look, &mut Mark) + Send + Sync;

/// A mark. The last bar is the one that falls into place when the work is done.
#[derive(Clone)]
pub struct Mark {
    pub bars: Vec<Bar>,
    /// The way the colour runs, in the same square.
    pub flow: Vec<[f32; 2]>,
    /// The app's own pictures: look, dark, part and side in pixels.
    pub paint: Option<Arc<Paint>>,
    /// Where the hat and the snow of the Christmas scene go: x, y and size,
    /// 0, 0 and 1 for a mark whose bars start at (66, 88) and (190, 72).
    pub hat: Option<[f32; 3]>,
    pub snow: Option<[f32; 3]>,
    /// Changes the mark for one scene: another place or size among its objects, with the
    /// `flow`, `hat` and `snow` that go with it. Called often, so it only moves numbers.
    pub adapt: Option<Arc<Adapt>>,
}

impl Default for Mark {
    /// A tick whose end falls into place.
    fn default() -> Self {
        let bar = |from, to, above, below, light, dark| Bar {
            from,
            to,
            radius: 26.0,
            above,
            below,
            tint: [light, dark],
        };
        let (a, b, c) = ([56.0, 122.0], [112.0, 188.0], [202.0, 66.0]);
        Self {
            bars: vec![
                bar(a, b, -999.0, 999.0, [0.02, 0.20, 0.86], [0.09, 0.30, 1.0]),
                bar(c, b, 116.0, 999.0, [0.02, 0.46, 1.0], [0.18, 0.62, 1.0]),
                bar(c, b, -999.0, 108.0, [0.03, 0.72, 0.93], [0.25, 0.86, 1.0]),
            ],
            flow: vec![[34.0, 96.0], b, [222.0, 40.0]],
            paint: None,
            hat: Some([-10.0, 33.0, 1.0]),
            snow: Some([11.0, -7.0, 1.0]),
            adapt: None,
        }
    }
}

/// How wide a stitch of the knitted mark is.
const STITCH: f32 = 8.6;

impl Mark {
    /// The mark as it stands in the scene of a look.
    pub fn on(&self, look: Look) -> Cow<'_, Mark> {
        let Some(adapt) = &self.adapt else { return Cow::Borrowed(self) };
        let mut mark = Mark { adapt: None, ..self.clone() };
        adapt(look, &mut mark);
        Cow::Owned(mark)
    }

    /// The middle of the stitch at a point of the knitted mark, and how much later
    /// than its place it comes, as no row is even.
    pub(crate) fn stitch(&self, x: f32, y: f32) -> ([f32; 2], f32) {
        let last = self.bars.len().saturating_sub(1);
        let on = self.bars[..last].iter().rev().find(|b| b.at(x, y, 9.0).0 < 2.0);
        let Some(bar) = on else { return ([x, y], 0.0) };
        let [a, b] = bar.cloth(x, y);
        let at = knit(a, b, STITCH);
        // Row by row along the bar, the middle of a row a little ahead.
        let late = at.middle[0].abs() / bar.radius * 0.03;
        (bar.window([0.0, at.middle[1]]), late + (hash(at.i, at.j, 12) - 0.5) * 0.035)
    }
}

impl Bar {
    fn length(&self) -> f32 {
        (self.to[0] - self.from[0]).hypot(self.to[1] - self.from[1]).max(1e-3)
    }
    /// A point as cloth sees it: across the bar and along it.
    fn cloth(&self, x: f32, y: f32) -> [f32; 2] {
        let l = self.length();
        let (dx, dy) = ((self.to[0] - self.from[0]) / l, (self.to[1] - self.from[1]) / l);
        let (px, py) = (x - self.from[0], y - self.from[1]);
        [px * dy - py * dx, px * dx + py * dy]
    }
    /// The way back from `cloth`.
    fn window(&self, [a, b]: [f32; 2]) -> [f32; 2] {
        let l = self.length();
        let (dx, dy) = ((self.to[0] - self.from[0]) / l, (self.to[1] - self.from[1]) / l);
        [self.from[0] + a * dy + b * dx, self.from[1] - a * dx + b * dy]
    }
    /// Distance to the edge (inside is negative) and how far along the bar.
    pub(crate) fn at(&self, x: f32, y: f32, round: f32) -> (f32, f32) {
        let (dx, dy) = (self.to[0] - self.from[0], self.to[1] - self.from[1]);
        let len = dx.hypot(dy).max(1e-3);
        let (px, py) = (x - self.from[0], y - self.from[1]);
        let along = (px * dx + py * dy) / len;
        let h = along.clamp(0.0, len);
        let d = (px - dx / len * h).hypot(py - dy / len * h) - self.radius;
        let e = (self.above - y).max(y - self.below);
        let d = (d + round).max(0.0).hypot((e + round).max(0.0)) - round
            + (d.max(e) + round).min(0.0);
        (d, (along + self.radius) / (len + 2.0 * self.radius))
    }
}

/// The colours of the painted mark: first bar, other bars, last bar; then bare.
fn colours(look: Look, dark: bool) -> [V; 4] {
    match (look, dark) {
        (Look::Porcelain, false) => [[0.055, 0.215, 0.60], [0.13, 0.42, 0.90], [0.27, 0.54, 0.96], [0.70, 0.76, 0.84]],
        (Look::Porcelain, true) => [[0.10, 0.31, 0.78], [0.26, 0.56, 0.98], [0.58, 0.78, 1.0], [0.30, 0.35, 0.45]],
        (Look::Glass, false) => [[0.02, 0.27, 0.86], [0.08, 0.56, 1.0], [0.04, 0.70, 0.90], [0.62, 0.70, 0.82]],
        (Look::Glass, true) => [[0.10, 0.38, 0.98], [0.30, 0.74, 1.0], [0.50, 0.90, 1.0], [0.40, 0.46, 0.58]],
        (Look::Paper, false) => [[0.60, 0.155, 0.085], [0.80, 0.27, 0.155], [0.90, 0.42, 0.20], [0.86, 0.78, 0.67]],
        (Look::Paper, true) => [[0.80, 0.40, 0.17], [1.0, 0.70, 0.38], [1.0, 0.83, 0.56], [0.36, 0.26, 0.20]],
        (Look::Ink, false) => [[0.06, 0.063, 0.075], [0.10, 0.105, 0.12], [0.10, 0.105, 0.12], [0.20, 0.205, 0.225]],
        (Look::Ink, true) => [[0.90, 0.905, 0.92], [0.97, 0.972, 0.98], [0.97, 0.972, 0.98], [0.76, 0.765, 0.79]],
        (Look::Christmas, false) => [[0.045, 0.300, 0.205], [0.090, 0.450, 0.300], [0.800, 0.125, 0.095], [0.86, 0.80, 0.70]],
        (Look::Christmas, true) => [[0.045, 0.300, 0.205], [0.090, 0.450, 0.300], [0.800, 0.125, 0.095], [0.52, 0.52, 0.56]],
        (Look::Tet, false) => [[0.105, 0.045, 0.032], [0.900, 0.665, 0.270], [0.965, 0.930, 0.860], [0.300, 0.060, 0.035]],
        (Look::Tet, true) => [[0.660, 0.105, 0.060], [0.900, 0.665, 0.270], [0.965, 0.930, 0.860], [0.150, 0.062, 0.040]],
        // Embers by day, coal that gives its own light by night. Cold, both are black coal.
        (Look::Cinder, false) => [[0.560, 0.165, 0.070], [0.745, 0.255, 0.085], [0.880, 0.400, 0.140], [0.215, 0.200, 0.190]],
        (Look::Cinder, true) => [[0.610, 0.170, 0.050], [0.830, 0.310, 0.085], [0.970, 0.530, 0.200], [0.080, 0.074, 0.070]],
    }
}

/// The kit's own picture of one part, `side` pixels wide.
pub(crate) fn picture(mark: &Mark, look: Look, dark: bool, part: MarkPart, side: usize, fib: &Fibre) -> Canvas {
    let colours = colours(look, dark);
    let last = mark.bars.len().saturating_sub(1);
    let bars: Vec<(usize, &Bar)> = mark
        .bars
        .iter()
        .enumerate()
        .filter(|(i, _)| match part {
            MarkPart::Mold => true,
            MarkPart::Body => *i != last,
            MarkPart::Tip => *i == last,
        })
        .collect();
    let scale = side as f32 / 256.0;
    let paper = look == Look::Paper;
    let round = if look == Look::Ink { 4.0 } else if paper { 2.5 } else if look == Look::Christmas { 9.0 } else if look == Look::Tet || look == Look::Cinder { 5.0 } else { 7.0 };
    paint([256.0, 256.0], scale, move |x, y| {
        let mut px = clear();
        for (i, bar) in &bars {
            let (d, along) = bar.at(x, y, round);
            if d > 32.0 {
                continue;
            }
            let bare = part == MarkPart::Mold;
            let c = colours[if bare { 3 } else if *i == last { 2 } else { (*i).min(1) }];
            let cover = |d: f32| (0.5 - d * scale).clamp(0.0, 1.0);
            let soft = |ox: f32, oy: f32, blur: f32| 1.0 - sm(-blur, blur, bar.at(x - ox, y - oy, round).0);
            let e = 0.6;
            let slope = [
                (bar.at(x + e, y, round).0 - bar.at(x - e, y, round).0) / (2.0 * e),
                (bar.at(x, y + e, round).0 - bar.at(x, y - e, round).0) / (2.0 * e),
            ];
            // 1 where the edge faces the light in the upper left.
            let lit = -(slope[0] * 0.57 + slope[1] * 0.82);
            match look {
                Look::Ink => {
                    // One stroke: wet at the start, dry at the end.
                    let n = fbm(x * 0.028, y * 0.028, 60) - 0.5;
                    let f = fib.at(x * 1.1, y * 1.1);
                    let edge = d + n * 9.0 + (fbm(x * 0.11, y * 0.11, 61) - 0.5) * 5.0 - f * 1.5 + 1.5;
                    let dry = sm(0.42, 1.0, 1.0 - along) * if *i == 0 { 0.35 } else { 1.0 };
                    let across = (x - bar.from[0]) * (bar.to[1] - bar.from[1])
                        - (y - bar.from[1]) * (bar.to[0] - bar.from[0]);
                    let across = across / (bar.to[0] - bar.from[0]).hypot(bar.to[1] - bar.from[1]);
                    let gap = sm(0.62, 0.40, noise(across * 0.62, along * 3.2, 21 + *i as u32) + dry * -0.30 + 0.22);
                    // Ink gathers at the rim, and each hair of the brush leaves its line.
                    let pool = sm(-7.0, -0.5, edge);
                    let hair = noise(across * 0.95, along * 2.2, 33 + *i as u32);
                    let alpha = if bare {
                        0.20 + pool * 0.34 + sm(0.45, 0.80, hair) * 0.26
                    } else {
                        0.88 + pool * 0.10 - sm(0.55, 0.85, hair) * 0.16
                    };
                    px.over(c, (1.0 - sm(-1.0, 9.0, edge)) * 0.18 * alpha);
                    px.over(c, (1.0 - sm(-1.1, 0.8, edge)) * (1.0 - gap * dry) * alpha);
                }
                Look::Tet => {
                    // A flat board, its ground edge showing every coat.
                    px.over([0.03, 0.01, 0.0], soft(3.0, 8.0, 10.0) * 0.46);
                    px.over([0.03, 0.01, 0.0], soft(0.8, 2.2, 2.6) * 0.40);
                    let face = if bare {
                        c.map(|v| v * (0.80 + 0.44 * fbm(x * 0.03, y * 0.03, 114)))
                    } else if *i == last {
                        shell(x, y, 11.0, c, [0.36, 0.17, 0.09], 0.60)
                    } else if *i == 0 && last > 1 {
                        c.map(|v| v * (0.72 + 0.60 * fbm(x * 0.024, y * 0.024, 115)))
                    } else {
                        leaf(x * 1.25, y * 1.25, 2.0, c, [0.60, 0.16, 0.06], 0.75)
                    };
                    px.over(face, cover(d));
                    for (at, ring) in [(1.4, [0.055, 0.022, 0.015]), (4.0, [0.66, 0.13, 0.065]), (6.2, [0.93, 0.70, 0.32])] {
                        px.over(ring, (1.0 - ((d + at).abs() - 1.0).max(0.0) / 0.9).clamp(0.0, 1.0) * cover(d) * if bare { 0.55 } else { 1.0 });
                    }
                    let gloss = (1.0 - (d + 9.4).abs() / 1.8).clamp(0.0, 1.0) * lit.max(0.0).powi(2);
                    px.over([1.0; 3], gloss * if bare { 0.16 } else { 0.42 });
                }
                Look::Cinder => {
                    // Sawn coal: matt, a cut edge one step lighter, and one even heat inside.
                    let shade: V = if dark { [0.0; 3] } else { [0.16, 0.11, 0.07] };
                    px.over(shade, soft(3.0, 8.0, 10.0) * if dark { 0.46 } else { 0.26 });
                    if !bare {
                        px.over(c, (1.0 - (d.max(0.0) / 24.0)).max(0.0).powi(2) * if dark { 0.42 } else { 0.14 });
                    }
                    let cut = sm(-5.0, -1.0, d) * lit.max(0.0);
                    let cool = if bare { 0.0 } else { 0.16 * sm(-9.0, 0.0, d) };
                    let face = c.map(|v| v * (1.0 - cool) + cut * if bare { 0.055 } else { 0.02 } + dust(x * 1.7, y * 1.7) * 0.014);
                    px.over(face, cover(d));
                }
                Look::Christmas => {
                    // A stuffed toy, knitted along the bar.
                    px.over([0.02, 0.05, 0.05], soft(4.0, 10.0, 13.0) * if dark { 0.55 } else { 0.34 });
                    px.over([0.02, 0.05, 0.05], soft(1.0, 3.0, 4.0) * 0.30);
                    let [a, b] = bar.cloth(x, y);
                    let at = knit(a, b, STITCH);
                    // A band of white in the pattern, on the first bar.
                    let row = at.j - (bar.length() * 0.52 / (STITCH * 0.8)) as i32;
                    let white = !bare
                        && *i == 0
                        && last > 0
                        && match row {
                            -3 | 3 => true,
                            -1 | 1 => at.i.rem_euclid(2) == 0,
                            0 => at.i.rem_euclid(2) != 0,
                            _ => false,
                        };
                    let c = if white { [0.94, 0.95, 0.91] } else { c };
                    // Round like a cushion: the sides turn away from the light.
                    let turned = sm(-bar.radius * 0.95, 0.0, d);
                    let body = c.map(|q| q * (1.04 + lit * turned * 0.34 - turned * 0.10));
                    let edge = d + fuzz(x * 1.8, y * 1.8) * 1.8;
                    px.over(yarn(body, at.light, 0.85), cover(edge));
                }
                _ if paper => {
                    let lift = 3.0 + 3.0 * (1.0 - along.clamp(0.0, 1.0));
                    let shade: V = if dark { [0.0; 3] } else { [0.20, 0.12, 0.07] };
                    px.over(shade, soft(lift * 0.6, lift * 1.3, lift * 1.4 + 2.0) * if dark { 0.5 } else { 0.34 });
                    let d = d + (fbm(x * 0.16, y * 0.16, 3) - 0.5);
                    let f = fib.at(x, y);
                    let grain = f - fib.at(x + 2.0, y + 2.0);
                    let v = mix(1.10, 0.86, along) * (1.0 + grain * 0.14 + (fbm(x * 0.02, y * 0.02, 9) - 0.5) * 0.12);
                    let body = m3(c.map(|q| q * v), [1.0, 0.86, 0.74], f * 0.10);
                    px.over(body, cover(d));
                    let line = (1.0 - ((d + 1.1).abs() / 1.3)).clamp(0.0, 1.0) * cover(d);
                    px.over([1.0, 0.92, 0.84], line * lit.max(0.0) * 0.5);
                    px.over([0.10, 0.05, 0.02], line * (-lit).max(0.0) * 0.35);
                }
                _ => {
                    // Glaze over a full body: a dark foot, a light rim, a window.
                    let shade: V = if dark { [0.0, 0.0, 0.02] } else { [0.05, 0.14, 0.36] };
                    px.over(shade, soft(3.5, 11.0, 13.0) * if dark { 0.6 } else { 0.30 });
                    px.over(shade, soft(0.8, 3.0, 3.5) * 0.4);
                    let r = bar.radius * 0.92;
                    let s = (-d / r).clamp(0.02, 1.0);
                    let steep = 0.74 * (1.0 - s) / (1.0 - (1.0 - s) * (1.0 - s)).sqrt().max(0.16);
                    let k = 1.0 / ((slope[0].powi(2) + slope[1].powi(2)) * steep * steep + 1.0).sqrt();
                    let n = [slope[0] * steep * k, slope[1] * steep * k, k];
                    let sun = ((n[0] * -0.42 + n[1] * -0.60 + n[2] * 0.68 + 0.55) / 1.55 - 0.36) / 0.62;
                    let mut body = m3(c.map(|v| v * 0.52), m3(c, [1.0; 3], 0.13), sun.clamp(0.0, 1.0));
                    let pool = (1.0 - sm(0.0, 5.0, -d)) * 0.55 + fbm(x * 0.05, y * 0.05, 5) * 0.16;
                    body = m3(body, c.map(|v| v * 0.42), pool.clamp(0.0, 1.0));
                    let rim = sm(1.5, 4.0, -d) * (1.0 - sm(4.0, 9.0, -d)) * lit.max(0.0);
                    px.over(m3(body, [1.0; 3], rim * 0.30), cover(d));
                    let (u, v) = (n[0] * 0.9 + 0.40, n[1] * 0.9 + 0.44);
                    let pane = |t: f32| sm(0.17, 0.13, t.abs()) * sm(0.006, 0.018, t.abs());
                    let near = 1.0 - sm(0.20, 0.52, along);
                    px.over([1.0; 3], cover(d) * pane(u) * pane(v) * mix(0.10, 0.86, near));
                }
            }
        }
        px
    })
}

/// The mark as an icon for the tray, a title row or the taskbar: straight RGBA, `side`
/// pixels each way, for a bar that is `dark` or light. `lit` false is the resting state,
/// the material before it has any colour. Add an update dot with
/// [`crate::tray::paint_update_dot`].
///
/// From 48 pixels on it is the mark in its material, the app's own pictures if it has any.
/// Below that no material can be seen, so the bars are flat, in the colours of the
/// material, set to stand off the bar and with at least a pixel between them.
pub fn icon(mark: &Mark, look: Look, dark: bool, lit: bool, side: usize) -> Vec<u8> {
    let side = side.clamp(1, 512);
    let last = mark.bars.len().saturating_sub(1);
    if side >= 48 {
        // Twice as fine, then halved: an edge of cloth or ink keeps its shape.
        let fine = side * 2;
        let part = |part| match &mark.paint {
            Some(own) => own(look, dark, part, fine),
            None => picture(mark, look, dark, part, fine, crate::draw::material::fibres()),
        };
        let mut whole = part(if lit { MarkPart::Body } else { MarkPart::Mold });
        if lit {
            whole.lay(&part(MarkPart::Tip));
        }
        return straight(side, |x, y| {
            let (w, h) = (whole.width.max(1), whole.height.max(1));
            let mut sum = [0.0; 4];
            for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let p = whole.pixels[(y * 2 + oy).min(h - 1) * w + (x * 2 + ox).min(w - 1)];
                for (s, v) in sum.iter_mut().zip(p) {
                    *s += v as f32 / 1020.0;
                }
            }
            // Cold coal and bare lacquer are as dark as the bar: here they lie under ash or dust.
            let dust = if !dark || lit { 0.0 } else if look == Look::Cinder { 0.27 } else if look == Look::Tet { 0.20 } else { 0.0 };
            let dust = dust * sum[3].powi(6);
            sum[..3].iter_mut().for_each(|v| *v += dust);
            sum
        });
    }
    let shown = colours(look, dark).map(|c| stands_off(c, dark));
    let edge = |at: f32, i: usize, f: fn(f32, f32) -> f32| mark.bars.iter().map(|b| f(b.from[i], b.to[i]) + at * b.radius).fold(f32::NAN, f);
    let (low, high) = ([0, 1].map(|i| edge(-1.0, i, f32::min)), [0, 1].map(|i| edge(1.0, i, f32::max)));
    let size = (high[0] - low[0]).max(high[1] - low[1]);
    if !(size > 0.0) {
        return vec![0; side * side * 4];
    }
    // The mark fills the icon but for a margin of about a sixteenth.
    let step = size / (side as f32 * 0.90);
    let middle = [0, 1].map(|i| (low[i] + high[i]) / 2.0);
    let gap = (step * 0.62 - 4.0).max(0.0);
    let bars: Vec<Bar> = mark.bars.iter().map(|b| Bar { above: b.above + gap, below: b.below - gap, ..*b }).collect();
    straight(side, |px, py| {
        let mut sum = [0.0f32; 4];
        for k in 0..16 {
            let at = |p: usize, k: usize, m: f32| m + (p as f32 + (k as f32 + 0.5) / 4.0 - side as f32 / 2.0) * step;
            let (x, y) = (at(px, k % 4, middle[0]), at(py, k / 4, middle[1]));
            let hit = bars.iter().enumerate().rev().find(|(_, bar)| bar.at(x, y, 0.0).0 <= 0.0);
            if let Some((i, _)) = hit {
                let c = shown[if !lit { 3 } else if i == last { 2 } else { i.min(1) }];
                for (s, v) in sum.iter_mut().zip([c[0], c[1], c[2], 1.0]) {
                    *s += v / 16.0;
                }
            }
        }
        sum
    })
}

/// Pixels painted with the colour multiplied by its cover, as straight RGBA.
fn straight(side: usize, paint: impl Fn(usize, usize) -> [f32; 4]) -> Vec<u8> {
    let mut out = Vec::with_capacity(side * side * 4);
    for i in 0..side * side {
        let [r, g, b, a] = paint(i % side, i / side);
        out.extend([r, g, b].map(|v| (v / a.max(1e-4) * 255.0).round().clamp(0.0, 255.0) as u8));
        out.push((a * 255.0).round() as u8);
    }
    out
}

/// The colour, moved towards white or black until it is 3:1 on the taskbar of Windows 11.
fn stands_off(c: V, dark: bool) -> V {
    let light = |c: V| {
        let [r, g, b] = c.map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (bar, end) = if dark { (0.0137, [1.0; 3]) } else { (0.855, [0.0; 3]) };
    let ratio = |c: V| {
        let l = light(c);
        (l.max(bar) + 0.05) / (l.min(bar) + 0.05)
    };
    (0..=20).map(|k| m3(c, end, k as f32 * 0.05)).find(|c| ratio(*c) >= 3.1).unwrap_or(end)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Small icons can be told from the bar they lie on, lit from resting, in every material.
    #[test]
    fn an_icon_is_seen_on_both_bars_and_tells_its_state() {
        let mark = Mark::default();
        for look in Look::ALL {
            for dark in [false, true] {
                for side in [16, 20, 24, 32, 48] {
                    let [on, off] = [true, false].map(|lit| icon(&mark, look, dark, lit, side));
                    assert_eq!(on.len(), side * side * 4);
                    assert_ne!(on, off, "{look:?} {dark} {side}");
                    for (name, icon) in [("on", &on), ("off", &off)] {
                        let solid = icon.chunks(4).filter(|p| p[3] > 90).count();
                        assert!(solid * 12 > side * side, "{look:?} {dark} {side} {name}: {solid} solid pixels");
                        let light = icon.chunks(4).filter(|p| p[3] > 90).map(|p| p[..3].iter().map(|v| *v as usize).sum::<usize>() / 3).sum::<usize>() / solid;
                        assert!(light.abs_diff(if dark { 32 } else { 238 }) > 30, "{look:?} {dark} {side} {name}: {light}");
                        assert_eq!(icon[3], 0, "{look:?} {dark} {side}: the corner is clear");
                    }
                }
            }
        }
    }

    /// A mark that moves for one look is painted, coloured and dressed where it moved to.
    #[test]
    fn a_mark_can_stand_elsewhere_in_each_scene() {
        let plain = Mark::default();
        let moved = Mark {
            adapt: Some(Arc::new(|look, mark| {
                if look == Look::Tet {
                    mark.bars.iter_mut().for_each(|b| (b.from[1], b.to[1]) = (b.from[1] + 40.0, b.to[1] + 40.0));
                    mark.flow.iter_mut().for_each(|p| p[1] += 40.0);
                    mark.hat = None;
                }
            })),
            ..Mark::default()
        };
        assert_eq!(moved.on(Look::Paper).bars, plain.bars);
        assert_eq!(moved.on(Look::Paper).flow, plain.flow);
        let there = moved.on(Look::Tet);
        assert_eq!(there.flow[0], [34.0, 136.0]);
        assert!(there.hat.is_none() && there.adapt.is_none());
        let body = |mark: &Mark, look| crate::draw::scene::art::one(crate::draw::scene::art::slot::BODY, look, false, 0.25, mark);
        for (look, same) in [(Look::Paper, true), (Look::Tet, false)] {
            let (a, b) = (body(&plain, look), body(&moved, look));
            assert_eq!(a.image.pixels == b.image.pixels, same, "{look:?}: the picture");
            assert_eq!(a.when.map(|w| w.values) == b.when.map(|w| w.values), same, "{look:?}: when the colour comes");
        }
    }

    #[test]
    fn odd_sizes_and_an_empty_mark_draw_without_a_panic() {
        let none = Mark { bars: vec![], flow: vec![], ..Mark::default() };
        for side in [0, 1, 3, 47, 49] {
            for mark in [&Mark::default(), &none] {
                assert_eq!(icon(mark, Look::Ink, true, true, side).len(), side.max(1).pow(2) * 4);
            }
        }
    }

    /// `ICON_SHEET=folder` writes every icon to look at.
    #[test]
    #[ignore = "writes pictures to look at"]
    fn icons() {
        let folder = std::env::var("ICON_SHEET").expect("ICON_SHEET names a folder");
        for look in Look::ALL {
            for (dark, lit, side) in [false, true].iter().flat_map(|d| [true, false].map(|l| (*d, l))).flat_map(|(d, l)| [16, 24, 32, 64].map(|s| (d, l, s))) {
                std::fs::write(format!("{folder}/{}-{}-{}-{side}.rgba", look as u8, dark as u8, lit as u8), icon(&Mark::default(), look, dark, lit, side)).unwrap();
            }
        }
    }
}

/// When the colour reaches a point, 0..1 along the way it runs.
pub(crate) fn reached(flow: &[[f32; 2]], x: f32, y: f32) -> f32 {
    let legs = || flow.windows(2).map(|w| (w[0], w[1], (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]).max(1e-3)));
    let total: f32 = legs().map(|l| l.2).sum::<f32>().max(1e-3);
    let (mut best, mut at, mut before) = (f32::MAX, 0.0, 0.0);
    for (a, b, len) in legs() {
        let along = ((x - a[0]) * (b[0] - a[0]) + (y - a[1]) * (b[1] - a[1])) / (len * len);
        let t = along.clamp(0.0, 1.0);
        let d = (x - mix(a[0], b[0], t)).hypot(y - mix(a[1], b[1], t));
        // Inside a bend the first leg to pass a point colours it.
        let wide = d.max(46.0);
        if wide < best {
            (best, at) = (wide, before + t * len);
        }
        before += len;
    }
    at / total
}

/// How a bar is moved while it falls: by, turned, sized; about `pivot`.
pub(crate) struct Move {
    pub by: [f32; 2],
    pub turn: f32,
    pub size: f32,
    pub pivot: [f32; 2],
}

impl Bar {
    /// The bar as a lens in the window. The level cuts stay level while it falls.
    pub(crate) fn piece(&self, area: [f32; 4], dark: bool, m: &Move) -> Piece {
        let k = area[2] / 256.0;
        let (s, c) = m.turn.sin_cos();
        let place = |p: [f32; 2]| {
            let (x, y) = (area[0] + p[0] * k - m.pivot[0], area[1] + p[1] * k - m.pivot[1]);
            [
                m.pivot[0] + m.by[0] + (x * c - y * s) * m.size,
                m.pivot[1] + m.by[1] + (x * s + y * c) * m.size,
            ]
        };
        let level = |y: f32| m.pivot[1] + m.by[1] + (area[1] + y * k - m.pivot[1]) * m.size;
        Piece {
            from: place(self.from),
            to: place(self.to),
            radius: self.radius * k * m.size,
            above: level(self.above),
            below: level(self.below),
            tint: self.tint[dark as usize],
            fill: 0.0,
            alpha: 1.0,
            flash: 0.0,
        }
    }
}
