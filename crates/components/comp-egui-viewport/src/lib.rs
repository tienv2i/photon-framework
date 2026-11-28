//! Focused `egui` component helpers:
//! - Pure fit/zoom/pan viewport geometry math (`compute_viewport_transform`)
//! - Content-generation-keyed texture cache (`GenerationTextureCache`)
//! - Real `egui 0.37` viewport screenshot callback helper (`request_viewport_screenshot`)
//! - Lightweight semantic descriptor collector (`SemanticCollector`)
//!
//! Zero framework (`fw-*`), app (`viewer-*`), or `eframe` shell wrapper dependencies.

pub mod tiled;

use egui::{
    Color32, ColorImage, Context, Pos2, Rect, TextureFilter, TextureHandle, TextureOptions, Vec2,
};

pub use tiled::{
    MAX_TILE_UPLOADS_PER_FRAME, OVERVIEW_TEXTURE_OPTIONS, PaddedTileUpload, TILE_TEXTURE_OPTIONS,
    TiledPaintCtx, TiledRenderReport, TiledViewportPool, VIEWPORT_TILE_CONTENT_PX,
    VIEWPORT_TILE_SIZE_PX,
};

/// Inputs for calculating a DPI-aware initial window size that fits both an image
/// and the monitor's usable work area without clipping toolbars or overflowing the display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StartupWindowFitInput {
    pub image_size_px: [u32; 2],
    pub monitor_size_pt: [f32; 2],
    pub pixels_per_point: f32,
    pub chrome_size_pt: [f32; 2],
    pub max_screen_fraction: f32,
    pub min_window_pt: [f32; 2],
}

/// Result of [`compute_startup_window_fit`] in logical `egui` points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StartupWindowFitResult {
    pub target_window_pt: [f32; 2],
    pub fit_canvas_pt: [f32; 2],
    pub image_fit_scale: f32,
}

/// Compute a clean startup window size matching an image's aspect ratio at `1:1` physical pixel
/// clarity when it fits comfortably on screen, or downscaling proportionally inside
/// `monitor_size_pt * max_screen_fraction` when oversized.
pub fn compute_startup_window_fit(input: StartupWindowFitInput) -> StartupWindowFitResult {
    let ppp = input.pixels_per_point.clamp(0.5, 4.0);
    let img_w_pt = (input.image_size_px[0].max(1) as f32) / ppp;
    let img_h_pt = (input.image_size_px[1].max(1) as f32) / ppp;

    let min_win_w = input.min_window_pt[0].max(480.0);
    let min_win_h = input.min_window_pt[1].max(360.0);
    let chrome_w = input.chrome_size_pt[0].max(0.0);
    let chrome_h = input.chrome_size_pt[1].max(0.0);

    let frac = input.max_screen_fraction.clamp(0.50, 0.96);
    let mon_w = input.monitor_size_pt[0].max(min_win_w);
    let mon_h = input.monitor_size_pt[1].max(min_win_h);

    let max_win_w = (mon_w * frac).max(min_win_w);
    let max_win_h = (mon_h * frac).max(min_win_h);
    let max_canvas_w = (max_win_w - chrome_w).max(200.0);
    let max_canvas_h = (max_win_h - chrome_h).max(160.0);

    let shrink = (max_canvas_w / img_w_pt)
        .min(max_canvas_h / img_h_pt)
        .min(1.0);
    let fit_canvas_w = img_w_pt * shrink;
    let fit_canvas_h = img_h_pt * shrink;

    let target_w = (fit_canvas_w + chrome_w)
        .clamp(min_win_w, max_win_w)
        .round();
    let target_h = (fit_canvas_h + chrome_h)
        .clamp(min_win_h, max_win_h)
        .round();

    StartupWindowFitResult {
        target_window_pt: [target_w, target_h],
        fit_canvas_pt: [fit_canvas_w, fit_canvas_h],
        image_fit_scale: shrink,
    }
}

pub const EDGE_NAV_ZONE_WIDTH: f32 = 56.0;

