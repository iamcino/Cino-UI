//! The same scenes on the graphics card, inside the OpenGL context of Slint's
//! FemtoVG renderer. The CPU versions beside it are the fallback.

use super::art::{slot, washi, Picture};
use super::cpu::Pictures;
use super::lens::Piece;
use super::mark::Mark;
use super::story::{frame, Layer, Mode, Op, Pose, RING};
use super::{crystal, fold, ribbon, HEIGHT, WIDTH};
use glow::HasContext;
use std::rc::Rc;
use std::sync::Arc;

/// Draws into a texture of its own, which Slint shows as an image.
pub struct Gpu {
    gl: Rc<glow::Context>,
    layer: glow::Program,
    flat: glow::Program,
    fold: glow::Program,
    ribbon: glow::Program,
    crystal: glow::Program,
    lens: glow::Program,
    before: glow::Program,
    layout: Option<glow::VertexArray>,
    buffer: glow::Buffer,
    target: glow::Texture,
    behind: glow::Texture,
    kept: Option<glow::Texture>,
    washi: Option<glow::Texture>,
    frame: glow::Framebuffer,
    size: [i32; 2],
    pictures: [Option<Uploaded>; slot::COUNT],
}

/// A picture on the card, and the one it was made from.
struct Uploaded {
    of: Arc<Picture>,
    image: glow::Texture,
    when: Option<glow::Texture>,
}

/// A part of the window that still shows what was there before a change of theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reveal {
    pub middle: [f32; 2],
    /// How far the new picture has come, in logical pixels.
    pub radius: f32,
}

const SHEET: &str = include_str!("shaders/sheet.vert");
const RIBBON_FLOATS: usize = 9;

impl Gpu {
    /// Call with the renderer's context current (`RenderingSetup`).
    pub fn new(gl: Rc<glow::Context>) -> Result<Self, String> {
        // SAFETY: the caller keeps the context current; every object made here
        // is used only with that same context.
        unsafe {
            Ok(Self {
                layer: program(&gl, [SHEET, include_str!("shaders/layer.frag")], &["a"])?,
                flat: program(
                    &gl,
                    [include_str!("shaders/flat.vert"), include_str!("shaders/flat.frag")],
                    &["a", "c"],
                )?,
                fold: program(
                    &gl,
                    [include_str!("shaders/fold.vert"), include_str!("shaders/fold.frag")],
                    &["a", "h", "q", "c", "e"],
                )?,
                ribbon: program(
                    &gl,
                    [include_str!("shaders/ribbon.vert"), include_str!("shaders/ribbon.frag")],
                    &["a", "n", "q"],
                )?,
                crystal: program(
                    &gl,
                    [include_str!("shaders/crystal.vert"), include_str!("shaders/crystal.frag")],
                    &["a", "h", "e", "n", "q", "o"],
                )?,
                lens: program(
                    &gl,
                    [include_str!("shaders/lens.vert"), include_str!("shaders/lens.frag")],
                    &["a"],
                )?,
                before: program(&gl, [SHEET, include_str!("shaders/before.frag")], &["a"])?,
                layout: gl.create_vertex_array().ok(),
                buffer: gl.create_buffer()?,
                target: texture(&gl, glow::CLAMP_TO_EDGE)?,
                behind: texture(&gl, glow::CLAMP_TO_EDGE)?,
                kept: None,
                washi: None,
                frame: gl.create_framebuffer()?,
                size: [0; 2],
                pictures: [const { None }; slot::COUNT],
                gl,
            })
        }
    }

    /// The texture the scene is in. Its first row is the bottom one.
    pub fn texture(&self) -> glow::Texture {
        self.target
    }

    /// Keeps what is shown now, for the next change of theme.
    pub fn keep(&mut self) {
        if self.size[0] > 0 {
            // SAFETY: called between two draws, with the context current.
            unsafe {
                let kept = texture(&self.gl, glow::CLAMP_TO_EDGE).ok();
                if let Some(old) = self.kept.replace(self.target) {
                    self.gl.delete_texture(old);
                }
                match kept {
                    Some(new) => {
                        self.target = new;
                        // Makes `draw` give the new one its size.
                        self.size = [0; 2];
                    }
                    None => self.kept = None,
                }
            }
        }
    }

