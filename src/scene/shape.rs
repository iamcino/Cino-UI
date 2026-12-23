//! Flat shapes cut from coloured paper, as triangles with a soft edge.

use super::raster::{triangle, Band};
use super::over;

/// x, y, then premultiplied colour.
pub(crate) type Corner = [f32; 6];
type P = [f32; 2];

/// A pile of shapes: a later one lies over the earlier ones.
#[derive(Default)]
pub(crate) struct Shapes {
    pub corners: Vec<Corner>,
}

/// How a figure is placed: moved, turned, then sized.
#[derive(Clone, Copy)]
pub(crate) struct Place {
    pub at: P,
    pub turn: f32,
    pub size: f32,
    pub alpha: f32,
}

impl Place {
    pub const HOME: Self = Self {
        at: [0.0; 2],
        turn: 0.0,
        size: 1.0,
        alpha: 1.0,
    };
    pub fn point(&self, p: P) -> P {
        let (s, c) = self.turn.sin_cos();
        let (x, y) = (p[0] * self.size, p[1] * self.size);
        [self.at[0] + x * c - y * s, self.at[1] + x * s + y * c]
    }
    /// A place inside this one.
    pub fn then(&self, at: P, turn: f32) -> Self {
        Self {
            at: self.point(at),
            turn: self.turn + turn,
            ..*self
        }
    }
}

/// 0xRRGGBB as light.
pub(crate) fn hex(c: u32) -> [f32; 3] {
    [16, 8, 0].map(|s| ((c >> s) & 255) as f32 / 255.0)
}

fn cross(o: P, a: P, b: P) -> f32 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

impl Shapes {
    pub fn polygon(&mut self, place: &Place, points: &[P], colour: [f32; 3]) {
        self.soft(place, points, colour, 0.7);
    }

    /// A polygon whose edge fades over `edge` logical pixels.
    pub fn soft(&mut self, place: &Place, points: &[P], colour: [f32; 3], edge: f32) {
        let mut p: Vec<P> = points.iter().map(|p| place.point(*p)).collect();
        p.dedup();
        if p.len() < 3 || place.alpha <= 0.002 {
            return;
        }
        let n = p.len();
        let area: f32 = (0..n).map(|i| cross([0.0; 2], p[i], p[(i + 1) % n])).sum();
        if area < 0.0 {
            p.reverse();
        }
        let a = place.alpha.min(1.0);
        let full = |[x, y]: P| [x, y, colour[0] * a, colour[1] * a, colour[2] * a, a];
        let none = |[x, y]: P| [x, y, 0.0, 0.0, 0.0, 0.0];
        // Cut ears until one triangle is left.
        let mut left: Vec<usize> = (0..n).collect();
        let mut at = 0;
        let mut misses = 0;
        while left.len() >= 3 && misses <= left.len() {
            let m = left.len();
            let [i, j, k] = [left[(at + m - 1) % m], left[at % m], left[(at + 1) % m]];
            let ear = m == 3
                || cross(p[i], p[j], p[k]) > 0.0
                    && !left.iter().any(|&q| {
                        q != i
                            && q != j
                            && q != k
                            && cross(p[i], p[j], p[q]) > 0.0
                            && cross(p[j], p[k], p[q]) > 0.0
                            && cross(p[k], p[i], p[q]) > 0.0
                    });
            if ear {
                self.corners.extend([full(p[i]), full(p[j]), full(p[k])]);
                left.remove(at % m);
                misses = 0;
                at = at.checked_sub(1).unwrap_or(0);
            } else {
                at += 1;
                misses += 1;
            }
            if at >= left.len() {
                at = 0;
            }
        }
        // The edge runs outwards, so faces that touch leave no gap.
        let normal = |i: usize| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            let len = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-4);
            [(b[1] - a[1]) / len, (a[0] - b[0]) / len]
        };
        let outer: Vec<P> = (0..n)
            .map(|i| {
                let (u, v) = (normal((i + n - 1) % n), normal(i));
                let k = (1.0 + u[0] * v[0] + u[1] * v[1]).max(0.5);
                [
                    p[i][0] + (u[0] + v[0]) / k * edge,
                    p[i][1] + (u[1] + v[1]) / k * edge,
                ]
            })
            .collect();
        for i in 0..n {
            let j = (i + 1) % n;
            let (a, b, c, d) = (full(p[i]), full(p[j]), none(outer[i]), none(outer[j]));
            self.corners.extend([a, b, c, b, d, c]);
        }
    }

    pub fn disc(&mut self, place: &Place, at: P, r: [f32; 2], colour: [f32; 3], n: usize) {
        let points: Vec<P> = (0..n)
            .map(|i| {
                let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
                [at[0] + r[0] * c, at[1] + r[1] * s]
            })
            .collect();
        self.polygon(place, &points, colour);
    }

    /// A line `width` wide that may bend.
    pub fn line(&mut self, place: &Place, points: &[P], width: f32, colour: [f32; 3]) {
        let mut side = [Vec::new(), Vec::new()];
        for (i, p) in points.iter().enumerate() {
            let (a, b) = (
                points[i.saturating_sub(1)],
                points[(i + 1).min(points.len() - 1)],
            );
            let len = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-4);
            let n = [(a[1] - b[1]) / len, (b[0] - a[0]) / len];
            for (k, side) in side.iter_mut().enumerate() {
                let w = if k == 0 { width } else { -width } / 2.0;
                side.push([p[0] + n[0] * w, p[1] + n[1] * w]);
            }
        }
        let [mut points, back] = side;
        points.extend(back.into_iter().rev());
        self.soft(place, &points, colour, 0.6);
    }

    pub fn draw(&self, band: &mut Band) {
        for t in self.corners.chunks_exact(3) {
            triangle(band, [&t[0], &t[1], &t[2]], |px, v| {
                over(px, [v[2], v[3], v[4]], v[5]);
            });
        }
    }
}

/// Points along a curve with one handle.
pub(crate) fn bend(a: P, c: P, b: P, n: usize) -> Vec<P> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            [0, 1].map(|k| u * u * a[k] + 2.0 * u * t * c[k] + t * t * b[k])
        })
        .collect()
}
