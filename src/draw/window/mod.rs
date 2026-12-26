//! A whole window in one picture on the graphics card: the ground, then cards, keys and
//! pictures in the order they are given. Each piece of glass bends what was drawn before
//! it, so a card really lies over the scene at the foot of the window and a key over the
//! card.
//!
//! The shell lays the texture under its text and draws again only when something changed.
//! Glass and paper are worked out on the card. The other materials come as pictures from
//! [`surface`], kept as long as they are in use, so the same call works for all seven.
//!
//! What is behind the window itself cannot be bent: the system never gives an app that
//! picture. [`Ground::Clear`] lets it show through instead.

use super::gpu::{bytes, pass, view, Blend, Card, Soon, PICTURE};
use super::material::{fibres, ground, rule, surface, Kind, Part, Surface, PAD};
use super::Pixels;
use std::collections::HashMap;
use wgpu::*;

/// What lies under everything.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ground {
    /// Nothing: the shell has a ground of its own.
    None,
    Solid,
    /// Glass only, others are solid: the desktop shows through, from 0 not at all over 0.5
    /// as the kit has it to 1. The window needs a see-through backdrop for it.
    Clear(f32),
}

/// One window. Lengths are logical pixels.
#[derive(Clone, Copy)]
pub struct Window<'a> {
    pub kind: Kind,
    pub dark: bool,
    pub width: f32,
    pub height: f32,
    /// Physical pixels in a logical one.
    pub scale: f32,
    pub ground: Ground,
    /// From the lowest to the one on top.
    pub items: &'a [Item<'a>],
}

/// One thing in the window.
#[derive(Clone, Copy)]
pub struct Item<'a> {
    /// Its upper left corner, without the shadow. It is moved to a whole pixel.
    pub at: [f32; 2],
    /// 0 not there, 1 all there.
    pub alpha: f32,
    pub what: What<'a>,
}

#[derive(Clone, Copy)]
pub enum What<'a> {
    /// `kind` and `dark` are those of the window.
    Surface(Surface),
    /// The line between two rows, 4 logical pixels tall.
    Rule { width: f32, seed: u32 },
    /// A picture on the same card, with colours multiplied by their cover: from
    /// `scene::gpu`, `live::gpu`, or the app's own.
    Picture { texture: &'a Texture, size: [f32; 2] },
}

/// Pictures from the CPU that are kept, in bytes.
const KEEP: usize = 24 << 20;

/// What a picture from the CPU was made for.
#[derive(Clone, Copy, PartialEq)]
enum Made {
    Ground(Kind, bool, [u32; 2]),
    Surface(Surface),
    Rule(Kind, bool, u32, u32),
}

struct Kept {
    made: Made,
    scale: f32,
    texture: Texture,
    /// The last picture of the window it was in.
    used: u64,
}

impl Kept {
    fn bytes(&self) -> usize {
        self.texture.width() as usize * self.texture.height() as usize * 4
    }
    /// It was a step on the way and will hardly be asked for again.
    fn passing(&self) -> bool {
        let between = |v: f32| v > 0. && v < 1.;
        matches!(self.made, Made::Surface(q) if q.part == Part::Key && (between(q.on) || between(q.press) || q.glow > 0.))
    }
}

/// The programs of one material.
struct Programs {
    ground: Soon,
    /// What glass bends: first room is made for it, then it is put there.
    bends: Option<[Soon; 2]>,
    lay: Soon,
}

/// Which numbers the ground was drawn with.
type Grounded = (Kind, bool, [u32; 2], u32, u32);

pub struct Painter {
    card: Card,
    programs: HashMap<Kind, Programs>,
    picture: Soon,
    linear: Sampler,
    fibres: Option<TextureView>,
    /// The window, and a copy of it for glass to look at.
    target: Option<[Texture; 2]>,
    /// The ground alone, for as long as it stays the same.
    ground: Option<(Grounded, Texture)>,
    kept: Vec<Kept>,
    turn: u64,
}

/// Several things that do not lie on one another, as far as glass is concerned.
enum Lay {
    /// From one number up to another in the list of items for the card.
    Pieces(u32, u32),
    Picture(BindGroup),
}

impl Painter {
    pub fn on(card: Card) -> Self {
        Self {
            picture: card.program("picture", include_str!("picture.wgsl").into(), &[], Blend::Layer),
            linear: card.sampler(AddressMode::ClampToEdge),
            programs: HashMap::new(),
            fibres: None,
            target: None,
            ground: None,
            kept: Vec::new(),
            turn: 0,
            card,
        }
    }

