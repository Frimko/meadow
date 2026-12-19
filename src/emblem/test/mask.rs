use super::utils::image;
use crate::emblem::utils::png_mask;

#[test]
fn png_engraving_uses_only_opacity() {
    for kind in [png::ColorType::Rgba, png::ColorType::GrayscaleAlpha] {
        let (side, mask) = png_mask(&image(16, kind)).unwrap();
        assert_eq!(side, 16);
        assert_eq!(mask.len(), 256);
        assert_eq!(&mask[..2], &[70, 0]);
    }
}

#[test]
fn reject_opaque_and_non_square_images() {
    assert!(png_mask(&image(16, png::ColorType::Rgb)).is_err());
    assert!(png_mask(&image(32, png::ColorType::Rgba)).is_err());
}
