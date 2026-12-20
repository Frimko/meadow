use super::constants::START_SIZE;
use crate::{types::Result, view::View};
use winit::{dpi::LogicalSize, event_loop::ActiveEventLoop, window::Window};

pub fn create_view(events: &ActiveEventLoop) -> Result<View> {
    let attrs = Window::default_attributes()
        .with_title("Meadow")
        .with_inner_size(LogicalSize::new(START_SIZE.0, START_SIZE.1))
        .with_resizable(true);
    let window = events.create_window(attrs)?;
    pollster::block_on(View::new(window, &wgpu::Instance::default()))
}
