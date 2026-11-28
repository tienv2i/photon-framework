//! App-local Viewer top toolbar with progressive 1-by-1 smart overflow collapsing,
//! keyboard shortcut tooltips, left-aligned Open (`FolderOpen`), centered quick controls
//! (`Refresh | Zoom | Flip | Back/Fullscreen/Next | Rotate | Single/Dual/Manhwa+Options | Filmstrip+Color+Inspector`
//! followed by the inline `...` overflow button at the right end of the center strip),
//! and only `Settings` pinned on the far right.
//! `Prev`, `Fullscreen`, and `Next` are strictly preserved across all valid window widths.

use comp_egui_kit::{
    Icon, PopupMenuEntry, PopupMenuItem, active_palette, popup_menu, toolbar_icon_button,
    toolbar_separator_sized,
};
use comp_egui_viewport::{SemanticCollector, ViewportSemanticNode};
use egui::{Align, Frame, Id, Layout, Margin, Order, Pos2, Rect, Stroke, Ui, UiBuilder};
use viewer_protocol::{ViewerCommand, ViewerQuickActionConfig, ViewerState, ViewerViewMode};

use super::ViewerUiIntent;
use crate::ui_prefs::ViewerUiPrefs;

pub const TOOLBAR_BTN_SIZE: f32 = 24.0;
const TOOLBAR_GAP: f32 = 2.0;
const TOOLBAR_SEP_W: f32 = 4.0;
const TOOLBAR_SEP_H: f32 = 16.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarAction {
    Open,
    Refresh,
    ZoomIn,
    ZoomOut,
    ActualSize,
    FitWindow,
    FlipH,
    FlipV,
    Prev,
    Fullscreen,
    Next,
    RotateLeft,
    RotateRight,
    ResetRotate,
    ViewSingle,
    ViewDual,
    ViewManhwa,
    ReaderOptions,
    Filmstrip,
    ColorAdjust,
    Inspector,
    BackToBrowser,
    Settings,
}

// Progressive 1-by-1 demotion order (`Prev`, `Fullscreen`, `Next` NEVER enter overflow;
// `Inspector` demotes early while `BackToBrowser` stays protected near the end!).
const DEMOTION_ORDER: [ToolbarAction; 20] = [
    ToolbarAction::ReaderOptions,
    ToolbarAction::Inspector,
    ToolbarAction::Refresh,
    ToolbarAction::FlipV,
    ToolbarAction::FlipH,
    ToolbarAction::ResetRotate,
    ToolbarAction::RotateLeft,
    ToolbarAction::RotateRight,
    ToolbarAction::ActualSize,
    ToolbarAction::ColorAdjust,
    ToolbarAction::ViewManhwa,
    ToolbarAction::ViewDual,
    ToolbarAction::ViewSingle,
    ToolbarAction::Filmstrip,
    ToolbarAction::FitWindow,
    ToolbarAction::ZoomOut,
    ToolbarAction::ZoomIn,
    ToolbarAction::BackToBrowser,
    ToolbarAction::Open,
    ToolbarAction::Settings,
];

const LEFT_GROUP: [ToolbarAction; 1] = [ToolbarAction::Open];
const REFRESH_GROUP: [ToolbarAction; 1] = [ToolbarAction::Refresh];
const ZOOM_GROUP: [ToolbarAction; 4] = [
    ToolbarAction::ZoomIn,
    ToolbarAction::ZoomOut,
    ToolbarAction::ActualSize,
    ToolbarAction::FitWindow,
];
const FLIP_GROUP: [ToolbarAction; 2] = [ToolbarAction::FlipH, ToolbarAction::FlipV];
const NAV_GROUP: [ToolbarAction; 3] = [
    ToolbarAction::Prev,
    ToolbarAction::Fullscreen,
    ToolbarAction::Next,
];
const ROTATE_GROUP: [ToolbarAction; 3] = [
    ToolbarAction::RotateLeft,
    ToolbarAction::RotateRight,
    ToolbarAction::ResetRotate,
];
const VIEW_MODE_GROUP: [ToolbarAction; 4] = [
    ToolbarAction::ViewSingle,
    ToolbarAction::ViewDual,
    ToolbarAction::ViewManhwa,
    ToolbarAction::ReaderOptions,
];
const PANEL_GROUP: [ToolbarAction; 4] = [
    ToolbarAction::Filmstrip,
    ToolbarAction::ColorAdjust,
    ToolbarAction::Inspector,
    ToolbarAction::BackToBrowser,
];
const RIGHT_SETTINGS_GROUP: [ToolbarAction; 1] = [ToolbarAction::Settings];

