//! App-local central image canvas stage integrating `comp-egui-viewport` and `comp-egui-kit`.

use comp_egui_kit::{
    BannerKind, active_palette, edge_nav_button, paint_drop_overlay, status_banner,
};
use comp_egui_viewport::{
    EDGE_NAV_ZONE_WIDTH, GenerationTextureCache, PaddedTileUpload, SemanticCollector,
    TiledPaintCtx, TiledViewportPool, VIEWPORT_TILE_SIZE_PX, ViewportSemanticNode,
    compute_edge_nav_overlap, compute_viewport_transform, paint_image_in_canvas_with_bg,
};
use comp_image::extract_padded_tile_rgba8;
use egui::{Color32, ColorImage, Frame, Pos2, Rect, Sense, Ui};
use viewer_core::ActiveDecodedFrame;
use viewer_protocol::{LoadStatus, ViewerCommand, ViewerState, ViewportDiagnostics};

use super::ViewerUiIntent;

pub struct CanvasStageCtx<'a> {
    pub state: &'a ViewerState,
    pub active_frame: Option<&'a ActiveDecodedFrame>,
    pub hovering_drop_files: usize,
    pub tex_cache: &'a mut GenerationTextureCache,
    pub tiled_pool: &'a mut TiledViewportPool,
    pub gl_max_texture_side: u32,
    pub prev_rendered_generation: u64,
}

pub struct CanvasStageOutcome {
    pub painted_generation: u64,
    pub pending_more_tiles: bool,
    pub diagnostics: ViewportDiagnostics,
}

