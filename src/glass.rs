//! Optical Liquid Glass lens renderer (SDF refraction + chromatic dispersion).
//!
//! Slint's built-in `backdrop-blur` performs a Gaussian blur only; true
//! Apple-style Liquid Glass also bends background pixels along the curved
//! bezel (lensing), separates R/G/B slightly at the rim (chromatic dispersion),
//! boosts colour saturation (vibrancy), and adds a 135-degree Fresnel specular
//! rim. This module renders those optical layers directly into a
//! `slint::Image` (`SharedPixelBuffer<Rgba8Pixel>`) with zero extra
//! dependencies, so it works across Skia, FemtoVG, and Software renderers.

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

/// Geometry and optical parameters of a single Liquid Glass lens.
#[derive(Clone, Copy, Debug)]
pub struct LensSpec {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    /// Width of the curved refracting bezel in pixels.
    pub bezel: f32,
    /// Maximum UV displacement in pixels along the bezel normal.
    pub refraction: f32,
    /// Chromatic dispersion split (fraction of `refraction`) between R and B.
    pub dispersion: f32,
    /// Saturation multiplier inside the glass (`1.0` = unchanged, `1.35` = vibrant).
    pub vibrancy: f32,
    pub dark: bool,
}

/// An RGBA8 background buffer that optical Liquid Glass lenses sample from.
pub struct Backdrop {
    pub width: u32,
    pub height: u32,
    /// Premultiplied-free linear-ish sRGB RGBA8 pixels (`width * height * 4`).
    pub pixels: Vec<u8>,
}

impl Backdrop {
    /// Generate a rich, multi-tone botanical/floral-inspired procedural
    /// backdrop so refraction, lensing, and chromatic dispersion are clearly
    /// visible behind Liquid Glass lenses.
    pub fn botanical(width: u32, height: u32) -> Self {
        let w = width.max(1) as usize;
        let h = height.max(1) as usize;
        let mut pixels = vec![0u8; w * h * 4];

        // Crisp, high-contrast botanical foliage palette (deep pine shadow base,
        // vivid amber, terracotta coral, sage mist, warm cream, golden ochre).
        let palette: [[f32; 3]; 7] = [
            [246.0, 178.0, 96.0],  // vivid amber
            [226.0, 92.0, 62.0],   // coral terracotta
            [138.0, 178.0, 168.0], // sage teal
            [250.0, 224.0, 184.0], // warm cream
            [240.0, 146.0, 48.0],  // golden ochre
            [30.0, 62.0, 58.0],    // deep pine crevice
            [218.0, 122.0, 108.0], // dusty rose
        ];

        // Fill with deep pine shadow so gaps between floral clusters create
        // sharp high-contrast edges that visibly bend through the glass bezel.
        for px in pixels.chunks_exact_mut(4) {
            px[0] = 24;
            px[1] = 44;
            px[2] = 44;
            px[3] = 255;
        }

        // Deterministic LCG for repeatable crisp floral clusters without `rand`.
        let mut seed: u64 = 0x51A7_C140_99E1_1337;
        let mut next_f32 = || -> f32 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((seed >> 33) as f32) / (u32::MAX as f32 * 0.5)
        };

        let mut paint_petal = |cx: f32, cy: f32, rad: f32, col: [f32; 3], lobes: f32, phase: f32| {
            let min_x = ((cx - rad - 2.0).floor().max(0.0)) as usize;
            let max_x = ((cx + rad + 2.0).ceil().min(w as f32)) as usize;
            let min_y = ((cy - rad - 2.0).floor().max(0.0)) as usize;
            let max_y = ((cy + rad + 2.0).ceil().min(h as f32)) as usize;
            for py in min_y..max_y {
                let dy = py as f32 + 0.5 - cy;
                for px in min_x..max_x {
                    let dx = px as f32 + 0.5 - cx;
                    let ang = dy.atan2(dx);
                    let r_eff = rad * (0.78 + 0.22 * (ang * lobes + phase).sin());
                    let dist = (dx * dx + dy * dy).sqrt();
                    let edge = (r_eff - dist).clamp(0.0, 1.5) / 1.5;
                    if edge <= 0.0 {
                        continue;
                    }
                    // Subtle directional petal shading for crisp micro-contrast.
                    let shade = 0.84 + 0.24 * ((dx * -0.5 + dy * -0.8) / rad.max(1.0)).clamp(-0.6, 0.7);
                    let idx = (py * w + px) * 4;
                    let inv = 1.0 - edge;
                    pixels[idx] = (pixels[idx] as f32 * inv + (col[0] * shade).min(255.0) * edge) as u8;
                    pixels[idx + 1] = (pixels[idx + 1] as f32 * inv + (col[1] * shade).min(255.0) * edge) as u8;
                    pixels[idx + 2] = (pixels[idx + 2] as f32 * inv + (col[2] * shade).min(255.0) * edge) as u8;
                }
            }
        };

