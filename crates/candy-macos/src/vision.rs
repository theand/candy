use anyhow::Result;
use candy_core::PixelRect;
use image::RgbaImage;
use objc2::{AnyThread, rc::autoreleasepool};
use objc2_foundation::{NSArray, NSDictionary};
use objc2_vision::{VNDetectTextRectanglesRequest, VNImageRequestHandler, VNRequest};

use super::rgba_image;

/// Vision uses normalized, bottom-left coordinates; Candy uses top-left pixels.
pub fn vision_rect(
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    image_width: u32,
    image_height: u32,
) -> Option<PixelRect> {
    if [x, y, width, height].iter().any(|v| !v.is_finite()) || width <= 0.0 || height <= 0.0 {
        return None;
    }
    let padding = (height * f64::from(image_height) * 0.06).max(2.0);
    PixelRect::from_points(
        [
            (x * f64::from(image_width) - padding) as f32,
            ((1.0 - y - height) * f64::from(image_height) - padding) as f32,
        ],
        [
            ((x + width) * f64::from(image_width) + padding) as f32,
            ((1.0 - y) * f64::from(image_height) + padding) as f32,
        ],
        image_width,
        image_height,
    )
}

/// Detect candidate text bounds without transcribing their contents.
/// Recognition is unnecessary for mosaic and can spend tens of seconds compiling
/// Neural Engine language models, even when an image contains no text.
pub fn detect_text(image: &RgbaImage) -> Result<Vec<PixelRect>> {
    autoreleasepool(|_| {
        let started = std::time::Instant::now();
        let cg_image = rgba_image(image)?;
        // SAFETY: The CGImage owns its pixel data and outlives the synchronous request.
        let handler = unsafe {
            VNImageRequestHandler::initWithCGImage_options(
                VNImageRequestHandler::alloc(),
                &cg_image,
                &NSDictionary::new(),
            )
        };
        let prepared = started.elapsed();
        // SAFETY: This request is created and used on this worker thread.
        let request = unsafe { VNDetectTextRectanglesRequest::new() };
        let requests = NSArray::<VNRequest>::from_slice(&[&request]);
        let configured = started.elapsed();
        let timing = std::env::var_os("CANDY_OCR_TIMING").is_some();
        if timing {
            eprintln!(
                "Text detection {}x{}: prepare={prepared:?}, configure={:?}; starting Vision",
                image.width(),
                image.height(),
                configured - prepared
            );
        }
        let result = handler.performRequests_error(&requests);
        if timing {
            eprintln!(
                "Text detection Vision={:?}, success={}",
                started.elapsed() - configured,
                result.is_ok()
            );
        }
        result.map_err(|e| anyhow::anyhow!("Text detection failed: {e}"))?;
        let mut regions = Vec::new();
        // SAFETY: The request has completed; its retained observations stay local.
        if let Some(results) = unsafe { request.results() } {
            for observation in results.iter() {
                // SAFETY: The observation is a retained Vision rectangle observation.
                let bounds = unsafe { observation.boundingBox() };
                if let Some(rect) = vision_rect(
                    bounds.origin.x,
                    bounds.origin.y,
                    bounds.size.width,
                    bounds.size.height,
                    image.width(),
                    image.height(),
                ) {
                    regions.push(rect);
                }
            }
        }
        Ok(regions)
    })
}
