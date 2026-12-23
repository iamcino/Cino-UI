//! A crane folded from one square: the sheet, the square base, the bird base, the neck and
//! tail, the wings. Nine faces that move from one step to the next.

use super::{over, Band};
use crate::material::V;

type T = [(f32, f32); 3];
/// Where the crane is and how far it is folded (`step`, 0 a flat sheet to 4 spread wings).
#[derive(Clone, Copy)]
pub struct Crane {
    pub step: f32,
    pub x: f32,
    pub y: f32,
    /// Degrees.
    pub turn: f32,
    pub size: f32,
}
const fn sheet(k: f32) -> [T; 9] {
    let a = 36. * k;
    let (l, r) = ((-a, 0.), (a, 0.));
    let (o, u, d) = ((0., 0.), (0., -a), (0., a));
    [
        [l, o, u],
        [r, o, u],
        [l, o, d],
        [o, r, d],
        [(4. * k, 18. * k), (18. * k, 18. * k), d],
        [l, o, d],
        [r, o, d],
        [l, o, u],
        [r, o, u],
    ]
}
/// Far wing, tail, neck, head, body, near wing.
const STEPS: [[T; 9]; 5] = [
    sheet(1.75),
    sheet(1.),
    [
        [(-20., 2.), (0., 2.), (0., -60.)],
        [(20., 2.), (0., 2.), (0., -60.)],
        [(-19., 0.), (0., 3.), (-5., 56.)],
        [(0., 3.), (19., 0.), (5., 56.)],
        [(4., 34.), (11., 30.), (5., 56.)],
        [(-20., 0.), (0., 0.), (0., 22.)],
        [(20., 0.), (0., 0.), (0., 22.)],
        [(-20., 2.), (0., 4.), (0., -62.)],
        [(20., 2.), (0., 4.), (0., -62.)],
    ],
    [
        [(-14., 0.), (6., 2.), (10., -56.)],
        [(22., 0.), (6., 2.), (10., -56.)],
        [(-17., 14.), (-4., 3.), (-58., -34.)],
        [(5., 4.), (17., 15.), (52., -40.)],
        [(52., -40.), (45., -32.), (68., -28.)],
        [(-22., 0.), (2., 4.), (0., 26.)],
        [(24., 0.), (2., 4.), (0., 26.)],
        [(-20., 2.), (2., 6.), (-2., -58.)],
        [(22., 2.), (2., 6.), (-2., -58.)],
    ],
    [
        [(-10., 0.), (8., 2.), (42., -60.)],
        [(24., 0.), (8., 2.), (42., -60.)],
        [(-17., 14.), (-4., 3.), (-60., -30.)],
        [(5., 4.), (17., 15.), (54., -36.)],
        [(54., -36.), (47., -28.), (70., -24.)],
        [(-22., 0.), (2., 4.), (0., 26.)],
        [(24., 0.), (2., 4.), (0., 26.)],
        [(-20., 2.), (4., 7.), (-44., -56.)],
        [(22., 2.), (4., 7.), (-44., -56.)],
    ],
];
/// How much light each face gets at each step.
const LIGHT: [[f32; 9]; 5] = [
    [0.97; 9],
    [0.90, 0.84, 0.93, 0.82, 0.82, 0.93, 0.82, 1., 0.90],
    [0.86, 0.80, 0.88, 0.78, 0.74, 0.95, 0.84, 1., 0.88],
    [0.80, 0.72, 0.86, 0.80, 0.70, 0.96, 0.80, 1., 0.86],
    [0.82, 0.74, 0.88, 0.82, 0.70, 0.97, 0.78, 1., 0.88],
];
/// Distance to a triangle, negative inside.
fn away(t: &T, x: f32, y: f32) -> f32 {
    let area = (t[1].0 - t[0].0) * (t[2].1 - t[0].1) - (t[2].0 - t[0].0) * (t[1].1 - t[0].1);
    let s = if area < 0. { -1. } else { 1. };
    (0..3)
        .map(|i| {
            let (a, b) = (t[i], t[(i + 1) % 3]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            s * (dy * (x - a.0) - dx * (y - a.1)) / (dx * dx + dy * dy).sqrt().max(1e-4)
        })
        .fold(-9e9, f32::max)
}
impl Crane {
    /// The faces on the scene, back to front.
    fn faces(&self) -> [(T, f32); 9] {
        let i = (self.step.floor().clamp(0., 3.)) as usize;
        let f = self.step - i as f32;
        let mix = |a: f32, b: f32| a + (b - a) * f;
        let (s, c) = self.turn.to_radians().sin_cos();
        std::array::from_fn(|n| {
            let t = std::array::from_fn(|j| {
                let (a, b) = (STEPS[i][n][j], STEPS[i + 1][n][j]);
                let (u, v) = (mix(a.0, b.0) * self.size, mix(a.1, b.1) * self.size);
                (self.x + u * c - v * s, self.y + u * s + v * c)
            });
            (t, mix(LIGHT[i][n], LIGHT[i + 1][n]))
        })
    }
    pub fn fill(&self, band: &mut Band, dark: bool) {
        let faces = self.faces();
        let all = || faces.iter().flat_map(|f| f.0);
        let span = |f: &dyn Fn((f32, f32)) -> f32| {
            all().fold((9e9f32, -9e9f32), |a, p| (a.0.min(f(p)), a.1.max(f(p))))
        };
        let (cols, rows) = (span(&|p| p.0), span(&|p| p.1));
        let Some((rows, cols)) =
            band.cover((cols.0 - 12., cols.1 + 12.), (rows.0 - 4., rows.1 + 24.))
        else {
            return;
        };
        let aa = 0.5 / band.scale;
        let paper: V = if dark {
            [1., 0.886, 0.698]
        } else {
            [1., 0.992, 0.973]
        };
        let folds = (1. - self.step * 1.6).max(0.);
        for j in rows {
            let y = band.y(j);
            for i in cols.clone() {
                let x = band.x(i);
                let under = faces
                    .iter()
                    .map(|f| away(&f.0, x, y - 9.))
                    .fold(9e9, f32::min);
                let shade = (0.5 - under / 14.).clamp(0., 1.) * 0.20;
                if shade > 0. {
                    over(
                        band.at(i, j),
                        [0.23, 0.07, 0.03].map(|v| v * shade),
                        shade,
                    );
                }
                for (t, light) in &faces {
                    // a hair wider than the face, so that neighbours leave no gap
                    let d = away(t, x, y) - 0.35;
                    let a = (0.5 - d / (2. * aa)).clamp(0., 1.);
                    if a > 0. {
                        over(band.at(i, j), paper.map(|v| v * light * a), a);
                    }
                }
                if folds > 0. {
                    let k = 36. * (1.75 - 0.75 * self.step) * self.size;
                    let (s, c) = self.turn.to_radians().sin_cos();
                    let (u, v) = (x - self.x, y - self.y);
                    let (u, v) = (u * c + v * s, -u * s + v * c);
                    if u.abs() + v.abs() < k {
                        let d = u.abs().min(v.abs()).min((u.abs() - v.abs()).abs() * 0.7071);
                        let dash = ((u.abs().max(v.abs()) / 8.).fract() < 0.62) as u8 as f32;
                        let a = (1. - (d - 0.5) / (2. * aa)).clamp(0., 1.) * 0.38 * folds * dash;
                        over(band.at(i, j), [0.71, 0.44, 0.31].map(|v| v * a), a);
                    }
                }
            }
        }
    }
}
