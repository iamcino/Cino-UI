//! Draws a scene without a graphics card: the fallback.

use super::art::{self, slot, Picture};
use super::lens::Lens;
use super::mark::Mark;
use super::raster::Band;
use super::story::{frame, Layer, Mode, Op, Pose, RING, SWEEP};
use super::{crystal, fold, over, ribbon, smooth, Canvas, Look, HEIGHT, WIDTH};
use std::sync::Arc;

/// The painted pictures of one look. Cheap to copy; missing ones are skipped.
#[derive(Clone, Default)]
pub struct Pictures(pub(crate) [Option<Arc<Picture>>; slot::COUNT]);

impl Pictures {
    /// Paints everything a look needs, at once.
    pub fn paint(look: Look, dark: bool, scale: f32, mark: &Mark) -> Self {
        let mut all = Self::default();
        Self::each(look, dark, scale, mark, |i, p| {
            all.0[i] = Some(p);
            true
        });
        all
    }
    /// Paints one after the other, first what shows first, until `ready` says no.
    pub fn each(
        look: Look,
        dark: bool,
        scale: f32,
        mark: &Mark,
        mut ready: impl FnMut(usize, Arc<Picture>) -> bool,
    ) {
        for &i in art::list(look) {
            if !ready(i, Arc::new(art::one(i, look, dark, scale, mark))) {
                return;
            }
        }
    }
    pub fn set(&mut self, slot: usize, picture: Arc<Picture>) {
        self.0[slot] = Some(picture);
    }
    /// Lets go of the present once it is open.
    pub fn unwrapped(&mut self) {
        self.0[slot::WRAP..slot::MOLD].fill(None);
    }
}

/// Keep one per window: the optics of the glass are kept in it.
#[derive(Default)]
pub struct Cpu {
    lens: Lens,
    soft: Option<Canvas>,
}

impl Cpu {
    /// Draws the scene over all of `canvas`.
    pub fn draw(&mut self, canvas: &mut Canvas, pose: &Pose, pictures: &Pictures, mark: &Mark) {
        let frame = frame(pose, mark);
        for op in &frame.ops {
            match op {
                Op::Layer(l) => {
                    if let Some(p) = &pictures.0[l.slot] {
                        layer(canvas, l, p, frame.ring);
                    }
                }
                Op::Shapes(s) if s.corners.is_empty() => {}
                Op::Shapes(s) => canvas.bands(|b| s.draw(b)),
                Op::Fold(corners, alpha) => {
                    canvas.bands(|b| fold::draw(b, corners, art::washi(), pose.dark, *alpha));
                }
                Op::Stream(stream) => {
                    // The ribbon has no fine detail, so one pixel per point will do.
                    if canvas.scale > 1.2 {
                        let soft = self.soft.get_or_insert_with(|| Canvas::new(WIDTH, HEIGHT, 1.0));
                        soft.pixels.fill([0; 4]);
                        ribbon::draw(soft, stream);
                        canvas.lay(soft);
                    } else {
                        ribbon::draw(canvas, stream);
                    }
                    let corners = crystal::mesh(stream);
                    canvas.bands(|b| crystal::draw(b, &corners, stream));
                }
                Op::Lens(pieces) => self.lens.draw(canvas, pieces, pose.dark),
            }
        }
    }
}

