//! One sheet of blown glass drawn out along a path, in the round.

use super::{mix, over, smooth, Canvas};

const PATH: [[f32; 2]; 10] = [
    [980.0, -150.0],
    [846.0, -40.0],
    [742.0, 74.0],
    [640.0, 196.0],
    [520.0, 322.0],
    [372.0, 420.0],
    [200.0, 452.0],
    [40.0, 436.0],
    [-110.0, 386.0],
    [-240.0, 330.0],
];

/// The centre line at `s` in 0..1, a Catmull-Rom curve.
pub fn path(s: f32) -> [f32; 2] {
    let last = PATH.len() - 3;
    let t = s.clamp(0.0, 0.9999) * last as f32 + 1.0;
    let i = (t as usize).min(last);
    let f = t - i as f32;
    std::array::from_fn(|k| {
        let [a, b, c, d] = std::array::from_fn(|j| PATH[i - 1 + j][k]);
        0.5 * (2.0 * b
            + (c - a) * f
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f
            + (3.0 * b - a - 3.0 * c + d) * f * f * f)
    })
}

struct Sheet {
    phase: f32,
    turns: f32,
    width: f32,
    offset: f32,
    depth: f32,
    alpha: f32,
}

const SHEETS: [Sheet; 3] = [
    Sheet {
        phase: 0.5,
        turns: 5.6,
        width: 118.0,
        offset: 0.0,
        depth: -60.0,
        alpha: 0.95,
    },
    Sheet {
        phase: 2.1,
        turns: 4.6,
        width: 92.0,
        offset: 26.0,
        depth: 0.0,
        alpha: 0.85,
    },
    Sheet {
        phase: 3.7,
        turns: 6.6,
        width: 64.0,
        offset: -30.0,
        depth: 60.0,
        alpha: 0.8,
    },
];

/// Where the glass is in its story.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// 0..1 the sheet is drawn out, 1..2 it leaves.
    pub flow: f32,
    /// Angle of the lamp, in radians.
    pub lamp: f32,
    /// 0..1 the light that runs along the sheet when the work is done; negative = none.
    pub ring: f32,
    pub dark: bool,
}

const ALONG: usize = 150;
const ACROSS: usize = 16;

/// Position (2), normal (3), across, along, alpha.
pub(crate) type Vertex = [f32; 8];

pub(crate) struct Quad {
    pub corners: [Vertex; 4],
    z: f32,
}

