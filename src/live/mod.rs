//! Charts that react like the material they are made of: porcelain floods with
//! cobalt from the touch, glass ripples, paper is stamped, ink spreads along the
//! fibres. This file is what moves; `gpu.rs` and `live.frag` draw it.
//!
//! Only the graphics card draws them (feature `gl`). Without one the parts in `ui/chart.slint`
//! keep their flat shapes, with the same words, keys and results.
#![cfg_attr(not(feature = "gl"), allow(dead_code))]

#[cfg(feature = "gl")]
mod board;
mod drop;
#[cfg(feature = "gl")]
mod gpu;
#[cfg(feature = "gl")]
pub use board::Board;
pub use drop::{Place, Seen};

/// Tells the window what changed.
pub enum Tell {
    /// The card draws the charts: show its pictures, not the flat shapes.
    Lit(bool),
    /// There are new pictures: ask for them again.
    Turn(i32),
}
pub type Window = Box<dyn Fn(&mut dyn FnMut(&slint::Window))>;

/// Without the feature `gl` every chart stays flat.
#[cfg(not(feature = "gl"))]
pub struct Board;
#[cfg(not(feature = "gl"))]
impl Board {
    pub fn new(_: Window, _: Box<dyn Fn(Tell)>) -> Self {
        Self
    }
    pub fn show(&self, _: Frame, _: What) -> slint::Image {
        slint::Image::default()
    }
    pub fn hear(&self, _: Box<dyn Fn(Seen)>) {}
    pub fn place(&self, _: Place) {}
    pub fn leave(&self, _: i32) {}
    pub fn ring(&self, _: [f32; 2], _: [f32; 4]) {}
}

/// A material by its number in `Material.kind`.
pub type Kind = i32;
const PORCELAIN: Kind = 0;
const GLASS: Kind = 1;
const PAPER: Kind = 2;
const INK: Kind = 3;
const CHRISTMAS: Kind = 4;

/// Columns a band is sampled at, and the most boxes, streams or hours of a picture.
pub(crate) const WIDE: usize = 256;
pub(crate) const BANDS: usize = 8;
pub(crate) const ROWS: usize = 7 + BANDS;
/// Room around a picture for the shadows, in logical pixels.
pub const MARGIN: f32 = 24.0;

/// Where a chart is, what it is made of, and what the finger does over it.
/// Lengths are logical pixels from the chart's own corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub id: i32,
    pub size: [f32; 2],
    pub scale: f32,
    pub kind: Kind,
    pub dark: bool,
    /// Strong, middle and pale.
    pub tones: [[f32; 3]; 3],
    pub pointer: [f32; 2],
    pub over: bool,
    pub down: bool,
    /// Reduced motion: every change is there at once.
    pub still: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Tiles(Vec<Tile>),
    Bands { values: Vec<Vec<f32>>, most: f32, current: i32 },
    Flow { x: [f32; 2], streams: Vec<Stream>, ends: Vec<End>, live: bool },
    /// `hours` holds a tone per cell: 0 strong to 1 pale, 2 bare.
    Week { area: [f32; 4], hours: Vec<f32> },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    /// Follows the tile when others around it go.
    pub key: u64,
    pub at: [f32; 4],
    pub tone: f32,
    pub chosen: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stream {
    pub from: f32,
    pub to: f32,
    pub thick: f32,
    /// Lands at an end that is marked.
    pub marked: bool,
    pub dim: bool,
    pub raised: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct End {
    pub at: [f32; 4],
    pub tone: f32,
}

/// A name for a tile that stays when others go.
pub fn key(label: &str, text: &str) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    (label, text).hash(&mut h);
    h.finish()
}

/// How a thing of each material moves.
struct Body {
    /// The spring of its lift.
    stiff: f32,
    damp: f32,
    /// Seconds a colour takes to run through it.
    run: f32,
    /// Seconds a touch is felt.
    felt: f32,
}

