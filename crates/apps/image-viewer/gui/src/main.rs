//! Simple desktop GUI verification runner (`photon-image-viewer`) using `eframe` 0.37 (`glow`).
//!
//! Intentionally minimal in domain scope for the `0.1-dev` Framework Stage:
//! displays PNG/JPEG images (fit, zoom, pan, next/previous, error banner) using
//! the exact same `ViewerCore` as `photon-image-viewer-headless`, while providing
//! a real OpenGL framebuffer screenshot & semantic UI tree bridge.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use clap::Parser;
use comp_egui_viewport::{
    GenerationTextureCache, SemanticCollector, ViewportSemanticNode, paint_image_in_canvas,
    request_viewport_screenshot,
};
use comp_image::{DecodeLimits, encode_png_rgba8};
use egui::{Color32, Key, PointerButton, RichText};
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
use tokio::sync::{oneshot, watch};
use viewer_core::{ActiveDecodedFrame, ViewerCore};
use viewer_host::{HostLaunchConfig, StartedViewerHost};
use viewer_protocol::{LoadStatus, ViewerCommand, ViewerState};

const MAX_SCREENSHOT_ARTIFACT_BYTES: usize = 32 * 1024 * 1024;

#[derive(Debug, Parser)]
#[command(
    name = "photon-image-viewer",
    version,
    about = "Simple verification Image Viewer GUI on egui/eframe (framework stage)"
)]
struct Cli {
    #[arg(long)]
    profile: Option<String>,

    #[arg(long)]
    sandbox_dir: Option<PathBuf>,

    #[arg(long, default_value = "default")]
    instance: String,

    #[arg(long)]
    max_dimension: Option<u32>,

    #[arg(long)]
    quiet_stderr: bool,