/// Returns `(left_overlaps, right_overlaps)` indicating whether the rendered image rect
/// intersects the left (`[left, left + zone_w]`) or right (`[right - zone_w, right]`)
/// edge navigation button zones of `canvas_rect`.
///
/// When `false`, the corresponding edge button stays always visible; when `true`, it hides
/// by default so artwork stays unobstructed and reveals on hover.
pub fn compute_edge_nav_overlap(canvas_rect: Rect, image_rect: Rect, zone_w: f32) -> (bool, bool) {
    let zw = zone_w.max(0.0);
    let left_overlaps =
        image_rect.left() < canvas_rect.left() + zw && image_rect.right() > canvas_rect.left();
    let right_overlaps =
        image_rect.right() > canvas_rect.right() - zw && image_rect.left() < canvas_rect.right();
    (left_overlaps, right_overlaps)
}

/// Computed placement of an image inside an `egui` canvas rect.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportTransform {
    pub fit_scale: f32,
    pub effective_scale: f32,
    pub image_rect: Rect,
}

/// Compute fit scale, effective scale (`fit_scale * zoom` when `fit_to_window` else `zoom`),
/// and centered + panned destination rectangle.
pub fn compute_viewport_transform(
    canvas_rect: Rect,
    image_size: [u32; 2],
    zoom: f32,
    pan: [f32; 2],
    fit_to_window: bool,
) -> ViewportTransform {
    let img_w = (image_size[0].max(1)) as f32;
    let img_h = (image_size[1].max(1)) as f32;
    let avail_w = canvas_rect.width().max(1.0);
    let avail_h = canvas_rect.height().max(1.0);

    let fit_scale = (avail_w / img_w).min(avail_h / img_h).clamp(0.001, 1.0);
    let clamped_zoom = zoom.clamp(0.05, 64.0);
    let effective_scale = if fit_to_window {
        fit_scale * clamped_zoom
    } else {
        clamped_zoom
    };

    let draw_size = Vec2::new(img_w * effective_scale, img_h * effective_scale);
    let center = canvas_rect.center() + Vec2::new(pan[0], pan[1]);
    let image_rect = Rect::from_center_size(center, draw_size);

    ViewportTransform {
        fit_scale,
        effective_scale,
        image_rect,
    }
}

/// Uploads an RGBA8 image to an `egui::TextureHandle` ONLY when `generation` or `size` changes.
/// Dropping or replacing the handle automatically frees the previous GPU texture in `egui`.
#[derive(Default)]
pub struct GenerationTextureCache {
    cached: Option<(u64, [u32; 2], TextureHandle)>,
    upload_count: u64,
}

impl GenerationTextureCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn upload_count(&self) -> u64 {
        self.upload_count
    }

    pub fn current_generation(&self) -> Option<u64> {
        self.cached.as_ref().map(|(g, _, _)| *g)
    }

    pub fn clear(&mut self) {
        self.cached = None;
    }

    pub fn get_or_upload(
        &mut self,
        ctx: &Context,
        texture_name: &str,
        generation: u64,
        size: [u32; 2],
        rgba8: &[u8],
    ) -> &TextureHandle {
        let needs_upload =
            !matches!(&self.cached, Some((g, sz, _)) if *g == generation && *sz == size);
        if needs_upload {
            let color_image =
                ColorImage::from_rgba_unmultiplied([size[0] as usize, size[1] as usize], rgba8);
            // Enable hardware mipmaps (glGenerateMipmap + GL_LINEAR_MIPMAP_LINEAR) when downscaling!
            let handle = ctx.load_texture(texture_name, color_image, OVERVIEW_TEXTURE_OPTIONS);
            self.cached = Some((generation, size, handle));
            self.upload_count += 1;
        }
        &self.cached.as_ref().expect("texture uploaded").2
    }

    /// Update magnification filter on `Nearest` (`>= 4x` pixel inspection) vs `Linear` without
    /// discarding generation identity.
    pub fn options_for_scale(effective_pixel_scale: f32) -> TextureOptions {
        let mut opts = OVERVIEW_TEXTURE_OPTIONS;
        if effective_pixel_scale >= 4.0 {
            opts.magnification = TextureFilter::Nearest;
        }
        opts
    }
}

/// Raw RGBA8 pixels returned from `egui`'s real renderer screenshot readback.
#[derive(Debug, Clone)]
pub struct RawScreenshotFrame {
    pub width: u32,
    pub height: u32,
    pub rgba8: Vec<u8>,
}