fn body(kind: Kind) -> Body {
    let (stiff, damp, run, felt) = match kind {
        PORCELAIN => (900.0, 60.0, 0.30, 0.6),
        GLASS => (420.0, 36.0, 0.46, 2.2),
        PAPER => (300.0, 17.0, 0.13, 0.0),
        INK => (160.0, 26.0, 1.05, 6.0),
        CHRISTMAS => (220.0, 20.0, 0.40, 0.8),
        5 => (520.0, 40.0, 0.85, 1.8),
        _ => (380.0, 34.0, 0.38, 2.4),
    };
    Body { stiff, damp, run, felt }
}

/// How far a colour has come after `t` of its time: glaze floods and slows, ink goes
/// by the square root of time.
fn spread(kind: Kind, t: f32) -> f32 {
    match kind {
        PORCELAIN => 1.0 - (1.0 - t).powi(3),
        GLASS => 1.0 - (1.0 - t).powi(2),
        PAPER | CHRISTMAS => t,
        INK => t.sqrt(),
        _ => 1.0 - (1.0 - t).powf(1.6),
    }
}

/// The curve of `Curves.decelerate`, so that a tile arrives with its words.
fn decelerate(t: f32) -> f32 {
    if t <= 0.0 || t >= 1.0 {
        return t.clamp(0.0, 1.0);
    }
    let bezier = |a: f32, b: f32, s: f32| 3.0 * a * s * (1.0 - s).powi(2) + 3.0 * b * s * s * (1.0 - s) + s.powi(3);
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..14 {
        let s = (low + high) / 2.0;
        if bezier(0.1, 0.2, s) < t { low = s } else { high = s }
    }
    bezier(0.9, 1.0, (low + high) / 2.0)
}
/// `Motion.slow`.
const MOVE: f32 = 0.26;

#[derive(Clone, Copy, Default)]
struct Spring {
    at: f32,
    speed: f32,
}
impl Spring {
    /// True while it moves.
    fn step(&mut self, to: f32, dt: f32, b: &Body) -> bool {
        let n = (dt / 0.008).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as usize {
            self.speed += ((to - self.at) * b.stiff - self.speed * b.damp) * h;
            self.at += self.speed * h;
        }
        let moves = (to - self.at).abs() > 0.003 || self.speed.abs() > 0.02;
        if !moves {
            *self = Self { at: to, speed: 0.0 };
        }
        moves
    }
}

/// A colour that comes and goes from where it was touched.
#[derive(Clone, Copy)]
struct Colour {
    on: bool,
    t: f32,
    from: [f32; 2],
}

struct TileNow {
    tile: Tile,
    was: [f32; 4],
    /// 0 to 1 on the way from `was` to the tile's place.
    way: f32,
    colour: Colour,
    lift: Spring,
}
impl TileNow {
    fn place(&self) -> [f32; 4] {
        let k = decelerate(self.way);
        std::array::from_fn(|i| self.was[i] + (self.tile.at[i] - self.was[i]) * k)
    }
}

struct StreamNow {
    y: [f32; 3],
    seen: f32,
    lift: Spring,
}

struct Hour {
    was: f32,
    now: f32,
    t: f32,
    from: [f32; 2],
}

/// The bands: a line that runs on when new values come in at its end, or a change of
/// shape when they are other values.
#[derive(Default)]
struct Run {
    lines: Vec<Vec<f32>>,
    /// How many values show, and where the first of them is.
    count: usize,
    first: f32,
    most: f32,
    /// What `most` is on its way to.
    goal: f32,
    /// Seconds between the last values.
    every: f32,
    since: f32,
    before: Vec<[f32; WIDE]>,
    blend: f32,
    lift: Vec<Spring>,
}

/// One chart on the screen.
pub(crate) struct Shown {
    pub frame: Frame,
    what: What,
    tiles: Vec<TileNow>,
    streams: Vec<StreamNow>,
    hours: Vec<Hour>,
    run: Run,
    touches: Vec<([f32; 2], f32, f32)>,
    pub time: f32,
    pub hover: f32,
    pub press: f32,
    /// Something changed that a still picture has to show.
    pub dirty: bool,
}