pub fn render_canvas_stage(
    ui: &mut Ui,
    stage: CanvasStageCtx<'_>,
    semantics: &mut SemanticCollector,
    intents: &mut Vec<ViewerUiIntent>,
) -> CanvasStageOutcome {
    let CanvasStageCtx {
        state,
        active_frame,
        hovering_drop_files,
        tex_cache,
        tiled_pool,
        gl_max_texture_side,
        prev_rendered_generation,
    } = stage;
    let ctx = ui.ctx().clone();
    let pal = active_palette(&ctx);
    let mut painted_generation = prev_rendered_generation;
    let mut pending_more_tiles = false;
    let tile_bytes = (VIEWPORT_TILE_SIZE_PX as usize) * (VIEWPORT_TILE_SIZE_PX as usize) * 4;
    let mut diagnostics = ViewportDiagnostics {
        render_tier: match state.load_status {
            LoadStatus::Idle => "idle",
            LoadStatus::Loading => "loading",
            LoadStatus::Ready => "single_texture",
            LoadStatus::Error => "error",
        }
        .to_owned(),
        gl_max_texture_size: gl_max_texture_side,
        tiles_cached_gpu: tiled_pool.cached_count(),
        tiles_gpu_bytes: tiled_pool.cached_count() * tile_bytes,
        tiles_gpu_budget_bytes: tiled_pool.budget_bytes(),
        tiles_uploaded_total: tiled_pool.tiles_uploaded_total(),
        gl_sub_image_reuses: tiled_pool.gl_sub_image_reuses(),
        single_tex_uploads: tex_cache.upload_count(),
        ..ViewportDiagnostics::default()
    };

    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(pal.bg_canvas))
        .show(ui, |ui| {
            let avail = ui.available_size();
            let (canvas_rect, resp) = ui.allocate_exact_size(avail, Sense::click_and_drag());

            if resp.dragged() {
                let delta = resp.drag_delta();
                if delta.length_sq() > 0.0 {
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::PanBy {
                        dx: delta.x,
                        dy: delta.y,
                    }));
                }
            }

            if resp.hovered() {
                let scroll_y = ctx.input(|i| i.smooth_scroll_delta.y);
                if scroll_y.abs() > 0.5 {
                    let factor = if scroll_y > 0.0 { 1.1 } else { 1.0 / 1.1 };
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::ZoomBy { factor }));
                }
            }

            let mut active_image_rect: Option<Rect> = None;

            match state.load_status {
                LoadStatus::Ready => {
                    if let Some(frame_data) = active_frame
                        && frame_data.content_generation == state.content_generation
                    {
                        let full_size = [frame_data.image.width, frame_data.image.height];
                        diagnostics.image_width = frame_data.image.width;
                        diagnostics.image_height = frame_data.image.height;
                        diagnostics.overview_width = frame_data.image.overview_width;
                        diagnostics.overview_height = frame_data.image.overview_height;
                        diagnostics.last_decode_ms = frame_data.decode_ms;

                        if let Some(pyramid) = &frame_data.image.pyramid {
                            tex_cache.clear();
                            let tf = compute_viewport_transform(
                                canvas_rect,
                                full_size,
                                state.zoom,
                                [state.pan_x, state.pan_y],
                                state.fit_to_window,
                            );
                            active_image_rect = Some(tf.image_rect);
                            let effective_pixel_scale =
                                tf.effective_scale * ctx.pixels_per_point();
                            let level_dims: Vec<[u32; 2]> =
                                pyramid.iter().map(|m| [m.width, m.height]).collect();
                            let report = tiled_pool.paint_tiled_image(
                                TiledPaintCtx {
                                    ctx: &ctx,
                                    painter: ui.painter(),
                                    canvas_rect,
                                    image_rect: tf.image_rect,
                                    backdrop: pal.bg_canvas,
                                    generation: frame_data.content_generation,
                                    full_size,
                                    overview_size: [
                                        frame_data.image.overview_width,
                                        frame_data.image.overview_height,
                                    ],
                                    overview_rgba8: &frame_data.image.rgba8,
                                    level_dims: &level_dims,
                                    effective_pixel_scale,
                                },
                                |level, tile_x, tile_y| {
                                    let mip = pyramid.get(usize::from(level))?;
                                    let padded = extract_padded_tile_rgba8(mip, tile_x, tile_y)?;
                                    let image = ColorImage::from_rgba_unmultiplied(
                                        [
                                            VIEWPORT_TILE_SIZE_PX as usize,
                                            VIEWPORT_TILE_SIZE_PX as usize,
                                        ],
                                        &padded.rgba8_512,
                                    );
                                    Some(PaddedTileUpload {
                                        content_width: padded.content_width,
                                        content_height: padded.content_height,
                                        image,
                                    })
                                },
                            );
                            pending_more_tiles = report.pending_more_tiles;
                            diagnostics.render_tier = "tiled_lod".to_owned();
                            diagnostics.active_lod = report.active_lod;
                            diagnostics.pyramid_levels = pyramid.len();
                            diagnostics.tiles_cached_gpu = report.tiles_cached_gpu;
                            diagnostics.tiles_gpu_bytes = report.tiles_cached_gpu * tile_bytes;
                            diagnostics.tiles_gpu_budget_bytes = report.tiles_gpu_budget_bytes;
                            diagnostics.tiles_uploaded_total = report.tiles_uploaded_total;
                            diagnostics.tiles_evicted_total = report.tiles_evicted_total;
                            diagnostics.gl_sub_image_reuses = report.gl_sub_image_reuses;
                            diagnostics.single_tex_uploads = tex_cache.upload_count();
                        } else if frame_data.image.is_streamed_overview {
                            tiled_pool.clear();
                            let tf = compute_viewport_transform(
                                canvas_rect,
                                full_size,
                                state.zoom,
                                [state.pan_x, state.pan_y],
                                state.fit_to_window,
                            );
                            active_image_rect = Some(tf.image_rect);
                            let tex = tex_cache.get_or_upload(
                                &ctx,
                                "active-viewer-overview",
                                frame_data.content_generation,
                                [
                                    frame_data.image.overview_width,
                                    frame_data.image.overview_height,
                                ],
                                &frame_data.image.rgba8,
                            );
                            let painter = ui.painter();
                            painter.rect_filled(canvas_rect, 0.0, pal.bg_canvas);
                            let clipped = painter.with_clip_rect(canvas_rect);
                            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                            clipped.image(tex.id(), tf.image_rect, uv, Color32::WHITE);
                            diagnostics.render_tier = "streamed_overview".to_owned();
                            diagnostics.single_tex_uploads = tex_cache.upload_count();
                            diagnostics.tiles_cached_gpu = tiled_pool.cached_count();
                            diagnostics.tiles_gpu_bytes = 0;
                        } else {
                            tiled_pool.clear();
                            let tex = tex_cache.get_or_upload(
                                &ctx,
                                "active-viewer-image",
                                frame_data.content_generation,
                                full_size,
                                &frame_data.image.rgba8,
                            );
                            let tf = paint_image_in_canvas_with_bg(
                                ui.painter(),
                                canvas_rect,
                                tex,
                                full_size,
                                state.zoom,
                                [state.pan_x, state.pan_y],
                                state.fit_to_window,
                                pal.bg_canvas,
                            );
                            active_image_rect = Some(tf.image_rect);
                            diagnostics.render_tier = "single_texture".to_owned();
                            diagnostics.single_tex_uploads = tex_cache.upload_count();
                            diagnostics.tiles_cached_gpu = tiled_pool.cached_count();
                            diagnostics.tiles_gpu_bytes = 0;
                        }
                        painted_generation = frame_data.content_generation;
                    }
                }
                LoadStatus::Error => {
                    tex_cache.clear();
                    tiled_pool.clear();
                    painted_generation = state.content_generation;
                    let detail = state.last_error.as_ref().map(|e| e.message.as_str());
                    let title = state
                        .last_error
                        .as_ref()
                        .map(|e| format!("Cannot display image ({})", e.code))
                        .unwrap_or_else(|| "Cannot display image".to_owned());
                    status_banner(ui, canvas_rect, &title, detail, BannerKind::Error);
                }
                LoadStatus::Idle => {
                    tex_cache.clear();
                    tiled_pool.clear();
                    painted_generation = state.content_generation;
                    status_banner(
                        ui,
                        canvas_rect,
                        "Photon Image Viewer — 0.1-dev (Framework Stage)",
                        Some("Open file/folder (Ctrl+O), drag & drop, or pass HEIC / WebP / PNG / JPEG / RAW via CLI"),
                        BannerKind::Idle,
                    );
                }
                LoadStatus::Loading => {
                    status_banner(
                        ui,
                        canvas_rect,
                        "Decoding image...",
                        state.current_path.as_deref(),
                        BannerKind::Loading,
                    );
                }
            }

            if state.playlist.len() > 1 && canvas_rect.width() >= EDGE_NAV_ZONE_WIDTH * 2.5 {
                let (left_overlaps, right_overlaps) = active_image_rect
                    .map_or((false, false), |img_r| {
                        compute_edge_nav_overlap(canvas_rect, img_r, EDGE_NAV_ZONE_WIDTH)
                    });
                let left_zone = Rect::from_min_max(
                    canvas_rect.left_top(),
                    Pos2::new(
                        (canvas_rect.left() + EDGE_NAV_ZONE_WIDTH).min(canvas_rect.right()),
                        canvas_rect.bottom(),
                    ),
                );
                let right_zone = Rect::from_min_max(
                    Pos2::new(
                        (canvas_rect.right() - EDGE_NAV_ZONE_WIDTH).max(canvas_rect.left()),
                        canvas_rect.top(),
                    ),
                    canvas_rect.right_bottom(),
                );
                let (left_resp, left_vis) = edge_nav_button(
                    ui,
                    "canvas-prev",
                    left_zone,
                    false,
                    left_overlaps,
                    true,
                    "Previous Image (Left)",
                );
                semantics.push(ViewportSemanticNode {
                    id: "btn-canvas-prev".to_owned(),
                    role: "button".to_owned(),
                    label: "Previous Image (Edge)".to_owned(),
                    rect: Some(left_zone),
                    enabled: ui.is_enabled(),
                    selected: false,
                    visible: left_vis,
                    value: None,
                });
                if left_resp.clicked() {
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::Previous));
                }

                let (right_resp, right_vis) = edge_nav_button(
                    ui,
                    "canvas-next",
                    right_zone,
                    true,
                    right_overlaps,
                    true,
                    "Next Image (Right)",
                );
                semantics.push(ViewportSemanticNode {
                    id: "btn-canvas-next".to_owned(),
                    role: "button".to_owned(),
                    label: "Next Image (Edge)".to_owned(),
                    rect: Some(right_zone),
                    enabled: ui.is_enabled(),
                    selected: false,
                    visible: right_vis,
                    value: None,
                });
                if right_resp.clicked() {
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::Next));
                }
            }

            if hovering_drop_files > 0 {
                paint_drop_overlay(ui, canvas_rect, "Drop image or folder to open");
            }

            semantics.push(ViewportSemanticNode {
                id: "image-viewport".to_owned(),
                role: "canvas".to_owned(),
                label: "Image Viewport".to_owned(),
                rect: Some(canvas_rect),
                enabled: true,
                selected: false,
                visible: true,
                value: state
                    .image_info
                    .as_ref()
                    .map(|i| format!("{}x{} zoom={:.2}", i.width, i.height, state.zoom)),
            });
        });

    CanvasStageOutcome {
        painted_generation,
        pending_more_tiles,
        diagnostics,
    }
}
