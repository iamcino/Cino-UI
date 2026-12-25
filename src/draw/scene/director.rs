//! What a setup window goes through: moves the pose of a scene towards what the window
//! asks for, tells the sounds, and draws the small round picture of each scene.

use super::art::{list, slot};
use super::cpu::{Cpu, Pictures};
use super::mark::Mark;
use super::story::{Pose, LEAVE, OPEN, UNWRAP, UNWRAPPED};
use super::{Canvas, Look, HEIGHT, WIDTH};
use crate::draw::sound::Cue;
use crate::draw::Sheet;
use std::sync::Arc;

/// What the setup is doing, in the order of `SetupState` in Slint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Start,
    Upgrade,
    Working,
    Done,
    Failed,
    Remove,
    Removing,
    Removed,
}

impl State {
    pub fn from_index(i: i32) -> Self {
        use State::*;
        [Start, Upgrade, Working, Done, Failed, Remove, Removing, Removed][i.clamp(0, 7) as usize]
    }
    fn removes(self) -> bool {
        matches!(self, Self::Remove | Self::Removing | Self::Removed)
    }
}

/// What the window asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wish {
    pub look: Look,
    pub dark: bool,
    pub state: State,
    /// 0..1, or below 0 when the work cannot say.
    pub progress: f32,
    pub reduced: bool,
    pub sounds: bool,
    /// Where a change of look starts from, in logical pixels.
    pub from: [f32; 2],
}

/// Moves a pose towards what is asked. No clock and no window of its own.
#[derive(Clone, Debug)]
pub struct Director {
    pub pose: Pose,
    /// What the words may say by now: the story has to get there first.
    pub shown: State,
    steps: usize,
    landed: bool,
    failed: bool,
}

/// How much faster the rest plays once the real work is done.
const HURRY: f32 = 1.9;
/// Without a number from the app the scene waits here for the end.
const WAITS: f32 = 0.9;
const STEPS: [f32; 3] = [0.04, 0.32, 0.58];
const LAST: State = State::Done;

impl Director {
    pub fn new(wish: &Wish) -> Self {
        let mut pose = Pose::waiting(wish.look, wish.dark);
        pose.open = 0.0;
        if matches!(wish.state, State::Done | State::Remove) {
            pose = Pose::finished(wish.look, wish.dark);
        }
        if wish.state == State::Removed {
            pose = Pose { leave: 1.0, ..Pose::finished(wish.look, wish.dark) };
        }
        if wish.state == State::Failed {
            pose.unwrap = 1.0;
        }
        Self {
            pose,
            shown: wish.state,
            steps: 0,
            landed: wish.state == LAST,
            failed: wish.state == State::Failed,
        }
    }