fn inside(p: [f32; 2], r: [f32; 4]) -> bool {
    p[0] >= r[0] && p[1] >= r[1] && p[0] < r[0] + r[2] && p[1] < r[1] + r[3]
}

impl Shown {
    pub fn new(frame: Frame, what: What) -> Self {
        let mut shown = Self {
            frame,
            what: What::Tiles(Vec::new()),
            tiles: Vec::new(),
            streams: Vec::new(),
            hours: Vec::new(),
            run: Run::default(),
            touches: Vec::new(),
            time: 0.0,
            hover: 0.0,
            press: 0.0,
            dirty: true,
        };
        shown.take(frame, what);
        for t in &mut shown.tiles {
            t.colour.t = f32::from(t.tile.chosen);
        }
        shown.run.blend = 1.0;
        shown
    }

    /// Takes what the window shows now. True when it is not what it was.
    pub fn take(&mut self, frame: Frame, what: What) -> bool {
        if frame == self.frame && what == self.what {
            return false;
        }
        let strength = if matches!(what, What::Tiles(_)) { 0.6 } else { 1.0 };
        if frame.down && !self.frame.down && frame.over && !frame.still {
            self.touches.insert(0, (frame.pointer, 0.0, strength));
            self.touches.truncate(5);
        }
        // Where the finger is, or was last; without one the middle.
        let finger = if frame.over { frame.pointer } else { [-1.0; 2] };
        self.frame = frame;
        if what != self.what {
            match &what {
                What::Tiles(tiles) => self.take_tiles(tiles, finger),
                What::Bands { values, most, .. } => self.run.take(values, *most),
                What::Flow { streams, .. } => {
                    self.streams.truncate(streams.len());
                    for s in &streams[self.streams.len()..] {
                        let seen = if s.dim { DIM } else { 1.0 };
                        self.streams.push(StreamNow { y: [s.from, s.to, s.thick], seen, lift: Spring::default() });
                    }
                }
                What::Week { area, hours } => {
                    if self.hours.len() != hours.len() {
                        self.hours = hours.iter().map(|&h| Hour { was: h, now: h, t: 1.0, from: [0.0; 2] }).collect();
                    }
                    let cell = [area[2] / 24.0, area[3] / 7.0];
                    for (i, (now, &h)) in self.hours.iter_mut().zip(hours).enumerate() {
                        if now.now != h {
                            let r = [area[0] + (i % 24) as f32 * cell[0], area[1] + (i / 24) as f32 * cell[1], cell[0], cell[1]];
                            let from = if inside(finger, r) { finger } else { [r[0] + cell[0] / 2.0, r[1] + cell[1] / 2.0] };
                            *now = Hour { was: if now.t > 0.5 { now.now } else { now.was }, now: h, t: 0.0, from };
                        }
                    }
                }
            }
            self.what = what;
        }
        self.dirty = true;
        true
    }

    fn take_tiles(&mut self, tiles: &[Tile], finger: [f32; 2]) {
        let mut old = std::mem::take(&mut self.tiles);
        self.tiles = tiles
            .iter()
            .map(|&tile| match old.iter().position(|o| o.tile.key == tile.key) {
                Some(i) => {
                    let mut now = old.swap_remove(i);
                    if now.tile.at != tile.at {
                        now.was = now.place();
                        now.way = 0.0;
                    }
                    if now.tile.chosen != tile.chosen {
                        now.colour.on = tile.chosen;
                        let r = tile.at;
                        now.colour.from =
                            if inside(finger, r) { [finger[0] - r[0], finger[1] - r[1]] } else { [r[2] / 2.0, r[3] / 2.0] };
                    }
                    now.tile = tile;
                    now
                }
                None => TileNow {
                    tile,
                    was: tile.at,
                    way: 1.0,
                    colour: Colour { on: tile.chosen, t: 0.0, from: [tile.at[2] / 2.0, tile.at[3] / 2.0] },
                    lift: Spring::default(),
                },
            })
            .collect();
    }

