//! The scenes of [`draw::scene::gpu`](crate::draw::scene::gpu) on the card of a window.

use super::cpu::Pictures;
use super::mark::Mark;
use super::story::Pose;
use crate::draw::scene::gpu as draw;
pub use draw::Reveal;

/// Draws into a texture of its own, which Slint shows as an image.
pub struct Gpu(draw::Gpu);

impl Gpu {
    /// Call it with what a rendering notifier is given. `None` when the renderer has no
    /// card we can draw with. It can draw once [`Gpu::ready`] says so.
    pub fn new(api: &slint::GraphicsAPI) -> Option<Self> {
        crate::gpu::card(api).map(|card| Self(draw::Gpu::on(card)))
    }

    /// Whether it can draw: `None` until that is known.
    pub fn ready(&self) -> Option<bool> {
        self.0.ready()
    }

    /// Keeps what is shown now, for the next change of theme.
    pub fn keep(&mut self) {
        self.0.keep();
    }

    /// Draws one picture of `size` physical pixels.
    pub fn draw(&mut self, size: [u32; 2], pose: &Pose, pictures: &Pictures, mark: &Mark, reveal: Option<Reveal>) -> Option<slint::Image> {
        self.0.draw(size, pose, pictures, mark, reveal).map(|t| crate::gpu::image(&t))
    }

    /// Frees the pictures; the next draw sends what it needs again.
    pub fn forget(&mut self) {
        self.0.forget();
    }
}
