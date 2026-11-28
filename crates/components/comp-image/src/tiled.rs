//! Multi-resolution LOD pyramid, seam-free `512×512` padded tile slicing, and streaming
//! scanline overview decoder for oversized images exceeding RAM budgets (`L2` — `0%` GUI).

use std::fs;
use std::io::BufReader;
use std::path::Path;
use std::sync::Arc;

use image::RgbaImage;

use crate::{DecodeLimits, ImageCodecError, check_dimensions};

pub const TILE_SIZE_PX: u32 = 512;
pub const TILE_GUARD_PX: u32 = 1;
pub const TILE_CONTENT_PX: u32 = TILE_SIZE_PX - 2 * TILE_GUARD_PX; // 510

#[derive(Debug, Clone)]
pub struct MipLevel {
    pub level: u8,
    pub width: u32,
    pub height: u32,
    pub rgba8: Arc<Vec<u8>>,
}

#[derive(Debug, Clone)]
pub struct PaddedTileRgba {
    pub level: u8,
    pub tile_x: u32,
    pub tile_y: u32,
    /// Valid unpadded content dimensions inside the `512×512` backing (`1..=510`).
    pub content_width: u32,
    pub content_height: u32,
    /// Fixed `512 × 512 × 4` RGBA8 slice with `1 px` clamped edge guard border for uniform
    /// `glTexSubImage2D` GPU pool slot reuse and seam-free bilinear filtering.
    pub rgba8_512: Vec<u8>,
}

/// Box-filter downscale RGBA8 pixels by `2×` (`ceil(w/2) × ceil(h/2)`).
pub fn downsample_2x_rgba8(width: u32, height: u32, src: &[u8]) -> (u32, u32, Vec<u8>) {
    let dst_w = width.div_ceil(2).max(1);
    let dst_h = height.div_ceil(2).max(1);
    let row_stride = (width as usize) * 4;
    let mut dst = vec![0u8; (dst_w as usize) * (dst_h as usize) * 4];

    for dy in 0..dst_h {
        let sy0 = (dy * 2).min(height - 1) as usize;
        let sy1 = (dy * 2 + 1).min(height - 1) as usize;
        for dx in 0..dst_w {
            let sx0 = (dx * 2).min(width - 1) as usize;
            let sx1 = (dx * 2 + 1).min(width - 1) as usize;

            let i00 = sy0 * row_stride + sx0 * 4;
            let i10 = sy0 * row_stride + sx1 * 4;
            let i01 = sy1 * row_stride + sx0 * 4;
            let i11 = sy1 * row_stride + sx1 * 4;

            let di = ((dy as usize) * (dst_w as usize) + (dx as usize)) * 4;
            for c in 0..4 {
                let sum = u32::from(src[i00 + c])
                    + u32::from(src[i10 + c])
                    + u32::from(src[i01 + c])
                    + u32::from(src[i11 + c]);
                dst[di + c] = ((sum + 2) >> 2) as u8;
            }
        }
    }

    (dst_w, dst_h, dst)
}

/// Build mip pyramid levels `[0..=K]` from a full-resolution RGBA8 image until
/// `max(w, h) <= overview_max_edge` (at least 1 level).
pub fn build_mip_pyramid(
    base_width: u32,
    base_height: u32,
    base_rgba8: Arc<Vec<u8>>,
    overview_max_edge: u32,
) -> Vec<MipLevel> {
    let cap = overview_max_edge.clamp(256, 4096);
    let mut levels = Vec::with_capacity(6);
    levels.push(MipLevel {
        level: 0,
        width: base_width,
        height: base_height,
        rgba8: base_rgba8,
    });

    let mut cur_w = base_width;
    let mut cur_h = base_height;
    let mut lvl: u8 = 1;
    while cur_w.max(cur_h) > cap && cur_w > 2 && cur_h > 2 && lvl < 10 {
        let prev = levels.last().expect("base level present");
        let (nw, nh, down) = downsample_2x_rgba8(cur_w, cur_h, &prev.rgba8);
        levels.push(MipLevel {
            level: lvl,
            width: nw,
            height: nh,
            rgba8: Arc::new(down),
        });
        cur_w = nw;
        cur_h = nh;
        lvl += 1;
    }
    levels
}

