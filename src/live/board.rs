//! Keeps the charts of a window moving: takes what each one shows, draws those that
//! changed before the next frame, and rests when nothing moves.

use super::{Seen, Tell, Window};
use crate::draw::live::drop::{Droplet, Wave};
use crate::draw::live::gpu::{Drew, Painter};
use crate::draw::live::{Frame, Place, Shown, What, MARGIN};
use crate::gpu::{card, image};
use slint::wgpu_30::wgpu::Texture;
use slint::{Image, RenderingState, Timer};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

/// Keep it as long as the window.
pub struct Board(Rc<Inner>);

struct Inner {
    window: Window,
    tell: Box<dyn Fn(Tell)>,
    /// Who wants to know about the drop.
    hear: RefCell<Option<Box<dyn Fn(Seen)>>>,
    live: RefCell<Live>,
    /// The window is drawn for the drop to look at, not for the screen.
    looking: Cell<bool>,
}

#[derive(Default)]
struct Live {
    charts: HashMap<i32, Chart>,
    card: Option<Painter>,
    turn: i32,
    last: Option<Instant>,
    asked: bool,
    drop: Droplet,
    /// The drop as it was drawn last: what to show and where.
    lens: Option<(Image, [f32; 4])>,
    /// When it last looked at the window, and what that took.
    looked: Option<(Instant, Duration)>,
    /// The next frame is one we asked for.
    own: bool,
    /// What was last said about the drop.
    seen: Seen,
}

struct Chart {
    shown: Shown,
    target: Option<Texture>,
    /// The turn it last asked for its picture.
    seen: i32,
}

/// The longest step, so that a pause does not end in a leap.
const STEP: f32 = 0.05;
/// How soon to ask again for a program that is not ready.
const SOON: Duration = Duration::from_millis(15);

impl Board {
    pub fn new(window: Window, tell: Box<dyn Fn(Tell)>) -> Self {
        let inner = Rc::new(Inner { window, tell, hear: RefCell::default(), live: RefCell::default(), looking: Cell::new(false) });
        let weak = Rc::downgrade(&inner);
        (inner.window)(&mut |w| {
            let weak = weak.clone();
            // The software renderer has no card to give: the charts stay flat.
            let _ = w.set_rendering_notifier(move |state, api| {
                let Some(inner) = weak.upgrade() else { return };
                if inner.looking.get() {
                    return;
                }
                match state {
                    RenderingState::RenderingSetup => {
                        let card = card(api).map(Painter::new);
                        let lit = card.is_some();
                        inner.live.borrow_mut().card = card;
                        (inner.tell)(Tell::Lit(lit));
                        inner.say(false);
                    }
                    RenderingState::BeforeRendering => inner.draw(&weak),
                    RenderingState::RenderingTeardown => {
                        *inner.live.borrow_mut() = Live::default();
                        (inner.tell)(Tell::Lit(false));
                        inner.say(false);
                    }
                    _ => {}
                }
            });
        });
        Self(inner)
    }

    /// What a chart shows now. Gives its last picture and has a new one made when it changed.
    pub fn show(&self, frame: Frame, what: What) -> Image {
        let mut live = self.0.live.borrow_mut();
        let live = &mut *live;
        if live.card.is_none() || frame.id == 0 || frame.size.iter().any(|s| *s < 1.0) {
            return Image::default();
        }
        let turn = live.turn;
        let chart = match live.charts.entry(frame.id) {
            std::collections::hash_map::Entry::Occupied(e) => {
                let chart = e.into_mut();
                chart.shown.take(frame, what);
                chart
            }
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(Chart { shown: Shown::new(frame, what), target: None, seen: turn })
            }
        };
        chart.seen = turn;
        if chart.shown.dirty && !live.asked {
            live.asked = true;
            ask(&Rc::downgrade(&self.0), Duration::ZERO);
        }
        chart.target.as_ref().map(image).unwrap_or_default()
    }
}

impl Board {
    /// Tells about the drop from now on.
    pub fn hear(&self, f: Box<dyn Fn(Seen)>) {
        *self.0.hear.borrow_mut() = Some(f);
        self.0.live.borrow_mut().seen = Seen::default();
        self.0.say(false);
    }

    /// A control asks for the drop, or moves the one it has.
    pub fn place(&self, place: Place) {
        self.touch(|drop| drop.take(place));
    }

    pub fn leave(&self, id: i32) {
        self.touch(|drop| drop.leave(id));
    }

    /// A ring from a touch, kept inside a box.
    pub fn ring(&self, from: [f32; 2], inside: [f32; 4]) {
        self.touch(|drop| drop.wave = Some(Wave { from, t: 0.0, inside }));
    }

