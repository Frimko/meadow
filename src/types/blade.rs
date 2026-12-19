use bytemuck::{Pod, Zeroable};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct Blade {
    pub root: [f32; 3],
    pub height: f32,
    pub shape: [f32; 4],
}
