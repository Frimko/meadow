use crate::state::Scene;
use glam::Vec2;
use winit::{
    event::{MouseButton, TouchPhase, WindowEvent},
    keyboard::{Key, NamedKey},
};

#[derive(Default)]
pub struct Input {
    active_touch: Option<u64>,
}

impl Input {
    pub fn handle(&mut self, scene: &mut Scene, size: Vec2, event: WindowEvent) {
        match event {
            WindowEvent::Focused(false) => {
                self.active_touch = None;
                scene.move_cursor(None);
            }
            WindowEvent::Touch(touch) => {
                let p = touch.location;
                let position = Vec2::new(p.x as f32, p.y as f32);
                self.touch(scene, size, touch.id, touch.phase, position);
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !event.repeat =>
            {
                if matches!(
                    event.logical_key,
                    Key::Named(NamedKey::Enter | NamedKey::Space)
                ) {
                    scene.toggle();
                }
            }
            // A second pointer must not complete an ongoing tap.
            _ if self.active_touch.is_some() => {}
            WindowEvent::CursorMoved { position, .. } => {
                scene.move_cursor(Some(Vec2::new(position.x as f32, position.y as f32)));
            }
            WindowEvent::CursorLeft { .. } => scene.move_cursor(None),
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                scene.mouse(size, state.is_pressed());
            }
            _ => {}
        }
    }

    pub fn touch(&mut self, scene: &mut Scene, size: Vec2, id: u64, phase: TouchPhase, pos: Vec2) {
        if phase == TouchPhase::Started && self.active_touch.is_none() {
            self.active_touch = Some(id);
        }
        if self.active_touch != Some(id) {
            return;
        }
        scene.move_cursor(Some(pos));
        match phase {
            TouchPhase::Started => scene.mouse(size, true),
            TouchPhase::Moved => {}
            TouchPhase::Ended | TouchPhase::Cancelled => {
                if phase == TouchPhase::Ended {
                    scene.mouse(size, false);
                }
                self.active_touch = None;
                scene.move_cursor(None);
            }
        }
    }
}
