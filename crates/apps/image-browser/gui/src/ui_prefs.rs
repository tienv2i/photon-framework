//! Session UI preferences & persisted `ui_state.json` adapter for `photon-image-browser`.
//!
//! When `config.browser.remember_ui_state` is `true`, layout geometry, sidebar dock visibility/order,
//! Explorer root mode, and last view/sort toggles are persisted atomically to `ui_state.json`
//! independently of `config.json`. When `false`, every startup begins cleanly with default layout.

use std::path::Path;

use browser_protocol::{
    BrowserConfig, BrowserSortField, BrowserSortOrder, BrowserState, BrowserThumbSize,
    BrowserViewMode, ConfigAntiAliasingMode, ConfigFontChoice, ConfigThemeMode,
};
use comp_egui_kit::{
    AntiAliasingMode, FONT_SCALE_PCT_MAX, FONT_SCALE_PCT_MIN, FontChoice, SidebarDockState,
    ThemeMode, UI_SCALE_PCT_MAX, UI_SCALE_PCT_MIN,
};
use fw_storage::{load_json_or_recover, write_json_atomically};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct BrowserUiPrefs {
    pub theme_mode: ThemeMode,
    pub ui_scale_pct: u16,
    pub font_scale_pct: u16,
    pub font_choice: FontChoice,
    pub custom_font_path: String,
    pub use_svg_icons: bool,
    pub hardware_acceleration: bool,
    pub anti_aliasing: AntiAliasingMode,
    pub show_quick_access: bool,
    pub show_explorer: bool,
    pub show_preview: bool,
    pub show_info: bool,
    pub explorer_show_root: bool,
    pub left_dock: SidebarDockState,
    pub right_dock: SidebarDockState,
    pub show_settings_dialog: bool,
    pub settings_tab: usize,
}

impl Default for BrowserUiPrefs {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Dark,
            ui_scale_pct: 100,
            font_scale_pct: 100,
            font_choice: FontChoice::BuiltinNoto,
            custom_font_path: String::new(),
            use_svg_icons: false,
            hardware_acceleration: true,
            anti_aliasing: AntiAliasingMode::Smooth,
            show_quick_access: true,
            show_explorer: true,
            show_preview: true,
            show_info: true,
            explorer_show_root: false,
            left_dock: SidebarDockState::new(&["quick_access", "explorer"]),
            right_dock: SidebarDockState::new(&["preview", "info"]),
            show_settings_dialog: false,
            settings_tab: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BrowserPersistedUiState {
    pub window_width: u16,
    pub window_height: u16,
    pub left_sidebar_width: u16,
    pub right_sidebar_width: u16,
    pub show_quick_access: bool,
    pub show_explorer: bool,
    pub show_preview: bool,
    pub show_info: bool,
    pub explorer_show_root: bool,
    pub left_dock: SidebarDockState,
    pub right_dock: SidebarDockState,
    pub view_mode: BrowserViewMode,
    pub thumb_size: BrowserThumbSize,
    pub sort_field: BrowserSortField,
    pub sort_order: BrowserSortOrder,
}

impl Default for BrowserPersistedUiState {
    fn default() -> Self {
        Self {
            window_width: 1280,
            window_height: 840,
            left_sidebar_width: 268,
            right_sidebar_width: 280,
            show_quick_access: true,
            show_explorer: true,
            show_preview: true,
            show_info: true,
            explorer_show_root: false,
            left_dock: SidebarDockState::new(&["quick_access", "explorer"]),
            right_dock: SidebarDockState::new(&["preview", "info"]),
            view_mode: BrowserViewMode::Grid,
            thumb_size: BrowserThumbSize::M,
            sort_field: BrowserSortField::Name,
            sort_order: BrowserSortOrder::Asc,
        }
    }
}

pub fn load_browser_ui_state(path: &Path) -> Option<BrowserPersistedUiState> {
    if !path.is_file() {
        return None;
    }
    let (loaded, _) = load_json_or_recover(
        path,
        "browser_ui_state",
        |s: BrowserPersistedUiState| (s, false),
        BrowserPersistedUiState::default,
    );
    Some(loaded)
}

pub fn save_browser_ui_state(state: &BrowserPersistedUiState, path: &Path) -> std::io::Result<()> {
    write_json_atomically(state, path)
}

impl BrowserUiPrefs {
    pub fn reset_layout(&mut self) {
        self.show_quick_access = true;
        self.show_explorer = true;
        self.show_preview = true;
        self.show_info = true;
        self.explorer_show_root = false;
        self.left_dock = SidebarDockState::new(&["quick_access", "explorer"]);
        self.right_dock = SidebarDockState::new(&["preview", "info"]);
    }