    /// One step of `dt` seconds. Tells the sounds to play and whether to go on.
    pub fn step(&mut self, dt: f32, wish: &Wish, mut sound: impl FnMut(Cue)) -> bool {
        let before = (self.pose, self.shown);
        if wish.look != self.pose.look || wish.dark != self.pose.dark {
            self.pose.look = wish.look;
            self.pose.dark = wish.dark;
            // At rest a new look is at rest too; it does not play its story again.
            if wish.state == LAST && self.shown == LAST {
                self.pose = Pose::finished(wish.look, wish.dark);
            }
            if wish.state == State::Failed {
                self.pose.unwrap = 1.0;
            }
            if matches!(wish.state, State::Start | State::Upgrade) {
                self.pose.unwrap = 0.0;
                self.pose.open = 0.35;
            }
        }
        let dt = if wish.reduced { 1000.0 } else { dt };
        let p = &mut self.pose;
        let unit = p.look.work();
        let toward = |v: f32, to: f32, by: f32| if v < to { (v + by).min(to) } else { (v - by).max(to) };
        p.open = toward(p.open, 1.0, dt / OPEN);
        if !wish.state.removes() && p.leave > 0.0 {
            p.leave = 0.0;
        }
        match wish.state {
            State::Start | State::Upgrade => {
                p.work = toward(p.work, 0.0, dt / 1.2);
                p.done = 0.0;
                self.steps = 0;
                self.landed = false;
                self.failed = false;
                self.shown = wish.state;
                if p.work <= 0.0 {
                    p.unwrap = 0.0;
                }
            }
            State::Working | State::Done => {
                self.failed = false;
                let ends = wish.state == LAST;
                if !(ends && self.shown == LAST) && !self.landed {
                    self.shown = State::Working;
                }
                if p.look != Look::Christmas {
                    p.unwrap = 1.0;
                } else if p.unwrap < 1.0 {
                    if p.unwrap <= 0.0 {
                        sound(Cue::Open);
                    }
                    p.unwrap = (p.unwrap + dt / UNWRAP).min(1.0);
                }
                if p.unwrap >= UNWRAPPED {
                    let goal = if ends {
                        1.0
                    } else if wish.progress < 0.0 {
                        WAITS
                    } else {
                        wish.progress.min(0.97)
                    };
                    if p.work < goal {
                        // Slower near a goal that may still move.
                        let near = if ends { HURRY.min(1.0 + p.done + 0.9) } else { ((goal - p.work) * 8.0).clamp(0.12, 1.0) };
                        p.work = (p.work + dt / unit * near).min(goal);
                    } else if ends {
                        p.done = (p.done + dt).min(p.look.tail());
                    }
                }
                while self.steps < STEPS.len() && p.work > STEPS[self.steps] {
                    self.steps += 1;
                    if !wish.reduced {
                        sound(Cue::Step);
                    }
                }
                if !self.landed && p.done >= super::story::LANDS {
                    self.landed = true;
                    self.shown = LAST;
                    sound(Cue::Success);
                }
            }
            State::Failed => {
                if !self.failed {
                    self.failed = true;
                    sound(Cue::Error);
                }
                self.shown = wish.state;
                self.landed = false;
                self.steps = 0;
                p.done = 0.0;
                p.work = toward(p.work, 0.0, dt / 1.2);
                p.unwrap = toward(p.unwrap, 1.0, dt / UNWRAP);
            }
            State::Remove => {
                *p = Pose::finished(wish.look, wish.dark);
                self.shown = wish.state;
            }
            State::Removing | State::Removed => {
                if p.leave <= 0.0 {
                    let Pose { look, dark, .. } = *p;
                    *p = Pose::finished(look, dark);
                    sound(Cue::Lift);
                }
                p.leave = (p.leave + dt / LEAVE).min(1.0);
                let gone = wish.state == State::Removed && p.leave >= 1.0;
                if gone && self.shown != State::Removed {
                    sound(Cue::Close);
                }
                self.shown = if gone { State::Removed } else { State::Removing };
            }
        }
        before != (self.pose, self.shown)
    }
}