/// One picture, moved, folded, bent and revealed as the layer says.
fn layer(canvas: &mut Canvas, l: &Layer, p: &Picture, ring: f32) {
    if l.alpha <= 0.002 || l.reach <= 0.0 || l.size <= 0.0 {
        return;
    }
    let [ax, ay, aw, ah] = l.area;
    let image = &p.image;
    let (sin, cos) = l.turn.sin_cos();
    let bends = ring > 0.0 && l.ring > 0.0;
    let warps = bends || l.fold.abs() > 0.001 || l.bob[0] > 0.0;
    // The rows and columns it can touch.
    let mut reach = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for (u, v) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let (x, y) = (ax + aw * u - l.pivot[0], ay + ah * v - l.pivot[1]);
        let x2 = l.pivot[0] + l.by[0] + (x * cos - y * sin) * l.size;
        let y2 = l.pivot[1] + l.by[1] + (x * sin + y * cos) * l.size;
        reach = [reach[0].min(x2), reach[1].min(y2), reach[2].max(x2), reach[3].max(y2)];
    }
    if l.sky {
        reach[1] = reach[1].min(0.0);
    }
    if warps {
        // A folded sheet leans out of its box.
        reach = [reach[0] - 60.0, reach[1] - 30.0, reach[2] + 60.0, reach[3] + 30.0];
    }
    let scale = canvas.scale;
    let [x0, y0, x1, y1] = reach.map(|v| (v * scale).round().max(0.0) as usize);
    let (x1, y1) = ((x1 + 1).min(canvas.width), (y1 + 1).min(canvas.height));
    let still = !warps && l.turn == 0.0 && l.size == 1.0 && l.by == [0.0; 2];
    let same = still
        && (image.width as f32 - aw * scale).abs() < 1.0
        && (image.height as f32 - ah * scale).abs() < 1.0;
    let (sx, sy) = (image.width as f32 / aw, image.height as f32 / ah);
    let shade = Shade::new(l, p);
    canvas.bands(|band: &mut Band| {
        let width = band.width;
        for (j, row) in band.rows.chunks_mut(width).enumerate() {
            let y = band.top + j;
            if y < y0 || y >= y1 || x0 >= x1 {
                continue;
            }
            let py = (y as f32 + 0.5) / scale;
            if same {
                // Pixel on pixel.
                let (ox, oy) = ((ax * scale).round() as isize, (ay * scale).round() as isize);
                let iy = y as isize - oy;
                if iy < 0 || iy >= image.height as isize {
                    continue;
                }
                let line = &image.pixels[iy as usize * image.width..][..image.width];
                let copy = l.mode == Mode::Plain && l.alpha >= 1.0 && l.sweep[1] <= 0.0;
                for (x, px) in row.iter_mut().enumerate().take(x1).skip(x0) {
                    let ix = x as isize - ox;
                    if ix < 0 || ix >= image.width as isize || line[ix as usize][3] == 0 {
                        continue;
                    }
                    let c = line[ix as usize];
                    if copy && c[3] == 255 {
                        *px = c;
                        continue;
                    }
                    let c = c.map(|v| v as f32 / 255.0);
                    let u = (ix as f32 + 0.5) / image.width as f32;
                    let v = (iy as f32 + 0.5) / image.height as f32;
                    shade.put(px, c, u, v, (x as f32 + 0.5) / scale, py);
                }
                continue;
            }
            for (x, px) in row.iter_mut().enumerate().take(x1).skip(x0) {
                let point = [(x as f32 + 0.5) / scale, py];
                let mut q = point;
                if bends {
                    let e = [q[0] - RING[0], q[1] - RING[1]];
                    let r = e[0].hypot(e[1]) + 0.001;
                    let k = (r - ring * 620.0) / 70.0;
                    if k.abs() < 3.0 {
                        let push = (k * 3.1).sin() * (-k * k).exp() * l.ring * (-ring * 1.6).exp() / r;
                        q = [q[0] - e[0] * push, q[1] - e[1] * push];
                    }
                }
                let (dx, dy) = (q[0] - l.by[0] - l.pivot[0], q[1] - l.by[1] - l.pivot[1]);
                q = [
                    l.pivot[0] + (cos * dx + sin * dy) / l.size,
                    l.pivot[1] + (-sin * dx + cos * dy) / l.size,
                ];
                let mut light = 1.0;
                if warps {
                    (q, light) = bend(l, q);
                }
                let (u, v) = ((q[0] - ax) / aw, (q[1] - ay) / ah);
                if !(0.0..=1.0).contains(&u) || v > 1.0 || (v < 0.0 && !l.sky) {
                    continue;
                }
                let v = v.max(0.0);
                let mut c = look_up(image, (q[0] - ax) * sx, v * ah * sy);
                if c[3] <= 0.0 {
                    continue;
                }
                for c in &mut c[..3] {
                    *c *= light;
                }
                shade.put(px, c, u, v, point[0], point[1]);
            }
        }
    });
}

/// Folding towards the back about the foot, and bobbing on water.
fn bend(l: &Layer, q: [f32; 2]) -> ([f32; 2], f32) {
    let [mut x, mut y] = q;
    let mut light = 1.0;
    if l.fold.abs() > 0.001 {
        let foot = l.area[1] + l.area[3] + 10.0;
        let (sin, cos) = (l.fold * std::f32::consts::FRAC_PI_2).sin_cos();
        let up = (foot - y) / cos.max(0.01);
        let z = 1.0 + up * sin * 0.0011;
        y = foot - up * z;
        x = 380.0 + (x - 380.0) * z;
        light = 1.0 - l.fold * 0.62;
    }
    let [much, t] = l.bob;
    if much > 0.0 {
        let (x0, y0) = (x, y);
        x += much * 0.55 * (y0 * 0.016 + t * 1.1).sin();
        y += much * ((x0 * 0.011 - t * 1.6).sin() + 0.35 * (x0 * 0.0253 - t * 2.72).sin());
    }
    ([x, y], light)
}

