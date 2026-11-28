//! App-local Viewer bottom status strip displaying playlist state and active DPI summary.

use comp_egui_kit::{DesignTokens, ScaleState, active_palette};
use comp_egui_viewport::SemanticCollector;
use egui::{Align, Frame, Layout, Margin, RichText, Stroke, Ui};
use viewer_protocol::{LoadStatus, ViewerState};

pub fn render_status_bar(
    ui: &mut Ui,
    state: &ViewerState,
    scale: &ScaleState,
    semantics: &mut SemanticCollector,
) {
    let pal = active_palette(ui.ctx());
    let frame = Frame::NONE
        .fill(pal.bg_surface)
        .inner_margin(Margin::symmetric(10, 3))
        .stroke(Stroke::new(1.0, pal.border));

    egui::Panel::bottom("viewer_status")
        .exact_size(DesignTokens::STATUSBAR_HEIGHT)
        .frame(frame)
        .show(ui, |ui| {
            let summary = match (&state.current_path, state.load_status, &state.image_info) {
                (Some(path), LoadStatus::Ready, Some(info)) => format!(
                    "[{}/{}] {} - {}x{} ({}) - zoom {:.0}%",
                    state.current_index.unwrap_or(0) + 1,
                    state.playlist.len(),
                    path,
                    info.width,
                    info.height,
                    info.format,
                    state.zoom * 100.0
                ),
                (Some(path), LoadStatus::Loading, _) => format!("Loading {path}..."),
                (Some(path), LoadStatus::Error, _) => format!(
                    "Error loading {path}: {}",
                    state
                        .last_error
                        .as_ref()
                        .map(|e| format!("{} ({})", e.message, e.code))
                        .unwrap_or_else(|| "unknown error".to_owned())
                ),
                _ => "Idle - click Open or use photon-image-viewerctl open <file>".to_owned(),
            };
            let dpi_summary = format!(
                "{} · ppp {:.2} (ui {:.0}% · font {:.0}%)",
                scale.backend.as_str(),
                scale.effective_pixels_per_point,
                scale.user_ui_scale * 100.0,
                scale.effective_font_scale * 100.0
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let badge = ui.label(RichText::new(&dpi_summary).small().color(pal.text_muted));
                semantics.record_response(
                    "dpi-badge",
                    "status",
                    "DPI Scale Summary",
                    &badge,
                    false,
                    Some(dpi_summary),
                );
                ui.add_space(10.0);
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let lbl = ui.add(
                        egui::Label::new(RichText::new(&summary).small().color(pal.text_secondary))
                            .truncate(),
                    );
                    semantics.record_response(
                        "status-bar",
                        "status",
                        "Viewer Status",
                        &lbl,
                        false,
                        Some(summary),
                    );
                });
            });
        });
}
