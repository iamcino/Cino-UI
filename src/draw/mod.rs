//! The drawing core: materials, scenes, charts, the drop of glass, sounds. It takes
//! numbers and gives pixels, or textures on the graphics card, and knows no UI toolkit;
//! CI builds it without Slint. The rest of the crate is the layer for Slint on top of it.
//!
//! Features: `draw` for what the CPU draws, `draw-gpu` for the graphics card too.
//! `materials` and `gpu` add the layer for Slint to them.
//!
//! An app with Slint has no need of this module: it uses the parts in `ui/` and the
//! `bind_*!` macros. It is for another toolkit, and may still change between versions.

pub mod chart;
#[cfg(feature = "draw")]
mod cinder;
#[cfg(feature = "draw-gpu")]
pub mod gpu;
#[cfg(feature = "draw")]
mod lacquer;
pub mod live;
#[cfg(feature = "draw")]
pub mod material;
#[cfg(feature = "draw")]
pub mod scene;
#[cfg(feature = "draw")]
pub mod season;
#[cfg(feature = "draw")]
pub mod sound;
#[cfg(feature = "draw-gpu")]
pub mod window;
#[cfg(feature = "draw")]
mod wool;

/// Where a picture is drawn: rows of RGBA from the top, without padding. A toolkit whose
/// own pictures can do this gets them filled without a copy.
pub trait Sheet {
    fn blank(width: u32, height: u32) -> Self;
    /// All `width * height` pixels.
    fn pixels(&mut self) -> &mut [[u8; 4]];
}

/// A picture in plain memory. Colours are not multiplied by their cover.
#[derive(Clone, Debug, PartialEq)]
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub data: Vec<[u8; 4]>,
}

impl Sheet for Pixels {
    fn blank(width: u32, height: u32) -> Self {
        Self { width, height, data: vec![[0; 4]; width as usize * height as usize] }
    }
    fn pixels(&mut self) -> &mut [[u8; 4]] {
        &mut self.data
    }
}
