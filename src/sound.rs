//! The sounds of the materials for Slint, made by [`draw::sound`](crate::draw::sound).

pub use crate::draw::sound::*;
use crate::draw::material::Kind;

#[doc(hidden)]
pub fn slint_play(kind: i32, cue: i32) {
    if let Some(c) = Cue::from_index(cue) {
        play(Kind::from_index(kind), c);
    }
}