    /// Moves everything on by `dt` seconds. True while something still moves.
    pub fn step(&mut self, dt: f32) -> bool {
        let (f, b) = (self.frame, body(self.frame.kind));
        // With reduced motion every way is done in one step.
        let dt = if f.still { 10.0 } else { dt };
        let ease = |rate: f32| 1.0 - (-dt * rate).exp();
        let mut moves = false;
        if !f.still {
            self.time += dt;
        }
        let toward = |v: &mut f32, to: f32, k: f32, near: f32| {
            *v += (to - *v) * k;
            let far = (to - *v).abs() > near;
            if !far {
                *v = to;
            }
            far
        };
        moves |= toward(&mut self.hover, f32::from(f.over), ease(10.0), 0.01);
        moves |= toward(&mut self.press, f32::from(f.down && f.over), ease(if f.down { 26.0 } else { 9.0 }), 0.01);
        self.touches.iter_mut().for_each(|t| t.1 += dt);
        self.touches.retain(|t| t.1 < b.felt);
        moves |= !self.touches.is_empty();
        let paper = f.kind == PAPER;
        for t in &mut self.tiles {
            let over = f.over && inside(f.pointer, t.tile.at);
            let to = match (over && f.down, over) {
                (true, _) if paper => -0.15,
                (true, _) => -0.9,
                (_, over) if paper => if t.tile.chosen { 0.05 } else if over { 1.0 } else { 0.25 },
                (_, over) => if over { 0.75 } else { 0.32 },
            };
            moves |= t.lift.step(to, dt.min(1.0), &b);
            t.way = (t.way + dt / MOVE).min(1.0);
            let go = dt / b.run;
            t.colour.t = (t.colour.t + if t.colour.on { go } else { -go * 1.4 }).clamp(0.0, 1.0);
            moves |= t.way < 1.0 || t.colour.t != f32::from(t.colour.on);
        }
        match &self.what {
            What::Bands { current, .. } => moves |= self.run.step(dt, *current, &b),
            What::Flow { streams, live, .. } => {
                for (now, s) in self.streams.iter_mut().zip(streams) {
                    for (y, to) in now.y.iter_mut().zip([s.from, s.to, s.thick]) {
                        moves |= toward(y, to, ease(9.0), 0.05);
                    }
                    moves |= toward(&mut now.seen, if s.dim { DIM } else { 1.0 }, ease(9.0), 0.004);
                    moves |= now.lift.step(if s.raised { 0.9 } else { 0.15 }, dt.min(1.0), &b);
                }
                moves |= *live && !f.still;
            }
            What::Week { .. } => {
                for h in &mut self.hours {
                    h.t = (h.t + dt / b.run / 0.8).min(1.0);
                    moves |= h.t < 1.0;
                }
            }
            What::Tiles(_) => {}
        }
        moves
    }

    /// Which program draws it.
    pub fn page(&self) -> u8 {
        match self.what {
            What::Bands { .. } => 0,
            What::Flow { .. } => 1,
            What::Tiles(_) => 2,
            What::Week { .. } => 3,
        }
    }

    /// Boxes, streams, bands.
    pub fn counts(&self) -> [i32; 3] {
        let boxes = if let What::Flow { ends, .. } = &self.what { ends.len() } else { self.tiles.len() };
        [boxes.min(WIDE), self.streams.len().min(WIDE), self.run.lines.len().min(BANDS)].map(|n| n as i32)
    }

    /// The area of a week, or the middle of a flow with 1 last when it runs.
    pub fn area(&self) -> [f32; 4] {
        match &self.what {
            What::Flow { x, live, .. } => [x[0], 0.0, x[1] - x[0], f32::from(*live && !self.frame.still)],
            What::Week { area, .. } => *area,
            _ => [0.0; 4],
        }
    }