/// Extract a uniform `512 × 512` tile (`510 × 510` content + `1 px` clamped neighbor border)
/// so neighboring tiles sample across seams without cracks at fractional zoom or DPI scales.
pub fn extract_padded_tile_rgba8(
    mip: &MipLevel,
    tile_x: u32,
    tile_y: u32,
) -> Option<PaddedTileRgba> {
    let start_x = tile_x.checked_mul(TILE_CONTENT_PX)?;
    let start_y = tile_y.checked_mul(TILE_CONTENT_PX)?;
    if start_x >= mip.width || start_y >= mip.height {
        return None;
    }

    let content_w = (mip.width - start_x).min(TILE_CONTENT_PX);
    let content_h = (mip.height - start_y).min(TILE_CONTENT_PX);
    let max_sx = (mip.width - 1) as i64;
    let max_sy = (mip.height - 1) as i64;
    let src_stride = (mip.width as usize) * 4;
    let tile_stride = (TILE_SIZE_PX as usize) * 4;

    let mut out = vec![0u8; (TILE_SIZE_PX as usize) * (TILE_SIZE_PX as usize) * 4];
    let sx_base = i64::from(start_x) - i64::from(TILE_GUARD_PX);
    let sy_base = i64::from(start_y) - i64::from(TILE_GUARD_PX);

    // Compute exact horizontal span [1..=1+content_w] directly via slice copy where in bounds
    let copy_cols = (content_w + TILE_GUARD_PX * 2).min(TILE_SIZE_PX) as usize;
    for dy in 0..(content_h + TILE_GUARD_PX * 2).min(TILE_SIZE_PX) {
        let sy = (sy_base + i64::from(dy)).clamp(0, max_sy) as usize;
        let dst_row = &mut out[(dy as usize) * tile_stride..(dy as usize + 1) * tile_stride];
        let src_row = &mip.rgba8[sy * src_stride..(sy + 1) * src_stride];

        for dx in 0..copy_cols {
            let sx = (sx_base + dx as i64).clamp(0, max_sx) as usize;
            dst_row[dx * 4..dx * 4 + 4].copy_from_slice(&src_row[sx * 4..sx * 4 + 4]);
        }
        // Replicate rightmost valid column across remainder if boundary tile < 510 px wide
        if copy_cols < TILE_SIZE_PX as usize {
            let edge_px = [
                dst_row[(copy_cols - 1) * 4],
                dst_row[(copy_cols - 1) * 4 + 1],
                dst_row[(copy_cols - 1) * 4 + 2],
                dst_row[(copy_cols - 1) * 4 + 3],
            ];
            for dx in copy_cols..TILE_SIZE_PX as usize {
                dst_row[dx * 4..dx * 4 + 4].copy_from_slice(&edge_px);
            }
        }
    }

    // Replicate bottom valid row if boundary tile < 510 px tall
    let filled_rows = (content_h + TILE_GUARD_PX * 2).min(TILE_SIZE_PX) as usize;
    if filled_rows < TILE_SIZE_PX as usize {
        let last_start = (filled_rows - 1) * tile_stride;
        let (head, tail) = out.split_at_mut(filled_rows * tile_stride);
        let template_row = &head[last_start..last_start + tile_stride];
        for chunk in tail.chunks_exact_mut(tile_stride) {
            chunk.copy_from_slice(template_row);
        }
    }

    Some(PaddedTileRgba {
        level: mip.level,
        tile_x,
        tile_y,
        content_width: content_w,
        content_height: content_h,
        rgba8_512: out,
    })
}

