//! Tray icon lit in the accent (Yeager's method), as pure pixel work so it
//! builds and tests on any OS. Hand the result to `tray_icon::Icon::from_rgba`.
//!
//! `tools/make_icons.py` writes `tray.bin`: the icon pre-rendered at each tray
//! size (16, 20, 24, 32, 40, 48, 64) with two masks, so Windows never scales
//! the bitmap and it stays crisp at every DPI. Layout (little-endian):
//! `u32 count`, then per size `u32 size`, `size*size*4` RGBA bytes, a
//! `size*size` rim mask and a `size*size` logo mask.
//!
//! ```ignore
//! static ART: &[u8] = include_bytes!("../assets/icons/tray.bin");
//! let art = cino_ui::tray::TrayArt::parse(ART).expect("tray.bin");
//! let frame = art.pick(cino_ui::windows::tray_icon_size());
//! let look = cino_ui::tray::Look {
//!     accent: on.then_some([0x0a, 0x7a, 0xff]),
//!     recolor: cino_ui::tray::Recolor::Flat { from: [0x2f, 0x7b, 0xff] },
//!     badge: update_available,
//! };
//! // Follow the taskbar: a light tile and a dark ombre tip on a light taskbar.
//! let bar = cino_ui::tray::Taskbar::from_light(cino_ui::windows::taskbar_prefers_light());
//! let rgba = frame.render_on(&look, bar);
//! // Or the Windows 11 style dot as the update mark:
//! // let rgba = frame.render_badged(&look, bar, cino_ui::tray::Badge::Dot { fill: cino_ui::tray::DOT_BLUE });
//! let icon = tray_icon::Icon::from_rgba(rgba, frame.size as u32, frame.size as u32)?;
//! ```
//!
//! Only call `set_icon` when the look or the taskbar changed (re-check on
//! WM_SETTINGCHANGE "ImmersiveColorSet"); if it fails (taskbar not up yet
//! at logon) retry about once a second.

/// The icon art for every tray size, read from `tray.bin`.
pub struct TrayArt<'a> {
    frames: Vec<Frame<'a>>,
}

/// The art at one size.
#[derive(Clone, Copy)]
pub struct Frame<'a> {
    pub size: usize,
    pub rgba: &'a [u8],
    /// Where the accent glows along the tile edge while on (0..255).
    pub rim: &'a [u8],
    /// The part of the logo painted in the accent while on (0..255).
    pub logo: &'a [u8],
}

/// How the logo part changes colour while the app is on.
#[derive(Clone, Copy, Debug)]
pub enum Recolor {
    /// Leave the logo alone, only light the rim.
    None,
    /// The logo was drawn in one flat colour `from`; swap it for the accent.
    Flat { from: [u8; 3] },
    /// The logo is an ombre from `from` to `tip` along the line `start -> end`
    /// (in the 512-unit logo grid); keep the ombre, start it at the accent.
    /// Yeager: from #2f7bff, tip #f3f1ea, start (110, 410), end (410, 110).
    Ombre { from: [u8; 3], tip: [u8; 3], start: (f32, f32), end: (f32, f32) },
}

/// What to draw.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// `Some(accent)` while the app is on: rim lit and logo recoloured.
    pub accent: Option<[u8; 3]>,
    pub recolor: Recolor,
    /// An update mark top right (an update is out): the green arrow, or the
    /// dot through `render_badged`.
    pub badge: bool,
}

/// The colour of the taskbar the icon sits on. `tray.bin` is drawn for a dark
/// taskbar; on a light one `render_on` swaps the tile for a light one and
/// the ombre's light tip for [`LIGHT_TIP`], so the logo keeps its contrast.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Taskbar {
    #[default]
    Dark,
    Light,
}

impl Taskbar {
    /// `Light` when `light` is true (pass `windows::taskbar_prefers_light()`).
    pub fn from_light(light: bool) -> Self {
        if light { Taskbar::Light } else { Taskbar::Dark }
    }
}

/// The ombre tip used on a light taskbar (the kit's dark ink).
pub const LIGHT_TIP: [u8; 3] = [0x1b, 0x1e, 0x24];
/// The light tile, top and bottom, used on a light taskbar.
pub const LIGHT_TILE: ([u8; 3], [u8; 3]) = ([0xf8, 0xf9, 0xfb], [0xe6, 0xe9, 0xee]);
/// The tile edge on a light taskbar while the app is off.
pub const LIGHT_EDGE: [u8; 3] = [0xb4, 0xb9, 0xc2];

