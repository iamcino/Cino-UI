//! The setup scenes in a window of Slint. What they look like is in
//! [`draw::scene`](crate::draw::scene); [`stage`] runs them.

pub use crate::draw::scene::*;
#[cfg(feature = "gpu")]
pub mod gpu;
pub mod stage;