    /// x, y, seconds ago, strength.
    pub fn touched(&self) -> [f32; 20] {
        let mut out = [0.0; 20];
        for (o, (at, ago, strength)) in out.chunks_exact_mut(4).zip(&self.touches) {
            o.copy_from_slice(&[at[0], at[1], *ago, *strength]);
        }
        out
    }

    /// Fills the rows the shader reads.
    pub fn pack(&self, data: &mut [[f32; 4]]) {
        let kind = self.frame.kind;
        let ran = |t: f32| if t <= 0.0 || t >= 1.0 { t } else { spread(kind, t).clamp(0.001, 0.999) };
        for (i, t) in self.tiles.iter().take(WIDE).enumerate() {
            data[i] = t.place();
            data[WIDE + i] = [t.tile.tone, ran(t.colour.t), (t.tile.key % 97) as f32 * 1.9, t.lift.at];
            data[WIDE * 2 + i] = [t.colour.from[0], t.colour.from[1], 1.0, 10.0];
        }
        match &self.what {
            What::Bands { .. } => {
                let columns = self.run.columns();
                let n = columns.len();
                let mut foot = [self.frame.size[1] + 24.0; WIDE];
                for (b, column) in columns.iter().take(BANDS).enumerate() {
                    let tone = if n > 1 { b as f32 / (n - 1) as f32 } else { 0.0 };
                    for i in 0..WIDE {
                        // The first shadow and gloss need a few pixels above the highest value.
                        let top = self.frame.size[1] - (column[i] / self.run.most.max(f32::EPSILON)).min(1.0) * (self.frame.size[1] - 8.0);
                        data[WIDE * (7 + b) + i] = [top, foot[i], tone, self.run.lift[b].at];
                        foot[i] = top;
                    }
                }
            }
            What::Flow { streams, ends, .. } => {
                for (i, e) in ends.iter().take(WIDE).enumerate() {
                    data[i] = e.at;
                    data[WIDE + i] = [e.tone, 0.0, i as f32 * 1.9, 0.0];
                    data[WIDE * 2 + i] = [0.0, 0.0, 0.0, 3.0];
                }
                // Those that are marked lie on top: they are what the picture is about.
                let all = || self.streams.iter().zip(streams).take(WIDE);
                for (i, (now, s)) in all().filter(|(_, s)| !s.marked).chain(all().filter(|(_, s)| s.marked)).enumerate() {
                    data[WIDE * 3 + i] = [now.y[0], now.y[1], now.y[2].max(1.6), 0.0];
                    let pale = if kind == INK { 0.86 } else { 0.93 };
                    data[WIDE * 4 + i] = [if s.marked { 0.0 } else { pale }, now.seen, now.lift.at, f32::from(s.marked)];
                }
            }
            What::Week { .. } => {
                for (i, h) in self.hours.iter().take(WIDE).enumerate() {
                    data[WIDE * 5 + i] = [h.was, h.now, ran(h.t), 0.0];
                    data[WIDE * 6 + i] = [h.from[0], h.from[1], 0.12, 0.0];
                }
            }
            What::Tiles(_) => {}
        }
    }
}

/// How much is left of a stream that another end was chosen over.
const DIM: f32 = 0.13;

impl Run {
    fn take(&mut self, values: &[Vec<f32>], most: f32) {
        let n = values.iter().map(Vec::len).max().unwrap_or(0);
        let whole = |v: &Vec<f32>| (0..n).map(|i| v.get(i).copied().unwrap_or(0.0).max(0.0)).collect::<Vec<_>>();
        let values: Vec<Vec<f32>> = values.iter().map(whole).collect();
        let shown = |line: &Vec<f32>| line[line.len() - self.count..].to_vec();
        let old: Vec<Vec<f32>> = self.lines.iter().map(shown).collect();
        if self.most <= 0.0 {
            self.most = most;
        }
        if values != old {
            let moved_on = n > 2 && self.count == n && old.len() == values.len() && old.iter().zip(&values).all(|(o, v)| o[1..] == v[..n - 1]);
            if moved_on {
                for (line, v) in self.lines.iter_mut().zip(&values) {
                    line.push(v[n - 1]);
                }
                self.every = if self.every > 0.0 { self.every + (self.since - self.every) * 0.4 } else { self.since }.clamp(0.1, 2.0);
                // What has left the picture is forgotten.
                let gone = (self.first.floor() as usize).saturating_sub(1);
                self.lines.iter_mut().for_each(|l| drop(l.drain(..gone)));
                self.first -= gone as f32;
            } else {
                self.before = self.columns();
                self.blend = 0.0;
                self.lines = values;
                self.count = n;
                self.first = 0.0;
            }
            self.since = 0.0;
        }
        self.lift.resize(self.lines.len(), Spring::default());
        self.goal = most;
    }