/// Enqueue a real `ViewportCommand::Screenshot` on `ctx` and wake the event loop.
pub fn request_viewport_screenshot(
    ctx: &Context,
    on_captured: impl FnOnce(RawScreenshotFrame) + Send + 'static,
) {
    let callback = egui::ScreenshotCallback::new(move |image| {
        let width = image.size[0] as u32;
        let height = image.size[1] as u32;
        let mut rgba8 = Vec::with_capacity(image.pixels.len() * 4);
        for px in &image.pixels {
            rgba8.extend_from_slice(&px.to_srgba_unmultiplied());
        }
        on_captured(RawScreenshotFrame {
            width,
            height,
            rgba8,
        });
    });
    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(callback));
    ctx.request_repaint();
}

/// Toolkit-local semantic widget descriptor recorded during UI layout.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewportSemanticNode {
    pub id: String,
    pub role: String,
    pub label: String,
    pub rect: Option<Rect>,
    pub enabled: bool,
    pub selected: bool,
    pub visible: bool,
    pub value: Option<String>,
}

#[derive(Default, Debug, Clone)]
pub struct SemanticCollector {
    nodes: Vec<ViewportSemanticNode>,
}

impl SemanticCollector {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
    }

    pub fn push(&mut self, node: ViewportSemanticNode) {
        self.nodes.push(node);
    }

    pub fn record_response(
        &mut self,
        id: impl Into<String>,
        role: impl Into<String>,
        label: impl Into<String>,
        response: &egui::Response,
        selected: bool,
        value: Option<String>,
    ) {
        self.nodes.push(ViewportSemanticNode {
            id: id.into(),
            role: role.into(),
            label: label.into(),
            rect: Some(response.rect),
            enabled: response.enabled(),
            selected,
            visible: true,
            value,
        });
    }

    pub fn nodes(&self) -> &[ViewportSemanticNode] {
        &self.nodes
    }
}

/// Paint a backdrop + image texture inside `canvas_rect`, returning the painted rect.
pub fn paint_image_in_canvas(
    painter: &egui::Painter,
    canvas_rect: Rect,
    texture: &TextureHandle,
    image_size: [u32; 2],
    zoom: f32,
    pan: [f32; 2],
    fit_to_window: bool,
) -> ViewportTransform {
    paint_image_in_canvas_with_bg(
        painter,
        canvas_rect,
        texture,
        image_size,
        zoom,
        pan,
        fit_to_window,
        Color32::from_rgb(0x10, 0x12, 0x14),
    )
}

