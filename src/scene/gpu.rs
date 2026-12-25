//! The same scenes on the graphics card, beside Slint's FemtoVG renderer. The CPU
//! versions beside it are the fallback.

use super::art::{slot, washi, Picture};
use super::cpu::Pictures;
use super::lens::Piece;
use super::mark::Mark;
use super::story::{frame, Layer, Mode, Op, Pose, RING};
use super::{crystal, fold, ribbon, HEIGHT, WIDTH};
use crate::gpu::{image, pass, view, Blend, Card, Soon};
use slint::wgpu_30::wgpu::*;
use std::sync::Arc;

/// Draws into a texture of its own, which Slint shows as an image.
pub struct Gpu {
    card: Card,
    layer: Soon,
    flat: Soon,
    fold: Soon,
    ribbon: Soon,
    crystal: Soon,
    lens: Soon,
    before: Soon,
    linear: Sampler,
    tiled: Sampler,
    /// The scene, and a copy of it for glass to look at.
    target: Option<[Texture; 2]>,
    kept: Option<Texture>,
    washi: Option<TextureView>,
    pictures: [Option<Uploaded>; slot::COUNT],
}

/// A picture on the card, and the one it was made from.
struct Uploaded {
    of: Arc<Picture>,
    image: TextureView,
    when: Option<TextureView>,
}

/// A part of the window that still shows what was there before a change of theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reveal {
    pub middle: [f32; 2],
    /// How far the new picture has come, in logical pixels.
    pub radius: f32,
}

/// One thing after the other, as the card is told.
enum Step {
    Draw { program: Soon, group: BindGroup, corners: Option<Buffer>, count: u32 },
    /// Glass reads what was there before it.
    Copy,
}

const WINDOW: [f32; 4] = [0.0, 0.0, WIDTH, HEIGHT];
const RIBBON_FLOATS: usize = 9;

impl Gpu {
    /// Call it with what a rendering notifier is given. `None` when the renderer has no
    /// card we can draw with. It can draw once [`Gpu::ready`] says so.
    pub fn new(api: &slint::GraphicsAPI) -> Option<Self> {
        Card::of(api).map(Self::on)
    }

    fn on(card: Card) -> Self {
        let program = |name, source: &str, corners| card.program(name, source.into(), corners, Blend::Layer);
        Self {
            layer: program("layer", include_str!("shaders/layer.wgsl"), &[]),
            flat: program("flat", include_str!("shaders/flat.wgsl"), &[2, 4]),
            fold: program("fold", include_str!("shaders/fold.wgsl"), &[2, 3, 2, 4, 3]),
            ribbon: program("ribbon", include_str!("shaders/ribbon.wgsl"), &[2, 3, 4]),
            crystal: program("crystal", include_str!("shaders/crystal.wgsl"), &[2, 3, 3, 3, 3, 2]),
            lens: program("lens", include_str!("shaders/lens.wgsl"), &[]),
            before: program("before", include_str!("shaders/before.wgsl"), &[]),
            linear: card.sampler(AddressMode::ClampToEdge),
            tiled: card.sampler(AddressMode::Repeat),
            target: None,
            kept: None,
            washi: None,
            pictures: [const { None }; slot::COUNT],
            card,
        }
    }

    /// Whether it can draw: `None` until that is known.
    pub fn ready(&self) -> Option<bool> {
        let all = [&self.layer, &self.flat, &self.fold, &self.ribbon, &self.crystal, &self.lens, &self.before];
        all.iter().try_fold(true, |well, p| p.get().map(|p| well && p.is_some()))
    }

    /// Keeps what is shown now, for the next change of theme.
    pub fn keep(&mut self) {
        if let Some([shown, _]) = self.target.take() {
            self.kept = Some(shown);
        }
    }

