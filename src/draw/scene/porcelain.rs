//! Blue and white ware after the swan jar of Chu Dau (Vietnam, 15th century): two swans, a
//! bank with bamboo, and rollers with foam below. The line is drawn first, a wash is run
//! into it afterwards and stops short of the line, so a thin white margin stays.

use super::art::{clear, solid, H};
use crate::draw::material::{fbm, m3, noise, sm, Px, V};
type P = (f32, f32);

const LEFT: f32 = std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// A stroke without a wash.
    Stem,
    Leaf,
    /// Round at the tip, where the wash is deepest.
    Feather,
    /// A stem of bamboo, hollow between two lines.
    Cane,
    /// Hardly narrower at its far end.
    Neck,
    /// Covers the line where two parts of a body meet. No line of its own.
    Skin,
    /// A swelling with a wash on its lower side: a body, a neck, a stone.
    Body,
}

/// A stroke along a spine.
struct Shape {
    spine: Vec<P>,
    width: f32,
    kind: Kind,
    /// When the brush comes here, and how long it stays, both 0..1.
    at: f32,
    span: f32,
    low: P,
    high: P,
    id: u32,
}

fn curve(a: P, c: P, b: P, n: usize) -> Vec<P> {
    let point = |t: f32| {
        let u = 1. - t;
        let mix = |a: f32, c: f32, b: f32| u * u * a + 2. * u * t * c + t * t * b;
        (mix(a.0, c.0, b.0), mix(a.1, c.1, b.1))
    };
    (0..=n).map(|i| point(i as f32 / n as f32)).collect()
}