fn group_width(btn_count: usize, btn_w: f32, gap: f32) -> f32 {
    if btn_count == 0 {
        0.0
    } else {
        (btn_count as f32) * btn_w + ((btn_count - 1) as f32) * gap
    }
}

fn center_cluster_width(
    sub_counts: &[usize],
    has_overflow_btn: bool,
    btn_w: f32,
    gap: f32,
    sep_w: f32,
) -> f32 {
    let non_empty: Vec<usize> = sub_counts.iter().copied().filter(|&c| c > 0).collect();
    if non_empty.is_empty() && !has_overflow_btn {
        return 0.0;
    }
    let mut w = 0.0;
    for (idx, cnt) in non_empty.iter().enumerate() {
        if idx > 0 {
            w += gap + sep_w + gap;
        }
        w += group_width(*cnt, btn_w, gap);
    }
    if has_overflow_btn {
        if !non_empty.is_empty() {
            w += gap + sep_w + gap;
        }
        w += btn_w;
    }
    w
}

pub fn is_quick_action_visible(act: ToolbarAction, cfg: &ViewerQuickActionConfig) -> bool {
    match act {
        ToolbarAction::Open => cfg.show_open,
        ToolbarAction::Refresh => cfg.show_refresh,
        ToolbarAction::ZoomIn
        | ToolbarAction::ZoomOut
        | ToolbarAction::ActualSize
        | ToolbarAction::FitWindow => cfg.show_zoom,
        ToolbarAction::FlipH | ToolbarAction::FlipV => cfg.show_flip,
        ToolbarAction::Prev | ToolbarAction::Fullscreen | ToolbarAction::Next => true,
        ToolbarAction::RotateLeft | ToolbarAction::RotateRight | ToolbarAction::ResetRotate => {
            cfg.show_rotate
        }
        ToolbarAction::ViewSingle
        | ToolbarAction::ViewDual
        | ToolbarAction::ViewManhwa
        | ToolbarAction::ReaderOptions => cfg.show_view_modes,
        ToolbarAction::Filmstrip => cfg.show_filmstrip,
        ToolbarAction::ColorAdjust => cfg.show_color_adjust,
        ToolbarAction::Inspector => cfg.show_inspector,
        ToolbarAction::BackToBrowser => cfg.show_back_to_browser,
        ToolbarAction::Settings => true,
    }
}

/// Choose how many enabled buttons collapse one-by-one into the inline `...`
/// trigger at the right end of the center quick toolbar so remaining buttons fit inside `row_width`.
/// `Prev`, `Fullscreen`, and `Next` are NEVER collapsed into overflow.
pub fn resolve_toolbar_overflow_count(
    row_width: f32,
    quick_cfg: &ViewerQuickActionConfig,
) -> Vec<ToolbarAction> {
    let btn_w = TOOLBAR_BTN_SIZE;
    let gap = TOOLBAR_GAP;
    let sep_w = TOOLBAR_SEP_W;
    let demotion_pool: Vec<ToolbarAction> = DEMOTION_ORDER
        .iter()
        .copied()
        .filter(|a| is_quick_action_visible(*a, quick_cfg))
        .collect();

    for k in 0..=demotion_pool.len() {
        let hidden = &demotion_pool[..k];
        let is_vis =
            |act: ToolbarAction| is_quick_action_visible(act, quick_cfg) && !hidden.contains(&act);
        let left_cnt = LEFT_GROUP.iter().filter(|a| is_vis(**a)).count();
        let rf_cnt = REFRESH_GROUP.iter().filter(|a| is_vis(**a)).count();
        let z_cnt = ZOOM_GROUP.iter().filter(|a| is_vis(**a)).count();
        let fl_cnt = FLIP_GROUP.iter().filter(|a| is_vis(**a)).count();
        let n_cnt = NAV_GROUP.iter().filter(|a| is_vis(**a)).count();
        let r_cnt = ROTATE_GROUP.iter().filter(|a| is_vis(**a)).count();
        let vm_cnt = VIEW_MODE_GROUP.iter().filter(|a| is_vis(**a)).count();
        let p_cnt = PANEL_GROUP.iter().filter(|a| is_vis(**a)).count();
        let rs_cnt = RIGHT_SETTINGS_GROUP.iter().filter(|a| is_vis(**a)).count();

        let left_w = group_width(left_cnt, btn_w, gap);
        let center_w = center_cluster_width(
            &[rf_cnt, z_cnt, fl_cnt, n_cnt, r_cnt, vm_cnt, p_cnt],
            k > 0,
            btn_w,
            gap,
            sep_w,
        );
        let right_w = group_width(rs_cnt, btn_w, gap);

        let inter_gaps = (if left_w > 0.0 && center_w > 0.0 {
            8.0
        } else {
            0.0
        }) + (if (left_w > 0.0 || center_w > 0.0) && right_w > 0.0 {
            8.0
        } else {
            0.0
        });

        if left_w + center_w + right_w + inter_gaps <= row_width {
            return hidden.to_vec();
        }
    }
    demotion_pool
}

