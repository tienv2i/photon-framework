//! App-local compact modal Settings dialog for `photon-image-browser` built directly on
//! [`comp_egui_kit::settings_dialog`], [`comp_egui_kit::labeled_scrubber`], and aligned
//! `ComboBox` dropdown selections.

use browser_protocol::{
    BrowserConfig, BrowserSortField, BrowserSortOrder, BrowserThumbSize, BrowserViewMode,
    IoModeSetting, StartupFolderMode,
};
use comp_egui_kit::{
    AntiAliasingMode, DesignTokens, FONT_SCALE_PCT_MAX, FONT_SCALE_PCT_MIN, FontChoice,
    ScrubberSpec, ThemeMode, UI_SCALE_PCT_MAX, UI_SCALE_PCT_MIN, active_palette, labeled_scrubber,
    section_heading, setting_row, settings_dialog, sized_button,
};
use comp_egui_viewport::{SemanticCollector, ViewportSemanticNode};
use egui::{ComboBox, Context, TextEdit};

use crate::ui_prefs::BrowserUiPrefs;

const SETTINGS_TABS: [(&str, &str); 3] = [
    ("appearance", "Appearance"),
    ("browser", "Browser & Navigation"),
    ("cache", "Thumbnail Cache & I/O"),
];

pub struct BrowserSettingsOutcome {
    pub config_changed: bool,
    pub io_mode_changed: bool,
    pub browse_custom_folder_requested: bool,
}

fn view_mode_label(m: BrowserViewMode) -> &'static str {
    match m {
        BrowserViewMode::Grid => "Grid",
        BrowserViewMode::List => "List",
        BrowserViewMode::Details => "Details",
    }
}

fn thumb_size_label(s: BrowserThumbSize) -> &'static str {
    match s {
        BrowserThumbSize::Xs => "XS",
        BrowserThumbSize::S => "S",
        BrowserThumbSize::M => "M",
        BrowserThumbSize::L => "L",
        BrowserThumbSize::Xl => "XL",
    }
}

fn sort_field_label(f: BrowserSortField) -> &'static str {
    match f {
        BrowserSortField::Name => "Name",
        BrowserSortField::Modified => "Modified",
        BrowserSortField::Size => "Size",
        BrowserSortField::Kind => "Type",
    }
}

fn sort_order_label(o: BrowserSortOrder) -> &'static str {
    match o {
        BrowserSortOrder::Asc => "Ascending",
        BrowserSortOrder::Desc => "Descending",
    }
}

fn io_mode_label(m: IoModeSetting) -> &'static str {
    match m {
        IoModeSetting::Auto => "Auto",
        IoModeSetting::Fast => "Fast (SSD)",
        IoModeSetting::Conservative => "Conservative (HDD/FUSE)",
        IoModeSetting::Manual => "Manual",
    }
}

