//! App-local compact modal Settings dialog built directly on [`comp_egui_kit::settings_dialog`],
//! [`comp_egui_kit::segmented_control_sized`], [`comp_egui_kit::setting_row`],
//! [`comp_egui_kit::setting_toggle_row`], [`comp_egui_kit::setting_dimensions_row`], and
//! [`comp_egui_kit::labeled_scrubber`] using a clean two-column grid.

use comp_egui_kit::{
    AntiAliasingMode, DesignTokens, FONT_SCALE_PCT_MAX, FONT_SCALE_PCT_MIN, FontChoice,
    ScrubberSpec, SegmentOption, ThemeMode, UI_SCALE_PCT_MAX, UI_SCALE_PCT_MIN, active_palette,
    labeled_scrubber, section_heading, segmented_control_sized, setting_dimensions_row,
    setting_row, setting_toggle_row, settings_dialog,
};
use comp_egui_viewport::{SemanticCollector, ViewportSemanticNode};
use egui::{Align, ComboBox, Context, Layout, Vec2};
use viewer_protocol::{
    IoModeSetting, StartupWindowFitMode, ViewerConfig, ViewportBackground, WindowInstanceMode,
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

/// Render the centered blocking Settings modal dialog if open.
pub fn render_settings_dialog(
    ctx: &Context,
    prefs: &mut ViewerUiPrefs,
    config: &mut ViewerConfig,
    semantics: &mut SemanticCollector,
) -> SettingsRenderOutcome {
    if !prefs.show_settings_dialog {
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

    let dlg_resp = settings_dialog(
        ctx,
        "Settings",
        480.0,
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
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let swatch_w = 40.0_f32;
                        let combo_w = (ctrl_w - swatch_w - 6.0).max(96.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(combo_w, DesignTokens::CONTROL_HEIGHT),
                            Layout::top_down_justified(Align::Min),
                            |ui| {
                                ComboBox::from_id_salt("viewer_viewport_bg")
                                    .selected_text(prefs.viewport_bg.label())
                                    .width(combo_w)
                                    .show_ui(ui, |ui| {
                                        for bg in ViewportBackground::ALL {
                                            ui.selectable_value(
                                                &mut prefs.viewport_bg,
                                                bg,
                                                bg.label(),
                                            );
                                        }
                                    });
                            },
                        );
                        if ui
                            .color_edit_button_srgb(&mut prefs.viewport_custom_rgb)
                            .changed()
                        {
                            prefs.viewport_bg = ViewportBackground::Custom;
                        }
                    });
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
                section_heading(ui, "Toolbar Quick Actions");
                ui.add_space(6.0);
                setting_toggle_row(
                    ui,
                    "Open Images",
                    &mut config.quick_actions.show_open,
                    "Ctrl+O",
                );
                setting_toggle_row(ui, "Refresh", &mut config.quick_actions.show_refresh, "F5");
                setting_toggle_row(
                    ui,
                    "Zoom Group",
                    &mut config.quick_actions.show_zoom,
                    "+ / - / 100% / Fit",
                );
                setting_toggle_row(
                    ui,
                    "Flip Controls",
                    &mut config.quick_actions.show_flip,
                    "Flip H / V",
                );
                setting_toggle_row(
                    ui,
                    "Rotate Group",
                    &mut config.quick_actions.show_rotate,
                    "Left / Right / Reset",
                );
                setting_toggle_row(
                    ui,
                    "Reader Modes",
                    &mut config.quick_actions.show_view_modes,
                    "Single / Dual / Manhwa",
                );
                setting_toggle_row(
                    ui,
                    "Filmstrip Toggle",
                    &mut config.quick_actions.show_filmstrip,
                    "F",
                );
                setting_toggle_row(
                    ui,
                    "Color & Light",
                    &mut config.quick_actions.show_color_adjust,
                    "A",
                );
                setting_toggle_row(
                    ui,
                    "Image Inspector",
                    &mut config.quick_actions.show_inspector,
                    "I",
                );
                setting_toggle_row(
                    ui,
                    "Back to Browser",
                    &mut config.quick_actions.show_back_to_browser,
                    "Arrow Left",
                );
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(
                        "Prev, Fullscreen, Next, and Appearance & Settings stay pinned.",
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
