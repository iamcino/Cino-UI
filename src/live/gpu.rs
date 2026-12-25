//! Draws a chart into a texture on the graphics card, inside Slint's FemtoVG renderer.

use super::drop::{ring, Droplet, WAVE};
use super::{Shown, MARGIN, ROWS, WIDE};
use crate::scene::gpu::{bytes, fill, program, texture};
use glow::HasContext;
use std::collections::HashMap;
use std::rc::Rc;

pub(crate) struct Card {
    gl: Rc<glow::Context>,
    /// What goes before each shader, by the version of OpenGL.
    head: &'static str,
    programs: HashMap<(u8, u8), Option<glow::Program>>,
    data: Vec<[f32; 4]>,
    rows: glow::Texture,
    layout: Option<glow::VertexArray>,
    corners: glow::Buffer,
    frame: glow::Framebuffer,
    /// The drop of liquid glass, made when there first is one.
    drop: Option<Option<Lens>>,
}

struct Lens {
    program: glow::Program,
    /// What the window shows under the drop.
    under: Target,
}

/// The texture of one chart.
pub(crate) struct Target {
    pub texture: glow::Texture,
    pub size: [i32; 2],
}

impl Card {
    /// Call with the renderer's context current. Says no to OpenGL before 3, which has
    /// no textures of numbers.
    pub fn new(gl: Rc<glow::Context>) -> Result<Self, String> {
        let version = gl.version();
        let head = match (version.is_embedded, version.major, version.minor) {
            (true, 3.., _) => "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\n",
            (false, 3, 0 | 1) => "#version 130\n",
            (false, 3.., _) => "#version 150\n",
            _ => return Err(format!("the charts need OpenGL 3, this is {}.{}", version.major, version.minor)),
        };
        // SAFETY: the caller keeps the context current; every object made here is used
        // only with that same context.
        unsafe {
            let rows = texture(&gl, glow::CLAMP_TO_EDGE)?;
            let corners = gl.create_buffer()?;
            let layout = gl.create_vertex_array().ok();
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(corners));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]), glow::STATIC_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.bind_texture(glow::TEXTURE_2D, Some(rows));
            for name in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, name, glow::NEAREST as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
            let frame = gl.create_framebuffer()?;
            Ok(Self { head, programs: HashMap::new(), data: vec![[0.0; 4]; WIDE * ROWS], rows, layout, corners, frame, drop: None, gl })
        }
    }

    fn program(&mut self, material: u8, page: u8) -> Option<glow::Program> {
        let (gl, head) = (&self.gl, self.head);
        *self.programs.entry((material, page)).or_insert_with(|| {
            let vertex = format!("{head}{}", include_str!("live.vert"));
            let fragment = format!("{head}#define M {material}\n#define P {page}\n{}", include_str!("live.frag"));
            // SAFETY: as in `new`.
            unsafe { program(gl, [&vertex, &fragment], &["a"]) }.map_err(|e| eprintln!("cino-ui: {e}")).ok()
        })
    }

    /// Bends what the window shows under the drop. Call it when the window is drawn, with
    /// its size in physical pixels.
    pub fn glass(&mut self, drop: &Droplet, scale: f32, [wide, high]: [i32; 2]) {
        let (gl, head) = (&self.gl, self.head);
        let lens = self.drop.get_or_insert_with(|| {
            let vertex = format!("{head}{}", include_str!("live.vert"));
            let fragment = format!("{head}{}", include_str!("drop.frag"));
            // SAFETY: as in `new`.
            let made = unsafe {
                program(gl, [&vertex, &fragment], &["a"])
                    .and_then(|program| Ok(Lens { program, under: Target { texture: texture(gl, glow::CLAMP_TO_EDGE)?, size: [0; 2] } }))
            };
            made.map_err(|e| eprintln!("cino-ui: {e}")).ok()
        });
        let Some(Lens { program, under }) = lens else { return };
        // The first row of OpenGL is the lowest one.
        let [x0, y0, x1, y1] = drop.reach().map(|v| v * scale);
        let (x, right) = (x0.floor().max(0.0) as i32, x1.ceil().min(wide as f32) as i32);
        let (y, top) = ((high as f32 - y1).floor().max(0.0) as i32, (high as f32 - y0).ceil().min(high as f32) as i32);
        let size = [right - x, top - y];
        if size.iter().any(|s| *s < 1) {
            return;
        }
        let flip = |[px, py]: [f32; 2]| [px * scale - x as f32, high as f32 - py * scale - y as f32];
        // SAFETY: as in `new`; the state changed here is put back below.
        unsafe {
            let mut old_view = [0; 4];
            gl.get_parameter_i32_slice(glow::VIEWPORT, &mut old_view);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(under.texture));
            // It only grows, so a moving drop does not ask for memory in each frame.
            if (0..2).any(|i| under.size[i] < size[i]) {
                under.size = [0, 1].map(|i| under.size[i].max((size[i] + 63) / 64 * 64));
                // OpenGL ES copies only into a texture that has nothing the window lacks.
                let bare = gl.version().is_embedded && gl.get_parameter_i32(glow::ALPHA_BITS) == 0;
                let kind = if bare { glow::RGB } else { glow::RGBA };
                let [w, h] = under.size;
                gl.tex_image_2d(glow::TEXTURE_2D, 0, kind as i32, w, h, 0, kind, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
            }
            gl.copy_tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, x, y, size[0], size[1]);
            gl.viewport(x, y, size[0], size[1]);
            for off in [glow::SCISSOR_TEST, glow::STENCIL_TEST, glow::CULL_FACE, glow::BLEND] {
                gl.disable(off);
            }
            gl.bind_vertex_array(self.layout);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.corners));
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 0, 0);
            gl.use_program(Some(*program));
            let set = |name, v: [f32; 4]| gl.uniform_4_f32_slice(gl.get_uniform_location(*program, name).as_ref(), &v);
            let [cx, cy, w, h] = drop.shape();
            let ([mx, my], [tx, ty]) = (flip([cx, cy]), flip(drop.tail()));
            gl.uniform_1_i32(gl.get_uniform_location(*program, "S").as_ref(), 0);
            set("V", [x as f32, y as f32, size[0] as f32, size[1] as f32]);
            set("Z", [under.size[0] as f32, under.size[1] as f32, 0.0, 0.0]);
            set("A", [mx, my, w * scale, h * scale]);
            set("T", [tx, ty, drop.radius() * scale, drop.lift]);
            set("D", [scale, f32::from(drop.place.dark), f32::from(drop.place.id != 0), 0.0]);
            let (mut wave, mut inside) = ([0.0; 4], [0.0; 4]);
            if let Some(w) = drop.wave {
                let ([wx, wy], b) = (flip(w.from), w.inside);
                let ([left, up], [right, low]) = (flip([b[0], b[1]]), flip([b[0] + b[2], b[1] + b[3]]));
                wave = [wx, wy, ring(w.t) * scale, (1.0 - w.t / WAVE).max(0.0).powf(1.5)];
                inside = [left, low, right, up];
            }
            set("W", wave);
            set("B", inside);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.use_program(None);
            gl.viewport(old_view[0], old_view[1], old_view[2], old_view[3]);
        }
    }

    /// Draws `shown` into `target`, made or resized as needed. False when this card can not.
    pub fn draw(&mut self, shown: &Shown, target: &mut Option<Target>) -> bool {
        let f = &shown.frame;
        let size = f.size.map(|s| ((s + 2.0 * MARGIN) * f.scale).round() as i32);
        // SAFETY: as in `new`.
        let most = unsafe { self.gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) };
        if size.iter().any(|&s| s < 1 || s > most) {
            return false;
        }
        let Some(program) = self.program(f.kind as u8, shown.page()) else {
            return false;
        };
        shown.pack(&mut self.data);
        let gl = &self.gl;
        // SAFETY: as in `new`; the state changed here is put back below.
        unsafe {
            if target.is_none() {
                *target = texture(gl, glow::CLAMP_TO_EDGE).ok().map(|texture| Target { texture, size: [0; 2] });
            }
            let Some(target) = target else { return false };
            let old_frame = gl.get_parameter_framebuffer(glow::FRAMEBUFFER_BINDING);
            let mut old_view = [0; 4];
            gl.get_parameter_i32_slice(glow::VIEWPORT, &mut old_view);
            gl.active_texture(glow::TEXTURE0);
            if target.size != size {
                target.size = size;
                gl.bind_texture(glow::TEXTURE_2D, Some(target.texture));
                fill(gl, size, None);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.frame));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(target.texture), 0);
            gl.viewport(0, 0, size[0], size[1]);
            for off in [glow::SCISSOR_TEST, glow::STENCIL_TEST, glow::CULL_FACE, glow::BLEND] {
                gl.disable(off);
            }
            gl.bind_vertex_array(self.layout);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.corners));
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 0, 0);
            gl.use_program(Some(program));
            gl.bind_texture(glow::TEXTURE_2D, Some(self.rows));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA32F as i32,
                WIDE as i32,
                ROWS as i32,
                0,
                glow::RGBA,
                glow::FLOAT,
                glow::PixelUnpackData::Slice(Some(bytes(self.data.as_flattened()))),
            );
            let at = |name| gl.get_uniform_location(program, name);
            let [boxes, streams, bands] = shown.counts();
            let [gx, gy, gw, gh] = shown.area();
            gl.uniform_1_i32(at("S").as_ref(), 0);
            gl.uniform_2_f32(at("R").as_ref(), f.size[0], f.size[1]);
            gl.uniform_4_f32(at("D").as_ref(), f.scale, shown.time, f32::from(f.dark), MARGIN);
            gl.uniform_3_i32(at("N").as_ref(), boxes, streams, bands);
            gl.uniform_4_f32(at("U").as_ref(), f.pointer[0], f.pointer[1], shown.hover, shown.press);
            gl.uniform_4_f32_slice(at("X").as_ref(), &shown.touched());
            gl.uniform_4_f32(at("G").as_ref(), gx, gy, gw, gh);
            gl.uniform_3_f32_slice(at("C").as_ref(), f.tones.as_flattened());
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.use_program(None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, old_frame);
            gl.viewport(old_view[0], old_view[1], old_view[2], old_view[3]);
        }
        true
    }

    pub fn delete(&self, target: &Target) {
        // SAFETY: as in `new`; the caller no longer shows it.
        unsafe { self.gl.delete_texture(target.texture) };
    }
}

impl Drop for Card {
    /// Drop it in `RenderingTeardown`, while the context is still current.
    fn drop(&mut self) {
        // SAFETY: the objects were made by this context and are not used again.
        unsafe {
            for p in self.programs.values().flatten() {
                self.gl.delete_program(*p);
            }
            if let Some(Some(lens)) = &self.drop {
                self.gl.delete_program(lens.program);
                self.gl.delete_texture(lens.under.texture);
            }
            if let Some(layout) = self.layout {
                self.gl.delete_vertex_array(layout);
            }
            self.gl.delete_buffer(self.corners);
            self.gl.delete_texture(self.rows);
            self.gl.delete_framebuffer(self.frame);
        }
    }
}
