//! What each scene shows at a moment: a [`Pose`] in, a list of things to draw out.
//! The renderers ([`super::cpu`], [`super::gpu`]) draw the same list.

use super::art::{slot, BOAT, BOW, HILLS, MARK};
use super::figures;
use super::lens::Piece;
use super::mark::{Mark, Move};
use super::shape::{Place, Shapes};
use super::{fold, mix, ribbon, smooth, tet, Look, HEIGHT, WIDTH};

/// Where a scene is in its story. All numbers may be set by hand, so a scene can
/// follow real work, stand still, or run backwards when the work failed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub look: Look,
    pub dark: bool,
    /// 0..1 over [`OPEN`]: the window has just opened.
    pub open: f32,
    /// 0..1: the work.
    pub work: f32,
    /// Seconds since the work was done, up to [`Look::tail`].
    pub done: f32,
    /// 0..1 over [`LEAVE`]: the app is being removed.
    pub leave: f32,
    /// 0..1 over [`UNWRAP`]: the present of the Christmas scene is opened.
    pub unwrap: f32,
}

/// Seconds the opening takes, a removal, and opening the present.
pub const OPEN: f32 = 2.4;
pub const LEAVE: f32 = 2.85;
pub const UNWRAP: f32 = 2.04;
/// The work may start before the present is quite open: at this much of `unwrap`.
pub const UNWRAPPED: f32 = 0.74;

impl Look {
    /// Seconds the work takes when nothing real sets the pace.
    pub fn work(self) -> f32 {
        match self {
            Look::Christmas => 6.2,
            Look::Tet => 5.6,
            _ => 3.9,
        }
    }
    /// Seconds after the work until nothing moves any more.
    pub fn tail(self) -> f32 {
        match self {
            Look::Christmas => 6.4,
            Look::Tet => 6.6,
            _ => 3.4,
        }
    }
}

impl Pose {
    /// The scene at rest with everything in its place.
    pub fn finished(look: Look, dark: bool) -> Self {
        Self {
            look,
            dark,
            open: 1.0,
            work: 1.0,
            done: look.tail(),
            leave: 0.0,
            unwrap: 1.0,
        }
    }
    /// The scene before anything has been done.
    pub fn waiting(look: Look, dark: bool) -> Self {
        Self {
            work: 0.0,
            done: 0.0,
            unwrap: 0.0,
            ..Self::finished(look, dark)
        }
    }
}

/// How a picture comes to be seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Plain,
    /// A brush line that is still wet where it is new.
    Glaze,
    /// Ink that spreads and dries.
    Ink,
    /// Along the picture's map, with a soft edge.
    Reveal,
    /// Heat that comes up, with no edge to be seen.
    Glow,
    /// Lacquer that is polished away: the coats show as rings along the map.
    Polish,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Layer {
    pub slot: usize,
    pub mode: Mode,
    pub area: [f32; 4],
    pub by: [f32; 2],
    pub turn: f32,
    pub size: f32,
    pub pivot: [f32; 2],
    pub alpha: f32,
    /// 0..1: how much of the map has been reached.
    pub reach: f32,
    /// 1 lies flat towards the back, 0 stands up on `area`'s foot.
    pub fold: f32,
    /// Keep the top row above the picture instead of nothing.
    pub sky: bool,
    /// Bobbing on water: how much, and the time.
    pub bob: [f32; 2],
    /// A light that passes over: where, how strong.
    pub sweep: [f32; 2],
    /// How strongly the ring from the falling accent bends it.
    pub ring: f32,
}

impl Layer {
    fn new(slot: usize, area: [f32; 4]) -> Self {
        Self {
            slot,
            mode: Mode::Plain,
            area,
            by: [0.0; 2],
            turn: 0.0,
            size: 1.0,
            pivot: [area[0] + area[2] * 0.5, area[1] + area[3] * 0.5],
            alpha: 1.0,
            reach: 1.0,
            fold: 0.0,
            sky: false,
            bob: [0.0; 2],
            sweep: [0.0; 2],
            ring: 0.0,
        }
    }
}

