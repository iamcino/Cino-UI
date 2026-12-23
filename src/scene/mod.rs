//! Moving scenes for a setup window or a hero: pure pixels, no Slint types.
//!
//! A scene is a function of a pose (a few numbers), so nothing is drawn while
//! nothing changes and reduced motion can jump to the last pose.

#[cfg(feature = "gl")]
pub mod gpu;
pub mod lens;
pub mod ribbon;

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
        self.bands(|top, rows| {
            for (j, row) in rows.chunks_mut(width).enumerate() {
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

    /// Runs `paint(first_row, rows)` over horizontal bands, one per thread.
    pub fn bands(&mut self, paint: impl Fn(usize, &mut [[u8; 4]]) + Sync) {
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get().clamp(1, 4));
        // More bands than threads, because a scene is rarely spread evenly.
        let rows = self.height.div_ceil(threads * 4).max(1);
        let width = self.width;
        let work = std::sync::Mutex::new(self.pixels.chunks_mut(rows * width).enumerate());
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| loop {
                    let next = work.lock().unwrap().next();
                    let Some((i, band)) = next else { break };
                    paint(i * rows, band);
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