    /// Draws one picture of `size` physical pixels and puts the state back.
    pub fn draw(
        &mut self,
        size: [i32; 2],
        pose: &Pose,
        pictures: &Pictures,
        mark: &Mark,
        reveal: Option<Reveal>,
    ) {
        let gl = self.gl.clone();
        // SAFETY: as in `new`; the state changed here is restored below.
        unsafe {
            let old_frame = gl.get_parameter_framebuffer(glow::FRAMEBUFFER_BINDING);
            let mut old_view = [0; 4];
            gl.get_parameter_i32_slice(glow::VIEWPORT, &mut old_view);
            // Pictures come as whole rows, whatever the renderer set before.
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.frame));
            if self.size != size {
                self.size = size;
                for t in [self.target, self.behind] {
                    gl.bind_texture(glow::TEXTURE_2D, Some(t));
                    fill(&gl, size, None);
                }
                gl.framebuffer_texture_2d(
                    glow::FRAMEBUFFER,
                    glow::COLOR_ATTACHMENT0,
                    glow::TEXTURE_2D,
                    Some(self.target),
                    0,
                );
            }
            gl.viewport(0, 0, size[0], size[1]);
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::STENCIL_TEST);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.bind_vertex_array(self.layout);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            let scene = frame(pose, mark);
            for op in &scene.ops {
                match op {
                    Op::Layer(l) => self.layer(&gl, l, pictures, scene.ring),
                    Op::Shapes(s) => self.flat(&gl, s.corners.as_flattened()),
                    Op::Fold(corners, alpha) => {
                        self.fold(&gl, corners.as_flattened(), pose.dark, *alpha)
                    }
                    Op::Stream(stream) => {
                        self.ribbon(&gl, stream);
                        self.crystals(&gl, stream);
                    }
                    Op::Lens(pieces) => {
                        for piece in pieces.iter().filter(|p| p.alpha > 0.002) {
                            self.piece(&gl, piece, pose.dark);
                        }
                    }
                }
            }
            match (reveal, self.kept) {
                (Some(reveal), Some(kept)) => {
                    self.sheet(&gl, self.before);
                    gl.active_texture(glow::TEXTURE0);
                    gl.bind_texture(glow::TEXTURE_2D, Some(kept));
                    let at = |name| gl.get_uniform_location(self.before, name);
                    gl.uniform_1_i32(at("T").as_ref(), 0);
                    let [x, y] = reveal.middle;
                    gl.uniform_4_f32(at("C").as_ref(), x, y, reveal.radius, 26.0);
                    gl.draw_arrays(glow::TRIANGLES, 0, 3);
                }
                (None, Some(kept)) => {
                    gl.delete_texture(kept);
                    self.kept = None;
                }
                _ => {}
            }
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.use_program(None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, old_frame);
            gl.viewport(old_view[0], old_view[1], old_view[2], old_view[3]);
        }
    }

    /// One triangle over the whole window for `program`.
    unsafe fn sheet(&self, gl: &glow::Context, program: glow::Program) {
        gl.use_program(Some(program));
        self.corners(gl, &[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0], &[2]);
        self.window(gl, program);
    }

    unsafe fn window(&self, gl: &glow::Context, program: glow::Program) {
        let at = gl.get_uniform_location(program, "V");
        gl.uniform_4_f32(at.as_ref(), 0.0, 0.0, WIDTH, HEIGHT);
    }

    /// Sends corners made of attributes with so many numbers each.
    unsafe fn corners(&self, gl: &glow::Context, data: &[f32], parts: &[i32]) {
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(data), glow::STREAM_DRAW);
        let stride = parts.iter().sum::<i32>() * 4;
        let mut from = 0;
        for i in 0..6 {
            match parts.get(i as usize) {
                Some(&n) => {
                    gl.enable_vertex_attrib_array(i);
                    gl.vertex_attrib_pointer_f32(i, n, glow::FLOAT, false, stride, from);
                    from += n * 4;
                }
                None => gl.disable_vertex_attrib_array(i),
            }
        }
    }

    unsafe fn layer(&mut self, gl: &glow::Context, l: &Layer, pictures: &Pictures, ring: f32) {
        let Some(picture) = &pictures.0[l.slot] else {
            return;
        };
        if l.alpha <= 0.002 || l.reach <= 0.0 || l.size <= 0.0 {
            return;
        }
        let here = &mut self.pictures[l.slot];
        if here.as_ref().is_none_or(|u| !Arc::ptr_eq(&u.of, picture)) {
            if let Some(old) = here.take() {
                old.delete(gl);
            }
            *here = Uploaded::new(gl, picture).ok();
        }
        let Some(up) = here else { return };
        let (image, when) = (up.image, up.when);
        self.sheet(gl, self.layer);
        gl.active_texture(glow::TEXTURE1);
        gl.bind_texture(glow::TEXTURE_2D, when);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(image));
        let at = |name| gl.get_uniform_location(self.layer, name);
        let four = |name, [a, b, c, d]: [f32; 4]| gl.uniform_4_f32(at(name).as_ref(), a, b, c, d);
        gl.uniform_1_i32(at("T").as_ref(), 0);
        gl.uniform_1_i32(at("M").as_ref(), 1);
        let (how, wide) = match l.mode {
            _ if when.is_none() => (0.0, 1.0),
            Mode::Plain => (0.0, 1.0),
            Mode::Glaze => (1.0, 0.07),
            Mode::Ink => (2.0, 0.16),
            Mode::Reveal => (3.0, 0.05),
            Mode::Polish => (4.0, 0.13),
            Mode::Glow => (3.0, 0.40),
        };
        four("B", l.area);
        four("X", [l.by[0], l.by[1], l.pivot[0], l.pivot[1]]);
        four("W", [l.turn, l.size, l.alpha, l.reach]);
        four("H", [l.fold, l.sky as u8 as f32, how, wide]);
        four("R", [RING[0], RING[1], ring, l.ring]);
        four("L", [l.sweep[0], l.sweep[1], l.bob[0], l.bob[1]]);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
    }

    unsafe fn flat(&self, gl: &glow::Context, data: &[f32]) {
        if data.is_empty() {
            return;
        }
        gl.use_program(Some(self.flat));
        self.corners(gl, data, &[2, 4]);
        self.window(gl, self.flat);
        gl.draw_arrays(glow::TRIANGLES, 0, (data.len() / 6) as i32);
    }

    unsafe fn fold(&mut self, gl: &glow::Context, data: &[f32], dark: bool, alpha: f32) {
        gl.active_texture(glow::TEXTURE0);
        if self.washi.is_none() {
            self.washi = texture(gl, glow::REPEAT).ok();
            gl.bind_texture(glow::TEXTURE_2D, self.washi);
            fill(gl, [fold::TILE as i32; 2], Some(&grey(washi())));
        }
        gl.bind_texture(glow::TEXTURE_2D, self.washi);
        gl.use_program(Some(self.fold));
        self.corners(gl, data, &[2, 3, 2, 4, 3]);
        self.window(gl, self.fold);
        let at = |name| gl.get_uniform_location(self.fold, name);
        gl.uniform_1_i32(at("T").as_ref(), 0);
        gl.uniform_1_f32(at("dark").as_ref(), dark as u8 as f32);
        gl.uniform_1_f32(at("A").as_ref(), alpha);
        gl.draw_arrays(glow::TRIANGLES, 0, (data.len() / 14) as i32);
    }

    unsafe fn ribbon(&self, gl: &glow::Context, pose: &ribbon::Pose) {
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
        if data.is_empty() {
            return;
        }
        gl.use_program(Some(self.ribbon));
        self.corners(gl, &data, &[2, 3, 4]);
        self.window(gl, self.ribbon);
        let at = |name| gl.get_uniform_location(self.ribbon, name);
        gl.uniform_1_f32(at("lamp").as_ref(), pose.lamp);
        gl.uniform_1_f32(at("dark").as_ref(), pose.dark as u8 as f32);
        gl.uniform_1_f32(at("A").as_ref(), 1.0);
        let ring = if pose.ring > 0.0 {
            0.25 + pose.ring * 0.8
        } else {
            -9.0
        };
        gl.uniform_1_f32(at("ring").as_ref(), ring);
        gl.draw_arrays(glow::TRIANGLES, 0, (data.len() / RIBBON_FLOATS) as i32);
    }

    unsafe fn crystals(&self, gl: &glow::Context, pose: &ribbon::Pose) {
        let corners = crystal::mesh(pose);
        if corners.is_empty() {
            return;
        }
        gl.use_program(Some(self.crystal));
        self.corners(gl, corners.as_flattened(), &[2, 3, 3, 3, 3, 2]);
        self.window(gl, self.crystal);
        let at = |name| gl.get_uniform_location(self.crystal, name);
        gl.uniform_1_f32(at("lamp").as_ref(), pose.lamp);
        gl.uniform_1_f32(at("dark").as_ref(), pose.dark as u8 as f32);
        gl.draw_arrays(glow::TRIANGLES, 0, corners.len() as i32);
    }

    unsafe fn piece(&self, gl: &glow::Context, piece: &Piece, dark: bool) {
        // The glass reads what was there before it.
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.behind));
        gl.copy_tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, 0, 0, self.size[0], self.size[1]);
        self.sheet(gl, self.lens);
        let at = |name| gl.get_uniform_location(self.lens, name);
        let ([ax, ay], [bx, by], [r, g, b]) = (piece.from, piece.to, piece.tint);
        gl.uniform_1_i32(at("S").as_ref(), 0);
        gl.uniform_4_f32(at("P").as_ref(), ax, ay, bx, by);
        gl.uniform_3_f32(at("C").as_ref(), piece.radius, piece.above, piece.below);
        gl.uniform_3_f32(at("T").as_ref(), r, g, b);
        gl.uniform_1_f32(at("dark").as_ref(), dark as u8 as f32);
        gl.uniform_1_f32(at("A").as_ref(), piece.alpha);
        gl.uniform_1_f32(at("fill").as_ref(), piece.fill);
        gl.uniform_1_f32(at("flash").as_ref(), piece.flash);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
    }

    /// Frees the pictures; the next draw sends what it needs again.
    pub fn forget(&mut self) {
        for up in self.pictures.iter_mut().filter_map(Option::take) {
            // SAFETY: called with the context current, as `draw`.
            unsafe { up.delete(&self.gl) };
        }
    }
}