    fn touch(&self, change: impl FnOnce(&mut Droplet)) {
        let mut live = self.0.live.borrow_mut();
        if live.card.is_none() {
            return;
        }
        change(&mut live.drop);
        if !live.asked {
            live.asked = true;
            ask(&Rc::downgrade(&self.0), Duration::ZERO);
        }
    }
}

/// Asks for a frame, never from inside another one.
fn ask(inner: &Weak<Inner>, wait: Duration) {
    let inner = inner.clone();
    Timer::single_shot(wait, move || {
        if let Some(inner) = inner.upgrade() {
            {
                let mut live = inner.live.borrow_mut();
                live.asked = false;
                live.own = true;
            }
            inner.look();
            (inner.window)(&mut |w| w.request_redraw());
        }
    });
}

impl Inner {
    fn draw(&self, weak: &Weak<Self>) {
        let (mut turn, mut scale) = (None, 1.0);
        (self.window)(&mut |w| scale = w.scale_factor());
        {
            let mut live = self.live.borrow_mut();
            let live = &mut *live;
            let Some(card) = &mut live.card else { return };
            let now = Instant::now();
            let gone = live.last.map_or(STEP, |last| now.duration_since(last).as_secs_f32());
            let (mut drew, mut moves, mut later) = (false, false, false);
            // A chart that is no longer asked for has left the window.
            let current = live.turn;
            live.charts.retain(|_, c| current - c.seen < 3);
            for chart in live.charts.values_mut() {
                let shown = &mut chart.shown;
                if !shown.dirty {
                    continue;
                }
                // After a rest the first step is one frame, not the whole rest.
                shown.dirty = shown.step(if gone > STEP { 0.016 } else { gone });
                match card.draw(shown, &mut chart.target) {
                    Drew::Yes => drew = true,
                    Drew::Later => (shown.dirty, later) = (true, true),
                    Drew::No => {}
                }
                moves |= shown.dirty;
            }
            if live.drop.moves() {
                // Until it has something to bend it waits.
                if live.looked.is_some() {
                    moves |= live.drop.step(if gone > STEP { 0.016 } else { gone });
                }
                // The window changed by itself under a drop that rests.
                moves |= !std::mem::take(&mut live.own);
            }
            live.lens = if live.drop.moves() { card.lens(&live.drop, scale).map(|(t, at)| (image(t), at)) } else { None };
            if !live.drop.moves() && live.looked.take().is_some() {
                card.forget();
            }
            // Controls are told about the drop once its program is ready.
            if card.waits() {
                (moves, later) = (true, true);
            }
            live.last = Some(now);
            if drew {
                live.turn += 1;
                turn = Some(live.turn);
            }
            if moves && !live.asked {
                live.asked = true;
                // A window that is not held to the screen's rate would spin.
                ask(weak, if later { SOON } else { Duration::from_millis(if gone < 0.004 { 12 } else { 0 }) });
            }
        }
        if let Some(turn) = turn {
            (self.tell)(Tell::Turn(turn));
        }
        self.say(false);
    }

    /// Takes a picture of the window without the drop, for the drop to bend. A renderer on
    /// wgpu does not hand out the window it draws, so this draws it once more; at most a
    /// sixth of the time goes there.
    fn look(&self) {
        {
            let live = self.live.borrow();
            let rested = live.looked.is_none_or(|(when, took)| when.elapsed() >= took * 5);
            if !live.drop.moves() || !rested || !live.card.as_ref().is_some_and(Painter::bends) {
                return;
            }
        }
        let start = Instant::now();
        self.looking.set(true);
        self.say(true);
        let mut picture = None;
        (self.window)(&mut |w| picture = w.take_snapshot().ok());
        self.say(false);
        self.looking.set(false);
        let live = &mut *self.live.borrow_mut();
        if let (Some(picture), Some(card)) = (picture, &mut live.card) {
            card.look([picture.width(), picture.height()], picture.as_bytes());
            live.looked = Some((Instant::now(), start.elapsed()));
        }
    }

    /// Says how the drop is, when that has changed. With `bare` on, the window shows
    /// neither the drop nor the key under it.
    fn say(&self, bare: bool) {
        let seen = {
            let mut live = self.live.borrow_mut();
            let (picture, at) = live.lens.clone().unwrap_or_default();
            let lit = live.card.as_ref().is_some_and(Painter::bends);
            let seen = Seen { lit, id: live.drop.place.id, lift: live.drop.lift, bare, at, picture };
            if seen == live.seen {
                return;
            }
            live.seen = seen.clone();
            seen
        };
        if let Some(hear) = &*self.hear.borrow() {
            hear(seen);
        }
    }
}

const _: () = assert!(MARGIN == 24.0, "ui/chart.slint has the same margin");
