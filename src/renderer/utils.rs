use crate::types::Result;
use wgpu::{Adapter, Instance, RequestAdapterOptions, Surface};

pub async fn adapter(instance: &Instance, surface: Option<&Surface<'_>>) -> Result<Adapter> {
    let adapter = instance
        .request_adapter(&RequestAdapterOptions {
            compatible_surface: surface,
            ..Default::default()
        })
        .await?;
    Ok(adapter)
}