    /// Whether it can draw this material: `None` until that is known. Ask before a change of
    /// theme, and the programs are ready when it comes.
    pub fn ready(&mut self, kind: Kind) -> Option<bool> {
        let picture = self.picture.get()?.is_some();
        let Some(own) = source(kind) else { return Some(picture) };
        let card = &self.card;
        let p = self.programs.entry(kind).or_insert_with(|| {
            let program = |stage: u8, blend| card.program("window", format!("const S = {stage}u;\n{}{own}", include_str!("common.wgsl")), &[], blend);
            Programs {
                ground: program(0, Blend::Over),
                bends: (kind == Kind::Glass).then(|| [program(1, Blend::Room), program(2, Blend::Add)]),
                lay: program(3, Blend::Layer),
            }
        });
        let all = [&p.ground, &p.lay].into_iter().chain(p.bends.iter().flatten());
        all.map(|p| p.get()).try_fold(picture, |well, p| Some(p?.is_some() && well))
    }

    /// Draws the window. `None` while [`Painter::ready`] does not say yes, and when the card
    /// has no room for that size. The texture is the same one each time, until the size changes.
    pub fn draw(&mut self, window: &Window) -> Option<Texture> {
        if self.ready(window.kind) != Some(true) {
            return None;
        }
        let s = window.scale.clamp(0.5, 4.);
        let size = [window.width, window.height].map(|l| (l * s).round() as u32);
        if self.target.as_ref().is_none_or(|[t, _]| [t.width(), t.height()] != size) {
            self.target = Some([self.card.picture(size)?, self.card.picture(size)?]);
        }
        let [target, behind] = self.target.clone()?;
        self.turn += 1;
        let own = source(window.kind).is_some();
        // Here and not with the ground, for a window without one has paper to draw too.
        if self.fibres.is_none() && window.kind == Kind::Paper {
            self.fibres = Some(self.fibres());
        }

        // First what the card has to be told: the numbers of its own pieces, and pictures.
        let mut pieces: Vec<f32> = Vec::new();
        let mut layers: Vec<Vec<Lay>> = vec![Vec::new()];
        let mut under: Vec<[f32; 4]> = Vec::new();
        for item in window.items.iter().filter(|i| i.alpha > 0.002) {
            let at = item.at.map(|v| (v * s).round() / s);
            let [w, h] = match item.what {
                What::Surface(q) => [q.width, q.height],
                What::Rule { width, .. } => [width, 4.],
                What::Picture { size, .. } => size,
            };
            let place = [at[0], at[1], at[0] + w, at[1] + h];
            let touches = |b: &[f32; 4]| b[0] < place[2] && place[0] < b[2] && b[1] < place[3] && place[1] < b[3];
            let glass = window.kind == Kind::Glass && matches!(item.what, What::Surface(q) if matches!(q.part, Part::Key | Part::Card));
            if glass && under.iter().any(touches) {
                layers.push(Vec::new());
                under.clear();
            }
            under.push(place);
            let layer = layers.last_mut()?;
            match item.what {
                What::Surface(q) if own && q.part != Part::Scene => {
                    let n = (pieces.len() / PIECE) as u32;
                    pieces.extend(piece(&q, at, item.alpha));
                    match layer.last_mut() {
                        Some(Lay::Pieces(_, to)) => *to = n + 1,
                        _ => layer.push(Lay::Pieces(n, n + 1)),
                    }
                }
                What::Surface(q) => {
                    if q.width > 0. && q.height > 0. {
                        let q = Surface { kind: window.kind, dark: window.dark, ..q };
                        let texture = self.keep(Made::Surface(q), s);
                        layer.extend(self.lay(&texture, [at[0] - PAD, at[1] - PAD], None, s, size, item.alpha, false));
                    }
                }
                What::Rule { width, seed } => {
                    if width > 0. {
                        let texture = self.keep(Made::Rule(window.kind, window.dark, width.to_bits(), seed), s);
                        layer.extend(self.lay(&texture, at, None, s, size, item.alpha, false));
                    }
                }
                What::Picture { texture, size: wide } => layer.extend(self.lay(texture, at, Some(wide), s, size, item.alpha, true)),
            }
        }
        if pieces.is_empty() {
            pieces.resize(PIECE, 0.);
        }
        let ground = self.under(window, s, size);

        // Then all of it in one go.
        let programs = self.programs.get(&window.kind);
        let numbers = own.then(|| {
            let how = self.card.numbers(&how(window, s, size), BufferUsages::UNIFORM);
            (how, self.card.numbers(&pieces, BufferUsages::STORAGE))
        });
        let seen = view(&behind);
        let group = |program: &RenderPipeline| {
            let (how, pieces) = numbers.as_ref()?;
            Some(self.group(program, window.kind, how, pieces, &seen))
        };
        let mut encoder = self.card.device.create_command_encoder(&CommandEncoderDescriptor::default());
        if let Some(ground) = &ground {
            encoder.copy_texture_to_texture(ground.as_image_copy(), target.as_image_copy(), target.size());
        }
        let to = view(&target);
        for (i, layer) in layers.iter().enumerate() {
            let bends = programs.and_then(|p| p.bends.as_ref()).filter(|_| layer.iter().any(|l| matches!(l, Lay::Pieces(..))));
            let empty = i == 0 && ground.is_none();
            if bends.is_some() {
                if empty {
                    pass(&mut encoder, &to, true);
                }
                encoder.copy_texture_to_texture(target.as_image_copy(), behind.as_image_copy(), target.size());
            }
            let mut pass = pass(&mut encoder, &to, empty);
            for program in bends.into_iter().flatten() {
                let program = program.get()??;
                pass.set_pipeline(program);
                pass.set_bind_group(0, &group(program)?, &[]);
                for lay in layer {
                    if let Lay::Pieces(from, to) = lay {
                        pass.draw(0..6, *from..*to);
                    }
                }
            }
            for lay in layer {
                match lay {
                    Lay::Pieces(from, to) => {
                        let program = programs?.lay.get()??;
                        pass.set_pipeline(program);
                        pass.set_bind_group(0, &group(program)?, &[]);
                        pass.draw(0..6, *from..*to);
                    }
                    Lay::Picture(group) => {
                        pass.set_pipeline(self.picture.get()??);
                        pass.set_bind_group(0, group, &[]);
                        pass.draw(0..6, 0..1);
                    }
                }
            }
        }
        self.card.queue.submit([encoder.finish()]);
        self.tidy();
        Some(target)
    }

