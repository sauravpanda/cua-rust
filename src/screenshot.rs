use image;
use xcap::Monitor;

pub fn capture() -> image::RgbaImage {
    let monitors = Monitor::all().unwrap();

    let monitor = &monitors[0];

    let image = monitor.capture_image().unwrap();

    return image;
}

pub fn capture_and_save_screenshots() {
    let monitors = Monitor::all().unwrap();

    let monitor = &monitors[0];

    let image = monitor.capture_image().unwrap();

    image.save("screenshot.png").unwrap();
    print!("Image saved to `screenshot.png`")
}