struct ActionMeta {
    semantic_id: &'static str,
    label: &'static str,
    shortcut: &'static str,
    icon: Icon,
    active: bool,
    enabled: bool,
    value: Option<String>,
}

#[allow(clippy::too_many_arguments)]
fn describe_action(
    act: ToolbarAction,
    state: &ViewerState,
    prefs: &ViewerUiPrefs,
    show_color_panel: bool,
    reader_options_open: bool,
    workspace_menu_open: bool,
    is_fullscreen: bool,
    dialog_open: bool,
) -> ActionMeta {
    let has_playlist = !state.playlist.is_empty();
    let has_img = state.image_info.is_some();
    let rot_active = state.rotation_deg.rem_euclid(360) != 0;
    let is_single = state.view_mode == ViewerViewMode::Single;
    let is_actual_100 = is_single
        && !state.fit_to_window
        && (state.zoom - 1.0).abs() < 1e-3
        && state.pan_x.abs() < 1e-3
        && state.pan_y.abs() < 1e-3;
    let is_default_fit = state.fit_to_window
        && (state.zoom - 1.0).abs() < 1e-3
        && state.pan_x.abs() < 1e-3
        && state.pan_y.abs() < 1e-3;

    match act {
        ToolbarAction::Open => ActionMeta {
            semantic_id: "btn-open",
            label: "Open Images",
            shortcut: "Ctrl+O",
            icon: Icon::FolderOpen,
            active: false,
            enabled: !dialog_open,
            value: None,
        },
        ToolbarAction::Refresh => ActionMeta {
            semantic_id: "btn-refresh",
            label: "Refresh",
            shortcut: "F5",
            icon: Icon::Refresh,
            active: false,
            enabled: !dialog_open && (state.current_path.is_some() || has_playlist),
            value: None,
        },
        ToolbarAction::ZoomIn => ActionMeta {
            semantic_id: "btn-zoom-in",
            label: "Zoom In",
            shortcut: "+",
            icon: Icon::ZoomIn,
            active: false,
            enabled: true,
            value: None,
        },
        ToolbarAction::ZoomOut => ActionMeta {
            semantic_id: "btn-zoom-out",
            label: "Zoom Out",
            shortcut: "-",
            icon: Icon::ZoomOut,
            active: false,
            enabled: true,
            value: None,
        },
        ToolbarAction::ActualSize => ActionMeta {
            semantic_id: "btn-actual-size",
            label: "Actual Size (100%)",
            shortcut: "1",
            icon: Icon::ActualSize,
            active: is_actual_100,
            enabled: has_img && is_single,
            value: None,
        },
        ToolbarAction::FitWindow => ActionMeta {
            semantic_id: "btn-reset-view",
            label: "Fit to Window",
            shortcut: "0 / R",
            icon: Icon::FitView,
            active: is_default_fit,
            enabled: true,
            value: Some(format!("{:.2}", state.zoom)),
        },
        ToolbarAction::FlipH => ActionMeta {
            semantic_id: "btn-flip-h",
            label: "Flip Horizontal",
            shortcut: "H",
            icon: Icon::FlipHorizontal,
            active: state.flip_h,
            enabled: has_img,
            value: None,
        },
        ToolbarAction::FlipV => ActionMeta {
            semantic_id: "btn-flip-v",
            label: "Flip Vertical",
            shortcut: "V",
            icon: Icon::FlipVertical,
            active: state.flip_v,
            enabled: has_img,
            value: None,
        },
        ToolbarAction::Prev => ActionMeta {
            semantic_id: "btn-prev",
            label: "Previous Page / Spread",
            shortcut: "Left",
            icon: Icon::ChevronLeft,
            active: false,
            enabled: has_playlist,
            value: None,
        },
        ToolbarAction::Fullscreen => ActionMeta {
            semantic_id: "btn-fullscreen",
            label: if is_fullscreen {
                "Exit Fullscreen"
            } else {
                "Fullscreen"
            },
            shortcut: "F11",
            icon: if is_fullscreen {
                Icon::FullscreenExit
            } else {
                Icon::Fullscreen
            },
            active: is_fullscreen,
            enabled: true,
            value: None,
        },
        ToolbarAction::Next => ActionMeta {
            semantic_id: "btn-next",
            label: "Next Page / Spread",
            shortcut: "Right",
            icon: Icon::ChevronRight,
            active: false,
            enabled: has_playlist,
            value: None,
        },
        ToolbarAction::RotateLeft => ActionMeta {
            semantic_id: "btn-rotate-left",
            label: "Rotate Left 90°",
            shortcut: "[ / Ctrl+L",
            icon: Icon::RotateLeft,
            active: false,
            enabled: has_img && state.view_mode != ViewerViewMode::Vertical,
            value: None,
        },
        ToolbarAction::RotateRight => ActionMeta {
            semantic_id: "btn-rotate-right",
            label: "Rotate Right 90°",
            shortcut: "] / Ctrl+R",
            icon: Icon::RotateRight,
            active: false,
            enabled: has_img && state.view_mode != ViewerViewMode::Vertical,
            value: None,
        },
        ToolbarAction::ResetRotate => ActionMeta {
            semantic_id: "btn-reset-rotate",
            label: "Reset Rotation",
            shortcut: "Shift+R",
            icon: Icon::ResetRotate,
            active: false,
            enabled: has_img && rot_active,
            value: Some(format!("{}", state.rotation_deg)),
        },
        ToolbarAction::Filmstrip => ActionMeta {
            semantic_id: "btn-filmstrip",
            label: "Thumbnail Filmstrip",
            shortcut: "F",
            icon: Icon::Filmstrip,
            active: prefs.show_filmstrip,
            enabled: true,
            value: Some(
                if prefs.show_filmstrip {
                    "visible"
                } else {
                    "hidden"
                }
                .to_owned(),
            ),
        },
        ToolbarAction::ViewSingle => ActionMeta {
            semantic_id: "btn-view-single",
            label: "Single Page View",
            shortcut: "S",
            icon: Icon::ViewSingle,
            active: state.view_mode == ViewerViewMode::Single,
            enabled: true,
            value: Some(state.view_mode.as_str().to_owned()),
        },
        ToolbarAction::ViewDual => ActionMeta {
            semantic_id: "btn-view-dual",
            label: "Dual Page Spread (Manga Style)",
            shortcut: "D",
            icon: Icon::ViewDual,
            active: state.view_mode == ViewerViewMode::Dual,
            enabled: true,
            value: Some(if state.manga_rtl { "rtl" } else { "ltr" }.to_owned()),
        },
        ToolbarAction::ViewManhwa => ActionMeta {
            semantic_id: "btn-view-manhwa",
            label: "Vertical Strip (Manhwa Style)",
            shortcut: "M",
            icon: Icon::ViewManhwa,
            active: state.view_mode == ViewerViewMode::Vertical,
            enabled: true,
            value: Some(state.manhwa_fit_mode.as_str().to_owned()),
        },
        ToolbarAction::ReaderOptions => ActionMeta {
            semantic_id: "btn-reader-options",
            label: "Manga / Manhwa Reader Options",
            shortcut: "G",
            icon: Icon::Sliders,
            active: reader_options_open,
            enabled: true,
            value: None,
        },
        ToolbarAction::ColorAdjust => ActionMeta {
            semantic_id: "btn-color-adjust",
            label: "Color & Light Panel",
            shortcut: "A",
            icon: Icon::ColorTune,
            active: show_color_panel,
            enabled: true,
            value: None,
        },
        ToolbarAction::Inspector => ActionMeta {
            semantic_id: "btn-info",
            label: "Image Inspector",
            shortcut: "I",
            icon: Icon::Info,
            active: prefs.show_inspector,
            enabled: true,
            value: None,
        },
        ToolbarAction::BackToBrowser => ActionMeta {
            semantic_id: "btn-back-browser",
            label: "Back to Photon Browser",
            shortcut: "",
            icon: Icon::ArrowLeft,
            active: false,
            enabled: true,
            value: None,
        },
        ToolbarAction::Settings => ActionMeta {
            semantic_id: "btn-appearance",
            label: "Appearance & Settings",
            shortcut: "",
            icon: Icon::Settings,
            active: workspace_menu_open || prefs.show_settings_dialog,
            enabled: true,
            value: None,
        },
    }
}

