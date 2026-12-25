//! The drop of liquid glass: what moves. `drop.wgsl` bends the picture under it, words
//! and icons included, and `DropLayer` lays the result over the window.
//!
//! There is one drop in a window, as there is one pointer. It rises out of a control
//! that is touched, runs to where the choice goes and sinks back into the key there.
#![cfg_attr(not(feature = "gpu"), allow(dead_code))]

/// Where the drop is wanted. Lengths are logical pixels, places from the window's corner.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    /// The control it belongs to, 0 for none.
    pub id: i32,
    /// x, y, width and height of what it lies over.
    pub at: [f32; 4],
    /// Where it rises, when it is not up yet.
    pub from: [f32; 4],
    /// How far it stands out on each side once it is up, across and down.
    pub swell: [f32; 2],
    /// Its corners at rest. A round one takes half its height.
    pub radius: f32,
    /// It stays up while this is on.
    pub held: bool,
    pub dark: bool,
}

/// The drop as the window's parts see it: which control has it, and how far it is up.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub lit: bool,
    pub id: i32,
    pub lift: f32,
    /// Neither the drop nor the key under it is to be seen now.
    pub bare: bool,
    /// Where its picture goes: x, y, width and height.
    pub at: [f32; 4],
    pub picture: slint::Image,
}

/// A ring on the surface, from where it was touched.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wave {
    pub from: [f32; 2],
    pub t: f32,
    /// It stays inside this box.
    pub inside: [f32; 4],
}

/// How long a ring runs, in seconds.
pub(crate) const WAVE: f32 = 0.9;
const RISE: f32 = 0.11;
const SINK: f32 = 0.17;

#[derive(Clone, Copy, Default)]
struct Spring {
    at: f32,
    speed: f32,
}

