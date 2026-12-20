use crate::{state::Scene, view::input::Input};
use glam::Vec2;
use winit::event::{TouchPhase::*, WindowEvent};

const SIZE: Vec2 = Vec2::new(720.0, 1280.0);
const CENTER: Vec2 = Vec2::new(360.0, 640.0);

#[test]
fn a_tap_toggles_once_and_clears_hover() {
    let mut scene = Scene::default();
    let mut input = Input::default();
    input.touch(&mut scene, SIZE, 1, Started, CENTER);
    input.touch(&mut scene, SIZE, 2, Started, CENTER);
    input.touch(&mut scene, SIZE, 2, Ended, CENTER);
    scene.advance(0.5, SIZE);
    assert_eq!(scene.night_mix(), 0.0);
    input.touch(&mut scene, SIZE, 1, Ended, CENTER);
    scene.advance(0.5, SIZE);
    assert_eq!(scene.night_mix(), 1.0);
    assert!(!scene.over_button(SIZE));
}

#[test]
fn cancelled_or_outside_taps_leave_daylight_unchanged() {
    let mut scene = Scene::default();
    let mut input = Input::default();
    input.touch(&mut scene, SIZE, 1, Started, CENTER);
    input.touch(&mut scene, SIZE, 1, Cancelled, CENTER);
    scene.advance(0.5, SIZE);
    assert_eq!(scene.night_mix(), 0.0);
    input.touch(&mut scene, SIZE, 2, Started, CENTER);
    input.touch(&mut scene, SIZE, 2, Ended, Vec2::ZERO);
    scene.advance(0.5, SIZE);
    assert_eq!(scene.night_mix(), 0.0);
    input.touch(&mut scene, SIZE, 3, Started, CENTER);
    input.handle(&mut scene, SIZE, WindowEvent::Focused(false));
    input.touch(&mut scene, SIZE, 3, Ended, CENTER);
    scene.advance(0.5, SIZE);
    assert_eq!(scene.night_mix(), 0.0);
}