fn emit_intent(
    act: ToolbarAction,
    state: &ViewerState,
    effective_pixel_scale: f32,
    anchor_pos: Pos2,
    intents: &mut Vec<ViewerUiIntent>,
) {
    let make_zoom = |factor: f32| -> ViewerCommand {
        if state.view_mode == ViewerViewMode::Vertical {
            ViewerCommand::ZoomBy { factor }
        } else if state.fit_to_window {
            ViewerCommand::SetZoom {
                zoom: (effective_pixel_scale.max(0.01) * factor).clamp(0.05, 64.0),
            }
        } else {
            ViewerCommand::ZoomBy { factor }
        }
    };
    match act {
        ToolbarAction::Open => intents.push(ViewerUiIntent::OpenDialogRequested),
        ToolbarAction::Refresh => intents.push(ViewerUiIntent::RefreshRequested),
        ToolbarAction::ZoomIn => intents.push(ViewerUiIntent::Domain(make_zoom(1.25))),
        ToolbarAction::ZoomOut => intents.push(ViewerUiIntent::Domain(make_zoom(0.8))),
        ToolbarAction::ActualSize => {
            intents.push(ViewerUiIntent::Domain(ViewerCommand::SetActualSize));
        }
        ToolbarAction::FitWindow => intents.push(ViewerUiIntent::Domain(ViewerCommand::ResetView)),
        ToolbarAction::FlipH => {
            intents.push(ViewerUiIntent::Domain(ViewerCommand::FlipHorizontal));
        }
        ToolbarAction::FlipV => {
            intents.push(ViewerUiIntent::Domain(ViewerCommand::FlipVertical));
        }
        ToolbarAction::Prev => intents.push(ViewerUiIntent::Domain(ViewerCommand::Previous)),
        ToolbarAction::Fullscreen => intents.push(ViewerUiIntent::ToggleFullscreen),
        ToolbarAction::Next => intents.push(ViewerUiIntent::Domain(ViewerCommand::Next)),
        ToolbarAction::RotateLeft => {
            intents.push(ViewerUiIntent::Domain(ViewerCommand::RotateLeft));
        }
        ToolbarAction::RotateRight => {
            intents.push(ViewerUiIntent::Domain(ViewerCommand::RotateRight));
        }
        ToolbarAction::ResetRotate => {
            intents.push(ViewerUiIntent::Domain(ViewerCommand::ResetRotation));
        }
        ToolbarAction::Filmstrip => intents.push(ViewerUiIntent::ToggleFilmstrip),
        ToolbarAction::ViewSingle => {
            intents.push(ViewerUiIntent::Domain(ViewerCommand::SetViewMode {
                mode: ViewerViewMode::Single,
            }))
        }
        ToolbarAction::ViewDual => {
            intents.push(ViewerUiIntent::Domain(ViewerCommand::SetViewMode {
                mode: ViewerViewMode::Dual,
            }))
        }
        ToolbarAction::ViewManhwa => {
            intents.push(ViewerUiIntent::Domain(ViewerCommand::SetViewMode {
                mode: ViewerViewMode::Vertical,
            }))
        }
        ToolbarAction::ReaderOptions => {
            intents.push(ViewerUiIntent::ReaderOptionsClicked(anchor_pos));
        }
        ToolbarAction::ColorAdjust => intents.push(ViewerUiIntent::ToggleColorPanel),
        ToolbarAction::Inspector => intents.push(ViewerUiIntent::ToggleInspector),
        ToolbarAction::BackToBrowser => intents.push(ViewerUiIntent::BackToBrowserRequested),
        ToolbarAction::Settings => intents.push(ViewerUiIntent::WorkspaceMenuClicked(anchor_pos)),
    }
}

