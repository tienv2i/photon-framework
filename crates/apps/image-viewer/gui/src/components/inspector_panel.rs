//! App-local collapsible right-side Inspector displaying image metadata, Adaptive I/O
//! admission telemetry, Filmstrip cache stats, and live DPI diagnostics.

use std::path::Path;

use comp_egui_kit::{ActiveFontInfo, ScaleState, active_palette, key_value_row, section_heading};
use comp_egui_viewport::SemanticCollector;
use egui::{Frame, Margin, ScrollArea, Stroke, Ui};
use viewer_protocol::{FilmstripDiagnostics, IoDiagnostics, ViewerState, ViewportDiagnostics};

pub struct InspectorPanelCtx<'a> {
    pub state: &'a ViewerState,
    pub scale: &'a ScaleState,
    pub font_info: &'a ActiveFontInfo,
    pub io_diag: &'a IoDiagnostics,
    pub strip_diag: &'a FilmstripDiagnostics,
    pub viewport_diag: &'a ViewportDiagnostics,
}

pub fn render_inspector_panel(
    ui: &mut Ui,
    info: InspectorPanelCtx<'_>,
    semantics: &mut SemanticCollector,
) {
    let InspectorPanelCtx {
        state,
        scale,
        font_info,
        io_diag,
        strip_diag,
        viewport_diag,
    } = info;
    let pal = active_palette(ui.ctx());
    let frame = Frame::NONE
        .fill(pal.bg_surface)
        .inner_margin(Margin::same(12))
        .stroke(Stroke::new(1.0, pal.border));

    let resp = egui::Panel::right("viewer_inspector")
        .default_size(255.0)
        .size_range(210.0..=390.0)
        .frame(frame)
        .show(ui, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                section_heading(ui, "Image Metadata");
                ui.add_space(4.0);

                let file_name = state
                    .current_path
                    .as_deref()
                    .and_then(|p| Path::new(p).file_name())
                    .and_then(|n| n.to_str())
                    .unwrap_or("—");
                key_value_row(ui, "File", file_name);
                key_value_row(
                    ui,
                    "Playlist",
                    &format!(
                        "{} / {}{}",
                        state.current_index.map_or(0, |i| i + 1),
                        state.playlist.len(),
                        if state.scan_in_progress {
                            " (scanning…)"
                        } else {
                            ""
                        }
                    ),
                );
                if let Some(info) = &state.image_info {
                    key_value_row(
                        ui,
                        "Dimensions",
                        &format!("{} × {}", info.width, info.height),
                    );
                    key_value_row(ui, "Format", &info.format.to_ascii_uppercase());
                    key_value_row(ui, "EXIF Orient", &info.orientation.to_string());
                    key_value_row(ui, "File Size", &format_bytes(info.file_bytes));
                } else {
                    key_value_row(ui, "Status", &format!("{:?}", state.load_status));
                }
                key_value_row(ui, "Generation", &state.content_generation.to_string());
                key_value_row(ui, "Revision", &state.revision.to_string());

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);

                section_heading(ui, "Adaptive I/O & Filmstrip");
                ui.add_space(4.0);
                key_value_row(
                    ui,
                    "Storage",
                    &format!("{} ({})", io_diag.detected_medium, io_diag.fs_type),
                );
                key_value_row(
                    ui,
                    "I/O Profile",
                    &format!(
                        "{} (cfg: {})",
                        io_diag.effective_profile,
                        io_diag.configured_mode.as_str()
                    ),
                );
                key_value_row(ui, "Prefetch Hits", &io_diag.prefetch_hits.to_string());
                key_value_row(
                    ui,
                    "Thumb RAM",
                    &format!(
                        "{} ({} items)",
                        format_bytes(strip_diag.ram_cache_bytes as u64),
                        strip_diag.ram_cache_entries
                    ),
                );
                key_value_row(
                    ui,
                    "Thumb GPU",
                    &format!(
                        "{} ({} tex)",
                        format_bytes(strip_diag.gpu_cache_bytes as u64),
                        strip_diag.gpu_cache_entries
                    ),
                );

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);

                section_heading(ui, "Glow Viewport & LOD");
                ui.add_space(4.0);
                key_value_row(ui, "Render Tier", &viewport_diag.render_tier);
                key_value_row(
                    ui,
                    "GL Max Texture",
                    &format!("{} px", viewport_diag.gl_max_texture_size),
                );
                key_value_row(
                    ui,
                    "Overview",
                    &format!(
                        "{} × {}",
                        viewport_diag.overview_width, viewport_diag.overview_height
                    ),
                );
                key_value_row(
                    ui,
                    "LOD / Levels",
                    &format!(
                        "L{} ({} levels)",
                        viewport_diag.active_lod, viewport_diag.pyramid_levels
                    ),
                );
                key_value_row(
                    ui,
                    "GPU Tiles",
                    &format!(
                        "{} / {} ({} reuse)",
                        viewport_diag.tiles_cached_gpu,
                        format_bytes(viewport_diag.tiles_gpu_budget_bytes as u64),
                        viewport_diag.gl_sub_image_reuses
                    ),
                );
                key_value_row(
                    ui,
                    "Last Decode",
                    &format!("{:.1} ms", viewport_diag.last_decode_ms),
                );

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);

                section_heading(ui, "DPI & Typography");
                ui.add_space(4.0);
                key_value_row(ui, "Desktop", scale.desktop.as_str());
                key_value_row(ui, "Window Backend", scale.backend.as_str());
                key_value_row(
                    ui,
                    "Native PPP",
                    &format!("{:.2}", scale.native_pixels_per_point),
                );
                key_value_row(
                    ui,
                    "User UI Scale",
                    &format!("{:.0}%", scale.user_ui_scale * 100.0),
                );
                key_value_row(ui, "OS Text Scale", &format!("{:.2}×", scale.os_text_scale));
                key_value_row(
                    ui,
                    "Effective PPP",
                    &format!("{:.2}", scale.effective_pixels_per_point),
                );
                key_value_row(
                    ui,
                    "Effective Font",
                    &format!("{:.0}%", scale.effective_font_scale * 100.0),
                );
                key_value_row(
                    ui,
                    "Double-Scale Guard",
                    if scale.double_scale_prevented {
                        "Active (Prevented)"
                    } else {
                        "Clean"
                    },
                );
                key_value_row(ui, "Active Font", &font_info.resolved_family_label);
            });
        });

    semantics.record_response(
        "inspector-panel",
        "region",
        "Image & DPI Inspector",
        &resp.response,
        true,
        Some(format!("ppp={:.2}", scale.effective_pixels_per_point)),
    );
}

fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    if bytes as f64 >= MIB {
        format!("{:.2} MiB", (bytes as f64) / MIB)
    } else if bytes as f64 >= KIB {
        format!("{:.1} KiB", (bytes as f64) / KIB)
    } else {
        format!("{bytes} B")
    }
}
