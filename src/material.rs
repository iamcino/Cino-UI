//! The materials for Slint: hands the pictures of [`draw::material`](crate::draw::material)
//! to a window and keeps those of surfaces at rest.
//!
//! `.slint` side: `Material` and the parts in `ui/material.slint`. Rust side: one call,
//! [`bind_materials!`](crate::bind_materials), after the window is made.

use crate::draw::{material as draw, Sheet};
pub use draw::{Kind, Part, Surface, PAD};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::cell::RefCell;
use std::collections::HashMap;

impl Sheet for SharedPixelBuffer<Rgba8Pixel> {
    fn blank(width: u32, height: u32) -> Self {
        Self::new(width, height)
    }
    fn pixels(&mut self) -> &mut [[u8; 4]] {
        self.make_mut_bytes().as_chunks_mut().0
    }
}

/// Draws one surface at `scale` device pixels per logical pixel, with [`PAD`] around it.
pub fn surface(q: &Surface, scale: f32) -> SharedPixelBuffer<Rgba8Pixel> {
    draw::surface(q, scale)
}
/// The ground of a window: unglazed clay, paper, or the face of an ink stick. For
/// glass this is a plain pale sheet, for windows without a see-through backdrop.
pub fn ground(kind: Kind, width: f32, height: f32, dark: bool, scale: f32) -> SharedPixelBuffer<Rgba8Pixel> {
    draw::ground(kind, width, height, dark, scale)
}
/// The line between two rows, 4 logical pixels tall.
pub fn rule(kind: Kind, width: f32, dark: bool, seed: u32, scale: f32) -> SharedPixelBuffer<Rgba8Pixel> {
    draw::rule(kind, width, dark, seed, scale)
}

