use super::utils::{output, save};
use crate::{
    renderer::{Renderer, adapter},
    state::Scene,
    types::Result,
};
use std::time::Instant;
use wgpu::{Instance, PollType, TextureFormat};

#[test]
#[ignore = "Requires a GPU. Writes reference frames into target/previews."]
fn render_previews() -> Result<()> {
    let adapter = pollster::block_on(adapter(&Instance::default(), None))?;
    println!("GPU: {:?}", adapter.get_info());
    let mut renderer = pollster::block_on(Renderer::new(
        &adapter,
        1280,
        720,
        TextureFormat::Rgba8UnormSrgb,
    ))?;
    println!(
        "{} blades, {} scene vertices",
        renderer.blade_count, renderer.mesh_count
    );
    let mut scene = Scene::default();
    let landscape = output(&renderer.device, 1280, 720);
    let view = landscape.create_view(&Default::default());
    for name in ["day", "evening", "night"] {
        renderer.render(&view, &scene);
        save(&renderer, &landscape, name)?;
        if name == "day" {
            scene.toggle();
        }
        scene.advance(0.25, renderer.size);
    }
    let start = Instant::now();
    for _ in 0..120 {
        scene.advance(1.0 / 60.0, renderer.size);
        renderer.render(&view, &scene);
    }
    renderer.device.poll(PollType::wait_indefinitely())?;
    println!(
        "1280x720 offscreen: {:.1} frames/s",
        120.0 / start.elapsed().as_secs_f64()
    );
    renderer.resize(540, 900);
    let portrait = output(&renderer.device, 540, 900);
    scene.toggle();
    scene.advance(0.8, renderer.size);
    renderer.render(&portrait.create_view(&Default::default()), &scene);
    save(&renderer, &portrait, "portrait")?;
    Ok(())
}