    /// Lets go of all pictures, as when the window closes. The programs stay.
    pub fn forget(&mut self) {
        (self.target, self.ground, self.fibres) = (None, None, None);
        self.kept.clear();
    }

    /// The ground by itself. It is the same in most frames, so it is drawn once.
    fn under(&mut self, window: &Window, s: f32, size: [u32; 2]) -> Option<Texture> {
        let clear = match window.ground {
            Ground::None => return None,
            Ground::Clear(c) if window.kind == Kind::Glass => c.clamp(0., 1.),
            _ => 0.,
        };
        let Some(program) = self.programs.get(&window.kind).map(|p| p.ground.clone()) else {
            return Some(self.keep(Made::Ground(window.kind, window.dark, [window.width, window.height].map(f32::to_bits)), s));
        };
        let is = (window.kind, window.dark, size, s.to_bits(), clear.to_bits());
        if self.ground.as_ref().is_none_or(|g| g.0 != is) {
            let to = self.card.picture(size)?;
            let how = self.card.numbers(&how(window, s, size), BufferUsages::UNIFORM);
            let none = self.card.numbers(&[0.; PIECE], BufferUsages::STORAGE);
            let program = program.get()??;
            // It looks at nothing, but its program has a place for that.
            let [_, behind] = self.target.as_ref()?;
            let group = self.group(program, window.kind, &how, &none, &view(behind));
            let mut encoder = self.card.device.create_command_encoder(&CommandEncoderDescriptor::default());
            let on = view(&to);
            let mut pass = pass(&mut encoder, &on, true);
            pass.set_pipeline(program);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..6, 0..1);
            drop(pass);
            self.card.queue.submit([encoder.finish()]);
            self.ground = Some((is, to));
        }
        self.ground.as_ref().map(|g| g.1.clone())
    }

    fn fibres(&self) -> TextureView {
        let map = self.card.texture([512; 2], TextureFormat::R32Float, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST);
        self.card.fill(&map, bytes(&fibres().0), [512; 2]);
        view(&map)
    }

    fn group(&self, program: &RenderPipeline, kind: Kind, how: &Buffer, pieces: &Buffer, behind: &TextureView) -> BindGroup {
        let mut parts = vec![how.as_entire_binding(), pieces.as_entire_binding()];
        match (&self.fibres, kind) {
            (Some(fibres), Kind::Paper) => parts.push(BindingResource::TextureView(fibres)),
            _ => parts.extend([BindingResource::TextureView(behind), BindingResource::Sampler(&self.linear)]),
        }
        self.card.group(program, &parts)
    }

    /// A picture in its place; without a size of its own it keeps its pixels.
    #[allow(clippy::too_many_arguments)]
    fn lay(&self, texture: &Texture, at: [f32; 2], wide: Option<[f32; 2]>, s: f32, window: [u32; 2], alpha: f32, covered: bool) -> Option<Lay> {
        let size = wide.map_or([texture.width() as f32, texture.height() as f32], |w| w.map(|v| v * s));
        let numbers = [(at[0] * s).round(), (at[1] * s).round(), size[0], size[1], window[0] as f32, window[1] as f32, alpha.min(1.), f32::from(covered)];
        let numbers = self.card.numbers(&numbers, BufferUsages::UNIFORM);
        let parts = [numbers.as_entire_binding(), BindingResource::TextureView(&view(texture)), BindingResource::Sampler(&self.linear)];
        Some(Lay::Picture(self.card.group(self.picture.get()??, &parts)))
    }

    /// The picture of the CPU for this, painted when it is not there yet.
    fn keep(&mut self, made: Made, s: f32) -> Texture {
        let turn = self.turn;
        if let Some(k) = self.kept.iter_mut().find(|k| k.made == made && k.scale == s) {
            k.used = turn;
            return k.texture.clone();
        }
        let picture: Pixels = match made {
            Made::Ground(kind, dark, [w, h]) => ground(kind, f32::from_bits(w), f32::from_bits(h), dark, s),
            Made::Surface(q) => surface(&q, s),
            Made::Rule(kind, dark, width, seed) => rule(kind, f32::from_bits(width), dark, seed, s),
        };
        let size = [picture.width, picture.height];
        let texture = self.card.texture(size, PICTURE, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::COPY_SRC);
        self.card.fill(&texture, picture.data.as_flattened(), size);
        self.kept.push(Kept { made, scale: s, texture: texture.clone(), used: turn });
        texture
    }

    /// Lets go of steps that are over, and of the oldest when it is too much.
    fn tidy(&mut self) {
        let turn = self.turn;
        self.kept.retain(|k| k.used == turn || !k.passing());
        let mut bytes: usize = self.kept.iter().map(Kept::bytes).sum();
        self.kept.sort_by_key(|k| k.used);
        self.kept.retain(|k| {
            let go = bytes > KEEP && k.used != turn;
            bytes -= if go { k.bytes() } else { 0 };
            !go
        });
    }
}

