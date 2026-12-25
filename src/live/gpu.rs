//! Draws a chart and the drop of glass into textures on the graphics card, beside
//! Slint's FemtoVG renderer.

use super::drop::{ring, Droplet, WAVE};
use super::{Shown, MARGIN, ROWS, WIDE};
use crate::gpu::{bytes, pass, view, Blend, Card, Soon, PICTURE};
use slint::wgpu_30::wgpu::*;
use slint::{Rgba8Pixel, SharedPixelBuffer};
use std::collections::HashMap;

pub(crate) struct Painter {
    card: Card,
    programs: HashMap<(u8, u8), Soon>,
    data: Vec<[f32; 4]>,
    rows: Texture,
    drop: Soon,
    linear: Sampler,
    /// The window without its drop.
    under: Option<Texture>,
    lens: Option<Texture>,
}

/// How a drawing went.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Drew {
    Yes,
    /// The program is not ready yet: ask again soon.
    Later,
    /// This card can not.
    No,
}

impl Painter {
    pub fn new(card: Card) -> Self {
        let rows = card.texture([WIDE as u32, ROWS as u32], TextureFormat::Rgba32Float, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST);
        let drop = card.program("drop", include_str!("drop.wgsl").into(), &[], Blend::Over);
        let linear = card.sampler(AddressMode::ClampToEdge);
        Self { programs: HashMap::new(), data: vec![[0.0; 4]; WIDE * ROWS], rows, drop, linear, under: None, lens: None, card }
    }

    fn program(&mut self, material: u8, page: u8) -> Soon {
        let card = &self.card;
        let make = || card.program("chart", format!("const M = {material};\nconst P = {page};\n{}", include_str!("live.wgsl")), &[], Blend::Over);
        self.programs.entry((material, page)).or_insert_with(make).clone()
    }

    /// Draws `shown` into `target`, made or resized as needed.
    pub fn draw(&mut self, shown: &Shown, target: &mut Option<Texture>) -> Drew {
        let f = &shown.frame;
        let program = self.program(f.kind as u8, shown.page());
        let program = match program.get() {
            Some(Some(program)) => program,
            Some(None) => return Drew::No,
            None => return Drew::Later,
        };
        let size = f.size.map(|s| ((s + 2.0 * MARGIN) * f.scale).round() as u32);
        if target.as_ref().is_none_or(|t| [t.width(), t.height()] != size) {
            *target = self.card.picture(size);
        }
        let Some(target) = target else { return Drew::No };
        shown.pack(&mut self.data);
        self.card.fill(&self.rows, bytes(self.data.as_flattened()), [WIDE as u32, ROWS as u32]);
        let [boxes, bands] = shown.counts();
        let mut u = vec![f.size[0], f.size[1], 0.0, 0.0];
        u.extend([f.scale, shown.time, f32::from(f.dark), MARGIN]);
        u.extend([boxes as f32, bands as f32, 0.0, 0.0]);
        u.extend([f.pointer[0], f.pointer[1], shown.hover, shown.press]);
        u.extend(shown.touched());
        u.extend(shown.area());
        u.extend(f.tones.iter().flat_map(|[r, g, b]| [*r, *g, *b, 1.0]));
        let u = self.card.numbers(&u, BufferUsages::UNIFORM);
        let rows = view(&self.rows);
        self.sheet(program, &[u.as_entire_binding(), BindingResource::TextureView(&rows)], target);
        Drew::Yes
    }

    /// Fills the whole of `target` with what `program` makes of `parts`.
    fn sheet(&self, program: &RenderPipeline, parts: &[BindingResource], target: &Texture) {
        let group = self.card.group(program, parts);
        let mut encoder = self.card.device.create_command_encoder(&CommandEncoderDescriptor::default());
        let to = view(target);
        let mut pass = pass(&mut encoder, &to, true);
        pass.set_pipeline(program);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        self.card.queue.submit([encoder.finish()]);
    }

    /// The program for the drop is ready.
    pub fn bends(&self) -> bool {
        matches!(self.drop.get(), Some(Some(_)))
    }

    /// It is not known yet whether it will be.
    pub fn waits(&self) -> bool {
        self.drop.get().is_none()
    }

    /// Takes in what the drop lies over: the window without it.
    pub fn look(&mut self, window: &SharedPixelBuffer<Rgba8Pixel>) {
        let size = [window.width(), window.height()];
        if self.under.as_ref().is_none_or(|t| [t.width(), t.height()] != size) {
            self.under = self.card.picture(size);
        }
        if let Some(under) = &self.under {
            self.card.fill(under, window.as_bytes(), size);
        }
    }

    pub fn forget(&mut self) {
        (self.under, self.lens) = (None, None);
    }

    /// The drop over what `look` took in, and where it goes: x, y, width and height in
    /// logical pixels.
    pub fn lens(&mut self, drop: &Droplet, scale: f32) -> Option<(&Texture, [f32; 4])> {
        let program = self.drop.get()??;
        let under = self.under.as_ref()?;
        let whole = [under.width(), under.height()];
        let [x0, y0, x1, y1] = drop.reach().map(|v| v * scale);
        let from = [x0, y0].map(|v| v.floor().max(0.0));
        let to = [x1.ceil().min(whole[0] as f32), y1.ceil().min(whole[1] as f32)];
        if (0..2).any(|i| to[i] - from[i] < 1.0) {
            return None;
        }
        // It only grows, so a moving drop does not ask for memory in each frame.
        let had = self.lens.as_ref().map_or([0; 2], |t| [t.width(), t.height()]);
        let need = [0, 1].map(|i| had[i].max(((to[i] - from[i]) as u32).div_ceil(64) * 64));
        if need != had {
            self.lens = Some(self.card.texture(need, PICTURE, TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT));
        }
        let at = |[x, y]: [f32; 2]| [x * scale - from[0], y * scale - from[1]];
        let [cx, cy, w, h] = drop.shape();
        let ([mx, my], [tx, ty]) = (at([cx, cy]), at(drop.tail()));
        let mut u = vec![from[0], from[1], whole[0] as f32, whole[1] as f32];
        u.extend([mx, my, w * scale, h * scale]);
        u.extend([tx, ty, drop.radius() * scale, drop.lift]);
        u.extend([scale, f32::from(drop.place.dark), f32::from(drop.place.id != 0), 0.0]);
        u.extend(drop.wave.map_or([0.0; 8], |w| {
            let ([wx, wy], b) = (at(w.from), w.inside);
            let ([left, top], [right, low]) = (at([b[0], b[1]]), at([b[0] + b[2], b[1] + b[3]]));
            [wx, wy, ring(w.t) * scale, (1.0 - w.t / WAVE).max(0.0).powf(1.5), left, top, right, low]
        }));
        let u = self.card.numbers(&u, BufferUsages::UNIFORM);
        let under = view(under);
        let lens = self.lens.as_ref()?;
        self.sheet(program, &[u.as_entire_binding(), BindingResource::TextureView(&under), BindingResource::Sampler(&self.linear)], lens);
        Some((lens, [from[0], from[1], need[0] as f32, need[1] as f32].map(|v| v / scale)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_takes_every_program_of_the_charts_and_the_drop() {
        let Some(card) = crate::gpu::tests::card() else { return };
        let mut painter = Painter::new(card);
        let mut programs: Vec<_> = (0..7).flat_map(|m| (0..3).map(move |p| (m, p))).map(|(m, p)| painter.program(m, p)).collect();
        programs.push(painter.drop.clone());
        for (i, program) in programs.iter().enumerate() {
            program.wait();
            assert!(program.get().unwrap().is_some(), "program {i}");
        }
    }
}
