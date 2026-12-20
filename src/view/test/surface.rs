use crate::view::utils::surface_format;
use wgpu::TextureFormat::{Bgra8Unorm, Bgra8UnormSrgb, Rgba8Unorm, Rgba8UnormSrgb};

#[test]
fn prefers_first_srgb_format() {
    let formats = [Bgra8Unorm, Rgba8UnormSrgb, Bgra8UnormSrgb];
    assert_eq!(surface_format(&formats, Bgra8Unorm), Rgba8UnormSrgb);
}

#[test]
fn retains_device_default_without_srgb() {
    assert_eq!(
        surface_format(&[Rgba8Unorm, Bgra8Unorm], Bgra8Unorm),
        Bgra8Unorm
    );
}
