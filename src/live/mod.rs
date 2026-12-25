//! Charts and the drop of glass in a window of Slint: takes what the window shows to
//! [`draw::live`](crate::draw::live) and its pictures back, frame by frame.

#[cfg(feature = "gpu")]
mod board;
#[cfg(feature = "gpu")]
pub use board::Board;
pub use crate::draw::live::{key, Frame, Kind, Place, Tile, What, MARGIN};

/// Tells the window what changed.
pub enum Tell {
    /// The card draws the charts: show its pictures, not the flat shapes.
    Lit(bool),
    /// There are new pictures: ask for them again.
    Turn(i32),
}
pub type Window = Box<dyn Fn(&mut dyn FnMut(&slint::Window))>;

/// Without the feature `gpu` every chart stays flat.
#[cfg(not(feature = "gpu"))]
pub struct Board;
#[cfg(not(feature = "gpu"))]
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