pub(crate) enum Op {
    Layer(Layer),
    Shapes(Shapes),
    Fold(Vec<fold::Corner>, f32),
    /// The glass ribbon and its crystals.
    Stream(ribbon::Pose),
    Lens(Vec<Piece>),
}

/// Where the ring starts, and how wide its wave is.
pub(crate) const RING: [f32; 2] = [650.0, 130.0];
/// The wind of light over the porcelain.
pub(crate) const SWEEP: f32 = 70.0;

pub(crate) struct Frame {
    pub ops: Vec<Op>,
    /// 0 no ring, else how far it has run, 0..1.5.
    pub ring: f32,
}

fn cubic(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x < 0.5 {
        4.0 * x * x * x
    } else {
        1.0 - (2.0 - 2.0 * x).powi(3) / 2.0
    }
}
fn out(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}
fn root(x: f32) -> f32 {
    x.clamp(0.0, 1.0).powf(0.62)
}
fn back(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.2 * x.powi(3) + 1.2 * x.powi(2)
}
fn part(x: f32, from: f32, long: f32) -> f32 {
    ((x - from) / long).clamp(0.0, 1.0)
}

/// Numbers that change at given times; between two of them they glide.
fn keys<const N: usize>(t: f32, list: &[(f32, [f32; N])]) -> [f32; N] {
    let i = list.iter().rposition(|k| k.0 <= t).unwrap_or(0);
    let (a, b) = (&list[i], &list[(i + 1).min(list.len() - 1)]);
    let f = if b.0 > a.0 { ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 0.0 };
    std::array::from_fn(|k| mix(a.1[k], b.1[k], f))
}

/// The accent starts to fall this long after the work is done, and lands then.
pub(crate) const TIP: f32 = 0.62;
pub(crate) const LANDS: f32 = TIP + 0.47;
const FULL: [f32; 4] = [0.0, 0.0, WIDTH, HEIGHT];

