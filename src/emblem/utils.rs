use crate::types::Result;
use glam::{Vec2, vec2};
use std::f32::consts::FRAC_1_SQRT_2;
use std::io::Cursor;

/// Returns whether a point in the unit square lies inside the leaf or dew drop.
pub fn covered(p: Vec2) -> bool {
    let v = p - vec2(0.44, 0.435);
    let u = (v.x - v.y) * FRAC_1_SQRT_2;
    let q = (v.x + v.y) * FRAC_1_SQRT_2;
    let t = (u + 0.317) / 0.82;
    let width = 0.218 * (4.0 * t * (1.0 - t)).max(0.0).powf(0.78) * (1.29 - 0.8 * t);
    let leaf = (q + t * t * 0.095 - 0.01).abs() < width;
    let vein = q - 0.01 + 0.085 * (u * 4.5 + 0.7).sin();
    let stem = u > -0.52 && u < -0.28 && vein.abs() < 0.023;
    let slit = u < 0.255 && u > -0.25 && vein.abs() < 0.025 * (1.0 - (u + 0.25) / 0.505);
    let bead = p - vec2(0.744, 0.738);
    let water = if bead.y < 0.0 {
        bead.y > -0.253 && bead.x.abs() < 0.132 * (1.0 + bead.y / 0.253).powf(0.70)
    } else {
        bead.length() < 0.132
    };
    let glint = (bead - vec2(-0.057, 0.027)).length() < 0.026;
    (leaf && !slit) || stem || (water && !glint)
}

pub fn default_mask() -> (u32, Vec<u8>) {
    const SIDE: u32 = 256;
    let bytes = (0..SIDE * SIDE)
        .map(|i| {
            let p = vec2((i % SIDE) as f32, (i / SIDE) as f32) + Vec2::splat(0.5);
            if covered(p / SIDE as f32) { 255 } else { 0 }
        })
        .collect();
    (SIDE, bytes)
}

pub fn png_mask(data: &[u8]) -> Result<(u32, Vec<u8>)> {
    let mut decoder = png::Decoder::new(Cursor::new(data));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info()?;
    let (w, h) = reader.info().size();
    if w != h || !(16..=2048).contains(&w) {
        return Err("emblem.png must be square, 16–2048 pixels".into());
    }
    let mut buf = vec![0; reader.output_buffer_size().ok_or("PNG too large")?];
    let frame = reader.next_frame(&mut buf)?;
    let stride = match frame.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::GrayscaleAlpha => 2,
        _ => return Err("emblem.png requires an alpha channel".into()),
    };
    Ok((
        w,
        buf[..frame.buffer_size()]
            .chunks_exact(stride)
            .map(|p| p[stride - 1])
            .collect(),
    ))
}
