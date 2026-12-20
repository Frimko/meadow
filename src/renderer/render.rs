use super::{
    constants::{DEPTH, SAMPLES, WORLD},
    shaders::SHADERS,
    targets::Targets,
};
use crate::{
    emblem,
    landscape::Landscape,
    state::Scene,
    types::{Blade, Result, Vertex},
};
use glam::Vec2;
use wgpu::{util::DeviceExt, *};

pub struct Renderer {
    pub device: Device,
    pub queue: Queue,
    pub size: Vec2,
    srgb: bool,
    uniforms: Buffer,
    frame: BindGroup,
    reflection_layout: BindGroupLayout,
    emblem: TextureView,
    targets: Targets,
    sky: RenderPipeline,
    solid: RenderPipeline,
    grass: RenderPipeline,
    motes: RenderPipeline,
    present: RenderPipeline,
    drop: RenderPipeline,
    mesh: Buffer,
    pub mesh_count: u32,
    blades: Buffer,
    pub blade_count: u32,
}

impl Renderer {
    pub async fn new(adapter: &Adapter, w: u32, h: u32, format: TextureFormat) -> Result<Self> {
        let limits = if adapter.get_info().backend == Backend::Gl {
            Limits::downlevel_webgl2_defaults()
        } else {
            Limits::default()
        };
        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: Some("Meadow"),
                required_limits: limits.using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await?;
        let uniforms = device.create_buffer(&BufferDescriptor {
            label: Some("Frame data"),
            size: 48,
            mapped_at_creation: false,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });
        let frame_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("Frame layout"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX_FRAGMENT,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let frame = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Frame"),
            layout: &frame_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let texture_entry = |binding| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let reflection_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("Reflection layout"),
            entries: &[
                texture_entry(0),
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
                texture_entry(2),
            ],
        });
        let world_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("World"),
            bind_group_layouts: &[&frame_layout],
            push_constant_ranges: &[],
        });
        let final_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Composite"),
            bind_group_layouts: &[&frame_layout, &reflection_layout],
            push_constant_ranges: &[],
        });
        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Meadow WGSL"),
            source: ShaderSource::Wgsl(SHADERS.into()),
        });
        let pipeline = |vs,
                        fs,
                        buffers: &[VertexBufferLayout],
                        world: bool,
                        depth_write_enabled: bool,
                        blend,
                        topology| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(fs),
                layout: Some(if world { &world_layout } else { &final_layout }),
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    buffers,
                    compilation_options: Default::default(),
                },
                fragment: Some(FragmentState {
                    module: &shader,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState {
                        format: if world { WORLD } else { format },
                        blend,
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                primitive: PrimitiveState {
                    topology,
                    ..Default::default()
                },
                depth_stencil: world.then_some(DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled,
                    depth_compare: CompareFunction::LessEqual,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: MultisampleState {
                    count: if world { SAMPLES } else { 1 },
                    ..Default::default()
                },
                multiview: None,
                cache: None,
            })
        };
        let list = PrimitiveTopology::TriangleList;
        let alpha = Some(BlendState::ALPHA_BLENDING);
        let sky = pipeline("fullscreen", "sky_color", &[], true, false, None, list);
        let solid = pipeline(
            "terrain",
            "paint",
            &[VertexBufferLayout {
                array_stride: size_of::<Vertex>() as u64,
                step_mode: VertexStepMode::Vertex,
                attributes: &vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x2],
            }],
            true,
            true,
            None,
            list,
        );
        let grass = pipeline(
            "blade",
            "paint",
            &[VertexBufferLayout {
                array_stride: size_of::<Blade>() as u64,
                step_mode: VertexStepMode::Instance,
                attributes: &vertex_attr_array![0=>Float32x4,1=>Float32x4],
            }],
            true,
            true,
            None,
            PrimitiveTopology::TriangleStrip,
        );
        let motes = pipeline("pollen", "glow", &[], true, false, alpha, list);
        let present = pipeline("fullscreen", "finish", &[], false, false, None, list);
        let drop = pipeline("dome", "silver", &[], false, false, alpha, list);
        let landscape = Landscape::new();
        let geometry = |name, contents| {
            device.create_buffer_init(&util::BufferInitDescriptor {
                label: Some(name),
                contents,
                usage: BufferUsages::VERTEX,
            })
        };
        let mesh = geometry("Meadow", bytemuck::cast_slice(&landscape.mesh));
        let blades = geometry("Grass", bytemuck::cast_slice(&landscape.blades));
        let emblem = emblem::texture(&device, &queue)?;
        let targets = Targets::new(&device, &reflection_layout, &emblem, w, h);
        Ok(Self {
            device,
            queue,
            size: Vec2::new(w as f32, h as f32),
            srgb: format.is_srgb(),
            uniforms,
            frame,
            reflection_layout,
            emblem,
            targets,
            sky,
            solid,
            grass,
            motes,
            present,
            drop,
            mesh,
            blades,
            mesh_count: landscape.mesh.len() as u32,
            blade_count: landscape.blades.len() as u32,
        })
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        let size = Vec2::new(w as f32, h as f32);
        if self.size != size {
            self.size = size;
            self.targets = Targets::new(&self.device, &self.reflection_layout, &self.emblem, w, h);
        }
    }

    pub fn render(&self, output: &TextureView, scene: &Scene) {
        let data = [
            [self.size.x, self.size.y, scene.time, scene.night_mix()],
            scene.button(self.size),
            [scene.hover, if self.srgb { 1.0 } else { 0.0 }, 0.0, 0.0],
        ];
        self.queue
            .write_buffer(&self.uniforms, 0, bytemuck::cast_slice(&data));
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Wind and landscape"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &self.targets.color,
                    depth_slice: None,
                    resolve_target: Some(&self.targets.world),
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.targets.depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.0),
                        store: StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.frame, &[]);
            pass.set_pipeline(&self.solid);
            pass.set_vertex_buffer(0, self.mesh.slice(..));
            pass.draw(0..self.mesh_count, 0..1);
            pass.set_pipeline(&self.grass);
            pass.set_vertex_buffer(0, self.blades.slice(..));
            pass.draw(0..10, 0..self.blade_count);
            pass.set_pipeline(&self.sky);
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&self.motes);
            pass.draw(0..6, 0..175);
        }
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Liquid metal"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: output,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_bind_group(0, &self.frame, &[]);
            pass.set_bind_group(1, &self.targets.reflection, &[]);
            pass.set_pipeline(&self.present);
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&self.drop);
            pass.draw(0..6 * 128 * 40, 0..1);
        }
        self.queue.submit([encoder.finish()]);
    }
}
