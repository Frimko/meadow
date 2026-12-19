use super::constants::{RADIUS, TRANSITION};
use glam::Vec2;
use std::f32::consts::TAU;

#[derive(Default)]
pub struct Scene {
    pub time: f32,
    pub hover: f32,
    night: bool,
    phase: f32,
    click_time: Option<f32>,
    cursor: Option<Vec2>,
    armed: bool,
}

impl Scene {
    pub fn night_mix(&self) -> f32 {
        self.phase * self.phase * (3.0 - 2.0 * self.phase)
    }

    pub fn toggle(&mut self) {
        self.night = !self.night;
        self.click_time = Some(self.time);
    }

    pub fn ripple_age(&self) -> f32 {
        self.click_time.map_or(2.0, |t| (self.time - t).min(2.0))
    }

    // Center and radius share physical pixels with winit cursor events, even on Retina.
    pub fn button(&self, size: Vec2) -> [f32; 4] {
        let r = size.min_element() * RADIUS;
        let y = size.y * 0.5 + r * 0.038 * (self.time * TAU / 5.2).sin();
        let press = (1.0 - self.ripple_age() * 6.0).max(0.0);
        [
            size.x * 0.5,
            y,
            r * (1.0 + 0.07 * self.hover - 0.06 * press),
            self.ripple_age(),
        ]
    }

    pub fn over_button(&self, size: Vec2) -> bool {
        let [x, y, r, _] = self.button(size);
        self.cursor
            .is_some_and(|p| p.distance(Vec2::new(x, y)) <= r)
    }

    pub fn move_cursor(&mut self, pos: Option<Vec2>) {
        self.cursor = pos;
        if pos.is_none() {
            self.armed = false;
        }
    }

    pub fn mouse(&mut self, size: Vec2, pressed: bool) {
        let over = self.over_button(size);
        if !pressed && self.armed && over {
            self.toggle();
        }
        self.armed = pressed && over;
    }

    pub fn advance(&mut self, dt: f32, size: Vec2) {
        self.time += dt;
        let delta = if self.night { dt } else { -dt };
        self.phase = (self.phase + delta / TRANSITION).clamp(0.0, 1.0);
        let target = if self.over_button(size) { 1.0 } else { 0.0 };
        self.hover += (target - self.hover) * (1.0 - (-14.0 * dt).exp());
    }
}
