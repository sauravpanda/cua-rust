use crate::error::CuaError;
use image;
use xcap::Monitor;
pub fn capture() -> Result<(image::RgbaImage, u32, u32), CuaError> {
    let monitors = Monitor::all().map_err(|e| CuaError::ScreenshotFailed(e.to_string()))?;

    if monitors.is_empty() {
        return Err(CuaError::ScreenshotFailed("No Monitors Found".to_string()));
    }
    let monitor = &monitors[0];
    let logical_width = monitor
        .width()
        .map_err(|e| CuaError::ScreenshotFailed(e.to_string()))?;
    let logical_height = monitor
        .height()
        .map_err(|e| CuaError::ScreenshotFailed(e.to_string()))?;

    println!(
        "Physical: {}x{}",
        monitor.width().unwrap(),
        monitor.height().unwrap()
    );
    let image = monitor
        .capture_image()
        .map_err(|e| CuaError::ScreenshotFailed(e.to_string()))?;

    return Ok((image, logical_width, logical_height));
}
