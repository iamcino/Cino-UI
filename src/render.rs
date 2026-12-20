//! Headless screen renders (feature `render`): any app on the kit can draw
//! its screens to PNG on a Linux CI runner, with no window, no display
//! server and no Windows.
//!
//! The renders use Slint's software renderer, the one UDM ships with, so
//! what the PNG shows is what that renderer draws. Every shot gets a
//! sidecar `<png>.json` with the commit, the app and kit versions, the size
//! and the scale, so a page that shows it can tell when it went stale.
//!
//! ```ignore
//! // examples/render.rs (or a `--render` flag in the app)
//! cino_ui::render::init()?;
//! for v in cino_ui::render::VARIANTS {
//!     let ui = AppWindow::new()?;
//!     ui.global::<Theme>().set_dark(v.dark);
//!     ui.global::<Lang>().set_english(v.english);
//!     ui.global::<Motion>().set_reduced(true); // no half-finished entrances
//!     ui.set_page(0);
//!     ui.show()?;
//!     let png = out.join(v.file_name("main"));
//!     cino_ui::render::save(ui.window(), &png, &meta.with(v, 1280, 800, 1.0))?;
//! }
//! ```
//!
//! File names are `<screen>-<light|dark>-<vi|en>.png`, the names the web
//! kit's light/dark image pair expects.

use slint::platform::software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter, WindowEvent};
use slint::{PhysicalSize, PlatformError, Rgba8Pixel, SharedPixelBuffer};
use std::cell::RefCell;
use std::io;
use std::path::Path;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

/// One theme and language combination of a screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Variant {
    pub dark: bool,
    pub english: bool,
}

impl Variant {
    pub fn theme(self) -> &'static str {
        if self.dark { "dark" } else { "light" }
    }
    pub fn lang(self) -> &'static str {
        if self.english { "en" } else { "vi" }
    }
    /// `<screen>-<light|dark>-<vi|en>.png`.
    pub fn file_name(self, screen: &str) -> String {
        format!("{screen}-{}-{}.png", self.theme(), self.lang())
    }
}

/// Light and dark, Vietnamese and English: the four shots of a screen.
pub const VARIANTS: [Variant; 4] = [
    Variant { dark: false, english: false },
    Variant { dark: true, english: false },
    Variant { dark: false, english: true },
    Variant { dark: true, english: true },
];

thread_local! {
    static WINDOWS: RefCell<Vec<Weak<MinimalSoftwareWindow>>> = const { RefCell::new(Vec::new()) };
}

struct Headless {
    start: Instant,
}

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        WINDOWS.with(|w| {
            let mut w = w.borrow_mut();
            w.retain(|x| x.strong_count() > 0);
            w.push(Rc::downgrade(&window));
        });
        Ok(window)
    }
    fn duration_since_start(&self) -> Duration {
        self.start.elapsed()
    }
}

/// Installs the headless platform. Call once, before the first component
/// is created; a second call is a no-op. Fails if another platform (a
/// winit backend) is already in place.
pub fn init() -> Result<(), PlatformError> {
    thread_local!(static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if DONE.with(|d| d.get()) {
        return Ok(());
    }
    slint::platform::set_platform(Box::new(Headless { start: Instant::now() }))
        .map_err(|e| PlatformError::Other(e.to_string()))?;
    DONE.with(|d| d.set(true));
    Ok(())
}

fn adapter_of(window: &slint::Window) -> Option<Rc<MinimalSoftwareWindow>> {
    WINDOWS.with(|w| {
        w.borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .find(|a| std::ptr::eq(a.window(), window))
    })
}

/// Draws `window` at `width` x `height` logical pixels and `scale`. The
/// component must be shown. Timers and animations run for `settle` first
/// (300 ms is enough for the kit's entrances; 0 with `Motion.reduced`).
pub fn render(
    window: &slint::Window,
    width: u32,
    height: u32,
    scale: f32,
    settle: Duration,
) -> Result<SharedPixelBuffer<Rgba8Pixel>, PlatformError> {
    let adapter = adapter_of(window)
        .ok_or_else(|| PlatformError::Other("window not created by cino_ui::render (call init first)".into()))?;
    let pw = (width as f32 * scale).round() as u32;
    let ph = (height as f32 * scale).round() as u32;
    window.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: scale });
    adapter.set_size(PhysicalSize::new(pw, ph));
    let end = Instant::now() + settle;
    loop {
        slint::platform::update_timers_and_animations();
        if Instant::now() >= end {
            break;
        }
        std::thread::sleep(Duration::from_millis(16));
    }
    let mut buf = vec![PremultipliedRgbaColor::default(); (pw * ph) as usize];
    adapter.request_redraw();
    adapter.draw_if_needed(|r| {
        r.render(&mut buf, pw as usize);
    });
    let mut out = SharedPixelBuffer::<Rgba8Pixel>::new(pw, ph);
    for (o, p) in out.make_mut_slice().iter_mut().zip(buf.iter()) {
        *o = unpremultiply(*p);
    }
    Ok(out)
}

