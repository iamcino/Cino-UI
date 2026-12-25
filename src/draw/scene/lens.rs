//! A mark cut from Liquid Glass: each piece bends the scene behind it.
//!
//! The optics are those of [`crate::glass`]: a squircle bevel, Snell's law for
//! each part of the spectrum, and Fresnel at the rim.

use super::{mix, over, smooth, Canvas};

/// One capsule of the mark, cut by two level lines. All in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub radius: f32,
    /// The capsule exists only between these two heights.
    pub above: f32,
    pub below: f32,
    pub tint: [f32; 3],
    /// 0..1: how far the colour has run from `from` to `to`.
    pub fill: f32,
    pub alpha: f32,
    /// 0..1 light held in the glass for a moment.
    pub flash: f32,
}

impl Piece {
    fn distance(&self, x: f32, y: f32) -> f32 {
        let (dx, dy) = (self.to[0] - self.from[0], self.to[1] - self.from[1]);
        let (px, py) = (x - self.from[0], y - self.from[1]);
        let h = ((px * dx + py * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        let d = (px - dx * h).hypot(py - dy * h) - self.radius;
        let e = (self.above - y).max(y - self.below);
        let r = 12.0;
        (d + r).max(0.0).hypot((e + r).max(0.0)) - r + (d.max(e) + r).min(0.0)
    }
}

const BEVEL: f32 = 23.0;
const THICK: f32 = 46.0;
const SHADOW: f32 = 34.0;

/// One pixel inside the glass: all that depends on the shape alone.
struct Cell {
    x: u32,
    /// Where the two ends of the spectrum land, from here, in physical pixels.
    ends: [[f32; 2]; 2],
    mirror: [f32; 2],
    fresnel: f32,
    /// 0 at the rim, 1 on the flat.
    flat: f32,
    along: f32,
    ring: f32,
    rim: f32,
    cover: f32,
}

/// The shape of one piece, worked out once and kept while it stays the same.
struct Shape {
    key: ([f32; 2], [f32; 2], [f32; 4], usize, usize),
    area: [usize; 4],
    /// Per row of `area`: the first cell and the first shadow pixel.
    rows: Vec<(usize, usize)>,
    cells: Vec<Cell>,
    shadow: Vec<(u32, f32)>,
}

/// The mark. Keep one between frames: the optics are kept with it.
#[derive(Default)]
pub struct Lens {
    shapes: Vec<Shape>,
}

impl Lens {
    /// Draws the pieces in order; a later piece sees the earlier ones.
    pub fn draw(&mut self, canvas: &mut Canvas, pieces: &[Piece], dark: bool) {
        self.shapes.truncate(pieces.len());
        for (i, piece) in pieces.iter().enumerate() {
            let limits = [piece.radius, piece.above, piece.below, canvas.scale];
            let key = (piece.from, piece.to, limits, canvas.width, canvas.height);
            if self.shapes.get(i).is_none_or(|s| s.key != key) {
                let mut shape = Shape::new(piece, canvas);
                shape.key = key;
                if i < self.shapes.len() {
                    self.shapes[i] = shape;
                } else {
                    self.shapes.push(shape);
                }
            }
            if piece.alpha > 0.002 {
                self.shapes[i].draw(canvas, piece, dark);
            }
        }
    }
}

impl Shape {
    fn new(piece: &Piece, canvas: &Canvas) -> Self {
        let (width, height, scale) = (canvas.width, canvas.height, canvas.scale);
        let pad = piece.radius + SHADOW + 16.0;
        let clip = |v: f32, max: usize| ((v * scale).max(0.0) as usize).min(max);
        let x0 = clip(piece.from[0].min(piece.to[0]) - pad, width);
        let x1 = clip(piece.from[0].max(piece.to[0]) + pad, width);
        let y0 = clip(
            (piece.from[1].min(piece.to[1]) - pad).max(piece.above - SHADOW),
            height,
        );
        let y1 = clip(
            (piece.from[1].max(piece.to[1]) + pad).min(piece.below + SHADOW + 16.0),
            height,
        );
        let (dx, dy) = (piece.to[0] - piece.from[0], piece.to[1] - piece.from[1]);
        let long = dx.hypot(dy).max(1e-5);
        let mut shape = Self {
            key: Default::default(),
            area: [x0, y0, x1.max(x0), y1.max(y0)],
            rows: vec![(0, 0)],
            cells: Vec::new(),
            shadow: Vec::new(),
        };
        for py in y0..y1 {
            for px in x0..x1 {
                let (x, y) = ((px as f32 + 0.5) / scale, (py as f32 + 0.5) / scale);
                let d = piece.distance(x, y);
                if d > 0.0 {
                    let s = piece.distance(x - 5.0, y - 15.0);
                    if s < 24.0 {
                        let a = (1.0 - smooth((s + 16.0) / 40.0)) * smooth(d / 1.2);
                        shape.shadow.push((px as u32, a));
                    }
                    continue;
                }
                let depth = -d;
                let u = 1.0 - (depth / BEVEL).clamp(0.0, 1.0);
                let rest = (1.0 - u.powi(4)).max(1e-4);
                let slope = (u.powi(3) / rest.powf(0.75)).min(8.5) * THICK / BEVEL;
                let iv = 1.0 / (slope * slope + 1.0).sqrt();
                let mut n = [0.0; 2];
                if u > 0.0 {
                    let gx = piece.distance(x + 0.6, y) - piece.distance(x - 0.6, y);
                    let gy = piece.distance(x, y + 0.6) - piece.distance(x, y - 0.6);
                    let len = gx.hypot(gy).max(1e-5);
                    n = [gx / len, gy / len];
                }
                let z = rest.powf(0.25) * THICK + THICK * 0.32;
                let bend = |eta: f32| {
                    let k = (1.0 - eta * eta * (1.0 - iv * iv)).max(0.0).sqrt();
                    let cf = k - eta * iv;
                    let go = -cf * slope * iv / (eta + cf * iv).max(0.15) * z * scale;
                    [n[0] * go, n[1] * go]
                };
                let nl = (n[0] + n[1]) * -std::f32::consts::FRAC_1_SQRT_2;
                let lit = nl.max(0.0).powf(1.25);
                let back = (-nl).max(0.0).powf(1.85) * 0.58;
                let near = |w: f32| (1.0 - depth / w).clamp(0.0, 1.0);
                shape.cells.push(Cell {
                    x: px as u32,
                    ends: [bend(1.0 / 1.40), bend(1.0 / 1.60)],
                    mirror: [n[0] * 28.0 * scale, n[1] * 28.0 * scale],
                    fresnel: ((0.04 + 0.96 * (1.0 - iv).powi(5)) * 0.40).min(0.5),
                    flat: 1.0 - u,
                    along: (((x - piece.from[0]) * dx + (y - piece.from[1]) * dy) / long
                        + piece.radius)
                        / (long + 2.0 * piece.radius),
                    ring: (1.0 - ((depth - BEVEL * 0.22).abs() / (BEVEL * 0.28)).min(1.0)).powi(2)
                        * 0.12,
                    rim: near(2.2) * (0.20 + 0.88 * lit + 0.60 * back)
                        + near(BEVEL * 0.72).powi(2) * (0.34 * lit + 0.20 * back),
                    cover: depth.min(1.2) / 1.2,
                });
            }
            shape.rows.push((shape.cells.len(), shape.shadow.len()));
        }
        shape
    }

    fn draw(&self, canvas: &mut Canvas, piece: &Piece, dark: bool) {
        let (width, height) = (canvas.width, canvas.height);
        let [x0, y0, x1, y1] = self.area;
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        // The glass reads what was there before it, so keep that part.
        let (bx0, by0) = (x0.saturating_sub(80), y0.saturating_sub(80));
        let (bx1, by1) = ((x1 + 80).min(width), (y1 + 80).min(height));
        let bw = bx1 - bx0;
        let mut behind = Vec::with_capacity(bw * (by1 - by0));
        for y in by0..by1 {
            behind.extend_from_slice(&canvas.pixels[y * width + bx0..y * width + bx1]);
        }
        let empty = if dark {
            [0.10, 0.09, 0.18]
        } else {
            [0.80, 0.87, 0.97]
        };
        let at = |x: f32, y: f32| -> [f32; 3] {
            let x = (x - 0.5 - bx0 as f32).clamp(0.0, (bw - 1) as f32 - 0.001);
            let y = (y - 0.5 - by0 as f32).clamp(0.0, (by1 - by0 - 1) as f32 - 0.001);
            let (ix, iy) = (x as usize, y as usize);
            let (fx, fy) = (x - ix as f32, y - iy as f32);
            let i = iy * bw + ix;
            let (a, b, c, d) = (behind[i], behind[i + 1], behind[i + bw], behind[i + bw + 1]);
            let get = |k: usize| {
                let t = a[k] as f32 * (1.0 - fx) + b[k] as f32 * fx;
                let u = c[k] as f32 * (1.0 - fx) + d[k] as f32 * fx;
                (t * (1.0 - fy) + u * fy) / 255.0
            };
            let hole = 1.0 - get(3);
            std::array::from_fn(|k| get(k) + hole * empty[k])
        };
        let day = |a: f32, b: f32| if dark { b } else { a };
        let luma = |c: [f32; 3]| c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11;
        let coloured = if piece.fill > 0.01 {
            0.75 * smooth(piece.fill / 0.6)
        } else {
            0.0
        };
        let shadow: [f32; 3] = std::array::from_fn(|k| {
            let c = mix([0.12, 0.20, 0.44][k], piece.tint[k] * 0.62, coloured);
            mix(c, [0.0, 0.01, 0.06][k], day(0.0, 0.8))
        });
        let paint = |px: &mut [u8; 4], cell: &Cell, fy: f32| {
            let fx = cell.x as f32 + 0.5;
            let mut colour;
            if cell.flat < 1.0 {
                let [a, b] = cell.ends;
                // A short spread needs three looks, a long one seven.
                let looks = if (a[0] - b[0]).hypot(a[1] - b[1]) < 3.0 {
                    3
                } else {
                    7
                };
                colour = [0.0; 3];
                let mut sum = [0.0; 3];
                for i in 0..looks {
                    let t = i as f32 / (looks - 1) as f32;
                    let c = at(fx + mix(a[0], b[0], t), fy + mix(a[1], b[1], t));
                    for (k, peak) in [0.12, 0.5, 0.88].into_iter().enumerate() {
                        let w = (1.0 - f32::abs(t - peak) * 2.6).max(0.0);
                        colour[k] += c[k] * w;
                        sum[k] += w;
                    }
                }
                let mirror = at(fx + cell.mirror[0], fy + cell.mirror[1]);
                for k in 0..3 {
                    colour[k] = mix(colour[k] / sum[k], mirror[k], cell.fresnel);
                }
            } else {
                colour = at(fx, fy);
            }
            let lu = luma(colour);
            colour = colour.map(|c| (lu + (c - lu) * 1.35).clamp(0.0, 1.0));
            // Colour runs through the glass, a little brighter at its front.
            let gap = piece.fill * 1.14 - cell.along - 0.05;
            let (full, front) = if piece.fill <= 0.001 {
                (0.0, 0.0)
            } else if piece.fill < 0.985 {
                (smooth((gap + 0.06) / 0.12), (-(gap / 0.10).powi(2)).exp())
            } else {
                (smooth((gap + 0.06) / 0.12), 0.0)
            };
            let out: [f32; 3] = std::array::from_fn(|k| {
                let c = colour[k];
                let grey = |t: f32| mix(lu, c, t);
                let tint = piece.tint[k];
                let (raw, tinted) = if dark {
                    (
                        c * 1.15 + [0.05, 0.06, 0.11][k],
                        (grey(1.3) * 1.35 + 0.10) * mix(1.0, tint, 0.78) + tint * 0.26,
                    )
                } else {
                    (
                        ((grey(1.05) - 0.80) * 1.2 + 0.84).clamp(0.0, 1.0) * [0.95, 0.97, 1.0][k],
                        ((grey(0.9) - 0.74) * 1.25 + 0.84).clamp(0.42, 1.12)
                            * mix(1.0, tint, 0.80)
                            * 0.74
                            + tint * 0.30,
                    )
                };
                let c = (mix(raw, tinted, full) + front * 0.25) * (1.0 - cell.ring);
                (c + (0.70 + c * 0.35) * cell.rim + piece.flash * 0.18 * (1.0 - cell.flat * 0.6))
                    .clamp(0.0, 1.0)
            });
            let a = cell.cover * piece.alpha;
            over(px, out.map(|c| c * a), a);
        };
        let cast = day(0.24, 0.42) * piece.alpha;
        canvas.bands(|band| {
            let top = band.top;
            for (j, row) in band.rows.chunks_mut(width).enumerate() {
                let y = top + j;
                if y < y0 || y >= y1 {
                    continue;
                }
                let ((c0, s0), (c1, s1)) = (self.rows[y - y0], self.rows[y - y0 + 1]);
                for (x, a) in &self.shadow[s0..s1] {
                    let a = a * cast;
                    over(&mut row[*x as usize], shadow.map(|c| c * a), a);
                }
                for cell in &self.cells[c0..c1] {
                    paint(&mut row[cell.x as usize], cell, y as f32 + 0.5);
                }
            }
        });
    }
}
