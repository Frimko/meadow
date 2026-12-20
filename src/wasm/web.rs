use super::{
    types::ViewReady,
    utils::{clear_status, fail, show_error, start_view},
};
use crate::{types::Result, view::View};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    platform::web::EventLoopExtWebSys,
    window::WindowId,
};

/// Schedule the event loop without blocking the browser's main thread.
pub fn run() -> Result<()> {
    std::panic::set_hook(Box::new(|info| show_error(&info.to_string())));
    let events = EventLoop::<ViewReady>::with_user_event().build()?;
    let app = WebApp::Starting(events.create_proxy());
    events.spawn_app(app);
    Ok(())
}

enum WebApp {
    Starting(EventLoopProxy<ViewReady>),
    Loading,
    Ready(Box<View>),
}

impl ApplicationHandler<ViewReady> for WebApp {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        match self {
            Self::Starting(proxy) => match start_view(events, proxy.clone()) {
                Ok(()) => *self = Self::Loading,
                Err(error) => fail(events, error),
            },
            Self::Loading => {}
            Self::Ready(view) => view.set_occluded(false),
        }
    }

    fn user_event(&mut self, events: &ActiveEventLoop, result: ViewReady) {
        match result {
            Ok(view) => {
                *self = Self::Ready(view);
                clear_status();
            }
            Err(error) => fail(events, error),
        }
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        if let Self::Ready(view) = self {
            view.set_occluded(true);
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if matches!(event, WindowEvent::CloseRequested) {
            events.exit();
        } else if let Self::Ready(view) = self
            && let Err(error) = view.handle_event(event)
        {
            fail(events, error);
        }
    }
}