        // Stratified grid + jitter so floral clusters distribute evenly across
        // left, center, and right behind all 6 optical lenses.
        let cols = 9usize;
        let rows = 4usize;
        let cell_w = width as f32 / cols as f32;
        let cell_h = height as f32 / rows as f32;
        let mut idx_pal = 0usize;
        for gy in 0..rows {
            for gx in 0..cols {
                for _layer in 0..2 {
                    let cx = (gx as f32 + 0.15 + next_f32() * 0.7) * cell_w;
                    let cy = (gy as f32 + 0.15 + next_f32() * 0.7) * cell_h;
                    let col = palette[idx_pal % palette.len()];
                    idx_pal += 1;
                    let cluster_r = 16.0 + next_f32() * 20.0;
                    let florets = 5 + (idx_pal % 4);
                    for _ in 0..florets {
                        let ox = (next_f32() - 0.5) * cluster_r * 1.45;
                        let oy = (next_f32() - 0.5) * cluster_r * 1.45;
                        let r = 5.5 + next_f32() * 9.0;
                        let jitter = (next_f32() - 0.5) * 26.0;
                        let c = [
                            (col[0] + jitter).clamp(0.0, 255.0),
                            (col[1] + jitter * 0.8).clamp(0.0, 255.0),
                            (col[2] + jitter * 0.6).clamp(0.0, 255.0),
                        ];
                        paint_petal(cx + ox, cy + oy, r, c, 5.0 + (idx_pal % 3) as f32, next_f32() * 6.28);
                    }
                }
            }
        }

