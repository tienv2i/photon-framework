//! Lightweight CLI & MCP stdio controller (`photon-image-viewerctl`) for
//! controlling either `photon-image-viewer` (GUI) or `photon-image-viewer-headless`.
//!
//! Zero GUI, image decoder, or actor runtime dependencies.

use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use clap::{Parser, Subcommand, ValueEnum};
use fw_automation::{parse_scenario, run_scenario_over_ipc};
use fw_cli::{
    McpServerConfig, McpToolDef, mcp_ipc_result, mcp_text_result, next_req_id, print_ipc_response,
    print_json, serve_mcp_stdio,
};
use fw_ipc::{IpcRequest, IpcResponse, send_once_timeout};
use fw_observe::{DebugRequest, DebugResponse, GuiActionRequest, ScreenshotRequest};
use fw_protocol::{ClientKind, Envelope, PROTOCOL_VERSION, ProtocolError};
use fw_storage::{AppBranding, AppIdentity, AppPaths, Profile, write_bytes_atomically};
use serde_json::{Value, json};
use viewer_protocol::{
    VIEWER_APP_ID_BASE, VIEWER_APP_SLUG, VIEWER_DISPLAY_NAME, VIEWER_ENV_PREFIX, ViewerCommand,
    ViewerEvent, ViewerQuery,
};

const VIEWER_LOG_PREFIX: &str = "viewer.jsonl";

#[derive(Debug, Parser)]
#[command(
    name = "photon-image-viewerctl",
    version,
    about = "CLI & MCP controller for Photon Image Viewer (framework stage)"
)]
struct Cli {
    #[arg(long)]
    profile: Option<String>,

    #[arg(long)]
    sandbox_dir: Option<PathBuf>,

    #[arg(long, default_value = "default")]
    instance: String,

    #[arg(long, default_value_t = 5_000)]
    timeout_ms: u64,

    #[arg(long)]
    expected_revision: Option<u64>,

    #[arg(long)]
    idempotency_key: Option<String>,

    #[arg(long)]
    pretty: bool,

