//! Physically-based optical Liquid Glass lens renderer.
//!
//! Behind the opt-in `glass-optics` feature.
//!
//! Slint's built-in `backdrop-blur` performs a Gaussian blur only; true
//! Apple-style Liquid Glass also bends background pixels via Snell's law along
//! a convex squircle bevel, splits wavelengths across the visible spectrum
//! (chromatic dispersion), merges nearby shapes seamlessly (`smin`), refracts
//! contact shadows into the rim, and layers Schlick Fresnel reflection with
//! content-tinted glare. This module renders those optical layers directly
//! into a `slint::Image` (`SharedPixelBuffer<Rgba8Pixel>`) with zero extra
//! dependencies, so it works across Skia, FemtoVG, and Software renderers.

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

/// Apple iOS/macOS 26 Liquid Glass material presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GlassMaterial {
    /// Stronger blur, subtle milky/dark veil, visible inner ring (best for text).
    Regular,
    /// Moderate blur, minimal veil, crisp specular edge (best over media/desktop).
    Clear,
    /// Minimal blur, no veil, strong dome lensing & vivid spectral dispersion.
    Crystal,
}

impl GlassMaterial {
    /// Convert a `Theme.glass-style` index (`0 = Regular`, `1 = Clear`, `2 = Crystal`).
    pub fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::Clear,
            2 => Self::Crystal,
            _ => Self::Regular,
        }
    }
}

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
    /// Optical thickness of the glass dome in pixels (scales Snell's law offset).
    pub refraction: f32,
    /// Spectral dispersion spread across IOR (`0.06` subtle .. `0.28` vivid).
    pub dispersion: f32,
    /// Saturation multiplier inside the glass (`1.0` = unchanged, `1.35` = vibrant).
    pub vibrancy: f32,
    pub dark: bool,
    /// Material preset controlling blur, veil, IOR, Fresnel, and inner ring.
    pub material: GlassMaterial,
}

/// An RGBA8 background buffer that optical Liquid Glass lenses sample from.
pub struct Backdrop {
    pub width: u32,
    pub height: u32,
    /// Premultiplied-free sRGB RGBA8 pixels (`width * height * 4`).
    pub pixels: Vec<u8>,
}

/// 9-wavelength spectral RGB weights normalized so each channel sums to 1.0.
/// Neutral whites and greys stay strictly neutral with zero colour cast.
const SPECTRAL_WEIGHTS: [[f32; 3]; 9] = [
    [0.240, 0.000, 0.000], // 0: deep red
    [0.280, 0.025, 0.000], // 1: red-orange
    [0.240, 0.115, 0.000], // 2: orange-amber
    [0.150, 0.220, 0.000], // 3: yellow-green
    [0.070, 0.280, 0.030], // 4: green
    [0.020, 0.220, 0.130], // 5: cyan-green
    [0.000, 0.110, 0.270], // 6: cyan-blue
    [0.000, 0.030, 0.310], // 7: blue
    [0.000, 0.000, 0.260], // 8: indigo-violet
];

