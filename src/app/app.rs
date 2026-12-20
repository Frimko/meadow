#![expect(
    clippy::module_inception,
    reason = "app/mod.rs exposes the API and app/app.rs keeps its implementation private"
)]

use super::utils::create_view;
use crate::{
    types::{AppError, Result},
    view::View,
};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::WindowId,
};

/// Run the native event loop until the window closes.
pub fn run() -> Result<()> {
    let events = EventLoop::new()?;
    let mut app = App::default();
    events.run_app(&mut app)?;
    app.error.map_or(Ok(()), Err)
}

#[derive(Default)]
struct App {
    view: Option<View>,
    error: Option<AppError>,
}

impl App {
    fn fail(&mut self, events: &ActiveEventLoop, error: AppError) {
        self.error = Some(error);
        events.exit();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if let Some(view) = &mut self.view {
            view.set_occluded(false);
            return;
        }

        match create_view(events) {
            Ok(view) => self.view = Some(view),
            Err(error) => self.fail(events, error),
        }
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        if let Some(view) = &mut self.view {
            view.set_occluded(true);
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if matches!(event, WindowEvent::CloseRequested) {
            events.exit();
        } else if let Some(view) = &mut self.view
            && let Err(error) = view.handle_event(event)
        {
            self.fail(events, error);
        }
    }
}
