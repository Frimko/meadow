pub fn image(h: u32, kind: png::ColorType) -> Vec<u8> {
    let mut bytes = vec![];
    let mut encoder = png::Encoder::new(&mut bytes, 16, h);
    encoder.set_color(kind);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let mut data = vec![0; 16 * h as usize * kind.samples()];
    data[0] = 255;
    data[kind.samples() - 1] = 70;
    writer.write_image_data(&data).unwrap();
    writer.finish().unwrap();
    bytes
}