impl Uploaded {
    unsafe fn new(gl: &glow::Context, picture: &Arc<Picture>) -> Result<Self, String> {
        let image = texture(gl, glow::CLAMP_TO_EDGE)?;
        let c = &picture.image;
        gl.bind_texture(glow::TEXTURE_2D, Some(image));
        fill(gl, [c.width as i32, c.height as i32], Some(c.pixels.as_flattened()));
        let when = match &picture.when {
            Some(w) => {
                let t = texture(gl, glow::CLAMP_TO_EDGE)?;
                gl.bind_texture(glow::TEXTURE_2D, Some(t));
                fill(gl, [w.width as i32, w.height as i32], Some(&grey(&w.values)));
                Some(t)
            }
            None => None,
        };
        Ok(Self {
            of: picture.clone(),
            image,
            when,
        })
    }
    unsafe fn delete(self, gl: &glow::Context) {
        gl.delete_texture(self.image);
        if let Some(when) = self.when {
            gl.delete_texture(when);
        }
    }
}

impl Drop for Gpu {
    /// Drop it in `RenderingTeardown`, while the context is still current.
    fn drop(&mut self) {
        self.forget();
        // SAFETY: the objects were made by this context and are not used again.
        unsafe {
            for p in [
                self.layer,
                self.flat,
                self.fold,
                self.ribbon,
                self.crystal,
                self.lens,
                self.before,
            ] {
                self.gl.delete_program(p);
            }
            if let Some(layout) = self.layout {
                self.gl.delete_vertex_array(layout);
            }
            self.gl.delete_buffer(self.buffer);
            for t in [Some(self.target), Some(self.behind), self.kept, self.washi].into_iter().flatten() {
                self.gl.delete_texture(t);
            }
            self.gl.delete_framebuffer(self.frame);
        }
    }
}