#[derive(Debug, PartialEq, Eq)]
pub struct BadArt;

impl<'a> TrayArt<'a> {
    /// Reads `tray.bin`. Fails if it is cut short or empty.
    pub fn parse(bin: &'a [u8]) -> Result<Self, BadArt> {
        let u32_at = |i: usize| -> Result<usize, BadArt> {
            let b = bin.get(i..i + 4).ok_or(BadArt)?;
            Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
        };
        let count = u32_at(0)?;
        let mut frames = Vec::with_capacity(count);
        let mut at = 4;
        for _ in 0..count {
            let size = u32_at(at)?;
            let px = size * size;
            let body = bin.get(at + 4..at + 4 + px * 6).ok_or(BadArt)?;
            frames.push(Frame {
                size,
                rgba: &body[..px * 4],
                rim: &body[px * 4..px * 5],
                logo: &body[px * 5..],
            });
            at += 4 + px * 6;
        }
        if frames.is_empty() {
            return Err(BadArt);
        }
        Ok(Self { frames })
    }

    pub fn sizes(&self) -> impl Iterator<Item = usize> + '_ {
        self.frames.iter().map(|f| f.size)
    }

    /// The smallest size at least `want` px, else the biggest there is.
    pub fn pick(&self, want: usize) -> Frame<'a> {
        let fits = self.frames.iter().filter(|f| f.size >= want).min_by_key(|f| f.size);
        *fits.unwrap_or_else(|| self.frames.iter().max_by_key(|f| f.size).unwrap())
    }
}

impl Frame<'_> {
    /// The icon as RGBA for this look, on a dark taskbar.
    pub fn render(&self, look: &Look) -> Vec<u8> {
        self.render_on(look, Taskbar::Dark)
    }

    /// The icon as RGBA for this look on `taskbar`. `Taskbar::Dark` gives the
    /// same pixels as `render`. The update mark is the green arrow
    /// ([`Badge::Arrow`]); [`Frame::render_badged`] picks another.
    pub fn render_on(&self, look: &Look, taskbar: Taskbar) -> Vec<u8> {
        self.render_badged(look, taskbar, Badge::Arrow)
    }

    /// Like [`Frame::render_on`], but draws the update mark (when
    /// `look.badge`) as `badge`.
    pub fn render_badged(&self, look: &Look, taskbar: Taskbar, badge: Badge) -> Vec<u8> {
        let mut rgba = self.rgba.to_vec();
        match taskbar {
            Taskbar::Dark => {
                if let Some(c) = look.accent {
                    recolor_logo(&mut rgba, self.logo, self.size, c, look.recolor);
                    light_rim(&mut rgba, self.rim, c);
                }
            }
            Taskbar::Light => {
                lighten_tile(&mut rgba, self.logo, self.rim, self.size);
                if let Recolor::Ombre { from, tip, start, end } = look.recolor {
                    // Re-tip the ombre even while off, or a light tip vanishes.
                    let new_from = look.accent.unwrap_or(from);
                    recolor_between(&mut rgba, self.logo, self.size, (from, tip), (new_from, LIGHT_TIP), start, end);
                } else if let Some(c) = look.accent {
                    recolor_logo(&mut rgba, self.logo, self.size, c, look.recolor);
                }
                light_rim(&mut rgba, self.rim, look.accent.unwrap_or(LIGHT_EDGE));
            }
        }
        if look.badge {
            match badge {
                Badge::Arrow => paint_update_badge(&mut rgba, self.size),
                Badge::Dot { fill } => paint_update_dot(&mut rgba, self.size, fill),
            }
        }
        rgba
    }
}

/// The look of the update mark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Badge {
    /// The green up arrow with a soft glow ([`paint_update_badge`]).
    #[default]
    Arrow,
    /// A Windows 11 style dot in `fill` with a white up arrow, cut out of
    /// the icon by a transparent gap ([`paint_update_dot`]).
    Dot { fill: [u8; 3] },
}

/// Fluent's blue, the usual dot fill.
pub const DOT_BLUE: [u8; 3] = [0x0f, 0x6c, 0xbd];

