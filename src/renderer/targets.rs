use super::constants::{DEPTH, SAMPLES, WORLD};
use wgpu::*;

pub struct Targets {
    pub color: TextureView,
    pub depth: TextureView,
    pub world: TextureView,
    pub reflection: BindGroup,
}

impl Targets {
    pub fn new(
        device: &Device,
        layout: &BindGroupLayout,
        emblem: &TextureView,
        w: u32,
        h: u32,
    ) -> Self {
        // Keep the 3D pass affordable on Retina while rendering the metal and
        // engraving at the full native resolution of the window.
        let scale = (2_073_600.0 / (w as f32 * h as f32)).sqrt().min(1.0);
        let size = Extent3d {
            width: ((w as f32 * scale).round() as u32).max(1),
            height: ((h as f32 * scale).round() as u32).max(1),
            depth_or_array_layers: 1,
        };
        let texture = |name, format, count| {
            let mut usage = TextureUsages::RENDER_ATTACHMENT;
            if count == 1 {
                usage |= TextureUsages::TEXTURE_BINDING;
            }
            device
                .create_texture(&TextureDescriptor {
                    label: Some(name),
                    size,
                    mip_level_count: 1,
                    sample_count: count,
                    dimension: TextureDimension::D2,
                    format,
                    usage,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let world = texture("Landscape reflection", WORLD, 1);
        let sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let reflection = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Landscape and engraving"),
            layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&world),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&sampler),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::TextureView(emblem),
                },
            ],
        });
        Self {
            color: texture("Multisample color", WORLD, SAMPLES),
            depth: texture("Depth", DEPTH, SAMPLES),
            world,
            reflection,
        }
    }
}
