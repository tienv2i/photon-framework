//! App-local central image canvas stage integrating `comp-egui-viewport` and `comp-egui-kit`.

use comp_egui_kit::{BannerKind, active_palette, paint_drop_overlay, status_banner};
use comp_egui_viewport::{
    GenerationTextureCache, SemanticCollector, ViewportSemanticNode, paint_image_in_canvas_with_bg,
};
use egui::{Frame, Sense, Ui};
use viewer_core::ActiveDecodedFrame;
use viewer_protocol::{LoadStatus, ViewerCommand, ViewerState};

use super::ViewerUiIntent;

pub struct CanvasStageCtx<'a> {
    pub state: &'a ViewerState,
    pub active_frame: Option<&'a ActiveDecodedFrame>,
    pub hovering_drop_files: usize,
    pub tex_cache: &'a mut GenerationTextureCache,
    pub prev_rendered_generation: u64,
}

pub fn render_canvas_stage(
    ui: &mut Ui,
    stage: CanvasStageCtx<'_>,
    semantics: &mut SemanticCollector,
    intents: &mut Vec<ViewerUiIntent>,
) -> u64 {
    let CanvasStageCtx {
        state,
        active_frame,
        hovering_drop_files,
        tex_cache,
        prev_rendered_generation,
    } = stage;
    let ctx = ui.ctx().clone();
    let pal = active_palette(&ctx);
    let mut painted_generation = prev_rendered_generation;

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

            match state.load_status {
                LoadStatus::Ready => {
                    if let Some(frame_data) = active_frame
                        && frame_data.content_generation == state.content_generation
                    {
                        let tex = tex_cache.get_or_upload(
                            &ctx,
                            "active-viewer-image",
                            frame_data.content_generation,
                            [frame_data.image.width, frame_data.image.height],
                            &frame_data.image.rgba8,
                        );
                        let _tf = paint_image_in_canvas_with_bg(
                            ui.painter(),
                            canvas_rect,
                            tex,
                            [frame_data.image.width, frame_data.image.height],
                            state.zoom,
                            [state.pan_x, state.pan_y],
                            state.fit_to_window,
                            pal.bg_canvas,
                        );
                        painted_generation = frame_data.content_generation;
                    }
                }
                LoadStatus::Error => {
                    tex_cache.clear();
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

    painted_generation
}
