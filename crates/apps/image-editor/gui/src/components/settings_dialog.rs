//! Modal Settings Dialog for `photon-image-editor` obeying all 7 shared UI Design Rules:
//! - `segmented_control_sized` for 2–3 option groups
//! - `ComboBox` for larger sets (`Display Font`)
//! - `preset_color_dropdown` for `Canvas Background` (`Custom…` opens `color_picker_dialog`)
//! - `dual_list_organizer_with_priority` for customizable Quick Actions with Pin priority
//! - Right-aligned two-column `setting_row` grid with fixed dialog geometry.

use comp_egui_kit::{
    AntiAliasingMode, ColorPresetOption, DesignTokens, FONT_SCALE_PCT_MAX, FONT_SCALE_PCT_MIN,
    FontChoice, OrganizerItem, ScrubberSpec, SegmentOption, ThemeMode, UI_SCALE_PCT_MAX,
    UI_SCALE_PCT_MIN, dual_list_organizer_with_priority, labeled_scrubber, preset_color_dropdown,
    section_heading, segmented_control_sized, setting_dimensions_row, setting_row,
    setting_toggle_row, settings_dialog,
};
use comp_egui_viewport::SemanticCollector;
use editor_protocol::{CanvasBackgroundMode, EditorConfig, EditorQuickActionId};
use egui::{ComboBox, Context};

use super::canvas_stage::parse_hex_rgb;
use super::push_semantic;
use super::top_bar::quick_action_icon;
use crate::ui_prefs::EditorUiPrefs;

const SETTINGS_TABS: [(&str, &str); 4] = [
    ("appearance", "Appearance"),
    ("workspace", "Workspace"),
    ("quick_actions", "Quick Actions"),
    ("performance", "Performance"),
];

pub struct EditorSettingsOutcome {
    pub config_changed: bool,
    pub open_canvas_bg_picker: bool,
}

