use super::utils::surface_config;
use crate::{
    renderer::{self, Renderer},
    state::{START_SIZE, Scene},
    types::Result,
};
use glam::Vec2;
use std::{sync::Arc, time::Instant};
use winit::{
    dpi::LogicalSize,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::ActiveEventLoop,
    window::{CursorIcon, Window},
};

pub struct Desktop {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    scene: Scene,
    last: Instant,
    occluded: bool,
    pointing: bool,
}

impl Desktop {
    pub fn new(events: &ActiveEventLoop) -> Result<Self> {
        let attrs = Window::default_attributes()
            .with_title("Meadow")
            .with_inner_size(LogicalSize::new(START_SIZE.0, START_SIZE.1))
            .with_resizable(true);
        let window = Arc::new(events.create_window(attrs)?);
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window.clone())?;
        let initial = window.inner_size();
        let (width, height) = (initial.width.max(1), initial.height.max(1));
        let adapter = renderer::adapter(&instance, Some(&surface))?;
        let config = surface_config(&surface, &adapter, width, height)?;
        let renderer = Renderer::new(&adapter, width, height, config.format)?;
        surface.configure(&renderer.device, &config);
        window.request_redraw();
        Ok(Self {
            window,
            surface,
            config,
            renderer,
            scene: Scene::default(),
            last: Instant::now(),
            occluded: false,
            pointing: false,
        })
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
            WindowEvent::CursorMoved { position, .. } => {
                self.scene
                    .move_cursor(Some(Vec2::new(position.x as f32, position.y as f32)));
            }
            WindowEvent::CursorLeft { .. } | WindowEvent::Focused(false) => {
                self.scene.move_cursor(None)
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                self.scene
                    .mouse(self.size(), state == ElementState::Pressed);
            }
            WindowEvent::RedrawRequested => self.draw()?,
            _ => {}
        }
        Ok(())
    }
}
