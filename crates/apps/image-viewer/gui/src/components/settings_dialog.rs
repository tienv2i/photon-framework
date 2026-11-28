//! App-local modal Settings dialog built directly on [`comp_egui_kit::settings_dialog`]
//! (`dialogs::custom`), uniting Appearance, Window Startup/Instance behavior, and I/O/Cache.

use comp_egui_kit::{
    ButtonVariant, FONT_SCALE_PCT_MAX, FONT_SCALE_PCT_MIN, FontChoice, ThemeMode, UI_SCALE_PCT_MAX,
    UI_SCALE_PCT_MIN, button, section_heading, settings_dialog,
};
use comp_egui_viewport::{SemanticCollector, ViewportSemanticNode};
use egui::{ComboBox, Context, Slider};
use viewer_protocol::{IoModeSetting, StartupWindowFitMode, ViewerConfig, WindowInstanceMode};

use crate::ui_prefs::ViewerUiPrefs;

pub struct SettingsRenderOutcome {
    pub config_changed: bool,
    pub io_mode_changed: bool,
}

const SETTINGS_TABS: [(&str, &str); 3] = [
    ("appearance", "Appearance"),
    ("window", "Window & Startup"),
    ("performance", "I/O & Cache"),
];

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

    let dlg_resp = settings_dialog(
        ctx,
        "Settings",
        460.0,
        &SETTINGS_TABS,
        &mut tab_idx,
        &mut open,
        Some("Reset Defaults"),
        "Close",
        |ui, tab| match tab {
            0 => {
                section_heading(ui, "Theme");
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    for mode in ThemeMode::ALL {
                        if button(
                            ui,
                            mode.label(),
                            None,
                            ButtonVariant::Toggle {
                                active: prefs.theme_mode == mode,
                            },
                            true,
                        )
                        .clicked()
                        {
                            prefs.theme_mode = mode;
                        }
                    }
                });

                ui.add_space(10.0);
                section_heading(ui, "UI Scale (Interface & Controls)");
                ui.add(
                    Slider::new(&mut prefs.ui_scale_pct, UI_SCALE_PCT_MIN..=UI_SCALE_PCT_MAX)
                        .step_by(5.0)
                        .suffix("%"),
                );

                ui.add_space(8.0);
                section_heading(ui, "Font Scale (Typography)");
                ui.add(
                    Slider::new(
                        &mut prefs.font_scale_pct,
                        FONT_SCALE_PCT_MIN..=FONT_SCALE_PCT_MAX,
                    )
                    .step_by(5.0)
                    .suffix("%"),
                );

                ui.add_space(8.0);
                section_heading(ui, "Display Font");
                ComboBox::from_id_salt("viewer_font_choice")
                    .selected_text(prefs.font_choice.label())
                    .width(260.0)
                    .show_ui(ui, |ui| {
                        for choice in FontChoice::ALL {
                            ui.selectable_value(&mut prefs.font_choice, choice, choice.label());
                        }
                    });
            }
            1 => {
                section_heading(ui, "Startup Window Sizing");
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for (mode, label) in [
                        (StartupWindowFitMode::AutoFit, "AutoFit (Smart)"),
                        (StartupWindowFitMode::RememberLastSize, "Remember Last"),
                        (StartupWindowFitMode::FixedSize, "Fixed Size"),
                    ] {
                        if button(
                            ui,
                            label,
                            None,
                            ButtonVariant::Toggle {
                                active: config.window.startup_fit == mode,
                            },
                            true,
                        )
                        .clicked()
                        {
                            config.window.startup_fit = mode;
                        }
                    }
                });

                ui.add_space(8.0);
                section_heading(ui, "AutoFit Max Screen Coverage");
                let mut pct = config.window.max_screen_pct;
                if ui.add(Slider::new(&mut pct, 50..=96).suffix("%")).changed() {
                    config.window.max_screen_pct = pct;
                }

                ui.add_space(10.0);
                section_heading(ui, "Window Instance Policy");
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for (mode, label) in [
                        (WindowInstanceMode::MultiWindow, "Multi-Window (Parallel)"),
                        (
                            WindowInstanceMode::SingleWindowReuse,
                            "Reuse Single Window (IPC)",
                        ),
                    ] {
                        if button(
                            ui,
                            label,
                            None,
                            ButtonVariant::Toggle {
                                active: config.window.instance_mode == mode,
                            },
                            true,
                        )
                        .clicked()
                        {
                            config.window.instance_mode = mode;
                        }
                    }
                });
            }
            _ => {
                section_heading(ui, "Adaptive Storage I/O Policy");
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for mode in [
                        IoModeSetting::Auto,
                        IoModeSetting::Fast,
                        IoModeSetting::Conservative,
                        IoModeSetting::Manual,
                    ] {
                        if button(
                            ui,
                            mode.as_str(),
                            None,
                            ButtonVariant::Toggle {
                                active: config.io.mode == mode,
                            },
                            true,
                        )
                        .clicked()
                        {
                            config.io.mode = mode;
                        }
                    }
                });
                ui.add_space(6.0);
                ui.checkbox(
                    &mut config.io.prefetch_enabled,
                    "Prefetch next neighbor image in Fast mode",
                );

                ui.add_space(10.0);
                section_heading(ui, "Filmstrip & GPU Tiled Pool");
                ui.checkbox(
                    &mut config.filmstrip.default_visible,
                    "Show thumbnail filmstrip on startup",
                );
                ui.add_space(4.0);
                ui.add(
                    Slider::new(&mut prefs.tile_height_pt, 64..=180)
                        .step_by(4.0)
                        .text("Filmstrip Height (pt)"),
                );
                let mut tile_mib = config.cache.gpu_tile_budget_mib;
                if ui
                    .add(
                        Slider::new(&mut tile_mib, 32..=256)
                            .step_by(16.0)
                            .suffix(" MiB")
                            .text("GPU Tile Budget"),
                    )
                    .changed()
                {
                    config.cache.gpu_tile_budget_mib = tile_mib;
                }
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
        || prefs.tile_height_pt != before_prefs.tile_height_pt;
    let io_mode_changed = config.io.mode != before_cfg.io.mode;
    let config_changed = appearance_changed || *config != before_cfg;

    SettingsRenderOutcome {
        config_changed,
        io_mode_changed,
    }
}
