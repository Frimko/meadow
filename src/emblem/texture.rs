use super::utils::{default_mask, png_mask};
use crate::types::Result;
use wgpu::{util::DeviceExt, *};

pub fn texture(device: &Device, queue: &Queue) -> Result<TextureView> {
    let data = include_bytes!(concat!(env!("OUT_DIR"), "/emblem.png"));
    let (side, bytes) = if data.is_empty() {
        default_mask()
    } else {
        png_mask(data)?
    };
    let texture = device.create_texture_with_data(
        queue,
        &TextureDescriptor {
            label: Some("Leaf and dew"),
            size: Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R8Unorm,
            usage: TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        util::TextureDataOrder::LayerMajor,
        &bytes,
    );
    Ok(texture.create_view(&Default::default()))
}