    fn step(&mut self, dt: f32, current: i32, b: &Body) -> bool {
        self.since += dt;
        let last = self.lines.first().map_or(0, |l| l.len() - self.count) as f32;
        let left = last - self.first;
        self.first = (self.first + left.max(1.0) * dt / self.every.max(0.1)).min(last);
        self.blend = (self.blend + dt / 0.35).min(1.0);
        self.most += (self.goal - self.most) * (1.0 - (-dt * 4.0).exp());
        let settles = (self.goal - self.most).abs() > self.goal.abs() * 0.002;
        if !settles {
            self.most = self.goal;
        }
        let mut moves = self.first < last || self.blend < 1.0 || settles;
        for (i, lift) in self.lift.iter_mut().enumerate() {
            moves |= lift.step(if current == i as i32 { 1.0 } else { 0.12 }, dt.min(1.0), b);
        }
        moves
    }

    /// The top of each band at every column, on top of the ones below.
    fn columns(&self) -> Vec<[f32; WIDE]> {
        let k = self.blend * self.blend * (3.0 - 2.0 * self.blend);
        let mut sum = [0.0f32; WIDE];
        let mut out = Vec::with_capacity(self.lines.len());
        for (b, line) in self.lines.iter().enumerate() {
            for (i, s) in sum.iter_mut().enumerate() {
                *s += curve(line, self.first + i as f32 / (WIDE - 1) as f32 * (self.count.max(1) - 1) as f32);
            }
            let mut now = sum;
            if k < 1.0 {
                for (i, v) in now.iter_mut().enumerate() {
                    let old = self.before.get(b).or(self.before.last()).map_or(0.0, |o| o[i]);
                    *v = old + (*v - old) * k;
                }
            }
            out.push(now);
        }
        out
    }
}

