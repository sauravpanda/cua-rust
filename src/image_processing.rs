use base64::Engine;
use image::RgbaImage;
use std::io::Cursor;

pub fn encode_to_base64(img: RgbaImage) -> String {
    let dynamic_img = image::DynamicImage::ImageRgba8(img);
    let resized = dynamic_img.resize(1920, 1080, image::imageops::FilterType::Triangle);

    let mut bytes: Vec<u8> = Vec::new();
    resized
        .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
        .unwrap();

    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);

    return b64;
}
