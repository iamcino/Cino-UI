//! Runs a scene in a window: it moves the pose, plays the sounds, paints the
//! pictures on a thread and shows the result, on the graphics card if it can.
//! [`bind_setup!`](crate::bind_setup) connects it to `SetupLayout`.

use super::cpu::{Cpu, Pictures};
use super::mark::Mark;
use super::story::Pose;
use super::{smooth, Canvas, Look, HEIGHT, WIDTH};
use crate::draw::scene::art::{list, slot, Picture};
use crate::draw::scene::director::thumb;
pub use crate::draw::scene::director::{Director, State, Wish};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode, Window};
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// What a stage tells the window.
pub enum Show {
    Scene(Image),
    /// Small round pictures of the scenes, in the order of [`Look::ALL`].
    Thumbs(Vec<Image>),
    State(i32),
    /// The look the scene has by now, and whether it is the dark one.
    Look(i32, bool),
    /// The present is still under the words.
    Covered(bool),
}

type Ask = Box<dyn Fn() -> Option<Wish>>;
type Tell = Box<dyn Fn(Show)>;
type Window_ = Box<dyn Fn(&mut dyn FnMut(&Window))>;

/// Keep it as long as the window.
pub struct Stage(Rc<Inner>);

struct Inner {
    ask: Ask,
    tell: Tell,
    window: Window_,
    timer: Timer,
    live: RefCell<Live>,
}

struct Live {
    mark: Mark,
    director: Option<Director>,
    last: Instant,
    /// What the pictures are for: look, dark, scale in percent.
    made: Option<(Look, bool, u32)>,
    /// What the pictures on show are for.
    seen: Option<(Look, bool)>,
    next: Pictures,
    missing: usize,
    painting: Option<Receiver<(usize, Arc<Picture>)>>,
    pictures: Pictures,
    thumbs: Option<(bool, Receiver<Vec<SharedPixelBuffer<Rgba8Pixel>>>)>,
    thumbs_dark: Option<bool>,
    /// How far a change of look has come, 0..1.
    change: Option<f32>,
    cpu: Cpu,
    canvas: Option<Canvas>,
    before: Option<Canvas>,
    #[cfg(feature = "gpu")]
    gpu: Option<super::gpu::Gpu>,
    on_card: bool,
    dirty: bool,
    /// What a frame costs on the CPU.
    drawing: Duration,
}

/// Seconds a change of look takes.
const CHANGE: f32 = 0.62;
/// From here on the present has left the words.
const UNCOVERED: f32 = 0.68;

impl Stage {
    /// `ask` reads what the window wants, `tell` hands back what to show, and
    /// `window` runs a function on the window. [`bind_setup!`](crate::bind_setup)
    /// writes all three.
    pub fn new(mark: Mark, ask: Ask, tell: Tell, window: Window_) -> Self {
        let inner = Rc::new(Inner {
            ask,
            tell,
            window,
            timer: Timer::default(),
            live: RefCell::new(Live {
                mark,
                director: None,
                last: Instant::now(),
                made: None,
                seen: None,
                next: Pictures::default(),
                missing: 0,
                painting: None,
                pictures: Pictures::default(),
                thumbs: None,
                thumbs_dark: None,
                change: None,
                cpu: Cpu::default(),
                canvas: None,
                before: None,
                #[cfg(feature = "gpu")]
                gpu: None,
                on_card: false,
                dirty: true,
                drawing: Duration::ZERO,
            }),
        });
        #[cfg(feature = "gpu")]
        Inner::take_card(&inner);
        let stage = Self(inner);
        stage.waker()();
        stage
    }

    /// Call it when something the window asks for has changed.
    pub fn waker(&self) -> impl Fn() + 'static {
        let weak = Rc::downgrade(&self.0);
        move || Inner::wake(&weak)
    }

    /// Draws at once, on the CPU and without a sound, where the scene comes to
    /// rest. For pictures and tests; a window in use never needs it.
    pub fn still(&self) {
        let inner = &self.0;
        let Some(wish) = (inner.ask)() else { return };
        inner.timer.stop();
        let scale = inner.scale();
        let sharp = scale.clamp(1.0, 2.0);
        let mut live = inner.live.borrow_mut();
        live.on_card = false;
        live.painting = None;
        live.change = None;
        live.dirty = false;
        live.made = Some((wish.look, wish.dark, (sharp * 100.0) as u32));
        live.seen = Some((wish.look, wish.dark));
        live.pictures = Pictures::paint(wish.look, wish.dark, sharp, &live.mark);
        let mut director = Director::new(&wish);
        let rest = Wish { reduced: true, ..wish };
        for _ in 0..8 {
            director.step(0.0, &rest, |_| {});
        }
        let told = [
            Show::State(director.shown as i32),
            Show::Look(wish.look as i32, wish.dark),
            Show::Covered(wish.look == Look::Christmas && director.pose.unwrap < UNCOVERED),
            Show::Thumbs(Look::ALL.map(|l| Image::from_rgba8_premultiplied(thumb(l, wish.dark))).to_vec()),
        ];
        live.thumbs = None;
        live.thumbs_dark = Some(wish.dark);
        live.director = Some(director);
        let scene = live.draw(&wish, scale);
        drop(live);
        for show in told.into_iter().chain([Show::Scene(scene)]) {
            (inner.tell)(show);
        }
    }
}

