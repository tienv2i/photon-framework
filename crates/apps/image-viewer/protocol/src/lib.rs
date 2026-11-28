//! Typed domain protocol (commands, queries, events, per-app config, and lightweight state DTOs)
//! for `photon-image-viewer` (`0.1-dev`).
//!
//! Zero runtime, image decoder, or GUI dependencies.

pub mod config;

use std::path::Path;

use fw_protocol::{ProtocolCommand, ProtocolError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use config::{
    AppearanceConfig, CacheConfig, ConfigFontChoice, ConfigThemeMode, DecodeConfig,
    FilmstripConfig, FilmstripDiagnostics, IoDiagnostics, IoModeSetting, IoPolicyConfig,
    StartupWindowFitMode, VIEWER_CONFIG_VERSION, ViewerConfig, ViewerUiState, ViewportDiagnostics,
    WindowConfig, WindowInstanceMode,
};

pub const VIEWER_APP_SLUG: &str = "photon-image-viewer";
pub const VIEWER_APP_ID_BASE: &str = "io.github.tienv2i.Photon.ImageViewer";
pub const VIEWER_DISPLAY_NAME: &str = "Photon Image Viewer";
pub const VIEWER_ENV_PREFIX: &str = "PHOTON_VIEWER";

fn default_orientation_1() -> u8 {
    1
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LoadStatus {
    #[default]
    Idle,
    Loading,
    Ready,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ImageSummary {
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub file_bytes: u64,
    #[serde(default = "default_orientation_1")]
    pub orientation: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ViewerState {
    pub revision: u64,
    pub content_generation: u64,
    #[serde(default)]
    pub collection_epoch: u64,
    pub playlist: Vec<String>,
    #[serde(default)]
    pub item_ids: Vec<u64>,
    pub current_index: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_item_id: Option<u64>,
    pub current_path: Option<String>,
    pub load_status: LoadStatus,
    #[serde(default)]
    pub scan_in_progress: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_info: Option<ImageSummary>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<ProtocolError>,
    pub fit_to_window: bool,
    pub zoom: f32,
    pub pan_x: f32,
    pub pan_y: f32,
}

impl Default for ViewerState {
    fn default() -> Self {
        Self {
            revision: 0,
            content_generation: 0,
            collection_epoch: 0,
            playlist: Vec::new(),
            item_ids: Vec::new(),
            current_index: None,
            active_item_id: None,
            current_path: None,
            load_status: LoadStatus::Idle,
            scan_in_progress: false,
            image_info: None,
            last_error: None,
            fit_to_window: true,
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
        }
    }
}

/// Canonical, transport/environment-independent projection of `ViewerState` used to
/// verify identical domain outcomes across GUI, Headless, and Sandbox Replay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NormalizedViewerState {
    pub playlist_names: Vec<String>,
    pub current_index: Option<usize>,
    pub current_name: Option<String>,
    pub load_status: LoadStatus,
    pub image_info: Option<ImageSummary>,
    pub last_error_code: Option<String>,
    pub fit_to_window: bool,
    pub zoom_milli: i64,
    pub pan_x_milli: i64,
    pub pan_y_milli: i64,
}

impl ViewerState {
    pub fn normalized(&self) -> NormalizedViewerState {
        let base_name = |p: &str| -> String {
            Path::new(p)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(p)
                .to_owned()
        };
        NormalizedViewerState {
            playlist_names: self.playlist.iter().map(|p| base_name(p)).collect(),
            current_index: self.current_index,
            current_name: self.current_path.as_deref().map(base_name),
            load_status: self.load_status,
            image_info: self.image_info.clone(),
            last_error_code: self.last_error.as_ref().map(|e| e.code.clone()),
            fit_to_window: self.fit_to_window,
            zoom_milli: (f64::from(self.zoom) * 1000.0).round() as i64,
            pan_x_milli: (f64::from(self.pan_x) * 1000.0).round() as i64,
            pan_y_milli: (f64::from(self.pan_y) * 1000.0).round() as i64,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ViewerCommand {
    OpenFiles { paths: Vec<String> },
    Open { path: String },
    SelectIndex { index: usize },
    Next,
    Previous,
    SetZoom { zoom: f32 },
    ZoomBy { factor: f32 },
    PanBy { dx: f32, dy: f32 },
    ResetView,
    SetIoMode { mode: IoModeSetting },
}

impl ProtocolCommand for ViewerCommand {
    fn command_name(&self) -> &str {
        match self {
            Self::OpenFiles { .. } => "open_files",
            Self::Open { .. } => "open",
            Self::SelectIndex { .. } => "select_index",
            Self::Next => "next",
            Self::Previous => "previous",
            Self::SetZoom { .. } => "set_zoom",
            Self::ZoomBy { .. } => "zoom_by",
            Self::PanBy { .. } => "pan_by",
            Self::ResetView => "reset_view",
            Self::SetIoMode { .. } => "set_io_mode",
        }
    }

    fn journal_paths(&self) -> Vec<&str> {
        match self {
            Self::OpenFiles { paths } => paths.iter().map(String::as_str).collect(),
            Self::Open { path } => vec![path.as_str()],
            _ => Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ViewerQuery {
    State,
    NormalizedState,
    Schema,
    IoDiagnostics,
    FilmstripStatus,
    ViewportDiagnostics,
    Config,
    SupportedFormats,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum ViewerEvent {
    StateChanged {
        revision: u64,
        current_index: Option<usize>,
    },
    ContentReady {
        revision: u64,
        content_generation: u64,
        path: String,
        width: u32,
        height: u32,
    },
    ContentFailed {
        revision: u64,
        content_generation: u64,
        path: String,
        error: ProtocolError,
    },
    DirectoryScanUpdated {
        revision: u64,
        collection_epoch: u64,
        total_items: usize,
        scan_in_progress: bool,
    },
}

pub fn protocol_schemas() -> serde_json::Value {
    serde_json::json!({
        "command": schemars::schema_for!(ViewerCommand),
        "query": schemars::schema_for!(ViewerQuery),
        "event": schemars::schema_for!(ViewerEvent),
        "state": schemars::schema_for!(ViewerState),
        "config": schemars::schema_for!(ViewerConfig),
        "io_diagnostics": schemars::schema_for!(IoDiagnostics),
        "filmstrip_diagnostics": schemars::schema_for!(FilmstripDiagnostics),
        "viewport_diagnostics": schemars::schema_for!(ViewportDiagnostics),
    })
}
