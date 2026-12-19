#![expect(
    clippy::module_inception,
    reason = "app/mod.rs exposes the API and app/app.rs keeps its implementation private"
)]

use super::desktop::Desktop;
use crate::types::{AppError, Result};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::WindowId,
};

/// Run the application on the main thread until the window closes.
pub fn run() -> Result<()> {
    let events = EventLoop::new()?;
    let mut app = App::default();
    events.run_app(&mut app)?;
    if let Some(error) = app.error {
        return Err(error);
    }
    Ok(())
}

#[derive(Default)]
struct App {
    desktop: Option<Desktop>,
    error: Option<AppError>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if let Some(desktop) = &mut self.desktop {
            desktop.set_occluded(false);
            return;
        }
        match Desktop::new(events) {
            Ok(desktop) => self.desktop = Some(desktop),
            Err(error) => {
                self.error = Some(error);
                events.exit();
            }
        }
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        if let Some(desktop) = &mut self.desktop {
            desktop.set_occluded(true);
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(desktop) = &mut self.desktop else {
            return;
        };
        if matches!(event, WindowEvent::CloseRequested) {
            events.exit();
        } else if let Err(error) = desktop.handle_event(event) {
            self.error = Some(error);
            events.exit();
        }
    }
}
