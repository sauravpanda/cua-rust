use base64::Engine;
use image::{Rgba, RgbaImage};
use std::io::Cursor;

pub fn save_debug_image(img: &RgbaImage, path: &str, click_x: Option<i32>, click_y: Option<i32>) {
    let mut debug_img = img.clone();

    // If we have click coordinates, draw a red crosshair
    if let (Some(x), Some(y)) = (click_x, click_y) {
        let red = Rgba([255, 0, 0, 255]);

        for dx in -20..=20 {
            let px = (x + dx) as u32;
            let py = y as u32;
            if px < debug_img.width() && py < debug_img.height() {
                debug_img.put_pixel(px, py, red);
            }
        }

        for dy in -20..=20 {
            let px = x as u32;
            let py = (y + dy) as u32;
            if px < debug_img.width() && py < debug_img.height() {
                debug_img.put_pixel(px, py, red);
            }
        }
    }

    debug_img.save(path).unwrap();
}

pub fn encode_to_base64(
    img: RgbaImage,
    target_width: u32,
    target_height: u32,
) -> (String, u32, u32) {
    let orig_width = img.width();
    let orig_height = img.height();
    println!("Original Image size: {}, {}", orig_width, orig_height);
    let dynamic_img = image::DynamicImage::ImageRgba8(img);
    let resized = dynamic_img.resize(
        target_width,
        target_height,
        image::imageops::FilterType::Triangle,
    );

    let mut bytes: Vec<u8> = Vec::new();
    resized
        .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
        .unwrap();

    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);

    return (b64, orig_width, orig_height);
}
