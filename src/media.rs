use image::{ImageFormat, ImageReader, Limits};
use std::fs::{self, File};
use std::io::{Cursor, Read};
use std::path::Path;
use thiserror::Error;

pub const MAX_IMAGE_BYTES: u64 = 25 * 1024 * 1024; // 25 MiB
pub const MAX_IMAGE_DIM: u32 = 8192;
pub const MAX_IMAGE_ALLOC: u64 = 256 * 1024 * 1024; // 256 MiB decoded pixel cap

pub const DEFAULT_BACKGROUND_PNG: &[u8] = include_bytes!("../resources/1000014238.png");
pub const APP_ICON_PNG: &[u8] = include_bytes!("../resources/gospel.png");

#[derive(Debug, Error)]
pub enum MediaError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("image decode error: {0}")]
    Image(#[from] image::ImageError),
    #[error("refusing unsafe image path: {0}")]
    UnsafePath(String),
    #[error("image file exceeds maximum allowed size ({0} bytes)")]
    TooLarge(u64),
    #[error("unsupported image format (only PNG, JPEG, and BMP are allowed)")]
    UnsupportedFormat,
    #[error("image dimensions {0}x{1} exceed allowed limit ({MAX_IMAGE_DIM}x{MAX_IMAGE_DIM})")]
    DimensionsExceeded(u32, u32),
}

#[derive(Debug, Clone)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

fn is_allowed_format(fmt: ImageFormat) -> bool {
    matches!(fmt, ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Bmp)
}

/// Decode an image from raw bytes with strict format, dimension, and memory limits.
pub fn decode_image_bytes(bytes: &[u8]) -> Result<DecodedImage, MediaError> {
    if bytes.len() as u64 > MAX_IMAGE_BYTES {
        return Err(MediaError::TooLarge(bytes.len() as u64));
    }

    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let fmt = reader.format().ok_or(MediaError::UnsupportedFormat)?;
    if !is_allowed_format(fmt) {
        return Err(MediaError::UnsupportedFormat);
    }

    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIM);
    limits.max_image_height = Some(MAX_IMAGE_DIM);
    limits.max_alloc = Some(MAX_IMAGE_ALLOC);
    reader.limits(limits);

    let (w, h) = reader.into_dimensions()?;
    if w == 0 || h == 0 || w > MAX_IMAGE_DIM || h > MAX_IMAGE_DIM {
        return Err(MediaError::DimensionsExceeded(w, h));
    }

    // Re-create reader after `into_dimensions()` consumes it.
    let mut reader = ImageReader::with_format(Cursor::new(bytes), fmt);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIM);
    limits.max_image_height = Some(MAX_IMAGE_DIM);
    limits.max_alloc = Some(MAX_IMAGE_ALLOC);
    reader.limits(limits);

    let img = reader.decode()?.into_rgba8();
    Ok(DecodedImage {
        width: img.width(),
        height: img.height(),
        rgba: img.into_raw(),
    })
}

/// Load and decode an image from disk safely (rejects symlinks, oversized files, and disallowed formats).
pub fn load_image_from_path(path: &Path) -> Result<DecodedImage, MediaError> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        return Err(MediaError::UnsafePath(format!(
            "refusing symlink: {}",
            path.display()
        )));
    }
    if !meta.is_file() {
        return Err(MediaError::UnsafePath(format!(
            "not a regular file: {}",
            path.display()
        )));
    }
    if meta.len() > MAX_IMAGE_BYTES {
        return Err(MediaError::TooLarge(meta.len()));
    }

    let file = File::open(path)?;
    let mut buf = Vec::new();
    file.take(MAX_IMAGE_BYTES + 1).read_to_end(&mut buf)?;
    if buf.len() as u64 > MAX_IMAGE_BYTES {
        return Err(MediaError::TooLarge(buf.len() as u64));
    }

    decode_image_bytes(&buf)
}

/// Load background image from `path`, falling back to the embedded default PNG.
pub fn load_background_with_fallback(path: &Path) -> (Option<DecodedImage>, Option<String>) {
    match load_image_from_path(path) {
        Ok(img) => (Some(img), None),
        Err(err) => {
            let fallback = decode_image_bytes(DEFAULT_BACKGROUND_PNG).ok();
            (
                fallback,
                Some(format!(
                    "Could not load background image ({}); using default background.",
                    err
                )),
            )
        }
    }
}

pub fn load_app_icon() -> Option<DecodedImage> {
    decode_image_bytes(APP_ICON_PNG).ok()
}
