//! Pure non-GUI image codec, EXIF orientation, and thumbnail component (`PNG` / `JPEG`).
//!
//! Enforces explicit file-size, dimension, and pixel-count limits *before* allocating
//! full decoded buffers, and provides in-memory PNG/JPEG encoding helpers for
//! off-GUI-thread screenshot artifacts and deterministic test fixtures.
//!
//! Zero framework (`fw-*`), app (`viewer-*`), or GUI (`egui`/`eframe`) dependencies.

pub mod orientation;
pub mod thumbnail;

use std::fs;
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::{ColorType, ImageEncoder, ImageFormat, ImageReader, Limits};
use thiserror::Error;

pub use orientation::{
    apply_exif_orientation, apply_exif_orientation_rgba, oriented_dimensions,
    parse_exif_orientation_bytes, probe_file_orientation,
};
pub use thumbnail::{
    DecodedThumbnail, THUMBNAIL_BUCKETS_PX, decode_thumbnail, quantize_thumbnail_bucket,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeLimits {
    pub max_file_bytes: u64,
    pub max_dimension: u32,
    pub max_pixels: u64,
}

impl Default for DecodeLimits {
    fn default() -> Self {
        Self {
            max_file_bytes: 64 * 1024 * 1024, // 64 MiB
            max_dimension: 16_384,
            max_pixels: 64_000_000, // 64 MP
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormatKind {
    Png,
    Jpeg,
}

impl ImageFormatKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpeg",
        }
    }

    fn from_image_format(fmt: ImageFormat) -> Option<Self> {
        match fmt {
            ImageFormat::Png => Some(Self::Png),
            ImageFormat::Jpeg => Some(Self::Jpeg),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageMetadata {
    pub width: u32,
    pub height: u32,
    pub format: ImageFormatKind,
    pub file_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub orientation: u8,
    pub format: ImageFormatKind,
    pub file_bytes: u64,
    pub rgba8: Arc<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ImageCodecError {
    #[error("file not found: {0}")]
    NotFound(String),
    #[error("I/O error reading {path}: {reason}")]
    Io { path: String, reason: String },
    #[error("file size {actual} bytes exceeds limit of {limit} bytes")]
    FileTooLarge { actual: u64, limit: u64 },
    #[error("unsupported image format: {0} (supported in 0.1-dev: png, jpeg)")]
    UnsupportedFormat(String),
    #[error(
        "image dimensions {width}x{height} exceed limits (max_dimension={max_dimension}, max_pixels={max_pixels})"
    )]
    DimensionsExceeded {
        width: u32,
        height: u32,
        max_dimension: u32,
        max_pixels: u64,
    },
    #[error("corrupt or undecodable image: {0}")]
    CorruptImage(String),
    #[error("image encode failed: {0}")]
    EncodeFailed(String),
}

impl ImageCodecError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NotFound(_) => "file_not_found",
            Self::Io { .. } => "io_error",
            Self::FileTooLarge { .. } => "file_too_large",
            Self::UnsupportedFormat(_) => "unsupported_format",
            Self::DimensionsExceeded { .. } => "dimensions_exceeded",
            Self::CorruptImage(_) => "corrupt_image",
            Self::EncodeFailed(_) => "encode_failed",
        }
    }
}

fn check_dimensions(width: u32, height: u32, limits: &DecodeLimits) -> Result<(), ImageCodecError> {
    let pixels = u64::from(width) * u64::from(height);
    if width == 0
        || height == 0
        || width > limits.max_dimension
        || height > limits.max_dimension
        || pixels > limits.max_pixels
    {
        return Err(ImageCodecError::DimensionsExceeded {
            width,
            height,
            max_dimension: limits.max_dimension,
            max_pixels: limits.max_pixels,
        });
    }
    Ok(())
}