impl Backdrop {
    /// Generate a rich, multi-tone botanical/floral-inspired procedural
    /// backdrop so refraction, lensing, and spectral dispersion are clearly
    /// visible behind Liquid Glass lenses.
    pub fn botanical(width: u32, height: u32) -> Self {
        let w = width.max(1) as usize;
        let h = height.max(1) as usize;
        let mut pixels = vec![0u8; w * h * 4];

        let palette: [[f32; 3]; 7] = [
            [246.0, 178.0, 96.0],  // vivid amber
            [226.0, 92.0, 62.0],   // coral terracotta
            [138.0, 178.0, 168.0], // sage teal
            [250.0, 224.0, 184.0], // warm cream
            [240.0, 146.0, 48.0],  // golden ochre
            [30.0, 62.0, 58.0],    // deep pine crevice
            [218.0, 122.0, 108.0], // dusty rose
        ];

        for px in pixels.chunks_exact_mut(4) {
            px[0] = 24;
            px[1] = 44;
            px[2] = 44;
            px[3] = 255;
        }

        // Deterministic LCG for repeatable crisp floral clusters without `rand`.
        let mut seed: u64 = 0x51A7_C140_99E1_1337;
        let mut next_f32 = || -> f32 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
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
                    let shade =
                        0.84 + 0.24 * ((dx * -0.5 + dy * -0.8) / rad.max(1.0)).clamp(-0.6, 0.7);
                    let idx = (py * w + px) * 4;
                    let inv = 1.0 - edge;
                    pixels[idx] =
                        (pixels[idx] as f32 * inv + (col[0] * shade).min(255.0) * edge) as u8;
                    pixels[idx + 1] =
                        (pixels[idx + 1] as f32 * inv + (col[1] * shade).min(255.0) * edge) as u8;
                    pixels[idx + 2] =
                        (pixels[idx + 2] as f32 * inv + (col[2] * shade).min(255.0) * edge) as u8;
                }
            }
        };

        // Stratified grid + jitter so floral clusters distribute evenly across
        // left, center, and right behind all optical lenses.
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
                        paint_petal(
                            cx + ox,
                            cy + oy,
                            r,
                            c,
                            5.0 + (idx_pal % 3) as f32,
                            next_f32() * std::f32::consts::TAU,
                        );
                    }
                }
            }
        }

        Self {
            width,
            height,
            pixels,
        }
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

    /// 5-tap micro-blur sample scaled by material blur spread.
    #[inline]
    fn sample_liquid(&self, x: f32, y: f32, spread: f32) -> [f32; 3] {
        let c = self.sample_bilinear(x, y);
        if spread <= 0.15 {
            return c;
        }
        let l = self.sample_bilinear(x - spread, y);
        let r = self.sample_bilinear(x + spread, y);
        let t = self.sample_bilinear(x, y - spread);
        let b = self.sample_bilinear(x, y + spread);
        [
            c[0] * 0.32 + (l[0] + r[0] + t[0] + b[0]) * 0.17,
            c[1] * 0.32 + (l[1] + r[1] + t[1] + b[1]) * 0.17,
            c[2] * 0.32 + (l[2] + r[2] + t[2] + b[2]) * 0.17,
        ]
    }

    /// Composite a single optical Liquid Glass lens directly onto `dst`.
    pub fn composite_lens(&self, dst: &mut [u8], spec: LensSpec) {
        self.composite_group(dst, &[spec], 0.0);
    }

    /// Composite one or more Liquid Glass lenses joined by smooth-minimum
    /// (`smin`) liquid merging when `smooth_k > 0.0`.
    pub fn composite_group(&self, dst: &mut [u8], specs: &[LensSpec], smooth_k: f32) {
        if specs.is_empty() {
            return;
        }
        let primary = specs[0];
        let pad = 20.0 + smooth_k * 0.5;

        let mut min_xf = f32::INFINITY;
        let mut min_yf = f32::INFINITY;
        let mut max_xf = f32::NEG_INFINITY;
        let mut max_yf = f32::NEG_INFINITY;
        for s in specs {
            min_xf = min_xf.min(s.x);
            min_yf = min_yf.min(s.y);
            max_xf = max_xf.max(s.x + s.width);
            max_yf = max_yf.max(s.y + s.height);
        }

        let min_x = ((min_xf - pad).floor().max(0.0)) as u32;
        let min_y = ((min_yf - pad).floor().max(0.0)) as u32;
        let max_x = ((max_xf + pad).ceil().min(self.width as f32)) as u32;
        let max_y = ((max_yf + pad).ceil().min(self.height as f32)) as u32;

        // Material optical parameters (Regular / Clear / Crystal).
        let (base_ior, blur_base, veil_dark, veil_light, inner_ring_alpha, fresnel_gain, rim_gain) =
            match primary.material {
                GlassMaterial::Regular => (1.46f32, 3.0f32, 0.24f32, 0.30f32, 0.15f32, 0.24f32, 0.78f32),
                GlassMaterial::Clear => (1.51f32, 1.4f32, 0.09f32, 0.11f32, 0.09f32, 0.34f32, 0.96f32),
                GlassMaterial::Crystal => (1.57f32, 0.35f32, 0.03f32, 0.04f32, 0.06f32, 0.44f32, 1.18f32),
            };
        let f0 = ((base_ior - 1.0) / (base_ior + 1.0)).powi(2);

        // 135-degree directional light vector (top-left -> bottom-right).
        let lx = -std::f32::consts::FRAC_1_SQRT_2;
        let ly = -std::f32::consts::FRAC_1_SQRT_2;
        let bezel = primary.bezel.max(1.0);
        let thickness = primary.refraction.max(1.0);
        let base_height = thickness * 0.32;

        let eval_sdf = |fx: f32, fy: f32| -> f32 {
            let mut d = lens_sdf(fx, fy, &specs[0]);
            for s in &specs[1..] {
                d = smin(d, lens_sdf(fx, fy, s), smooth_k);
            }
            d
        };

        for py in min_y..max_y {
            let fy = py as f32 + 0.5;
            for px in min_x..max_x {
                let fx = px as f32 + 0.5;
                let dist = eval_sdf(fx, fy);
                let idx = ((py * self.width + px) * 4) as usize;

                // Soft exterior contact shadow.
                if dist > 0.0 {
                    let sdist = eval_sdf(fx, fy - 4.0);
                    if sdist > 0.0 && sdist < 16.0 {
                        let a = (1.0 - sdist / 16.0).powi(2)
                            * if primary.dark { 0.40 } else { 0.24 };
                        let inv = 1.0 - a;
                        dst[idx] = (dst[idx] as f32 * inv) as u8;
                        dst[idx + 1] = (dst[idx + 1] as f32 * inv) as u8;
                        dst[idx + 2] = (dst[idx + 2] as f32 * inv) as u8;
                    }
                    continue;
                }

                // Outward 2D normal via central finite difference (smooth across smin necks).
                let eps = 0.5;
                let gx = eval_sdf(fx + eps, fy) - eval_sdf(fx - eps, fy);
                let gy = eval_sdf(fx, fy + eps) - eval_sdf(fx, fy - eps);
                let glen = (gx * gx + gy * gy).sqrt().max(1e-5);
                let nx = gx / glen;
                let ny = gy / glen;

                let cov = (-dist).clamp(0.0, 1.5) / 1.5;
                let depth = (-dist).max(0.0);

                // Convex squircle bevel height: h(x) = (1 - (1 - x)^4)^(1/4)
                let x = (depth / bezel).clamp(0.0, 1.0);
                let u = 1.0 - x;
                let u3 = u * u * u;
                let u4 = u3 * u;
                let h = (1.0 - u4).max(0.0).powf(0.25);
                let h_prime = if x >= 0.999 {
                    0.0
                } else {
                    (u3 / (1.0 - u4).max(1e-4).powf(0.75)).min(8.5)
                };

                // 3D surface normal N = normalize(nx * slope, ny * slope, 1).
                let slope = h_prime * (thickness / bezel);
                let inv_nlen = 1.0 / (slope * slope + 1.0).sqrt();
                let n3x = nx * slope * inv_nlen;
                let n3y = ny * slope * inv_nlen;
                let n3z = inv_nlen;

                let z_dist = h * thickness + base_height;
                let spread = blur_base * (0.65 + 0.45 * x);

                // 9-wavelength spectral refraction via Snell's law:
                // I = (0, 0, -1), N = (n3x, n3y, n3z), eta = 1 / ior(lambda).
                let mut col_r = 0.0f32;
                let mut col_g = 0.0f32;
                let mut col_b = 0.0f32;
                let ndoti = -n3z;

                for (i, w) in SPECTRAL_WEIGHTS.iter().enumerate() {
                    let t = i as f32 / 8.0;
                    let ior = (base_ior + primary.dispersion * (t - 0.5)).max(1.05);
                    let eta = 1.0 / ior;
                    let k = (1.0 - eta * eta * (1.0 - ndoti * ndoti)).max(0.0);
                    let c_fac = eta * ndoti + k.sqrt();
                    let rx = -c_fac * n3x;
                    let ry = -c_fac * n3y;
                    let rz = -eta - c_fac * n3z;
                    let inv_neg_rz = 1.0 / (-rz).max(0.15);
                    let ox = rx * inv_neg_rz * z_dist;
                    let oy = ry * inv_neg_rz * z_dist;
                    let s = self.sample_liquid(fx + ox, fy + oy, spread);
                    col_r += s[0] * w[0];
                    col_g += s[1] * w[1];
                    col_b += s[2] * w[2];
                }

                // Schlick Fresnel reflection mirroring outside content into the steep rim.
                let fresnel = f0 + (1.0 - f0) * (1.0 - n3z).clamp(0.0, 1.0).powi(5);
                let refl_mix = (fresnel * fresnel_gain).clamp(0.0, 0.55);
                if refl_mix > 0.005 {
                    let refl_dist = 8.0 + thickness * 0.55;
                    let refl = self.sample_bilinear(fx + nx * refl_dist, fy + ny * refl_dist);
                    col_r = col_r * (1.0 - refl_mix) + refl[0] * refl_mix;
                    col_g = col_g * (1.0 - refl_mix) + refl[1] * refl_mix;
                    col_b = col_b * (1.0 - refl_mix) + refl[2] * refl_mix;
                }

                // Vibrancy (saturation boost so colours glow inside the glass).
                let luma = 0.299 * col_r + 0.587 * col_g + 0.114 * col_b;
                let mut r_out = (luma + (col_r - luma) * primary.vibrancy).clamp(0.0, 255.0);
                let mut g_out = (luma + (col_g - luma) * primary.vibrancy).clamp(0.0, 255.0);
                let mut b_out = (luma + (col_b - luma) * primary.vibrancy).clamp(0.0, 255.0);

                // Contact shadow refracted into the rim (curved inner grey ring for thickness).
                let ring_pos = ((depth - bezel * 0.22) / (bezel * 0.28)).abs();
                let ring_dark = (1.0 - ring_pos.clamp(0.0, 1.0)).powi(2) * inner_ring_alpha;
                r_out *= 1.0 - ring_dark;
                g_out *= 1.0 - ring_dark;
                b_out *= 1.0 - ring_dark;

                // Adaptive material veil (Regular = milky/dark, Clear = faint, Crystal = near-zero).
                let veil = if primary.dark { veil_dark } else { veil_light };
                let veil_col = if primary.dark { 18.0 } else { 252.0 };
                r_out = r_out * (1.0 - veil) + veil_col * veil;
                g_out = g_out * (1.0 - veil) + veil_col * veil;
                b_out = b_out * (1.0 - veil) + veil_col * veil;

                // OKLab-inspired content-tinted glare + near/far Fresnel specular rim.
                let ndotl = nx * lx + ny * ly;
                let rim_band = (1.0 - depth / 2.4).clamp(0.0, 1.0);
                let inner_glow = (1.0 - depth / (bezel * 0.72)).clamp(0.0, 1.0).powi(2);

                let top_left = ndotl.max(0.0).powf(1.25);
                let bot_right = (-ndotl).max(0.0).powf(1.85) * 0.58;
                let rim_spec =
                    rim_band * (0.24 + 0.88 * top_left + 0.56 * bot_right) * rim_gain;
                let sheen = inner_glow * (0.16 * top_left + 0.08 * bot_right) * rim_gain;
                let glare_amt = (rim_spec + sheen).clamp(0.0, 1.2);

                // Brighten underlying hue instead of painting flat chalky white.
                let max_c = r_out.max(g_out).max(b_out).max(1.0);
                let tint_r = 255.0 * 0.68 + (r_out / max_c * 255.0) * 0.32;
                let tint_g = 255.0 * 0.68 + (g_out / max_c * 255.0) * 0.32;
                let tint_b = 255.0 * 0.68 + (b_out / max_c * 255.0) * 0.32;
                let glare_scale = if primary.dark { 0.82 } else { 0.94 };

                r_out = (r_out + tint_r * glare_amt * glare_scale).clamp(0.0, 255.0);
                g_out = (g_out + tint_g * glare_amt * glare_scale).clamp(0.0, 255.0);
                b_out = (b_out + tint_b * glare_amt * glare_scale).clamp(0.0, 255.0);

                dst[idx] = (dst[idx] as f32 * (1.0 - cov) + r_out * cov) as u8;
                dst[idx + 1] = (dst[idx + 1] as f32 * (1.0 - cov) + g_out * cov) as u8;
                dst[idx + 2] = (dst[idx + 2] as f32 * (1.0 - cov) + b_out * cov) as u8;
                dst[idx + 3] = 255;
            }
        }
    }
}

