use crate::state::Scene;
use glam::Vec2;

const SIZE: Vec2 = Vec2::new(1280.0, 720.0);

#[test]
fn reversible_half_second() {
    let mut scene = Scene::default();
    assert_eq!(scene.night_mix(), 0.0);
    scene.toggle();
    scene.advance(0.25, SIZE);
    assert_eq!(scene.night_mix(), 0.5);
    scene.toggle();
    assert_eq!(scene.night_mix(), 0.5);
    scene.advance(0.25, SIZE);
    assert_eq!(scene.night_mix(), 0.0);
    scene.toggle();
    scene.advance(0.5, SIZE);
    assert_eq!(scene.night_mix(), 1.0);
    scene.toggle();
    scene.advance(0.5, SIZE);
    assert_eq!(scene.night_mix(), 0.0);
}

#[test]
fn hit_area_tracks_short_side_and_scale() {
    let mut scene = Scene::default();
    for size in [SIZE, SIZE * 2.0, Vec2::new(500.0, 900.0)] {
        let r = size.min_element() * 0.09;
        scene.move_cursor(Some(size * 0.5 + Vec2::X * (r - 1.0)));
        assert!(scene.over_button(size));
        scene.move_cursor(Some(size * 0.5 + Vec2::splat(0.8 * r)));
        assert!(!scene.over_button(size));
    }
}

#[test]
fn only_a_complete_click_toggles() {
    let mut scene = Scene::default();
    scene.move_cursor(Some(Vec2::ZERO));
    scene.mouse(SIZE, true);
    scene.move_cursor(Some(SIZE * 0.5));
    scene.mouse(SIZE, false);
    scene.advance(0.5, SIZE);
    assert_eq!(scene.night_mix(), 0.0);
    scene.mouse(SIZE, true);
    scene.move_cursor(None);
    scene.move_cursor(Some(SIZE * 0.5));
    scene.mouse(SIZE, false);
    scene.advance(0.5, SIZE);
    assert_eq!(scene.night_mix(), 0.0);
    scene.mouse(SIZE, true);
    scene.mouse(SIZE, false);
    scene.advance(0.5, SIZE);
    assert_eq!(scene.night_mix(), 1.0);
}