/// The time between two frames: that of the screen, at least 60 a second and at most
/// 165, but never so short that `drawing` one leaves the window no time for anything else.
fn pace(hertz: Option<f32>, drawing: Duration) -> Duration {
    let screen = 1000.0 / hertz.unwrap_or(60.0).clamp(60.0, 165.0);
    Duration::from_millis((drawing.as_secs_f32() * 1500.0).max(screen).min(16.0) as u64)
}

impl Inner {
    fn wake(weak: &Weak<Self>) {
        let Some(inner) = weak.upgrade() else { return };
        if inner.timer.running() {
            return;
        }
        if let Ok(mut live) = inner.live.try_borrow_mut() {
            live.last = Instant::now();
        }
        let weak = weak.clone();
        inner.timer.start(TimerMode::Repeated, pace(None, Duration::ZERO), move || {
            if let Some(inner) = weak.upgrade() {
                inner.tick();
            }
        });
    }

    fn scale(&self) -> f32 {
        let mut scale = 1.0;
        (self.window)(&mut |w| scale = w.scale_factor());
        scale
    }

    fn tick(&self) {
        let Some(wish) = (self.ask)() else {
            self.timer.stop();
            return;
        };
        let scale = self.scale();
        let mut told = Vec::new();
        let goes_on = {
            let mut live = self.live.borrow_mut();
            let live = &mut *live;
            live.collect(&wish, scale, &mut told);
            // Until its programs are ready the CPU draws.
            #[cfg(feature = "gpu")]
            if !live.on_card && live.gpu.as_ref().is_some_and(|g| g.ready() == Some(true)) {
                live.on_card = true;
                live.dirty = true;
            }
            // Nothing moves before there is something to see.
            let now = Instant::now();
            let dt = now.duration_since(live.last).as_secs_f32().min(0.05);
            live.last = now;
            let mut moving = live.painting.is_some() || live.thumbs.is_some();
            if let Some((look, dark)) = live.seen {
                // The scene keeps its look until the pictures of the new one are there.
                let wish = Wish { look, dark, ..wish };
                let director = live.director.get_or_insert_with(|| Director::new(&wish));
                let kind = wish.look as i32;
                let moved = director.step(dt, &wish, |cue| {
                    if wish.sounds {
                        crate::sound::slint_play(kind, cue as i32);
                    }
                });
                if moved {
                    live.dirty = true;
                    moving = true;
                }
                told.push(Show::State(director.shown as i32));
                told.push(Show::Look(look as i32, dark));
                told.push(Show::Covered(look == Look::Christmas && director.pose.unwrap < UNCOVERED));
                if live.pictures.0[slot::WRAP].is_some() && director.pose.unwrap >= 1.0 {
                    live.pictures.unwrapped();
                }
                if let Some(change) = &mut live.change {
                    *change += dt / CHANGE;
                    live.dirty = true;
                    moving = true;
                    if *change >= 1.0 || wish.reduced {
                        live.change = None;
                        live.before = None;
                    }
                }
                if live.dirty && !live.on_card {
                    live.dirty = false;
                    told.push(Show::Scene(live.draw(&wish, scale)));
                    // The slowest of the last frames counts, and is forgotten little by little.
                    live.drawing = now.elapsed().max(live.drawing * 9 / 10);
                }
            }
            moving || live.dirty
        };
        for show in told {
            (self.tell)(show);
        }
        let (on_card, drawing) = {
            let live = self.live.borrow();
            (live.on_card, live.drawing)
        };
        #[allow(unused_mut)]
        let mut hertz = None;
        (self.window)(&mut |w| {
            if on_card {
                w.request_redraw();
            }
            #[cfg(feature = "winit")]
            {
                hertz = crate::window::refresh_rate(w);
            }
        });
        if !goes_on {
            self.timer.stop();
            return;
        }
        let pace = pace(hertz, if on_card { Duration::ZERO } else { drawing });
        if self.timer.interval() != pace {
            self.timer.set_interval(pace);
        }
    }

