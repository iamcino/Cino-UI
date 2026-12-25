//! Moving scenes for a setup window or a hero: pure pixels, no Slint types.
//!
//! A scene is a function of a pose (a few numbers), so nothing is drawn while
//! nothing changes and reduced motion can jump to the last pose.

#[cfg(feature = "draw-gpu")]
pub mod gpu;
pub(crate) mod art;
mod christmas;
pub mod cpu;
mod crystal;
pub mod director;
mod figures;
mod fold;
pub(crate) mod foot;
mod hearth;
mod ink;
pub mod lens;
pub mod mark;
mod porcelain;
mod raster;
pub mod ribbon;
mod shape;
mod sleigh;
pub mod story;
mod tet;
#[cfg(test)]
mod deck;
#[cfg(test)]
mod web;
#[cfg(test)]
mod web_parts;

/// The window a scene is made for, in logical pixels.
pub const WIDTH: f32 = 760.0;
pub const HEIGHT: f32 = 500.0;

/// The scenes: the materials and the seasons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Look {
    Porcelain,
    Glass,
    Paper,
    Ink,
    Christmas,
    Tet,
    Cinder,
}

impl Look {
    pub const ALL: [Self; 7] = [Self::Porcelain, Self::Glass, Self::Paper, Self::Ink, Self::Christmas, Self::Tet, Self::Cinder];
    /// 0..=3 as in the `Material` global, 4 Christmas, 5 Tết, 6 Cinder.
    pub fn from_index(i: i32) -> Self {
        Self::ALL[i.clamp(0, 6) as usize]
    }
}

/// Premultiplied RGBA8 picture of a window measured in logical pixels.
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    /// Physical pixels per logical pixel.
    pub scale: f32,
    pub pixels: Vec<[u8; 4]>,
}

impl Canvas {
    pub fn new(width: f32, height: f32, scale: f32) -> Self {
        let w = (width * scale).round().max(1.0) as usize;
        let h = (height * scale).round().max(1.0) as usize;
        Self {
            width: w,
            height: h,
            scale,
            pixels: vec![[0; 4]; w * h],
        }
    }

    /// Lays a softer picture of the same window over this one, stretched to fit.
    pub fn lay(&mut self, layer: &Canvas) {
        let (width, lw, lh) = (self.width, layer.width, layer.height);
        let (sx, sy) = (lw as f32 / width as f32, lh as f32 / self.height as f32);
        // Weights in 1/256: whole numbers keep the loop short.
        let place = |i: usize, step: f32, last: usize| {
            let at = ((i as f32 + 0.5) * step - 0.5).clamp(0.0, last as f32);
            let whole = (at as usize).min(last.saturating_sub(1));
            (whole, ((at - whole as f32) * 256.0) as u32)
        };
        let columns: Vec<_> = (0..width).map(|x| place(x, sx, lw - 1)).collect();
        self.bands(|band| {
            let top = band.top;
            for (j, row) in band.rows.chunks_mut(width).enumerate() {
                let (y, fy) = place(top + j, sy, lh - 1);
                let above = &layer.pixels[y * lw..];
                let below = &layer.pixels[(y + 1).min(lh - 1) * lw..];
                for (px, &(x, fx)) in row.iter_mut().zip(&columns) {
                    let x2 = (x + 1).min(lw - 1);
                    let (a, b, c, d) = (above[x], above[x2], below[x], below[x2]);
                    if a[3] | b[3] | c[3] | d[3] == 0 {
                        continue;
                    }
                    let get = |k: usize| {
                        let t = a[k] as u32 * (256 - fx) + b[k] as u32 * fx;
                        let u = c[k] as u32 * (256 - fx) + d[k] as u32 * fx;
                        (t * (256 - fy) + u * fy) >> 8
                    };
                    let keep = 65280 - get(3).min(65280);
                    for (k, v) in px.iter_mut().enumerate() {
                        let under = (*v as u32 * keep) / 255;
                        *v = ((get(k) + under + 128) >> 8).min(255) as u8;
                    }
                }
            }
        });
    }

    /// Runs `paint` over horizontal bands on up to four threads.
    pub(crate) fn bands(&mut self, paint: impl Fn(&mut raster::Band) + Sync) {
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get().clamp(1, 4));
        // More bands than threads, because a scene is rarely spread evenly.
        let rows = self.height.div_ceil(threads * 4).max(1);
        let (width, scale) = (self.width, self.scale);
        let work = std::sync::Mutex::new(self.pixels.chunks_mut(rows * width).enumerate());
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| loop {
                    let next = work.lock().unwrap().next();
                    let Some((i, band)) = next else { break };
                    paint(&mut raster::Band {
                        width,
                        scale,
                        top: i * rows,
                        rows: band,
                    });
                });
            }
        });
    }
}

