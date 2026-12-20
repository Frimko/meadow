use super::types::ViewReady;
use crate::{
    types::{AppError, Result},
    view::View,
};
use wasm_bindgen::JsCast;
use winit::{
    event_loop::{ActiveEventLoop, EventLoopProxy},
    platform::web::WindowAttributesExtWebSys,
    window::Window,
};

fn element(id: &str) -> Option<web_sys::Element> {
    web_sys::window()?.document()?.get_element_by_id(id)
}

pub fn start_view(events: &ActiveEventLoop, proxy: EventLoopProxy<ViewReady>) -> Result<()> {
    // Let CSS size the canvas. Winit observes its physical size and DPI changes.
    let canvas = element("meadow")
        .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        .ok_or("На странице нет canvas#meadow")?;
    let attrs = Window::default_attributes()
        .with_canvas(Some(canvas))
        .with_active(false);
    let window = events.create_window(attrs)?;
    wasm_bindgen_futures::spawn_local(async move {
        let instance = wgpu::util::new_instance_with_webgpu_detection(&Default::default()).await;
        let view = View::new(window, &instance).await.map(Box::new);
        let _ = proxy.send_event(view);
    });
    Ok(())
}

pub fn clear_status() {
    if let Some(element) = element("status") {
        element.set_text_content(None);
    }
}

pub fn fail(events: &ActiveEventLoop, error: AppError) {
    show_error(&error.to_string());
    events.exit();
}

pub fn show_error(error: &str) {
    web_sys::console::error_1(&error.into());
    if let Some(element) = element("status") {
        element.set_text_content(Some(
            "Не удалось открыть сцену. Проверьте поддержку WebGPU или WebGL 2 и аппаратное ускорение браузера.",
        ));
    }
}
