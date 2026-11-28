//! Desktop GUI runner (`photon-image-viewer`) built directly on `eframe` 0.37 (`glow`),
//! composing:
//! - L1 (`fw-*` via `viewer-host` / `viewer-core`)
//! - L2 Shared Components (`comp-egui-kit`, `comp-egui-viewport`, `comp-image`)
//! - L3 App-local Components (`src/components/*`, `thumbnail_coordinator`, `thumbnail_textures`)

mod components;
mod thumbnail_coordinator;
mod thumbnail_textures;
mod ui_prefs;

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use clap::{Parser, ValueEnum};
use comp_egui_kit::{
    ActiveFontInfo, DesignTokens, DpiController, FileFilterSpec, FontManager, PendingDialog,
    ThemeController, paint_modal_lock_scrim, poll_file_drop,
};
use comp_egui_viewport::{
    GenerationTextureCache, SemanticCollector, StartupWindowFitInput, TiledViewportPool,
    ViewportSemanticNode, compute_startup_window_fit, request_viewport_screenshot,
};
use comp_image::encode_png_rgba8;
use comp_open::viewer_dialog_filter_groups;
use components::{
    ViewerUiIntent,
    canvas_stage::{CanvasStageCtx, render_canvas_stage},
    filmstrip::{FilmstripRenderCtx, FilmstripViewState, render_filmstrip_panel},
    inspector_panel::{InspectorPanelCtx, render_inspector_panel},
    settings_dialog::render_settings_dialog,
    status_bar::render_status_bar,
    top_bar::render_top_bar,
};
use egui::{Key, PointerButton};
use fw_observe::{
    DebugRouter, GuiActionRequest, GuiDebugCommand, GuiDebugReceiver, MilestoneTracker, RectBounds,
    ScreenshotArtifact, ScreenshotRequest, SemanticNode, UiTreeReport,
};
use fw_protocol::{
    ClientKind, ERR_BARRIER_UNMET, ERR_INVALID_REQUEST, ERR_TARGET_UNAVAILABLE, Envelope,
    ProtocolError,
};
use fw_runtime::CoreHandle;
use fw_storage::{AppPaths, Journal, now_ms, sanitize_instance_id, write_bytes_atomically};
use thumbnail_coordinator::ThumbnailCoordinator;
use thumbnail_textures::ThumbnailTextureCache;
use tokio::sync::{oneshot, watch};
use ui_prefs::ViewerUiPrefs;
use viewer_core::io_admission::VolumeIoGate;
use viewer_core::{
    ActiveDecodedFrame, FilmstripDiagnosticsSlot, GpuMaxTextureSideSlot, ViewerCore,
    ViewportDiagnosticsSlot,
};
use viewer_host::{
    GuiLaunchDecision, GuiLaunchPolicyRequest, HostLaunchConfig, StartedViewerHost,
    resolve_gui_launch_decision,
};
use viewer_protocol::{
    FilmstripDiagnostics, IoModeSetting, LoadStatus, StartupWindowFitMode, ViewerCommand,
    ViewerConfig, ViewerState, ViewportDiagnostics,
};

const MAX_SCREENSHOT_ARTIFACT_BYTES: usize = 32 * 1024 * 1024;
const SCREENSHOT_WAIT_THUMBS_TAG: &str = "root+filmstrip";

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliIoMode {
    Auto,
    Fast,
    Conservative,
    Manual,
}

impl From<CliIoMode> for IoModeSetting {
    fn from(v: CliIoMode) -> Self {
        match v {
            CliIoMode::Auto => Self::Auto,
            CliIoMode::Fast => Self::Fast,
            CliIoMode::Conservative => Self::Conservative,
            CliIoMode::Manual => Self::Manual,
        }
    }
}

#[derive(Debug, Parser)]
#[command(
    name = "photon-image-viewer",
    version,
    about = "Fast standalone Image Viewer GUI on egui/eframe (framework stage)"
)]
struct Cli {
    #[arg(long)]
    profile: Option<String>,

    #[arg(long)]
    sandbox_dir: Option<PathBuf>,

    /// Explicit instance identifier (`default`, `demo`, ...); omit to use `config.window.instance_mode`.
    #[arg(long)]
    instance: Option<String>,

    #[arg(long)]
    config: Option<PathBuf>,

    #[arg(long)]
    max_dimension: Option<u32>,

    #[arg(long, value_enum)]
    io_mode: Option<CliIoMode>,

    #[arg(long)]
    quiet_stderr: bool,

    /// Always open a fresh independent window instead of reusing a running window.
    #[arg(long, conflicts_with = "reuse_window")]
    new_window: bool,

    /// Reuse an existing `"default"` window via IPC handoff instead of opening a second window.
    #[arg(long, alias = "single-window")]
    reuse_window: bool,

    /// Optional initial image files, folders, or `file://` URIs to open.
    files: Vec<String>,
}

struct PendingScreenshot {
    request: ScreenshotRequest,
    enqueued_at: Instant,
    deadline: Instant,
    reply: oneshot::Sender<Result<ScreenshotArtifact, ProtocolError>>,
}

