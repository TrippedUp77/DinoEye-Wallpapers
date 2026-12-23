use std::sync::Arc;
use wgpu::{
    util::{BufferInitDescriptor, DeviceExt, TextureDataOrder},
    *,
};
use winit::window::Window;
const CELLS: &[u8] = include_bytes!("../art/cells.bin");
const ATTR: [VertexAttribute; 4] =
    vertex_attr_array![0=>Float32x2,1=>Float32x3,2=>Float32x3,3=>Float32];
pub struct Gpu {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    pipeline: RenderPipeline,
    group: BindGroup,
    cells: Buffer,
    epoch: u32,
}
impl Gpu {
    pub async fn new(window: Arc<Window>) -> Self {
        let instance = Instance::new(&InstanceDescriptor {
            backends: Backends::DX12,
            ..Default::default()
        });
        let size = window.inner_size();
        let surface = instance.create_surface(window).unwrap();
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::LowPower,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .expect("DX12 adapter");
        let (device, queue) = adapter
            .request_device(
                &DeviceDescriptor {
                    required_features: Features::PUSH_CONSTANTS,
                    required_limits: Limits {
                        max_push_constant_size: 48,
                        ..Default::default()
                    },
                    memory_hints: MemoryHints::MemoryUsage,
                    ..Default::default()
                },
                None,
            )
            .await
            .unwrap();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .unwrap();
        config.format = TextureFormat::Bgra8Unorm;
        config.present_mode = PresentMode::Fifo;
        config.desired_maximum_frame_latency = 1;
        surface.configure(&device, &config);
        let cells = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("static glyph instances"),
            contents: CELLS,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        });
        let texture = |width, height, format, data: &[u8]| {
            device
                .create_texture_with_data(
                    &queue,
                    &TextureDescriptor {
                        label: None,
                        size: Extent3d {
                            width,
                            height,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: TextureDimension::D2,
                        format,
                        usage: TextureUsages::TEXTURE_BINDING,
                        view_formats: &[],
                    },
                    TextureDataOrder::LayerMajor,
                    data,
                )
                .create_view(&Default::default())
        };
        let atlas = texture(
            3840,
            512,
            TextureFormat::R8Unorm,
            include_bytes!("../art/code.bin"),
        );
        let iris = texture(
            576,
            576,
            TextureFormat::Rgba8Unorm,
            include_bytes!("../art/iris.bin"),
        );
        let sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let entry = |binding, ty| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let tex = BindingType::Texture {
            sample_type: TextureSampleType::Float { filterable: true },
            view_dimension: TextureViewDimension::D2,
            multisampled: false,
        };
        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                entry(1, tex),
                entry(2, tex),
                entry(3, BindingType::Sampler(SamplerBindingType::Filtering)),
            ],
        });
        let group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&atlas),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::TextureView(&iris),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: BindingResource::Sampler(&sampler),
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[PushConstantRange {
                stages: ShaderStages::VERTEX,
                range: 0..48,
            }],
        });
        let shader = device.create_shader_module(include_wgsl!("eye.wgsl"));
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[VertexBufferLayout {
                    array_stride: 36,
                    step_mode: VertexStepMode::Instance,
                    attributes: &ATTR,
                }],
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(config.format.into())],
            }),
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            group,
            cells,
            epoch: 0,
        }
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.device, &self.config);
    }
    pub fn draw(&mut self, p: [f32; 8]) -> Result<(), SurfaceError> {
        // Refresh the 76 row offsets once per 256 seconds to retain subpixel precision.
        let epoch = p[7] as u32;
        if epoch != self.epoch {
            let mut data = self
                .queue
                .write_buffer_with(&self.cells, 0, BufferSize::new(CELLS.len() as u64).unwrap())
                .unwrap();
            for (dest, src) in data.chunks_exact_mut(36).zip(CELLS.chunks_exact(36)) {
                dest.copy_from_slice(src);
                let phase = f32::from_le_bytes(src[20..24].try_into().unwrap()) as f64;
                let speed = f32::from_le_bytes(src[24..28].try_into().unwrap()) as f64;
                let offset = (phase + speed * 256. * epoch as f64).rem_euclid(1.) as f32;
                dest[20..24].copy_from_slice(&offset.to_le_bytes());
            }
            self.epoch = epoch;
        }
        let output = self.surface.get_current_texture()?;
        let view = output.texture.create_view(&Default::default());
        let mut enc = self.device.create_command_encoder(&Default::default());
        let w = self.config.width as f32;
        let h = self.config.height as f32;
        let a = w.min(h * 1.6).round();
        let b = h.min(w / 1.6).round();
        let mut state = [0f32; 12];
        state[..8].copy_from_slice(&p);
        state[8] = a;
        state[9] = b;
        {
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_viewport(
                ((w - a) * 0.5).floor(),
                ((h - b) * 0.5).floor(),
                a,
                b,
                0.,
                1.,
            );
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_vertex_buffer(0, self.cells.slice(..));
            pass.set_push_constants(ShaderStages::VERTEX, 0, bytemuck::cast_slice(&state));
            pass.draw(0..4, 0..(CELLS.len() / 36) as u32);
        }
        self.queue.submit([enc.finish()]);
        output.present();
        Ok(())
    }
}
