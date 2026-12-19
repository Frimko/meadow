use crate::types::Vertex;
use glam::{Vec3, vec3};

fn elevation(x: f32, z: f32) -> f32 {
    let rolls = 0.62 * (x * 0.26 + z * 0.14).sin()
        + 0.36 * (z * 0.36 - x * 0.11).sin()
        + 0.18 * (z * 0.17 + x * 0.56).cos();
    (z / 16.0).min(1.0) * rolls + z * 0.023 + x.abs().min(30.0) * 0.032
}

pub fn point(x: f32, z: f32) -> Vec3 {
    vec3(x, elevation(x, z), z)
}

pub fn vertex(p: Vec3, color: Vec3, flex: f32, surface: f32) -> Vertex {
    Vertex {
        position: p.to_array(),
        color: color.to_array(),
        flex,
        surface,
    }
}