pub(crate) fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub(crate) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Source-over with a premultiplied source in 0..1.
#[inline]
pub(crate) fn over(dst: &mut [u8; 4], c: [f32; 3], a: f32) {
    let keep = 1.0 - a.clamp(0.0, 1.0);
    for i in 0..3 {
        dst[i] = (c[i] * 255.0 + dst[i] as f32 * keep + 0.5) as u8;
    }
    dst[3] = (a * 255.0 + dst[3] as f32 * keep + 0.5) as u8;
}

#[cfg(test)]
mod tests {
    use super::cpu::{Cpu, Pictures};
    use super::mark::Mark;
    use super::story::Pose;
    use super::{Canvas, Look, HEIGHT, WIDTH};

    fn shot(pose: &Pose, pictures: &Pictures, scale: f32) -> Canvas {
        let mut canvas = Canvas::new(WIDTH, HEIGHT, scale);
        Cpu::default().draw(&mut canvas, pose, pictures, &Mark::default());
        canvas
    }

    /// `SCENE_SHEET=folder cargo test --release sheet -- --ignored` writes every scene.
    #[test]
    #[ignore = "writes pictures to look at"]
    fn sheet() {
        let folder = std::env::var("SCENE_SHEET").expect("SCENE_SHEET");
        let scale: f32 = std::env::var("SCENE_SCALE").map_or(1.0, |v| v.parse().unwrap());
        let only = std::env::var("SCENE_LOOK").ok();
        for look in Look::ALL {
            if only.as_ref().is_some_and(|o| *o != format!("{look:?}")) {
                continue;
            }
            for dark in [false, true] {
                let clock = std::time::Instant::now();
                let pictures = Pictures::paint(look, dark, scale, &Mark::default());
                println!("{look:?} dark {dark}: painted in {:?}", clock.elapsed());
                let wait = Pose::waiting(look, dark);
                let open = Pose { unwrap: 1.0, ..wait };
                let end = Pose::finished(look, dark);
                let poses = [
                    wait,
                    Pose { unwrap: 0.6, ..wait },
                    Pose { work: 0.35, ..open },
                    Pose { work: 0.7, ..open },
                    Pose { done: 0.95, ..end },
                    Pose { done: 2.4, ..end },
                    end,
                    Pose { leave: 0.5, ..end },
                ];
                let mut cpu = Cpu::default();
                for (i, pose) in poses.iter().enumerate() {
                    let mut canvas = Canvas::new(WIDTH, HEIGHT, scale);
                    let mut times: Vec<_> = (0..5)
                        .map(|_| {
                            let clock = std::time::Instant::now();
                            cpu.draw(&mut canvas, pose, &pictures, &Mark::default());
                            clock.elapsed()
                        })
                        .collect();
                    times.sort();
                    println!("  {i}: {:?}", times[2]);
                    let bytes: Vec<u8> = canvas.pixels.iter().flatten().copied().collect();
                    let name = format!("{folder}/{look:?}-{}-{i}.rgba", dark as u8);
                    std::fs::write(name, bytes).unwrap();
                }
            }
        }
    }

    #[test]
    fn every_scene_fills_its_window_and_ends_still() {
        let mark = Mark::default();
        for look in Look::ALL {
            let pictures = Pictures::paint(look, false, 0.5, &mark);
            let end = Pose::finished(look, false);
            let a = shot(&end, &pictures, 0.5);
            assert!(a.pixels.iter().all(|p| p[3] > 250), "{look:?} has holes");
            let b = shot(&Pose { done: end.done - 0.01, ..end }, &pictures, 0.5);
            let moved = a.pixels.iter().zip(&b.pixels).filter(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) > 3)).count();
            assert!(moved < 20, "{look:?} still moves: {moved}");
            let c = shot(&Pose::waiting(look, false), &pictures, 0.5);
            assert!(a.pixels.iter().zip(&c.pixels).filter(|(a, b)| a != b).count() > 5000, "{look:?}");
        }
    }

    #[test]
    fn odd_poses_do_not_panic() {
        let mark = Mark { bars: vec![], flow: vec![], ..Mark::default() };
        for look in Look::ALL {
            let pictures = Pictures::default();
            for v in [-1.0, 0.0, 0.5, 2.0, 99.0] {
                let pose = Pose { look, dark: true, open: v, work: v, done: v, leave: v, unwrap: v };
                let mut canvas = Canvas::new(40.0, 30.0, 1.25);
                Cpu::default().draw(&mut canvas, &pose, &pictures, &mark);
            }
        }
    }
}