/// Stream a huge non-interlaced PNG scanline-by-scanline (`O(width)` scratch RAM) into a crisp
/// downsampled overview (`<= target_max_edge`), preventing OOM on hundreds-of-megapixel PNGs.
pub fn stream_png_overview(
    path: &Path,
    limits: &DecodeLimits,
    target_max_edge: u32,
) -> Result<Option<(u32, u32, RgbaImage)>, ImageCodecError> {
    let file = fs::File::open(path).map_err(|e| ImageCodecError::Io {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);

    let mut reader = decoder
        .read_info()
        .map_err(|e| ImageCodecError::CorruptImage(e.to_string()))?;
    let (src_w, src_h, color_type, bit_depth, interlaced) = {
        let info = reader.info();
        (
            info.width,
            info.height,
            info.color_type,
            info.bit_depth,
            info.interlaced,
        )
    };
    check_dimensions(src_w, src_h, limits)?;

    if interlaced || bit_depth == png::BitDepth::Sixteen {
        return Ok(None);
    }

    let cap = target_max_edge.clamp(256, 4096);
    let max_side = src_w.max(src_h).max(1);
    let scale = (f64::from(cap) / f64::from(max_side)).min(1.0);
    let dst_w = (f64::from(src_w) * scale).round().max(1.0) as u32;
    let dst_h = (f64::from(src_h) * scale).round().max(1.0) as u32;

    let mut accum = vec![[0u64; 5]; (dst_w as usize) * (dst_h as usize)];
    let channels: usize = match color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Grayscale => 1,
        png::ColorType::Indexed => 3,
    };

    let mut row_idx: u32 = 0;
    while let Some(row) = reader
        .next_row()
        .map_err(|e| ImageCodecError::CorruptImage(e.to_string()))?
    {
        if row_idx >= src_h {
            break;
        }
        let dy = ((u64::from(row_idx) * u64::from(dst_h)) / u64::from(src_h))
            .min(u64::from(dst_h - 1)) as usize;
        let data = row.data();
        if data.len() < (src_w as usize) * channels {
            break;
        }
        let dst_row_off = dy * (dst_w as usize);
        for sx in 0..src_w {
            let dx = ((u64::from(sx) * u64::from(dst_w)) / u64::from(src_w))
                .min(u64::from(dst_w - 1)) as usize;
            let p = (sx as usize) * channels;
            let [r, g, b, a] = match channels {
                4 => [data[p], data[p + 1], data[p + 2], data[p + 3]],
                3 => [data[p], data[p + 1], data[p + 2], 255],
                2 => [data[p], data[p], data[p], data[p + 1]],
                _ => [data[p], data[p], data[p], 255],
            };
            let cell = &mut accum[dst_row_off + dx];
            cell[0] += u64::from(r);
            cell[1] += u64::from(g);
            cell[2] += u64::from(b);
            cell[3] += u64::from(a);
            cell[4] += 1;
        }
        row_idx += 1;
    }

    let mut rgba = Vec::with_capacity((dst_w as usize) * (dst_h as usize) * 4);
    for cell in accum {
        let cnt = cell[4].max(1);
        rgba.push((cell[0] / cnt) as u8);
        rgba.push((cell[1] / cnt) as u8);
        rgba.push((cell[2] / cnt) as u8);
        rgba.push((cell[3] / cnt) as u8);
    }

    let img = RgbaImage::from_raw(dst_w, dst_h, rgba)
        .ok_or_else(|| ImageCodecError::CorruptImage("streamed PNG buffer mismatch".to_owned()))?;
    Ok(Some((src_w, src_h, img)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode_png_rgba8;
    use std::fs;

    #[test]
    fn mip_pyramid_and_padded_tile_preserve_guard_borders_and_bounds() {
        let w = 2400u32;
        let h = 1200u32;
        let mut raw = vec![0u8; (w as usize) * (h as usize) * 4];
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 4) as usize;
                raw[i] = (x % 256) as u8;
                raw[i + 1] = (y % 256) as u8;
                raw[i + 2] = 180;
                raw[i + 3] = 255;
            }
        }
        let pyramid = build_mip_pyramid(w, h, Arc::new(raw), 1024);
        assert!(pyramid.len() >= 3);
        let overview = pyramid.last().unwrap();
        assert!(overview.width.max(overview.height) <= 1024);

        // Edge tile near right/bottom of level 0
        let tx = w / TILE_CONTENT_PX;
        let ty = h / TILE_CONTENT_PX;
        let tile = extract_padded_tile_rgba8(&pyramid[0], tx, ty).unwrap();
        assert_eq!(tile.rgba8_512.len(), 512 * 512 * 4);
        assert_eq!(tile.content_width, w - tx * TILE_CONTENT_PX);
        assert_eq!(tile.content_height, h - ty * TILE_CONTENT_PX);
    }

    #[test]
    fn streams_large_png_with_tiny_scratch_ram() {
        let dir = std::env::temp_dir().join(format!("comp-image-stream-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("big.png");

        let w = 1200u32;
        let h = 800u32;
        let rgba = [20u8, 160, 220, 255].repeat((w as usize) * (h as usize));
        fs::write(&path, encode_png_rgba8(w, h, &rgba).unwrap()).unwrap();

        let (sw, sh, ov) = stream_png_overview(&path, &DecodeLimits::default(), 300)
            .unwrap()
            .unwrap();
        assert_eq!((sw, sh), (1200, 800));
        assert_eq!(ov.dimensions(), (300, 200));
        assert_eq!(&ov.get_pixel(150, 100).0, &[20, 160, 220, 255]);

        let _ = fs::remove_dir_all(&dir);
    }
}