pub(crate) fn frame(pose: &Pose, mark: &Mark) -> Frame {
    let unit = pose.look.work();
    // The time of the scene: 1 is the end of the work, and the tail runs on.
    let t = pose.work + if pose.work >= 1.0 { pose.done / unit } else { 0.0 };
    let since = if pose.work >= 1.0 { pose.done } else { 0.0 };
    let ring = if since > LANDS { (since - LANDS).min(1.5) } else { 0.0 };
    let ring = if ring >= 1.5 { 0.0 } else { ring };
    // The accent comes off first, then the colour runs back, then the scene goes.
    let gone = pose.leave * LEAVE;
    let away = cubic(part(gone, 0.95, 1.7));
    let mut ops = Vec::new();
    let opened = pose.open * OPEN;
    let wrapped = pose.look == Look::Christmas && pose.unwrap < 1.0;
    let ground = Layer {
        sky: true,
        ..Layer::new(0, if pose.look == Look::Christmas { HILLS } else { FULL })
    };
    // Under the closed present there is nothing to see.
    if !(wrapped && pose.unwrap <= 0.0) {
        ops.push(Op::Layer(ground));
        match pose.look {
            Look::Porcelain => porcelain(&mut ops, pose, t, since, opened, away),
            Look::Ink => ink(&mut ops, pose, t, opened, away),
            Look::Paper => {
                let start = 0.15 * cubic(part(opened, 0.15, 1.5));
                let up = mix(start, 1.0, cubic(t / 1.06)) * (1.0 - away);
                ops.push(Op::Fold(fold::mesh(up, pose.dark), 1.0));
            }
            Look::Glass => {
                let start = out(opened / 1.9);
                ops.push(Op::Stream(ribbon::Pose {
                    flow: mix(0.30 * start, 1.0, cubic(t / 1.10)) + away,
                    lamp: mix(start - 1.0, 4.2, out(t / 1.35)) + away * 1.8,
                    ring,
                    dark: pose.dark,
                }));
            }
            Look::Tet => {
                ops.push(Op::Layer(Layer {
                    mode: Mode::Polish,
                    reach: t.min(1.0) * (1.0 - away),
                    ..Layer::new(1, FULL)
                }));
                if since > LANDS && gone <= 0.0 {
                    let mut s = Shapes::default();
                    tet::sparks(&mut s, since - LANDS);
                    ops.push(Op::Shapes(s));
                }
            }
            Look::Cinder => {
                // The hearth is laid as the window opens; removing the app clears it away.
                let laid = out(part(opened, 0.1, 1.2)) * (1.0 - away);
                ops.push(Op::Layer(Layer { alpha: laid, ..Layer::new(1, FULL) }));
                // The heat goes back to the middle first, as a fire does that gets no air.
                let out_ = 1.0 - smooth(gone / 1.5);
                let bank = smooth(part(since, 0.5, 2.6)) * out_;
                let burns = smooth(part(t, 0.0, 0.12)) * (1.0 - 0.30 * bank);
                ops.push(Op::Layer(Layer { mode: Mode::Glow, reach: t.min(1.0) * out_, alpha: burns * laid, ..Layer::new(2, FULL) }));
                ops.push(Op::Layer(Layer { alpha: bank * laid, ..Layer::new(3, FULL) }));
            }
            Look::Christmas => {
                for (k, i) in [3, 2, 1].into_iter().enumerate() {
                    let from = k as f32 * 0.11;
                    if t <= from {
                        continue;
                    }
                    ops.push(Op::Layer(Layer {
                        alpha: part(t, from, 0.02),
                        fold: 1.0 - back(part(t, from, 0.24)),
                        ring: 6.0,
                        sky: false,
                        ..Layer::new(i, HILLS)
                    }));
                }
                // Painted from the front to the back; drawn the other way round.
                let n = ops.len();
                ops[1..n].reverse();
                let mut s = Shapes::default();
                figures::village(&mut s, part(t, 0.16, 0.84), 1.0 - away, pose.dark);
                ops.push(Op::Shapes(s));
            }
        }
        the_mark(&mut ops, pose, &mark.on(pose.look), since, gone, ring);
        if pose.look == Look::Paper {
            ops.push(Op::Shapes(cranes(t, away, pose.dark)));
        }
        if pose.look == Look::Christmas && t > 0.0 {
            let mut s = Shapes::default();
            figures::snow(&mut s, t * unit);
            ops.push(Op::Shapes(s));
        }
    }
    if wrapped {
        present(&mut ops, pose.unwrap * UNWRAP);
    }
    Frame { ops, ring }
}

fn porcelain(ops: &mut Vec<Op>, pose: &Pose, t: f32, since: f32, opened: f32, away: f32) {
    let glow = if pose.dark { 0.42 } else { 0.55 };
    let light = part(since, 1.38, 1.7);
    let sweep = if light > 0.0 && light < 1.0 {
        [mix(-200.0, 1150.0, cubic(light)), glow]
    } else {
        [0.0; 2]
    };
    let drift = cubic(t / 1.1);
    ops.push(Op::Layer(Layer {
        by: [mix(46.0, 0.0, drift) + 120.0 * away, 0.0],
        alpha: mix(0.5, 1.0, drift) * (1.0 - away),
        sweep,
        ..Layer::new(1, FULL)
    }));
    let start = 0.17 * out(part(opened, 0.12, 1.2));
    ops.push(Op::Layer(Layer {
        mode: Mode::Glaze,
        reach: mix(start, 1.0, t.min(1.0)) * (1.0 - away),
        sweep,
        ring: 9.0,
        ..Layer::new(2, FULL)
    }));
}