/// A line that passes through every point.
fn smooth(points: &[P]) -> Vec<P> {
    let at = |i: i32| points[i.clamp(0, points.len() as i32 - 1) as usize];
    let mut line = vec![];
    for i in 0..points.len() as i32 - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for step in 0..10 {
            let t = step as f32 / 10.;
            let f = |a: f32, b: f32, c: f32, d: f32| {
                let square = (2. * a - 5. * b + 4. * c - d) * t * t;
                0.5 * (2. * b + (c - a) * t + square + (3. * b - a - 3. * c + d) * t * t * t)
            };
            line.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    line.push(points[points.len() - 1]);
    line
}

/// Half the width along the spine.
fn wide(kind: Kind, u: f32, w: f32) -> f32 {
    match kind {
        Kind::Stem => w * (1. - 0.55 * u),
        Kind::Leaf => w * (u.powf(0.55) * (1. - u).powf(0.62) * 2.05).min(1.05),
        Kind::Feather => w * ((0.35 + 0.65 * u.powf(0.6)) * (1. - u.powf(5.)).powf(0.5)),
        Kind::Cane => w,
        Kind::Neck => w * (1. - 0.36 * u.powf(0.6)),
        Kind::Skin => w * (0.55 + 0.45 * (1. - (2. * u - 1.).powi(2))),
        Kind::Body => w * (u.powf(0.55) * (1. - u).powf(0.40) * 1.9).min(1.),
    }
}

/// Places a bird: its middle, its size, which way it looks, and how far it leans.
#[derive(Clone, Copy)]
struct Place {
    at: P,
    size: f32,
    turn: f32,
    left: bool,
}

impl Place {
    fn point(&self, p: P) -> P {
        let (s, c) = self.turn.sin_cos();
        let (x, y) = (p.0 * c - p.1 * s, p.0 * s + p.1 * c);
        (self.at.0 + if self.left { -x } else { x } * self.size, self.at.1 + y * self.size)
    }
}

pub struct Pond {
    shapes: Vec<Shape>,
}

impl Default for Pond {
    fn default() -> Self {
        Self::new()
    }
}

impl Pond {
    fn put(&mut self, spine: Vec<P>, width: f32, kind: Kind, at: f32, span: f32) {
        let m = width + 4.;
        let low = spine.iter().fold((9e9, 9e9), |a: P, b| (a.0.min(b.0 - m), a.1.min(b.1 - m)));
        let high = spine.iter().fold((-9e9, -9e9), |a: P, b| (a.0.max(b.0 + m), a.1.max(b.1 + m)));
        let id = self.shapes.len() as u32;
        self.shapes.push(Shape { spine, width, kind, at, span, low, high, id });
    }

    /// A leaf from `a`, `len` long towards `ang`, that sags by `bend`.
    fn blade(&mut self, a: P, ang: f32, len: f32, bend: f32, width: f32, at: f32) {
        let (s, c) = ang.sin_cos();
        let b = (a.0 + c * len, a.1 + s * len + bend);
        let m = (a.0 + c * len * 0.5, a.1 + s * len * 0.5 - bend * 0.35);
        self.put(curve(a, m, b, 14), width, Kind::Leaf, at, 0.03);
    }

    /// One stroke of a bird, in the bird's own measure.
    fn bird(&mut self, o: Place, [a, c, b]: [P; 3], width: f32, kind: Kind, at: f32) {
        self.put(curve(o.point(a), o.point(c), o.point(b), 16), width * o.size, kind, at, 0.04);
    }

    /// Feathers side by side from `root` to `end`, the first `long.0` long and the last `long.1`: how many, and how wide.
    fn fan(&mut self, o: Place, root: [P; 2], ang: [f32; 2], long: [f32; 2], (n, width): (usize, f32), at: f32) {
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let mix = |a: f32, b: f32| a + (b - a) * t;
            let a = (mix(root[0].0, root[1].0), mix(root[0].1, root[1].1));
            let (s, c) = mix(ang[0], ang[1]).sin_cos();
            let len = mix(long[0], long[1]);
            let b = (a.0 + c * len, a.1 + s * len);
            let m = (a.0 + c * len * 0.55 - s * len * 0.10, a.1 + s * len * 0.55 + c * len * 0.10);
            self.bird(o, [a, m, b], width, Kind::Feather, at + 0.03 * t);
        }
    }

    /// Neck and head in one go: `neck` runs from the breast to the back of the head.
    fn neck(&mut self, o: Place, neck: &[P], beak: P, at: f32) {
        self.put(smooth(neck).into_iter().map(|p| o.point(p)).collect(), 6.2 * o.size, Kind::Neck, at, 0.05);
        let n = neck[neck.len() - 1];
        let way = (beak.0 - n.0).hypot(beak.1 - n.1).max(1.);
        let (dx, dy) = ((beak.0 - n.0) / way, (beak.1 - n.1) / way);
        let on = |along: f32, up: f32| (n.0 + dx * along + dy * up, n.1 + dy * along - dx * up);
        self.bird(o, [on(4., -0.4), on(way * 0.6, 0.6), on(way, -1.6)], 2.7, Kind::Leaf, at + 0.03);
        self.bird(o, [on(-7., 0.), on(0., 1.4), on(7., 0.)], 4.9, Kind::Body, at + 0.02);
        self.bird(o, [on(-7.5, 0.), on(-5., 0.), on(-2., 0.2)], 3.1, Kind::Skin, at + 0.02);
        self.bird(o, [on(1.0, 1.2), on(1.4, 1.2), on(1.9, 1.2)], 0.75, Kind::Stem, at + 0.03);
    }

    /// Comes in with both wings up and the neck stretched out.
    fn flying(&mut self, o: Place, at: f32) {
        // the far wing, behind the body
        self.fan(o, [(22., -6.), (2., -10.)], [-0.98, -1.72], [58., 78.], (7, 5.6), at + 0.02);
        for y in [2., 6.] {
            self.bird(o, [(-26., y), (-44., y + 5.), (-58., y + 7.)], 1.5, Kind::Stem, at);
        }
        self.fan(o, [(-30., 1.), (-28., 6.)], [LEFT + 0.40, LEFT - 0.26], [29., 27.], (5, 4.4), at + 0.01);
        self.neck(o, &[(22., -1.), (40., -4.), (58., -3.), (74., -10.), (86., -19.)], (104., -20.), at + 0.02);
        self.bird(o, [(-40., 3.), (-2., 17.), (42., -6.)], 13., Kind::Body, at);
        self.bird(o, [(27., -2.6), (34., -3.6), (43., -4.2)], 3.6, Kind::Skin, at);
        // the near wing: long feathers first, two rows laid over their roots
        self.fan(o, [(-14., -4.), (18., -10.)], [LEFT + 0.38, LEFT + 1.34], [60., 92.], (10, 5.7), at + 0.05);
        self.fan(o, [(-9., -3.), (19., -8.)], [LEFT + 0.46, LEFT + 1.40], [35., 53.], (9, 5.0), at + 0.06);
        self.fan(o, [(-5., 0.), (21., -5.)], [LEFT + 0.52, LEFT + 1.46], [18., 26.], (8, 4.4), at + 0.07);
    }

    /// Rests on the water, the neck in an S.
    fn swimming(&mut self, o: Place, at: f32) {
        self.fan(o, [(-34., -8.), (-32., -2.)], [LEFT + 0.72, LEFT + 0.15], [24., 24.], (4, 4.6), at);
        let neck = [(26., 0.), (41., -10.), (44., -25.), (33., -40.), (31., -56.), (42., -66.)];
        self.neck(o, &neck, (61., -61.), at + 0.02);
        self.bird(o, [(-46., -4.), (6., 23.), (46., -9.)], 17., Kind::Body, at);
        self.bird(o, [(30., -5.), (37., -8.), (42., -15.)], 4.0, Kind::Skin, at);
        self.fan(o, [(2., -11.), (15., 5.)], [LEFT + 0.34, LEFT - 0.04], [56., 47.], (7, 5.0), at + 0.03);
        self.fan(o, [(8., -11.), (19., 4.)], [LEFT + 0.36, LEFT - 0.02], [32., 27.], (6, 4.5), at + 0.04);
        self.fan(o, [(15., -9.), (24., 2.)], [LEFT + 0.38, LEFT], [16., 13.], (5, 3.9), at + 0.05);
    }

    /// Slender leaves that hang from the end of a twig.
    fn spray(&mut self, a: P, side: f32, size: f32, at: f32) {
        let twig = (a.0 + side * 17. * size, a.1 - 4. * size);
        self.put(curve(a, (a.0 + side * 8. * size, a.1 - 6. * size), twig, 8), 1.0, Kind::Stem, at, 0.02);
        let seed = self.shapes.len() as f32 * 1.7;
        for i in 0..6 {
            let from = noise(seed + i as f32 * 3.1, 1.5, 44);
            let ang = -0.35 + 0.30 * i as f32 + 0.24 * from;
            let len = (25. + 22. * noise(seed + i as f32 * 2.3, 7.5, 45)) * size;
            let ang = if side < 0. { LEFT - ang } else { ang };
            let root = (twig.0 - side * 2.4 * (i % 3) as f32 * size, twig.1 + 0.8 * (i % 2) as f32);
            self.blade(root, ang, len, 8. * size, 2.9 * size, at + 0.008 * i as f32);
        }
    }

    /// Two canes, each from its foot to `top`, in `joints` pieces, and the leaves on them.
    fn bamboo(&mut self, canes: [(P, f32, f32, f32); 2], joints: usize, sprays: &[(P, f32, f32, f32)]) {
        for (foot, top, lean, at) in canes {
            let (x, y): P = foot;
            let point = |t: f32| (x + lean * t * t, y + (top - y) * t);
            for i in 0..joints {
                let (a, b) = (i as f32 / joints as f32, (i + 1) as f32 / joints as f32 - 0.010);
                let (a, b) = (point(a), point(b));
                let mid = ((a.0 + b.0) / 2., (a.1 + b.1) / 2.);
                let t = at + 0.035 * i as f32;
                let thick = 3.3 - 0.26 * i as f32;
                self.put(curve(a, mid, b, 6), thick, Kind::Cane, t, 0.03);
                self.put(vec![(b.0 - thick, b.1), (b.0, b.1 - 1.), (b.0 + thick, b.1)], 0.9, Kind::Stem, t, 0.02);
            }
        }
        for &(a, side, size, at) in sprays {
            self.spray(a, side, size, at);
        }
        // grass on the bank
        for (x, y, n, s) in [(612., 452., 7, 0.9), (672., 452., 6, 1.1), (548., 468., 5, 0.6)] {
            for i in 0..n {
                let ang = -2.6 + 2.0 * i as f32 / (n - 1) as f32;
                let len = (26. + 12. * ((i * 5) % 3) as f32) * s;
                self.blade((x + i as f32 * 1.6, y), ang, len, 9. * s, 1.9 * s, 0.12 + 0.01 * i as f32);
            }
        }
    }

    pub fn new() -> Self {
        let mut pond = Pond { shapes: vec![] };
        pond.bamboo([((718., 470.), 206., 20., 0.02), ((746., 476.), 268., -8., 0.06)], 7, &[
            ((722., 394.), -1., 0.95, 0.16),
            ((726., 356.), 1., 0.75, 0.19),
            ((729., 319.), -1., 1.15, 0.20),
            ((733., 281.), 1., 0.8, 0.23),
            ((735., 244.), -1., 1.0, 0.25),
            ((738., 206.), -1., 0.7, 0.28),
            ((738., 206.), 1., 0.6, 0.28),
            ((741., 416.), 1., 0.7, 0.17),
            ((739., 357.), -1., 0.7, 0.21),
        ]);
        pond.swimming(Place { at: (404., 447.), size: 0.90, turn: 0., left: false }, 0.46);
        pond.flying(Place { at: (196., 356.), size: 0.98, turn: -0.10, left: false }, 0.80);
        pond
    }

    /// The pond as the foot of a window shows it, from y = 368 down. A figure cut by the
    /// top edge reads as a stray line, so everything here fits whole: young bamboo, and
    /// both swans on the water. `stage` 1 has no swans and 0 only water and bank.
    pub fn foot(stage: usize) -> Self {
        let mut pond = Pond { shapes: vec![] };
        pond.bamboo([((718., 470.), 386., 8., 0.02), ((746., 476.), 406., -4., 0.06)], 4, &[
            ((720., 440.), -1., 0.62, 0.16),
            ((722., 418.), 1., 0.50, 0.19),
            ((724., 400.), -1., 0.70, 0.20),
            ((726., 387.), 1., 0.50, 0.25),
            ((743., 424.), -1., 0.50, 0.21),
        ]);
        pond.swimming(Place { at: (404., 447.), size: 0.90, turn: 0., left: false }, 0.46);
        pond.swimming(Place { at: (176., 452.), size: 0.66, turn: 0., left: true }, 0.80);
        // The brush comes to the plants first and to the swans last.
        let last = [0.0, 0.40, 9.0][stage];
        pond.shapes.retain(|s| s.at < last);
        pond
    }

    /// Colour, cover, and when the brush was here.
    pub fn at(&self, x: f32, y: f32, dark: bool) -> (Px, f32) {
        let mut p = Px { c: [0.; 3], a: 0. };
        let fall = 0.2 * fbm(x * 0.02, y * 0.02, 71);
        let mut when = 0.52 + 0.46 * ((1. - x / 760.) * 0.8 + fall).clamp(0., 1.);
        let (gx, gy) = (x * 2., y * 2.);
        let wob = (fbm(gx * 0.05, gy * 0.05, 31) - 0.5) * 1.6;
        let (qx, qy) = (x + wob, y - wob * 0.7);
        let ink = Ink::new(dark);
        bank(&mut p, &mut when, &ink, qx, qy);
        roller(&mut p, &mut when, &ink, qx, qy, 0);
        for shape in &self.shapes {
            stroke(&mut p, &mut when, &ink, shape, qx, qy);
        }
        roller(&mut p, &mut when, &ink, qx, qy, 1);
        roller(&mut p, &mut when, &ink, qx, qy, 2);
        (p, when)
    }
}