/// Pictures already drawn. The oldest go when they take more than [`KEEP`] bytes.
#[derive(Default)]
struct Kept {
    map: HashMap<[i32; 14], (Image, usize, u64)>,
    bytes: usize,
    tick: u64,
}
/// Most memory the kept pictures may take, in bytes.
pub const KEEP: usize = 24 << 20;
thread_local! { static KEPT: RefCell<Kept> = RefCell::default(); }
fn kept(key: [i32; 14], draw: impl FnOnce() -> SharedPixelBuffer<Rgba8Pixel>) -> Image {
    KEPT.with(|k| {
        let k = &mut *k.borrow_mut();
        k.tick += 1;
        let now = k.tick;
        if let Some(v) = k.map.get_mut(&key) {
            v.2 = now;
            return v.0.clone();
        }
        let b = draw();
        let n = b.as_bytes().len();
        let img = Image::from_rgba8(b);
        k.map.insert(key, (img.clone(), n, now));
        k.bytes += n;
        while k.bytes > KEEP && k.map.len() > 1 {
            let Some(old) = k.map.iter().min_by_key(|(_, v)| v.2).map(|(k, _)| *k) else {
                break;
            };
            if let Some(v) = k.map.remove(&old) {
                k.bytes -= v.1;
            }
        }
        img
    })
}
/// Forgets every kept picture, for example after a window with materials closes.
pub fn forget() {
    KEPT.with(|k| *k.borrow_mut() = Kept::default());
}
fn cents(v: f32) -> i32 {
    (v * 100.).round() as i32
}
/// What `Material.surface` in Slint asks for. Steps of a change are drawn but not kept.
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn slint_surface(
    kind: i32,
    part: i32,
    width: f32,
    height: f32,
    radius: f32,
    dark: bool,
    accent: slint::Color,
    on: f32,
    press: f32,
    glow: f32,
    touch_x: f32,
    touch_y: f32,
    seed: i32,
    scale: f32,
) -> Image {
    if width <= 0. || height <= 0. || width > 4000. || height > 4000. {
        return Image::default();
    }
    let rest = |v: f32| {
        if v <= 0.004 {
            0.
        } else if v >= 0.996 {
            1.
        } else {
            v
        }
    };
    let (on, press, glow) = (rest(on), rest(press), rest(glow));
    let still = [on, press].iter().all(|v| v.fract() == 0.) && glow == 0.;
    let q = Surface {
        kind: Kind::from_index(kind),
        part: Part::from_index(part),
        width,
        height,
        radius,
        dark,
        accent: [accent.red(), accent.green(), accent.blue()],
        on,
        press,
        glow,
        touch: if still {
            (width / 2., height / 2.)
        } else {
            (touch_x, touch_y)
        },
        seed: seed.unsigned_abs(),
    };
    if !still {
        return Image::from_rgba8(surface(&q, scale));
    }
    let rgb = i32::from_be_bytes([0, q.accent[0], q.accent[1], q.accent[2]]);
    kept(
        [
            0,
            kind,
            part,
            cents(width),
            cents(height),
            cents(radius),
            dark as i32,
            rgb,
            cents(on),
            cents(press),
            0,
            0,
            seed,
            cents(scale),
        ],
        || surface(&q, scale),
    )
}
#[doc(hidden)]
pub fn slint_ground(kind: i32, width: f32, height: f32, dark: bool, scale: f32) -> Image {
    if width <= 0. || height <= 0. || width > 4000. || height > 4000. {
        return Image::default();
    }
    kept(
        [
            1,
            kind,
            cents(width),
            cents(height),
            dark as i32,
            cents(scale),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        || ground(Kind::from_index(kind), width, height, dark, scale),
    )
}
#[doc(hidden)]
pub fn slint_rule(kind: i32, width: f32, dark: bool, seed: i32, scale: f32) -> Image {
    if width <= 0. || width > 4000. {
        return Image::default();
    }
    kept(
        [
            2,
            kind,
            cents(width),
            dark as i32,
            seed,
            cents(scale),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        || {
            rule(
                Kind::from_index(kind),
                width,
                dark,
                seed.unsigned_abs(),
                scale,
            )
        },
    )
}

/// Connects the `Material` global of a window to the painter (and, with the
/// `sound` feature, to the sounds). Call it once, right after the window is made.
/// The app's main `.slint` must re-export the global: `export { Material } from "@cino-ui";`
///
/// `cino_ui::bind_materials!(ui.global::<Material>())`
#[macro_export]
macro_rules! bind_materials {
    ($m:expr) => {{
        let m = $m;
        m.on_surface(|k, p, w, h, r, d, a, on, press, glow, x, y, seed, s| {
            $crate::material::slint_surface(k, p, w, h, r, d, a, on, press, glow, x, y, seed, s)
        });
        m.on_ground(|k, w, h, d, s| $crate::material::slint_ground(k, w, h, d, s));
        m.on_rule(|k, w, d, seed, s| $crate::material::slint_rule(k, w, d, seed, s));
        m.on_sound(|k, c| $crate::sound::slint_play(k, c));
        m.set_bound(true);
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How long one picture of each material takes, at 200 percent:
    /// `cargo test --release --lib paint_time -- --ignored --nocapture`.
    #[test]
    #[ignore = "measures, checks nothing"]
    fn paint_time() {
        let c = slint::Color::from_rgb_u8(0, 90, 200);
        for kind in 0..7 {
            let ms = [(0, 120., 36.), (1, 360., 100.), (1, 1000., 340.), (2, 400., 60.), (3, 400., 500.)].map(|(part, w, h)| {
                let mut best = f32::MAX;
                for _ in 0..5 {
                    forget();
                    let start = std::time::Instant::now();
                    slint_surface(kind, part, w, h, 12., true, c, 0., 0., 0., 0., 0., 1, 2.);
                    best = best.min(start.elapsed().as_secs_f32() * 1000.);
                }
                best
            });
            println!("material {kind}: key {:.2} ms, tile {:.2} ms, large card {:.2} ms, well {:.2} ms, frame {:.2} ms", ms[0], ms[1], ms[2], ms[3], ms[4]);
        }
        // The first frame of a settings page at 150 percent.
        for kind in 0..7 {
            let mut best = [f32::MAX; 3];
            for _ in 0..5 {
                forget();
                let ms = |work: &dyn Fn(i32), n: i32| {
                    let start = std::time::Instant::now();
                    (0..n).for_each(work);
                    start.elapsed().as_secs_f32() * 1000.
                };
                let now = [
                    ms(&|i| drop(slint_surface(kind, 1, 400., 150. + 10. * i as f32, 14., false, c, 0., 0., 0., 0., 0., i, 1.5)), 4),
                    ms(&|i| drop(slint_rule(kind, 370., false, i, 1.5)), 12),
                    ms(&|i| drop(slint_surface(kind, i % 2 * 2, 44. + i as f32, 24., 12., false, c, 0., 0., 0., 0., 0., i, 1.5)), 12),
                ];
                best = std::array::from_fn(|i| best[i].min(now[i]));
            }
            println!("page {kind}: 4 cards {:.1} ms, 12 rules {:.1} ms, 12 small parts {:.1} ms", best[0], best[1], best[2]);
        }
    }
    #[test]
    fn a_still_surface_is_kept_and_the_store_is_bounded() {
        forget();
        let c = slint::Color::from_rgb_u8(1, 2, 3);
        for w in 0..80 {
            slint_surface(
                0,
                1,
                200. + w as f32,
                200.,
                18.,
                false,
                c,
                0.,
                0.,
                0.,
                0.,
                0.,
                1,
                2.,
            );
        }
        KEPT.with(|k| {
            let k = k.borrow();
            assert!(k.bytes <= KEEP && k.map.len() > 4);
        });
        forget();
    }
    #[test]
    fn odd_sizes_do_not_panic() {
        let c = slint::Color::from_rgb_u8(1, 2, 3);
        for (w, h) in [(0., 10.), (-4., 5.), (1., 1.), (9000., 5.), (f32::NAN, 5.)] {
            slint_surface(3, 0, w, h, 8., true, c, 0.5, 0.5, 0.5, 0., 0., -4, 1.3);
        }
    }
}