fn ink(ops: &mut Vec<Op>, pose: &Pose, t: f32, opened: f32, away: f32) {
    let pan = mix(1.0, -0.55, cubic(t / 1.5));
    for (i, far) in [16.0, 26.0, 42.0, 64.0].into_iter().enumerate() {
        let n = i as f32;
        let reach = if i == 0 {
            root((opened - 0.1) / 2.3)
        } else {
            root(part(t, 0.02 + (n - 1.0) * 0.19, 0.62))
        };
        if reach <= 0.0 {
            continue;
        }
        ops.push(Op::Layer(Layer {
            mode: Mode::Ink,
            by: [far * pan, 0.0],
            size: 1.062 + n * 0.022,
            reach,
            alpha: 1.0 - part(away, (3.0 - n) * 0.15, 0.5),
            sky: true,
            ..Layer::new(1 + i, FULL)
        }));
    }
    let there = cubic(part(t, 0.24, 0.23)) * (1.0 - away);
    let x = mix(-190.0, 26.0, out(part(t, 0.20, 1.16))) + 274.0 * away;
    let mut birds = Shapes::default();
    figures::river(&mut birds, part(t, 0.12, 1.3), (x, there), 1.0 - away, pose.dark);
    let rests = 1.0 - smooth((t - 1.36) / 0.4);
    ops.push(Op::Layer(Layer {
        by: [x, 0.0],
        alpha: there,
        bob: [1.4 * rests * there, t * Look::Ink.work()],
        ..Layer::new(5, BOAT)
    }));
    ops.push(Op::Shapes(birds));
}

struct Bird {
    way: [[f32; 2]; 3],
    size: f32,
    from: f32,
    long: f32,
    colour: [u32; 2],
}
const BIRDS: [Bird; 5] = [
    Bird { way: [[366., 322.], [250., 372.], [330., 262.]], size: 1.12, from: 0., long: 0.95, colour: [0xfffdf8, 0xffe2b2] },
    Bird { way: [[30., 560.], [90., 330.], [246., 342.]], size: 0.62, from: 0.18, long: 0.72, colour: [0xfab08c, 0xffaa60] },
    Bird { way: [[-60., 520.], [40., 360.], [184., 396.]], size: 0.42, from: 0.30, long: 0.66, colour: [0xf6cc78, 0xffcd78] },
    Bird { way: [[250., 560.], [300., 150.], [474., 60.]], size: 0.46, from: 0.10, long: 0.80, colour: [0xffe2cc, 0xffbe82] },
    Bird { way: [[330., 580.], [400., 90.], [566., 34.]], size: 0.32, from: 0.24, long: 0.74, colour: [0xfab08c, 0xffaa60] },
];

fn cranes(t: f32, away: f32, dark: bool) -> Shapes {
    let mut s = Shapes::default();
    let u = (t / 1.38).min(1.0);
    for (i, b) in BIRDS.iter().enumerate() {
        let n = i as f32;
        let q = smooth((u - b.from) / b.long);
        let r = 1.0 - q;
        let at = |k: usize| r * r * b.way[0][k] + 2.0 * r * q * b.way[1][k] + q * q * b.way[2][k];
        let fly = q * r * 4.0 + away;
        let mut step = (4.6 * smooth(q * 1.25)).min(4.0);
        if step > 3.2 {
            let beat = 0.5 + 0.45 * (u * 46.0 + n * 2.0 + away * 30.0).sin();
            step = (step - beat * fly.min(1.0)).max(3.05);
        }
        let first = i == 0;
        let place = Place {
            at: [at(0) + away * 620.0, at(1) - away * (330.0 + n * 30.0)],
            turn: (-6.0 - 20.0 * fly * if first { 0.5 } else { 1.0 } * (1.0 - q * 0.4)).to_radians(),
            size: b.size * if first { 1.0 } else { (0.4 + q).min(1.0) },
            alpha: 1.0,
        };
        figures::crane(&mut s, &place, step, super::shape::hex(b.colour[dark as usize]));
    }
    s
}