/// The program of a material that is worked out on the card.
fn source(kind: Kind) -> Option<&'static str> {
    match kind {
        Kind::Glass => Some(include_str!("glass.wgsl")),
        Kind::Paper => Some(include_str!("paper.wgsl")),
        _ => None,
    }
}

/// How much of the desktop a ground and a card on it hide, so that text on the card keeps
/// 4.5:1 over any desktop. The same as `Material.ground-cover` and `card-cover` in Slint.
fn cover(dark: bool, clarity: f32) -> [f32; 2] {
    let half = if dark { 0.70 } else { 0.66 };
    let c = clarity.clamp(0., 1.);
    let ground = if c <= 0.5 { 1. - (1. - half) * 2. * c } else { half - (half - 0.48) * (2. * c - 1.) };
    [ground, (1. - (1. - half) / (1. - ground.min(0.99))).max(0.)]
}

/// `Window` of the program.
fn how(window: &Window, s: f32, size: [u32; 2]) -> [f32; 8] {
    let (clear, [ground, card]) = match window.ground {
        Ground::Clear(c) => (1., cover(window.dark, c)),
        _ => (0., [1., 0.]),
    };
    [size[0] as f32, size[1] as f32, s, f32::from(window.dark), clear, ground, card, 0.]
}

/// Numbers of one `Item` of the program.
const PIECE: usize = 16;
fn piece(q: &Surface, at: [f32; 2], alpha: f32) -> [f32; PIECE] {
    let part = match q.part {
        Part::Key => 0,
        Part::Card => 1,
        Part::Well => 2,
        Part::Scene => 3,
        Part::Frame => 4,
    };
    let [r, g, b] = q.accent.map(|v| f32::from(v) / 255.);
    let whole = f32::from_bits; // the program reads these two as whole numbers
    [
        at[0], at[1], q.width, q.height, q.radius, q.on, q.press, q.glow, q.touch.0, q.touch.1,
        whole(part), whole(q.seed), r, g, b, alpha.min(1.),
    ]
}

#[cfg(test)]
mod tests;