        Self { width, height, pixels }
    }

    #[inline]
    fn sample_bilinear(&self, x: f32, y: f32) -> [f32; 3] {
        let max_x = (self.width - 1) as f32;
        let max_y = (self.height - 1) as f32;
        let x = x.clamp(0.0, max_x);
        let y = y.clamp(0.0, max_y);
        let x0 = x.floor() as u32;
        let y0 = y.floor() as u32;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let tx = x - x0 as f32;
        let ty = y - y0 as f32;

        let fetch = |px: u32, py: u32| -> [f32; 3] {
            let i = ((py * self.width + px) * 4) as usize;
            [
                self.pixels[i] as f32,
                self.pixels[i + 1] as f32,
                self.pixels[i + 2] as f32,
            ]
        };
        let c00 = fetch(x0, y0);
        let c10 = fetch(x1, y0);
        let c01 = fetch(x0, y1);
        let c11 = fetch(x1, y1);

        let mut out = [0.0f32; 3];
        for c in 0..3 {
            let top = c00[c] + (c10[c] - c00[c]) * tx;
            let bot = c01[c] + (c11[c] - c01[c]) * tx;
            out[c] = top + (bot - top) * ty;
        }
        out
    }

    /// Light 5-tap micro-blur sample so the liquid interior feels subtly soft
    /// while preserving crisp refracted colour pockets (never milky acrylic).
    #[inline]
    fn sample_liquid(&self, x: f32, y: f32, spread: f32) -> [f32; 3] {
        let c = self.sample_bilinear(x, y);
        if spread <= 0.1 {
            return c;
        }
        let l = self.sample_bilinear(x - spread, y);
        let r = self.sample_bilinear(x + spread, y);
        let t = self.sample_bilinear(x, y - spread);
        let b = self.sample_bilinear(x, y + spread);
        [
            c[0] * 0.36 + (l[0] + r[0] + t[0] + b[0]) * 0.16,
            c[1] * 0.36 + (l[1] + r[1] + t[1] + b[1]) * 0.16,
            c[2] * 0.36 + (l[2] + r[2] + t[2] + b[2]) * 0.16,
        ]
    }

    /// Composite one optical Liquid Glass lens directly onto `dst`.
    pub fn composite_lens(&self, dst: &mut [u8], spec: LensSpec) {
        let half_w = spec.width * 0.5;
        let half_h = spec.height * 0.5;
        let cx = spec.x + half_w;
        let cy = spec.y + half_h;
        let r = spec.radius.min(half_w).min(half_h);
        let bx = (half_w - r).max(0.0);
        let by = (half_h - r).max(0.0);

        let pad = 18.0;
        let min_x = ((spec.x - pad).floor().max(0.0)) as u32;
        let min_y = ((spec.y - pad).floor().max(0.0)) as u32;
        let max_x = ((spec.x + spec.width + pad).ceil().min(self.width as f32)) as u32;
        let max_y = ((spec.y + spec.height + pad).ceil().min(self.height as f32)) as u32;

        // 135-degree directional light vector (top-left -> bottom-right).
        let lx = -0.7071f32;
        let ly = -0.7071f32;

        for py in min_y..max_y {
            let fy = py as f32 + 0.5;
            for px in min_x..max_x {
                let fx = px as f32 + 0.5;
                let dx = fx - cx;
                let dy = fy - cy;
                let (dist, nx, ny) = rounded_box_sdf_and_normal(dx, dy, bx, by, r);

                let idx = ((py * self.width + px) * 4) as usize;

                // Soft exterior contact shadow.
                if dist > 0.0 {
                    let sdist = rounded_box_sdf_and_normal(dx, dy - 4.0, bx, by, r).0;
                    if sdist > 0.0 && sdist < 16.0 {
                        let a = (1.0 - sdist / 16.0).powi(2) * if spec.dark { 0.38 } else { 0.22 };
                        let inv = 1.0 - a;
                        dst[idx] = (dst[idx] as f32 * inv) as u8;
                        dst[idx + 1] = (dst[idx + 1] as f32 * inv) as u8;
                        dst[idx + 2] = (dst[idx + 2] as f32 * inv) as u8;
                    }
                    continue;
                }

                // Anti-aliased coverage at the outer 1.5px edge.
                let cov = (-dist).clamp(0.0, 1.5) / 1.5;
                let depth_from_edge = (-dist).max(0.0);

                // Curved lens bezel profile: strongest bending near the rim,
                // tapering smoothly to flat glass in the interior.
                let t = (1.0 - depth_from_edge / spec.bezel.max(1.0)).clamp(0.0, 1.0);
                let bend = t * t * (3.0 - 2.0 * t); // smoothstep
                let disp = bend * spec.refraction;
                let spread = 1.2 + (1.0 - t) * 1.4;

                // Chromatic dispersion: R refracts slightly more, B slightly less.
                let disp_r = disp * (1.0 + spec.dispersion);
                let disp_g = disp;
                let disp_b = disp * (1.0 - spec.dispersion);

                let col_r = self.sample_liquid(fx - nx * disp_r, fy - ny * disp_r, spread)[0];
                let col_g = self.sample_liquid(fx - nx * disp_g, fy - ny * disp_g, spread)[1];
                let col_b = self.sample_liquid(fx - nx * disp_b, fy - ny * disp_b, spread)[2];

                // Vibrancy (saturation boost so colours glow inside the glass).
                let luma = 0.299 * col_r + 0.587 * col_g + 0.114 * col_b;
                let mut r_out = luma + (col_r - luma) * spec.vibrancy;
                let mut g_out = luma + (col_g - luma) * spec.vibrancy;
                let mut b_out = luma + (col_b - luma) * spec.vibrancy;

                // Subtle glass body tint (very low opacity so it stays liquid-clear).
                let tint = if spec.dark { 0.16 } else { 0.20 };
                let tint_col = if spec.dark { 22.0 } else { 255.0 };
                r_out = r_out * (1.0 - tint) + tint_col * tint;
                g_out = g_out * (1.0 - tint) + tint_col * tint;
                b_out = b_out * (1.0 - tint) + tint_col * tint;

                // 135-degree double-ended Fresnel specular rim (bright at top-left
                // and opposite bottom-right caustic edge, crisp 2.2px rim).
                let ndotl = nx * lx + ny * ly;
                let rim_band = (1.0 - depth_from_edge / 2.6).clamp(0.0, 1.0);
                let inner_glow = (1.0 - depth_from_edge / (spec.bezel * 0.75)).clamp(0.0, 1.0).powi(2);

                let top_left = ndotl.max(0.0).powf(1.3);
                let bot_right = (-ndotl).max(0.0).powf(1.8) * 0.65;
                let rim_spec = rim_band * (0.28 + 0.85 * top_left + 0.62 * bot_right);
                let sheen = inner_glow * (0.14 * top_left + 0.08 * bot_right);
                let spec_add = (rim_spec + sheen) * if spec.dark { 215.0 } else { 245.0 };

                // Subtle dark meniscus line just inside the specular edge for depth.
                let meniscus = ((depth_from_edge - 2.2) / 3.0).abs();
                let meniscus_dark = (1.0 - meniscus.clamp(0.0, 1.0)) * 0.08;

                r_out = (r_out * (1.0 - meniscus_dark) + spec_add).clamp(0.0, 255.0);
                g_out = (g_out * (1.0 - meniscus_dark) + spec_add).clamp(0.0, 255.0);
                b_out = (b_out * (1.0 - meniscus_dark) + spec_add).clamp(0.0, 255.0);

                dst[idx] = (dst[idx] as f32 * (1.0 - cov) + r_out * cov) as u8;
                dst[idx + 1] = (dst[idx + 1] as f32 * (1.0 - cov) + g_out * cov) as u8;
                dst[idx + 2] = (dst[idx + 2] as f32 * (1.0 - cov) + b_out * cov) as u8;
                dst[idx + 3] = 255;
            }
        }
    }
}

