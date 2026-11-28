//! App-local compact modal Settings dialog built directly on [`comp_egui_kit::settings_dialog`],
//! [`comp_egui_kit::segmented_control_sized`], [`comp_egui_kit::preset_color_dropdown`],
//! [`comp_egui_kit::color_picker_dialog`], [`comp_egui_kit::dual_list_organizer`], and clean
//! two-column right-aligned grid rows.

use comp_egui_kit::{
    AntiAliasingMode, ColorPresetOption, DesignTokens, FONT_SCALE_PCT_MAX, FONT_SCALE_PCT_MIN,
    FontChoice, Icon, OrganizerItem, ScrubberSpec, SegmentOption, ThemeMode, UI_SCALE_PCT_MAX,
    UI_SCALE_PCT_MIN, active_palette, color_picker_dialog, dual_list_organizer_with_priority,
    labeled_scrubber, preset_color_dropdown, section_heading, segmented_control_sized,
    setting_dimensions_row, setting_row, setting_toggle_row, settings_dialog,
};
use comp_egui_viewport::{SemanticCollector, ViewportSemanticNode};
use egui::{ComboBox, Context, Id};
use viewer_protocol::{
    IoModeSetting, QuickToolbarAlign, StartupWindowFitMode, ViewerConfig, ViewerQuickActionId,
    ViewportBackground, WindowInstanceMode,
};

use crate::ui_prefs::ViewerUiPrefs;

pub struct SettingsRenderOutcome {
    pub config_changed: bool,
    pub io_mode_changed: bool,
}

const SETTINGS_TABS: [(&str, &str); 4] = [
    ("appearance", "Appearance"),
    ("window", "Window & Startup"),
    ("quick_actions", "Quick Actions"),
    ("performance", "I/O & Cache"),
];

fn io_mode_label(mode: IoModeSetting) -> &'static str {
    match mode {
        IoModeSetting::Auto => "Auto (Volume-Aware)",
        IoModeSetting::Fast => "Fast (SSD / tmpfs)",
        IoModeSetting::Conservative => "Conservative (HDD / FUSE)",
        IoModeSetting::Manual => "Manual",
    }
}

fn viewer_quick_icon(id: ViewerQuickActionId) -> Icon {
    match id {
        ViewerQuickActionId::Separator => Icon::Separator,
        ViewerQuickActionId::OpenFile => Icon::OpenFile,
        ViewerQuickActionId::OpenFolder => Icon::FolderOpen,
        ViewerQuickActionId::Refresh => Icon::Refresh,
        ViewerQuickActionId::ZoomIn => Icon::ZoomIn,
        ViewerQuickActionId::ZoomOut => Icon::ZoomOut,
        ViewerQuickActionId::ActualSize => Icon::ActualSize,
        ViewerQuickActionId::FitWindow => Icon::FitView,
        ViewerQuickActionId::FlipH => Icon::FlipHorizontal,
        ViewerQuickActionId::FlipV => Icon::FlipVertical,
        ViewerQuickActionId::Prev => Icon::ChevronLeft,
        ViewerQuickActionId::Fullscreen => Icon::Fullscreen,
        ViewerQuickActionId::Next => Icon::ChevronRight,
        ViewerQuickActionId::RotateLeft => Icon::RotateLeft,
        ViewerQuickActionId::RotateRight => Icon::RotateRight,
        ViewerQuickActionId::ResetRotate => Icon::ResetRotate,
        ViewerQuickActionId::ViewSingle => Icon::ViewSingle,
        ViewerQuickActionId::ViewDual => Icon::ViewDual,
        ViewerQuickActionId::ViewManhwa => Icon::ViewManhwa,
        ViewerQuickActionId::ReaderOptions => Icon::Sliders,
        ViewerQuickActionId::Filmstrip => Icon::Filmstrip,
        ViewerQuickActionId::ColorAdjust => Icon::ColorTune,
        ViewerQuickActionId::Inspector => Icon::Info,
        ViewerQuickActionId::BackToBrowser => Icon::ArrowLeft,
    }
}

