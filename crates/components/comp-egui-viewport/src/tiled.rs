//! Reusable `512 × 512` `Glow`-optimized GPU Tile Pool & Multi-Resolution LOD Renderer (`L2`).
//!
//! Designed for both `photon-image-viewer` and future `photon-image-editor` working directly on
//! `egui::Context` / `egui::Painter`:
//! - Base Overview (`<= 2048 px`) drawn underneath with hardware bilinear mipmaps (`0` black holes)
//! - Optimal LOD level selection based on `effective_scale * pixels_per_point`
//! - Uniform `[512, 512]` GPU tiles (`510 × 510` content + `1 px` guard border) sampled via
//!   exact inner UV `[1/512 .. (1 + content)/512]` -> **0 seams** across fractional zoom/DPI
//! - Evicted slots reuse existing `TextureHandle`s via `TextureHandle::set_partial([0, 0], ...)`
//!   (`glTexSubImage2D`), eliminating `glGenTextures` / `glDeleteTextures` churn
//! - Center-out visibility ordering + 1-tile perimeter prefetch, capped at `<= 4` uploads/frame.

use std::collections::{HashMap, HashSet, VecDeque};

use egui::{
    Color32, ColorImage, Context, Painter, Pos2, Rect, TextureFilter, TextureHandle,
    TextureOptions, TextureWrapMode,
};

pub const VIEWPORT_TILE_SIZE_PX: u32 = 512;
pub const VIEWPORT_TILE_GUARD_PX: u32 = 1;
pub const VIEWPORT_TILE_CONTENT_PX: u32 = VIEWPORT_TILE_SIZE_PX - 2 * VIEWPORT_TILE_GUARD_PX;
pub const MAX_TILE_UPLOADS_PER_FRAME: usize = 4;

pub const TILE_TEXTURE_OPTIONS: TextureOptions = TextureOptions {
    magnification: TextureFilter::Linear,
    minification: TextureFilter::Linear,
    wrap_mode: TextureWrapMode::ClampToEdge,
    mipmap_mode: None, // LOD pyramid levels already serve as hardware-free tile mipmaps
};