    #[command(subcommand)]
    command: SubCmd,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum QueryTarget {
    State,
    NormalizedState,
    Schema,
}

#[derive(Debug, Subcommand)]
enum SubCmd {
    /// Query instance readiness, mode, PID, and revision
    Status,
    /// Query instance capability flags
    Capabilities,
    /// Query domain state or protocol schemas
    Query {
        #[arg(default_value = "state")]
        target: QueryTarget,
    },
    /// Open one or more image files
    Open {
        #[arg(required = true)]
        paths: Vec<String>,
    },
    /// Advance to next image in playlist
    Next,
    /// Move to previous image in playlist
    Previous,
    /// Set logical zoom factor (e.g. 1.5)
    Zoom { zoom: f32 },
    /// Pan viewport by delta pixels
    Pan {
        #[arg(long, allow_hyphen_values = true)]
        dx: f32,
        #[arg(long, allow_hyphen_values = true)]
        dy: f32,
    },
    /// Reset fit/zoom/pan to defaults
    ResetView,
    /// Debug & inspection operations (screenshot, ui-tree, inspect, action)
    Debug {
        #[command(subcommand)]
        sub: DebugSub,
    },
    /// Read structured JSONL log lines from instance log directory
    Logs {
        #[arg(long, default_value_t = 50)]
        last: usize,
        #[arg(long)]
        request_id: Option<String>,
    },
    /// Inspect startup milestones or request trace
    Trace {
        #[command(subcommand)]
        sub: TraceSub,
    },
    /// Export or replay command journals
    Journal {
        #[command(subcommand)]
        sub: JournalSub,
    },
    /// Run JSON/JSONL automation scenarios over IPC
    Automation {
        #[command(subcommand)]
        sub: AutomationSub,
    },
    /// Run MCP JSON-RPC 2.0 server over stdio bridged to the running instance
    Mcp,
    /// Request clean cooperative shutdown of the running instance
    Quit,
}

#[derive(Debug, Subcommand)]
enum DebugSub {
    Screenshot {
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        min_revision: Option<u64>,
        #[arg(long)]
        min_generation: Option<u64>,
        #[arg(long)]
        timeout_ms: Option<u64>,
    },
    UiTree {
        #[arg(long)]
        timeout_ms: Option<u64>,
    },
    Inspect,
    Action {
        #[arg(long)]
        target_id: String,
        #[arg(long, default_value = "click")]
        action: String,
        #[arg(long)]
        timeout_ms: Option<u64>,
    },
}

#[derive(Debug, Subcommand)]
enum TraceSub {
    Startup,
    Request {
        #[arg(long)]
        id: String,
    },
}

#[derive(Debug, Subcommand)]
enum JournalSub {
    Export {
        #[arg(long)]
        output: PathBuf,
    },
    Replay {
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        stop_on_error: bool,
    },
}

#[derive(Debug, Subcommand)]
enum AutomationSub {
    Run { scenario: PathBuf },
}

type Req = IpcRequest<ViewerCommand, ViewerQuery>;
type Resp = IpcResponse<ViewerEvent>;

fn resolve_paths(cli: &Cli) -> Result<AppPaths, String> {
    let branding = AppBranding::simple(
        VIEWER_APP_SLUG,
        VIEWER_APP_ID_BASE,
        VIEWER_DISPLAY_NAME,
        VIEWER_ENV_PREFIX,
    );
    let profile = Profile::resolve(
        cli.profile.as_deref(),
        cli.sandbox_dir.clone(),
        &branding.env_prefix,
    )?;
    let identity = AppIdentity::new(
        branding,
        profile,
        Some(&cli.instance),
        env!("CARGO_PKG_VERSION"),
        PROTOCOL_VERSION,
    )?;
    Ok(AppPaths::for_identity(&identity))
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let compact = !cli.pretty;
    let paths = match resolve_paths(&cli) {
        Ok(p) => p,
        Err(err) => {
            print_json(
                &serde_json::to_value(ProtocolError::new("invalid_identity", err))
                    .unwrap_or_default(),
                compact,
            );
            return ExitCode::FAILURE;
        }
    };

    if let Err(err) = run(&cli, &paths, compact).await {
        let _ = err;
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

async fn send_req(socket: &Path, req: &Req, timeout_ms: u64) -> Result<Resp, String> {
    let total = Duration::from_millis(timeout_ms.clamp(50, 60_000));
    let connect = total.min(Duration::from_secs(2));
    send_once_timeout(socket, req, connect, total).await
}

fn emit_client_err(code: &str, message: String, compact: bool) -> String {
    print_json(
        &serde_json::to_value(ProtocolError::new(code, &message)).unwrap_or_default(),
        compact,
    );
    message
}

async fn dispatch_cmd(
    cli: &Cli,
    socket: &Path,
    cmd: ViewerCommand,
    compact: bool,
) -> Result<(), String> {
    let mut env = Envelope::new(next_req_id("cli"), ClientKind::Cli, cmd);
    env.expected_revision = cli.expected_revision;
    env.idempotency_key = cli.idempotency_key.clone();
    let resp = send_req(socket, &Req::Dispatch { envelope: env }, cli.timeout_ms)
        .await
        .map_err(|e| emit_client_err("ipc_error", e, compact))?;
    print_ipc_response(&resp, compact)
}

async fn run(cli: &Cli, paths: &AppPaths, compact: bool) -> Result<(), String> {
    let socket = &paths.socket_path;
    match &cli.command {
        SubCmd::Status => {
            let resp = send_req(socket, &Req::Status, cli.timeout_ms)
                .await
                .map_err(|e| emit_client_err("ipc_error", e, compact))?;
            print_ipc_response(&resp, compact)
        }
        SubCmd::Capabilities => {
            let resp = send_req(socket, &Req::Capabilities, cli.timeout_ms)
                .await
                .map_err(|e| emit_client_err("ipc_error", e, compact))?;
            print_ipc_response(&resp, compact)
        }
        SubCmd::Query { target } => {
            let query = match target {
                QueryTarget::State => ViewerQuery::State,
                QueryTarget::NormalizedState => ViewerQuery::NormalizedState,
                QueryTarget::Schema => ViewerQuery::Schema,
            };
            let resp = send_req(socket, &Req::Query { query }, cli.timeout_ms)
                .await
                .map_err(|e| emit_client_err("ipc_error", e, compact))?;
            print_ipc_response(&resp, compact)
        }
        SubCmd::Open { paths: files } => {
            let cmd = if files.len() == 1 {
                ViewerCommand::Open {
                    path: files[0].clone(),
                }
            } else {
                ViewerCommand::OpenFiles {
                    paths: files.clone(),
                }
            };
            dispatch_cmd(cli, socket, cmd, compact).await
        }
        SubCmd::Next => dispatch_cmd(cli, socket, ViewerCommand::Next, compact).await,
        SubCmd::Previous => dispatch_cmd(cli, socket, ViewerCommand::Previous, compact).await,
        SubCmd::Zoom { zoom } => {
            dispatch_cmd(cli, socket, ViewerCommand::SetZoom { zoom: *zoom }, compact).await
        }
        SubCmd::Pan { dx, dy } => {
            dispatch_cmd(
                cli,
                socket,
                ViewerCommand::PanBy { dx: *dx, dy: *dy },
                compact,
            )
            .await
        }
        SubCmd::ResetView => dispatch_cmd(cli, socket, ViewerCommand::ResetView, compact).await,
        SubCmd::Debug { sub } => match sub {
            DebugSub::Screenshot {
                output,
                min_revision,
                min_generation,
                timeout_ms,
            } => {
                let req_timeout = timeout_ms.unwrap_or(cli.timeout_ms);
                let req = ScreenshotRequest {
                    request_id: next_req_id("shot"),
                    target_window: None,
                    min_revision: *min_revision,
                    min_generation: *min_generation,
                    timeout_ms: req_timeout,
                };
                let resp = send_req(
                    socket,
                    &Req::Debug {
                        request: DebugRequest::Screenshot(req),
                    },
                    req_timeout.saturating_add(1_000),
                )
                .await
                .map_err(|e| emit_client_err("ipc_error", e, compact))?;

                if let IpcResponse::Debug {
                    response: DebugResponse::Screenshot(artifact),
                } = &resp
                    && let Some(out_path) = output
                {
                    let bytes = fs::read(&artifact.artifact_path).map_err(|e| {
                        emit_client_err("artifact_read_error", e.to_string(), compact)
                    })?;
                    write_bytes_atomically(&bytes, out_path).map_err(|e| {
                        emit_client_err("artifact_write_error", e.to_string(), compact)
                    })?;
                    let mut v = serde_json::to_value(artifact).unwrap_or_default();
                    v["copied_to"] = Value::String(out_path.to_string_lossy().into_owned());
                    print_json(&v, compact);
                    return Ok(());
                }
                print_ipc_response(&resp, compact)
            }
            DebugSub::UiTree { timeout_ms } => {
                let req_timeout = timeout_ms.unwrap_or(cli.timeout_ms);
                let resp = send_req(
                    socket,
                    &Req::Debug {
                        request: DebugRequest::UiTree {
                            timeout_ms: req_timeout,
                        },
                    },
                    req_timeout.saturating_add(1_000),
                )
                .await
                .map_err(|e| emit_client_err("ipc_error", e, compact))?;
                print_ipc_response(&resp, compact)
            }
            DebugSub::Inspect => {
                let resp = send_req(
                    socket,
                    &Req::Debug {
                        request: DebugRequest::Inspect,
                    },
                    cli.timeout_ms,
                )
                .await
                .map_err(|e| emit_client_err("ipc_error", e, compact))?;
                print_ipc_response(&resp, compact)
            }
            DebugSub::Action {
                target_id,
                action,
                timeout_ms,
            } => {
                let req_timeout = timeout_ms.unwrap_or(cli.timeout_ms);
                let resp = send_req(
                    socket,
                    &Req::Debug {
                        request: DebugRequest::GuiAction(GuiActionRequest {
                            request_id: next_req_id("act"),
                            target_id: target_id.clone(),
                            action: action.clone(),
                            timeout_ms: req_timeout,
                        }),
                    },
                    req_timeout.saturating_add(1_000),
                )
                .await
                .map_err(|e| emit_client_err("ipc_error", e, compact))?;
                print_ipc_response(&resp, compact)
            }
        },
        SubCmd::Logs { last, request_id } => {
            let entries = read_jsonl_logs(
                &paths.log_dir,
                VIEWER_LOG_PREFIX,
                Some(*last),
                request_id.as_deref(),
            )
            .map_err(|e| emit_client_err("log_read_error", e.to_string(), compact))?;
            print_json(
                &json!({ "count": entries.len(), "entries": entries }),
                compact,
            );
            Ok(())
        }
        SubCmd::Trace { sub } => match sub {
            TraceSub::Startup => {
                let resp = send_req(socket, &Req::Status, cli.timeout_ms)
                    .await
                    .map_err(|e| emit_client_err("ipc_error", e, compact))?;
                if let IpcResponse::Status { status } = resp {
                    print_json(
                        &json!({
                            "app_id": status.app_id,
                            "instance_id": status.instance_id,
                            "mode": status.mode,
                            "boot_id": status.boot_id,
                            "readiness": status.readiness,
                        }),
                        compact,
                    );
                    Ok(())
                } else {
                    print_ipc_response(&resp, compact)
                }
            }
            TraceSub::Request { id } => {
                let entries =
                    read_jsonl_logs(&paths.log_dir, VIEWER_LOG_PREFIX, None, Some(id.as_str()))
                        .map_err(|e| emit_client_err("log_read_error", e.to_string(), compact))?;
                print_json(
                    &json!({ "request_id": id, "count": entries.len(), "entries": entries }),
                    compact,
                );
                Ok(())
            }
        },
        SubCmd::Journal { sub } => match sub {
            JournalSub::Export { output } => {
                // Export either from live IPC instance or directly from instance journal file if stopped.
                let lines: Vec<String> =
                    match send_req(socket, &Req::JournalExport, cli.timeout_ms).await {
                        Ok(IpcResponse::JournalRecords { records }) => records
                            .iter()
                            .filter_map(|v| serde_json::to_string(v).ok())
                            .collect(),
                        _ => {
                            let jf = paths.journal_file();
                            if !jf.is_file() {
                                Vec::new()
                            } else {
                                let content = fs::read_to_string(&jf).map_err(|e| {
                                    emit_client_err("journal_read_error", e.to_string(), compact)
                                })?;
                                content
                                    .lines()
                                    .filter(|l| !l.trim().is_empty())
                                    .map(str::to_owned)
                                    .collect()
                            }
                        }
                    };
                let mut payload = lines.join("\n");
                if !payload.is_empty() {
                    payload.push('\n');
                }
                write_bytes_atomically(payload.as_bytes(), output)
                    .map_err(|e| emit_client_err("journal_write_error", e.to_string(), compact))?;
                print_json(
                    &json!({
                        "ok": true,
                        "records": lines.len(),
                        "output": output.to_string_lossy(),
                    }),
                    compact,
                );
                Ok(())
            }
            JournalSub::Replay {
                input,
                stop_on_error,
            } => {
                let exe = find_headless_binary();
                let mut cmd = std::process::Command::new(&exe);
                cmd.arg("--replay").arg(input).arg("--quiet-stderr");
                if *stop_on_error {
                    cmd.arg("--stop-on-error");
                }
                let out = cmd.output().map_err(|e| {
                    emit_client_err(
                        "replay_runner_unavailable",
                        format!("cannot invoke {}: {e}", exe.display()),
                        compact,
                    )
                })?;
                if let Ok(val) = serde_json::from_slice::<Value>(&out.stdout) {
                    print_json(&val, compact);
                } else {
                    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
                    return Err(emit_client_err("replay_failed", stderr, compact));
                }
                if out.status.success() {
                    Ok(())
                } else {
                    Err("replay reported divergences or failure".to_owned())
                }
            }
        },
        SubCmd::Automation { sub } => match sub {
            AutomationSub::Run { scenario } => {
                let raw = fs::read_to_string(scenario)
                    .map_err(|e| emit_client_err("scenario_read_error", e.to_string(), compact))?;
                let parsed = parse_scenario::<ViewerCommand, ViewerQuery>(&raw)
                    .map_err(|e| emit_client_err("scenario_parse_error", e, compact))?;
                let report = run_scenario_over_ipc::<ViewerCommand, ViewerQuery, ViewerEvent>(
                    socket, &parsed,
                )
                .await;
                let ok = report.ok;
                print_json(&serde_json::to_value(report).unwrap_or_default(), compact);
                if ok {
                    Ok(())
                } else {
                    Err("scenario failed".to_owned())
                }
            }
        },
        SubCmd::Mcp => run_mcp_bridge(socket.to_path_buf(), cli.timeout_ms).await,
        SubCmd::Quit => {
            let resp = send_req(socket, &Req::Quit, cli.timeout_ms)
                .await
                .map_err(|e| emit_client_err("ipc_error", e, compact))?;
            print_ipc_response(&resp, compact)
        }
    }
}

fn find_headless_binary() -> PathBuf {
    if let Ok(cur) = std::env::current_exe()
        && let Some(dir) = cur.parent()
    {
        let sibling = dir.join("photon-image-viewer-headless");
        if sibling.is_file() {
            return sibling;
        }
    }
    PathBuf::from("photon-image-viewer-headless")
}

fn read_jsonl_logs(
    log_dir: &Path,
    prefix: &str,
    last: Option<usize>,
    request_id: Option<&str>,
) -> std::io::Result<Vec<Value>> {
    if !log_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut files: Vec<PathBuf> = fs::read_dir(log_dir)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(prefix))
        })
        .collect();
    files.sort();
    let Some(latest) = files.pop() else {
        return Ok(Vec::new());
    };
    let reader = BufReader::new(File::open(latest)?);
    let mut entries = Vec::new();
    for line in reader.lines().map_while(Result::ok) {
        if line.trim().is_empty() {
            continue;
        }
        if let Some(req) = request_id
            && !line.contains(req)
        {
            continue;
        }
        if let Ok(v) = serde_json::from_str::<Value>(&line) {
            entries.push(v);
        }
    }
    if let Some(limit) = last
        && entries.len() > limit
    {
        entries = entries.split_off(entries.len() - limit);
    }
    Ok(entries)
}