/// The value of a line between its points: smooth, and never past the values it
/// joins (Steffen's slopes, as in `chart::bands`).
fn curve(line: &[f32], x: f32) -> f32 {
    let n = line.len();
    if n < 2 {
        return line.first().copied().unwrap_or(0.0);
    }
    let i = (x.max(0.0) as usize).min(n - 2);
    let f = (x - i as f32).clamp(0.0, 1.0);
    let slope = |j: usize| {
        if j == 0 || j == n - 1 {
            return 0.0;
        }
        let (a, b) = (line[j] - line[j - 1], line[j + 1] - line[j]);
        if a * b <= 0.0 { 0.0 } else { a.signum() * 2.0 * a.abs().min(b.abs()).min((a + b).abs() / 4.0) }
    };
    let (f2, f3) = (f * f, f * f * f);
    let y = line[i] * (2.0 * f3 - 3.0 * f2 + 1.0) + slope(i) * (f3 - 2.0 * f2 + f) + line[i + 1] * (3.0 * f2 - 2.0 * f3) + slope(i + 1) * (f3 - f2);
    y.max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Kind; 7] = [PORCELAIN, GLASS, PAPER, INK, CHRISTMAS, 5, 6];

    fn frame(kind: Kind) -> Frame {
        Frame {
            id: 1,
            size: [400.0, 200.0],
            scale: 1.0,
            kind,
            dark: false,
            tones: [[0.0; 3]; 3],
            pointer: [0.0; 2],
            over: false,
            down: false,
            still: false,
        }
    }
    fn tile(key: u64, x: f32, chosen: bool) -> Tile {
        Tile { key, at: [x, 0.0, 100.0, 100.0], tone: 0.93, chosen }
    }
    /// Seconds until nothing moves.
    fn rest(s: &mut Shown) -> f32 {
        let mut t = 0.0;
        while s.step(1.0 / 60.0) {
            t += 1.0 / 60.0;
            assert!(t < 10.0, "{:?} never rests", s.frame.kind);
        }
        t
    }

    #[test]
    fn a_colour_starts_at_the_finger_and_every_material_comes_to_rest() {
        for kind in ALL {
            let mut s = Shown::new(frame(kind), What::Tiles(vec![tile(1, 0.0, false), tile(2, 100.0, false)]));
            rest(&mut s);
            let touch = Frame { pointer: [130.0, 40.0], over: true, down: true, ..frame(kind) };
            s.take(touch, What::Tiles(vec![tile(1, 0.0, false), tile(2, 100.0, true)]));
            assert_eq!(s.tiles[1].colour.from, [30.0, 40.0]);
            // The keyboard has no finger: the colour starts in the middle.
            s.take(frame(kind), What::Tiles(vec![tile(1, 0.0, true), tile(2, 100.0, true)]));
            assert_eq!(s.tiles[0].colour.from, [50.0, 50.0]);
            assert!(s.step(0.016) && s.tiles[1].colour.t < 1.0);
            rest(&mut s);
            assert!(s.tiles.iter().all(|t| t.colour.t == 1.0));
        }
    }

    #[test]
    fn reduced_motion_is_there_in_one_step() {
        let still = |kind| Frame { still: true, ..frame(kind) };
        for kind in ALL {
            let mut s = Shown::new(still(kind), What::Tiles(vec![tile(1, 0.0, false)]));
            s.step(0.016);
            s.take(Frame { over: true, down: true, ..still(kind) }, What::Tiles(vec![tile(1, 50.0, true)]));
            s.step(0.016);
            assert_eq!((s.tiles[0].colour.t, s.tiles[0].place()[0], s.touches.len()), (1.0, 50.0, 0));
        }
    }

    #[test]
    fn a_tile_keeps_its_state_when_one_before_it_goes() {
        let mut s = Shown::new(frame(INK), What::Tiles(vec![tile(1, 0.0, false), tile(2, 100.0, true)]));
        s.take(frame(INK), What::Tiles(vec![tile(2, 0.0, true)]));
        assert_eq!((s.tiles[0].colour.t, s.tiles[0].place()[0]), (1.0, 100.0));
        rest(&mut s);
        assert_eq!(s.tiles[0].place()[0], 0.0);
    }

    #[test]
    fn bands_run_on_with_new_values_and_never_jump() {
        let bands = |v: &[f32]| What::Bands { values: vec![v.to_vec()], most: 10.0, current: -1 };
        let mut s = Shown::new(frame(GLASS), bands(&[1.0, 2.0, 3.0, 4.0]));
        rest(&mut s);
        assert!((s.run.columns()[0][255] - 4.0).abs() < 0.001);
        for step in 0..6 {
            let v: Vec<f32> = (0..4).map(|i| (i + step + 2) as f32).collect();
            let before = s.run.columns()[0][100];
            s.take(frame(GLASS), bands(&v));
            assert!((s.run.columns()[0][100] - before).abs() < 0.001, "step {step}");
            for _ in 0..30 {
                s.step(1.0 / 60.0);
            }
        }
        rest(&mut s);
        assert!((s.run.columns()[0][255] - 10.0).abs() < 0.001 && s.run.lines[0].len() < 9);
    }

    #[test]
    fn a_tile_arrives_with_its_words() {
        // cubic-bezier(0.1, 0.9, 0.2, 1)
        assert!(decelerate(0.0) < 0.001 && decelerate(1.0) > 0.999);
        assert!((decelerate(0.125) - 0.725).abs() < 0.15 && decelerate(0.5) > 0.95);
    }
}
