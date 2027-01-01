//! Finds the code of an invitation in a picture: a screenshot, a photo, an image of a camera.

use rxing::{BarcodeFormat, DecodeHints, helpers::detect_in_luma_slice_with_hints};

/// One byte of brightness per pixel. Only an invitation counts, not any other code in the picture.
pub fn read(bright: &[u8], width: u32, height: u32) -> Option<String> {
    let look = |bright: &[u8]| {
        let mut hints = DecodeHints { TryHarder: Some(true), ..Default::default() };
        let found = detect_in_luma_slice_with_hints(bright, width, height, Some(BarcodeFormat::QR_CODE), &mut hints).ok()?;
        Some(found.getText().to_string()).filter(|text| crate::read_ticket(text.clone()).is_some())
    };
    look(bright).or_else(|| {
        let clear = stretched(bright);
        // A phone that dazzles the camera eats away the dots: make them thicker again.
        look(&clear).or_else(|| look(&thicker(&clear, width as usize)))
    })
}

/// Dark or pale pictures, using the whole range from black to white.
fn stretched(bright: &[u8]) -> Vec<u8> {
    let mut count = [0usize; 256];
    bright.iter().for_each(|b| count[*b as usize] += 1);
    let few = bright.len() / 50;
    let edge = |mut levels: Box<dyn Iterator<Item = usize>>| {
        let mut seen = 0;
        levels.find(|l| { seen += count[*l]; seen > few }).unwrap_or(0) as i32
    };
    let (low, high) = (edge(Box::new(0..256)), edge(Box::new((0..256).rev())));
    bright.iter().map(|b| ((*b as i32 - low) * 255 / (high - low).max(1)).clamp(0, 255) as u8).collect()
}

/// Every pixel as dark as the darkest next to it.
fn thicker(bright: &[u8], width: usize) -> Vec<u8> {
    let least = |from: &[u8], step: usize| -> Vec<u8> {
        (0..from.len()).map(|i| from[i].min(from[i.saturating_sub(step)]).min(from[(i + step).min(from.len() - 1)])).collect()
    };
    least(&least(bright, 1), width.max(1))
}