    /// Draws one picture of `size` physical pixels.
    pub fn draw(&mut self, size: [u32; 2], pose: &Pose, pictures: &Pictures, mark: &Mark, reveal: Option<Reveal>) -> Option<slint::Image> {
        if self.target.as_ref().is_none_or(|[t, _]| [t.width(), t.height()] != size) {
            self.target = Some([self.card.picture(size)?, self.card.picture(size)?]);
        }
        let [target, behind] = self.target.clone()?;
        let mut steps = Vec::new();
        let scene = frame(pose, mark);
        for op in &scene.ops {
            match op {
                Op::Layer(l) => steps.extend(self.layer(l, pictures, scene.ring)),
                Op::Shapes(s) => steps.extend(self.corners(&self.flat, &[], s.corners.as_flattened(), 6, &[])),
                Op::Fold(corners, alpha) => {
                    let card = &self.card;
                    let paper = self.washi.get_or_insert_with(|| grey(card, [fold::TILE as u32; 2], washi())).clone();
                    let how = [pose.dark as u8 as f32, *alpha, 0.0, 0.0];
                    let parts = [BindingResource::TextureView(&paper), BindingResource::Sampler(&self.tiled)];
                    steps.extend(self.corners(&self.fold, &how, corners.as_flattened(), 14, &parts));
                }
                Op::Stream(stream) => {
                    steps.extend(self.ribbon(stream));
                    let how = [stream.lamp, stream.dark as u8 as f32, 0.0, 0.0];
                    steps.extend(self.corners(&self.crystal, &how, crystal::mesh(stream).as_flattened(), 16, &[]));
                }
                Op::Lens(pieces) => {
                    let behind = view(&behind);
                    for piece in pieces.iter().filter(|p| p.alpha > 0.002) {
                        steps.push(Step::Copy);
                        steps.extend(self.piece(piece, pose.dark, &behind));
                    }
                }
            }
        }
        match (reveal, &self.kept) {
            (Some(reveal), Some(kept)) => {
                let [x, y] = reveal.middle;
                let parts = [BindingResource::TextureView(&view(kept)), BindingResource::Sampler(&self.linear)];
                steps.extend(self.sheet(&self.before, &[x, y, reveal.radius, 26.0], &parts));
            }
            _ => self.kept = None,
        }
        self.play(&steps, &target, &behind);
        Some(image(&target))
    }

    fn play(&self, steps: &[Step], target: &Texture, behind: &Texture) {
        let mut encoder = self.card.device.create_command_encoder(&CommandEncoderDescriptor::default());
        let to = view(target);
        for (i, steps) in steps.split(|s| matches!(s, Step::Copy)).enumerate() {
            if i > 0 {
                encoder.copy_texture_to_texture(target.as_image_copy(), behind.as_image_copy(), target.size());
            }
            let mut pass = pass(&mut encoder, &to, i == 0);
            for step in steps {
                let Step::Draw { program, group, corners, count } = step else { continue };
                let Some(Some(program)) = program.get() else { continue };
                pass.set_pipeline(program);
                pass.set_bind_group(0, group, &[]);
                if let Some(corners) = corners {
                    pass.set_vertex_buffer(0, corners.slice(..));
                }
                pass.draw(0..*count, 0..1);
            }
        }
        self.card.queue.submit([encoder.finish()]);
    }

    fn group(&self, program: &Soon, how: &[f32], parts: &[BindingResource]) -> Option<BindGroup> {
        let numbers = self.card.numbers(&[&WINDOW, how].concat(), BufferUsages::UNIFORM);
        let mut all = vec![numbers.as_entire_binding()];
        all.extend_from_slice(parts);
        Some(self.card.group(program.get()??, &all))
    }

    /// `program` over the whole window.
    fn sheet(&self, program: &Soon, how: &[f32], parts: &[BindingResource]) -> Option<Step> {
        Some(Step::Draw { program: program.clone(), group: self.group(program, how, parts)?, corners: None, count: 3 })
    }

    /// `program` over triangles, whose corners have `floats` numbers each.
    fn corners(&self, program: &Soon, how: &[f32], data: &[f32], floats: usize, parts: &[BindingResource]) -> Option<Step> {
        if data.is_empty() {
            return None;
        }
        let group = self.group(program, how, parts)?;
        let corners = Some(self.card.numbers(data, BufferUsages::VERTEX));
        Some(Step::Draw { program: program.clone(), group, corners, count: (data.len() / floats) as u32 })
    }