/// Polynomial smooth minimum for seamless liquid glass merging.
#[inline]
fn smin(a: f32, b: f32, k: f32) -> f32 {
    if k <= 1e-4 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// Signed distance to a superellipse continuous-corner rounded rectangle
/// (`n = 3.25`, `R = 1.528 * r` matching iOS continuous corners; falls back to
/// true circular `n = 2.0` for full pills and orbs).
#[inline]
fn lens_sdf(fx: f32, fy: f32, spec: &LensSpec) -> f32 {
    let half_w = spec.width * 0.5;
    let half_h = spec.height * 0.5;
    let dx = (fx - (spec.x + half_w)).abs();
    let dy = (fy - (spec.y + half_h)).abs();
    let min_half = half_w.min(half_h);
    let r = spec.radius.min(min_half);

    // Full pills/circles use exact circular arc (n = 2.0); rounded rects use
    // Apple continuous superellipse corners (n = 3.25, R = 1.528 * r).
    let is_pill = r >= min_half * 0.96;
    let (eff_r, n) = if is_pill {
        (r, 2.0f32)
    } else {
        ((r * 1.528).min(min_half), 3.25f32)
    };

    let bx = (half_w - eff_r).max(0.0);
    let by = (half_h - eff_r).max(0.0);
    let qx = dx - bx;
    let qy = dy - by;

    if qx > 0.0 && qy > 0.0 {
        let lp = if is_pill {
            (qx * qx + qy * qy).sqrt()
        } else {
            (qx.powf(n) + qy.powf(n)).powf(1.0 / n)
        };
        lp - eff_r
    } else {
        qx.max(qy) - eff_r
    }
}

/// Render a ready-to-display optical Liquid Glass showcase scene using the
/// specified Apple material preset (`Regular`, `Clear`, or `Crystal`).
pub fn render_showcase_scene_styled(
    width: u32,
    height: u32,
    dark: bool,
    material: GlassMaterial,
) -> Image {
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

    let (refraction_scale, dispersion, vibrancy) = match material {
        GlassMaterial::Regular => (0.17f32, 0.06f32, 1.24f32),
        GlassMaterial::Clear => (0.22f32, 0.16f32, 1.38f32),
        GlassMaterial::Crystal => (0.29f32, 0.28f32, 1.48f32),
    };

    let make = |x: f32, y: f32, lw: f32, lh: f32, rad: f32| LensSpec {
        x,
        y,
        width: lw,
        height: lh,
        radius: rad,
        bezel: (unit * 0.26).clamp(13.0, 24.0),
        refraction: (unit * refraction_scale).clamp(11.0, 26.0),
        dispersion,
        vibrancy,
        dark,
        material,
    };

    // Top-left pair of orbs joined with `smin` liquid merging.
    let merged_orbs = [
        make(
            start_x + gap * 0.5 - unit * 0.03,
            top_y,
            unit,
            unit,
            unit * 0.5,
        ),
        make(
            start_x + unit + gap * 0.5 + unit * 0.03,
            top_y,
            unit,
            unit,
            unit * 0.5,
        ),
    ];
    backdrop.composite_group(&mut dst, &merged_orbs, (unit * 0.28).clamp(16.0, 26.0));

    let standalone = [
        // Bottom-left continuous-corner squircle card (n = 3.25)
        make(
            start_x,
            top_y + unit + gap,
            unit * 2.0 + gap,
            unit,
            unit * 0.30,
        ),
        // Center two tall vertical glass sliders
        make(
            start_x + (unit + gap) * 2.0,
            top_y,
            unit,
            unit * 2.0 + gap,
            unit * 0.5,
        ),
        make(
            start_x + (unit + gap) * 3.0,
            top_y,
            unit,
            unit * 2.0 + gap,
            unit * 0.5,
        ),
        // Right two circular orbs
        make(start_x + (unit + gap) * 4.0, top_y, unit, unit, unit * 0.5),
        make(
            start_x + (unit + gap) * 4.0,
            top_y + unit + gap,
            unit,
            unit,
            unit * 0.5,
        ),
    ];

    for lens in standalone {
        backdrop.composite_lens(&mut dst, lens);
    }

    let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&dst, w, h);
    Image::from_rgba8(buf)
}

