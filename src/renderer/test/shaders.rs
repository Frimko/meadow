use crate::renderer::shaders::SHADERS;
use wgpu::naga;

#[test]
fn validate_wgsl() {
    let module = naga::front::wgsl::parse_str(SHADERS)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(SHADERS)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{}", e.emit_to_string(SHADERS)));
}
