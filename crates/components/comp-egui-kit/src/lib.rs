//! Shared `egui` 0.37 component kit (`L2` — zero `fw-*` or app domain dependencies).
//!
//! Provides reusable cross-desktop primitives for GNOME (Wayland/X11), KDE Plasma, and Windows:
//! - [`dpi`]: DPI, `UI Scale`, `Font Scale`, and GNOME Wayland/X11 anti-double-scaling resolver
//! - [`fonts`]: Single built-in `Noto Sans` (`0` OS font cache scan) + extensible [`FontSourcePolicy`]
//! - [`theme`]: Studio Dark/Light/System theme controller and design tokens
//! - [`icons`]: Crisp DPI-independent vector icons painted directly on `egui::Painter`
//! - [`dialogs`]: Non-blocking native OS file/folder/save dialogs (`rfd` Portal / Win32)
//! - [`drop_target`]: Shared OS file/folder drag-and-drop receiver and visual overlay
//! - [`widgets`]: Thin idiomatic `egui` controls returning native `egui::Response`

pub mod dialogs;
pub mod dpi;
pub mod drop_target;
pub mod fonts;
pub mod icons;
pub mod sidebar;
pub mod theme;
pub mod widgets;

pub use dialogs::{
    ClipboardService, FileFilterSpec, PendingDialog, PopupMenuEntry, PopupMenuItem,
    SettingsDialogResponse, compute_context_menu_pos, compute_dialog_transition_rect,
    confirm_dialog, copy_file_to_dir, delete_file_permanently, modal_dialog, move_file_to_dir,
    move_to_trash, open_with_system_app_picker, popover_window, popup_menu, settings_dialog,
};
pub use dpi::{
    DesktopEnvironment, DpiController, FONT_SCALE_PCT_MAX, FONT_SCALE_PCT_MIN, PlatformDpiProbe,
    ScaleState, UI_SCALE_PCT_MAX, UI_SCALE_PCT_MIN, WindowBackend, resolve_scale_state,
};
pub use drop_target::{FileDropPoll, paint_drop_overlay, poll_file_drop};
pub use fonts::{
    ActiveFontInfo, BUILTIN_NOTO_FONT_KEY, FontChoice, FontManager, FontSourcePolicy,
    NOTO_SANS_REGULAR_BYTES, builtin_noto_font_definitions, install_builtin_noto,
};
pub use icons::{Icon, paint_icon};
pub use sidebar::{
    SidebarDockState, SidebarPanelOutcome, SidebarPanelSpec, sidebar_container, sidebar_panel,
    sidebar_splitter,
};
pub use theme::{DesignTokens, PaletteTokens, ThemeController, ThemeMode, active_palette};
pub use widgets::{
    BannerKind, ButtonVariant, ScrubberSpec, button, edge_nav_button, icon_button, key_value_row,
    labeled_scrubber, paint_modal_lock_scrim, section_heading, status_banner, toolbar_icon_button,
    toolbar_separator, toolbar_separator_sized, truncated_label,
};
