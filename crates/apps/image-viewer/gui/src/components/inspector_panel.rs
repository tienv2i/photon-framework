//! App-local collapsible right-side Inspector displaying image metadata & live DPI diagnostics.

use std::path::Path;

use comp_egui_kit::{ActiveFontInfo, ScaleState, active_palette, key_value_row, section_heading};
use comp_egui_viewport::SemanticCollector;
use egui::{Frame, Margin, ScrollArea, Stroke, Ui};
use viewer_protocol::ViewerState;

pub fn render_inspector_panel(
    ui: &mut Ui,
    state: &ViewerState,
    scale: &ScaleState,
    font_info: &ActiveFontInfo,
    semantics: &mut SemanticCollector,
) {
    let pal = active_palette(ui.ctx());
    let frame = Frame::NONE
        .fill(pal.bg_surface)
        .inner_margin(Margin::same(12))
        .stroke(Stroke::new(1.0, pal.border));

    let resp = egui::Panel::right("viewer_inspector")
        .default_size(250.0)
        .size_range(210.0..=380.0)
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
                        "{} / {}",
                        state.current_index.map_or(0, |i| i + 1),
                        state.playlist.len()
                    ),
                );
                if let Some(info) = &state.image_info {
                    key_value_row(
                        ui,
                        "Dimensions",
                        &format!("{} × {}", info.width, info.height),
                    );
                    key_value_row(ui, "Format", &info.format.to_ascii_uppercase());
                    key_value_row(ui, "File Size", &format_bytes(info.file_bytes));
                } else {
                    key_value_row(ui, "Status", &format!("{:?}", state.load_status));
                }
                key_value_row(ui, "Generation", &state.content_generation.to_string());
                key_value_row(ui, "Revision", &state.revision.to_string());

                ui.add_space(12.0);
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
