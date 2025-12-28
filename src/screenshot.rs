use image;
use xcap::Monitor;

pub fn capture() -> image::RgbaImage {
    let monitors = Monitor::all().unwrap();

    let monitor = &monitors[0];

    let image = monitor.capture_image().unwrap();

    return image;
}