/// A line of rollers for the foot of a low card, `up` above its edge, `right` from its end.
pub fn rim(right: f32, up: f32, dark: bool) -> Px {
    const SIZE: f32 = 0.33;
    let mut p = clear();
    let (x, y) = (760. - right / SIZE, 499. - up / SIZE);
    for row in [1, 2] {
        roller(&mut p, &mut 0., &Ink::new(dark), x, y, row);
    }
    p
}

struct Ink {
    deep: V,
    pale: V,
    line: V,
    dark: bool,
}

impl Ink {
    fn new(dark: bool) -> Self {
        let (deep, pale, line) = if dark {
            ([0.20, 0.36, 0.86], [0.050, 0.085, 0.200], [0.66, 0.79, 1.])
        } else {
            ([0.09, 0.23, 0.66], [0.955, 0.970, 0.992], [0.045, 0.155, 0.520])
        };
        Self { deep, pale, line, dark }
    }
}

fn stroke(p: &mut Px, when: &mut f32, ink: &Ink, s: &Shape, qx: f32, qy: f32) {
    if qx < s.low.0 || qx > s.high.0 || qy < s.low.1 || qy > s.high.1 {
        return;
    }
    let (gx, gy) = (qx * 2., qy * 2.);
    let n = s.spine.len();
    // the nearest place on the spine: how far, how far along, on which side
    let mut near = (9e9f32, 0f32, 0f32);
    for (i, pair) in s.spine.windows(2).enumerate() {
        let (a, c) = (pair[0], pair[1]);
        let (dx, dy) = (c.0 - a.0, c.1 - a.1);
        let t = (((qx - a.0) * dx + (qy - a.1) * dy) / (dx * dx + dy * dy).max(1e-4)).clamp(0., 1.);
        let (ex, ey) = (qx - a.0 - dx * t, qy - a.1 - dy * t);
        let q = ex.hypot(ey);
        if q < near.0 {
            near = (q, (i as f32 + t) / (n - 1) as f32, (dx * ey - dy * ex).signum());
        }
    }
    let (q, u, side) = near;
    let half = wide(s.kind, u.clamp(0.02, 0.985), s.width);
    let d = q - half;
    if d > 2.4 {
        return;
    }
    let brush = 0.72 + 0.62 * noise(gx * 0.045, gy * 0.045, 60 + s.id);
    let spot = sm(0.70, 0.90, fbm(gx * 0.030, gy * 0.030, 5));
    let line = m3(ink.line, ink.line.map(|v| v * if ink.dark { 1.05 } else { 0.55 }), spot);
    let drawn = 0.48 * (s.at + s.span * u).min(1.);
    let cover = 1. - sm(-0.5, 0.6, d - 0.4);
    if s.kind == Kind::Stem {
        p.over(line, cover * (0.78 + 0.22 * spot));
        *when = drawn;
        return;
    }
    p.over(ink.pale, cover);
    if cover > 0.5 {
        *when = 0.52 + 0.46 * (s.at * 0.94 + 0.05 * u + 0.04 * fbm(gx * 0.03, gy * 0.03, 8)).min(1.);
    }
    if s.kind == Kind::Skin {
        return;
    }
    let inside = -d - if s.width < 4.5 { 0.9 } else { 1.5 } * (0.8 + 0.4 * brush);
    let across = q / half.max(1.);
    let tone = match s.kind {
        Kind::Feather => 0.10 + 0.72 * sm(0.30, 1., u) + 0.16 * side,
        Kind::Leaf => 0.62 + 0.26 * side * sm(0., 0.7, across),
        // light from above: the wash lies along the lower side
        _ => 0.10 + 0.34 * sm(0.1, 1., across * side),
    };
    let run = 0.80 + 0.45 * (fbm(gx * 0.022, gy * 0.022, 40 + s.id) - 0.4);
    let edge = (-(inside.max(0.) / 2.2)).exp() * 0.14;
    p.over(
        m3(ink.deep, ink.line, spot * 0.5),
        sm(-0.4, 0.8, inside) * (tone * run + edge).clamp(0., 0.92) * if ink.dark { 0.80 } else { 0.90 },
    );
    let fine = match s.kind {
        Kind::Feather => 0.55,
        Kind::Leaf | Kind::Cane => 0.50,
        _ => 0.72,
    };
    let l = 1. - sm(-0.5, 0.6, (d + 0.6).abs() - fine * brush);
    p.over(line, l * 0.95);
    // the map is coarser than a line, so the line takes its rim along
    if (d + 0.6).abs() < fine + 1.5 {
        *when = drawn;
    }
}

