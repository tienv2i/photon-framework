#!/usr/bin/env python3
"""Command wrapper for Photon Framework (L1 + L2) and standalone 6-crate app scaffolding."""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FW_GIT = "https://github.com/tienv2i/photon-framework.git"

L1_CRATES = (
    "fw-protocol",
    "fw-storage",
    "fw-runtime",
    "fw-observe",
    "fw-ipc",
    "fw-cli",
    "fw-shell",
    "fw-automation",
)
L2_CRATES = (
    "comp-image",
    "comp-dir-scan",
    "comp-open",
    "comp-egui-viewport",
    "comp-egui-kit",
)


def run(cmd: list[str], *, cwd: pathlib.Path = ROOT) -> int:
    print("+", " ".join(cmd))
    return subprocess.run(cmd, cwd=cwd, check=False).returncode


def resolve_packages(target: str) -> list[str]:
    t = target.strip().lower()
    if t in ("", "all"):
        return [*L1_CRATES, *L2_CRATES]
    if t == "l1":
        return list(L1_CRATES)
    if t == "l2":
        return list(L2_CRATES)
    all_crates = set(L1_CRATES) | set(L2_CRATES)
    if target in all_crates:
        return [target]
    raise SystemExit(f"unknown target '{target}' (expected: all, l1, l2, or crate name)")


def cmd_list() -> int:
    print(
        json.dumps(
            {
                "framework": "photon-framework",
                "l1_crates": list(L1_CRATES),
                "l2_crates": list(L2_CRATES),
            },
            indent=2,
        )
    )
    return 0


def cmd_build(target: str, release: bool) -> int:
    pkgs = resolve_packages(target)
    cmd = ["cargo", "build"]
    for p in pkgs:
        cmd.extend(["-p", p])
    if release:
        cmd.append("--release")
    return run(cmd)


def cmd_test(target: str, release: bool, extra: list[str]) -> int:
    pkgs = resolve_packages(target)
    cmd = ["cargo", "test"]
    for p in pkgs:
        cmd.extend(["-p", p])
    if release:
        cmd.append("--release")
    if extra:
        cmd.extend(["--", *extra])
    rc = run(cmd)
    if rc != 0:
        return rc
    if "fw-ipc" in pkgs:
        return run(["cargo", "test", "-p", "fw-ipc", "--features", "server"])
    return 0


def cmd_check(target: str) -> int:
    rc = run([sys.executable, "scripts/check_deps.py"])
    if rc != 0:
        return rc
    rc = run(["cargo", "fmt", "--all", "--", "--check"])
    if rc != 0:
        return rc
    pkgs = resolve_packages(target)
    clippy_cmd = ["cargo", "clippy"]
    for p in pkgs:
        clippy_cmd.extend(["-p", p])
    clippy_cmd.extend(["--all-targets", "--", "-D", "warnings"])
    rc = run(clippy_cmd)
    if rc != 0:
        return rc
    return cmd_test(target, release=False, extra=[])


def cmd_dev(target: str) -> int:
    pkgs = resolve_packages(target)
    cmd = ["cargo", "check"]
    for p in pkgs:
        cmd.extend(["-p", p])
    cmd.append("--all-targets")
    rc = run(cmd)
    if rc != 0:
        return rc
    return cmd_test(target, release=False, extra=[])


def write_file(path: pathlib.Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content.lstrip("\n"), encoding="utf-8")


