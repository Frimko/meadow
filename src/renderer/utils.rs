use crate::types::Result;
use wgpu::{Adapter, Instance, RequestAdapterOptions, Surface};

pub fn adapter(instance: &Instance, surface: Option<&Surface<'_>>) -> Result<Adapter> {
    let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
        compatible_surface: surface,
        ..Default::default()
    }))?;
    Ok(adapter)
}
