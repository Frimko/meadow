struct Frame {
    // Surface width and height in physical pixels, animation seconds, night mix.
    screen: vec4f,
    // Button center, radius, age of the last ripple.
    button: vec4f,
    // Hover strength, sRGB output flag.
    style: vec4f,
}
@group(0) @binding(0) var<uniform> frame: Frame;

const TAU = 6.28318530718;
const HORIZON = 0.495;
fn aspect() -> f32 { return frame.screen.x/frame.screen.y; }
fn focal() -> f32 { return max(1.0,aspect()/3.9); }
fn time() -> f32 { return frame.screen.z; }
fn night() -> f32 { return frame.screen.w; }
fn hash(p: vec2f) -> f32 {
    var a = fract(vec3f(p.xyx)*vec3f(0.1031,0.1030,0.0973));
    a += dot(a, a.yzx+33.33);
    return fract((a.x+a.y)*a.z);
}
fn noise(p: vec2f) -> f32 {
    let c = floor(p);
    let f = fract(p);
    let s = f*f*(3.0-2.0*f);
    return mix(mix(hash(c),hash(c+vec2f(1,0)),s.x),
               mix(hash(c+vec2f(0,1)),hash(c+vec2f(1,1)),s.x),s.y);
}
fn gaussian(x:f32) -> f32 { return exp(-x*x); }
fn project(p: vec3f) -> vec4f {
    // Perspective projection looking down +Z from 1.5 m above the field.
    return vec4f(2.0*focal()*p.x/aspect(),2.0*focal()*(p.y-1.5)+(1.0-2.0*HORIZON)*p.z,p.z-0.1,p.z);
}
struct ScreenPoint {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
}
@vertex
fn fullscreen(@builtin(vertex_index) vertex:u32) -> ScreenPoint {
    let uv = vec2f(f32((vertex<<1u)&2u),f32(vertex&2u));
    return ScreenPoint(vec4f(2.0*uv.x-1.0,1.0-2.0*uv.y,1.0,1.0),uv);
}
