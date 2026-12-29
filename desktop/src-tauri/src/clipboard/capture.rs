//! One-shot clipboard reading with retries for locked clipboards.
use arboard::{Clipboard, Error};
use copier_core::{Capture, Settings};
use std::time::Duration;

/// Clipboard images above this many pixels are ignored to bound memory use.
const MAX_IMAGE_PIXELS: usize = 50_000_000;

fn attempt(clipboard: &mut Clipboard, settings: &Settings) -> Result<Option<Capture>, Error> {
    // Order matters: Explorer file copies also expose text, and office apps
    // expose a bitmap rendering alongside text.
    match clipboard.get().file_list() {
        Ok(files) if !files.is_empty() => return Ok(settings.capture_files.then_some(Capture::Files(files))),
        Err(Error::ClipboardOccupied) => return Err(Error::ClipboardOccupied),
        _ => {}
    }
    match clipboard.get_text() {
        Ok(text) if !text.is_empty() => {
            let limit = settings.max_text_mb as usize * 1024 * 1024;
            return Ok((text.len() <= limit).then_some(Capture::Text(text)));
        }
        Err(Error::ClipboardOccupied) => return Err(Error::ClipboardOccupied),
        _ => {}
    }
    if !settings.capture_images {
        return Ok(None);
    }
    match clipboard.get_image() {
        Ok(img) if img.width * img.height <= MAX_IMAGE_PIXELS => Ok(Some(Capture::Image {
            width: img.width as u32,
            height: img.height as u32,
            rgba: img.bytes.into_owned(),
        })),
        Ok(_) | Err(Error::ContentNotAvailable) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Reads the current clipboard, backing off while another process holds it.
pub fn read(clipboard: &mut Clipboard, settings: &Settings) -> Result<Option<Capture>, Error> {
    let mut delay = Duration::from_millis(40);
    for _ in 0..5 {
        match attempt(clipboard, settings) {
            Err(Error::ClipboardOccupied) => {
                std::thread::sleep(delay);
                delay *= 2;
            }
            other => return other,
        }
    }
    attempt(clipboard, settings)
}
