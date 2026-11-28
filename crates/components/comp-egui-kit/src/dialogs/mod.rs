//! Dialog subsystems for `comp-egui-kit` split cleanly into two complementary branches:
//! - [`system`]: Non-blocking native OS file/folder/save dialogs (`rfd` Portal / Win32),
//!   designed to pair with [`crate::paint_modal_lock_scrim`] so the parent window stays locked.
//! - [`custom`]: In-app `egui` modal & popover dialog shells (`modal_dialog`, `confirm_dialog`,
//!   `popover_window`) styled with [`crate::PaletteTokens`] & [`crate::DesignTokens`] for
//!   Settings, confirmations, and interactive tool sheets.

pub mod custom;
pub mod system;

pub use custom::{
    SettingsDialogResponse, confirm_dialog, modal_dialog, popover_window, settings_dialog,
};
pub use system::{FileFilterSpec, PendingDialog};