    #[cfg(feature = "gpu")]
    fn take_card(inner: &Rc<Self>) {
        use slint::RenderingState;
        let weak = Rc::downgrade(inner);
        (inner.window)(&mut |w| {
            let weak = weak.clone();
            let taken = w.set_rendering_notifier(move |state, api| {
                let Some(inner) = weak.upgrade() else { return };
                match state {
                    RenderingState::RenderingSetup => {
                        inner.live.borrow_mut().gpu = super::gpu::Gpu::new(api);
                        Self::wake(&weak);
                    }
                    RenderingState::BeforeRendering => inner.on_card(),
                    RenderingState::RenderingTeardown => {
                        let mut live = inner.live.borrow_mut();
                        live.gpu = None;
                        live.on_card = false;
                    }
                    _ => {}
                }
            });
            // The software renderer has no card to give: the CPU draws.
            let _ = taken;
        });
    }

    #[cfg(feature = "gpu")]
    fn on_card(&self) {
        let Some(wish) = (self.ask)() else { return };
        let scale = self.scale();
        let image = {
            let mut live = self.live.borrow_mut();
            let live = &mut *live;
            let (Some(gpu), Some(director), true) = (&mut live.gpu, &live.director, live.dirty) else {
                return;
            };
            live.dirty = false;
            let size = [WIDTH, HEIGHT].map(|v| (v * scale).round() as u32);
            let reveal = live.change.map(|t| super::gpu::Reveal { middle: wish.from, radius: spread(t) });
            gpu.draw(size, &director.pose, &live.pictures, &live.mark, reveal)
        };
        let Some(image) = image else { return };
        (self.tell)(Show::Scene(image));
    }
}

fn spread(t: f32) -> f32 {
    smooth(t) * (WIDTH.hypot(HEIGHT) + 30.0)
}

impl Live {
    /// Starts painting what is missing and takes in what is ready.
    fn collect(&mut self, wish: &Wish, scale: f32, told: &mut Vec<Show>) {
        // Above this the eye gains nothing and the memory grows.
        let sharp = scale.clamp(1.0, 2.0);
        let want = (wish.look, wish.dark, (sharp * 100.0) as u32);
        if self.made != Some(want) {
            self.made = Some(want);
            self.next = Pictures::default();
            self.missing = list(wish.look).len();
            let (send, receive) = channel();
            let mark = self.mark.clone();
            let (look, dark) = (wish.look, wish.dark);
            self.painting = Some(receive);
            std::thread::spawn(move || {
                Pictures::each(look, dark, sharp, &mark, |i, p| send.send((i, p)).is_ok());
            });
        }
        if let Some(from) = &self.painting {
            let mut got = false;
            while let Ok((i, p)) = from.try_recv() {
                self.next.set(i, p);
                self.missing -= 1;
                got = true;
            }
            let all = self.missing == 0;
            let same = self.seen == Some((wish.look, wish.dark));
            let first = self.seen.is_none();
            // The present hides the scene, so it is enough to begin with.
            let enough = all || (first && self.next.0[slot::MOLD].is_some()) || (first && self.next.0[slot::WRAP + 6].is_some());
            if got && (same || enough) {
                if !first && !same {
                    self.before = self.canvas.take();
                    #[cfg(feature = "gpu")]
                    if let Some(gpu) = &mut self.gpu {
                        gpu.keep();
                    }
                    self.change = Some(0.0);
                }
                self.pictures = self.next.clone();
                self.seen = Some((wish.look, wish.dark));
                self.dirty = true;
            }
            if all {
                self.painting = None;
            }
        }
        // The small pictures wait until the scene itself is there.
        if self.painting.is_none() && self.thumbs_dark != Some(wish.dark) {
            self.thumbs_dark = Some(wish.dark);
            let (send, receive) = channel();
            let dark = wish.dark;
            self.thumbs = Some((dark, receive));
            std::thread::spawn(move || send.send(Look::ALL.map(|l| thumb(l, dark)).to_vec()));
        }
        if let Some((_, from)) = &self.thumbs {
            if let Ok(list) = from.try_recv() {
                told.push(Show::Thumbs(list.into_iter().map(Image::from_rgba8_premultiplied).collect()));
                self.thumbs = None;
            }
        }
    }

