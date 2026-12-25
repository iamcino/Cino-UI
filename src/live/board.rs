//! Keeps the charts of a window moving: takes what each one shows, draws those that
//! changed before the next frame, and rests when nothing moves.

use super::drop::{Droplet, Wave};
use super::gpu::{Card, Target};
use super::{Frame, Place, Seen, Shown, Tell, What, Window, MARGIN};
use slint::{GraphicsAPI, Image, RenderingState, Timer};
use std::cell::RefCell;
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
}

#[derive(Default)]
struct Live {
    charts: HashMap<i32, Chart>,
    card: Option<Card>,
    turn: i32,
    last: Option<Instant>,
    asked: bool,
    drop: Droplet,
    /// What was last said about the drop.
    seen: Seen,
}

struct Chart {
    shown: Shown,
    target: Option<Target>,
    /// The turn it last asked for its picture.
    seen: i32,
}

/// The longest step, so that a pause does not end in a leap.
const STEP: f32 = 0.05;

impl Board {
    pub fn new(window: Window, tell: Box<dyn Fn(Tell)>) -> Self {
        let inner = Rc::new(Inner { window, tell, hear: RefCell::default(), live: RefCell::default() });
        let weak = Rc::downgrade(&inner);
        (inner.window)(&mut |w| {
            let weak = weak.clone();
            // The software renderer has no card to give: the charts stay flat.
            let _ = w.set_rendering_notifier(move |state, api| {
                let Some(inner) = weak.upgrade() else { return };
                match (state, api) {
                    (RenderingState::RenderingSetup, GraphicsAPI::NativeOpenGL { get_proc_address }) => {
                        // SAFETY: the renderer has made its context current.
                        let gl = unsafe { glow::Context::from_loader_function_cstr(|n| get_proc_address(n)) };
                        let card = Card::new(Rc::new(gl)).map_err(|e| eprintln!("cino-ui: {e}")).ok();
                        let lit = card.is_some();
                        inner.live.borrow_mut().card = card;
                        (inner.tell)(Tell::Lit(lit));
                        inner.say();
                    }
                    (RenderingState::BeforeRendering, _) => inner.draw(&weak),
                    (RenderingState::AfterRendering, _) => inner.glass(),
                    (RenderingState::RenderingTeardown, _) => {
                        *inner.live.borrow_mut() = Live::default();
                        (inner.tell)(Tell::Lit(false));
                        inner.say();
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
        chart.target.as_ref().map_or_else(Image::default, |t| {
            // SAFETY: the texture belongs to the renderer's own context and lives as
            // long as the chart is asked for.
            unsafe {
                slint::BorrowedOpenGLTextureBuilder::new_gl_2d_rgba_texture(t.texture.0, (t.size[0] as u32, t.size[1] as u32).into())
                    .origin(slint::BorrowedOpenGLTextureOrigin::BottomLeft)
                    .build()
            }
        })
    }
}

impl Board {
    /// Tells about the drop from now on.
    pub fn hear(&self, f: Box<dyn Fn(Seen)>) {
        *self.0.hear.borrow_mut() = Some(f);
        self.0.live.borrow_mut().seen = Seen::default();
        self.0.say();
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
            inner.live.borrow_mut().asked = false;
            (inner.window)(&mut |w| w.request_redraw());
        }
    });
}

impl Inner {
    fn draw(&self, weak: &Weak<Self>) {
        let mut turn = None;
        {
            let mut live = self.live.borrow_mut();
            let live = &mut *live;
            let Some(card) = &mut live.card else { return };
            let now = Instant::now();
            let gone = live.last.map_or(STEP, |last| now.duration_since(last).as_secs_f32());
            let (mut drew, mut moves) = (false, false);
            // A chart that is no longer asked for has left the window.
            let current = live.turn;
            live.charts.retain(|_, c| {
                let here = current - c.seen < 3;
                if let (false, Some(t)) = (here, &c.target) {
                    card.delete(t);
                }
                here
            });
            for chart in live.charts.values_mut() {
                let shown = &mut chart.shown;
                if !shown.dirty {
                    continue;
                }
                // After a rest the first step is one frame, not the whole rest.
                shown.dirty = shown.step(if gone > STEP { 0.016 } else { gone });
                moves |= shown.dirty;
                drew |= card.draw(shown, &mut chart.target);
            }
            if live.drop.moves() {
                moves |= live.drop.step(if gone > STEP { 0.016 } else { gone });
            }
            live.last = Some(now);
            if drew {
                live.turn += 1;
                turn = Some(live.turn);
            }
            if moves && !live.asked {
                live.asked = true;
                // A window that is not held to the screen's rate would spin.
                ask(weak, Duration::from_millis(if gone < 0.004 { 12 } else { 0 }));
            }
        }
        if let Some(turn) = turn {
            (self.tell)(Tell::Turn(turn));
        }
        self.say();
    }

    /// Bends the finished picture of the window under the drop.
    fn glass(&self) {
        let mut size = ([0; 2], 1.0);
        (self.window)(&mut |w| size = ([w.size().width as i32, w.size().height as i32], w.scale_factor()));
        let live = &mut *self.live.borrow_mut();
        if let (true, Some(card)) = (live.drop.moves(), &mut live.card) {
            card.glass(&live.drop, size.1, size.0);
        }
    }

    /// Says how the drop is, when that has changed.
    fn say(&self) {
        let seen = {
            let mut live = self.live.borrow_mut();
            let seen = Seen { lit: live.card.is_some(), id: live.drop.place.id, lift: live.drop.lift };
            if seen == live.seen {
                return;
            }
            live.seen = seen;
            seen
        };
        if let Some(hear) = &*self.hear.borrow() {
            hear(seen);
        }
    }
}

const _: () = assert!(MARGIN == 24.0, "ui/chart.slint has the same margin");