/// Render the default (`Clear`) optical Liquid Glass showcase scene.
pub fn render_showcase_scene(width: u32, height: u32, dark: bool) -> Image {
    render_showcase_scene_styled(width, height, dark, GlassMaterial::Clear)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spectral_weights_are_channel_normalized() {
        let mut sums = [0.0f32; 3];
        for w in SPECTRAL_WEIGHTS {
            for c in 0..3 {
                sums[c] += w[c];
            }
        }
        for (c, sum) in sums.iter().enumerate() {
            assert!(
                (*sum - 1.0).abs() < 1e-4,
                "channel {c} spectral weight sum {sum} must equal 1.0 so neutral white stays white"
            );
        }
    }

    #[test]
    fn smin_merges_smoothly_and_reduces_to_min_at_zero() {
        assert_eq!(smin(3.0, 5.0, 0.0), 3.0);
        // Two edges 2px away from midpoint merge into a negative interior neck when k = 16.
        assert!(smin(2.0, 2.0, 16.0) < 0.0);
    }

    #[test]
    fn render_showcase_scene_styled_dimensions_and_presets() {
        assert_eq!(GlassMaterial::from_index(0), GlassMaterial::Regular);
        assert_eq!(GlassMaterial::from_index(1), GlassMaterial::Clear);
        assert_eq!(GlassMaterial::from_index(2), GlassMaterial::Crystal);
        assert_eq!(GlassMaterial::from_index(99), GlassMaterial::Regular);

        for material in [GlassMaterial::Regular, GlassMaterial::Clear, GlassMaterial::Crystal] {
            let img = render_showcase_scene_styled(96, 64, true, material);
            assert_eq!(img.size().width, 96);
            assert_eq!(img.size().height, 64);
        }
    }
}