/// Paints the "update available" mark the Windows 11 way: a solid dot with a
/// white up arrow at the top right, cut out of the icon by a transparent gap
/// so it stands off the tile on light and dark taskbars alike. Drawn per
/// size, 4x4 supersampled, so it stays sharp at every DPI.
pub fn paint_update_dot(rgba: &mut [u8], size: usize, fill: [u8; 3]) {
    let n = size as f32;
    let r = (n * 0.2).max(3.0);
    let gap = (n / 16.0).max(1.0);
    let (cx, cy) = (n - r - 0.2, r + 0.2);
    let (h, w, stem) = (r * 1.15, r * 0.95, r * 0.36);
    let arrow = [
        (cx, cy - h / 2.0),
        (cx + w / 2.0, cy),
        (cx + stem / 2.0, cy),
        (cx + stem / 2.0, cy + h / 2.0),
        (cx - stem / 2.0, cy + h / 2.0),
        (cx - stem / 2.0, cy),
        (cx - w / 2.0, cy),
    ];
    let in_arrow = |x: f32, y: f32| {
        let mut odd = false;
        for i in 0..arrow.len() {
            let (a, b) = (arrow[i], arrow[(i + 1) % arrow.len()]);
            if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1) {
                odd = !odd;
            }
        }
        odd
    };
    for py in 0..size {
        for px in 0..size {
            let (mut knock, mut dot, mut ink) = (0.0f32, 0.0f32, 0.0f32);
            for sy in 0..4 {
                for sx in 0..4 {
                    let x = px as f32 + (sx as f32 + 0.5) / 4.0;
                    let y = py as f32 + (sy as f32 + 0.5) / 4.0;
                    let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
                    if d <= r + gap {
                        knock += 1.0 / 16.0;
                    }
                    if d <= r {
                        dot += 1.0 / 16.0;
                        if in_arrow(x, y) {
                            ink += 1.0 / 16.0;
                        }
                    }
                }
            }
            if knock == 0.0 {
                continue;
            }
            let p = &mut rgba[(py * size + px) * 4..][..4];
            // Cut the gap, then lay the dot over what is left, then the arrow.
            let under = p[3] as f32 / 255.0 * (1.0 - knock);
            let alpha = dot + under * (1.0 - dot);
            for k in 0..3 {
                let c = if alpha > 0.0 {
                    (fill[k] as f32 * dot + p[k] as f32 * under * (1.0 - dot)) / alpha
                } else {
                    p[k] as f32
                };
                let t = if dot > 0.0 { ink / dot } else { 0.0 };
                p[k] = (c + (255.0 - c) * t).round().clamp(0.0, 255.0) as u8;
            }
            p[3] = (alpha * 255.0).round() as u8;
        }
    }
}


