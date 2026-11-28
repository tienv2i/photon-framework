//! Independent per-application configuration (`config.json`), ephemeral window state
//! (`ui_state.json`), and I/O + Filmstrip diagnostic DTOs for `photon-image-viewer`.
//!
//! Pure data definitions (`L3 protocol`) — zero GUI, image decoder, or runtime dependencies.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const VIEWER_CONFIG_VERSION: u32 = 1;

fn default_config_version() -> u32 {
    VIEWER_CONFIG_VERSION
}
fn default_max_file_bytes() -> u64 {
    64 * 1024 * 1024
}
fn default_max_dimension() -> u32 {
    16_384
}
fn default_max_pixels() -> u64 {
    64_000_000
}
fn default_true() -> bool {
    true
}
fn default_manual_bg() -> u8 {
    2
}
fn default_cache_mib() -> u16 {
    32
}
fn default_tile_height_pt() -> u16 {
    96
}
fn default_scale_pct() -> u16 {
    100
}
fn default_window_w() -> u32 {
    960
}
fn default_window_h() -> u32 {
    640
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IoModeSetting {
    #[default]
    Auto,
    Fast,
    Conservative,
    Manual,
}

impl IoModeSetting {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Fast => "fast",
            Self::Conservative => "conservative",
            Self::Manual => "manual",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConfigThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConfigFontChoice {
    #[default]
    SystemUi,
    BuiltinSans,
    Cantarell,
    NotoSans,
    SegoeUi,
    DejaVuSans,
    Monospace,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DecodeConfig {
    #[serde(default = "default_max_file_bytes")]
    pub max_file_bytes: u64,
    #[serde(default = "default_max_dimension")]
    pub max_dimension: u32,
    #[serde(default = "default_max_pixels")]
    pub max_pixels: u64,
    #[serde(default = "default_true")]
    pub auto_orient_exif: bool,
}

impl Default for DecodeConfig {
    fn default() -> Self {
        Self {
            max_file_bytes: default_max_file_bytes(),
            max_dimension: default_max_dimension(),
            max_pixels: default_max_pixels(),
            auto_orient_exif: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct IoPolicyConfig {
    #[serde(default)]
    pub mode: IoModeSetting,
    #[serde(default = "default_true")]
    pub prefetch_enabled: bool,
    #[serde(default = "default_manual_bg")]
    pub manual_bg_concurrency: u8,
}

impl Default for IoPolicyConfig {
    fn default() -> Self {
        Self {
            mode: IoModeSetting::Auto,
            prefetch_enabled: true,
            manual_bg_concurrency: 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CacheConfig {
    #[serde(default = "default_cache_mib")]
    pub thumbnail_ram_mib: u16,
    #[serde(default = "default_cache_mib")]
    pub thumbnail_gpu_mib: u16,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            thumbnail_ram_mib: 32,
            thumbnail_gpu_mib: 32,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FilmstripConfig {
    /// Defaults to `false` (OFF) so new profiles incur zero thumbnail work until toggled ON.
    #[serde(default)]
    pub default_visible: bool,
    #[serde(default = "default_tile_height_pt")]
    pub tile_height_pt: u16,
}

impl Default for FilmstripConfig {
    fn default() -> Self {
        Self {
            default_visible: false,
            tile_height_pt: 96,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AppearanceConfig {
    #[serde(default)]
    pub theme_mode: ConfigThemeMode,
    #[serde(default = "default_scale_pct")]
    pub ui_scale_pct: u16,
    #[serde(default = "default_scale_pct")]
    pub font_scale_pct: u16,
    #[serde(default)]
    pub font_choice: ConfigFontChoice,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            theme_mode: ConfigThemeMode::Dark,
            ui_scale_pct: 100,
            font_scale_pct: 100,
            font_choice: ConfigFontChoice::SystemUi,
        }
    }
}

/// Durable user & policy configuration specific to `photon-image-viewer` (`config.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ViewerConfig {
    #[serde(default = "default_config_version")]
    pub version: u32,
    #[serde(default)]
    pub decode: DecodeConfig,
    #[serde(default)]
    pub io: IoPolicyConfig,
    #[serde(default)]
    pub cache: CacheConfig,
    #[serde(default)]
    pub filmstrip: FilmstripConfig,
    #[serde(default)]
    pub appearance: AppearanceConfig,
}

impl Default for ViewerConfig {
    fn default() -> Self {
        Self {
            version: VIEWER_CONFIG_VERSION,
            decode: DecodeConfig::default(),
            io: IoPolicyConfig::default(),
            cache: CacheConfig::default(),
            filmstrip: FilmstripConfig::default(),
            appearance: AppearanceConfig::default(),
        }
    }
}

impl ViewerConfig {
    pub fn sanitized(mut self) -> Self {
        self.version = VIEWER_CONFIG_VERSION;
        self.decode.max_file_bytes = self
            .decode
            .max_file_bytes
            .clamp(64 * 1024, 1024 * 1024 * 1024);
        self.decode.max_dimension = self.decode.max_dimension.clamp(16, 65_536);
        self.decode.max_pixels = self.decode.max_pixels.clamp(256, 536_870_912);
        self.io.manual_bg_concurrency = self.io.manual_bg_concurrency.clamp(1, 4);
        self.cache.thumbnail_ram_mib = self.cache.thumbnail_ram_mib.clamp(4, 512);
        self.cache.thumbnail_gpu_mib = self.cache.thumbnail_gpu_mib.clamp(4, 512);
        self.filmstrip.tile_height_pt = self.filmstrip.tile_height_pt.clamp(64, 180);
        self.appearance.ui_scale_pct = self.appearance.ui_scale_pct.clamp(75, 200);
        self.appearance.font_scale_pct = self.appearance.font_scale_pct.clamp(75, 200);
        self
    }
}

/// Ephemeral per-instance window/panel session state (`ui_state.json`).
/// Kept compatible with Phase 2 fields if an older `ui_state.json` exists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ViewerUiState {
    #[serde(default = "default_window_w")]
    pub window_width: u32,
    #[serde(default = "default_window_h")]
    pub window_height: u32,
    #[serde(default)]
    pub show_inspector: bool,
    #[serde(default)]
    pub show_filmstrip: bool,
}

impl Default for ViewerUiState {
    fn default() -> Self {
        Self {
            window_width: default_window_w(),
            window_height: default_window_h(),
            show_inspector: false,
            show_filmstrip: false,
        }
    }
}

impl ViewerUiState {
    pub fn from_config_defaults(cfg: &ViewerConfig) -> Self {
        Self {
            show_filmstrip: cfg.filmstrip.default_visible,
            ..Self::default()
        }
    }

    pub fn sanitized(mut self) -> Self {
        self.window_width = self.window_width.clamp(480, 7680);
        self.window_height = self.window_height.clamp(360, 4320);
        self
    }
}

/// Sanitized adaptive I/O diagnostics exposed via `ViewerQuery::IoDiagnostics` and `ViewerState`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct IoDiagnostics {
    pub configured_mode: IoModeSetting,
    pub effective_profile: String,
    pub detected_medium: String,
    pub fs_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotational: Option<bool>,
    pub bg_concurrency_limit: usize,
    pub prefetch_allowed: bool,
    pub fg_inflight: usize,
    pub bg_inflight: usize,
    pub deferred_bg_admissions: u64,
    pub observed_read_ema_ms: f64,
    pub observed_samples: u64,
    pub prefetch_hits: u64,
}

/// Sanitized GUI filmstrip & thumbnail pipeline diagnostics (no pixel data or full paths).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FilmstripDiagnostics {
    pub visible: bool,
    pub visibility_epoch: u64,
    pub collection_epoch: u64,
    pub playlist_len: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_item_id: Option<u64>,
    pub viewport_range: [usize; 2],
    pub overscan_range: [usize; 2],
    pub target_bucket_px: u32,
    pub demanded_count: usize,
    pub queued_visible: usize,
    pub queued_overscan: usize,
    pub inflight_workers: usize,
    pub ready_visible_count: usize,
    pub ram_cache_entries: usize,
    pub ram_cache_bytes: usize,
    pub ram_cache_budget_bytes: usize,
    pub ram_cache_hits: u64,
    pub ram_cache_misses: u64,
    pub gpu_cache_entries: usize,
    pub gpu_cache_bytes: usize,
    pub gpu_cache_budget_bytes: usize,
    pub negative_cache_entries: usize,
    pub error_count: u64,
    pub stale_or_cancelled_count: u64,
    pub last_decode_ms: f64,
    pub last_frame_uploads: usize,
}