#[allow(clippy::too_many_arguments)]
fn render_toolbar_btn(
    ui: &mut Ui,
    act: ToolbarAction,
    state: &ViewerState,
    prefs: &ViewerUiPrefs,
    show_color_panel: bool,
    reader_options_open: bool,
    workspace_menu_open: bool,
    is_fullscreen: bool,
    dialog_open: bool,
    effective_pixel_scale: f32,
    semantics: &mut SemanticCollector,
    intents: &mut Vec<ViewerUiIntent>,
) -> egui::Response {
    let meta = describe_action(
        act,
        state,
        prefs,
        show_color_panel,
        reader_options_open,
        workspace_menu_open,
        is_fullscreen,
        dialog_open,
    );
    let tooltip = if meta.shortcut.is_empty() {
        meta.label.to_owned()
    } else {
        format!("{} ({})", meta.label, meta.shortcut)
    };
    let resp = toolbar_icon_button(
        ui,
        meta.icon,
        meta.active,
        meta.enabled,
        &tooltip,
        TOOLBAR_BTN_SIZE,
    );
    semantics.record_response(
        meta.semantic_id,
        "button",
        meta.label,
        &resp,
        meta.active,
        meta.value,
    );
    if resp.clicked() {
        let anchor = Pos2::new(resp.rect.left(), resp.rect.bottom() + 4.0);
        emit_intent(act, state, effective_pixel_scale, anchor, intents);
    }
    resp
}