/// One channel as four: single-channel formats differ between OpenGL versions.
fn grey(values: &[u8]) -> Vec<u8> {
    values.iter().flat_map(|v| [*v; 4]).collect()
}

pub(crate) unsafe fn fill(gl: &glow::Context, size: [i32; 2], data: Option<&[u8]>) {
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        glow::RGBA as i32,
        size[0],
        size[1],
        0,
        glow::RGBA,
        glow::UNSIGNED_BYTE,
        glow::PixelUnpackData::Slice(data),
    );
}

pub(crate) fn bytes(data: &[f32]) -> &[u8] {
    // SAFETY: any four bytes of an f32 are four valid u8.
    unsafe { std::slice::from_raw_parts(data.as_ptr().cast(), std::mem::size_of_val(data)) }
}

pub(crate) unsafe fn texture(gl: &glow::Context, wrap: u32) -> Result<glow::Texture, String> {
    let texture = gl.create_texture()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(texture));
    for (name, value) in [
        (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
        (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
        (glow::TEXTURE_WRAP_S, wrap),
        (glow::TEXTURE_WRAP_T, wrap),
    ] {
        gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
    }
    gl.bind_texture(glow::TEXTURE_2D, None);
    Ok(texture)
}

pub(crate) unsafe fn program(
    gl: &glow::Context,
    [vertex, fragment]: [&str; 2],
    attributes: &[&str],
) -> Result<glow::Program, String> {
    let program = gl.create_program()?;
    for (kind, source) in [
        (glow::VERTEX_SHADER, vertex),
        (glow::FRAGMENT_SHADER, fragment),
    ] {
        let shader = gl.create_shader(kind)?;
        gl.shader_source(shader, source);
        gl.compile_shader(shader);
        if !gl.get_shader_compile_status(shader) {
            return Err(gl.get_shader_info_log(shader));
        }
        gl.attach_shader(program, shader);
        gl.delete_shader(shader);
    }
    for (i, name) in attributes.iter().enumerate() {
        gl.bind_attrib_location(program, i as u32, name);
    }
    gl.link_program(program);
    if gl.get_program_link_status(program) {
        Ok(program)
    } else {
        Err(gl.get_program_info_log(program))
    }
}