/// Signed distance to a rounded box centered at `(0, 0)` with half-extents
/// `(bx + r, by + r)` and corner radius `r`, plus outward unit normal `(nx, ny)`.
#[inline]
fn rounded_box_sdf_and_normal(dx: f32, dy: f32, bx: f32, by: f32, r: f32) -> (f32, f32, f32) {
    let qx = dx.abs() - bx;
    let qy = dy.abs() - by;
    let sx = if dx >= 0.0 { 1.0 } else { -1.0 };
    let sy = if dy >= 0.0 { 1.0 } else { -1.0 };

    if qx > 0.0 && qy > 0.0 {
        let len = (qx * qx + qy * qy).sqrt().max(1e-5);
        (len - r, (qx / len) * sx, (qy / len) * sy)
    } else if qx > qy {
        (qx - r, sx, 0.0)
    } else {
        (qy - r, 0.0, sy)
    }
}

/// Render a ready-to-display optical Liquid Glass showcase scene (circular
/// glass orbs, vertical glass sliders, and a Focus capsule bending a rich
/// botanical backdrop with real SDF lensing and chromatic dispersion).
pub fn render_showcase_scene(width: u32, height: u32, dark: bool) -> Image {
    let w = width.max(64);
    let h = height.max(64);
    let backdrop = Backdrop::botanical(w, h);
    let mut dst = backdrop.pixels.clone();

    let wf = w as f32;
    let hf = h as f32;
    let unit = (wf / 6.8).min(hf / 2.6);
    let gap = unit * 0.22;
    let total_w = unit * 5.0 + gap * 4.0;
    let start_x = (wf - total_w) * 0.5;
    let top_y = (hf - (unit * 2.0 + gap)) * 0.5;

    let make = |x: f32, y: f32, lw: f32, lh: f32, rad: f32| LensSpec {
        x,
        y,
        width: lw,
        height: lh,
        radius: rad,
        bezel: (unit * 0.24).clamp(12.0, 22.0),
        refraction: (unit * 0.19).clamp(10.0, 18.0),
        dispersion: 0.16,
        vibrancy: 1.38,
        dark,
    };

    let lenses = [
        // Top-left two circular orbs
        make(start_x, top_y, unit, unit, unit * 0.5),
        make(start_x + unit + gap, top_y, unit, unit, unit * 0.5),
        // Bottom-left Focus capsule
        make(start_x, top_y + unit + gap, unit * 2.0 + gap, unit, unit * 0.5),
        // Center two tall vertical glass sliders
        make(start_x + (unit + gap) * 2.0, top_y, unit, unit * 2.0 + gap, unit * 0.5),
        make(start_x + (unit + gap) * 3.0, top_y, unit, unit * 2.0 + gap, unit * 0.5),
        // Right two circular orbs
        make(start_x + (unit + gap) * 4.0, top_y, unit, unit, unit * 0.5),
        make(start_x + (unit + gap) * 4.0, top_y + unit + gap, unit, unit, unit * 0.5),
    ];

    for lens in lenses {
        backdrop.composite_lens(&mut dst, lens);
    }

    let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&dst, w, h);
    Image::from_rgba8(buf)
}