/// The ground the bamboo stands on: one broken line, dots of moss, a thin wash.
fn bank(p: &mut Px, when: &mut f32, ink: &Ink, x: f32, y: f32) {
    if x < 520. || y < 430. {
        return;
    }
    let top = 474. - 26. * sm(520., 690., x) + (fbm(x * 0.03, 2., 14) - 0.5) * 12.;
    let d = y - top;
    let cover = sm(-0.5, 0.6, d) * sm(520., 548., x);
    p.over(ink.pale, cover);
    p.over(ink.deep, cover * 0.34 * (-(d.max(0.) / 11.)).exp());
    let l = (1. - sm(-0.5, 0.6, d.abs() - 1.1 * (0.5 + noise(x * 0.09, 3., 18)))) * sm(522., 540., x);
    p.over(ink.line, l * 0.9);
    let cell = ((x * 0.11).floor(), (d * 0.13).floor());
    let dot = ((x * 0.11).fract() - 0.5).hypot((d * 0.13).fract() - 0.5) / 0.11;
    let moss = (noise(cell.0 * 7.3, cell.1 * 5.1, 23) > 0.62 && d > 3. && d < 24.) as u8 as f32;
    let moss = moss * (1. - sm(1.6, 2.6, dot));
    p.over(ink.line, moss * 0.75);
    if l > 0.35 || moss > 0.35 {
        *when = 0.48 * (1. - x / 760.);
    }
}

