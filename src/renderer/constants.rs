use wgpu::TextureFormat;

// The intermediate texture contains artist-selected display colors. We do the
// conversion to linear RGB once, at presentation to an sRGB surface.
pub const WORLD: TextureFormat = TextureFormat::Rgba8Unorm;
pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;
pub const SAMPLES: u32 = 4;
