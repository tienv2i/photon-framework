//! Persisted local presentation preferences (`ui_state.json`) for `viewer-gui`.

use std::path::Path;

use comp_egui_kit::{
    FONT_SCALE_PCT_MAX, FONT_SCALE_PCT_MIN, FontChoice, ThemeMode, UI_SCALE_PCT_MAX,
    UI_SCALE_PCT_MIN,
};
use fw_storage::{load_json_or_recover, write_json_atomically};
use serde::{Deserialize, Serialize};

fn default_pct_100() -> u16 {
    100
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewerUiPrefs {
    #[serde(default)]
    pub theme_mode: ThemeMode,
    #[serde(default = "default_pct_100")]
    pub ui_scale_pct: u16,
    #[serde(default = "default_pct_100")]
    pub font_scale_pct: u16,
    #[serde(default)]
    pub font_choice: FontChoice,
    #[serde(default)]
    pub show_inspector: bool,
    #[serde(skip)]
    pub show_appearance_popover: bool,
}

impl Default for ViewerUiPrefs {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Dark,
            ui_scale_pct: 100,
            font_scale_pct: 100,
            font_choice: FontChoice::SystemUi,
            show_inspector: false,
            show_appearance_popover: false,
        }
    }
}

impl ViewerUiPrefs {
    pub fn sanitized(mut self) -> Self {
        self.ui_scale_pct = self.ui_scale_pct.clamp(UI_SCALE_PCT_MIN, UI_SCALE_PCT_MAX);
        self.font_scale_pct = self
            .font_scale_pct
            .clamp(FONT_SCALE_PCT_MIN, FONT_SCALE_PCT_MAX);
        self
    }

    pub fn load(path: &Path) -> Self {
        let (prefs, _) = load_json_or_recover(
            path,
            "viewer_ui_state",
            |loaded: Self| {
                let clean = loaded.clone().sanitized();
                let changed = clean != loaded;
                (clean, changed)
            },
            Self::default,
        );
        prefs
    }

    pub fn save(&self, path: &Path) {
        let _ = write_json_atomically(&self.clone().sanitized(), path);
    }
}
