//! Memory-bounded, aspect-ratio-preserving thumbnail decoder with DPI size buckets
//! (`128 / 192 / 256 / 384 px`) and EXIF orientation parity with full-image decode.

use std::path::Path;
use std::sync::Arc;

use image::{ImageReader, Limits};

use crate::orientation::{apply_exif_orientation, oriented_dimensions, probe_file_orientation};
use crate::{DecodeLimits, ImageCodecError, ImageFormatKind, probe_image};

/// Discrete physical-pixel thumbnail size buckets preventing cache thrash on minor window resizes.
pub const THUMBNAIL_BUCKETS_PX: [u32; 4] = [128, 192, 256, 384];

/// Quantize a requested physical pixel edge to one of `[128, 192, 256, 384]`.
pub const fn quantize_thumbnail_bucket(requested_px: u32) -> u32 {
    if requested_px <= 128 {
        128
    } else if requested_px <= 192 {
        192
    } else if requested_px <= 256 {
        256
    } else {
        384
    }
}

#[derive(Debug, Clone)]
pub struct DecodedThumbnail {
    pub width: u32,
    pub height: u32,
    pub orig_width: u32,
    pub orig_height: u32,
    pub bucket_px: u32,
    pub orientation: u8,
    pub format: ImageFormatKind,
    pub file_bytes: u64,
    pub rgba8: Arc<Vec<u8>>,
}

impl DecodedThumbnail {
    pub fn byte_len(&self) -> usize {
        self.rgba8.len()
    }
}

/// Decode and downsample an image file into a compact RGBA8 thumbnail bounded by `bucket_px`.
///
/// Full-resolution intermediate buffers are dropped immediately before returning so only
/// the compact thumbnail RGBA8 buffer (`<= 384 * 384 * 4 = 589,824 B`) stays alive.
pub fn decode_thumbnail(
    path: &Path,
    requested_px: u32,
    limits: &DecodeLimits,
    auto_orient: bool,
) -> Result<DecodedThumbnail, ImageCodecError> {
    let bucket_px = quantize_thumbnail_bucket(requested_px);
    let probed = probe_image(path, limits)?;
    let orientation = if auto_orient {
        probe_file_orientation(path)
    } else {
        1
    };
    let (orig_width, orig_height) = oriented_dimensions(probed.width, probed.height, orientation);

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

    let downsampled = if decoded.width() > bucket_px || decoded.height() > bucket_px {
        decoded.thumbnail(bucket_px, bucket_px)
    } else {
        decoded
    };
    let rgba = apply_exif_orientation(downsampled, orientation);
    let (width, height) = rgba.dimensions();

    Ok(DecodedThumbnail {
        width,
        height,
        orig_width,
        orig_height,
        bucket_px,
        orientation,
        format: probed.format,
        file_bytes: probed.file_bytes,
        rgba8: Arc::new(rgba.into_raw()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode_png_rgba8;
    use std::fs;

    #[test]
    fn thumbnail_quantizes_buckets_preserves_aspect_and_caps_memory() {
        assert_eq!(quantize_thumbnail_bucket(96), 128);
        assert_eq!(quantize_thumbnail_bucket(128), 128);
        assert_eq!(quantize_thumbnail_bucket(160), 192);
        assert_eq!(quantize_thumbnail_bucket(240), 256);
        assert_eq!(quantize_thumbnail_bucket(512), 384);

        let dir = std::env::temp_dir().join(format!("comp-thumb-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        // 800x400 wide panorama -> bucket 128 -> 128x64
        let wide_path = dir.join("wide.png");
        let rgba = [32u8, 180, 240, 255].repeat(800 * 400);
        fs::write(&wide_path, encode_png_rgba8(800, 400, &rgba).unwrap()).unwrap();

        let thumb = decode_thumbnail(&wide_path, 120, &DecodeLimits::default(), true).unwrap();
        assert_eq!(thumb.bucket_px, 128);
        assert_eq!((thumb.width, thumb.height), (128, 64));
        assert_eq!((thumb.orig_width, thumb.orig_height), (800, 400));
        assert_eq!(thumb.byte_len(), 128 * 64 * 4);

        // Small 40x20 image is not upscaled
        let small_path = dir.join("small.png");
        let small_rgba = [200u8, 50, 50, 255].repeat(40 * 20);
        fs::write(&small_path, encode_png_rgba8(40, 20, &small_rgba).unwrap()).unwrap();
        let small_thumb =
            decode_thumbnail(&small_path, 256, &DecodeLimits::default(), true).unwrap();
        assert_eq!((small_thumb.width, small_thumb.height), (40, 20));

        let _ = fs::remove_dir_all(&dir);
    }
}
