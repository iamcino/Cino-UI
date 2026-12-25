//! What the charts and the scenes share on the graphics card: a device of wgpu, which is
//! Direct3D 12 on Windows, Metal on macOS and Vulkan on Linux. The window's own renderer
//! has it, or whoever opens the window.

use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::*;
use std::future::Future;
use std::pin::pin;
use std::sync::{Arc, OnceLock};
use std::task::{Context, Poll, Waker};

/// How the pictures lie on the card; colours are multiplied by their cover.
pub const PICTURE: TextureFormat = TextureFormat::Rgba8Unorm;

/// The device the pictures are for. Cheap to copy.
#[derive(Clone)]
pub struct Card {
    pub device: Device,
    pub queue: Queue,
}

/// What a drawing puts over what is there.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Blend {
    /// Takes its place.
    Over,
    /// Lies on it; colours are multiplied by their cover.
    Layer,
    /// Takes away as much as its cover says.
    Room,
    /// Is added to it.
    Add,
}

const ROOM: BlendComponent = BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add };
const ADD: BlendComponent = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add };

/// A program that is being made ready. Direct3D takes its time over a long one, so that
/// is not done while the window waits.
#[derive(Clone)]
pub(crate) struct Soon(Arc<OnceLock<Option<RenderPipeline>>>);

impl Soon {
    /// `None` until it is known how it went; then the program, if the card takes it.
    pub fn get(&self) -> Option<Option<&RenderPipeline>> {
        self.0.get().map(Option::as_ref)
    }