    /// The CPU's picture. A pose that needs no new one is the caller's to know.
    fn draw(&mut self, wish: &Wish, scale: f32) -> Image {
        let pose = self.director.as_ref().map_or_else(|| Pose::waiting(wish.look, wish.dark), |d| d.pose);
        // Without a card more pixels cost time; the picture is stretched instead.
        let scale = scale.clamp(1.0, 1.5);
        let key = (scale * 100.0) as u32;
        if self.canvas.as_ref().is_none_or(|c| (c.scale * 100.0) as u32 != key) {
            self.canvas = Some(Canvas::new(WIDTH, HEIGHT, scale));
        }
        let canvas = self.canvas.as_mut().expect("made above");
        self.cpu.draw(canvas, &pose, &self.pictures, &self.mark);
        if let (Some(t), Some(before)) = (self.change, &self.before) {
            if before.pixels.len() == canvas.pixels.len() {
                let (radius, [mx, my]) = (spread(t), wish.from);
                canvas.bands(|b| {
                    let (top, width, scale) = (b.top, b.width, b.scale);
                    for (i, px) in b.rows.iter_mut().enumerate() {
                        let (x, y) = ((i % width) as f32 / scale, (top + i / width) as f32 / scale);
                        let keep = smooth(((x - mx).hypot(y - my) - radius) / 26.0 + 1.0);
                        if keep > 0.0 {
                            let old = before.pixels[top * width + i];
                            for k in 0..4 {
                                px[k] = super::mix(px[k] as f32, old[k] as f32, keep) as u8;
                            }
                        }
                    }
                });
            }
        }
        Image::from_rgba8_premultiplied(SharedPixelBuffer::clone_from_slice(
            canvas.pixels.as_flattened(),
            canvas.width as u32,
            canvas.height as u32,
        ))
    }
}

/// Connects a window that shows `SetupLayout` to its scenes. Call it once, right
/// after the window is made, and keep what it returns as long as the window. The
/// app's main `.slint` must re-export the global:
/// `export { Material, SetupStage } from "@cino-ui";`
///
/// `let _stage = cino_ui::bind_setup!(ui, SetupStage, my_mark());`
///
/// It takes the window's rendering notifier. With the `gpu` feature the graphics
/// card draws; otherwise, or where there is none, the CPU does.
#[macro_export]
macro_rules! bind_setup {
    ($ui:expr, $stage:ident, $mark:expr) => {{
        use ::slint::ComponentHandle as _;
        use $crate::scene::stage::{Show, Stage, State, Wish};
        let ui = &$ui;
        let (ask, tell, window) = (ui.as_weak(), ui.as_weak(), ui.as_weak());
        let stage = Stage::new(
            $mark,
            Box::new(move || {
                let ui = ask.upgrade()?;
                let s = ui.global::<$stage>();
                Some(Wish {
                    look: $crate::scene::Look::from_index(s.get_look()),
                    dark: s.get_dark(),
                    state: State::from_index(s.get_state()),
                    progress: s.get_progress(),
                    reduced: s.get_reduced(),
                    sounds: s.get_sounds(),
                    from: [s.get_from_x(), s.get_from_y()],
                })
            }),
            Box::new(move |show| {
                let Some(ui) = tell.upgrade() else { return };
                let s = ui.global::<$stage>();
                match show {
                    Show::Scene(image) => s.set_scene(image),
                    Show::Thumbs(list) => s.set_thumbs(::slint::ModelRc::from(list.as_slice())),
                    Show::State(i) => s.set_shown(i),
                    Show::Look(i, dark) => {
                        s.set_seen(i);
                        s.set_seen_dark(dark);
                    }
                    Show::Covered(on) => s.set_covered(on),
                }
            }),
            Box::new(move |run| {
                if let Some(ui) = window.upgrade() {
                    run(ui.window());
                }
            }),
        );
        let wake = stage.waker();
        let s = ui.global::<$stage>();
        s.on_wake(move || wake());
        s.set_bound(true);
        stage
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_follow_the_screen_but_leave_time_for_the_window() {
        let ms = |hertz, drawing| pace(hertz, Duration::from_millis(drawing)).as_millis();
        assert_eq!([ms(None, 0), ms(Some(60.0), 0), ms(Some(30.0), 0)], [16; 3]);
        assert_eq!([ms(Some(120.0), 1), ms(Some(165.0), 1), ms(Some(500.0), 1)], [8, 6, 6]);
        assert_eq!([ms(Some(165.0), 6), ms(Some(165.0), 30)], [9, 16]);
    }
}