/// Each logo pixel is `a * logo + (1 - a) * tile`, so adding `a * (new - old)`
/// swaps the logo colour and keeps the anti-aliased edge.
pub fn recolor_logo(rgba: &mut [u8], mask: &[u8], size: usize, accent: [u8; 3], how: Recolor) {
    let accent = accent.map(f32::from);
    let scale = 512.0 / size as f32;
    for (i, (px, &m)) in rgba.chunks_exact_mut(4).zip(mask).enumerate() {
        if m == 0 {
            continue;
        }
        let (old, new) = match how {
            Recolor::None => return,
            Recolor::Flat { from } => (from.map(f32::from), accent),
            Recolor::Ombre { from, tip, start, end } => {
                let x = ((i % size) as f32 + 0.5) * scale;
                let y = ((i / size) as f32 + 0.5) * scale;
                let (dx, dy) = (end.0 - start.0, end.1 - start.1);
                let t = (((x - start.0) * dx + (y - start.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                let mix = |a: [f32; 3]| std::array::from_fn(|k| a[k] + (tip[k] as f32 - a[k]) * t);
                (mix(from.map(f32::from)), mix(accent))
            }
        };
        let a = m as f32 / 255.0;
        for k in 0..3 {
            px[k] = (px[k] as f32 + a * (new[k] - old[k])).round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// Like the ombre arm of `recolor_logo`, but swaps both ends: the logo was
/// drawn from `old.0` to `old.1`, it becomes `new.0` to `new.1`.
pub fn recolor_between(
    rgba: &mut [u8],
    mask: &[u8],
    size: usize,
    old: ([u8; 3], [u8; 3]),
    new: ([u8; 3], [u8; 3]),
    start: (f32, f32),
    end: (f32, f32),
) {
    let scale = 512.0 / size as f32;
    let (dx, dy) = (end.0 - start.0, end.1 - start.1);
    for (i, (px, &m)) in rgba.chunks_exact_mut(4).zip(mask).enumerate() {
        if m == 0 {
            continue;
        }
        let x = ((i % size) as f32 + 0.5) * scale;
        let y = ((i / size) as f32 + 0.5) * scale;
        let t = (((x - start.0) * dx + (y - start.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        let a = m as f32 / 255.0;
        for (k, c) in px.iter_mut().take(3).enumerate() {
            let o = old.0[k] as f32 + (old.1[k] as f32 - old.0[k] as f32) * t;
            let n = new.0[k] as f32 + (new.1[k] as f32 - new.0[k] as f32) * t;
            *c = (*c as f32 + a * (n - o)).round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// Swaps the dark tile for [`LIGHT_TILE`] and keeps the logo and the
/// anti-aliased edges: each pixel is `a * logo + (1 - a) * tile`, so adding
/// `(1 - a) * (light - dark)` changes only the tile part. The dark tile is a
/// straight-line fit, top to bottom, through the pixels that are pure tile:
/// a mean per row was thrown off by rows with few or no such pixels (under
/// the logo, along the rim) and drew faint horizontal lines on the light tile.
pub fn lighten_tile(rgba: &mut [u8], logo: &[u8], rim: &[u8], size: usize) {
    let pure = |i: usize| rgba[i * 4 + 3] == 255 && logo[i] == 0 && rim[i] < 32;
    // Least squares per channel: dark(y) = mean + slope * (y - mean_y).
    let (mut n, mut sy, mut syy) = (0f64, 0f64, 0f64);
    let (mut sc, mut syc) = ([0f64; 3], [0f64; 3]);
    for i in (0..size * size).filter(|&i| pure(i)) {
        let y = (i / size) as f64;
        n += 1.0;
        sy += y;
        syy += y * y;
        for k in 0..3 {
            let c = rgba[i * 4 + k] as f64;
            sc[k] += c;
            syc[k] += y * c;
        }
    }
    if n == 0.0 {
        return;
    }
    let my = sy / n;
    let vy = syy / n - my * my;
    let mean = sc.map(|v| v / n);
    let slope: [f64; 3] = std::array::from_fn(|k| if vy > 1e-9 { (syc[k] / n - my * mean[k]) / vy } else { 0.0 });
    let dark_at = |y: usize| -> [f32; 3] { std::array::from_fn(|k| (mean[k] + slope[k] * (y as f64 - my)) as f32) };
    let (top, bottom) = LIGHT_TILE;
    for (i, px) in rgba.chunks_exact_mut(4).enumerate() {
        if px[3] == 0 {
            continue;
        }
        let y = i / size;
        let dark = dark_at(y);
        let t = if size > 1 { y as f32 / (size - 1) as f32 } else { 0.0 };
        let a = logo[i] as f32 / 255.0;
        for k in 0..3 {
            let light = top[k] as f32 + (bottom[k] as f32 - top[k] as f32) * t;
            px[k] = (px[k] as f32 + (1.0 - a) * (light - dark[k])).round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// Mixes the accent into the rim by its mask.
pub fn light_rim(rgba: &mut [u8], mask: &[u8], accent: [u8; 3]) {
    for (px, &m) in rgba.chunks_exact_mut(4).zip(mask) {
        let a = m as u32;
        let mix = |base: u8, glow: u8| ((base as u32 * (255 - a) + glow as u32 * a) / 255) as u8;
        for k in 0..3 {
            px[k] = mix(px[k], accent[k]);
        }
        px[3] = px[3].max(m);
    }
}

/// Paints a small green up arrow with a soft glow over the top-right corner of
/// a `size` x `size` RGBA icon, readable on light and dark taskbars. Drawn
/// per size (4x4 supersampled) so it stays sharp at every DPI.
pub fn paint_update_badge(rgba: &mut [u8], size: usize) {
    const CORE: [f32; 3] = [0x5c as f32, 0xf2 as f32, 0x7e as f32];
    const GLOW: [f32; 3] = [0x34 as f32, 0xc7 as f32, 0x59 as f32];
    const ARROW: [(f32, f32); 7] =
        [(0.5, 0.0), (1.0, 0.5), (0.7, 0.5), (0.7, 1.0), (0.3, 1.0), (0.3, 0.5), (0.0, 0.5)];
    let n = size as f32;
    // About a fifth of the icon, never under 6 px or it stops reading as an arrow.
    let box_size = (n / 5.0).max(6.0);
    let glow = (box_size * 0.4).max(1.5);
    let (left, top) = (n - box_size - glow * 0.6, glow * 0.6);
    let pts: Vec<(f32, f32)> = ARROW.iter().map(|&(x, y)| (left + x * box_size, top + y * box_size)).collect();

    let inside = |x: f32, y: f32| {
        let mut odd = false;
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1) {
                odd = !odd;
            }
        }
        odd
    };
    let distance = |x: f32, y: f32| {
        (0..pts.len())
            .map(|i| {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                let (px, py) = (a.0 + t * dx - x, a.1 + t * dy - y);
                (px * px + py * py).sqrt()
            })
            .fold(f32::MAX, f32::min)
    };
    let blend = |p: &mut [u8], color: [f32; 3], cover: f32| {
        for i in 0..3 {
            p[i] = (p[i] as f32 * (1.0 - cover) + color[i] * cover).round() as u8;
        }
        p[3] = (p[3] as f32 + (255.0 - p[3] as f32) * cover).round() as u8;
    };
    for py in 0..size {
        for px in 0..size {
            let (mut fill, mut halo) = (0.0f32, 0.0f32);
            for sy in 0..4 {
                for sx in 0..4 {
                    let (x, y) = (px as f32 + (sx as f32 + 0.5) / 4.0, py as f32 + (sy as f32 + 0.5) / 4.0);
                    if inside(x, y) {
                        fill += 1.0 / 16.0;
                    } else {
                        let d = distance(x, y);
                        if d < glow {
                            halo += 0.75 * (1.0 - d / glow).powi(2) / 16.0;
                        }
                    }
                }
            }
            if fill + halo == 0.0 {
                continue;
            }
            let p = &mut rgba[(py * size + px) * 4..][..4];
            blend(p, GLOW, halo);
            blend(p, CORE, fill);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bin(sizes: &[usize]) -> Vec<u8> {
        let mut b = (sizes.len() as u32).to_le_bytes().to_vec();
        for &s in sizes {
            b.extend((s as u32).to_le_bytes());
            // A grey tile, full rim mask on the first pixel, logo mask everywhere.
            for _ in 0..s * s {
                b.extend([100, 100, 100, 255]);
            }
            b.extend((0..s * s).map(|i| if i == 0 { 255 } else { 0 }));
            b.extend(std::iter::repeat(255).take(s * s));
        }
        b
    }

    #[test]
    fn picks_native_size() {
        let b = bin(&[16, 20, 24, 32]);
        let art = TrayArt::parse(&b).unwrap();
        assert_eq!(art.pick(16).size, 16);
        assert_eq!(art.pick(18).size, 20);
        assert_eq!(art.pick(40).size, 32);
    }

    #[test]
    fn rejects_short_file() {
        let b = bin(&[16]);
        assert!(TrayArt::parse(&b[..b.len() - 1]).is_err());
        assert!(TrayArt::parse(&[0, 0, 0, 0]).is_err());
    }

    #[test]
    fn flat_recolor_and_rim() {
        let b = bin(&[16]);
        let art = TrayArt::parse(&b).unwrap();
        let look = Look { accent: Some([10, 200, 30]), recolor: Recolor::Flat { from: [100, 100, 100] }, badge: false };
        let out = art.pick(16).render(&look);
        assert_eq!(&out[4..8], &[10, 200, 30, 255]);
        let off = art.pick(16).render(&Look { accent: None, ..look });
        assert_eq!(&off[4..8], &[100, 100, 100, 255]);
    }

    /// Yeager's wing: the ombre must match Yeager's own formula
    /// t = ((x - 110) + (410 - y)) / 600.
    #[test]
    fn ombre_matches_yeager() {
        let size = 16;
        let base = vec![50u8; size * size * 4];
        let mask = vec![255u8; size * size];
        let from = [0x2f, 0x7b, 0xff];
        let tip = [0xf3, 0xf1, 0xea];
        let accent = [0x34, 0xc7, 0x59];
        let mut ours = base.clone();
        recolor_logo(&mut ours, &mask, size, accent, Recolor::Ombre { from, tip, start: (110.0, 410.0), end: (410.0, 110.0) });
        let scale = 512.0 / size as f32;
        for i in 0..size * size {
            let x = ((i % size) as f32 + 0.5) * scale;
            let y = ((i / size) as f32 + 0.5) * scale;
            let t = (((x - 110.0) + (410.0 - y)) / 600.0).clamp(0.0, 1.0);
            for k in 0..3 {
                let old = from[k] as f32 + (tip[k] as f32 - from[k] as f32) * t;
                let new = accent[k] as f32 + (tip[k] as f32 - accent[k] as f32) * t;
                let want = (50.0 + new - old).round().clamp(0.0, 255.0) as i32;
                assert!((ours[i * 4 + k] as i32 - want).abs() <= 1, "pixel {i} channel {k}");
            }
        }
    }

    /// A tile of 100-grey with a logo only on the right half.
    fn half_logo(size: usize) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let rgba = vec![[100u8, 100, 100, 255]; size * size].concat();
        let logo = (0..size * size).map(|i| if i % size >= size / 2 { 255 } else { 0 }).collect();
        let rim = (0..size * size).map(|i| if i == 0 { 255 } else { 0 }).collect();
        (rgba, logo, rim)
    }

    #[test]
    fn dark_taskbar_matches_render() {
        let b = bin(&[16]);
        let art = TrayArt::parse(&b).unwrap();
        let look = Look { accent: Some([10, 200, 30]), recolor: Recolor::Flat { from: [100, 100, 100] }, badge: true };
        let f = art.pick(16);
        assert_eq!(f.render(&look), f.render_on(&look, Taskbar::Dark));
    }

    #[test]
    fn light_taskbar_lightens_tile_keeps_logo() {
        let size = 16;
        let (rgba, logo, rim) = half_logo(size);
        let f = Frame { size, rgba: &rgba, rim: &rim, logo: &logo };
        let look = Look { accent: None, recolor: Recolor::None, badge: false };
        let out = f.render_on(&look, Taskbar::Light);
        let px = |x: usize, y: usize| &out[(y * size + x) * 4..(y * size + x) * 4 + 3];
        // Tile (left half, not the rim pixel) is light, top lighter than bottom.
        assert!(px(3, 1).iter().all(|&c| c >= 0xe6));
        assert!(px(3, 1)[0] > px(3, size - 1)[0]);
        // Logo (right half) untouched.
        assert_eq!(px(12, 8), &[100, 100, 100]);
        // Off on a light taskbar: the rim pixel takes the light edge grey.
        assert_eq!(px(0, 0), &LIGHT_EDGE);
    }

    #[test]
    fn light_tile_has_no_row_lines() {
        // A graphite tile darkening top to bottom, with a row and the top and
        // bottom rows holding no pure tile pixel (logo across, rim along the
        // edge): every tile row must still come out on the light gradient.
        let size = 32;
        let mut rgba = vec![0u8; size * size * 4];
        let mut logo = vec![0u8; size * size];
        let mut rim = vec![0u8; size * size];
        for i in 0..size * size {
            let (x, y) = (i % size, i / size);
            let v = (70.0 - 55.0 * y as f32 / (size - 1) as f32).round() as u8;
            rgba[i * 4..i * 4 + 4].copy_from_slice(&[v, v, v, 255]);
            if y == 20 && x > 2 {
                logo[i] = 255;
            }
            if y < 3 || y > size - 4 {
                rim[i] = 200;
            }
        }
        lighten_tile(&mut rgba, &logo, &rim, size);
        let (top, bottom) = LIGHT_TILE;
        for y in 0..size {
            let t = y as f32 / (size - 1) as f32;
            let want = top[0] as f32 + (bottom[0] as f32 - top[0] as f32) * t;
            let got = rgba[(y * size) * 4] as f32;
            assert!((got - want).abs() <= 2.0, "row {y}: {got} vs {want}");
        }
    }

    #[test]
    fn light_taskbar_retips_ombre_even_when_off() {
        let size = 16;
        let from = [0x2f, 0x7b, 0xff];
        let tip = [0xf3, 0xf1, 0xea];
        let start = (0.0, 512.0);
        let end = (512.0, 0.0);
        // A logo drawn in the ombre over the whole icon (no tile).
        let mut rgba = vec![0u8; size * size * 4];
        let scale = 512.0 / size as f32;
        for i in 0..size * size {
            let x = ((i % size) as f32 + 0.5) * scale;
            let y = ((i / size) as f32 + 0.5) * scale;
            let t = ((x + (512.0 - y)) / 1024.0).clamp(0.0, 1.0);
            for k in 0..3 {
                rgba[i * 4 + k] = (from[k] as f32 + (tip[k] as f32 - from[k] as f32) * t).round() as u8;
            }
            rgba[i * 4 + 3] = 255;
        }
        let logo = vec![255u8; size * size];
        let rim = vec![0u8; size * size];
        let f = Frame { size, rgba: &rgba, rim: &rim, logo: &logo };
        let look = Look { accent: None, recolor: Recolor::Ombre { from, tip, start, end }, badge: false };
        let out = f.render_on(&look, Taskbar::Light);
        // Top right is the tip: dark ink now, not the light tip.
        let i = size - 1;
        let lum = |p: &[u8]| p[0] as u32 + p[1] as u32 + p[2] as u32;
        assert!(lum(&out[i * 4..i * 4 + 3]) < 200, "tip should be dark: {:?}", &out[i * 4..i * 4 + 3]);
        // Bottom left is the start colour, unchanged while off.
        let j = (size - 1) * size;
        for k in 0..3 {
            assert!((out[j * 4 + k] as i32 - rgba[j * 4 + k] as i32).abs() <= 8);
        }
    }

    #[test]
    fn badge_paints_top_right_only() {
        let mut px = vec![0u8; 32 * 32 * 4];
        paint_update_badge(&mut px, 32);
        let alpha = |x: usize, y: usize| px[(y * 32 + x) * 4 + 3];
        assert!(alpha(26, 4) > 0);
        assert_eq!(alpha(2, 30), 0);
    }

    fn dot_look() -> Look {
        Look { accent: None, recolor: Recolor::None, badge: true }
    }

    // Opaque pure-blue-ish pixels and white pixels in the top-right quarter.
    fn dot_counts(rgba: &[u8], size: usize) -> (usize, usize) {
        let (mut blue, mut white) = (0, 0);
        for y in 0..size / 2 {
            for x in size / 2..size {
                let p = &rgba[(y * size + x) * 4..][..4];
                if p[3] == 255 && p[0] < 40 && p[2] > 150 {
                    blue += 1;
                }
                if p[3] == 255 && p[0] > 230 && p[1] > 230 && p[2] > 230 {
                    white += 1;
                }
            }
        }
        (blue, white)
    }

    #[test]
    fn dot_is_blue_with_white_arrow_on_both_taskbars() {
        let b = bin(&[16, 24, 32]);
        let art = TrayArt::parse(&b).unwrap();
        for size in [16, 24, 32] {
            for bar in [Taskbar::Dark, Taskbar::Light] {
                let f = art.pick(size);
                let rgba = f.render_badged(&dot_look(), bar, Badge::Dot { fill: DOT_BLUE });
                let (blue, white) = dot_counts(&rgba, size);
                assert!(blue >= 6, "{size}px {bar:?}: {blue} blue");
                assert!(white >= 1, "{size}px {bar:?}: {white} white");
            }
        }
    }

    #[test]
    fn dot_cuts_a_gap() {
        let b = bin(&[16, 24, 32]);
        let art = TrayArt::parse(&b).unwrap();
        for size in [16, 24, 32] {
            for bar in [Taskbar::Dark, Taskbar::Light] {
                let f = art.pick(size);
                let rgba = f.render_badged(&dot_look(), bar, Badge::Dot { fill: DOT_BLUE });
                // The test tile is opaque everywhere, so any clear pixel is the gap.
                let clear = rgba.chunks(4).filter(|p| p[3] < 64).count();
                assert!(clear >= 3, "{size}px {bar:?}: {clear} clear");
            }
        }
    }

    #[test]
    fn render_on_is_the_arrow() {
        let b = bin(&[16, 32]);
        let art = TrayArt::parse(&b).unwrap();
        for bar in [Taskbar::Dark, Taskbar::Light] {
            let f = art.pick(32);
            assert_eq!(f.render_on(&dot_look(), bar), f.render_badged(&dot_look(), bar, Badge::Arrow));
            let dot = f.render_badged(&dot_look(), bar, Badge::Dot { fill: DOT_BLUE });
            assert_ne!(f.render_on(&dot_look(), bar), dot);
        }
    }
}