/// Paint a custom `backdrop` + image texture inside `canvas_rect`, returning the painted rect.
#[allow(clippy::too_many_arguments)]
pub fn paint_image_in_canvas_with_bg(
    painter: &egui::Painter,
    canvas_rect: Rect,
    texture: &TextureHandle,
    image_size: [u32; 2],
    zoom: f32,
    pan: [f32; 2],
    fit_to_window: bool,
    backdrop: Color32,
) -> ViewportTransform {
    painter.rect_filled(canvas_rect, 0.0, backdrop);
    let tf = compute_viewport_transform(canvas_rect, image_size, zoom, pan, fit_to_window);
    let clipped = painter.with_clip_rect(canvas_rect);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    clipped.image(texture.id(), tf.image_rect, uv, Color32::WHITE);
    tf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_transform_fits_large_image_and_applies_zoom_and_pan() {
        let canvas = Rect::from_min_size(Pos2::new(0.0, 40.0), Vec2::new(800.0, 600.0));
        let tf_fit = compute_viewport_transform(canvas, [1600, 800], 1.0, [0.0, 0.0], true);
        assert!((tf_fit.fit_scale - 0.5).abs() < 1e-4);
        assert!((tf_fit.image_rect.width() - 800.0).abs() < 1e-3);
        assert!((tf_fit.image_rect.height() - 400.0).abs() < 1e-3);

        let tf_zoomed = compute_viewport_transform(canvas, [1600, 800], 2.0, [15.0, -10.0], true);
        assert!((tf_zoomed.effective_scale - 1.0).abs() < 1e-4);
        assert!((tf_zoomed.image_rect.center().x - (canvas.center().x + 15.0)).abs() < 1e-3);
        assert!((tf_zoomed.image_rect.center().y - (canvas.center().y - 10.0)).abs() < 1e-3);
    }

    #[test]
    fn texture_cache_only_uploads_when_generation_changes_without_window() {
        let ctx = Context::default();
        let mut cache = GenerationTextureCache::new();
        let mut collector = SemanticCollector::new();
        let rgba = [10u8, 200, 30, 255].repeat(4 * 4);

        let mut out1 = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = cache.get_or_upload(ui.ctx(), "viewer-img", 1, [4, 4], &rgba);
            let _ = cache.get_or_upload(ui.ctx(), "viewer-img", 1, [4, 4], &rgba);
            let btn = ui.allocate_response(Vec2::new(60.0, 24.0), egui::Sense::click());
            collector.record_response("btn-next", "button", "Next", &btn, false, None);
        });
        out1.textures_delta.clear();

        assert_eq!(cache.upload_count(), 1);
        assert_eq!(collector.nodes().len(), 1);
        assert_eq!(collector.nodes()[0].id, "btn-next");

        let mut out2 = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = cache.get_or_upload(ui.ctx(), "viewer-img", 2, [4, 4], &rgba);
        });
        out2.textures_delta.clear();
        assert_eq!(cache.upload_count(), 2);

        drop(cache);
        let mut out3 = ctx.run_ui(egui::RawInput::default(), |_| {});
        out3.textures_delta.clear();
    }

    #[test]
    fn startup_window_fit_scales_oversized_and_preserves_small_toolbar_floor() {
        // 1920x1080 display at 1.25x DPI -> 1536x864 logical pt
        let huge = compute_startup_window_fit(StartupWindowFitInput {
            image_size_px: [6000, 4000],
            monitor_size_pt: [1536.0, 864.0],
            pixels_per_point: 1.25,
            chrome_size_pt: [0.0, 64.0],
            max_screen_fraction: 0.85,
            min_window_pt: [660.0, 440.0],
        });
        assert!(huge.target_window_pt[0] <= 1536.0 * 0.85 + 1.0);
        assert!(huge.target_window_pt[1] <= 864.0 * 0.85 + 1.0);
        assert!(huge.image_fit_scale < 1.0);
        // Canvas matches 3:2 photo aspect cleanly
        let ratio = huge.fit_canvas_pt[0] / huge.fit_canvas_pt[1];
        assert!((ratio - 1.5).abs() < 1e-3);

        // Tiny icon never crushes toolbar below 660x440
        let tiny = compute_startup_window_fit(StartupWindowFitInput {
            image_size_px: [64, 64],
            monitor_size_pt: [1536.0, 864.0],
            pixels_per_point: 1.25,
            chrome_size_pt: [0.0, 64.0],
            max_screen_fraction: 0.85,
            min_window_pt: [660.0, 440.0],
        });
        assert_eq!(tiny.target_window_pt, [660.0, 440.0]);
        assert!((tiny.image_fit_scale - 1.0).abs() < 1e-5);
    }

    #[test]
    fn edge_nav_overlap_detects_margins_vs_overflow() {
        let canvas = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 600.0));
        // Centered portrait image with large left/right margins -> neither edge overlaps
        let portrait = Rect::from_min_size(Pos2::new(300.0, 0.0), Vec2::new(400.0, 600.0));
        assert_eq!(
            compute_edge_nav_overlap(canvas, portrait, EDGE_NAV_ZONE_WIDTH),
            (false, false)
        );
        // Full-width landscape image -> both edges overlap -> auto-hide until hover
        let wide = Rect::from_min_size(Pos2::new(0.0, 100.0), Vec2::new(1000.0, 400.0));
        assert_eq!(
            compute_edge_nav_overlap(canvas, wide, EDGE_NAV_ZONE_WIDTH),
            (true, true)
        );
        // Panned far left so right margin opens up -> left overlaps only
        let panned_left = Rect::from_min_size(Pos2::new(-200.0, 50.0), Vec2::new(800.0, 500.0));
        assert_eq!(
            compute_edge_nav_overlap(canvas, panned_left, EDGE_NAV_ZONE_WIDTH),
            (true, false)
        );
    }
}