    pub fn from_config(cfg: &BrowserConfig) -> Self {
        Self {
            theme_mode: match cfg.appearance.theme {
                ConfigThemeMode::Dark => ThemeMode::Dark,
                ConfigThemeMode::Light => ThemeMode::Light,
                ConfigThemeMode::System => ThemeMode::System,
            },
            ui_scale_pct: cfg
                .appearance
                .ui_scale_pct
                .clamp(UI_SCALE_PCT_MIN, UI_SCALE_PCT_MAX),
            font_scale_pct: cfg
                .appearance
                .font_scale_pct
                .clamp(FONT_SCALE_PCT_MIN, FONT_SCALE_PCT_MAX),
            font_choice: match cfg.appearance.font_choice {
                ConfigFontChoice::BuiltinNotoSans => FontChoice::BuiltinNoto,
                ConfigFontChoice::SystemDefault => FontChoice::SystemUi,
                ConfigFontChoice::CustomFile => FontChoice::BuiltinNoto,
            },
            custom_font_path: cfg.appearance.custom_font_path.clone().unwrap_or_default(),
            use_svg_icons: cfg.appearance.use_svg_icons,
            hardware_acceleration: cfg.appearance.hardware_acceleration,
            anti_aliasing: match cfg.appearance.anti_aliasing {
                ConfigAntiAliasingMode::Off => AntiAliasingMode::Off,
                ConfigAntiAliasingMode::Smooth => AntiAliasingMode::Smooth,
                ConfigAntiAliasingMode::HighQuality => AntiAliasingMode::HighQuality,
            },
            ..Self::default()
        }
    }

    pub fn apply_ui_state(&mut self, saved: &BrowserPersistedUiState) {
        self.show_quick_access = saved.show_quick_access;
        self.show_explorer = saved.show_explorer;
        self.show_preview = saved.show_preview;
        self.show_info = saved.show_info;
        self.explorer_show_root = saved.explorer_show_root;
        self.left_dock = saved.left_dock.clone();
        self.right_dock = saved.right_dock.clone();
    }

    pub fn to_persisted_ui_state(
        &self,
        state: &BrowserState,
        cfg: &BrowserConfig,
        window_width: u16,
        window_height: u16,
    ) -> BrowserPersistedUiState {
        BrowserPersistedUiState {
            window_width: window_width.clamp(720, 4096),
            window_height: window_height.clamp(480, 4096),
            left_sidebar_width: cfg.browser.left_sidebar_width.clamp(170, 520),
            right_sidebar_width: cfg.browser.right_sidebar_width.clamp(210, 560),
            show_quick_access: self.show_quick_access,
            show_explorer: self.show_explorer,
            show_preview: self.show_preview,
            show_info: self.show_info,
            explorer_show_root: self.explorer_show_root,
            left_dock: self.left_dock.clone(),
            right_dock: self.right_dock.clone(),
            view_mode: state.view_mode,
            thumb_size: state.thumb_size,
            sort_field: state.sort_field,
            sort_order: state.sort_order,
        }
    }

    pub fn sync_to_config(&self, cfg: &mut BrowserConfig) {
        cfg.appearance.theme = match self.theme_mode {
            ThemeMode::Dark => ConfigThemeMode::Dark,
            ThemeMode::Light => ConfigThemeMode::Light,
            ThemeMode::System => ConfigThemeMode::System,
        };
        cfg.appearance.ui_scale_pct = self.ui_scale_pct.clamp(UI_SCALE_PCT_MIN, UI_SCALE_PCT_MAX);
        cfg.appearance.font_scale_pct = self
            .font_scale_pct
            .clamp(FONT_SCALE_PCT_MIN, FONT_SCALE_PCT_MAX);
        cfg.appearance.font_choice = match self.font_choice {
            FontChoice::BuiltinNoto => ConfigFontChoice::BuiltinNotoSans,
            _ if !self.custom_font_path.trim().is_empty() => ConfigFontChoice::CustomFile,
            _ => ConfigFontChoice::SystemDefault,
        };
        cfg.appearance.custom_font_path = if self.custom_font_path.trim().is_empty() {
            None
        } else {
            Some(self.custom_font_path.trim().to_owned())
        };
        cfg.appearance.use_svg_icons = self.use_svg_icons;
        cfg.appearance.hardware_acceleration = self.hardware_acceleration;
        cfg.appearance.anti_aliasing = match self.anti_aliasing {
            AntiAliasingMode::Off => ConfigAntiAliasingMode::Off,
            AntiAliasingMode::Smooth => ConfigAntiAliasingMode::Smooth,
            AntiAliasingMode::HighQuality => ConfigAntiAliasingMode::HighQuality,
        };
    }
}