pub(crate) fn mesh(pose: &Pose) -> Vec<Quad> {
    let u = pose.flow;
    let front = if u <= 1.0 { u * 1.12 } else { 1.2 };
    let tail = if u > 1.0 { (u - 1.0) * 1.25 } else { -0.3 };
    let loose = if u <= 1.0 { 1.0 - smooth(u) } else { 0.0 };
    let go = if u > 1.0 { smooth(u - 1.0) } else { 0.0 };
    let mut quads = Vec::with_capacity(SHEETS.len() * ALONG * ACROSS);
    for (k, sheet) in SHEETS.iter().enumerate() {
        let k = k as f32;
        let mut p = vec![[[0.0f32; 3]; ACROSS + 1]; ALONG + 1];
        for (i, row) in p.iter_mut().enumerate() {
            let s = i as f32 / ALONG as f32;
            let [x, y] = path(s);
            let [x2, y2] = path(s + 0.004);
            let len = (x2 - x).hypot(y2 - y).max(1e-6);
            let (tx, ty) = ((x2 - x) / len, (y2 - y) / len);
            let turn = sheet.phase + sheet.turns * s + loose * (1.6 + k * 1.1) * (0.4 + s)
                - go * 1.8
                + 0.22 * loose * (s * 9.0 + u * 14.0).sin();
            let w = sheet.width
                * (0.34 + 0.66 * (1.0 - s).powf(0.8))
                * (0.55 + 0.45 * smooth((front - s) * 4.0));
            let lift = (s * 5.2 + k * 2.0).sin() * sheet.offset
                + loose * (s * 6.0 + u * 9.0 + k).sin() * 16.0;
            let (sf, cf) = turn.sin_cos();
            for (j, point) in row.iter_mut().enumerate() {
                let v = j as f32 / ACROSS as f32 * 2.0 - 1.0;
                let bow = v * v * 0.38;
                let o = v * w * cf + lift - bow * w * sf;
                *point = [x - ty * o, y + tx * o, v * w * sf + bow * w * cf];
            }
        }
        let vertex = |i: usize, j: usize| -> Vertex {
            let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
            let e = sub(p[(i + 1).min(ALONG)][j], p[i.saturating_sub(1)][j]);
            let h = sub(p[i][(j + 1).min(ACROSS)], p[i][j.saturating_sub(1)]);
            let n = [
                e[1] * h[2] - e[2] * h[1],
                e[2] * h[0] - e[0] * h[2],
                e[0] * h[1] - e[1] * h[0],
            ];
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
            let m = if n[2] < 0.0 { -1.0 / len } else { 1.0 / len };
            let s = i as f32 / ALONG as f32;
            let alpha = smooth((front - s) / 0.10) * smooth((s - tail) / 0.18) * sheet.alpha;
            let v = j as f32 / ACROSS as f32 * 2.0 - 1.0;
            [
                p[i][j][0],
                p[i][j][1],
                n[0] * m,
                n[1] * m,
                n[2] * m,
                v,
                s,
                alpha,
            ]
        };
        let mut row: Vec<Vertex> = (0..=ACROSS).map(|j| vertex(0, j)).collect();
        for i in 0..ALONG {
            let next: Vec<Vertex> = (0..=ACROSS).map(|j| vertex(i + 1, j)).collect();
            let s = i as f32 / ALONG as f32;
            if s <= front && s >= tail - 0.02 {
                for j in 0..ACROSS {
                    quads.push(Quad {
                        corners: [row[j], row[j + 1], next[j], next[j + 1]],
                        z: p[i][j][2] + p[i + 1][j + 1][2] + sheet.depth,
                    });
                }
            }
            row = next;
        }
    }
    quads.sort_by(|a, b| a.z.total_cmp(&b.z));
    quads
}

/// What the shading needs for one frame, so that a pixel costs table look-ups.
struct Tables {
    /// Three soft boxes in a dark room; clear in between.
    env: Vec<f32>,
    /// Interference colours of a thin film, one turn.
    film: Vec<[f32; 3]>,
    /// Fresnel by the normal's z.
    fresnel: Vec<f32>,
}

const ENV_FROM: f32 = -2.0;
const ENV_STEP: f32 = 5.0 / 1023.0;

impl Tables {
    fn new(lamp: f32) -> Self {
        let env = (0..1024)
            .map(|i| {
                let s = ENV_FROM + i as f32 * ENV_STEP;
                let a = (0.5 + 0.5 * (s * 3.1 + lamp).sin()).powi(5);
                let b = (0.5 + 0.5 * (s * 7.3 - lamp * 0.7 + 1.7).sin()).powi(18);
                a * 0.80 + b * 0.55
            })
            .collect();
        let film = (0..512)
            .map(|i| {
                let t = i as f32 / 512.0;
                [0.0, 0.33, 0.67].map(|o| 0.5 + 0.5 * (std::f32::consts::TAU * (t + o)).cos())
            })
            .collect();
        let fresnel = (0..=256)
            .map(|i| (1.0 - i as f32 / 256.0).powf(2.4))
            .collect();
        Self { env, film, fresnel }
    }
    #[inline]
    fn env(&self, s: f32) -> f32 {
        self.env[(((s - ENV_FROM) / ENV_STEP) as usize).min(1023)]
    }
    #[inline]
    fn film(&self, t: f32) -> [f32; 3] {
        self.film[(((t + 8.0) * 512.0) as usize) & 511]
    }
}

#[inline]
fn step(a: f32, b: f32, x: f32) -> f32 {
    smooth((x - a) / (b - a))
}