/// Probe image header dimensions and format without allocating pixel buffers.
pub fn probe_image(path: &Path, limits: &DecodeLimits) -> Result<ImageMetadata, ImageCodecError> {
    let meta = fs::metadata(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            ImageCodecError::NotFound(path.display().to_string())
        } else {
            ImageCodecError::Io {
                path: path.display().to_string(),
                reason: e.to_string(),
            }
        }
    })?;
    if !meta.is_file() {
        return Err(ImageCodecError::Io {
            path: path.display().to_string(),
            reason: "path is not a regular file".to_owned(),
        });
    }
    let file_bytes = meta.len();
    if file_bytes > limits.max_file_bytes {
        return Err(ImageCodecError::FileTooLarge {
            actual: file_bytes,
            limit: limits.max_file_bytes,
        });
    }

    let reader = ImageReader::open(path)
        .map_err(|e| ImageCodecError::Io {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?
        .with_guessed_format()
        .map_err(|e| ImageCodecError::Io {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?;

    let Some(img_fmt) = reader.format() else {
        return Err(ImageCodecError::UnsupportedFormat(
            path.extension()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown")
                .to_owned(),
        ));
    };
    let Some(format) = ImageFormatKind::from_image_format(img_fmt) else {
        return Err(ImageCodecError::UnsupportedFormat(format!("{img_fmt:?}")));
    };

    let (width, height) = reader
        .into_dimensions()
        .map_err(|e| ImageCodecError::CorruptImage(e.to_string()))?;
    check_dimensions(width, height, limits)?;

    Ok(ImageMetadata {
        width,
        height,
        format,
        file_bytes,
    })
}

/// Decode a PNG or JPEG image into tightly-packed RGBA8 bytes (with EXIF auto-orient enabled).
pub fn decode_rgba8(path: &Path, limits: &DecodeLimits) -> Result<DecodedImage, ImageCodecError> {
    decode_rgba8_with_options(path, limits, true)
}

/// Decode a PNG or JPEG image into tightly-packed RGBA8 bytes with configurable EXIF orientation.
pub fn decode_rgba8_with_options(
    path: &Path,
    limits: &DecodeLimits,
    auto_orient: bool,
) -> Result<DecodedImage, ImageCodecError> {
    let probed = probe_image(path, limits)?;
    let orientation = if auto_orient {
        probe_file_orientation(path)
    } else {
        1
    };

    let mut img_limits = Limits::default();
    img_limits.max_image_width = Some(limits.max_dimension);
    img_limits.max_image_height = Some(limits.max_dimension);
    img_limits.max_alloc = Some(
        limits
            .max_pixels
            .saturating_mul(4)
            .saturating_add(1024 * 1024),
    );

    let mut reader = ImageReader::open(path)
        .map_err(|e| ImageCodecError::Io {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?
        .with_guessed_format()
        .map_err(|e| ImageCodecError::Io {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?;
    reader.limits(img_limits);

    let decoded = reader
        .decode()
        .map_err(|e| ImageCodecError::CorruptImage(e.to_string()))?;
    let rgba = apply_exif_orientation(decoded, orientation);
    let (width, height) = rgba.dimensions();
    check_dimensions(width, height, limits)?;

    Ok(DecodedImage {
        width,
        height,
        orientation,
        format: probed.format,
        file_bytes: probed.file_bytes,
        rgba8: Arc::new(rgba.into_raw()),
    })
}

/// Encode RGBA8 pixels to PNG bytes in memory (for off-GUI-thread screenshot output or fixtures).
pub fn encode_png_rgba8(width: u32, height: u32, rgba8: &[u8]) -> Result<Vec<u8>, ImageCodecError> {
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| ImageCodecError::EncodeFailed("image dimensions overflow".to_owned()))?;
    if rgba8.len() != expected {
        return Err(ImageCodecError::EncodeFailed(format!(
            "expected {expected} RGBA8 bytes for {width}x{height}, got {}",
            rgba8.len()
        )));
    }
    let mut out = Vec::new();
    PngEncoder::new(&mut out)
        .write_image(rgba8, width, height, ColorType::Rgba8.into())
        .map_err(|e| ImageCodecError::EncodeFailed(e.to_string()))?;
    Ok(out)
}

/// Encode RGB8 pixels to JPEG bytes in memory (deterministic test fixture helper).
pub fn encode_jpeg_rgb8(
    width: u32,
    height: u32,
    rgb8: &[u8],
    quality: u8,
) -> Result<Vec<u8>, ImageCodecError> {
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(3))
        .ok_or_else(|| ImageCodecError::EncodeFailed("image dimensions overflow".to_owned()))?;
    if rgb8.len() != expected {
        return Err(ImageCodecError::EncodeFailed(format!(
            "expected {expected} RGB8 bytes for {width}x{height}, got {}",
            rgb8.len()
        )));
    }
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, quality)
        .write_image(rgb8, width, height, ColorType::Rgb8.into())
        .map_err(|e| ImageCodecError::EncodeFailed(e.to_string()))?;
    Ok(out)
}

/// Decode PNG bytes from memory into `(width, height, rgba8)` for screenshot verification.
pub fn decode_png_bytes(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), ImageCodecError> {
    let reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);
    let img = reader
        .decode()
        .map_err(|e| ImageCodecError::CorruptImage(e.to_string()))?
        .to_rgba8();
    let (w, h) = img.dimensions();
    Ok((w, h, img.into_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_and_jpeg_roundtrip_and_limit_enforcement() {
        let dir = std::env::temp_dir().join(format!("comp-image-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        // 1. PNG roundtrip
        let png_path = dir.join("red.png");
        let rgba = [255u8, 0, 0, 255].repeat(16 * 12);
        let png_bytes = encode_png_rgba8(16, 12, &rgba).unwrap();
        fs::write(&png_path, &png_bytes).unwrap();

        let decoded_png = decode_rgba8(&png_path, &DecodeLimits::default()).unwrap();
        assert_eq!(decoded_png.width, 16);
        assert_eq!(decoded_png.height, 12);
        assert_eq!(decoded_png.orientation, 1);
        assert_eq!(decoded_png.format, ImageFormatKind::Png);
        assert_eq!(&decoded_png.rgba8[0..4], &[255, 0, 0, 255]);

        // 2. JPEG roundtrip
        let jpg_path = dir.join("blue.jpg");
        let rgb = [0u8, 64, 255].repeat(16 * 16);
        let jpg_bytes = encode_jpeg_rgb8(16, 16, &rgb, 95).unwrap();
        fs::write(&jpg_path, &jpg_bytes).unwrap();

        let decoded_jpg = decode_rgba8(&jpg_path, &DecodeLimits::default()).unwrap();
        assert_eq!(decoded_jpg.width, 16);
        assert_eq!(decoded_jpg.height, 16);
        assert_eq!(decoded_jpg.format, ImageFormatKind::Jpeg);
        assert!(decoded_jpg.rgba8[2] > 200);

        // 3. Dimension limit rejection BEFORE pixel allocation
        let tight = DecodeLimits {
            max_file_bytes: 1024 * 1024,
            max_dimension: 8,
            max_pixels: 64,
        };
        let err = decode_rgba8(&png_path, &tight).unwrap_err();
        assert_eq!(err.code(), "dimensions_exceeded");

        // 4. Corrupt file rejection
        let bad_path = dir.join("corrupt.png");
        fs::write(&bad_path, b"\x89PNG\r\n\x1a\nnot-a-valid-png").unwrap();
        let bad_err = decode_rgba8(&bad_path, &DecodeLimits::default()).unwrap_err();
        assert_eq!(bad_err.code(), "corrupt_image");

        // 5. Missing file rejection
        let missing_err =
            decode_rgba8(&dir.join("missing.png"), &DecodeLimits::default()).unwrap_err();
        assert_eq!(missing_err.code(), "file_not_found");

        let _ = fs::remove_dir_all(&dir);
    }
}