async fn run_mcp_bridge(socket: PathBuf, timeout_ms: u64) -> Result<(), String> {
    let tools = vec![
        McpToolDef {
            name: "viewer_status".to_owned(),
            description: "Query instance readiness, mode, revision, and capabilities".to_owned(),
            input_schema: json!({ "type": "object", "properties": {} }),
        },
        McpToolDef {
            name: "viewer_capabilities".to_owned(),
            description: "Return CapabilitySet of the attached viewer instance".to_owned(),
            input_schema: json!({ "type": "object", "properties": {} }),
        },
        McpToolDef {
            name: "viewer_query".to_owned(),
            description: "Query domain state or normalized state".to_owned(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "target": { "type": "string", "enum": ["state", "normalized_state", "schema"] }
                }
            }),
        },
        McpToolDef {
            name: "viewer_dispatch".to_owned(),
            description: "Dispatch a typed ViewerCommand envelope".to_owned(),
            input_schema: json!({
                "type": "object",
                "required": ["command"],
                "properties": {
                    "command": { "type": "object" },
                    "expected_revision": { "type": "integer" },
                    "idempotency_key": { "type": "string" }
                }
            }),
        },
        McpToolDef {
            name: "viewer_screenshot".to_owned(),
            description: "Capture real GUI viewport screenshot (returns Unsupported on headless)"
                .to_owned(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "min_revision": { "type": "integer" },
                    "min_generation": { "type": "integer" },
                    "timeout_ms": { "type": "integer" }
                }
            }),
        },
        McpToolDef {
            name: "viewer_ui_tree".to_owned(),
            description:
                "Inspect semantic UI tree of the GUI window (returns Unsupported on headless)"
                    .to_owned(),
            input_schema: json!({ "type": "object", "properties": {} }),
        },
        McpToolDef {
            name: "viewer_diagnostics".to_owned(),
            description: "Inspect status, recent errors, journal, and artifact paths".to_owned(),
            input_schema: json!({ "type": "object", "properties": {} }),
        },
    ];

    let config = McpServerConfig {
        server_name: "photon-image-viewerctl".to_owned(),
        server_version: env!("CARGO_PKG_VERSION").to_owned(),
    };

    serve_mcp_stdio(config, tools, move |name, args| {
        let sock = socket.clone();
        async move {
            match name.as_str() {
                "viewer_status" => mcp_ipc_result(send_req(&sock, &Req::Status, timeout_ms).await),
                "viewer_capabilities" => {
                    mcp_ipc_result(send_req(&sock, &Req::Capabilities, timeout_ms).await)
                }
                "viewer_query" => {
                    let q = match args
                        .get("target")
                        .and_then(Value::as_str)
                        .unwrap_or("state")
                    {
                        "normalized_state" => ViewerQuery::NormalizedState,
                        "schema" => ViewerQuery::Schema,
                        _ => ViewerQuery::State,
                    };
                    mcp_ipc_result(send_req(&sock, &Req::Query { query: q }, timeout_ms).await)
                }
                "viewer_dispatch" => {
                    let Some(cmd_val) = args.get("command").cloned() else {
                        return mcp_text_result("missing 'command' object".to_owned(), true);
                    };
                    let cmd: ViewerCommand = match serde_json::from_value(cmd_val) {
                        Ok(c) => c,
                        Err(e) => {
                            return mcp_text_result(format!("invalid ViewerCommand: {e}"), true);
                        }
                    };
                    let mut env = Envelope::new(next_req_id("mcp"), ClientKind::Mcp, cmd);
                    env.expected_revision = args.get("expected_revision").and_then(Value::as_u64);
                    env.idempotency_key = args
                        .get("idempotency_key")
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    mcp_ipc_result(
                        send_req(&sock, &Req::Dispatch { envelope: env }, timeout_ms).await,
                    )
                }
                "viewer_screenshot" => {
                    let shot_timeout = args
                        .get("timeout_ms")
                        .and_then(Value::as_u64)
                        .unwrap_or(timeout_ms);
                    let req = ScreenshotRequest {
                        request_id: next_req_id("mcp-shot"),
                        target_window: None,
                        min_revision: args.get("min_revision").and_then(Value::as_u64),
                        min_generation: args.get("min_generation").and_then(Value::as_u64),
                        timeout_ms: shot_timeout,
                    };
                    mcp_ipc_result(
                        send_req(
                            &sock,
                            &Req::Debug {
                                request: DebugRequest::Screenshot(req),
                            },
                            shot_timeout.saturating_add(1_000),
                        )
                        .await,
                    )
                }
                "viewer_ui_tree" => mcp_ipc_result(
                    send_req(
                        &sock,
                        &Req::Debug {
                            request: DebugRequest::UiTree { timeout_ms },
                        },
                        timeout_ms.saturating_add(1_000),
                    )
                    .await,
                ),
                "viewer_diagnostics" => mcp_ipc_result(
                    send_req(
                        &sock,
                        &Req::Debug {
                            request: DebugRequest::Inspect,
                        },
                        timeout_ms,
                    )
                    .await,
                ),
                other => mcp_text_result(format!("unknown MCP tool: {other}"), true),
            }
        }
    })
    .await
}