pub const OVERVIEW_TEXTURE_OPTIONS: TextureOptions = TextureOptions {
    magnification: TextureFilter::Linear,
    minification: TextureFilter::Linear,
    wrap_mode: TextureWrapMode::ClampToEdge,
    mipmap_mode: Some(TextureFilter::Linear), // glGenerateMipmap + GL_LINEAR_MIPMAP_LINEAR in egui_glow
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TileKey {
    pub generation: u64,
    pub level: u8,
    pub tile_x: u32,
    pub tile_y: u32,
}

pub struct PaddedTileUpload {
    pub content_width: u32,
    pub content_height: u32,
    pub image: ColorImage,
}

struct CachedGpuTile {
    texture: TextureHandle,
    content_width: u32,
    content_height: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TiledRenderReport {
    pub active_lod: u8,
    pub visible_tiles_needed: usize,
    pub visible_tiles_ready: usize,
    pub tiles_cached_gpu: usize,
    pub tiles_gpu_budget_bytes: usize,
    pub tiles_uploaded_total: u64,
    pub tiles_evicted_total: u64,
    pub gl_sub_image_reuses: u64,
    pub pending_more_tiles: bool,
}

/// Draw context for [`TiledViewportPool::paint_tiled_image`].
pub struct TiledPaintCtx<'a> {
    pub ctx: &'a Context,
    pub painter: &'a Painter,
    pub canvas_rect: Rect,
    pub image_rect: Rect,
    pub backdrop: Color32,
    pub generation: u64,
    pub full_size: [u32; 2],
    pub overview_size: [u32; 2],
    pub overview_rgba8: &'a [u8],
    pub level_dims: &'a [[u32; 2]],
    pub effective_pixel_scale: f32,
    pub flip_h: bool,
    pub flip_v: bool,
    pub rotation_quarters: u8,
    pub defer_tile_uploads: bool,
}

/// Bounded LRU GPU Tile Pool with Base Overview + `glTexSubImage2D` texture handle recycling.
pub struct TiledViewportPool {
    overview: Option<(u64, TextureHandle)>,
    tiles: HashMap<TileKey, CachedGpuTile>,
    lru_order: VecDeque<TileKey>,
    recycled_handles: Vec<TextureHandle>,
    max_slots: usize,
    budget_bytes: usize,
    last_generation: u64,
    tiles_uploaded_total: u64,
    tiles_evicted_total: u64,
    gl_sub_image_reuses: u64,
    slot_seq: u64,
}

impl TiledViewportPool {
    pub fn new(gpu_tile_budget_bytes: usize) -> Self {
        let tile_bytes = (VIEWPORT_TILE_SIZE_PX as usize) * (VIEWPORT_TILE_SIZE_PX as usize) * 4;
        let max_slots = (gpu_tile_budget_bytes / tile_bytes).clamp(8, 256);
        Self {
            overview: None,
            tiles: HashMap::new(),
            lru_order: VecDeque::new(),
            recycled_handles: Vec::new(),
            max_slots,
            budget_bytes: max_slots * tile_bytes,
            last_generation: 0,
            tiles_uploaded_total: 0,
            tiles_evicted_total: 0,
            gl_sub_image_reuses: 0,
            slot_seq: 0,
        }
    }

    pub fn budget_bytes(&self) -> usize {
        self.budget_bytes
    }

    pub fn cached_count(&self) -> usize {
        self.tiles.len()
    }

    pub fn has_overview_generation(&self, generation: u64) -> bool {
        matches!(&self.overview, Some((g, _)) if *g == generation)
    }

    pub fn tiles_uploaded_total(&self) -> u64 {
        self.tiles_uploaded_total
    }

    pub fn gl_sub_image_reuses(&self) -> u64 {
        self.gl_sub_image_reuses
    }

    pub fn clear(&mut self) {
        self.overview = None;
        self.tiles.clear();
        self.lru_order.clear();
        self.recycled_handles.clear();
        self.last_generation = 0;
    }

    fn touch_lru(&mut self, key: TileKey) {
        if let Some(pos) = self.lru_order.iter().position(|k| *k == key) {
            self.lru_order.remove(pos);
        }
        self.lru_order.push_back(key);
    }

    fn evict_one_for_reuse(&mut self) -> Option<TextureHandle> {
        while let Some(oldest) = self.lru_order.pop_front() {
            if let Some(removed) = self.tiles.remove(&oldest) {
                self.tiles_evicted_total += 1;
                return Some(removed.texture);
            }
        }
        None
    }

    fn upload_or_reuse_tile(&mut self, ctx: &Context, key: TileKey, upload: PaddedTileUpload) {
        let mut reuse_handle = self.recycled_handles.pop();
        if reuse_handle.is_none() && self.tiles.len() >= self.max_slots {
            reuse_handle = self.evict_one_for_reuse();
        }

        let texture = if let Some(mut handle) = reuse_handle {
            handle.set_partial([0, 0], upload.image, TILE_TEXTURE_OPTIONS);
            self.gl_sub_image_reuses += 1;
            handle
        } else {
            self.slot_seq += 1;
            let name = format!("photon-tile-slot-{}", self.slot_seq);
            ctx.load_texture(name, upload.image, TILE_TEXTURE_OPTIONS)
        };

        self.tiles.insert(
            key,
            CachedGpuTile {
                texture,
                content_width: upload.content_width,
                content_height: upload.content_height,
            },
        );
        self.touch_lru(key);
        self.tiles_uploaded_total += 1;
    }

    /// Select ideal pyramid LOD index (`0` = 1:1 full res, `1` = 1:2, ...) from physical pixel scale.
    pub fn choose_lod(effective_pixel_scale: f32, level_count: usize) -> u8 {
        if level_count <= 1 || !effective_pixel_scale.is_finite() || effective_pixel_scale <= 0.0 {
            return 0;
        }
        let max_lod = (level_count - 1) as u8;
        if effective_pixel_scale >= 1.0 {
            return 0;
        }
        let raw_lod = (1.0 / effective_pixel_scale).log2().floor().max(0.0);
        (raw_lod as u32).min(u32::from(max_lod)) as u8
    }

    /// Render Base Overview + visible high-resolution `512×512` LOD tiles, returning telemetry.
    pub fn paint_tiled_image(
        &mut self,
        paint: TiledPaintCtx<'_>,
        mut slice_tile: impl FnMut(u8, u32, u32) -> Option<PaddedTileUpload>,
    ) -> TiledRenderReport {
        if self.last_generation != paint.generation {
            // Recycle existing 512x512 GPU textures immediately into `recycled_handles` so changing
            // images reuses VRAM slots via `glTexSubImage2D` (`0` glGenTextures)!
            let old_tiles = std::mem::take(&mut self.tiles);
            self.lru_order.clear();
            for (_, v) in old_tiles {
                if self.recycled_handles.len() < self.max_slots {
                    self.recycled_handles.push(v.texture);
                }
            }
            self.last_generation = paint.generation;
        }

        paint
            .painter
            .rect_filled(paint.canvas_rect, 0.0, paint.backdrop);

        // 1. Always paint Base Overview underneath so panning/zooming never shows blank areas
        let need_ov = !matches!(&self.overview, Some((g, _)) if *g == paint.generation);
        if need_ov {
            let color_img = ColorImage::from_rgba_unmultiplied(
                [
                    paint.overview_size[0] as usize,
                    paint.overview_size[1] as usize,
                ],
                paint.overview_rgba8,
            );
            let handle = paint.ctx.load_texture(
                format!("photon-overview-{}", paint.generation),
                color_img,
                OVERVIEW_TEXTURE_OPTIONS,
            );
            self.overview = Some((paint.generation, handle));
        }

        let full_uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        let q = paint.rotation_quarters % 4;
        if let Some((_, ov_tex)) = &self.overview {
            crate::paint_transformed_texture_rect(
                paint.painter,
                paint.canvas_rect,
                ov_tex.id(),
                paint.image_rect,
                full_uv,
                paint.flip_h,
                paint.flip_v,
                q,
            );
        }

        if paint.level_dims.is_empty() {
            return TiledRenderReport {
                active_lod: 0,
                tiles_cached_gpu: self.tiles.len(),
                tiles_gpu_budget_bytes: self.budget_bytes,
                tiles_uploaded_total: self.tiles_uploaded_total,
                tiles_evicted_total: self.tiles_evicted_total,
                gl_sub_image_reuses: self.gl_sub_image_reuses,
                ..Default::default()
            };
        }

        // Compute active LOD; if active LOD is already the overview level (`level_dims.len() - 1`),
        // 1 overview draw call suffices with zero extra tile slicing!
        let active_lod = Self::choose_lod(paint.effective_pixel_scale, paint.level_dims.len());
        let overview_lod = (paint.level_dims.len() - 1) as u8;
        if active_lod == overview_lod && paint.level_dims.len() > 1 {
            return TiledRenderReport {
                active_lod,
                tiles_cached_gpu: self.tiles.len(),
                tiles_gpu_budget_bytes: self.budget_bytes,
                tiles_uploaded_total: self.tiles_uploaded_total,
                tiles_evicted_total: self.tiles_evicted_total,
                gl_sub_image_reuses: self.gl_sub_image_reuses,
                ..Default::default()
            };
        }

        let lvl_dim = paint.level_dims[usize::from(active_lod)];
        let lvl_w = lvl_dim[0].max(1) as f32;
        let lvl_h = lvl_dim[1].max(1) as f32;

        let visible = paint.image_rect.intersect(paint.canvas_rect);
        if visible.width() <= 0.0 || visible.height() <= 0.0 {
            return TiledRenderReport {
                active_lod,
                tiles_cached_gpu: self.tiles.len(),
                tiles_gpu_budget_bytes: self.budget_bytes,
                tiles_uploaded_total: self.tiles_uploaded_total,
                tiles_evicted_total: self.tiles_evicted_total,
                gl_sub_image_reuses: self.gl_sub_image_reuses,
                ..Default::default()
            };
        }

        let vis_min_x = ((visible.left() - paint.image_rect.left())
            / paint.image_rect.width().max(1.0))
        .clamp(0.0, 1.0);
        let vis_max_x = ((visible.right() - paint.image_rect.left())
            / paint.image_rect.width().max(1.0))
        .clamp(0.0, 1.0);
        let vis_min_y = ((visible.top() - paint.image_rect.top())
            / paint.image_rect.height().max(1.0))
        .clamp(0.0, 1.0);
        let vis_max_y = ((visible.bottom() - paint.image_rect.top())
            / paint.image_rect.height().max(1.0))
        .clamp(0.0, 1.0);

        // Map visual `[vis_min_x..vis_max_x, vis_min_y..vis_max_y]` back to unrotated/unflipped source `[0..1]^2`.
        let (mut rel_min_x, mut rel_max_x, mut rel_min_y, mut rel_max_y) = match q {
            1 => (vis_min_y, vis_max_y, 1.0 - vis_max_x, 1.0 - vis_min_x),
            2 => (
                1.0 - vis_max_x,
                1.0 - vis_min_x,
                1.0 - vis_max_y,
                1.0 - vis_min_y,
            ),
            3 => (1.0 - vis_max_y, 1.0 - vis_min_y, vis_min_x, vis_max_x),
            _ => (vis_min_x, vis_max_x, vis_min_y, vis_max_y),
        };
        if paint.flip_h {
            (rel_min_x, rel_max_x) = (1.0 - rel_max_x, 1.0 - rel_min_x);
        }
        if paint.flip_v {
            (rel_min_y, rel_max_y) = (1.0 - rel_max_y, 1.0 - rel_min_y);
        }

        let max_tx = lvl_dim[0].saturating_sub(1) / VIEWPORT_TILE_CONTENT_PX;
        let max_ty = lvl_dim[1].saturating_sub(1) / VIEWPORT_TILE_CONTENT_PX;

        let min_tx = ((rel_min_x * lvl_w).floor() as u32 / VIEWPORT_TILE_CONTENT_PX).min(max_tx);
        let max_vis_tx = ((rel_max_x * lvl_w).ceil() as u32 / VIEWPORT_TILE_CONTENT_PX).min(max_tx);
        let min_ty = ((rel_min_y * lvl_h).floor() as u32 / VIEWPORT_TILE_CONTENT_PX).min(max_ty);
        let max_vis_ty = ((rel_max_y * lvl_h).ceil() as u32 / VIEWPORT_TILE_CONTENT_PX).min(max_ty);

        let center_x = 0.5 * (f32::from(min_tx as u16) + f32::from(max_vis_tx as u16));
        let center_y = 0.5 * (f32::from(min_ty as u16) + f32::from(max_vis_ty as u16));

        let mut visible_keys = Vec::new();
        for ty in min_ty..=max_vis_ty {
            for tx in min_tx..=max_vis_tx {
                let dist = (tx as f32 - center_x).hypot(ty as f32 - center_y);
                visible_keys.push((dist, tx, ty));
            }
        }
        visible_keys.sort_by(|a, b| a.0.total_cmp(&b.0));

        // 1-tile perimeter prefetch ring beyond viewport edges
        let mut ring_keys = Vec::new();
        let pf_min_tx = min_tx.saturating_sub(1);
        let pf_max_tx = (max_vis_tx + 1).min(max_tx);
        let pf_min_ty = min_ty.saturating_sub(1);
        let pf_max_ty = (max_vis_ty + 1).min(max_ty);
        let mut seen_vis: HashSet<(u32, u32)> =
            visible_keys.iter().map(|(_, tx, ty)| (*tx, *ty)).collect();
        for ty in pf_min_ty..=pf_max_ty {
            for tx in pf_min_tx..=pf_max_tx {
                if !seen_vis.contains(&(tx, ty)) {
                    let dist = (tx as f32 - center_x).hypot(ty as f32 - center_y);
                    ring_keys.push((dist, tx, ty));
                    seen_vis.insert((tx, ty));
                }
            }
        }
        ring_keys.sort_by(|a, b| a.0.total_cmp(&b.0));

        // Upload up to MAX_TILE_UPLOADS_PER_FRAME missing visible tiles first, then prefetch ring
        // (skipped while actively resizing so dragging window borders stays locked at display FPS).
        let upload_budget = if paint.defer_tile_uploads {
            0
        } else {
            MAX_TILE_UPLOADS_PER_FRAME
        };
        let mut uploads = 0usize;
        let mut missing_visible = false;
        for &(_, tx, ty) in visible_keys.iter().chain(ring_keys.iter()) {
            let is_vis = tx >= min_tx && tx <= max_vis_tx && ty >= min_ty && ty <= max_vis_ty;
            let key = TileKey {
                generation: paint.generation,
                level: active_lod,
                tile_x: tx,
                tile_y: ty,
            };
            if self.tiles.contains_key(&key) {
                self.touch_lru(key);
                continue;
            }
            if uploads >= upload_budget {
                if is_vis {
                    missing_visible = true;
                }
                continue;
            }
            if let Some(slice) = slice_tile(active_lod, tx, ty) {
                self.upload_or_reuse_tile(paint.ctx, key, slice);
                uploads += 1;
            }
        }

        // Paint ready visible tiles with exact guard-border UV `[1/512 .. (1 + content)/512]`
        let tile_side_f = VIEWPORT_TILE_SIZE_PX as f32;
        let guard_f = VIEWPORT_TILE_GUARD_PX as f32;
        let mut ready_count = 0usize;
        for &(_, tx, ty) in &visible_keys {
            let key = TileKey {
                generation: paint.generation,
                level: active_lod,
                tile_x: tx,
                tile_y: ty,
            };
            let Some(tile) = self.tiles.get(&key) else {
                continue;
            };
            ready_count += 1;
            let x0_lvl = (tx * VIEWPORT_TILE_CONTENT_PX) as f32;
            let y0_lvl = (ty * VIEWPORT_TILE_CONTENT_PX) as f32;
            let x1_lvl = x0_lvl + (tile.content_width as f32);
            let y1_lvl = y0_lvl + (tile.content_height as f32);

            let mut sx0 = (x0_lvl / lvl_w).clamp(0.0, 1.0);
            let mut sx1 = (x1_lvl / lvl_w).clamp(0.0, 1.0);
            let mut sy0 = (y0_lvl / lvl_h).clamp(0.0, 1.0);
            let mut sy1 = (y1_lvl / lvl_h).clamp(0.0, 1.0);
            if paint.flip_h {
                (sx0, sx1) = (1.0 - sx1, 1.0 - sx0);
            }
            if paint.flip_v {
                (sy0, sy1) = (1.0 - sy1, 1.0 - sy0);
            }
            let (vx0, vx1, vy0, vy1) = match q {
                1 => (1.0 - sy1, 1.0 - sy0, sx0, sx1),
                2 => (1.0 - sx1, 1.0 - sx0, 1.0 - sy1, 1.0 - sy0),
                3 => (sy0, sy1, 1.0 - sx1, 1.0 - sx0),
                _ => (sx0, sx1, sy0, sy1),
            };

            let dst = Rect::from_min_max(
                Pos2::new(
                    paint.image_rect.left() + vx0 * paint.image_rect.width(),
                    paint.image_rect.top() + vy0 * paint.image_rect.height(),
                ),
                Pos2::new(
                    paint.image_rect.left() + vx1 * paint.image_rect.width(),
                    paint.image_rect.top() + vy1 * paint.image_rect.height(),
                ),
            );
            let uv = Rect::from_min_max(
                Pos2::new(guard_f / tile_side_f, guard_f / tile_side_f),
                Pos2::new(
                    (guard_f + tile.content_width as f32) / tile_side_f,
                    (guard_f + tile.content_height as f32) / tile_side_f,
                ),
            );
            crate::paint_transformed_texture_rect(
                paint.painter,
                paint.canvas_rect,
                tile.texture.id(),
                dst,
                uv,
                paint.flip_h,
                paint.flip_v,
                q,
            );
        }

        if missing_visible && !paint.defer_tile_uploads {
            paint.ctx.request_repaint();
        }

        TiledRenderReport {
            active_lod,
            visible_tiles_needed: visible_keys.len(),
            visible_tiles_ready: ready_count,
            tiles_cached_gpu: self.tiles.len(),
            tiles_gpu_budget_bytes: self.budget_bytes,
            tiles_uploaded_total: self.tiles_uploaded_total,
            tiles_evicted_total: self.tiles_evicted_total,
            gl_sub_image_reuses: self.gl_sub_image_reuses,
            pending_more_tiles: missing_visible,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choose_lod_maps_pixel_scale_cleanly_and_caps_budget() {
        assert_eq!(TiledViewportPool::choose_lod(2.0, 4), 0);
        assert_eq!(TiledViewportPool::choose_lod(1.0, 4), 0);
        assert_eq!(TiledViewportPool::choose_lod(0.49, 4), 1);
        assert_eq!(TiledViewportPool::choose_lod(0.24, 4), 2);
        assert_eq!(TiledViewportPool::choose_lod(0.01, 4), 3);

        // 1 MiB tile = 512*512*4 -> budget 10 MiB yields min 8..=10 slots
        let pool = TiledViewportPool::new(10 * 1024 * 1024);
        assert_eq!(pool.budget_bytes(), 10 * 1024 * 1024);
        assert_eq!(pool.cached_count(), 0);
    }
}
