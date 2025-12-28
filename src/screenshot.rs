use image;
use xcap::Monitor;

pub fn capture() -> (image::RgbaImage, u32, u32) {
    let monitors = Monitor::all().unwrap();

    let monitor = &monitors[0];
    let logical_width = monitor.width().unwrap();
    let logical_height = monitor.height().unwrap();

    println!(
        "Physical: {}x{}",
        monitor.width().unwrap(),
        monitor.height().unwrap()
    );
    let image = monitor.capture_image().unwrap();

    return (image, logical_width, logical_height);
}