/// Draws the ribbon over what the canvas already holds.
pub fn draw(canvas: &mut Canvas, pose: &Pose) {
    let quads = mesh(pose);
    if quads.is_empty() {
        return;
    }
    let tables = Tables::new(pose.lamp);
    let (width, scale) = (canvas.width, canvas.scale);
    let ring = if pose.ring > 0.0 {
        0.25 + pose.ring * 0.8
    } else {
        -9.0
    };
    let dark = pose.dark;
    let day = |a: f32, b: f32| if dark { b } else { a };
    let (tint, tint_film) = if dark {
        ([0.10, 0.26, 0.95], 0.45)
    } else {
        ([0.24, 0.56, 1.0], 0.40)
    };
    let (base, base_fr) = (day(0.13, 0.14), day(0.46, 0.55));
    let (glint, wash, body_gain) = (day(0.78, 0.60), day(0.55, 0.35), day(1.0, 0.95));
    let shade = |px: &mut [u8; 4], q: &[f32; 6]| {
        let [nx, ny, nz, v, s, alpha] = *q;
        let av = v.abs();
        let z = (1.0 - step(0.985, 1.0, av)) * alpha;
        if z <= 0.003 {
            return;
        }
        let inv = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6);
        let fr = tables.fresnel[((nz * inv).abs() * 256.0) as usize & 511];
        let w = (nx * 0.86 + ny * 0.62) * inv + s * 1.3;
        let d = 0.05 + 0.13 * fr;
        let e = [tables.env(w - d), tables.env(w), tables.env(w + d)];
        let f = tables.film(w * 0.55 + s * 0.9 + pose.lamp * 0.10 + fr * 0.4);
        let edge = if av > 0.90 {
            step(0.90, 0.985, av) * (1.0 - step(0.994, 1.0, av))
        } else {
            0.0
        };
        let ba = base + base_fr * fr;
        let gr = if ring > -1.0 {
            (-((s - ring) * 7.0).powi(2)).exp() * (0.3 + fr)
        } else {
            0.0
        };
        let a = (ba + (e[0] + e[1] + e[2]) * 0.33 * wash + edge * 0.5).clamp(0.0, 1.0);
        let light = glint * (0.45 + 0.55 * fr);
        let c = std::array::from_fn(|i| {
            let body = mix(tint[i], f[i], tint_film) * ba * body_gain;
            let c =
                body + e[i] * light + mix(1.0, f[i], 0.45) * edge * 0.62 + gr * (0.25 + f[i] * 0.5);
            c.min(a + 0.30) * z
        });
        over(px, c, a * z);
    };
    let glow = glow(pose);
    canvas.bands(|top, rows| {
        let count = rows.len() / width;
        let (y0, y1) = (top as f32, (top + count) as f32);
        for quad in &glow {
            triangles(quad, scale, width, y0, y1, rows, |px, q: &[f32; 6]| {
                let [_, _, _, v, s, alpha] = *q;
                let z = (-v * v * 3.4).exp()
                    * (1.0 - step(0.75, 1.0, v.abs()))
                    * alpha
                    * day(0.62, 0.50);
                let f = tables.film(s * 1.15 + v * 0.16 + pose.lamp * 0.06);
                let to = if dark { [0.10, 0.22, 0.95] } else { [1.0; 3] };
                over(
                    px,
                    std::array::from_fn(|i| mix(to[i], f[i], 0.42) * z),
                    z * day(0.85, 0.45),
                );
            });
        }
        for quad in &quads {
            triangles(&quad.corners, scale, width, y0, y1, rows, shade);
        }
    });
}

/// The light round the ribbon, wide and soft.
pub(crate) fn glow(pose: &Pose) -> Vec<[Vertex; 4]> {
    let u = pose.flow;
    let front = if u <= 1.0 { u * 1.12 } else { 1.2 };
    let tail = if u > 1.0 { (u - 1.0) * 1.25 } else { -0.3 };
    let at = |s: f32, v: f32| -> Vertex {
        let [x, y] = path(s);
        let [x2, y2] = path(s + 0.004);
        let len = (x2 - x).hypot(y2 - y).max(1e-6);
        let w = 250.0 - 110.0 * s;
        let alpha = smooth((front - s) / 0.22) * smooth((s - tail) / 0.25);
        [
            x - (y2 - y) / len * v * w,
            y + (x2 - x) / len * v * w,
            0.0,
            0.0,
            1.0,
            v,
            s,
            alpha,
        ]
    };
    (0..60)
        .map(|i| (i as f32 / 60.0, (i + 1) as f32 / 60.0))
        .filter(|(a, _)| *a < front)
        .map(|(a, b)| [at(a, -1.0), at(a, 1.0), at(b, -1.0), at(b, 1.0)])
        .collect()
}