    fn layer(&mut self, l: &Layer, pictures: &Pictures, ring: f32) -> Option<Step> {
        let picture = pictures.0[l.slot].as_ref()?;
        if l.alpha <= 0.002 || l.reach <= 0.0 || l.size <= 0.0 {
            return None;
        }
        let here = &mut self.pictures[l.slot];
        if here.as_ref().is_none_or(|u| !Arc::ptr_eq(&u.of, picture)) {
            *here = Some(Uploaded::new(&self.card, picture));
        }
        let up = self.pictures[l.slot].as_ref()?;
        let (how, wide) = match l.mode {
            _ if up.when.is_none() => (0.0, 1.0),
            Mode::Plain => (0.0, 1.0),
            Mode::Glaze => (1.0, 0.07),
            Mode::Ink => (2.0, 0.16),
            Mode::Reveal => (3.0, 0.05),
            Mode::Polish => (4.0, 0.13),
            Mode::Glow => (3.0, 0.40),
        };
        let numbers = [
            l.area,
            [l.by[0], l.by[1], l.pivot[0], l.pivot[1]],
            [l.turn, l.size, l.alpha, l.reach],
            [l.fold, l.sky as u8 as f32, how, wide],
            [RING[0], RING[1], ring, l.ring],
            [l.sweep[0], l.sweep[1], l.bob[0], l.bob[1]],
        ];
        let when = up.when.as_ref().unwrap_or(&up.image);
        let parts = [BindingResource::TextureView(&up.image), BindingResource::Sampler(&self.linear), BindingResource::TextureView(when)];
        self.sheet(&self.layer, numbers.as_flattened(), &parts)
    }

    fn ribbon(&self, pose: &ribbon::Pose) -> Option<Step> {
        let mut data: Vec<f32> = Vec::with_capacity(8000 * 6 * RIBBON_FLOATS);
        let mut put = |quad: &[ribbon::Vertex; 4], kind: f32| {
            for i in [0, 1, 2, 1, 3, 2] {
                data.extend_from_slice(&quad[i]);
                data.push(kind);
            }
        };
        for quad in ribbon::glow(pose) {
            put(&quad, -1.0);
        }
        for quad in ribbon::mesh(pose) {
            put(&quad.corners, 1.0);
        }
        let ring = if pose.ring > 0.0 { 0.25 + pose.ring * 0.8 } else { -9.0 };
        self.corners(&self.ribbon, &[pose.lamp, pose.dark as u8 as f32, ring, 0.0], &data, RIBBON_FLOATS, &[])
    }

    fn piece(&self, piece: &Piece, dark: bool, behind: &TextureView) -> Option<Step> {
        let ([ax, ay], [bx, by], [r, g, b]) = (piece.from, piece.to, piece.tint);
        let numbers = [
            [ax, ay, bx, by],
            [piece.radius, piece.above, piece.below, 0.0],
            [r, g, b, 1.0],
            [dark as u8 as f32, piece.alpha, piece.fill, piece.flash],
        ];
        let parts = [BindingResource::TextureView(behind), BindingResource::Sampler(&self.linear)];
        self.sheet(&self.lens, numbers.as_flattened(), &parts)
    }

    /// Frees the pictures; the next draw sends what it needs again.
    pub fn forget(&mut self) {
        self.pictures = [const { None }; slot::COUNT];
    }
}

impl Uploaded {
    fn new(card: &Card, picture: &Arc<Picture>) -> Self {
        let c = &picture.image;
        let size = [c.width as u32, c.height as u32];
        let image = card.texture(size, TextureFormat::Rgba8Unorm, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST);
        card.fill(&image, c.pixels.as_flattened(), size);
        let when = picture.when.as_ref().map(|w| grey(card, [w.width as u32, w.height as u32], &w.values));
        Self { of: picture.clone(), image: view(&image), when }
    }
}

/// A map of one channel.
fn grey(card: &Card, size: [u32; 2], values: &[u8]) -> TextureView {
    let map = card.texture(size, TextureFormat::R8Unorm, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST);
    card.fill(&map, values, size);
    view(&map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_takes_every_program_of_the_scenes() {
        let Some(card) = crate::gpu::tests::card() else { return };
        let gpu = Gpu::on(card);
        for program in [&gpu.layer, &gpu.flat, &gpu.fold, &gpu.ribbon, &gpu.crystal, &gpu.lens, &gpu.before] {
            program.wait();
        }
        assert_eq!(gpu.ready(), Some(true));
    }
}