impl Spring {
    fn step(&mut self, to: f32, h: f32, stiff: f32, damp: f32) {
        self.speed += ((to - self.at) * stiff - self.speed * damp) * h;
        self.at += self.speed * h;
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Droplet {
    pub place: Place,
    middle: [Spring; 2],
    half: [Spring; 2],
    /// Runs after the drop and is drawn into it: what makes it a liquid.
    tail: [Spring; 2],
    pub lift: f32,
    /// It has been all the way up, so a short click still shows it.
    up: bool,
    pub wave: Option<Wave>,
}

fn middle(b: [f32; 4]) -> [f32; 2] {
    [b[0] + b[2] / 2.0, b[1] + b[3] / 2.0]
}

impl Droplet {
    /// Rises out of a control, or goes on from where it is.
    pub fn take(&mut self, place: Place) {
        if self.place.id != place.id || self.lift <= 0.0 {
            let (m, still) = (middle(place.from), |at| Spring { at, speed: 0.0 });
            self.middle = m.map(still);
            self.tail = self.middle;
            self.half = [place.from[2] / 2.0, place.from[3] / 2.0].map(still);
            self.lift = 0.0;
        }
        self.up &= self.lift > 0.0 && self.place.id == place.id;
        self.place = place;
    }

    /// Lets go. Nothing happens when another control has it by now.
    pub fn leave(&mut self, id: i32) {
        if self.place.id == id {
            self.place.held = false;
        }
    }

    pub fn moves(&self) -> bool {
        self.place.id != 0 || self.wave.is_some()
    }

    /// Goes on by `dt` seconds. True while there is more to come without a new touch.
    pub fn step(&mut self, dt: f32) -> bool {
        if let Some(w) = &mut self.wave {
            w.t += dt;
            if w.t >= WAVE {
                self.wave = None;
            }
        }
        if self.place.id == 0 {
            return self.wave.is_some();
        }
        let (to, half) = (middle(self.place.at), [self.place.at[2] / 2.0, self.place.at[3] / 2.0]);
        let n = (dt / 0.004).ceil().max(1.0);
        // Under a finger it keeps up; on its own way it takes its time.
        let (stiff, damp) = if self.place.held { (900.0, 46.0) } else { (420.0, 30.0) };
        for _ in 0..n as usize {
            let h = dt / n;
            for i in 0..2 {
                self.middle[i].step(to[i], h, stiff, damp);
                self.half[i].step(half[i], h, 380.0, 30.0);
                self.tail[i].step(self.middle[i].at, h, 260.0, 30.0);
            }
        }
        let off = |s: &Spring, to: f32| (s.at - to).abs() > 0.4 || s.speed.abs() > 12.0;
        let runs = (0..2).any(|i| off(&self.middle[i], to[i]) || off(&self.half[i], half[i]) || off(&self.tail[i], to[i]));
        let near = (0..2).all(|i| (self.middle[i].at - to[i]).abs() < 2.0);
        if self.place.held || !self.up || !near {
            self.lift = (self.lift + dt / RISE).min(1.0);
            self.up |= self.lift >= 1.0;
        } else {
            self.lift -= dt / SINK;
            if self.lift <= 0.0 {
                *self = Self { wave: self.wave, ..Self::default() };
                return self.wave.is_some();
            }
        }
        !self.place.held || runs || self.lift < 1.0 || self.wave.is_some()
    }

    /// Middle and half size, drawn out along the way it runs. It keeps its volume, so it
    /// gets thinner as it gets longer.
    pub fn shape(&self) -> [f32; 4] {
        let speed = self.middle.map(|s| s.speed);
        let fast = speed[0].hypot(speed[1]);
        let pull = (fast / 3600.0).min(0.35) * self.lift;
        let along = if fast > 1.0 { speed.map(|s| (s / fast).abs()) } else { [0.0; 2] };
        let size = |i: usize| {
            let half = self.half[i].at + self.place.swell[i] * ease(self.lift);
            (half * (1.0 + pull * along[i] - 0.6 * pull * along[1 - i])).max(1.0)
        };
        [self.middle[0].at, self.middle[1].at, size(0), size(1)]
    }

    /// The bead behind it. It stays close enough to hang on: one drop, not two.
    pub fn tail(&self) -> [f32; 2] {
        let [x, y, w, h] = self.shape();
        let most = [w + 0.5 * h, 1.2 * h];
        [0, 1].map(|i| self.tail[i].at.clamp([x, y][i] - most[i], [x, y][i] + most[i]))
    }

    /// The corners of the key at rest; up, water pulls itself round.
    pub fn radius(&self) -> f32 {
        let [_, _, x, y] = self.shape();
        let (key, round) = (self.place.radius.min(x.min(y)), x.min(y));
        key + (round - key) * ease(self.lift)
    }

    /// The part of the window that changes, as left, top, right and bottom.
    pub fn reach(&self) -> [f32; 4] {
        let mut all = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        let mut add = |x0: f32, y0: f32, x1: f32, y1: f32| {
            all = [all[0].min(x0), all[1].min(y0), all[2].max(x1), all[3].max(y1)];
        };
        if self.place.id != 0 {
            // Room for the shadow.
            let ([x, y, w, h], t, room) = (self.shape(), self.tail(), 22.0);
            add(x - w - room, y - h - room, x + w + room, y + h + room);
            add(t[0] - h - room, t[1] - h - room, t[0] + h + room, t[1] + h + room);
        }
        if let Some(w) = self.wave {
            let ([x, y], r, b) = (w.from, ring(w.t) + 34.0, w.inside);
            add((x - r).max(b[0]), (y - r).max(b[1]), (x + r).min(b[0] + b[2]), (y + r).min(b[1] + b[3]));
        }
        all
    }
}

/// How far a ring has come.
pub(crate) fn ring(t: f32) -> f32 {
    12.0 + 270.0 * t
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Gives a window its drop of liquid glass. Call it once after the window is made and
/// keep what it returns as long as the window. The app's main `.slint` must re-export the
/// global: `export { Drops } from "@cino-ui";`
///
/// `let _drops = cino_ui::bind_drops!(ui, Drops);`
///
/// A window has one rendering notifier, so one with charts shares theirs:
///
/// `let charts = cino_ui::bind_charts!(ui, Charts); cino_ui::bind_drops!(ui, Drops, charts);`
///
/// `WindowShell` shows the drop. A window without one puts `DropLayer {}` last, over
/// everything else.
///
/// It needs the feature `gpu` and the renderer that comes with it. Otherwise controls look and work as
/// they do without it.
#[cfg(feature = "runtime")]
#[macro_export]
macro_rules! bind_drops {
    ($ui:expr, $drops:ident) => {{
        use ::slint::ComponentHandle as _;
        let window = $ui.as_weak();
        let board = ::std::rc::Rc::new($crate::live::Board::new(
            Box::new(move |run| {
                if let Some(ui) = window.upgrade() {
                    run(ui.window());
                }
            }),
            Box::new(|_| {}),
        ));
        $crate::bind_drops!($ui, $drops, board);
        board
    }};
    ($ui:expr, $drops:ident, $board:expr) => {{
        use ::slint::ComponentHandle as _;
        let ui = &$ui;
        let d = ui.global::<$drops>();
        let ids = ::std::cell::Cell::new(0);
        d.on_join(move || {
            ids.set(ids.get() + 1);
            ids.get()
        });
        let to = $board.clone();
        d.on_place(move |p| {
            to.place($crate::live::Place {
                id: p.id,
                at: [p.x, p.y, p.width, p.height],
                from: [p.from_x, p.from_y, p.from_width, p.from_height],
                swell: [p.swell_x, p.swell_y],
                radius: p.radius,
                held: p.held,
                dark: p.dark,
            })
        });
        let to = $board.clone();
        d.on_leave(move |id| to.leave(id));
        let to = $board.clone();
        d.on_ring(move |x, y, bx, by, bw, bh| to.ring([x, y], [bx, by, bw, bh]));
        let tell = ui.as_weak();
        $board.hear(Box::new(move |seen| {
            if let Some(ui) = tell.upgrade() {
                let d = ui.global::<$drops>();
                d.set_lit(seen.lit);
                d.set_id(seen.id);
                d.set_lift(seen.lift);
                d.set_bare(seen.bare);
                let [x, y, width, height] = seen.at;
                d.set_at_x(x);
                d.set_at_y(y);
                d.set_at_width(width);
                d.set_at_height(height);
                d.set_picture(seen.picture);
            }
        }));
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: [f32; 4] = [10.0, 10.0, 80.0, 28.0];

    fn place(at: [f32; 4], held: bool) -> Place {
        Place { id: 3, at, from: KEY, swell: [5.0, 4.0], radius: 14.0, held, dark: false }
    }

    fn rest(d: &mut Droplet) -> usize {
        (0..1000).position(|_| !d.step(0.016)).expect("it comes to rest")
    }

    #[test]
    fn a_short_click_still_shows_the_drop_and_then_it_is_gone() {
        let mut d = Droplet::default();
        d.take(place([170.0, 10.0, 80.0, 28.0], false));
        let (mut most, mut frames) = (0.0f32, 0);
        while d.step(0.016) {
            most = most.max(d.lift);
            frames += 1;
            assert!(frames < 90, "it lands within a second and a half");
        }
        assert_eq!(most, 1.0);
        assert_eq!((d.place.id, d.lift), (0, 0.0));
    }

    #[test]
    fn a_held_drop_stays_and_asks_for_no_more_frames() {
        let mut d = Droplet::default();
        d.take(place(KEY, true));
        rest(&mut d);
        assert_eq!((d.place.id, d.lift), (3, 1.0));
        assert_eq!(d.shape().map(f32::round), [50.0, 24.0, 45.0, 18.0]);
        d.leave(8);
        assert!(d.place.held, "another control does not take it down");
        d.leave(3);
        rest(&mut d);
        assert_eq!(d.place.id, 0);
    }

    #[test]
    fn it_is_longer_and_thinner_on_its_way_and_its_tail_is_behind() {
        let mut d = Droplet::default();
        d.take(place(KEY, true));
        rest(&mut d);
        let still = d.shape();
        d.take(place([410.0, 10.0, 80.0, 28.0], true));
        for _ in 0..5 {
            d.step(0.016);
        }
        let runs = d.shape();
        assert!(runs[2] > still[2] && runs[3] < still[3]);
        assert!(d.tail()[0] < runs[0]);
        let [x0, _, x1, _] = d.reach();
        assert!(x0 < d.tail()[0] && x1 > runs[0] + runs[2]);
    }

    #[test]
    fn a_ring_stays_in_its_box_and_ends() {
        let mut d = Droplet { wave: Some(Wave { from: [20.0, 20.0], t: 0.4, inside: [0.0, 0.0, 60.0, 50.0] }), ..Droplet::default() };
        assert_eq!(d.reach(), [0.0, 0.0, 60.0, 50.0]);
        rest(&mut d);
        assert!(!d.moves());
    }
}