/// A round picture of a scene, 112 pixels wide, without the mark.
pub fn thumb<S: Sheet>(look: Look, dark: bool) -> S {
    const SIDE: usize = 112;
    let ([x, y], wide) = match look {
        Look::Porcelain => ([424.0, 46.0], 92.0),
        Look::Glass => ([596.0, 300.0], 210.0),
        Look::Paper => ([566.0, 262.0], 240.0),
        Look::Ink => ([706.0, 300.0], 210.0),
        Look::Christmas => ([548.0, 200.0], 250.0),
        Look::Tet => ([468.0, 396.0], 200.0),
        Look::Cinder => ([654.0, 400.0], 210.0),
    };
    let scale = SIDE as f32 / wide;
    let mark = Mark { bars: Vec::new(), ..Mark::default() };
    let mut pictures = Pictures::default();
    let season = look == Look::Christmas;
    let painted = if season { slot::WRAP..slot::MOLD } else { 0..slot::MOLD };
    for &i in list(look).iter().filter(|i| painted.contains(i)) {
        pictures.set(i, Arc::new(super::art::one(i, look, dark, scale, &mark)));
    }
    let pose = if season { Pose::waiting(look, dark) } else { Pose::finished(look, dark) };
    let mut canvas = Canvas::new(WIDTH, HEIGHT, scale);
    Cpu::default().draw(&mut canvas, &pose, &pictures, &mark);
    let mut out = S::blank(SIDE as u32, SIDE as u32);
    let half = SIDE as f32 / 2.0;
    let left = ((x * scale - half).max(0.0) as usize).min(canvas.width.saturating_sub(SIDE));
    let top = ((y * scale - half).max(0.0) as usize).min(canvas.height.saturating_sub(SIDE));
    for (i, px) in out.pixels().iter_mut().enumerate() {
        let (u, v) = (i % SIDE, i / SIDE);
        let cover = (half - (u as f32 + 0.5 - half).hypot(v as f32 + 0.5 - half) + 0.5).clamp(0.0, 1.0);
        let at = (top + v) * canvas.width + left + u;
        let c = canvas.pixels.get(at).copied().unwrap_or_default();
        *px = c.map(|c| (c as f32 * cover) as u8);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wish(look: Look, state: State) -> Wish {
        Wish { look, dark: false, state, progress: -1.0, reduced: false, sounds: true, from: [0.0; 2] }
    }

    /// Runs until nothing moves; tells the seconds and the sounds.
    fn run(d: &mut Director, w: &Wish) -> (f32, Vec<Cue>) {
        let (mut t, mut cues) = (0.0, vec![]);
        while d.step(1.0 / 60.0, w, |c| cues.push(c)) {
            t += 1.0 / 60.0;
            assert!(t < 60.0, "{w:?} never rests");
        }
        (t, cues)
    }

    #[test]
    fn every_look_installs_and_rests() {
        for look in Look::ALL {
            let mut d = Director::new(&wish(look, State::Start));
            assert!(run(&mut d, &wish(look, State::Start)).1.is_empty());
            let (_, cues) = run(&mut d, &wish(look, State::Working));
            assert_eq!(d.shown, State::Working);
            assert!(d.pose.work < 1.0 && !cues.contains(&Cue::Success), "{look:?}");
            let (t, cues) = run(&mut d, &wish(look, State::Done));
            assert_eq!(cues, [Cue::Success], "{look:?}");
            assert_eq!((d.shown, d.pose), (State::Done, Pose::finished(look, false)), "{look:?} {t}");
        }
    }

    #[test]
    fn the_words_wait_for_the_scene() {
        let mut d = Director::new(&wish(Look::Paper, State::Start));
        d.step(0.02, &wish(Look::Paper, State::Done), |_| {});
        assert_eq!(d.shown, State::Working);
    }

    #[test]
    fn real_progress_is_followed_and_never_ends_the_story() {
        let mut d = Director::new(&wish(Look::Ink, State::Start));
        let half = Wish { progress: 0.5, ..wish(Look::Ink, State::Working) };
        run(&mut d, &half);
        assert!((d.pose.work - 0.5).abs() < 0.001);
        run(&mut d, &Wish { progress: 1.0, ..half });
        assert!(d.pose.work < 1.0);
    }

    #[test]
    fn a_failure_goes_back_and_can_be_tried_again() {
        for look in Look::ALL {
            let mut d = Director::new(&wish(look, State::Start));
            run(&mut d, &wish(look, State::Working));
            let (_, cues) = run(&mut d, &wish(look, State::Failed));
            assert_eq!((cues, d.pose.work, d.shown), (vec![Cue::Error], 0.0, State::Failed));
            run(&mut d, &wish(look, State::Working));
            run(&mut d, &wish(look, State::Done));
            assert_eq!(d.shown, State::Done);
        }
    }

    #[test]
    fn removal_empties_the_scene() {
        let mut d = Director::new(&wish(Look::Glass, State::Remove));
        assert_eq!(run(&mut d, &wish(Look::Glass, State::Remove)).0, 0.0);
        run(&mut d, &wish(Look::Glass, State::Removing));
        assert_eq!(d.shown, State::Removing);
        let (_, cues) = run(&mut d, &wish(Look::Glass, State::Removed));
        assert_eq!((d.shown, d.pose.leave, cues), (State::Removed, 1.0, vec![Cue::Close]));
    }

    #[test]
    fn a_new_look_at_the_end_is_at_rest() {
        let mut d = Director::new(&wish(Look::Christmas, State::Done));
        run(&mut d, &wish(Look::Christmas, State::Done));
        let (_, cues) = run(&mut d, &wish(Look::Ink, State::Done));
        assert!(cues.is_empty());
        assert_eq!(d.pose, Pose::finished(Look::Ink, false));
    }

    #[test]
    fn reduced_motion_jumps() {
        let w = Wish { reduced: true, ..wish(Look::Christmas, State::Done) };
        let mut d = Director::new(&Wish { state: State::Start, ..w });
        for _ in 0..4 {
            d.step(0.016, &w, |_| {});
        }
        assert_eq!((d.shown, d.pose), (State::Done, Pose::finished(Look::Christmas, false)));
    }
}