fn the_mark(ops: &mut Vec<Op>, pose: &Pose, mark: &Mark, since: f32, gone: f32, ring: f32) {
    // The colour runs a good half with the work and the rest when it is done.
    let fill = 0.583 * smooth(pose.work / 0.62) + 0.417 * smooth(since / TIP);
    let fill = fill * (1.0 - smooth((gone - 0.45) / 1.5));
    let fades = 1.0 - part(gone, 2.25, 0.6);
    let falling = part(since, TIP, 0.76);
    let lifted = part(gone, 0.0, 0.7);
    let [x, y, turn, size, alpha] = if gone > 0.0 {
        keys(
            lifted,
            &[
                (0.0, [0.0, 0.0, 0.0, 1.0, 1.0]),
                (0.2, [0.0, 10.0, 0.0, 1.0, 1.0]),
                (1.0, [90.0, -230.0, 0.59, 1.0, 0.0]),
            ],
        )
    } else if falling < 0.62 {
        // It falls, so it is slow at first and fast when it lands.
        let f = (falling / 0.62).powf(2.1);
        [90.0 * (1.0 - f), mix(-230.0, 7.0, f), mix(0.59, -0.035, f), mix(1.25, 0.985, f), falling / 0.15]
    } else {
        keys(
            falling,
            &[
                (0.62, [0.0, 7.0, -0.035, 0.985, 1.0]),
                (0.82, [0.0, -3.0, 0.01, 1.0, 1.0]),
                (1.0, [0.0, 0.0, 0.0, 1.0, 1.0]),
            ],
        )
    };
    let alpha = alpha.min(1.0) * if since > TIP || gone > 0.0 { 1.0 } else { 0.0 };
    let area = MARK;
    let last = mark.bars.len().saturating_sub(1);
    if pose.look == Look::Glass {
        let still = Move { by: [0.0; 2], turn: 0.0, size: 1.0, pivot: [658.0, 120.0] };
        let moved = Move { by: [x, y], turn, size, ..still };
        let flash = if ring > 0.0 { (-ring * 2.4).exp() } else { 0.0 };
        // Clear glass waits where the last piece will land, as the mould does in
        // the other looks, so that the mark is whole from the start.
        let waits = if gone > 0.0 { lifted * fades } else { 1.0 - smooth((falling - 0.5) / 0.12) };
        let place = mark.bars.last().map(|bar| Piece {
            fill: 0.0,
            alpha: waits,
            flash,
            ..bar.piece(area, pose.dark, &still)
        });
        let list = mark.bars.iter().enumerate().map(|(i, bar)| {
            let tip = i == last;
            Piece {
                fill: if tip { 1.0 } else { (fill * last as f32 - i as f32).clamp(0.0, 1.0) },
                alpha: if tip { alpha } else { fades },
                flash,
                ..bar.piece(area, pose.dark, if tip { &moved } else { &still })
            }
        });
        ops.push(Op::Lens(place.into_iter().chain(list).collect()));
        return;
    }
    // The dry gaps of the finished strokes show paper, not the first wash.
    let mold = if pose.look == Look::Ink { fades * (1.0 - 0.75 * smooth(since / TIP)) } else { fades };
    ops.push(Op::Layer(Layer { alpha: mold, ..Layer::new(slot::MOLD, area) }));
    ops.push(Op::Layer(Layer { mode: Mode::Reveal, reach: fill, ..Layer::new(slot::BODY, area) }));
    if pose.look == Look::Ink {
        // A drop that spreads instead of a piece that falls.
        let spread = 1.0 - (1.0 - part(since, TIP + 0.32, 0.9)).powi(3);
        ops.push(Op::Layer(Layer {
            mode: Mode::Reveal,
            reach: spread,
            alpha: 1.0 - lifted,
            ..Layer::new(slot::TIP, area)
        }));
        return;
    }
    let spot = |u: f32, v: f32| [area[0] + area[2] * u, area[1] + area[3] * v];
    ops.push(Op::Layer(Layer {
        by: [x, y],
        turn,
        size,
        alpha,
        pivot: spot(0.75, 0.22),
        ..Layer::new(slot::TIP, area)
    }));
    if pose.look == Look::Christmas {
        let hat = part(since, 1.88, 1.05);
        let [x, y, turn, size, alpha] = keys(
            hat,
            &[
                (0.0, [-24.0, 262.0, 40.0, 0.30, 0.0]),
                (0.10, [-34.0, 200.0, -20.0, 0.40, 1.0]),
                (0.28, [-62.0, 40.0, -150.0, 0.66, 1.0]),
                (0.46, [-70.0, -60.0, -250.0, 0.86, 1.0]),
                (0.62, [-34.0, -46.0, -318.0, 0.96, 1.0]),
                (0.74, [0.0, 6.0, -358.0, 1.0, 1.0]),
                (0.88, [0.0, -3.0, -361.0, 1.0, 1.0]),
                (1.0, [0.0, 0.0, -360.0, 1.0, 1.0]),
            ],
        );
        let dress = |slot: usize, by: [f32; 3], pivot: [f32; 2]| {
            let k = area[2] / 256.0;
            let side = area[2] * by[2];
            let box_ = [area[0] + by[0] * k, area[1] + by[1] * k, side, side];
            Layer {
                pivot: [box_[0] + side * pivot[0], box_[1] + side * pivot[1]],
                ..Layer::new(slot, box_)
            }
        };
        if let Some(at) = mark.hat.filter(|_| hat > 0.0) {
            ops.push(Op::Layer(Layer {
                by: [x, y],
                turn: turn.to_radians(),
                size,
                alpha: alpha * (1.0 - lifted),
                ..dress(slot::HAT, at, [0.26, 0.24])
            }));
        }
        let cap = part(since, 2.44, 0.62);
        if let Some(at) = mark.snow.filter(|_| cap > 0.0) {
            let f = (cap / 0.8).min(1.0).powf(2.1);
            let y = if cap < 0.8 { mix(-150.0, 5.0, f) } else { 5.0 * (1.0 - (cap - 0.8) / 0.2) };
            ops.push(Op::Layer(Layer {
                by: [0.0, y],
                alpha: (cap / 0.3).min(1.0) * (1.0 - lifted),
                ..dress(slot::SNOW, at, [0.74, 0.18])
            }));
        }
    }
}