struct ViewerEguiApp {
    rt_handle: tokio::runtime::Handle,
    core: CoreHandle<ViewerCore>,
    io_gate: Arc<VolumeIoGate>,
    journal: Arc<Journal>,
    state_rx: watch::Receiver<Arc<ViewerState>>,
    frame_rx: watch::Receiver<Option<ActiveDecodedFrame>>,
    quit_rx: watch::Receiver<bool>,
    quit_tx: watch::Sender<bool>,
    debug_rx: GuiDebugReceiver,
    milestones: MilestoneTracker,
    paths: AppPaths,
    config_file_path: PathBuf,
    config: ViewerConfig,
    prefs: ViewerUiPrefs,
    dpi_ctl: DpiController,
    font_mgr: FontManager,
    active_font: ActiveFontInfo,
    theme_ctl: ThemeController,
    open_dialog: PendingDialog<Vec<PathBuf>>,
    open_folder_dialog: PendingDialog<Option<PathBuf>>,
    tex_cache: GenerationTextureCache,
    tiled_pool: TiledViewportPool,
    thumb_coord: ThumbnailCoordinator,
    thumb_textures: ThumbnailTextureCache,
    filmstrip_view: FilmstripViewState,
    filmstrip_diag_slot: FilmstripDiagnosticsSlot,
    viewport_diag_slot: ViewportDiagnosticsSlot,
    gpu_max_texture_side_slot: GpuMaxTextureSideSlot,
    semantics: SemanticCollector,
    last_nodes: Vec<ViewportSemanticNode>,
    injected_events: Vec<egui::Event>,
    pending_screenshots: VecDeque<PendingScreenshot>,
    pending_ui_trees: Vec<oneshot::Sender<Result<UiTreeReport, ProtocolError>>>,
    pending_actions: Vec<(
        GuiActionRequest,
        oneshot::Sender<Result<bool, ProtocolError>>,
    )>,
    frame_id: u64,
    rendered_revision: u64,
    rendered_generation: u64,
    last_pending_more_tiles: bool,
    last_window_size: [u32; 2],
    last_ppp: f32,
    startup_fit_attempts: u8,
    startup_fit_done: bool,
    close_sent: bool,
}

impl ViewerEguiApp {
    fn submit_command(&self, cmd: ViewerCommand) {
        let core = self.core.clone();
        let journal = self.journal.clone();
        let id = format!("gui-{}-{}", now_ms(), self.frame_id);
        let env = Envelope::new(id, ClientKind::Gui, cmd);
        self.rt_handle.spawn(async move {
            if let Ok(resp) = core.dispatch(env.clone()).await {
                let _ = journal.record_dispatch(&env, &resp);
            }
        });
    }

    fn set_filmstrip_visible(&mut self, ctx: &egui::Context, visible: bool) {
        self.prefs.show_filmstrip = visible;
        let changed = self.thumb_coord.set_visible(visible);
        if !visible {
            // Reclaim GPU thumbnail textures immediately while preserving bounded RAM LRU cache
            self.thumb_textures.clear();
            self.filmstrip_view.last_viewport_range = [0, 0];
            self.filmstrip_view.last_overscan_range = [0, 0];
            self.filmstrip_view.last_ready_visible_count = 0;
            self.filmstrip_view.last_visible_paths.clear();
        }
        if changed {
            self.prefs.save_ui_state(&self.paths.ui_state_file());
            ctx.request_repaint();
        }
    }