#[allow(clippy::too_many_arguments)]
pub fn render_top_bar(
    ui: &mut Ui,
    state: &ViewerState,
    prefs: &ViewerUiPrefs,
    quick_cfg: &ViewerQuickActionConfig,
    show_color_panel: bool,
    reader_options_open: bool,
    workspace_menu_open: bool,
    is_fullscreen: bool,
    dialog_open: bool,
    effective_pixel_scale: f32,
    zone: Rect,
    visible: bool,
    overflow_open: &mut bool,
    semantics: &mut SemanticCollector,
    intents: &mut Vec<ViewerUiIntent>,
) {
    if !visible {
        *overflow_open = false;
        semantics.push(ViewportSemanticNode {
            id: "viewer-toolbar".to_owned(),
            role: "toolbar".to_owned(),
            label: "Viewer Toolbar".to_owned(),
            rect: Some(zone),
            enabled: false,
            selected: false,
            visible: false,
            value: Some("auto_hidden".to_owned()),
        });
        return;
    }

    let ctx = ui.ctx().clone();
    let pal = active_palette(&ctx);
    let frame = Frame::NONE
        .fill(pal.bg_surface.gamma_multiply(0.97))
        .inner_margin(Margin::symmetric(10, 4))
        .stroke(Stroke::new(1.0, pal.border));

    let mut overflow_anchor: Option<Pos2> = None;
    let mut hidden_actions: Vec<ToolbarAction> = Vec::new();

    let area_resp = egui::Area::new(Id::unique("viewer_toolbar"))
        .order(Order::Middle)
        .fixed_pos(zone.min)
        .constrain(false)
        .movable(false)
        .show(&ctx, |ui| {
            frame.show(ui, |ui| {
                let inner_w = (zone.width() - 20.0).max(1.0);
                let inner_h = (zone.height() - 8.0).max(1.0);
                ui.set_min_size(egui::vec2(inner_w, inner_h));
                ui.set_max_size(egui::vec2(inner_w, inner_h));
                let row_rect = ui.available_rect_before_wrap();

                hidden_actions = resolve_toolbar_overflow_count(row_rect.width(), quick_cfg);
                let is_visible = |act: ToolbarAction| {
                    is_quick_action_visible(act, quick_cfg) && !hidden_actions.contains(&act)
                };

                if hidden_actions.is_empty() {
                    *overflow_open = false;
                }

                ui.add_enabled_ui(!dialog_open, |ui| {
                    ui.spacing_mut().item_spacing.x = TOOLBAR_GAP;

                    // 1. Left: Floating Open cluster
                    let mut left_end_x = row_rect.left();
                    ui.scope_builder(UiBuilder::new().max_rect(row_rect), |ui| {
                        ui.horizontal_centered(|ui| {
                            for act in LEFT_GROUP {
                                if is_visible(act) {
                                    let r = render_toolbar_btn(
                                        ui,
                                        act,
                                        state,
                                        prefs,
                                        show_color_panel,
                                        reader_options_open,
                                        workspace_menu_open,
                                        is_fullscreen,
                                        dialog_open,
                                        effective_pixel_scale,
                                        semantics,
                                        intents,
                                    );
                                    left_end_x = r.rect.right();
                                }
                            }
                        });
                    });

                    // 2. Right: Only Settings stays pinned on the far right edge!
                    let mut right_start_x = row_rect.right();
                    let visible_settings: Vec<ToolbarAction> = RIGHT_SETTINGS_GROUP
                        .iter()
                        .copied()
                        .filter(|a| is_visible(*a))
                        .collect();
                    if !visible_settings.is_empty() {
                        ui.scope_builder(UiBuilder::new().max_rect(row_rect), |ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                for act in visible_settings.into_iter().rev() {
                                    let r = render_toolbar_btn(
                                        ui,
                                        act,
                                        state,
                                        prefs,
                                        show_color_panel,
                                        reader_options_open,
                                        workspace_menu_open,
                                        is_fullscreen,
                                        dialog_open,
                                        effective_pixel_scale,
                                        semantics,
                                        intents,
                                    );
                                    right_start_x = r.rect.left();
                                }
                            });
                        });
                    }

                    // 3. Center Quick Controls (`Refresh | Zoom | Flip | Nav | Rotate | View | Panels` + inline `...`)
                    let vis_rf: Vec<ToolbarAction> = REFRESH_GROUP
                        .iter()
                        .copied()
                        .filter(|a| is_visible(*a))
                        .collect();
                    let vis_z: Vec<ToolbarAction> = ZOOM_GROUP
                        .iter()
                        .copied()
                        .filter(|a| is_visible(*a))
                        .collect();
                    let vis_fl: Vec<ToolbarAction> = FLIP_GROUP
                        .iter()
                        .copied()
                        .filter(|a| is_visible(*a))
                        .collect();
                    let vis_n: Vec<ToolbarAction> = NAV_GROUP.to_vec();
                    let vis_r: Vec<ToolbarAction> = ROTATE_GROUP
                        .iter()
                        .copied()
                        .filter(|a| is_visible(*a))
                        .collect();
                    let vis_vm: Vec<ToolbarAction> = VIEW_MODE_GROUP
                        .iter()
                        .copied()
                        .filter(|a| is_visible(*a))
                        .collect();
                    let vis_p: Vec<ToolbarAction> = PANEL_GROUP
                        .iter()
                        .copied()
                        .filter(|a| is_visible(*a))
                        .collect();

                    let has_overflow = !hidden_actions.is_empty();
                    let center_w = center_cluster_width(
                        &[
                            vis_rf.len(),
                            vis_z.len(),
                            vis_fl.len(),
                            vis_n.len(),
                            vis_r.len(),
                            vis_vm.len(),
                            vis_p.len(),
                        ],
                        has_overflow,
                        TOOLBAR_BTN_SIZE,
                        TOOLBAR_GAP,
                        TOOLBAR_SEP_W,
                    );
                    if center_w > 0.0 {
                        let min_x = left_end_x + 4.0;
                        let max_x = (right_start_x - 4.0 - center_w).max(min_x);
                        let ideal_x = (row_rect.center().x - center_w * 0.5).clamp(min_x, max_x);
                        let center_rect = Rect::from_min_max(
                            Pos2::new(ideal_x, row_rect.top()),
                            Pos2::new(
                                (ideal_x + center_w).min(row_rect.right()),
                                row_rect.bottom(),
                            ),
                        );
                        ui.scope_builder(UiBuilder::new().max_rect(center_rect), |ui| {
                            ui.horizontal_centered(|ui| {
                                let groups = [
                                    vis_rf.as_slice(),
                                    vis_z.as_slice(),
                                    vis_fl.as_slice(),
                                    vis_n.as_slice(),
                                    vis_r.as_slice(),
                                    vis_vm.as_slice(),
                                    vis_p.as_slice(),
                                ];
                                let mut need_sep = false;
                                for grp in groups {
                                    if grp.is_empty() {
                                        continue;
                                    }
                                    if need_sep {
                                        toolbar_separator_sized(ui, TOOLBAR_SEP_W, TOOLBAR_SEP_H);
                                    }
                                    for &act in grp {
                                        render_toolbar_btn(
                                            ui,
                                            act,
                                            state,
                                            prefs,
                                            show_color_panel,
                                            reader_options_open,
                                            workspace_menu_open,
                                            is_fullscreen,
                                            dialog_open,
                                            effective_pixel_scale,
                                            semantics,
                                            intents,
                                        );
                                    }
                                    need_sep = true;
                                }
                                if has_overflow {
                                    if need_sep {
                                        toolbar_separator_sized(ui, TOOLBAR_SEP_W, TOOLBAR_SEP_H);
                                    }
                                    let more_r = toolbar_icon_button(
                                        ui,
                                        Icon::MoreHorizontal,
                                        *overflow_open,
                                        !dialog_open,
                                        "More Toolbar Controls",
                                        TOOLBAR_BTN_SIZE,
                                    );
                                    semantics.record_response(
                                        "btn-overflow",
                                        "button",
                                        "More Toolbar Controls",
                                        &more_r,
                                        *overflow_open,
                                        Some(format!("{}", hidden_actions.len())),
                                    );
                                    if more_r.clicked() {
                                        *overflow_open = !*overflow_open;
                                    }
                                    overflow_anchor = Some(Pos2::new(
                                        more_r.rect.left(),
                                        more_r.rect.bottom() + 4.0,
                                    ));
                                }
                            });
                        });
                    }
                });
            });
        });

    if *overflow_open
        && let Some(anchor) = overflow_anchor
        && !hidden_actions.is_empty()
    {
        let metas: Vec<(ToolbarAction, ActionMeta)> = hidden_actions
            .iter()
            .copied()
            .map(|act| {
                (
                    act,
                    describe_action(
                        act,
                        state,
                        prefs,
                        show_color_panel,
                        reader_options_open,
                        workspace_menu_open,
                        is_fullscreen,
                        dialog_open,
                    ),
                )
            })
            .collect();
        let entries: Vec<PopupMenuEntry<'_>> = metas
            .iter()
            .map(|(_, m)| {
                PopupMenuEntry::Item(PopupMenuItem {
                    id: m.semantic_id,
                    label: m.label,
                    shortcut: m.shortcut,
                    icon: Some(m.icon),
                    enabled: m.enabled,
                    danger: false,
                    active: m.active,
                })
            })
            .collect();
        if let Some(clicked_id) =
            popup_menu(&ctx, "toolbar_overflow", anchor, &entries, overflow_open)
            && let Some((act, _)) = metas.into_iter().find(|(_, m)| m.semantic_id == clicked_id)
        {
            emit_intent(act, state, effective_pixel_scale, anchor, intents);
        }
    }

    semantics.push(ViewportSemanticNode {
        id: "viewer-toolbar".to_owned(),
        role: "toolbar".to_owned(),
        label: "Viewer Toolbar".to_owned(),
        rect: Some(area_resp.response.rect),
        enabled: !dialog_open,
        selected: false,
        visible: true,
        value: Some(format!("overflow={}", hidden_actions.len())),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_startup_width_has_zero_toolbar_overflow() {
        let cfg = ViewerQuickActionConfig::default();
        // Default AutoFit startup floor is 680 pt (`row_width = 660 pt`)
        assert!(resolve_toolbar_overflow_count(660.0, &cfg).is_empty());
    }

    #[test]
    fn toolbar_overflows_one_button_at_a_time_and_never_hides_nav_or_fullscreen() {
        let cfg = ViewerQuickActionConfig::default();
        assert!(resolve_toolbar_overflow_count(950.0, &cfg).is_empty());
        let mut counts = Vec::new();
        for w in (160..=660).step_by(20) {
            let hidden = resolve_toolbar_overflow_count(w as f32, &cfg);
            counts.push(hidden.len());
            assert!(!hidden.contains(&ToolbarAction::Prev));
            assert!(!hidden.contains(&ToolbarAction::Fullscreen));
            assert!(!hidden.contains(&ToolbarAction::Next));
        }
        let mut saw_partial = false;
        for pair in counts.windows(2) {
            assert!(pair[0] >= pair[1]);
            let step = pair[0] - pair[1];
            assert!(step <= 2, "unexpected jump in overflow step: {counts:?}");
            if pair[0] > 0 && pair[0] < DEMOTION_ORDER.len() {
                saw_partial = true;
            }
        }
        assert!(
            saw_partial,
            "must observe progressive 1-by-1 collapsing: {counts:?}"
        );
        let hidden_mid = resolve_toolbar_overflow_count(480.0, &cfg);
        assert!(hidden_mid.contains(&ToolbarAction::Inspector));
        assert!(!hidden_mid.contains(&ToolbarAction::BackToBrowser));
    }
}