    #[cfg(test)]
    pub fn wait(&self) {
        while self.0.get().is_none() {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
}

impl Card {
    /// `source` has the functions `corner_at` and `paint`; `corners` says how many numbers
    /// each attribute of a corner has.
    pub(crate) fn program(&self, name: &'static str, source: String, corners: &'static [u32], blend: Blend) -> Soon {
        let soon = Soon(Arc::default());
        let (card, to) = (self.clone(), soon.0.clone());
        let work = move || {
            let made = card.compile(name, source, corners, blend).map_err(|e| eprintln!("cino-ui: {name}: {e}"));
            let _ = to.set(made.ok());
        };
        if std::thread::Builder::new().name("cino-ui shader".into()).spawn(work).is_err() {
            let _ = soon.0.set(None);
        }
        soon
    }

    fn compile(&self, name: &str, source: String, corners: &[u32], blend: Blend) -> Result<RenderPipeline, String> {
        // Without this a program the driver does not take would end the app.
        let guards = [ErrorFilter::Validation, ErrorFilter::Internal].map(|f| self.device.push_error_scope(f));
        let module = self.device.create_shader_module(ShaderModuleDescriptor { label: Some(name), source: ShaderSource::Wgsl(source.into()) });
        let mut offset = 0;
        let attributes: Vec<_> = (0..)
            .zip(corners)
            .map(|(shader_location, n)| {
                let format = [VertexFormat::Float32, VertexFormat::Float32x2, VertexFormat::Float32x3, VertexFormat::Float32x4][*n as usize - 1];
                let at = VertexAttribute { format, offset, shader_location };
                offset += format.size();
                at
            })
            .collect();
        let buffers = [Some(VertexBufferLayout { array_stride: offset, step_mode: VertexStepMode::Vertex, attributes: &attributes })];
        let program = self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(name),
            layout: None,
            vertex: VertexState {
                module: &module,
                entry_point: Some("corner_at"),
                compilation_options: PipelineCompilationOptions::default(),
                buffers: if corners.is_empty() { &[] } else { &buffers },
            },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &module,
                entry_point: Some("paint"),
                compilation_options: PipelineCompilationOptions::default(),
                targets: &[Some(ColorTargetState {
                    format: PICTURE,
                    blend: match blend {
                        Blend::Over => None,
                        Blend::Layer => Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        Blend::Room => Some(BlendState { color: ROOM, alpha: ROOM }),
                        Blend::Add => Some(BlendState { color: ADD, alpha: ADD }),
                    },
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        // The last one pushed is the first to go.
        let [first, second] = guards;
        let errors = [now(second.pop()), now(first.pop())];
        match errors.into_iter().flatten().flatten().next() {
            Some(e) => Err(e.to_string()),
            None => Ok(program),
        }
    }

    /// A picture to draw into and to show, `None` when the card has no room for that size.
    pub(crate) fn picture(&self, size: [u32; 2]) -> Option<Texture> {
        let most = self.device.limits().max_texture_dimension_2d;
        let uses = TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC | TextureUsages::COPY_DST;
        size.iter().all(|s| (1..=most).contains(s)).then(|| self.texture(size, PICTURE, uses))
    }

    pub(crate) fn texture(&self, [width, height]: [u32; 2], format: TextureFormat, usage: TextureUsages) -> Texture {
        self.device.create_texture(&TextureDescriptor {
            label: Some("cino-ui"),
            size: Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    }

    /// Fills the upper rows of `texture` with whole rows of `data`.
    pub(crate) fn fill(&self, texture: &Texture, data: &[u8], [width, height]: [u32; 2]) {
        let row = width * texture.format().block_copy_size(None).unwrap_or(4);
        self.queue.write_texture(
            texture.as_image_copy(),
            data,
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            Extent3d { width, height, depth_or_array_layers: 1 },
        );
    }

    pub(crate) fn numbers(&self, data: &[f32], usage: BufferUsages) -> Buffer {
        self.device.create_buffer_init(&BufferInitDescriptor { label: Some("cino-ui"), contents: bytes(data), usage })
    }

    pub(crate) fn sampler(&self, wrap: AddressMode) -> Sampler {
        self.device.create_sampler(&SamplerDescriptor {
            address_mode_u: wrap,
            address_mode_v: wrap,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        })
    }

    /// Everything a program reads, in the order of its bindings.
    pub(crate) fn group(&self, program: &RenderPipeline, parts: &[BindingResource]) -> BindGroup {
        let entries: Vec<_> = (0..).zip(parts).map(|(binding, r)| BindGroupEntry { binding, resource: r.clone() }).collect();
        self.device.create_bind_group(&BindGroupDescriptor { label: Some("cino-ui"), layout: &program.get_bind_group_layout(0), entries: &entries })
    }
}

/// Begins to draw into `view`, on an empty sheet when `clear` is on.
pub(crate) fn pass<'a>(encoder: &'a mut CommandEncoder, view: &TextureView, clear: bool) -> RenderPass<'a> {
    encoder.begin_render_pass(&RenderPassDescriptor {
        label: Some("cino-ui"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations { load: if clear { LoadOp::Clear(Color::TRANSPARENT) } else { LoadOp::Load }, store: StoreOp::Store },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

pub(crate) fn view(texture: &Texture) -> TextureView {
    texture.create_view(&TextureViewDescriptor::default())
}

pub(crate) fn bytes(data: &[f32]) -> &[u8] {
    // SAFETY: any four bytes of an f32 are four valid u8.
    unsafe { std::slice::from_raw_parts(data.as_ptr().cast(), std::mem::size_of_val(data)) }
}

/// What is known at once, as an error is on every card we draw with.
pub(crate) fn now<T>(f: impl Future<Output = T>) -> Option<T> {
    match pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => Some(v),
        Poll::Pending => None,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Any card, a computed one too. A machine without even that skips what needs it.
    pub(crate) fn card() -> Option<Card> {
        let backends = if cfg!(windows) { Backends::DX12 } else { Backends::PRIMARY };
        let instance = Instance::new(InstanceDescriptor { backends, ..InstanceDescriptor::new_without_display_handle() });
        let adapter = now(instance.request_adapter(&RequestAdapterOptions::default())).and_then(Result::ok);
        let opened = adapter.and_then(|a| {
            let needs = DeviceDescriptor { required_limits: a.limits(), ..Default::default() };
            now(a.request_device(&needs)).and_then(Result::ok)
        });
        if opened.is_none() {
            println!("no card here, not even a computed one");
        }
        opened.map(|(device, queue)| Card { device, queue })
    }

    #[test]
    fn a_program_the_card_does_not_take_is_none_and_no_panic() {
        let Some(card) = card() else { return };
        for source in ["not a program", "@vertex fn corner_at() -> @builtin(position) vec4f { return vec4f(); }"] {
            let soon = card.program("broken", source.into(), &[], Blend::Over);
            soon.wait();
            assert!(soon.get().unwrap().is_none());
        }
    }
}
