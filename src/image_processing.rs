use base64::Engine;
use image::RgbaImage;
use std::io::Cursor;

pub fn encode_to_base64(img: RgbaImage) -> (String, u32, u32, u32, u32) {
    let orig_width = img.width();
    let orig_height = img.height();

    let dynamic_img = image::DynamicImage::ImageRgba8(img);
    let resized = dynamic_img.resize(1920, 1080, image::imageops::FilterType::Triangle);

    let mut bytes: Vec<u8> = Vec::new();
    resized
        .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
        .unwrap();

    let new_width = resized.width();
    let new_height = resized.height();

    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);

    return (b64, orig_width, orig_height, new_width, new_height);
}
