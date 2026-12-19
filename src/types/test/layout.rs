use crate::types::{Blade, Vertex};
use std::mem::offset_of;

#[test]
fn vertex_matches_two_vec3_and_one_vec2() {
    assert_eq!(size_of::<Vertex>(), 32);
    assert_eq!(offset_of!(Vertex, position), 0);
    assert_eq!(offset_of!(Vertex, color), 12);
    assert_eq!(offset_of!(Vertex, flex), 24);
    assert_eq!(offset_of!(Vertex, surface), 28);
}

#[test]
fn blade_matches_two_vec4() {
    assert_eq!(size_of::<Blade>(), 32);
    assert_eq!(offset_of!(Blade, root), 0);
    assert_eq!(offset_of!(Blade, height), 12);
    assert_eq!(offset_of!(Blade, shape), 16);
}