def cmd_new_app(
    slug: str,
    dest: pathlib.Path,
    display_name: str | None,
    app_id: str | None,
    env_prefix: str | None,
    local_fw: pathlib.Path | None,
) -> int:
    if not re.fullmatch(r"[a-z][a-z0-9-]{1,32}", slug):
        raise SystemExit(f"invalid slug '{slug}': expected lowercase kebab-case [a-z][a-z0-9-]+")
    short = slug.replace("-", "_")
    disp = display_name or slug.replace("-", " ").title()
    aid = app_id or f"io.github.tienv2i.Photon.{''.join(w.title() for w in slug.split('-'))}"
    env_pfx = env_prefix or short.upper()

    target_dir = dest.resolve()
    if target_dir.exists() and any(target_dir.iterdir()):
        raise SystemExit(f"destination {target_dir} already exists and is not empty")

    if local_fw is not None:
        fw_base = local_fw.resolve()
        dep_spec = lambda name, sub: f'{{ path = "{fw_base}/crates/framework/{name}"{sub} }}'
        comp_spec = lambda name: f'{{ path = "{fw_base}/crates/components/{name}" }}'
    else:
        dep_spec = lambda _name, sub: f'{{ git = "{FW_GIT}"{sub} }}'
        comp_spec = lambda _name: f'{{ git = "{FW_GIT}" }}'

    write_file(
        target_dir / "Cargo.toml",
        f"""
[workspace]
resolver = "2"
members = [
    "crates/protocol",
    "crates/core",
    "crates/host",
    "crates/headless",
    "crates/cli",
    "crates/gui",
]

[workspace.package]
version = "0.1.0-dev"
edition = "2024"
license = "Apache-2.0"

[workspace.dependencies]
fw-protocol = {dep_spec("fw-protocol", "")}
fw-storage = {dep_spec("fw-storage", "")}
fw-runtime = {dep_spec("fw-runtime", "")}
fw-observe = {dep_spec("fw-observe", ', default-features = false')}
fw-ipc = {dep_spec("fw-ipc", ', default-features = false')}
fw-cli = {dep_spec("fw-cli", "")}
fw-shell = {dep_spec("fw-shell", "")}
comp-egui-kit = {comp_spec("comp-egui-kit")}
comp-egui-viewport = {comp_spec("comp-egui-viewport")}
app-protocol = {{ path = "crates/protocol" }}
app-core = {{ path = "crates/core" }}
app-host = {{ path = "crates/host" }}
clap = {{ version = "4", features = ["derive", "env"] }}
eframe = {{ version = "0.37.0", default-features = false, features = ["glow", "wayland", "x11"] }}
egui = {{ version = "0.37.0", default-features = false }}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"
tokio = {{ version = "1", default-features = false, features = ["rt-multi-thread", "macros", "sync", "net", "io-util", "io-std", "time", "signal", "fs"] }}
""",
    )

    write_file(
        target_dir / "crates/protocol/Cargo.toml",
        """
[package]
name = "app-protocol"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
fw-protocol = { workspace = true }
serde = { workspace = true }
""",
    )
    write_file(
        target_dir / "crates/protocol/src/lib.rs",
        f"""
use fw_protocol::ProtocolCommand;
use serde::{{Deserialize, Serialize}};

pub const APP_SLUG: &str = "{slug}";
pub const APP_ID_BASE: &str = "{aid}";
pub const APP_DISPLAY_NAME: &str = "{disp}";
pub const APP_ENV_PREFIX: &str = "{env_pfx}";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppState {{
    pub revision: u64,
    pub note: String,
}}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum AppCommand {{
    SetNote {{ text: String }},
}}

impl ProtocolCommand for AppCommand {{
    fn command_name(&self) -> &str {{
        match self {{
            Self::SetNote {{ .. }} => "set_note",
        }}
    }}
}}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "query", rename_all = "snake_case")]
pub enum AppQuery {{
    State,
}}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum AppEvent {{
    Updated {{ revision: u64 }},
}}
""",
    )

    write_file(
        target_dir / "crates/core/Cargo.toml",
        """
[package]
name = "app-core"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
app-protocol = { workspace = true }
fw-protocol = { workspace = true }
fw-runtime = { workspace = true }
serde_json = { workspace = true }
""",
    )
    write_file(
        target_dir / "crates/core/src/lib.rs",
        """
use app_protocol::{AppCommand, AppEvent, AppQuery, AppState};
use fw_protocol::{CommandResponse, Envelope, ProtocolError};
use fw_runtime::AppCore;

#[derive(Default)]
pub struct CoreImpl {
    state: AppState,
}

impl AppCore for CoreImpl {
    type State = AppState;
    type Command = AppCommand;
    type Query = AppQuery;
    type Event = AppEvent;
    type Custom = ();

    fn snapshot(&self) -> Self::State {
        self.state.clone()
    }

    fn revision(&self) -> u64 {
        self.state.revision
    }

    fn dispatch(&mut self, envelope: Envelope<Self::Command>) -> CommandResponse {
        match envelope.command {
            AppCommand::SetNote { text } => {
                self.state.note = text;
                self.state.revision += 1;
                CommandResponse::completed(envelope.id, self.state.revision)
            }
        }
    }

    fn query(&self, query: Self::Query) -> Result<serde_json::Value, ProtocolError> {
        match query {
            AppQuery::State => serde_json::to_value(&self.state)
                .map_err(|e| ProtocolError::new("encode_error", e.to_string())),
        }
    }
}
""",
    )

    write_file(
        target_dir / "crates/host/Cargo.toml",
        """
[package]
name = "app-host"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
app-core = { workspace = true }
app-protocol = { workspace = true }
fw-ipc = { workspace = true, features = ["server"] }
fw-observe = { workspace = true, features = ["router", "subscriber"] }
fw-runtime = { workspace = true }
fw-shell = { workspace = true }
fw-storage = { workspace = true }
tokio = { workspace = true }
""",
    )
    write_file(
        target_dir / "crates/host/src/lib.rs",
        """
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use app_core::CoreImpl;
use app_protocol::{
    APP_DISPLAY_NAME, APP_ENV_PREFIX, APP_ID_BASE, APP_SLUG, AppCommand, AppEvent, AppQuery,
};
use fw_ipc::server::{IpcServerControl, bind_socket, serve_with_control};
use fw_observe::{DebugRouter, DiagnosticsReport, InstanceStatusReport, MilestoneTracker};
use fw_runtime::{CoreHandle, CoreRuntime, RuntimeOptions};
use fw_shell::{InstanceRecord, InstanceRegistrationGuard, LaunchLock, acquire_launch_lock, register_instance};
use fw_storage::{AppBranding, AppIdentity, AppPaths, Profile};
use tokio::sync::watch;

pub struct StartedHost {
    pub identity: AppIdentity,
    pub paths: AppPaths,
    pub core: CoreHandle<CoreImpl>,
    pub quit_tx: watch::Sender<bool>,
    pub quit_rx: watch::Receiver<bool>,
    _lock: LaunchLock,
    _reg: InstanceRegistrationGuard,
}

pub fn default_identity(profile: Option<&str>, sandbox_dir: Option<PathBuf>, instance: Option<&str>) -> Result<(AppIdentity, AppPaths), String> {
    let branding = AppBranding::simple(APP_SLUG, APP_ID_BASE, APP_DISPLAY_NAME, APP_ENV_PREFIX);
    let prof = Profile::resolve(profile, sandbox_dir, &branding.env_prefix)?;
    let id = AppIdentity::new(branding, prof, instance, env!("CARGO_PKG_VERSION"), 1)?;
    let paths = AppPaths::for_identity(&id);
    Ok((id, paths))
}

pub fn start_host(
    rt: &tokio::runtime::Handle,
    identity: AppIdentity,
    paths: AppPaths,
    mode: &str,
    debug_router: DebugRouter,
) -> Result<StartedHost, String> {
    paths.ensure_runtime_dirs().map_err(|e| e.to_string())?;
    let lock = acquire_launch_lock(&paths.socket_path, Duration::from_secs(2)).map_err(|e| e.to_string())?;
    let core = CoreRuntime::spawn_on(rt, CoreImpl::default(), RuntimeOptions::default());
    let milestones = Arc::new(MilestoneTracker::new());
    milestones.mark_core_ready();
    let rec = InstanceRecord::for_identity(&identity, &paths, mode);
    let reg = register_instance(&paths, &rec).map_err(|e| e.to_string())?;
    let (quit_tx, quit_rx) = watch::channel(false);
    let listener = rt.block_on(bind_socket(&paths.socket_path)).map_err(|e| e.to_string())?;
    milestones.mark_control_ready();

    let id_clone = identity.clone();
    let mode_s = mode.to_owned();
    let core_c = core.clone();
    let caps = debug_router.capabilities().clone();
    let ms = milestones.clone();
    let paths_c = paths.clone();
    let build_status = Arc::new(move || InstanceStatusReport {
        app_id: id_clone.app_id.clone(),
        display_name: id_clone.display_name.clone(),
        profile: id_clone.profile.as_str().to_owned(),
        instance_id: id_clone.instance_id.clone(),
        mode: mode_s.clone(),
        pid: std::process::id(),
        version: id_clone.version.clone(),
        protocol_version: 1,
        boot_id: "boot-1".to_owned(),
        revision: core_c.latest_snapshot().revision,
        content_generation: 0,
        shutting_down: false,
        readiness: ms.snapshot(),
        capabilities: caps.clone(),
    });
    let st_fn = build_status.clone();
    let ctl = IpcServerControl::<CoreImpl> {
        core: core.clone(),
        debug_router,
        build_status,
        build_diagnostics: Arc::new(move || DiagnosticsReport {
            status: st_fn(),
            recent_errors: Vec::new(),
            journal_path: None,
            log_dir: paths_c.log_dir.to_string_lossy().into_owned(),
            screenshot_dir: paths_c.screenshot_dir.to_string_lossy().into_owned(),
        }),
        on_dispatch_done: None,
        export_journal: Arc::new(|| Ok(Vec::new())),
        quit_tx: quit_tx.clone(),
    };
    let _: tokio::task::JoinHandle<std::io::Result<()>> = rt.spawn(serve_with_control::<CoreImpl>(listener, ctl));
    let _ = (PhantomData::<(AppCommand, AppEvent, AppQuery)>,);
    Ok(StartedHost {
        identity,
        paths,
        core,
        quit_tx,
        quit_rx,
        _lock: lock,
        _reg: reg,
    })
}
use std::marker::PhantomData;
""",
    )

    write_file(
        target_dir / "crates/headless/Cargo.toml",
        f"""
[package]
name = "app-headless"
version.workspace = true
edition.workspace = true
license.workspace = true

[[bin]]
name = "{slug}-headless"
path = "src/main.rs"

[dependencies]
app-host = {{ workspace = true }}
clap = {{ workspace = true }}
fw-observe = {{ workspace = true, features = ["router"] }}
tokio = {{ workspace = true }}
""",
    )
    write_file(
        target_dir / "crates/headless/src/main.rs",
        """
use std::path::PathBuf;
use std::process::ExitCode;

use app_host::{default_identity, start_host};
use clap::Parser;
use fw_observe::DebugRouter;

#[derive(Parser)]
struct Cli {
    #[arg(long)]
    profile: Option<String>,
    #[arg(long)]
    sandbox_dir: Option<PathBuf>,
    #[arg(long)]
    instance: Option<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    let (id, paths) = default_identity(cli.profile.as_deref(), cli.sandbox_dir, cli.instance.as_deref()).unwrap();
    let mut host = start_host(rt.handle(), id, paths, "headless", DebugRouter::headless()).unwrap();
    rt.block_on(async move {
        let _ = host.quit_rx.changed().await;
    });
    ExitCode::SUCCESS
}
""",
    )

    write_file(
        target_dir / "crates/cli/Cargo.toml",
        f"""
[package]
name = "app-cli"
version.workspace = true
edition.workspace = true
license.workspace = true

[[bin]]
name = "{slug}ctl"
path = "src/main.rs"

[dependencies]
app-protocol = {{ workspace = true }}
clap = {{ workspace = true }}
fw-cli = {{ workspace = true }}
fw-ipc = {{ workspace = true, features = ["client"] }}
fw-observe = {{ workspace = true }}
fw-storage = {{ workspace = true }}
serde_json = {{ workspace = true }}
tokio = {{ workspace = true }}
""",
    )
    write_file(
        target_dir / "crates/cli/src/main.rs",
        """
use std::path::PathBuf;
use std::process::ExitCode;

use app_protocol::{APP_DISPLAY_NAME, APP_ENV_PREFIX, APP_ID_BASE, APP_SLUG, AppCommand, AppEvent, AppQuery};
use clap::{Parser, Subcommand};
use fw_cli::{next_req_id, print_ipc_response, print_json};
use fw_ipc::{IpcRequest, send_once};
use fw_observe::{DebugRequest, ResizeUnit, WindowControlAction, WindowControlRequest, WindowResizeRequest};
use fw_storage::{AppBranding, AppIdentity, AppPaths, Profile};

#[derive(Parser)]
struct Cli {
    #[arg(long)]
    profile: Option<String>,
    #[arg(long)]
    sandbox_dir: Option<PathBuf>,
    #[arg(long)]
    instance: Option<String>,
    #[arg(long)]
    pretty: bool,
    #[command(subcommand)]
    cmd: SubCmd,
}

#[derive(Subcommand)]
enum SubCmd {
    Status,
    Resize { #[arg(long)] width: u32, #[arg(long)] height: u32 },
    WakeUp,
    Restore,
    Quit,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let branding = AppBranding::simple(APP_SLUG, APP_ID_BASE, APP_DISPLAY_NAME, APP_ENV_PREFIX);
    let prof = Profile::resolve(cli.profile.as_deref(), cli.sandbox_dir, &branding.env_prefix).unwrap();
    let id = AppIdentity::new(branding, prof, cli.instance.as_deref(), env!("CARGO_PKG_VERSION"), 1).unwrap();
    let paths = AppPaths::for_identity(&id);
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let req: IpcRequest<AppCommand, AppQuery> = match cli.cmd {
        SubCmd::Status => IpcRequest::Status,
        SubCmd::Resize { width, height } => IpcRequest::Debug {
            request: DebugRequest::ResizeWindow(WindowResizeRequest {
                request_id: next_req_id("resize"),
                width,
                height,
                unit: ResizeUnit::Px,
                unmaximize: true,
                allow_below_min: false,
                timeout_ms: 3000,
            }),
        },
        SubCmd::WakeUp => IpcRequest::Debug {
            request: DebugRequest::WindowControl(WindowControlRequest {
                request_id: next_req_id("wake"),
                action: WindowControlAction::WakeUp,
                activation_token: None,
                timeout_ms: 3000,
            }),
        },
        SubCmd::Restore => IpcRequest::Debug {
            request: DebugRequest::WindowControl(WindowControlRequest {
                request_id: next_req_id("restore"),
                action: WindowControlAction::Restore,
                activation_token: None,
                timeout_ms: 3000,
            }),
        },
        SubCmd::Quit => IpcRequest::Quit,
    };
    match rt.block_on(send_once::<AppCommand, AppQuery, AppEvent>(&paths.socket_path, &req)) {
        Ok(resp) => {
            let _ = print_ipc_response(&resp, cli.pretty);
            ExitCode::SUCCESS
        }
        Err(err) => {
            print_json(&serde_json::json!({ "ok": false, "error": err }), cli.pretty);
            ExitCode::FAILURE
        }
    }
}
""",
    )

    write_file(
        target_dir / "crates/gui/Cargo.toml",
        f"""
[package]
name = "app-gui"
version.workspace = true
edition.workspace = true
license.workspace = true

[[bin]]
name = "{slug}"
path = "src/main.rs"

[dependencies]
app-core = {{ workspace = true }}
app-host = {{ workspace = true }}
app-protocol = {{ workspace = true }}
clap = {{ workspace = true }}
comp-egui-kit = {{ workspace = true }}
comp-egui-viewport = {{ workspace = true }}
eframe = {{ workspace = true }}
egui = {{ workspace = true }}
fw-observe = {{ workspace = true, features = ["router"] }}
fw-protocol = {{ workspace = true }}
tokio = {{ workspace = true }}
""",
    )
    write_file(
        target_dir / "crates/gui/src/main.rs",
        """
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use app_host::{default_identity, start_host};
use app_protocol::APP_DISPLAY_NAME;
use clap::Parser;
use comp_egui_kit::{ThemeController, ThemeMode, install_builtin_noto};
use comp_egui_viewport::{
    WindowCommandController, WindowCommandOutcome, WindowCommandSpec, WindowControlKind,
    WindowResizeSpec, WindowResizeUnit,
};
use eframe::egui;
use fw_observe::{DebugRouter, GuiDebugCommand, GuiDebugReceiver, ResizeUnit, WindowControlAction, WindowGeometryReport};
use fw_protocol::{ERR_UNSUPPORTED, ProtocolError};
use tokio::sync::oneshot;

#[derive(Parser)]
struct Cli {
    #[arg(long)]
    profile: Option<String>,
    #[arg(long)]
    sandbox_dir: Option<PathBuf>,
    #[arg(long)]
    instance: Option<String>,
}

struct AppUi {
    debug_rx: GuiDebugReceiver,
    theme_ctl: ThemeController,
    window_ctl: WindowCommandController,
    pending_win: Option<(String, oneshot::Sender<Result<WindowGeometryReport, ProtocolError>>)>,
}

impl AppUi {
    fn drain_debug(&mut self, ctx: &egui::Context) {
        while let Ok(cmd) = self.debug_rx.try_recv() {
            match cmd {
                GuiDebugCommand::ResizeWindow { request, reply } => {
                    let spec = WindowCommandSpec::Resize(WindowResizeSpec {
                        width: request.width,
                        height: request.height,
                        unit: match request.unit {
                            ResizeUnit::Px => WindowResizeUnit::PhysicalPx,
                            ResizeUnit::Pt => WindowResizeUnit::LogicalPt,
                        },
                        unmaximize: request.unmaximize,
                        allow_below_min: request.allow_below_min,
                        min_inner_size_pt: [480.0, 320.0],
                        timeout: Duration::from_millis(request.timeout_ms),
                    });
                    if let Some(WindowCommandOutcome::Failed { code, message }) = self.window_ctl.enqueue(spec) {
                        let _ = reply.send(Err(ProtocolError::new(code, message)));
                    } else {
                        self.pending_win = Some((request.request_id, reply));
                        ctx.request_repaint();
                    }
                }
                GuiDebugCommand::WindowControl { request, reply } => {
                    let spec = WindowCommandSpec::Control {
                        kind: match request.action {
                            WindowControlAction::WakeUp => WindowControlKind::WakeUp,
                            WindowControlAction::Restore => WindowControlKind::Restore,
                            WindowControlAction::Unmaximize => WindowControlKind::Unmaximize,
                            WindowControlAction::Maximize => WindowControlKind::Maximize,
                            WindowControlAction::Minimize => WindowControlKind::Minimize,
                        },
                        timeout: Duration::from_millis(request.timeout_ms),
                    };
                    if let Some(WindowCommandOutcome::Failed { code, message }) = self.window_ctl.enqueue(spec) {
                        let _ = reply.send(Err(ProtocolError::new(code, message)));
                    } else {
                        self.pending_win = Some((request.request_id, reply));
                        ctx.request_repaint();
                    }
                }
                GuiDebugCommand::CaptureScreenshot { reply, .. } => {
                    let _ = reply.send(Err(ProtocolError::new(ERR_UNSUPPORTED, "not wired in starter")));
                }
                GuiDebugCommand::CaptureUiTree { reply } => {
                    let _ = reply.send(Err(ProtocolError::new(ERR_UNSUPPORTED, "not wired in starter")));
                }
                GuiDebugCommand::PerformAction { reply, .. } => {
                    let _ = reply.send(Err(ProtocolError::new(ERR_UNSUPPORTED, "not wired in starter")));
                }
            }
        }
    }
}

impl eframe::App for AppUi {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.theme_ctl.sync(&ctx, ThemeMode::Dark, 1.0, &egui::FontFamily::Proportional);
        self.drain_debug(&ctx);
        if let Some(outcome) = self.window_ctl.step(&ctx)
            && let Some((request_id, reply)) = self.pending_win.take()
        {
            match outcome {
                WindowCommandOutcome::Completed(s) => {
                    let _ = reply.send(Ok(WindowGeometryReport {
                        request_id,
                        window_id: "main".to_owned(),
                        width_px: s.width_px,
                        height_px: s.height_px,
                        width_pt: s.width_pt,
                        height_pt: s.height_pt,
                        pixels_per_point: s.pixels_per_point,
                        visible: s.visible,
                        minimized: s.minimized,
                        maximized: s.maximized,
                        fullscreen: s.fullscreen,
                        focused: s.focused,
                        elapsed_ms: s.elapsed_ms,
                    }));
                }
                WindowCommandOutcome::Failed { code, message } => {
                    let _ = reply.send(Err(ProtocolError::new(code, message)));
                }
            }
        }
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading(APP_DISPLAY_NAME);
        });
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    let (id, paths) = default_identity(cli.profile.as_deref(), cli.sandbox_dir, cli.instance.as_deref()).unwrap();
    let (router, rx) = DebugRouter::with_gui_channel(16, None);
    let _host = start_host(rt.handle(), id, paths, "gui", router).unwrap();
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        APP_DISPLAY_NAME,
        opts,
        Box::new(|cc| {
            install_builtin_noto(&cc.egui_ctx);
            Ok(Box::new(AppUi {
                debug_rx: rx,
                theme_ctl: ThemeController::default(),
                window_ctl: WindowCommandController::new(),
                pending_win: None,
            }))
        }),
    );
    ExitCode::SUCCESS
}
""",
    )

    print(f"Scaffolded new 6-crate Photon app '{slug}' at {target_dir}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Command wrapper for photon-framework (L1 + L2).")
    sub = parser.add_subparsers(dest="action", required=True)
    sub.add_parser("list", help="List L1 and L2 crates")

    for name in ("build", "check", "dev"):
        p = sub.add_parser(name)
        p.add_argument("target", nargs="?", default="all", help="all | l1 | l2 | <crate>")
        if name == "build":
            p.add_argument("--release", action="store_true")

    pt = sub.add_parser("test")
    pt.add_argument("target", nargs="?", default="all", help="all | l1 | l2 | <crate>")
    pt.add_argument("--release", action="store_true")
    pt.add_argument("extra", nargs=argparse.REMAINDER)

    pn = sub.add_parser("new-app", help="Scaffold a standalone 6-crate app using photon-framework")
    pn.add_argument("slug", help="App binary/slug name (e.g. my-photo-tool)")
    pn.add_argument("--dest", type=pathlib.Path, required=True, help="Output directory")
    pn.add_argument("--display-name", default=None)
    pn.add_argument("--app-id", default=None)
    pn.add_argument("--env-prefix", default=None)
    pn.add_argument("--local-framework", type=pathlib.Path, default=None)

    args = parser.parse_args()
    if args.action == "list":
        return cmd_list()
    if args.action == "build":
        return cmd_build(args.target, args.release)
    if args.action == "test":
        extra = [a for a in args.extra if a != "--"]
        return cmd_test(args.target, args.release, extra)
    if args.action == "check":
        return cmd_check(args.target)
    if args.action == "dev":
        return cmd_dev(args.target)
    if args.action == "new-app":
        return cmd_new_app(
            args.slug,
            args.dest,
            args.display_name,
            args.app_id,
            args.env_prefix,
            args.local_framework,
        )
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
