//! App-local Viewer top navigation & view-control toolbar.

use comp_egui_kit::{
    ButtonVariant, DesignTokens, Icon, active_palette, button, icon_button, toolbar_separator,
};
use comp_egui_viewport::SemanticCollector;
use egui::{Align, Frame, Layout, Margin, Stroke, Ui};
use viewer_protocol::{ViewerCommand, ViewerState};

use super::ViewerUiIntent;
use crate::ui_prefs::ViewerUiPrefs;

pub fn render_top_bar(
    ui: &mut Ui,
    state: &ViewerState,
    prefs: &ViewerUiPrefs,
    dialog_open: bool,
    semantics: &mut SemanticCollector,
    intents: &mut Vec<ViewerUiIntent>,
) {
    let pal = active_palette(ui.ctx());
    let frame = Frame::NONE
        .fill(pal.bg_surface)
        .inner_margin(Margin::symmetric(10, 4))
        .stroke(Stroke::new(1.0, pal.border));

    egui::Panel::top("viewer_toolbar")
        .exact_size(DesignTokens::TOOLBAR_HEIGHT)
        .frame(frame)
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                let open_btn = button(
                    ui,
                    "Open",
                    Some(Icon::FolderOpen),
                    ButtonVariant::Secondary,
                    !dialog_open,
                );
                semantics.record_response(
                    "btn-open",
                    "button",
                    "Open Images",
                    &open_btn,
                    dialog_open,
                    None,
                );
                if open_btn.clicked() {
                    intents.push(ViewerUiIntent::OpenDialogRequested);
                }

                let folder_btn = button(
                    ui,
                    "Folder",
                    Some(Icon::FolderOpen),
                    ButtonVariant::Secondary,
                    !dialog_open,
                );
                semantics.record_response(
                    "btn-open-folder",
                    "button",
                    "Open Folder",
                    &folder_btn,
                    dialog_open,
                    None,
                );
                if folder_btn.clicked() {
                    intents.push(ViewerUiIntent::OpenFolderDialogRequested);
                }

                toolbar_separator(ui);

                let has_playlist = !state.playlist.is_empty();
                let prev_btn = button(
                    ui,
                    "Prev",
                    Some(Icon::ChevronLeft),
                    ButtonVariant::Secondary,
                    has_playlist,
                );
                semantics.record_response(
                    "btn-prev",
                    "button",
                    "Previous Image",
                    &prev_btn,
                    false,
                    None,
                );
                if prev_btn.clicked() {
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::Previous));
                }

                let next_btn = button(
                    ui,
                    "Next",
                    Some(Icon::ChevronRight),
                    ButtonVariant::Secondary,
                    has_playlist,
                );
                semantics.record_response(
                    "btn-next",
                    "button",
                    "Next Image",
                    &next_btn,
                    false,
                    None,
                );
                if next_btn.clicked() {
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::Next));
                }

                toolbar_separator(ui);

                let z_out = icon_button(ui, Icon::ZoomOut, false, true, "Zoom Out (-)");
                semantics.record_response(
                    "btn-zoom-out",
                    "button",
                    "Zoom Out",
                    &z_out,
                    false,
                    None,
                );
                if z_out.clicked() {
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::ZoomBy {
                        factor: 0.8,
                    }));
                }

                let z_in = icon_button(ui, Icon::ZoomIn, false, true, "Zoom In (+)");
                semantics.record_response("btn-zoom-in", "button", "Zoom In", &z_in, false, None);
                if z_in.clicked() {
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::ZoomBy {
                        factor: 1.25,
                    }));
                }

                let is_default_fit = state.fit_to_window
                    && (state.zoom - 1.0).abs() < 1e-3
                    && state.pan_x.abs() < 1e-3
                    && state.pan_y.abs() < 1e-3;
                let reset = button(
                    ui,
                    "Fit / Reset",
                    Some(Icon::FitView),
                    ButtonVariant::Toggle {
                        active: is_default_fit,
                    },
                    true,
                );
                semantics.record_response(
                    "btn-reset-view",
                    "button",
                    "Reset View",
                    &reset,
                    is_default_fit,
                    Some(format!("{:.2}", state.zoom)),
                );
                if reset.clicked() {
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::ResetView));
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let quit_btn =
                        button(ui, "Quit", Some(Icon::Close), ButtonVariant::Ghost, true);
                    semantics.record_response("btn-quit", "button", "Quit", &quit_btn, false, None);
                    if quit_btn.clicked() {
                        intents.push(ViewerUiIntent::QuitRequested);
                    }

                    toolbar_separator(ui);

                    let info_btn = icon_button(
                        ui,
                        Icon::Info,
                        prefs.show_inspector,
                        true,
                        "Image & DPI Inspector (I)",
                    );
                    semantics.record_response(
                        "btn-info",
                        "button",
                        "Toggle Inspector",
                        &info_btn,
                        prefs.show_inspector,
                        None,
                    );
                    if info_btn.clicked() {
                        intents.push(ViewerUiIntent::ToggleInspector);
                    }

                    let app_btn = icon_button(
                        ui,
                        Icon::Sliders,
                        prefs.show_appearance_popover,
                        true,
                        "Appearance, Theme & DPI Scaling",
                    );
                    semantics.record_response(
                        "btn-appearance",
                        "button",
                        "Toggle Appearance Popover",
                        &app_btn,
                        prefs.show_appearance_popover,
                        None,
                    );
                    if app_btn.clicked() {
                        intents.push(ViewerUiIntent::ToggleAppearance);
                    }

                    let strip_btn = icon_button(
                        ui,
                        Icon::Filmstrip,
                        prefs.show_filmstrip,
                        true,
                        "Show / Hide Thumbnail Filmstrip (F)",
                    );
                    semantics.record_response(
                        "btn-filmstrip",
                        "button",
                        "Toggle Filmstrip",
                        &strip_btn,
                        prefs.show_filmstrip,
                        Some(if prefs.show_filmstrip {
                            "visible".to_owned()
                        } else {
                            "hidden".to_owned()
                        }),
                    );
                    if strip_btn.clicked() {
                        intents.push(ViewerUiIntent::ToggleFilmstrip);
                    }
                });
            });
        });
}