    fn apply_intents(&mut self, ctx: &egui::Context, intents: Vec<ViewerUiIntent>) {
        for intent in intents {
            match intent {
                ViewerUiIntent::OpenDialogRequested => {
                    let start_dir = self
                        .state_rx
                        .borrow()
                        .current_path
                        .as_deref()
                        .and_then(|p| Path::new(p).parent())
                        .map(Path::to_path_buf);
                    let filters = viewer_dialog_filter_groups()
                        .into_iter()
                        .map(|(label, exts)| FileFilterSpec::new(label, &exts))
                        .collect();
                    let _ = self
                        .open_dialog
                        .open_files(ctx, "Open Images", start_dir, filters);
                }
                ViewerUiIntent::OpenFolderDialogRequested => {
                    let start_dir = self
                        .state_rx
                        .borrow()
                        .current_path
                        .as_deref()
                        .and_then(|p| Path::new(p).parent())
                        .map(Path::to_path_buf);
                    let _ =
                        self.open_folder_dialog
                            .pick_folder(ctx, "Open Image Folder", start_dir);
                }
                ViewerUiIntent::Domain(cmd) => self.submit_command(cmd),
                ViewerUiIntent::ToggleFilmstrip => {
                    let next = !self.prefs.show_filmstrip;
                    self.set_filmstrip_visible(ctx, next);
                }
                ViewerUiIntent::ToggleAppearance => {
                    self.prefs.show_settings_dialog = !self.prefs.show_settings_dialog;
                }
                ViewerUiIntent::ToggleInspector => {
                    self.prefs.show_inspector = !self.prefs.show_inspector;
                    self.prefs.save_ui_state(&self.paths.ui_state_file());
                }
                ViewerUiIntent::QuitRequested => {
                    self.thumb_coord.shutdown();
                    let _ = self.quit_tx.send(true);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    fn publish_filmstrip_diagnostics(&self, state: &ViewerState) -> FilmstripDiagnostics {
        let cs = self.thumb_coord.stats_snapshot();
        let diag = FilmstripDiagnostics {
            visible: cs.visible,
            visibility_epoch: cs.visibility_epoch,
            collection_epoch: state.collection_epoch,
            playlist_len: state.playlist.len(),
            selected_item_id: state.active_item_id,
            viewport_range: self.filmstrip_view.last_viewport_range,
            overscan_range: self.filmstrip_view.last_overscan_range,
            target_bucket_px: cs.target_bucket_px,
            demanded_count: cs.demanded_count,
            queued_visible: cs.queued_visible,
            queued_overscan: cs.queued_overscan,
            inflight_workers: cs.inflight_workers,
            ready_visible_count: self.filmstrip_view.last_ready_visible_count,
            ram_cache_entries: cs.ram_cache_entries,
            ram_cache_bytes: cs.ram_cache_bytes,
            ram_cache_budget_bytes: cs.ram_cache_budget_bytes,
            ram_cache_hits: cs.ram_cache_hits,
            ram_cache_misses: cs.ram_cache_misses,
            gpu_cache_entries: self.thumb_textures.entry_count(),
            gpu_cache_bytes: self.thumb_textures.used_bytes(),
            gpu_cache_budget_bytes: self.thumb_textures.budget_bytes(),
            negative_cache_entries: cs.negative_cache_entries,
            error_count: cs.error_count,
            stale_or_cancelled_count: cs.stale_or_cancelled_count,
            last_decode_ms: cs.last_decode_ms,
            last_frame_uploads: self.thumb_textures.last_frame_uploads(),
        };
        if let Ok(mut guard) = self.filmstrip_diag_slot.write() {
            *guard = diag.clone();
        }
        diag
    }

    fn drain_debug_channel(&mut self) {
        while let Ok(cmd) = self.debug_rx.try_recv() {
            match cmd {
                GuiDebugCommand::CaptureScreenshot { request, reply } => {
                    let now = Instant::now();
                    let timeout = Duration::from_millis(request.timeout_ms.clamp(50, 30_000));
                    self.pending_screenshots.push_back(PendingScreenshot {
                        request,
                        enqueued_at: now,
                        deadline: now + timeout,
                        reply,
                    });
                }
                GuiDebugCommand::CaptureUiTree { reply } => {
                    self.pending_ui_trees.push(reply);
                }
                GuiDebugCommand::PerformAction { request, reply } => {
                    self.pending_actions.push((request, reply));
                }
            }
        }
    }

    fn has_pending_debug_work(&self) -> bool {
        !self.pending_screenshots.is_empty()
            || !self.pending_ui_trees.is_empty()
            || !self.pending_actions.is_empty()
    }

    fn process_pending_actions(&mut self, ctx: &egui::Context) {
        if self.pending_actions.is_empty() {
            return;
        }
        let actions = std::mem::take(&mut self.pending_actions);
        for (req, reply) in actions {
            // Idempotent Filmstrip visibility bridge (`photon-image-viewerctl filmstrip --visible <bool>`)
            if req.target_id == "filmstrip" {
                match req.action.as_str() {
                    "set_visible:true" => {
                        self.set_filmstrip_visible(ctx, true);
                        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
                        ctx.request_repaint();
                        let _ = reply.send(Ok(true));
                        continue;
                    }
                    "set_visible:false" => {
                        self.set_filmstrip_visible(ctx, false);
                        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
                        ctx.request_repaint();
                        let _ = reply.send(Ok(true));
                        continue;
                    }
                    "clear_cache" => {
                        self.thumb_coord.clear_ram_cache();
                        self.thumb_textures.clear();
                        ctx.request_repaint();
                        let _ = reply.send(Ok(true));
                        continue;
                    }
                    _ => {}
                }
            }

            if req.action != "click" {
                let _ = reply.send(Err(ProtocolError::new(
                    ERR_INVALID_REQUEST,
                    format!("unsupported GUI action '{}': expected 'click'", req.action),
                )));
                continue;
            }
            let Some(node) = self.last_nodes.iter().find(|n| n.id == req.target_id) else {
                let _ = reply.send(Err(ProtocolError::new(
                    ERR_TARGET_UNAVAILABLE,
                    format!("semantic node '{}' not found in UI tree", req.target_id),
                )));
                continue;
            };
            if !node.enabled {
                let _ = reply.send(Ok(false));
                continue;
            }
            let Some(rect) = node.rect else {
                let _ = reply.send(Err(ProtocolError::new(
                    ERR_TARGET_UNAVAILABLE,
                    format!("semantic node '{}' has no clickable bounds", req.target_id),
                )));
                continue;
            };
            let center = rect.center();
            self.injected_events.push(egui::Event::PointerMoved(center));
            self.injected_events.push(egui::Event::PointerButton {
                pos: center,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            });
            self.injected_events.push(egui::Event::PointerButton {
                pos: center,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            });
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
            let _ = reply.send(Ok(true));
        }
    }

    fn fulfill_ui_trees(&mut self) {
        if self.pending_ui_trees.is_empty() || self.frame_id == 0 {
            return;
        }
        let nodes: Vec<SemanticNode> = self
            .last_nodes
            .iter()
            .map(|n| SemanticNode {
                id: n.id.clone(),
                role: n.role.clone(),
                label: n.label.clone(),
                bounds: n.rect.map(|r| RectBounds {
                    x: r.min.x,
                    y: r.min.y,
                    width: r.width(),
                    height: r.height(),
                }),
                enabled: n.enabled,
                selected: n.selected,
                visible: n.visible,
                value: n.value.clone(),
            })
            .collect();

        let report = UiTreeReport {
            window_id: "root".to_owned(),
            captured_at_ms: now_ms(),
            frame_id: self.frame_id,
            rendered_revision: self.rendered_revision,
            rendered_generation: self.rendered_generation,
            window_size: self.last_window_size,
            pixels_per_point: self.last_ppp,
            scope_note:
                "application-declared semantic UI descriptors (visible viewport nodes only)"
                    .to_owned(),
            nodes,
        };
        for reply in self.pending_ui_trees.drain(..) {
            let _ = reply.send(Ok(report.clone()));
        }
    }

    fn process_pending_screenshots(
        &mut self,
        ctx: &egui::Context,
        is_loading: bool,
        scan_in_progress: bool,
    ) {
        if self.pending_screenshots.is_empty() {
            return;
        }
        let now = Instant::now();
        let mut still_waiting = VecDeque::new();

        while let Some(item) = self.pending_screenshots.pop_front() {
            let rev_ok = item
                .request
                .min_revision
                .is_none_or(|min| self.rendered_revision >= min);
            let gen_ok = item
                .request
                .min_generation
                .is_none_or(|min| self.rendered_generation >= min);
            let settled = (!is_loading && !self.last_pending_more_tiles)
                || item.request.min_generation.is_none();

            let wait_thumbs =
                item.request.target_window.as_deref() == Some(SCREENSHOT_WAIT_THUMBS_TAG);
            let thumbs_ok = if wait_thumbs && self.prefs.show_filmstrip {
                !scan_in_progress
                    && self
                        .thumb_coord
                        .are_visible_tiles_settled(&self.filmstrip_view.last_visible_paths)
                    && self.filmstrip_view.last_ready_visible_count
                        >= self.filmstrip_view.last_visible_paths.len().saturating_sub(
                            self.thumb_coord.stats_snapshot().negative_cache_entries,
                        )
            } else {
                true
            };

            if self.frame_id >= 1 && rev_ok && gen_ok && settled && thumbs_ok {
                let req_id = item.request.request_id.clone();
                let safe_stem =
                    sanitize_instance_id(&req_id).unwrap_or_else(|_| format!("shot-{}", now_ms()));
                let artifact_path = self.paths.screenshot_dir.join(format!("{safe_stem}.png"));
                let enqueued_at = item.enqueued_at;
                let frame_id = self.frame_id;
                let rendered_rev = self.rendered_revision;
                let rendered_gen = self.rendered_generation;
                let rt = self.rt_handle.clone();
                let reply = item.reply;

                request_viewport_screenshot(ctx, move |raw| {
                    let latency_ms = enqueued_at.elapsed().as_secs_f64() * 1000.0;
                    rt.spawn_blocking(move || {
                        let res = (|| -> Result<ScreenshotArtifact, ProtocolError> {
                            let png_bytes = encode_png_rgba8(raw.width, raw.height, &raw.rgba8)
                                .map_err(|e| ProtocolError::new(e.code(), e.to_string()))?;
                            if png_bytes.len() > MAX_SCREENSHOT_ARTIFACT_BYTES {
                                return Err(ProtocolError::new(
                                    "artifact_too_large",
                                    format!(
                                        "encoded PNG ({} bytes) exceeds limit ({MAX_SCREENSHOT_ARTIFACT_BYTES} bytes)",
                                        png_bytes.len()
                                    ),
                                ));
                            }
                            write_bytes_atomically(&png_bytes, &artifact_path).map_err(|e| {
                                ProtocolError::new("artifact_io_error", e.to_string())
                            })?;
                            Ok(ScreenshotArtifact {
                                request_id: req_id,
                                window_id: "root".to_owned(),
                                captured_at_ms: now_ms(),
                                width: raw.width,
                                height: raw.height,
                                encoding: "png".to_owned(),
                                artifact_path: artifact_path.to_string_lossy().into_owned(),
                                byte_len: png_bytes.len() as u64,
                                frame_id,
                                rendered_revision: Some(rendered_rev),
                                rendered_generation: Some(rendered_gen),
                                capture_latency_ms: latency_ms,
                                scope_note: "egui OpenGL viewport framebuffer (excludes native OS window decorations/dialogs)".to_owned(),
                            })
                        })();
                        let _ = reply.send(res);
                    });
                });
            } else if now >= item.deadline {
                let _ = item.reply.send(Err(ProtocolError::new(
                    ERR_BARRIER_UNMET,
                    format!(
                        "screenshot consistency barrier unmet before deadline (rendered_revision={}, rendered_generation={}, loading={is_loading}, thumbs_ok={thumbs_ok})",
                        self.rendered_revision, self.rendered_generation
                    ),
                )));
            } else {
                still_waiting.push_back(item);
            }
        }

        if !still_waiting.is_empty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        self.pending_screenshots = still_waiting;
    }
}

impl eframe::App for ViewerEguiApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if !self.injected_events.is_empty() {
            raw_input.events.append(&mut self.injected_events);
        }
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if *self.quit_rx.borrow() && !self.close_sent {
            self.close_sent = true;
            self.thumb_coord.shutdown();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        self.drain_debug_channel();
        if self.has_pending_debug_work() {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().close_requested()) {
            self.thumb_coord.shutdown();
            let _ = self.quit_tx.send(true);
        }

        self.drain_debug_channel();
        self.thumb_textures.begin_frame();
        if self.prefs.show_filmstrip {
            let _ = self.thumb_coord.poll_results();
        }

        // Poll non-blocking native Open Files / Open Folder dialogs + OS Drag-and-Drop
        if let Some(selected_paths) = self.open_dialog.poll()
            && !selected_paths.is_empty()
        {
            let paths: Vec<String> = selected_paths
                .into_iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            let cmd = if paths.len() == 1 {
                ViewerCommand::Open {
                    path: paths[0].clone(),
                }
            } else {
                ViewerCommand::OpenFiles { paths }
            };
            self.submit_command(cmd);
        }

        if let Some(Some(folder_path)) = self.open_folder_dialog.poll() {
            self.submit_command(ViewerCommand::Open {
                path: folder_path.to_string_lossy().into_owned(),
            });
        }

        let drop_poll = poll_file_drop(&ctx);
        let system_dialog_open = self.open_dialog.is_open() || self.open_folder_dialog.is_open();
        let ui_locked = system_dialog_open || self.prefs.show_settings_dialog;

        if !ui_locked && !drop_poll.dropped_paths.is_empty() {
            let paths: Vec<String> = drop_poll
                .dropped_paths
                .into_iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            let cmd = if paths.len() == 1 {
                ViewerCommand::Open {
                    path: paths[0].clone(),
                }
            } else {
                ViewerCommand::OpenFiles { paths }
            };
            self.submit_command(cmd);
        }

        // Synchronize Shared GUI Kit: DPI/Anti-Double-Scale -> Builtin Noto / Policy Fonts -> Studio Theme
        let scale_state = self
            .dpi_ctl
            .sync(&ctx, self.prefs.ui_scale_pct, self.prefs.font_scale_pct)
            .clone();
        let font_policy = self.prefs.font_policy();
        self.active_font = self
            .font_mgr
            .sync_policy(&ctx, scale_state.desktop, &font_policy);
        self.theme_ctl.sync(
            &ctx,
            self.prefs.theme_mode,
            scale_state.effective_font_scale,
            &self.active_font.egui_family,
        );

        let mut intents = Vec::new();

        // Keyboard shortcuts (locked while a system modal dialog is active so underlying views stay untouched)
        if !ui_locked {
            ctx.input(|input| {
                if input.key_pressed(Key::ArrowRight) {
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::Next));
                } else if input.key_pressed(Key::ArrowLeft) {
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::Previous));
                } else if input.key_pressed(Key::Equals) || input.key_pressed(Key::Plus) {
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::ZoomBy {
                        factor: 1.25,
                    }));
                } else if input.key_pressed(Key::Minus) {
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::ZoomBy {
                        factor: 0.8,
                    }));
                } else if input.key_pressed(Key::Num0) || input.key_pressed(Key::R) {
                    intents.push(ViewerUiIntent::Domain(ViewerCommand::ResetView));
                } else if input.key_pressed(Key::F) && !input.modifiers.command {
                    intents.push(ViewerUiIntent::ToggleFilmstrip);
                } else if input.key_pressed(Key::I) && !input.modifiers.command {
                    intents.push(ViewerUiIntent::ToggleInspector);
                } else if input.modifiers.command
                    && input.modifiers.shift
                    && input.key_pressed(Key::O)
                {
                    intents.push(ViewerUiIntent::OpenFolderDialogRequested);
                } else if input.modifiers.command && input.key_pressed(Key::O) {
                    intents.push(ViewerUiIntent::OpenDialogRequested);
                } else if input.key_pressed(Key::Escape)
                    || (input.modifiers.command && input.key_pressed(Key::Q))
                {
                    intents.push(ViewerUiIntent::QuitRequested);
                }
            });
        }

        let state = self.state_rx.borrow().clone();
        let active_frame = self.frame_rx.borrow().clone();

        // Smart `AutoFit` startup window sizing: apply after Frame 0 so Wayland/X11/Windows
        // compositor map + real `monitor_size` and DPI `pixels_per_point` have settled.
        if !self.startup_fit_done
            && self.frame_id >= 1
            && self.config.window.startup_fit == StartupWindowFitMode::AutoFit
            && state.load_status == LoadStatus::Ready
            && let Some(info) = &state.image_info
        {
            let reported_mon = ctx.input(|i| i.viewport().monitor_size);
            if reported_mon.is_none() && self.startup_fit_attempts == 0 {
                self.startup_fit_attempts = 1;
                ctx.request_repaint();
            } else {
                let mon = reported_mon.unwrap_or(egui::Vec2::new(1280.0, 820.0));
                let inspector_w = if self.prefs.show_inspector {
                    260.0
                } else {
                    0.0
                };
                let filmstrip_h = if self.prefs.show_filmstrip {
                    f32::from(self.prefs.tile_height_pt) + 20.0
                } else {
                    0.0
                };
                let fit = compute_startup_window_fit(StartupWindowFitInput {
                    image_size_px: [info.width, info.height],
                    monitor_size_pt: [mon.x, mon.y],
                    pixels_per_point: scale_state.effective_pixels_per_point,
                    chrome_size_pt: [
                        inspector_w,
                        DesignTokens::TOOLBAR_HEIGHT + DesignTokens::STATUSBAR_HEIGHT + filmstrip_h,
                    ],
                    max_screen_fraction: f32::from(self.config.window.max_screen_pct) / 100.0,
                    min_window_pt: [
                        self.config.window.min_width_pt as f32,
                        self.config.window.min_height_pt as f32,
                    ],
                });
                let cur_size = ctx.content_rect().size();
                let diff_w = (cur_size.x - fit.target_window_pt[0]).abs();
                let diff_h = (cur_size.y - fit.target_window_pt[1]).abs();
                if (diff_w <= 2.0 && diff_h <= 2.0) || self.startup_fit_attempts >= 4 {
                    self.startup_fit_done = true;
                } else {
                    self.startup_fit_attempts += 1;
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::Vec2::new(
                        fit.target_window_pt[0],
                        fit.target_window_pt[1],
                    )));
                    ctx.request_repaint();
                }
            }
        }

        self.semantics.clear();
        let screen_rect = ctx.content_rect();
        let ppp = ctx.pixels_per_point();
        self.last_window_size = [
            (screen_rect.width() * ppp).round().max(1.0) as u32,
            (screen_rect.height() * ppp).round().max(1.0) as u32,
        ];
        self.last_ppp = ppp;

        self.semantics.push(ViewportSemanticNode {
            id: "window-root".to_owned(),
            role: "window".to_owned(),
            label: "Photon Image Viewer".to_owned(),
            rect: Some(screen_rect),
            enabled: true,
            selected: false,
            visible: true,
            value: state.current_path.clone(),
        });

        let any_dialog_open = ui_locked;

        ui.add_enabled_ui(!ui_locked, |ui| {
            // 1. Top outer toolbar panel
            render_top_bar(
                ui,
                &state,
                &self.prefs,
                any_dialog_open,
                &mut self.semantics,
                &mut intents,
            );

            // 2. Bottommost status strip
            render_status_bar(ui, &state, &scale_state, &mut self.semantics);

            // 3. Optional bottom Filmstrip panel (when OFF, canvas reclaims 100% of this height!)
            if self.prefs.show_filmstrip {
                render_filmstrip_panel(
                    ui,
                    FilmstripRenderCtx {
                        state: &state,
                        scale: &scale_state,
                        strip_height_pt: self.prefs.tile_height_pt,
                        coordinator: &mut self.thumb_coord,
                        tex_cache: &mut self.thumb_textures,
                        view_state: &mut self.filmstrip_view,
                    },
                    &mut self.semantics,
                    &mut intents,
                );
            }

            let strip_diag = self.publish_filmstrip_diagnostics(&state);
            let prev_viewport_diag = self
                .viewport_diag_slot
                .read()
                .map(|g| g.clone())
                .unwrap_or_default();

            // 4. Optional right outer Inspector panel (before CentralPanel per egui layout order!)
            if self.prefs.show_inspector {
                let io_diag = self.io_gate.diagnostics();
                render_inspector_panel(
                    ui,
                    InspectorPanelCtx {
                        state: &state,
                        scale: &scale_state,
                        font_info: &self.active_font,
                        io_diag: &io_diag,
                        strip_diag: &strip_diag,
                        viewport_diag: &prev_viewport_diag,
                    },
                    &mut self.semantics,
                );
            }

            // 5. Central image viewport (always last among panels!)
            let hover_count = if ui_locked {
                0
            } else {
                drop_poll.hovering_count
            };
            let gl_max_tex = ctx.input(|i| i.max_texture_side).clamp(512, 65_536) as u32;
            self.gpu_max_texture_side_slot
                .store(gl_max_tex, Ordering::Relaxed);
            let stage_out = render_canvas_stage(
                ui,
                CanvasStageCtx {
                    state: &state,
                    active_frame: active_frame.as_ref(),
                    hovering_drop_files: hover_count,
                    tex_cache: &mut self.tex_cache,
                    tiled_pool: &mut self.tiled_pool,
                    gl_max_texture_side: gl_max_tex,
                    prev_rendered_generation: self.rendered_generation,
                },
                &mut self.semantics,
                &mut intents,
            );

            self.rendered_generation = stage_out.painted_generation;
            self.last_pending_more_tiles = stage_out.pending_more_tiles;
            let mut vp_diag = stage_out.diagnostics;
            vp_diag.ui_frames_rendered = self.frame_id + 1;
            if let Ok(mut guard) = self.viewport_diag_slot.write() {
                *guard = vp_diag;
            }
        });

        if system_dialog_open {
            let msg = if self.open_folder_dialog.is_open() {
                "Waiting for system folder dialog..."
            } else {
                "Waiting for system file dialog..."
            };
            paint_modal_lock_scrim(&ctx, msg);
            self.semantics.push(ViewportSemanticNode {
                id: "modal-lock-scrim".to_owned(),
                role: "dialog".to_owned(),
                label: msg.to_owned(),
                rect: Some(screen_rect),
                enabled: true,
                selected: false,
                visible: true,
                value: Some("locked".to_owned()),
            });
        } else if self.prefs.show_settings_dialog {
            let outcome = render_settings_dialog(
                &ctx,
                &mut self.prefs,
                &mut self.config,
                &mut self.semantics,
            );
            if outcome.config_changed {
                self.prefs
                    .sync_into_config_and_save(&mut self.config, &self.config_file_path);
            }
            if outcome.io_mode_changed {
                self.io_gate.set_mode(self.config.io.mode);
                self.submit_command(ViewerCommand::SetIoMode {
                    mode: self.config.io.mode,
                });
            }
        }

        if !intents.is_empty() && !ui_locked {
            self.apply_intents(&ctx, intents);
        }

        self.frame_id += 1;
        if state.load_status != LoadStatus::Loading {
            self.rendered_revision = state.revision;
        }
        self.last_nodes = self.semantics.nodes().to_vec();

        if self.frame_id == 1 {
            let ms = self.milestones.mark_gui_frame_ready();
            tracing::info!(
                target: "viewer::perf",
                elapsed_ms = ms,
                desktop = scale_state.desktop.as_str(),
                backend = scale_state.backend.as_str(),
                native_ppp = scale_state.native_pixels_per_point,
                effective_ppp = scale_state.effective_pixels_per_point,
                font = %self.active_font.resolved_family_label,
                filmstrip_visible = self.prefs.show_filmstrip,
                "gui_frame_ready"
            );
        }

        self.fulfill_ui_trees();
        self.process_pending_actions(&ctx);
        self.process_pending_screenshots(
            &ctx,
            state.load_status == LoadStatus::Loading,
            state.scan_in_progress,
        );
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.thumb_coord.shutdown();
        self.thumb_textures.clear();
        self.tiled_pool.clear();
        self.tex_cache.clear();
        for item in self.pending_screenshots.drain(..) {
            let _ = item.reply.send(Err(ProtocolError::new(
                ERR_TARGET_UNAVAILABLE,
                "GUI window closed before screenshot completed",
            )));
        }
        for reply in self.pending_ui_trees.drain(..) {
            let _ = reply.send(Err(ProtocolError::new(
                ERR_TARGET_UNAVAILABLE,
                "GUI window closed",
            )));
        }
        let _ = self.quit_tx.send(true);
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let rt = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(err) => {
            eprintln!("failed to build tokio runtime: {err}");
            return ExitCode::FAILURE;
        }
    };

    let resolved_instance = match resolve_gui_launch_decision(
        rt.handle(),
        GuiLaunchPolicyRequest {
            profile: cli.profile.as_deref(),
            sandbox_dir: cli.sandbox_dir.clone(),
            explicit_instance: cli.instance.as_deref(),
            explicit_config: cli.config.as_deref(),
            force_new_window: cli.new_window,
            force_reuse_window: cli.reuse_window,
            initial_files: &cli.files,
        },
    ) {
        Ok(GuiLaunchDecision::StartNewWindow(inst)) => inst,
        Ok(
            GuiLaunchDecision::ForwardedToRunningInstance
            | GuiLaunchDecision::AlreadyRunningSingleWindow,
        ) => return ExitCode::SUCCESS,
        Err(err) => {
            eprintln!(
                "{}",
                serde_json::json!({ "code": "invalid_identity", "message": err })
            );
            return ExitCode::FAILURE;
        }
    };

    let egui_ctx_slot: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));
    let wake_slot = egui_ctx_slot.clone();
    let wake_fn: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
        if let Ok(guard) = wake_slot.lock()
            && let Some(ctx) = guard.as_ref()
        {
            ctx.request_repaint();
        }
    });

    let (debug_router, debug_rx) = DebugRouter::with_gui_channel(32, Some(wake_fn.clone()));
    let filmstrip_diag_slot: FilmstripDiagnosticsSlot =
        Arc::new(RwLock::new(FilmstripDiagnostics::default()));
    let viewport_diag_slot: ViewportDiagnosticsSlot =
        Arc::new(RwLock::new(ViewportDiagnostics::default()));
    let gpu_max_texture_side_slot: GpuMaxTextureSideSlot = Arc::new(AtomicU32::new(4096));

    let host = match StartedViewerHost::start_on(
        rt.handle(),
        HostLaunchConfig {
            profile: cli.profile,
            sandbox_dir: cli.sandbox_dir,
            instance: resolved_instance.clone(),
            mode: "gui".to_owned(),
            config_path: cli.config,
            max_dimension_override: cli.max_dimension,
            io_mode_override: cli.io_mode.map(Into::into),
            initial_files: cli.files,
            with_stderr_log: !cli.quiet_stderr,
            filmstrip_diag: Some(filmstrip_diag_slot.clone()),
            viewport_diag: Some(viewport_diag_slot.clone()),
            gpu_max_texture_side: Some(gpu_max_texture_side_slot.clone()),
        },
        debug_router,
    ) {
        Ok(h) => h,
        Err(err) => {
            eprintln!(
                "{}",
                serde_json::json!({ "code": "startup_failed", "message": err })
            );
            return ExitCode::FAILURE;
        }
    };

    let mut state_watch = host.core.subscribe_state();
    let mut frame_watch = host.frames.subscribe();
    let mut quit_watch = host.quit_rx.clone();
    let wake_on_change = wake_fn.clone();
    rt.spawn(async move {
        loop {
            tokio::select! {
                res = state_watch.changed() => {
                    if res.is_err() { break; }
                    wake_on_change();
                }
                res = frame_watch.changed() => {
                    if res.is_err() { break; }
                    wake_on_change();
                }
                res = quit_watch.changed() => {
                    wake_on_change();
                    if res.is_err() || *quit_watch.borrow() { break; }
                }
            }
        }
    });

    let app_core = host.core.clone();
    let app_io_gate = host.io_gate.clone();
    let app_journal = host.journal.clone();
    let app_state_rx = host.core.subscribe_state();
    let app_frame_rx = host.frames.subscribe();
    let app_quit_rx = host.quit_rx.clone();
    let app_quit_tx = host.quit_tx.clone();
    let app_milestones = host.milestones.clone();
    let app_paths = host.paths.clone();
    let app_config_path = host.config_file_path.clone();
    let app_config = host.config.clone();
    let app_limits = host.limits;

    let initial_prefs = ViewerUiPrefs::load(&app_paths.ui_state_file(), &app_config);
    let ram_budget_bytes = usize::from(app_config.cache.thumbnail_ram_mib) * 1024 * 1024;
    let gpu_budget_bytes = usize::from(app_config.cache.thumbnail_gpu_mib) * 1024 * 1024;
    let gpu_tile_budget_bytes = usize::from(app_config.cache.gpu_tile_budget_mib) * 1024 * 1024;

    let mut thumb_coord = ThumbnailCoordinator::new(
        rt.handle().clone(),
        app_io_gate.clone(),
        app_limits,
        app_config.decode.auto_orient_exif,
        ram_budget_bytes,
        wake_fn,
    );
    if initial_prefs.show_filmstrip {
        thumb_coord.set_visible(true);
    }

    let dpi_ctl = DpiController::detect_host();
    let rt_handle = rt.handle().clone();

    let (init_w, init_h) = match app_config.window.startup_fit {
        StartupWindowFitMode::AutoFit => {
            if let Some(frame0) = app_frame_rx.borrow().as_ref() {
                let est_ppp = dpi_ctl
                    .probe()
                    .xft_dpi
                    .map(|d| (d / 96.0).clamp(1.0, 3.0))
                    .unwrap_or(1.0);
                let fit = compute_startup_window_fit(StartupWindowFitInput {
                    image_size_px: [frame0.image.width, frame0.image.height],
                    monitor_size_pt: [1280.0, 820.0],
                    pixels_per_point: est_ppp,
                    chrome_size_pt: [
                        0.0,
                        DesignTokens::TOOLBAR_HEIGHT + DesignTokens::STATUSBAR_HEIGHT + 4.0,
                    ],
                    max_screen_fraction: f32::from(app_config.window.max_screen_pct) / 100.0,
                    min_window_pt: [
                        app_config.window.min_width_pt as f32,
                        app_config.window.min_height_pt as f32,
                    ],
                });
                (fit.target_window_pt[0], fit.target_window_pt[1])
            } else {
                (
                    app_config.window.fixed_width_pt as f32,
                    app_config.window.fixed_height_pt as f32,
                )
            }
        }
        StartupWindowFitMode::RememberLastSize => (
            initial_prefs.window_width as f32,
            initial_prefs.window_height as f32,
        ),
        StartupWindowFitMode::FixedSize => (
            app_config.window.fixed_width_pt as f32,
            app_config.window.fixed_height_pt as f32,
        ),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(format!(
                "{} [{}]",
                host.identity.display_name, resolved_instance
            ))
            .with_app_id(host.identity.app_id.clone())
            .with_inner_size([init_w, init_h]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    let gui_res = eframe::run_native(
        "Photon Image Viewer",
        options,
        Box::new(move |cc| {
            if let Ok(mut g) = egui_ctx_slot.lock() {
                *g = Some(cc.egui_ctx.clone());
            }
            let mut font_mgr = FontManager::new(false);
            let active_font = font_mgr.sync_policy(
                &cc.egui_ctx,
                dpi_ctl.probe().desktop,
                &initial_prefs.font_policy(),
            );
            let mut theme_ctl = ThemeController::new();
            theme_ctl.sync(
                &cc.egui_ctx,
                initial_prefs.theme_mode,
                1.0,
                &active_font.egui_family,
            );

            Ok(Box::new(ViewerEguiApp {
                rt_handle,
                core: app_core,
                io_gate: app_io_gate,
                journal: app_journal,
                state_rx: app_state_rx,
                frame_rx: app_frame_rx,
                quit_rx: app_quit_rx,
                quit_tx: app_quit_tx,
                debug_rx,
                milestones: app_milestones,
                paths: app_paths,
                config_file_path: app_config_path,
                config: app_config,
                prefs: initial_prefs,
                dpi_ctl,
                font_mgr,
                active_font,
                theme_ctl,
                open_dialog: PendingDialog::new(),
                open_folder_dialog: PendingDialog::new(),
                tex_cache: GenerationTextureCache::new(),
                tiled_pool: TiledViewportPool::new(gpu_tile_budget_bytes),
                thumb_coord,
                thumb_textures: ThumbnailTextureCache::new(gpu_budget_bytes),
                filmstrip_view: FilmstripViewState::default(),
                filmstrip_diag_slot,
                viewport_diag_slot,
                gpu_max_texture_side_slot,
                semantics: SemanticCollector::new(),
                last_nodes: Vec::new(),
                injected_events: Vec::new(),
                pending_screenshots: VecDeque::new(),
                pending_ui_trees: Vec::new(),
                pending_actions: Vec::new(),
                frame_id: 0,
                rendered_revision: 0,
                rendered_generation: 0,
                last_pending_more_tiles: false,
                last_window_size: [init_w as u32, init_h as u32],
                last_ppp: 1.0,
                startup_fit_attempts: 0,
                startup_fit_done: false,
                close_sent: false,
            }))
        }),
    );

    rt.block_on(host.shutdown());

    match gui_res {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!(
                "{}",
                serde_json::json!({ "code": "gui_error", "message": err.to_string() })
            );
            ExitCode::FAILURE
        }
    }
}