/// Render the centered blocking Settings modal dialog + child HSV Color Picker modal if open.
pub fn render_settings_dialog(
    ctx: &Context,
    prefs: &mut ViewerUiPrefs,
    config: &mut ViewerConfig,
    semantics: &mut SemanticCollector,
) -> SettingsRenderOutcome {
    let picker_open_id = Id::unique("viewer_bg_custom_picker_open");
    if !prefs.show_settings_dialog {
        ctx.data_mut(|d| d.insert_temp(picker_open_id, false));
        return SettingsRenderOutcome {
            config_changed: false,
            io_mode_changed: false,
        };
    }

    let before_prefs = prefs.clone();
    let before_cfg = config.clone();
    let mut open = prefs.show_settings_dialog;
    let mut tab_idx = prefs.settings_tab;
    let pal = active_palette(ctx);
    let mut custom_picker_open = ctx
        .data(|d| d.get_temp::<bool>(picker_open_id))
        .unwrap_or(false);

    let dlg_resp = settings_dialog(
        ctx,
        "Settings",
        490.0,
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
                            id: "theme-dark",
                            label: "Dark",
                            icon: None,
                            tooltip: "Dark studio theme",
                        },
                        SegmentOption {
                            id: "theme-light",
                            label: "Light",
                            icon: None,
                            tooltip: "Light studio theme",
                        },
                        SegmentOption {
                            id: "theme-system",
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
                    if let Some(idx) = out.clicked_index {
                        prefs.theme_mode = modes[idx];
                    }
                });
                setting_row(ui, "Display Font", |ui, ctrl_w| {
                    ComboBox::from_id_salt("viewer_font_choice")
                        .selected_text(prefs.font_choice.label())
                        .width(ctrl_w)
                        .show_ui(ui, |ui| {
                            for choice in FontChoice::ALL {
                                ui.selectable_value(&mut prefs.font_choice, choice, choice.label());
                            }
                        });
                });
                setting_row(ui, "Viewport Background", |ui, ctrl_w| {
                    let bg_opts: Vec<ColorPresetOption<'_>> = ViewportBackground::ALL
                        .iter()
                        .map(|&bg| ColorPresetOption {
                            label: bg.label(),
                            swatch_rgb: if bg == ViewportBackground::Custom {
                                Some(prefs.viewport_custom_rgb)
                            } else {
                                bg.resolve_rgb(prefs.viewport_custom_rgb)
                            },
                            is_checkerboard: bg.is_checkerboard(),
                            is_custom: bg == ViewportBackground::Custom,
                        })
                        .collect();
                    let sel_idx = ViewportBackground::ALL
                        .iter()
                        .position(|&b| b == prefs.viewport_bg)
                        .unwrap_or(0);
                    let dd_out = preset_color_dropdown(
                        ui,
                        "viewer_viewport_bg_dd",
                        &bg_opts,
                        sel_idx,
                        prefs.viewport_custom_rgb,
                        ctrl_w,
                    );
                    semantics.push(ViewportSemanticNode {
                        id: "settings-viewport-bg".to_owned(),
                        role: "combobox".to_owned(),
                        label: "Viewport Background".to_owned(),
                        rect: dd_out.button_rect,
                        enabled: true,
                        selected: false,
                        visible: true,
                        value: Some(prefs.viewport_bg.label().to_owned()),
                    });
                    if let Some(cust_r) = dd_out.custom_item_rect {
                        semantics.push(ViewportSemanticNode {
                            id: "settings-viewport-bg-custom".to_owned(),
                            role: "menuitem".to_owned(),
                            label: "Custom Color".to_owned(),
                            rect: Some(cust_r),
                            enabled: true,
                            selected: prefs.viewport_bg == ViewportBackground::Custom,
                            visible: true,
                            value: None,
                        });
                    }
                    if let Some(idx) = dd_out.selected_index
                        && let Some(&bg) = ViewportBackground::ALL.get(idx)
                    {
                        prefs.viewport_bg = bg;
                    }
                    if dd_out.open_custom_picker {
                        custom_picker_open = true;
                    }
                });
                setting_row(ui, "Anti-Aliasing", |ui, ctrl_w| {
                    let segs = [
                        SegmentOption {
                            id: "aa-off",
                            label: "Off",
                            icon: None,
                            tooltip: "Crisp pixels without feathering",
                        },
                        SegmentOption {
                            id: "aa-smooth",
                            label: "Smooth",
                            icon: None,
                            tooltip: "Sub-pixel edge feathering",
                        },
                        SegmentOption {
                            id: "aa-msaa",
                            label: "4x MSAA",
                            icon: None,
                            tooltip: "Hardware 4x multisampling (restart)",
                        },
                    ];
                    let sel = AntiAliasingMode::ALL
                        .iter()
                        .position(|&a| a == prefs.anti_aliasing)
                        .unwrap_or(1);
                    let out = segmented_control_sized(
                        ui,
                        &segs,
                        sel,
                        ctrl_w,
                        DesignTokens::CONTROL_HEIGHT,
                    );
                    if let Some(idx) = out.clicked_index {
                        prefs.anti_aliasing = AntiAliasingMode::ALL[idx];
                    }
                });

                ui.add_space(6.0);
                let mut ui_scale = f32::from(prefs.ui_scale_pct);
                labeled_scrubber(
                    ui,
                    &mut ui_scale,
                    &ScrubberSpec {
                        id_salt: "viewer_ui_scale",
                        label: "UI Scale",
                        min: f32::from(UI_SCALE_PCT_MIN),
                        max: f32::from(UI_SCALE_PCT_MAX),
                        default_value: 100.0,
                        step: 5.0,
                        decimals: 0,
                        suffix: "%",
                    },
                );
                prefs.ui_scale_pct = ui_scale.round() as u16;

                ui.add_space(4.0);
                let mut font_scale = f32::from(prefs.font_scale_pct);
                labeled_scrubber(
                    ui,
                    &mut font_scale,
                    &ScrubberSpec {
                        id_salt: "viewer_font_scale",
                        label: "Font Scale",
                        min: f32::from(FONT_SCALE_PCT_MIN),
                        max: f32::from(FONT_SCALE_PCT_MAX),
                        default_value: 100.0,
                        step: 5.0,
                        decimals: 0,
                        suffix: "%",
                    },
                );
                prefs.font_scale_pct = font_scale.round() as u16;

                ui.add_space(8.0);
                section_heading(ui, "Icons & Graphics");
                ui.add_space(4.0);
                setting_toggle_row(ui, "SVG Icons", &mut prefs.use_svg_icons, "Lucide vectors");
                setting_toggle_row(
                    ui,
                    "GPU Acceleration",
                    &mut prefs.hardware_acceleration,
                    "Hardware Glow",
                );
                ui.label(
                    egui::RichText::new(
                        "Hardware Acceleration and 4x MSAA changes apply after restart.",
                    )
                    .size(DesignTokens::TEXT_CAPTION)
                    .color(pal.text_muted),
                );
            }
            1 => {
                section_heading(ui, "Window & Startup");
                ui.add_space(6.0);
                setting_row(ui, "Startup Sizing", |ui, ctrl_w| {
                    let modes = [
                        StartupWindowFitMode::AutoFit,
                        StartupWindowFitMode::RememberLastSize,
                        StartupWindowFitMode::FixedSize,
                    ];
                    let segs = [
                        SegmentOption {
                            id: "fit-auto",
                            label: "AutoFit",
                            icon: None,
                            tooltip: "Smart fit to first opened image",
                        },
                        SegmentOption {
                            id: "fit-last",
                            label: "Last Size",
                            icon: None,
                            tooltip: "Restore last closed window dimensions",
                        },
                        SegmentOption {
                            id: "fit-fixed",
                            label: "Fixed",
                            icon: None,
                            tooltip: "Open at fixed configured size",
                        },
                    ];
                    let sel = modes
                        .iter()
                        .position(|&m| m == config.window.startup_fit)
                        .unwrap_or(0);
                    let out = segmented_control_sized(
                        ui,
                        &segs,
                        sel,
                        ctrl_w,
                        DesignTokens::CONTROL_HEIGHT,
                    );
                    if let Some(idx) = out.clicked_index {
                        config.window.startup_fit = modes[idx];
                    }
                });
                setting_row(ui, "Window Policy", |ui, ctrl_w| {
                    let modes = [
                        WindowInstanceMode::MultiWindow,
                        WindowInstanceMode::SingleWindowReuse,
                    ];
                    let segs = [
                        SegmentOption {
                            id: "win-multi",
                            label: "Multi-Window",
                            icon: None,
                            tooltip: "Open each launch in a parallel window",
                        },
                        SegmentOption {
                            id: "win-reuse",
                            label: "Reuse Single",
                            icon: None,
                            tooltip: "Forward file opens to active window over IPC",
                        },
                    ];
                    let sel = modes
                        .iter()
                        .position(|&m| m == config.window.instance_mode)
                        .unwrap_or(0);
                    let out = segmented_control_sized(
                        ui,
                        &segs,
                        sel,
                        ctrl_w,
                        DesignTokens::CONTROL_HEIGHT,
                    );
                    if let Some(idx) = out.clicked_index {
                        config.window.instance_mode = modes[idx];
                    }
                });
                setting_dimensions_row(
                    ui,
                    "Min Window Size",
                    &mut config.window.min_width_pt,
                    380..=1920,
                    &mut config.window.min_height_pt,
                    300..=1440,
                    " pt",
                );
                setting_toggle_row(
                    ui,
                    "Session State",
                    &mut config.window.remember_ui_state,
                    "Restore panels & filmstrip",
                );

                ui.add_space(6.0);
                let mut pct = f32::from(config.window.max_screen_pct);
                labeled_scrubber(
                    ui,
                    &mut pct,
                    &ScrubberSpec {
                        id_salt: "viewer_max_screen_pct",
                        label: "AutoFit Max Screen",
                        min: 50.0,
                        max: 96.0,
                        default_value: 86.0,
                        step: 2.0,
                        decimals: 0,
                        suffix: "%",
                    },
                );
                config.window.max_screen_pct = pct.round().clamp(50.0, 96.0) as u8;
            }
            2 => {
                section_heading(ui, "Toolbar Layout & Quick Actions");
                ui.add_space(6.0);
                setting_row(ui, "Toolbar Position", |ui, ctrl_w| {
                    let segs = [
                        SegmentOption {
                            id: "qa-align-left",
                            label: "Left",
                            icon: None,
                            tooltip: "Float quick toolbar to the left",
                        },
                        SegmentOption {
                            id: "qa-align-center",
                            label: "Center",
                            icon: None,
                            tooltip: "Center quick toolbar in top bar",
                        },
                        SegmentOption {
                            id: "qa-align-right",
                            label: "Right",
                            icon: None,
                            tooltip: "Float quick toolbar to the right",
                        },
                    ];
                    let sel = QuickToolbarAlign::ALL
                        .iter()
                        .position(|&a| a == config.quick_actions.align)
                        .unwrap_or(1);
                    let out = segmented_control_sized(
                        ui,
                        &segs,
                        sel,
                        ctrl_w,
                        DesignTokens::CONTROL_HEIGHT,
                    );
                    if let Some(idx) = out.clicked_index {
                        config.quick_actions.align = QuickToolbarAlign::ALL[idx];
                    }
                });
                setting_toggle_row(
                    ui,
                    "Left Open Button",
                    &mut config.quick_actions.show_left_open,
                    "Separate Open File button on left edge",
                );
                ui.add_space(6.0);
                let all_items: Vec<OrganizerItem<'_>> = ViewerQuickActionId::ALL
                    .iter()
                    .map(|&id| OrganizerItem {
                        id: match id {
                            ViewerQuickActionId::Separator => "qa-separator",
                            ViewerQuickActionId::OpenFile => "qa-open-file",
                            ViewerQuickActionId::OpenFolder => "qa-open-folder",
                            ViewerQuickActionId::Refresh => "qa-refresh",
                            ViewerQuickActionId::ZoomIn => "qa-zoom-in",
                            ViewerQuickActionId::ZoomOut => "qa-zoom-out",
                            ViewerQuickActionId::ActualSize => "qa-actual-size",
                            ViewerQuickActionId::FitWindow => "qa-fit-window",
                            ViewerQuickActionId::FlipH => "qa-flip-h",
                            ViewerQuickActionId::FlipV => "qa-flip-v",
                            ViewerQuickActionId::Prev => "qa-prev",
                            ViewerQuickActionId::Fullscreen => "qa-fullscreen",
                            ViewerQuickActionId::Next => "qa-next",
                            ViewerQuickActionId::RotateLeft => "qa-rotate-left",
                            ViewerQuickActionId::RotateRight => "qa-rotate-right",
                            ViewerQuickActionId::ResetRotate => "qa-reset-rotate",
                            ViewerQuickActionId::ViewSingle => "qa-view-single",
                            ViewerQuickActionId::ViewDual => "qa-view-dual",
                            ViewerQuickActionId::ViewManhwa => "qa-view-manhwa",
                            ViewerQuickActionId::ReaderOptions => "qa-reader-options",
                            ViewerQuickActionId::Filmstrip => "qa-filmstrip",
                            ViewerQuickActionId::ColorAdjust => "qa-color",
                            ViewerQuickActionId::Inspector => "qa-inspector",
                            ViewerQuickActionId::BackToBrowser => "qa-back-browser",
                        },
                        label: id.label(),
                        icon: Some(viewer_quick_icon(id)),
                        repeatable: id == ViewerQuickActionId::Separator,
                    })
                    .collect();
                let mut active_indices: Vec<usize> = config
                    .quick_actions
                    .active
                    .iter()
                    .filter_map(|id| ViewerQuickActionId::ALL.iter().position(|c| c == id))
                    .collect();
                let mut pinned_indices: Vec<usize> = config
                    .quick_actions
                    .pinned
                    .iter()
                    .filter_map(|id| ViewerQuickActionId::ALL.iter().position(|c| c == id))
                    .collect();
                if dual_list_organizer_with_priority(
                    ui,
                    "viewer_quick_actions_org",
                    "All Quick Actions",
                    "Active Toolbar",
                    &all_items,
                    &mut active_indices,
                    Some(&mut pinned_indices),
                    220.0,
                ) {
                    config.quick_actions.active = active_indices
                        .into_iter()
                        .filter_map(|i| ViewerQuickActionId::ALL.get(i).copied())
                        .collect();
                    config.quick_actions.pinned = pinned_indices
                        .into_iter()
                        .filter_map(|i| ViewerQuickActionId::ALL.get(i).copied())
                        .collect();
                }
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(
                        "Click the pin icon beside any active button to prioritize keeping it visible ahead of overflowing controls.",
                    )
                    .size(DesignTokens::TEXT_CAPTION)
                    .color(pal.text_muted),
                );
            }
            _ => {
                section_heading(ui, "Storage I/O & Filmstrip");
                ui.add_space(6.0);
                setting_row(ui, "I/O Profile", |ui, ctrl_w| {
                    ComboBox::from_id_salt("viewer_io_mode")
                        .selected_text(io_mode_label(config.io.mode))
                        .width(ctrl_w)
                        .show_ui(ui, |ui| {
                            for mode in [
                                IoModeSetting::Auto,
                                IoModeSetting::Fast,
                                IoModeSetting::Conservative,
                                IoModeSetting::Manual,
                            ] {
                                ui.selectable_value(&mut config.io.mode, mode, io_mode_label(mode));
                            }
                        });
                });
                setting_toggle_row(
                    ui,
                    "Fast Prefetch",
                    &mut config.io.prefetch_enabled,
                    "Preload neighbor in Fast mode",
                );
                setting_toggle_row(
                    ui,
                    "Startup Filmstrip",
                    &mut config.filmstrip.default_visible,
                    "Show strip when opening folder",
                );
                setting_toggle_row(
                    ui,
                    "Overlay Filmstrip",
                    &mut config.filmstrip.overlay,
                    "Float strip over canvas instead of shrinking viewport",
                );

                ui.add_space(6.0);
                let mut strip_h = f32::from(prefs.tile_height_pt);
                labeled_scrubber(
                    ui,
                    &mut strip_h,
                    &ScrubberSpec {
                        id_salt: "viewer_filmstrip_h",
                        label: "Filmstrip Height",
                        min: 64.0,
                        max: 180.0,
                        default_value: 96.0,
                        step: 4.0,
                        decimals: 0,
                        suffix: " pt",
                    },
                );
                prefs.tile_height_pt = strip_h.round().clamp(64.0, 180.0) as u16;

                ui.add_space(4.0);
                let mut tile_mib = f32::from(config.cache.gpu_tile_budget_mib);
                labeled_scrubber(
                    ui,
                    &mut tile_mib,
                    &ScrubberSpec {
                        id_salt: "viewer_tile_budget",
                        label: "GPU Tile Budget",
                        min: 32.0,
                        max: 256.0,
                        default_value: 96.0,
                        step: 16.0,
                        decimals: 0,
                        suffix: " MiB",
                    },
                );
                config.cache.gpu_tile_budget_mib = tile_mib.round().clamp(32.0, 256.0) as u16;
            }
        },
    );

    if custom_picker_open && prefs.show_settings_dialog {
        let pick_out = color_picker_dialog(
            ctx,
            "viewer_bg_color",
            &mut custom_picker_open,
            &mut prefs.viewport_custom_rgb,
        );
        if pick_out.applied || pick_out.open {
            prefs.viewport_bg = ViewportBackground::Custom;
        }
    }
    ctx.data_mut(|d| d.insert_temp(picker_open_id, custom_picker_open));

    prefs.settings_tab = tab_idx;
    prefs.show_settings_dialog = dlg_resp.is_open;

    if dlg_resp.reset_clicked {
        let keep_inspector = prefs.show_inspector;
        let keep_filmstrip = prefs.show_filmstrip;
        let keep_w = prefs.window_width;
        let keep_h = prefs.window_height;
        let keep_tab = prefs.settings_tab;
        let defaults = ViewerConfig::default();
        *config = defaults.clone();
        *prefs = ViewerUiPrefs {
            window_width: keep_w,
            window_height: keep_h,
            show_inspector: keep_inspector,
            show_filmstrip: keep_filmstrip,
            tile_height_pt: defaults.filmstrip.tile_height_pt,
            show_settings_dialog: true,
            settings_tab: keep_tab,
            ..ViewerUiPrefs::default()
        };
    }

    if prefs.show_settings_dialog {
        for (idx, rect) in dlg_resp.tab_rects.iter().enumerate() {
            if let Some((_, label)) = SETTINGS_TABS.get(idx) {
                semantics.push(ViewportSemanticNode {
                    id: format!("settings-tab-{idx}"),
                    role: "tab".to_owned(),
                    label: (*label).to_owned(),
                    rect: Some(*rect),
                    enabled: true,
                    selected: idx == prefs.settings_tab,
                    visible: true,
                    value: None,
                });
            }
        }
        semantics.push(ViewportSemanticNode {
            id: "settings-dialog".to_owned(),
            role: "dialog".to_owned(),
            label: "Settings".to_owned(),
            rect: Some(ctx.content_rect()),
            enabled: true,
            selected: false,
            visible: true,
            value: Some(
                SETTINGS_TABS[prefs.settings_tab.min(SETTINGS_TABS.len() - 1)]
                    .0
                    .to_owned(),
            ),
        });
    }

    config.filmstrip.tile_height_pt = prefs.tile_height_pt.clamp(64, 180);
    *config = config.clone().sanitized();

    let appearance_changed = prefs.theme_mode != before_prefs.theme_mode
        || prefs.ui_scale_pct != before_prefs.ui_scale_pct
        || prefs.font_scale_pct != before_prefs.font_scale_pct
        || prefs.font_choice != before_prefs.font_choice
        || prefs.tile_height_pt != before_prefs.tile_height_pt
        || prefs.viewport_bg != before_prefs.viewport_bg
        || prefs.viewport_custom_rgb != before_prefs.viewport_custom_rgb
        || prefs.use_svg_icons != before_prefs.use_svg_icons
        || prefs.hardware_acceleration != before_prefs.hardware_acceleration
        || prefs.anti_aliasing != before_prefs.anti_aliasing;
    let io_mode_changed = config.io.mode != before_cfg.io.mode;
    let config_changed = appearance_changed || *config != before_cfg;

    SettingsRenderOutcome {
        config_changed,
        io_mode_changed,
    }
}