/// Fills the two triangles of a quad inside the rows `y0..y1`.
#[inline]
fn triangles(
    q: &[Vertex; 4],
    scale: f32,
    width: usize,
    y0: f32,
    y1: f32,
    rows: &mut [[u8; 4]],
    shade: impl Fn(&mut [u8; 4], &[f32; 6]),
) {
    for [a, b, c] in [[&q[0], &q[1], &q[2]], [&q[1], &q[3], &q[2]]] {
        let top = (a[1].min(b[1]).min(c[1]) * scale - 0.5).ceil().max(y0);
        let low = (a[1].max(b[1]).max(c[1]) * scale - 0.5).ceil().min(y1);
        if top >= low {
            continue;
        }
        let (ax, ay) = (a[0] * scale, a[1] * scale);
        let (e1x, e1y) = (b[0] * scale - ax, b[1] * scale - ay);
        let (e2x, e2y) = (c[0] * scale - ax, c[1] * scale - ay);
        let area = e1x * e2y - e1y * e2x;
        if area.abs() < 1e-4 {
            continue;
        }
        let inv = 1.0 / area;
        let corners = [(ax, ay), (ax + e1x, ay + e1y), (ax + e2x, ay + e2y)];
        // How each attribute changes for one pixel to the right.
        let (ub, uc) = (e2y * inv, -e1y * inv);
        let across: [f32; 6] =
            std::array::from_fn(|i| (b[i + 2] - a[i + 2]) * ub + (c[i + 2] - a[i + 2]) * uc);
        let mut y = top;
        while y < low {
            let py = y + 0.5;
            let (mut left, mut right) = (f32::MAX, f32::MIN);
            for i in 0..3 {
                let (p, q) = (corners[i], corners[(i + 1) % 3]);
                if (p.1 <= py) != (q.1 <= py) {
                    let x = p.0 + (py - p.1) / (q.1 - p.1) * (q.0 - p.0);
                    left = left.min(x);
                    right = right.max(x);
                }
            }
            let from = (left - 0.5).ceil().max(0.0);
            let to = (right - 0.5).ceil().min(width as f32);
            if from < to {
                let (dx, dy) = (from + 0.5 - ax, py - ay);
                let wb = (dx * e2y - dy * e2x) * inv;
                let wc = (e1x * dy - e1y * dx) * inv;
                let mut v: [f32; 6] = std::array::from_fn(|i| {
                    a[i + 2] + (b[i + 2] - a[i + 2]) * wb + (c[i + 2] - a[i + 2]) * wc
                });
                let row = (y - y0) as usize * width;
                for px in &mut rows[row + from as usize..row + to as usize] {
                    shade(px, &v);
                    for i in 0..6 {
                        v[i] += across[i];
                    }
                }
            }
            y += 1.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(flow: f32) -> Canvas {
        let mut canvas = Canvas::new(760.0, 500.0, 0.5);
        let pose = Pose {
            flow,
            lamp: 1.0,
            ring: -1.0,
            dark: true,
        };
        draw(&mut canvas, &pose);
        canvas
    }

    #[test]
    fn the_glass_is_drawn_out_and_leaves() {
        let painted = |flow| picture(flow).pixels.iter().filter(|p| p[3] > 8).count();
        assert!(painted(0.3) < painted(1.0));
        assert_eq!(painted(2.0), 0);
    }

    #[test]
    fn the_same_pose_gives_the_same_picture() {
        assert_eq!(picture(0.7).pixels, picture(0.7).pixels);
    }
}