pub fn render_editor_settings_dialog(
    ctx: &Context,
    prefs: &mut EditorUiPrefs,
    config: &mut EditorConfig,
    semantics: &mut SemanticCollector,
) -> EditorSettingsOutcome {
    if !prefs.show_settings_dialog {
        return EditorSettingsOutcome {
            config_changed: false,
            open_canvas_bg_picker: false,
        };
    }

    let before_prefs = prefs.clone();
    let before_cfg = config.clone();
    let mut open = prefs.show_settings_dialog;
    let mut tab_idx = prefs.settings_tab;
    let mut open_canvas_bg_picker = false;

    let dlg_resp = settings_dialog(
        ctx,
        "Editor Settings",
        510.0,
        &SETTINGS_TABS,
        &mut tab_idx,
        &mut open,
        Some("Reset Defaults"),
        "Close",
        |ui, tab| match tab {
            0 => {
                section_heading(ui, "Appearance");
                ui.add_space(6.0);
                setting_row(ui, "Theme", |ui, ctrl_w| {
                    let modes = [ThemeMode::Dark, ThemeMode::Light, ThemeMode::System];
                    let segs = [
                        SegmentOption {
                            id: "ed-theme-dark",
                            label: "Dark",
                            icon: None,
                            tooltip: "Studio Dark",
                        },
                        SegmentOption {
                            id: "ed-theme-light",
                            label: "Light",
                            icon: None,
                            tooltip: "Studio Light",
                        },
                        SegmentOption {
                            id: "ed-theme-system",
                            label: "System",
                            icon: None,
                            tooltip: "Follow OS preference",
                        },
                    ];
                    let sel = modes
                        .iter()
                        .position(|&m| m == prefs.theme_mode)
                        .unwrap_or(0);
                    let out = segmented_control_sized(
                        ui,
                        &segs,
                        sel,
                        ctrl_w,
                        DesignTokens::CONTROL_HEIGHT,
                    );
                    if let Some(i) = out.clicked_index {
                        prefs.theme_mode = modes[i];
                    }
                });

                setting_row(ui, "Display Font", |ui, ctrl_w| {
                    ComboBox::from_id_salt("editor_font_choice")
                        .selected_text(prefs.font_choice.label())
                        .width(ctrl_w)
                        .show_ui(ui, |ui| {
                            for choice in FontChoice::ALL {
                                ui.selectable_value(&mut prefs.font_choice, choice, choice.label());
                            }
                        });
                });

                setting_row(ui, "Canvas Background", |ui, ctrl_w| {
                    let presets = [
                        ColorPresetOption {
                            label: "Dark Neutral",
                            swatch_rgb: Some([30, 30, 32]),
                            is_checkerboard: false,
                            is_custom: false,
                        },
                        ColorPresetOption {
                            label: "Charcoal",
                            swatch_rgb: Some([40, 40, 44]),
                            is_checkerboard: false,
                            is_custom: false,
                        },
                        ColorPresetOption {
                            label: "Light Neutral",
                            swatch_rgb: Some([216, 216, 220]),
                            is_checkerboard: false,
                            is_custom: false,
                        },
                        ColorPresetOption {
                            label: "Custom…",
                            swatch_rgb: None,
                            is_checkerboard: false,
                            is_custom: true,
                        },
                    ];
                    let sel = match config.appearance.canvas_bg_mode {
                        CanvasBackgroundMode::DarkNeutral => 0,
                        CanvasBackgroundMode::Charcoal => 1,
                        CanvasBackgroundMode::LightNeutral => 2,
                        CanvasBackgroundMode::Custom => 3,
                    };
                    let custom_rgb =
                        parse_hex_rgb(&config.appearance.canvas_bg_custom).unwrap_or([32, 32, 36]);
                    let out = preset_color_dropdown(
                        ui,
                        "editor_canvas_bg_dd",
                        &presets,
                        sel,
                        custom_rgb,
                        ctrl_w,
                    );
                    if let Some(idx) = out.selected_index {
                        config.appearance.canvas_bg_mode = match idx {
                            0 => CanvasBackgroundMode::DarkNeutral,
                            1 => CanvasBackgroundMode::Charcoal,
                            2 => CanvasBackgroundMode::LightNeutral,
                            _ => CanvasBackgroundMode::Custom,
                        };
                    }
                    if out.open_custom_picker {
                        config.appearance.canvas_bg_mode = CanvasBackgroundMode::Custom;
                        open_canvas_bg_picker = true;
                    }
                });

                setting_row(ui, "Anti-Aliasing", |ui, ctrl_w| {
                    let modes = [
                        AntiAliasingMode::Off,
                        AntiAliasingMode::Smooth,
                        AntiAliasingMode::HighQuality,
                    ];
                    let segs = [
                        SegmentOption {
                            id: "ed-aa-off",
                            label: "Off",
                            icon: None,
                            tooltip: "Disable tessellation AA",
                        },
                        SegmentOption {
                            id: "ed-aa-smooth",
                            label: "Smooth",
                            icon: None,
                            tooltip: "Standard smooth AA",
                        },
                        SegmentOption {
                            id: "ed-aa-hq",
                            label: "High",
                            icon: None,
                            tooltip: "High-quality feathering",
                        },
                    ];
                    let sel = modes
                        .iter()
                        .position(|&m| m == prefs.anti_aliasing)
                        .unwrap_or(1);
                    let out = segmented_control_sized(
                        ui,
                        &segs,
                        sel,
                        ctrl_w,
                        DesignTokens::CONTROL_HEIGHT,
                    );
                    if let Some(i) = out.clicked_index {
                        prefs.anti_aliasing = modes[i];
                    }
                });

                let mut ui_sc = f32::from(prefs.ui_scale_pct);
                labeled_scrubber(
                    ui,
                    &mut ui_sc,
                    &ScrubberSpec {
                        id_salt: "ed_ui_scale",
                        label: "UI Scale",
                        min: f32::from(UI_SCALE_PCT_MIN),
                        max: f32::from(UI_SCALE_PCT_MAX),
                        default_value: 100.0,
                        step: 5.0,
                        decimals: 0,
                        suffix: "%",
                    },
                );
                prefs.ui_scale_pct = ui_sc.round() as u16;

                let mut font_sc = f32::from(prefs.font_scale_pct);
                labeled_scrubber(
                    ui,
                    &mut font_sc,
                    &ScrubberSpec {
                        id_salt: "ed_font_scale",
                        label: "Font Scale",
                        min: f32::from(FONT_SCALE_PCT_MIN),
                        max: f32::from(FONT_SCALE_PCT_MAX),
                        default_value: 100.0,
                        step: 5.0,
                        decimals: 0,
                        suffix: "%",
                    },
                );
                prefs.font_scale_pct = font_sc.round() as u16;

                setting_toggle_row(ui, "SVG Crisp Icons", &mut prefs.use_svg_icons, "");
            }
            1 => {
                section_heading(ui, "Workspace Defaults");
                ui.add_space(6.0);
                setting_dimensions_row(
                    ui,
                    "Default Canvas Size",
                    &mut config.workspace.default_doc_width,
                    16..=8192,
                    &mut config.workspace.default_doc_height,
                    16..=8192,
                    "px",
                );

                let mut grid_sp = config.workspace.grid_spacing_px as f32;
                labeled_scrubber(
                    ui,
                    &mut grid_sp,
                    &ScrubberSpec {
                        id_salt: "ed_grid_spacing",
                        label: "Grid Spacing",
                        min: 4.0,
                        max: 256.0,
                        default_value: 32.0,
                        step: 4.0,
                        decimals: 0,
                        suffix: " px",
                    },
                );
                config.workspace.grid_spacing_px = grid_sp.round() as u32;

                setting_toggle_row(
                    ui,
                    "Show Rulers on Startup",
                    &mut config.workspace.show_rulers,
                    "",
                );
                setting_toggle_row(
                    ui,
                    "Show Guides on Startup",
                    &mut config.workspace.show_guides,
                    "",
                );
                setting_toggle_row(
                    ui,
                    "Show Grid on Startup",
                    &mut config.workspace.show_grid,
                    "",
                );
                setting_toggle_row(
                    ui,
                    "Remember Panel Layout (ui_state.json)",
                    &mut config.workspace.remember_ui_state,
                    "",
                );
            }
            2 => {
                section_heading(ui, "Quick Actions (Pin Priority & Order)");
                ui.add_space(6.0);
                let all_items: Vec<OrganizerItem<'_>> = EditorQuickActionId::ALL
                    .iter()
                    .map(|&id| OrganizerItem {
                        id: id.label(),
                        label: id.label(),
                        icon: Some(quick_action_icon(id)),
                        repeatable: id == EditorQuickActionId::Separator,
                    })
                    .collect();
                let mut active_indices: Vec<usize> = config
                    .quick_actions
                    .active
                    .iter()
                    .filter_map(|id| EditorQuickActionId::ALL.iter().position(|x| x == id))
                    .collect();
                let mut pinned_indices: Vec<usize> = config
                    .quick_actions
                    .pinned
                    .iter()
                    .filter_map(|id| EditorQuickActionId::ALL.iter().position(|x| x == id))
                    .collect();

                if dual_list_organizer_with_priority(
                    ui,
                    "editor_quick_actions_org",
                    "Available",
                    "Active Toolbar",
                    &all_items,
                    &mut active_indices,
                    Some(&mut pinned_indices),
                    240.0,
                ) {
                    config.quick_actions.active = active_indices
                        .into_iter()
                        .filter_map(|i| EditorQuickActionId::ALL.get(i).copied())
                        .collect();
                    config.quick_actions.pinned = pinned_indices
                        .into_iter()
                        .filter_map(|i| EditorQuickActionId::ALL.get(i).copied())
                        .collect();
                    config.quick_actions = config.quick_actions.clone().sanitized();
                }
            }
            _ => {
                section_heading(ui, "Memory & Tile Budgets");
                ui.add_space(6.0);
                let mut undo_mib = config.performance.undo_budget_mib as f32;
                labeled_scrubber(
                    ui,
                    &mut undo_mib,
                    &ScrubberSpec {
                        id_salt: "ed_undo_budget",
                        label: "Undo RAM Budget",
                        min: 16.0,
                        max: 2048.0,
                        default_value: 256.0,
                        step: 16.0,
                        decimals: 0,
                        suffix: " MiB",
                    },
                );
                config.performance.undo_budget_mib = undo_mib.round() as u32;

                let mut undo_steps = config.performance.undo_max_steps as f32;
                labeled_scrubber(
                    ui,
                    &mut undo_steps,
                    &ScrubberSpec {
                        id_salt: "ed_undo_steps",
                        label: "Max Undo Steps",
                        min: 4.0,
                        max: 256.0,
                        default_value: 64.0,
                        step: 4.0,
                        decimals: 0,
                        suffix: "",
                    },
                );
                config.performance.undo_max_steps = undo_steps.round() as u32;

                let mut cpu_mib = config.performance.cpu_tile_cache_mib as f32;
                labeled_scrubber(
                    ui,
                    &mut cpu_mib,
                    &ScrubberSpec {
                        id_salt: "ed_cpu_cache",
                        label: "CPU Tile Cache",
                        min: 16.0,
                        max: 1024.0,
                        default_value: 128.0,
                        step: 16.0,
                        decimals: 0,
                        suffix: " MiB",
                    },
                );
                config.performance.cpu_tile_cache_mib = cpu_mib.round() as u32;

                let mut gpu_mib = config.performance.gpu_tile_budget_mib as f32;
                labeled_scrubber(
                    ui,
                    &mut gpu_mib,
                    &ScrubberSpec {
                        id_salt: "ed_gpu_cache",
                        label: "GPU Tile Pool",
                        min: 16.0,
                        max: 512.0,
                        default_value: 96.0,
                        step: 16.0,
                        decimals: 0,
                        suffix: " MiB",
                    },
                );
                config.performance.gpu_tile_budget_mib = gpu_mib.round() as u32;
            }
        },
    );

    if dlg_resp.reset_clicked {
        *config = EditorConfig::default();
        *prefs = EditorUiPrefs::from_config(config);
        prefs.show_settings_dialog = true;
    }

    prefs.show_settings_dialog = open;
    prefs.settings_tab = tab_idx;

    for (i, r) in dlg_resp.tab_rects.iter().enumerate() {
        if let Some((tid, tlbl)) = SETTINGS_TABS.get(i) {
            push_semantic(
                semantics,
                format!("settings-tab-{tid}"),
                "tab",
                *tlbl,
                *r,
                i == tab_idx,
            );
        }
    }

    let config_changed = before_prefs.theme_mode != prefs.theme_mode
        || before_prefs.ui_scale_pct != prefs.ui_scale_pct
        || before_prefs.font_scale_pct != prefs.font_scale_pct
        || before_prefs.font_choice != prefs.font_choice
        || before_prefs.use_svg_icons != prefs.use_svg_icons
        || before_prefs.anti_aliasing != prefs.anti_aliasing
        || before_cfg != *config;

    EditorSettingsOutcome {
        config_changed,
        open_canvas_bg_picker,
    }
}