/// One row of rollers, the nearest last: a long back, four lines that follow it, and foam
/// that curls over at the crest.
fn roller(p: &mut Px, when: &mut f32, ink: &Ink, x: f32, y: f32, row: usize) {
    let (base, high, long, shift) = [(462., 8., 152., 40.), (478., 10., 190., 118.), (494., 9., 170., 20.)][row];
    if y < base - 34. {
        return;
    }
    // the back climbs slowly and falls away behind the crest
    let turn = |x: f32| ((x + shift) / long).rem_euclid(1.);
    let back = |t: f32| if t < 0.72 { sm(0., 0.72, t) } else { 1. - sm(0.72, 1., t) };
    let t = turn(x);
    let high = high * (0.65 + 0.7 * noise(((x + shift) / long).floor() * 5.3, 2.5, 31 + row as u32));
    let top = base + 9. - 2. * high * back(t);
    let d = y - top;
    let here = 0.48 * (1. - x / 760.);
    let brush = 0.7 + 0.6 * noise(x * 0.06, y * 0.06, 90 + row as u32);
    let mark = |d: f32, w: f32| 1. - sm(-0.45, 0.6, d.abs() - w * brush);

    let cover = sm(-0.5, 0.6, d);
    p.over(ink.pale, cover);
    p.over(ink.deep, cover * 0.44 * (-(d.max(0.) / 7.)).exp());
    if cover > 0.5 {
        *when = 0.52 + 0.36 * (1. - x / 760.);
    }
    let mut l = mark(d, 0.95);
    for k in 1..4 {
        let from = 0.10 * k as f32;
        let gap = 4.1 * k as f32 * (0.55 + 0.45 * back(t));
        l = l.max(mark(d - gap, 0.42) * sm(from, from + 0.08, t) * sm(0.99 - from * 0.5, 0.90 - from * 0.5, t) * 0.8);
    }
    p.over(ink.line, l * 0.92);
    if l > 0.02 || (-1.6..14.).contains(&d) {
        *when = here;
    }
    // foam: three curls, each smaller, and a few drops
    let crest = x + (0.72 - t) * long;
    if !(-20.0..780.0).contains(&crest) {
        return;
    }
    let up = base + 9. - 2. * high;
    for (k, (cx, cy, r)) in [(9., 1.5, 7.6), (-2.5, -2.5, 6.0), (18.5, 5.5, 5.2)].into_iter().enumerate() {
        let (dx, dy) = (x - crest - cx, y - up - cy);
        let far = dx.hypot(dy);
        if far > r + 2. {
            continue;
        }
        let cover = 1. - sm(-0.5, 0.6, far - r);
        p.over(ink.pale, cover);
        let turned = (dy.atan2(dx) + 0.6 + k as f32).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
        let step = r * 0.52;
        let ring = (r - 0.7 - far + turned * step).rem_euclid(step);
        let l = (1. - sm(-0.4, 0.55, ring.min(step - ring) - 0.50 * brush)) * cover;
        p.over(ink.deep, cover * 0.16 * sm(0.3, 1., far / r));
        p.over(ink.line, l * 0.92);
        *when = here;
    }
    for (cx, cy, r) in [(25., -5., 1.3), (13., -11., 1.1), (31., 1., 0.9), (3., -13., 0.8)] {
        let l = 1. - sm(-0.4, 0.5, (x - crest - cx).hypot(y - up - cy) - r);
        p.over(ink.line, l * 0.9);
        if l > 0.01 {
            *when = here;
        }
    }
}

