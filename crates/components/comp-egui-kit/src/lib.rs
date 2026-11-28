//! Shared `egui` 0.37 component kit (`L2` — zero `fw-*` or app domain dependencies).
//!
//! Provides reusable cross-desktop primitives for GNOME (Wayland/X11), KDE Plasma, and Windows:
//! - [`dpi`]: DPI, `UI Scale`, `Font Scale`, and GNOME Wayland/X11 anti-double-scaling resolver
//! - [`fonts`]: Built-in fonts + OS system font fallback & family selection (`fontique`)
//! - [`theme`]: Studio Dark/Light/System theme controller and design tokens
//! - [`icons`]: Crisp DPI-independent vector icons painted directly on `egui::Painter`
//! - [`dialogs`]: Non-blocking native OS file/folder/save dialogs (`rfd` Portal / Win32)
//! - [`widgets`]: Thin idiomatic `egui` controls returning native `egui::Response`

pub mod dialogs;
pub mod dpi;
pub mod fonts;
pub mod icons;
pub mod theme;
pub mod widgets;

pub use dialogs::{FileFilterSpec, PendingDialog};
pub use dpi::{
    DesktopEnvironment, DpiController, FONT_SCALE_PCT_MAX, FONT_SCALE_PCT_MIN, PlatformDpiProbe,
    ScaleState, UI_SCALE_PCT_MAX, UI_SCALE_PCT_MIN, WindowBackend, resolve_scale_state,
};
pub use fonts::{ActiveFontInfo, FontChoice, FontManager};
pub use icons::{Icon, paint_icon};
pub use theme::{DesignTokens, PaletteTokens, ThemeController, ThemeMode, active_palette};
pub use widgets::{
    BannerKind, ButtonVariant, button, icon_button, key_value_row, section_heading, status_banner,
    toolbar_separator,
};