pub fn render_browser_settings_dialog(
    ctx: &Context,
    prefs: &mut BrowserUiPrefs,
    config: &mut BrowserConfig,
    semantics: &mut SemanticCollector,
) -> BrowserSettingsOutcome {
    if !prefs.show_settings_dialog {
        return BrowserSettingsOutcome {
            config_changed: false,
            io_mode_changed: false,
            browse_custom_folder_requested: false,
        };
    }

    let before_prefs = prefs.clone();
    let before_cfg = config.clone();
    let mut open = prefs.show_settings_dialog;
    let mut tab_idx = prefs.settings_tab;
    let mut browse_custom_folder_requested = false;
    let pal = active_palette(ctx);

    let dlg_resp = settings_dialog(
        ctx,
        "Browser Settings",
        415.0,
        &SETTINGS_TABS,
        &mut tab_idx,
        &mut open,
        Some("Reset Defaults"),
        "Close",
        |ui, tab| match tab {
            0 => {
                section_heading(ui, "Appearance");
                ui.add_space(4.0);
                setting_row(ui, "Theme", |ui, ctrl_w| {
                    ComboBox::from_id_salt("browser_theme_mode")
                        .selected_text(prefs.theme_mode.label())
                        .width(ctrl_w)
                        .show_ui(ui, |ui| {
                            for mode in ThemeMode::ALL {
                                ui.selectable_value(&mut prefs.theme_mode, mode, mode.label());
                            }
                        });
                });
                setting_row(ui, "Display Font", |ui, ctrl_w| {
                    ComboBox::from_id_salt("browser_font_choice")
                        .selected_text(prefs.font_choice.label())
                        .width(ctrl_w)
                        .show_ui(ui, |ui| {
                            for choice in FontChoice::ALL {
                                ui.selectable_value(&mut prefs.font_choice, choice, choice.label());
                            }
                        });
                });
                setting_row(ui, "Anti-Aliasing", |ui, ctrl_w| {
                    ComboBox::from_id_salt("browser_aa_mode")
                        .selected_text(prefs.anti_aliasing.label())
                        .width(ctrl_w)
                        .show_ui(ui, |ui| {
                            for aa in AntiAliasingMode::ALL {
                                ui.selectable_value(&mut prefs.anti_aliasing, aa, aa.label());
                            }
                        });
                });

                ui.add_space(6.0);
                let mut ui_scale = f32::from(prefs.ui_scale_pct);
                labeled_scrubber(
                    ui,
                    &mut ui_scale,
                    &ScrubberSpec {
                        id_salt: "browser_ui_scale",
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
                        id_salt: "browser_font_scale",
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
                ui.checkbox(&mut prefs.use_svg_icons, "Use SVG Icons (Lucide vectors)");
                ui.checkbox(
                    &mut prefs.hardware_acceleration,
                    "Hardware Acceleration (GPU / Glow)",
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
                section_heading(ui, "Default View & Sorting");
                ui.add_space(4.0);
                setting_row(ui, "Default View Mode", |ui, ctrl_w| {
                    ComboBox::from_id_salt("browser_def_view")
                        .selected_text(view_mode_label(config.browser.default_view_mode))
                        .width(ctrl_w)
                        .show_ui(ui, |ui| {
                            for m in [
                                BrowserViewMode::Grid,
                                BrowserViewMode::List,
                                BrowserViewMode::Details,
                            ] {
                                ui.selectable_value(
                                    &mut config.browser.default_view_mode,
                                    m,
                                    view_mode_label(m),
                                );
                            }
                        });
                });
                setting_row(ui, "Thumbnail Size", |ui, ctrl_w| {
                    ComboBox::from_id_salt("browser_def_thumb_sz")
                        .selected_text(thumb_size_label(config.browser.default_thumb_size))
                        .width(ctrl_w)
                        .show_ui(ui, |ui| {
                            for sz in [
                                BrowserThumbSize::Xs,
                                BrowserThumbSize::S,
                                BrowserThumbSize::M,
                                BrowserThumbSize::L,
                                BrowserThumbSize::Xl,
                            ] {
                                ui.selectable_value(
                                    &mut config.browser.default_thumb_size,
                                    sz,
                                    thumb_size_label(sz),
                                );
                            }
                        });
                });
                setting_row(ui, "Default Sort Field", |ui, ctrl_w| {
                    ComboBox::from_id_salt("browser_def_sort_field")
                        .selected_text(sort_field_label(config.browser.default_sort_field))
                        .width(ctrl_w)
                        .show_ui(ui, |ui| {
                            for f in [
                                BrowserSortField::Name,
                                BrowserSortField::Modified,
                                BrowserSortField::Size,
                                BrowserSortField::Kind,
                            ] {
                                ui.selectable_value(
                                    &mut config.browser.default_sort_field,
                                    f,
                                    sort_field_label(f),
                                );
                            }
                        });
                });
                setting_row(ui, "Default Sort Order", |ui, ctrl_w| {
                    ComboBox::from_id_salt("browser_def_sort_order")
                        .selected_text(sort_order_label(config.browser.default_sort_order))
                        .width(ctrl_w)
                        .show_ui(ui, |ui| {
                            for o in [BrowserSortOrder::Asc, BrowserSortOrder::Desc] {
                                ui.selectable_value(
                                    &mut config.browser.default_sort_order,
                                    o,
                                    sort_order_label(o),
                                );
                            }
                        });
                });
                setting_row(ui, "Startup Folder", |ui, ctrl_w| {
                    ComboBox::from_id_salt("browser_startup_folder_mode")
                        .selected_text(config.browser.startup_folder_mode.label())
                        .width(ctrl_w)
                        .show_ui(ui, |ui| {
                            for m in StartupFolderMode::ALL {
                                ui.selectable_value(
                                    &mut config.browser.startup_folder_mode,
                                    m,
                                    m.label(),
                                );
                            }
                        });
                });
                if config.browser.startup_folder_mode == StartupFolderMode::CustomFolder {
                    setting_row(ui, "Custom Folder", |ui, ctrl_w| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let btn_w = 68.0_f32;
                            let edit_w = (ctrl_w - btn_w - 6.0).max(80.0);
                            let mut path_buf = config
                                .browser
                                .custom_startup_folder
                                .clone()
                                .unwrap_or_default();
                            let resp = ui.add(
                                TextEdit::singleline(&mut path_buf)
                                    .hint_text("/path/to/folder")
                                    .desired_width(edit_w),
                            );
                            if resp.changed() {
                                let trimmed = path_buf.trim().to_owned();
                                config.browser.custom_startup_folder = if trimmed.is_empty() {
                                    None
                                } else {
                                    Some(trimmed)
                                };
                            }
                            if sized_button(
                                ui,
                                "Browse…",
                                None,
                                comp_egui_kit::ButtonVariant::Secondary,
                                true,
                                DesignTokens::CONTROL_HEIGHT,
                                8.0,
                            )
                            .clicked()
                            {
                                browse_custom_folder_requested = true;
                            }
                        });
                    });
                }
                ui.add_space(4.0);
                ui.checkbox(
                    &mut config.browser.remember_ui_state,
                    "Save & restore UI state (panels, tree & view)",
                );
                ui.add_space(2.0);
                ui.checkbox(&mut config.browser.show_hidden, "Show hidden files");
            }
            _ => {
                section_heading(ui, "Thumbnail Cache & I/O");
                ui.add_space(4.0);
                setting_row(ui, "I/O Profile", |ui, ctrl_w| {
                    ComboBox::from_id_salt("browser_io_mode")
                        .selected_text(io_mode_label(config.cache.io_mode))
                        .width(ctrl_w)
                        .show_ui(ui, |ui| {
                            for m in [
                                IoModeSetting::Auto,
                                IoModeSetting::Fast,
                                IoModeSetting::Conservative,
                                IoModeSetting::Manual,
                            ] {
                                ui.selectable_value(&mut config.cache.io_mode, m, io_mode_label(m));
                            }
                        });
                });

                ui.add_space(4.0);
                let mut ram_mib = config.cache.thumb_ram_budget_mib as f32;
                labeled_scrubber(
                    ui,
                    &mut ram_mib,
                    &ScrubberSpec {
                        id_salt: "browser_ram_mib",
                        label: "Thumbnail RAM LRU",
                        min: 16.0,
                        max: 512.0,
                        default_value: 96.0,
                        step: 16.0,
                        decimals: 0,
                        suffix: " MiB",
                    },
                );
                config.cache.thumb_ram_budget_mib = ram_mib.round().clamp(16.0, 512.0) as u32;

                ui.add_space(4.0);
                let mut gpu_mib = config.cache.thumb_gpu_budget_mib as f32;
                labeled_scrubber(
                    ui,
                    &mut gpu_mib,
                    &ScrubberSpec {
                        id_salt: "browser_gpu_mib",
                        label: "Thumbnail GPU LRU",
                        min: 16.0,
                        max: 256.0,
                        default_value: 64.0,
                        step: 8.0,
                        decimals: 0,
                        suffix: " MiB",
                    },
                );
                config.cache.thumb_gpu_budget_mib = gpu_mib.round().clamp(16.0, 256.0) as u32;

                ui.add_space(4.0);
                let mut disk_mib = config.cache.thumb_disk_budget_mib as f32;
                labeled_scrubber(
                    ui,
                    &mut disk_mib,
                    &ScrubberSpec {
                        id_salt: "browser_disk_mib",
                        label: "Disk Cache Budget",
                        min: 64.0,
                        max: 2048.0,
                        default_value: 512.0,
                        step: 64.0,
                        decimals: 0,
                        suffix: " MiB",
                    },
                );
                config.cache.thumb_disk_budget_mib = disk_mib.round().clamp(64.0, 2048.0) as u32;

                ui.add_space(4.0);
                let mut threads = f32::from(config.cache.worker_threads);
                labeled_scrubber(
                    ui,
                    &mut threads,
                    &ScrubberSpec {
                        id_salt: "browser_threads",
                        label: "Decode Workers",
                        min: 1.0,
                        max: 8.0,
                        default_value: 2.0,
                        step: 1.0,
                        decimals: 0,
                        suffix: "",
                    },
                );
                config.cache.worker_threads = threads.round().clamp(1.0, 8.0) as u8;
            }
        },
    );

    if dlg_resp.reset_clicked {
        *prefs = BrowserUiPrefs {
            show_settings_dialog: true,
            settings_tab: tab_idx,
            ..Default::default()
        };
        let favs = config.browser.favorites.clone();
        let last = config.browser.last_folder.clone();
        *config = BrowserConfig::default();
        config.browser.favorites = favs;
        config.browser.last_folder = last;
    }

    prefs.settings_tab = tab_idx;
    prefs.show_settings_dialog = dlg_resp.is_open;
    prefs.sync_to_config(config);

    if prefs.show_settings_dialog {
        let mut s_rect = ctx.content_rect();
        let win_id = egui::Id::unique(("photon_custom_modal_win", "Browser Settings"));
        if let Some(layer_r) = ctx.memory(|m| m.area_rect(win_id)) {
            s_rect = layer_r;
        }
        semantics.push(ViewportSemanticNode {
            id: "settings-dialog".to_owned(),
            role: "dialog".to_owned(),
            label: "Browser Settings".to_owned(),
            rect: Some(s_rect),
            enabled: true,
            selected: false,
            visible: true,
            value: Some(SETTINGS_TABS[prefs.settings_tab.min(2)].0.to_owned()),
        });
    }

    config.browser.remember_last_folder =
        config.browser.startup_folder_mode == StartupFolderMode::LastFolder;
    *config = config.clone().sanitized();

    let io_mode_changed = before_cfg.cache.io_mode != config.cache.io_mode;
    let config_changed = before_cfg != *config
        || before_prefs.theme_mode != prefs.theme_mode
        || before_prefs.ui_scale_pct != prefs.ui_scale_pct
        || before_prefs.font_scale_pct != prefs.font_scale_pct
        || before_prefs.font_choice != prefs.font_choice
        || before_prefs.use_svg_icons != prefs.use_svg_icons
        || before_prefs.hardware_acceleration != prefs.hardware_acceleration
        || before_prefs.anti_aliasing != prefs.anti_aliasing;

    BrowserSettingsOutcome {
        config_changed,
        io_mode_changed,
        browse_custom_folder_requested,
    }
}
