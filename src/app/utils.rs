use crate::types::Result;
use wgpu::{Adapter, PresentMode, Surface, SurfaceConfiguration, TextureFormat};

pub fn surface_format(formats: &[TextureFormat], default: TextureFormat) -> TextureFormat {
    formats
        .iter()
        .copied()
        .find(TextureFormat::is_srgb)
        .unwrap_or(default)
}

pub fn surface_config(
    surface: &Surface<'_>,
    adapter: &Adapter,
    width: u32,
    height: u32,
) -> Result<SurfaceConfiguration> {
    let mut config = surface
        .get_default_config(adapter, width, height)
        .ok_or("Нет подходящего формата окна")?;
    config.format = surface_format(&surface.get_capabilities(adapter).formats, config.format);
    config.present_mode = PresentMode::AutoVsync;
    Ok(config)
}