fn unpremultiply(p: PremultipliedRgbaColor) -> Rgba8Pixel {
    if p.alpha == 0 {
        return Rgba8Pixel { r: 0, g: 0, b: 0, a: 0 };
    }
    let f = |c: u8| ((c as u32 * 255 + p.alpha as u32 / 2) / p.alpha as u32).min(255) as u8;
    Rgba8Pixel { r: f(p.red), g: f(p.green), b: f(p.blue), a: p.alpha }
}

/// What the sidecar `<png>.json` records about a shot.
#[derive(Clone, Debug, Default)]
pub struct Meta {
    /// The app's name and version (`env!("CARGO_PKG_VERSION")`).
    pub app: String,
    pub app_version: String,
    /// The full commit the app was built from (CI: `GITHUB_SHA`).
    pub commit: String,
    pub screen: String,
    pub theme: String,
    pub lang: String,
    pub width: u32,
    pub height: u32,
    pub scale: f32,
}

impl Meta {
    /// A copy for one variant and size.
    pub fn with(&self, v: Variant, width: u32, height: u32, scale: f32) -> Meta {
        Meta { theme: v.theme().into(), lang: v.lang().into(), width, height, scale, ..self.clone() }
    }

    fn json(&self, png_sha256: &str) -> String {
        format!(
            "{{\n  \"capture\": \"render-software\",\n  \"app\": {},\n  \"app_version\": {},\n  \"commit\": {},\n  \"kit_version\": {},\n  \"screen\": {},\n  \"theme\": {},\n  \"lang\": {},\n  \"width\": {},\n  \"height\": {},\n  \"scale\": {},\n  \"png_sha256\": \"{}\"\n}}\n",
            quote(&self.app),
            quote(&self.app_version),
            quote(&self.commit),
            quote(crate::VERSION),
            quote(&self.screen),
            quote(&self.theme),
            quote(&self.lang),
            self.width,
            self.height,
            self.scale,
            png_sha256
        )
    }
}

fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Renders `window` with `meta`'s size and scale, writes the PNG to `path`
/// and the sidecar to `<path>.json`. Settles for 300 ms first.
pub fn save(window: &slint::Window, path: &Path, meta: &Meta) -> io::Result<()> {
    let buf = render(window, meta.width, meta.height, meta.scale, Duration::from_millis(300))
        .map_err(|e| io::Error::other(e.to_string()))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let png = encode_png(&buf);
    std::fs::write(path, &png)?;
    let mut side = path.as_os_str().to_owned();
    side.push(".json");
    std::fs::write(side, meta.json(&hex(&sha256(&png))))
}

/// PNG bytes (RGBA, 8 bit, compressed).
pub fn encode_png(buf: &SharedPixelBuffer<Rgba8Pixel>) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, buf.width(), buf.height());
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::High);
        let mut w = enc.write_header().expect("PNG header to memory");
        w.write_image_data(buf.as_bytes()).expect("PNG data to memory");
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// SHA-256 (FIPS 180-4), for the sidecar's `png_sha256`.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for (a, b) in h.iter_mut().zip(v) {
            *a = a.wrapping_add(b);
        }
    }
    let mut out = [0u8; 32];
    for (i, x) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&x.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_answers() {
        assert_eq!(hex(&sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(&sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let long = vec![b'a'; 1000];
        assert_eq!(hex(&sha256(&long)), "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3");
    }

    #[test]
    fn variant_names() {
        let names: Vec<String> = VARIANTS.iter().map(|v| v.file_name("main")).collect();
        assert_eq!(names, ["main-light-vi.png", "main-dark-vi.png", "main-light-en.png", "main-dark-en.png"]);
    }

    #[test]
    fn png_is_well_formed() {
        let buf = SharedPixelBuffer::<Rgba8Pixel>::new(3, 2);
        let png = encode_png(&buf);
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[12..16], b"IHDR");
        assert!(png.ends_with(&[0xae, 0x42, 0x60, 0x82]), "IEND crc");
    }

    #[test]
    fn sidecar_escapes_text() {
        let m = Meta { app: "A \"b\"".into(), ..Default::default() };
        assert!(m.json("00").contains("\"app\": \"A \\\"b\\\"\""));
    }
}