/// The present, `s` seconds after it was pulled open: the bow drops, the ribbons
/// slide off, the paper opens in four.
fn present(ops: &mut Vec<Op>, s: f32) {
    let apart = cubic(part(s, 1.09, 0.95));
    for (i, [x, y, turn]) in [[-640.0, -330.0, -9.0], [330.0, -330.0, 10.0], [-640.0, 360.0, 7.0], [330.0, 360.0, -8.0f32]]
        .into_iter()
        .enumerate()
    {
        ops.push(Op::Layer(Layer {
            by: [x * apart, y * apart],
            turn: turn.to_radians() * apart,
            alpha: 1.0 - part(s, 1.69, 0.35),
            ..Layer::new(slot::WRAP + i, FULL)
        }));
    }
    let slides = cubic(part(s, 0.76, 0.6));
    if slides < 1.0 {
        for (i, by) in [[-WIDTH * 1.1, 0.0], [0.0, -HEIGHT * 1.5]].into_iter().enumerate() {
            ops.push(Op::Layer(Layer {
                by: by.map(|v| v * slides),
                ..Layer::new(slot::WRAP + 4 + i, FULL)
            }));
        }
    }
    let bow = part(s, 0.0, 0.76);
    if bow < 1.0 {
        let [y, turn, size, alpha] = keys(
            bow,
            &[
                (0.0, [0.0, 0.0, 1.0, 1.0]),
                (0.3, [0.0, 0.0, 1.07, 1.0]),
                (0.6, [40.0, 0.06, 0.88, 1.0]),
                (1.0, [330.0, 0.42, 0.6, 0.0]),
            ],
        );
        ops.push(Op::Layer(Layer { by: [0.0, y], turn, size, alpha, ..Layer::new(slot::WRAP + 6, BOW) }));
    }
}
