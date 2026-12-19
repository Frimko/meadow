use crate::landscape::Landscape;

#[test]
fn generates_complete_triangles_and_grass_blades() {
    let landscape = Landscape::new();
    assert!(!landscape.mesh.is_empty());
    assert_eq!(landscape.mesh.len() % 3, 0);
    assert!(
        landscape
            .mesh
            .iter()
            .all(|v| v.position.iter().all(|x| x.is_finite()))
    );
    assert!(!landscape.blades.is_empty());
    assert!(
        landscape
            .blades
            .iter()
            .all(|b| b.height > 0.0 && b.shape[0] > 0.0)
    );
}