/// Bilinear, in pixels of the picture.
#[inline]
fn look_up(image: &Canvas, x: f32, y: f32) -> [f32; 4] {
    let (w, h) = (image.width, image.height);
    let x = (x - 0.5).clamp(0.0, (w - 1) as f32);
    let y = (y - 0.5).clamp(0.0, (h - 1) as f32);
    let (i, j) = (x as usize, y as usize);
    let (fx, fy) = (x - i as f32, y - j as f32);
    let (i2, j2) = ((i + 1).min(w - 1), (j + 1).min(h - 1));
    let p = &image.pixels;
    let (a, b, c, d) = (p[j * w + i], p[j * w + i2], p[j2 * w + i], p[j2 * w + i2]);
    if a[3] | b[3] | c[3] | d[3] == 0 {
        return [0.0; 4];
    }
    std::array::from_fn(|k| {
        let t = a[k] as f32 + (b[k] as f32 - a[k] as f32) * fx;
        let u = c[k] as f32 + (d[k] as f32 - c[k] as f32) * fx;
        (t + (u - t) * fy) / 255.0
    })
}

struct Shade<'a> {
    l: &'a Layer,
    p: &'a Picture,
}

impl<'a> Shade<'a> {
    fn new(l: &'a Layer, p: &'a Picture) -> Self {
        Self { l, p }
    }
    /// `u`, `v`: place in the picture. `x`, `y`: place in the window.
    #[inline]
    fn put(&self, px: &mut [u8; 4], mut c: [f32; 4], u: f32, v: f32, x: f32, y: f32) {
        let l = self.l;
        let mut cover = 1.0;
        if let (Some(when), true) = (&self.p.when, l.mode != Mode::Plain) {
            let (w, h) = (when.width, when.height);
            let (x, y) = ((u * w as f32 - 0.5).max(0.0), (v * h as f32 - 0.5).max(0.0));
            let (i, j) = ((x as usize).min(w - 1), (y as usize).min(h - 1));
            let (fx, fy) = (x - i as f32, y - j as f32);
            let (i2, j2) = ((i + 1).min(w - 1), (j + 1).min(h - 1));
            let g = |i: usize, j: usize| when.values[j * w + i] as f32;
            let (t, b) = (
                g(i, j) + (g(i2, j) - g(i, j)) * fx,
                g(i, j2) + (g(i2, j2) - g(i, j2)) * fx,
            );
            let m = (t + (b - t) * fy) / 255.0;
            let wide = match l.mode {
                Mode::Glaze => 0.07,
                Mode::Ink => 0.16,
                Mode::Polish => 0.13,
                Mode::Glow => 0.40,
                _ => 0.05,
            };
            let z = (l.reach * (1.0 + wide) - m) / wide;
            cover = smooth(z);
            if cover <= 0.0 {
                return;
            }
            if z > 7.0 {
                // Long dry.
            } else if l.mode == Mode::Ink {
                // Wet ink is darker, and the darkest is just behind the edge.
                let wet = (-((z - 1.2) / 1.5).powi(2)).exp();
                let a = c[3];
                let n = (a * cover * (1.0 + 1.15 * wet) + wet * cover * a * 0.10).min(1.0);
                for c in &mut c[..3] {
                    *c *= n / a.max(1e-4);
                }
                c[3] = n;
                cover = 1.0;
            } else if l.mode == Mode::Polish {
                // Brown you can almost see through, a red film, then the picture.
                let seen = [c[0], c[1], c[2]];
                let brown = [0.27, 0.10, 0.045];
                let red = [seen[0] * 0.80 + 0.06, seen[1] * 0.40 + 0.012, seen[2] * 0.26 + 0.004];
                let gold = (-((z - 0.16) / 0.05).powi(2)).exp() + 0.8 * (-((z - 0.46) / 0.05).powi(2)).exp();
                let (a, b) = (smooth((z - 0.34) / 0.14), smooth((z - 0.66) / 0.24));
                for k in 0..3 {
                    let v = brown[k] * 0.55 + seen[k] * 0.22;
                    let v = v + (red[k] - v) * a;
                    c[k] = v + (seen[k] - v) * b + gold * [0.23, 0.13, 0.044][k];
                }
                cover = smooth(z / 0.12);
            } else if l.mode == Mode::Glaze && m > 0.5 {
                let glint = (-((z - 1.4) / 0.9).powi(2)).exp() * 0.35 * c[3];
                for c in &mut c[..3] {
                    *c += glint;
                }
            }
        }
        if l.sweep[1] > 0.0 {
            let b = (x * 0.86 + y * 0.5 - l.sweep[0]) / SWEEP;
            let light = (-b * b).exp() * l.sweep[1] * c[3];
            for c in &mut c[..3] {
                *c += light;
            }
        }
        let k = l.alpha * cover;
        let a = c[3] * k;
        over(px, [c[0], c[1], c[2]].map(|v| (v * k).min(1.0)), a);
    }
}
