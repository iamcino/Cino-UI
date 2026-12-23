//! The same scenes on the graphics card, inside the OpenGL context of Slint's
//! FemtoVG renderer. The CPU versions beside it are the fallback.

use super::{lens::Piece, ribbon};
use glow::HasContext;
use std::rc::Rc;

/// Draws into a texture of its own, which Slint shows as an image.
pub struct Gpu {
    gl: Rc<glow::Context>,
    ribbon: glow::Program,
    lens: glow::Program,
    layout: Option<glow::VertexArray>,
    buffer: glow::Buffer,
    target: glow::Texture,
    behind: glow::Texture,
    frame: glow::Framebuffer,
    size: [i32; 2],
}

/// One picture: the ground, the ribbon over it, and the mark in front.
pub struct Scene<'a> {
    /// Window size in logical pixels.
    pub window: [f32; 2],

    pub ribbon: ribbon::Pose,
    pub pieces: &'a [Piece],
}

const RIBBON: [&str; 2] = [
    include_str!("shaders/ribbon.vert"),
    include_str!("shaders/ribbon.frag"),
];
const LENS: [&str; 2] = [
    include_str!("shaders/lens.vert"),
    include_str!("shaders/lens.frag"),
];
const FLOATS: usize = 9;

impl Gpu {
    /// Call with the renderer's context current (`RenderingSetup`).
    pub fn new(gl: Rc<glow::Context>) -> Result<Self, String> {
        // SAFETY: the caller keeps the context current; every object made here
        // is used only with that same context.
        unsafe {
            let ribbon = program(&gl, RIBBON, &["a", "n", "q"])?;
            let lens = program(&gl, LENS, &["a"])?;
            let target = texture(&gl)?;
            let behind = texture(&gl)?;
            Ok(Self {
                ribbon,
                lens,
                layout: gl.create_vertex_array().ok(),
                buffer: gl.create_buffer()?,
                target,
                behind,
                frame: gl.create_framebuffer()?,
                size: [0; 2],
                gl,
            })
        }
    }

    /// The texture the scene is in. Its first row is the bottom one.
    pub fn texture(&self) -> glow::Texture {
        self.target
    }

