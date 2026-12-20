#![expect(
    clippy::module_inception,
    reason = "view/mod.rs exposes the API and view/view.rs keeps its implementation private"
)]

use super::{input::Input, utils::surface_config};
use crate::{
    renderer::{self, Renderer},
    state::Scene,
    types::Result,
};
use glam::Vec2;
use std::sync::Arc;
use web_time::Instant;
use winit::{
    event::WindowEvent,
    window::{CursorIcon, Window},
};

pub struct View {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    scene: Scene,
    last: Instant,
    occluded: bool,
    pointing: bool,
    input: Input,
}

impl View {
    pub async fn new(window: Window, instance: &wgpu::Instance) -> Result<Self> {
        let window = Arc::new(window);
        let surface = instance.create_surface(window.clone())?;
        let adapter = renderer::adapter(instance, Some(&surface)).await?;
        let initial = window.inner_size();
        let (width, height) = (initial.width.max(1), initial.height.max(1));
        let config = surface_config(&surface, &adapter, width, height)?;
        let renderer = Renderer::new(&adapter, width, height, config.format).await?;
        let mut view = Self {
            window,
            surface,
            config,
            renderer,
            scene: Scene::default(),
            last: Instant::now(),
            occluded: false,
            pointing: false,
            input: Input::default(),
        };
        // The window can resize while the graphics device is being initialized.
        let current = view.window.inner_size();
        view.resize(current.width, current.height);
        Ok(view)
    }

    fn size(&self) -> Vec2 {
        Vec2::new(self.config.width as f32, self.config.height as f32)
    }

    fn visible(&self) -> bool {
        !self.occluded && self.config.width != 0 && self.config.height != 0
    }

    fn resize(&mut self, width: u32, height: u32) {
        let was_visible = self.visible();
        self.config.width = width;
        self.config.height = height;
        if width > 0 && height > 0 {
            self.surface.configure(&self.renderer.device, &self.config);
            self.renderer.resize(width, height);
            self.window.request_redraw();
        }
        if !was_visible {
            self.last = Instant::now();
        }
    }

    fn draw(&mut self) -> Result<()> {
        if !self.visible() {
            return Ok(());
        }
        let now = Instant::now();
        self.scene
            .advance((now - self.last).as_secs_f32().min(0.1), self.size());
        self.last = now;
        let over = self.scene.over_button(self.size());
        if over != self.pointing {
            self.window.set_cursor(if over {
                CursorIcon::Pointer
            } else {
                CursorIcon::Default
            });
            self.pointing = over;
        }
        self.window.request_redraw();
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                let size = self.window.inner_size();
                self.resize(size.width, size.height);
                return Ok(());
            }
            Err(wgpu::SurfaceError::Timeout | wgpu::SurfaceError::Other) => return Ok(()),
            Err(error) => return Err(error.into()),
        };
        let view = frame.texture.create_view(&Default::default());
        self.renderer.render(&view, &self.scene);
        self.window.pre_present_notify();
        frame.present();
        Ok(())
    }

    pub fn set_occluded(&mut self, hidden: bool) {
        self.occluded = hidden;
        if !hidden {
            self.last = Instant::now();
            self.window.request_redraw();
        }
    }

    pub fn handle_event(&mut self, event: WindowEvent) -> Result<()> {
        match event {
            WindowEvent::Resized(size) => self.resize(size.width, size.height),
            WindowEvent::Occluded(hidden) => self.set_occluded(hidden),
            WindowEvent::RedrawRequested => self.draw()?,
            event => {
                let size = self.size();
                self.input.handle(&mut self.scene, size, event);
            }
        }
        Ok(())
    }
}