pub fn ground(dark: bool, clouds: bool) -> impl Fn(f32, f32) -> Px + Sync {
    move |x, y| {
        let gx = x * 2.;
        let gy = y * 2.;
        let n = fbm(gx * 0.006, gy * 0.006, 4) - 0.5;
        let v = y / H;
        let mut p = solid(if dark {
            m3([0.055, 0.085, 0.175], [0.020, 0.032, 0.075], v)
        } else {
            m3(
                [0.985, 0.991, 1.],
                [0.885, 0.922, 0.972],
                v * 0.9 + n * 0.12,
            )
        });
        if !clouds {
            return p;
        }
        p = clear();
        // clouds in cobalt: curls laid over one another, each drawn with one turn of the brush, and a tail of wind
        let (deep, pale): (V, V) = if dark {
            ([0.55, 0.70, 1.], [0.075, 0.125, 0.285])
        } else {
            ([0.13, 0.33, 0.78], [0.930, 0.955, 0.992])
        };
        let wob = (fbm(gx * 0.03, gy * 0.03, 8) - 0.5) * 3.;
        for &(cx, cy, s, a) in &[(424f32, 52f32, 0.56f32, 0.9f32)] {
            let (u, v) = ((x + wob - cx) / s, (y + wob - cy) / s);
            if u.abs() > 190. || v.abs() > 90. {
                continue;
            }
            for (k, &(w, len, dy)) in [(150f32, 62f32, 40f32), (-140., 50., 47.), (104., 40., 54.)]
                .iter()
                .enumerate()
            {
                let t = (u / w).clamp(0., 1.2);
                let e = (v - dy - (t * 5.).sin() * 2.5).abs() - 2.6 * (1. - t / 1.2).powf(0.7);
                if u * w.signum() > 0. && t < 1.2 && v > 44. {
                    p.over(
                        deep,
                        (1. - sm(-0.6, 0.8, e))
                            * a
                            * (0.72 - 0.12 * k as f32)
                            * (0.6 + 0.5 * noise(gx * 0.03, gy * 0.2, 6))
                            * sm(0., 0.10, t),
                    );
                }
                let _ = len;
            }
            for (k, &(lx, ly, lr)) in [
                (-46f32, 2f32, 34f32),
                (48., 4., 36.),
                (2., -24., 44.),
                (-80., 28., 24.),
                (86., 26., 25.),
                (-26., 28., 30.),
                (32., 30., 30.),
            ]
            .iter()
            .enumerate()
            {
                let (q, w) = (u - lx, v - ly);
                let r = (q * q + w * w).sqrt();
                if r > lr + 3. {
                    continue;
                }
                let cov = (1. - sm(-0.8, 0.8, (r - lr) * s)) * (1. - sm(42., 45., v));
                let dir = if lx < 0. { -1. } else { 1. };
                let th = (w.atan2(q * dir) + 0.9).rem_euclid(std::f32::consts::TAU)
                    / std::f32::consts::TAU;
                let wash = sm(0.45, 1., r / lr) * 0.42
                    + (fbm(gx * 0.02, gy * 0.02, 40 + k as u32) - 0.5) * 0.35;
                p.over(
                    m3(
                        pale,
                        deep,
                        wash.clamp(0., 0.6) * if dark { 0.35 } else { 0.5 },
                    ),
                    cov * a,
                );
                let pit = lr * 0.42;
                let e = ((r - (lr - 1.4) + th * pit).rem_euclid(pit) - 0.)
                    .min(pit - (r - (lr - 1.4) + th * pit).rem_euclid(pit));
                let lw = (1.0 + 0.9 * r / lr) * (0.75 + 0.55 * noise(gx * 0.05, gy * 0.05, 12));
                if r > lr * 0.10 {
                    p.over(
                        deep,
                        (1. - sm(-0.5, 0.6, (e - lw) * s))
                            * cov
                            * a
                            * if dark { 0.62 } else { 0.82 },
                    );
                }
            }
        }
        p
    }
}
