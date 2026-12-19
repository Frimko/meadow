use crate::{renderer::Renderer, types::Result};
use std::io::BufWriter;
use wgpu::*;

pub fn output(device: &Device, w: u32, h: u32) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: Some("Screenshot"),
        size: Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        format: TextureFormat::Rgba8UnormSrgb,
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

pub fn save(renderer: &Renderer, texture: &Texture, name: &str) -> Result<()> {
    let (w, h) = (texture.width(), texture.height());
    let row = (w * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let read = renderer.device.create_buffer(&BufferDescriptor {
        label: Some("Pixels"),
        size: u64::from(row) * u64::from(h),
        usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = renderer.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        TexelCopyBufferInfo {
            buffer: &read,
            layout: TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: None,
            },
        },
        texture.size(),
    );
    renderer.queue.submit([encoder.finish()]);
    let slice = read.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(MapMode::Read, move |r| tx.send(r).unwrap());
    renderer.device.poll(PollType::wait_indefinitely())?;
    rx.recv()??;
    let data = slice.get_mapped_range();
    let pixels = data
        .chunks_exact(row as usize)
        .flat_map(|line| line[..4 * w as usize].iter().copied())
        .collect::<Vec<_>>();
    std::fs::create_dir_all("target/previews")?;
    let file = std::fs::File::create(format!("target/previews/{name}.png"))?;
    let mut png = png::Encoder::new(BufWriter::new(file), w, h);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    let mut writer = png.write_header()?;
    writer.write_image_data(&pixels)?;
    writer.finish()?;
    Ok(())
}