    /// Optional initial PNG/JPEG files to open.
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
    journal: Arc<Journal>,
    state_rx: watch::Receiver<Arc<ViewerState>>,
    frame_rx: watch::Receiver<Option<ActiveDecodedFrame>>,
    quit_rx: watch::Receiver<bool>,
    quit_tx: watch::Sender<bool>,
    debug_rx: GuiDebugReceiver,
    milestones: MilestoneTracker,
    paths: AppPaths,
    tex_cache: GenerationTextureCache,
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
    last_window_size: [u32; 2],
    last_ppp: f32,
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
                "application-declared semantic UI descriptors (not OS native accessibility tree)"
                    .to_owned(),
            nodes,
        };
        for reply in self.pending_ui_trees.drain(..) {
            let _ = reply.send(Ok(report.clone()));
        }
    }

    fn process_pending_screenshots(&mut self, ctx: &egui::Context, is_loading: bool) {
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
            let settled = !is_loading || item.request.min_generation.is_none();

            if self.frame_id >= 1 && rev_ok && gen_ok && settled {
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
                        "screenshot consistency barrier unmet before deadline (rendered_revision={}, rendered_generation={}, loading={is_loading})",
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
            let _ = self.quit_tx.send(true);
        }

        self.drain_debug_channel();

        // Keyboard shortcuts
        ctx.input(|input| {
            if input.key_pressed(Key::ArrowRight) {
                self.submit_command(ViewerCommand::Next);
            } else if input.key_pressed(Key::ArrowLeft) {
                self.submit_command(ViewerCommand::Previous);
            } else if input.key_pressed(Key::Equals) || input.key_pressed(Key::Plus) {
                self.submit_command(ViewerCommand::ZoomBy { factor: 1.25 });
            } else if input.key_pressed(Key::Minus) {
                self.submit_command(ViewerCommand::ZoomBy { factor: 0.8 });
            } else if input.key_pressed(Key::Num0) || input.key_pressed(Key::R) {
                self.submit_command(ViewerCommand::ResetView);
            } else if input.key_pressed(Key::Escape)
                || (input.modifiers.command && input.key_pressed(Key::Q))
            {
                let _ = self.quit_tx.send(true);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });

        let state = self.state_rx.borrow().clone();
        let active_frame = self.frame_rx.borrow().clone();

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
            label: "Photon Image Viewer (Framework Verification)".to_owned(),
            rect: Some(screen_rect),
            enabled: true,
            selected: false,
            visible: true,
            value: state.current_path.clone(),
        });

        // Top verification toolbar
        egui::Panel::top("viewer_toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                let has_playlist = !state.playlist.is_empty();
                let prev_btn = ui.add_enabled(has_playlist, egui::Button::new("◀ Prev"));
                self.semantics.record_response(
                    "btn-prev",
                    "button",
                    "Previous Image",
                    &prev_btn,
                    false,
                    None,
                );
                if prev_btn.clicked() {
                    self.submit_command(ViewerCommand::Previous);
                }

                let next_btn = ui.add_enabled(has_playlist, egui::Button::new("Next ▶"));
                self.semantics.record_response(
                    "btn-next",
                    "button",
                    "Next Image",
                    &next_btn,
                    false,
                    None,
                );
                if next_btn.clicked() {
                    self.submit_command(ViewerCommand::Next);
                }

                ui.separator();

                let z_out = ui.button("Zoom -");
                self.semantics.record_response(
                    "btn-zoom-out",
                    "button",
                    "Zoom Out",
                    &z_out,
                    false,
                    None,
                );
                if z_out.clicked() {
                    self.submit_command(ViewerCommand::ZoomBy { factor: 0.8 });
                }

                let z_in = ui.button("Zoom +");
                self.semantics.record_response(
                    "btn-zoom-in",
                    "button",
                    "Zoom In",
                    &z_in,
                    false,
                    None,
                );
                if z_in.clicked() {
                    self.submit_command(ViewerCommand::ZoomBy { factor: 1.25 });
                }

                let reset = ui.button("Fit / Reset");
                self.semantics.record_response(
                    "btn-reset-view",
                    "button",
                    "Reset View",
                    &reset,
                    state.fit_to_window && (state.zoom - 1.0).abs() < 1e-3,
                    Some(format!("{:.2}", state.zoom)),
                );
                if reset.clicked() {
                    self.submit_command(ViewerCommand::ResetView);
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let quit_btn = ui.button("Quit");
                    self.semantics
                        .record_response("btn-quit", "button", "Quit", &quit_btn, false, None);
                    if quit_btn.clicked() {
                        let _ = self.quit_tx.send(true);
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });

        // Bottom status bar
        egui::Panel::bottom("viewer_status").show(ui, |ui| {
            let summary = match (&state.current_path, state.load_status, &state.image_info) {
                (Some(path), LoadStatus::Ready, Some(info)) => format!(
                    "[{}/{}] {} — {}x{} ({}) — zoom {:.0}%",
                    state.current_index.unwrap_or(0) + 1,
                    state.playlist.len(),
                    path,
                    info.width,
                    info.height,
                    info.format,
                    state.zoom * 100.0
                ),
                (Some(path), LoadStatus::Loading, _) => format!("Loading {path}..."),
                (Some(path), LoadStatus::Error, _) => format!(
                    "Error loading {path}: {}",
                    state
                        .last_error
                        .as_ref()
                        .map(|e| format!("{} ({})", e.message, e.code))
                        .unwrap_or_else(|| "unknown error".to_owned())
                ),
                _ => "Idle — pass PNG/JPEG paths or use photon-image-viewerctl open <file>"
                    .to_owned(),
            };
            let lbl = ui.label(&summary);
            self.semantics.record_response(
                "status-bar",
                "status",
                "Viewer Status",
                &lbl,
                false,
                Some(summary),
            );
        });

        // Central image viewport
        let mut painted_generation = self.rendered_generation;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::from_rgb(20, 22, 26)))
            .show(ui, |ui| {
                let avail = ui.available_size();
                let (canvas_rect, resp) =
                    ui.allocate_exact_size(avail, egui::Sense::click_and_drag());

                if resp.dragged() {
                    let delta = resp.drag_delta();
                    if delta.length_sq() > 0.0 {
                        self.submit_command(ViewerCommand::PanBy {
                            dx: delta.x,
                            dy: delta.y,
                        });
                    }
                }

                match state.load_status {
                    LoadStatus::Ready => {
                        if let Some(frame_data) = &active_frame
                            && frame_data.content_generation == state.content_generation
                        {
                            let tex = self.tex_cache.get_or_upload(
                                &ctx,
                                "active-viewer-image",
                                frame_data.content_generation,
                                [frame_data.image.width, frame_data.image.height],
                                &frame_data.image.rgba8,
                            );
                            let _tf = paint_image_in_canvas(
                                ui.painter(),
                                canvas_rect,
                                tex,
                                [frame_data.image.width, frame_data.image.height],
                                state.zoom,
                                [state.pan_x, state.pan_y],
                                state.fit_to_window,
                            );
                            painted_generation = frame_data.content_generation;
                        }
                    }
                    LoadStatus::Error => {
                        self.tex_cache.clear();
                        painted_generation = state.content_generation;
                        ui.painter()
                            .rect_filled(canvas_rect, 0.0, Color32::from_rgb(36, 18, 22));
                        let msg = state
                            .last_error
                            .as_ref()
                            .map(|e| format!("Cannot display image ({})\n{}", e.code, e.message))
                            .unwrap_or_else(|| "Cannot display image".to_owned());
                        ui.scope_builder(egui::UiBuilder::new().max_rect(canvas_rect), |ui| {
                            ui.centered_and_justified(|ui| {
                                ui.label(
                                    RichText::new(msg)
                                        .color(Color32::from_rgb(255, 150, 150))
                                        .size(15.0),
                                );
                            });
                        });
                    }
                    LoadStatus::Idle => {
                        self.tex_cache.clear();
                        painted_generation = state.content_generation;
                        ui.scope_builder(egui::UiBuilder::new().max_rect(canvas_rect), |ui| {
                            ui.centered_and_justified(|ui| {
                                ui.label(
                                    RichText::new(
                                        "Photon Image Viewer — 0.1-dev (Framework Verification)",
                                    )
                                    .color(Color32::GRAY),
                                );
                            });
                        });
                    }
                    LoadStatus::Loading => {
                        ui.scope_builder(egui::UiBuilder::new().max_rect(canvas_rect), |ui| {
                            ui.centered_and_justified(|ui| {
                                ui.label(
                                    RichText::new("Decoding image...").color(Color32::LIGHT_GRAY),
                                );
                            });
                        });
                    }
                }

                self.semantics.push(ViewportSemanticNode {
                    id: "image-viewport".to_owned(),
                    role: "canvas".to_owned(),
                    label: "Image Viewport".to_owned(),
                    rect: Some(canvas_rect),
                    enabled: true,
                    selected: false,
                    visible: true,
                    value: state
                        .image_info
                        .as_ref()
                        .map(|i| format!("{}x{} zoom={:.2}", i.width, i.height, state.zoom)),
                });
            });

        self.frame_id += 1;
        if state.load_status != LoadStatus::Loading {
            self.rendered_revision = state.revision;
        }
        self.rendered_generation = painted_generation;
        self.last_nodes = self.semantics.nodes().to_vec();

        if self.frame_id == 1 {
            let ms = self.milestones.mark_gui_frame_ready();
            tracing::info!(target: "viewer::perf", elapsed_ms = ms, "gui_frame_ready");
        }

        self.fulfill_ui_trees();
        self.process_pending_actions(&ctx);
        self.process_pending_screenshots(&ctx, state.load_status == LoadStatus::Loading);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // Cancel any outstanding debug waiters cleanly on window exit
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

    let mut limits = DecodeLimits::default();
    if let Some(max_dim) = cli.max_dimension {
        limits.max_dimension = max_dim;
        limits.max_pixels = u64::from(max_dim) * u64::from(max_dim);
    }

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

    let host = match StartedViewerHost::start_on(
        rt.handle(),
        HostLaunchConfig {
            profile: cli.profile,
            sandbox_dir: cli.sandbox_dir,
            instance: cli.instance.clone(),
            mode: "gui".to_owned(),
            initial_files: cli.files,
            limits,
            with_stderr_log: !cli.quiet_stderr,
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

    // Wake GUI repaint strictly on state/frame/quit changes (repaint on demand, zero busy-wait!)
    let mut state_watch = host.core.subscribe_state();
    let mut frame_watch = host.frames.subscribe();
    let mut quit_watch = host.quit_rx.clone();
    let wake_on_change = wake_fn;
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
    let app_journal = host.journal.clone();
    let app_state_rx = host.core.subscribe_state();
    let app_frame_rx = host.frames.subscribe();
    let app_quit_rx = host.quit_rx.clone();
    let app_quit_tx = host.quit_tx.clone();
    let app_milestones = host.milestones.clone();
    let app_paths = host.paths.clone();
    let rt_handle = rt.handle().clone();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(format!("{} [{}]", host.identity.display_name, cli.instance))
            .with_app_id(host.identity.app_id.clone())
            .with_inner_size([920.0, 620.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    let gui_res = eframe::run_native(
        "Photon Image Viewer",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            if let Ok(mut g) = egui_ctx_slot.lock() {
                *g = Some(cc.egui_ctx.clone());
            }
            Ok(Box::new(ViewerEguiApp {
                rt_handle,
                core: app_core,
                journal: app_journal,
                state_rx: app_state_rx,
                frame_rx: app_frame_rx,
                quit_rx: app_quit_rx,
                quit_tx: app_quit_tx,
                debug_rx,
                milestones: app_milestones,
                paths: app_paths,
                tex_cache: GenerationTextureCache::new(),
                semantics: SemanticCollector::new(),
                last_nodes: Vec::new(),
                injected_events: Vec::new(),
                pending_screenshots: VecDeque::new(),
                pending_ui_trees: Vec::new(),
                pending_actions: Vec::new(),
                frame_id: 0,
                rendered_revision: 0,
                rendered_generation: 0,
                last_window_size: [920, 620],
                last_ppp: 1.0,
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
