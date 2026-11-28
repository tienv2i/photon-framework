//! App-local UI components specific to `photon-image-viewer`.
//!
//! Kept inside `viewer-gui` (L3) rather than promoted to `crates/components/*` (L2)
//! because these components bind directly to Viewer domain concepts (`ViewerCommand`,
//! `ViewerState`, playlist navigation, filmstrip thumbnails, and Viewer preferences).

pub mod appearance_popover;
pub mod canvas_stage;
pub mod filmstrip;
pub mod inspector_panel;
pub mod status_bar;
pub mod top_bar;

use viewer_protocol::ViewerCommand;

#[derive(Debug, Clone)]
pub enum ViewerUiIntent {
    OpenDialogRequested,
    OpenFolderDialogRequested,
    Domain(ViewerCommand),
    ToggleFilmstrip,
    ToggleAppearance,
    ToggleInspector,
    QuitRequested,
}