    /// Draws one picture of `size` physical pixels and puts the state back.
    pub fn draw(&mut self, size: [i32; 2], scene: &Scene) {
        let gl = self.gl.clone();
        // SAFETY: as in `new`; the state changed here is restored below.
        unsafe {
            let old_frame = gl.get_parameter_framebuffer(glow::FRAMEBUFFER_BINDING);
            let mut old_view = [0; 4];
            gl.get_parameter_i32_slice(glow::VIEWPORT, &mut old_view);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.frame));
            if self.size != size {
                self.size = size;
                for t in [self.target, self.behind] {
                    gl.bind_texture(glow::TEXTURE_2D, Some(t));
                    gl.tex_image_2d(
                        glow::TEXTURE_2D,
                        0,
                        glow::RGBA as i32,
                        size[0],
                        size[1],
                        0,
                        glow::RGBA,
                        glow::UNSIGNED_BYTE,
                        glow::PixelUnpackData::Slice(None),
                    );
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
            let clear = if scene.ribbon.dark {
                [0.05, 0.045, 0.13]
            } else {
                [0.91, 0.92, 0.98]
            };
            gl.clear_color(clear[0], clear[1], clear[2], 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.bind_vertex_array(self.layout);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            self.ribbon(&gl, scene);
            for piece in scene.pieces.iter().filter(|p| p.alpha > 0.002) {
                self.piece(&gl, scene, piece);
            }
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.use_program(None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, old_frame);
            gl.viewport(old_view[0], old_view[1], old_view[2], old_view[3]);
        }
    }

    unsafe fn ribbon(&self, gl: &glow::Context, scene: &Scene) {
        let mut data: Vec<f32> = Vec::with_capacity(8000 * 6 * FLOATS);
        let mut put = |quad: &[ribbon::Vertex; 4], kind: f32| {
            for i in [0, 1, 2, 1, 3, 2] {
                data.extend_from_slice(&quad[i]);
                data.push(kind);
            }
        };
        for quad in ribbon::glow(&scene.ribbon) {
            put(&quad, -1.0);
        }
        for quad in ribbon::mesh(&scene.ribbon) {
            put(&quad.corners, 1.0);
        }
        let pose = &scene.ribbon;
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&data), glow::STREAM_DRAW);
        gl.use_program(Some(self.ribbon));
        let mut from = 0;
        for (i, n) in [2, 3, 4].into_iter().enumerate() {
            gl.enable_vertex_attrib_array(i as u32);
            gl.vertex_attrib_pointer_f32(i as u32, n, glow::FLOAT, false, FLOATS as i32 * 4, from);
            from += n * 4;
        }
        let at = |name| gl.get_uniform_location(self.ribbon, name);
        let [w, h] = scene.window;
        gl.uniform_4_f32(at("V").as_ref(), 0.0, 0.0, w, h);
        gl.uniform_1_f32(at("lamp").as_ref(), pose.lamp);
        gl.uniform_1_f32(at("dark").as_ref(), pose.dark as u8 as f32);
        gl.uniform_1_f32(at("A").as_ref(), 1.0);
        let ring = if pose.ring > 0.0 {
            0.25 + pose.ring * 0.8
        } else {
            -9.0
        };
        gl.uniform_1_f32(at("ring").as_ref(), ring);
        gl.draw_arrays(glow::TRIANGLES, 0, (data.len() / FLOATS) as i32);
        gl.disable_vertex_attrib_array(1);
        gl.disable_vertex_attrib_array(2);
    }

    unsafe fn piece(&self, gl: &glow::Context, scene: &Scene, piece: &Piece) {
        // The glass reads what was there before it.
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.behind));
        gl.copy_tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, 0, 0, self.size[0], self.size[1]);
        gl.use_program(Some(self.lens));
        let sheet = [-1.0f32, -1.0, 3.0, -1.0, -1.0, 3.0];
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&sheet), glow::STREAM_DRAW);
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 0, 0);
        let at = |name| gl.get_uniform_location(self.lens, name);
        let [w, h] = scene.window;
        let ([ax, ay], [bx, by], [r, g, b]) = (piece.from, piece.to, piece.tint);
        gl.uniform_1_i32(at("S").as_ref(), 0);
        gl.uniform_4_f32(at("V").as_ref(), 0.0, 0.0, w, h);
        gl.uniform_4_f32(at("P").as_ref(), ax, ay, bx, by);
        gl.uniform_3_f32(at("C").as_ref(), piece.radius, piece.above, piece.below);
        gl.uniform_3_f32(at("T").as_ref(), r, g, b);
        gl.uniform_1_f32(at("dark").as_ref(), scene.ribbon.dark as u8 as f32);
        gl.uniform_1_f32(at("A").as_ref(), piece.alpha);
        gl.uniform_1_f32(at("fill").as_ref(), piece.fill);
        gl.uniform_1_f32(at("flash").as_ref(), piece.flash);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
    }
}

impl Drop for Gpu {
    /// Drop it in `RenderingTeardown`, while the context is still current.
    fn drop(&mut self) {
        // SAFETY: the objects were made by this context and are not used again.
        unsafe {
            self.gl.delete_program(self.ribbon);
            self.gl.delete_program(self.lens);
            if let Some(layout) = self.layout {
                self.gl.delete_vertex_array(layout);
            }
            self.gl.delete_buffer(self.buffer);
            self.gl.delete_texture(self.target);
            self.gl.delete_texture(self.behind);
            self.gl.delete_framebuffer(self.frame);
        }
    }
}

fn bytes(data: &[f32]) -> &[u8] {
    // SAFETY: any four bytes of an f32 are four valid u8.
    unsafe { std::slice::from_raw_parts(data.as_ptr().cast(), std::mem::size_of_val(data)) }
}

unsafe fn texture(gl: &glow::Context) -> Result<glow::Texture, String> {
    let texture = gl.create_texture()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(texture));
    for (name, value) in [
        (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
        (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
        (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
        (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
    ] {
        gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
    }
    gl.bind_texture(glow::TEXTURE_2D, None);
    Ok(texture)
}

unsafe fn program(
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
