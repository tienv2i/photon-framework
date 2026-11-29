# Photon Framework (`0.1.7-dev`)

**Pure L1 Deep Infrastructure + L2 Shared Components for Automation-First Native Rust Applications.**

`photon-framework` cung cấp hạ tầng lõi không phụ thuộc GUI (**L1: `fw-*`**) và bộ thư viện chức năng tái sử dụng (**L2: `comp-*`**) làm nền tảng cho bộ ứng dụng **Photon Image Suite** tại [`tienv2i/photon`](https://github.com/tienv2i/photon) (`photon-image-viewer`, `photon-image-manager`, `photon-image-editor`).

## Kiến trúc 2 Tầng trong Repository

```text
photon-framework (0.1.7-dev — 13 crates)
├── L1 Deep Framework (crates/framework/* — 8 crates, 0% GUI / 0% image decoder / 0% L2)
│   ├── fw-protocol        Envelope<C>, ProtocolCommand, CommandResponse, ProtocolError, ClientKind, UiText
│   ├── fw-storage         AppBranding, AppIdentity, AppPaths (app_id/profile/instance_id), atomic JSON, recent.json, Journal
│   ├── fw-runtime         Generic AppCore actor, CoreRuntime, CoreHandle, revision check, bounded idempotency cache
│   ├── fw-observe         Debug contract/router with deadline (Screenshot, UiTree, GuiAction, ResizeWindow, WindowControl), CapabilitySet, ReadinessMilestones, JSONL tracing
│   ├── fw-ipc             Bounded NDJSON Unix socket (1 MiB max, 0o600, SO_PEERCRED), client/server mux, child readiness & graceful shutdown helpers
│   ├── fw-cli             Stable JSON CLI output helpers, MCP (2024-11-05) stdio bridge & window-control tool schemas
│   ├── fw-shell           flock LaunchLock, InstanceRegistrationGuard & child process handle / bounded NDJSON stdio pipe (`fw_shell::child`)
│   └── fw-automation      Sandbox journal replay (0-divergence invariant) & JSON/JSONL scenario runner (incl. ResizeWindow / WindowControl)
│
└── L2 Shared Components (crates/components/* — 5 crates, 0% L1 / 0% L3, direct egui helpers)
    ├── comp-image         Non-GUI: 24+ codecs + CBZ/ZIP/PDF, lazy dlopen (libheif.so.1, libturbojpeg.so.0), EXIF 1..=8,
    │                      DecodeBudget (SingleTexture / TiledLod / StreamedOverview), PSD stack, QOI .phth disk cache
    ├── comp-dir-scan      Non-GUI, 0 decoder: name-first batched read_dir (0 eager stat), natural sort,
    │                      SSD/HDD/NTFS/FUSE/Network probe, browser list/sort/filter math, XDG Trash/fs_ops
    ├── comp-open          Non-GUI, 0 decoder: shared format & container registry (48 MIME + ORA), VirtualEntryRef,
    │                      magic-byte sniffer (incl. ISO-BMFF ftyp), file:// URI & folder expansion
    ├── comp-egui-viewport Direct egui helper: DPI viewport fit/zoom/pan, FPS-invariant compute_scroll_zoom_factor,
    │                      AutoFit, TiledViewportPool (512×512 glTexSubImage2D), ThumbnailTexturePool, Manga/Manhwa reader math,
    │                      WindowCommandController (Wayland-safe multi-frame resize / wake-up / restore)
    └── comp-egui-kit      Direct egui UI Kit (GNOME/KDE/Windows): anti-double-scale DPI, built-in Noto Sans (0 OS font scan),
                           Studio Dark/Light/System theme, vector + SVG icons, rfd/XDG Portal dialogs, color picker,
                           multi-edge floating/dock sidebar (tabbed panels + spring), segmented_control, dual_list_organizer_with_priority, dialog_footer
```

## Thiết kế Tối ưu cho Automation & AI Agents

1. **Deterministic Core & Replay (`fw-runtime`, `fw-automation`)**:
   - Mọi state transition đi qua `Envelope<C>` -> `AppCore::dispatch` -> `Journal`.
   - Host headless và GUI chia sẻ cùng `AppCore`, đảm bảo tái tạo chính xác trên sandbox (`0` divergences).
2. **IPC & MCP `2024-11-05` (`fw-ipc`, `fw-cli`, `fw-observe`)**:
   - Mọi app xây dựng trên `fw-*` tự động sở hữu Unix socket NDJSON có `SO_PEERCRED` check, milestone readiness (`core_ready`, `control_ready`, `content_ready`, `gui_frame_ready`), `ui-tree` semantic inspection, screenshot capture và MCP `stdio` server.
3. **Khởi động Nhanh & Tách ranh giới Nghiêm ngặt**:
   - `fw-protocol` và `fw-storage` không kéo `tokio`/`fw-runtime`/`fw-ipc`, giúp CLI controller (`*ctl`) khởi chạy dưới vài mili-giây.
   - Ranh giới phụ thuộc giữa L1 và L2 được kiểm tra tự động qua `python3 scripts/check_deps.py`.

## Tích hợp từ Repository Ứng dụng (Cargo Git Dependency)

Các repository L3 (như [`tienv2i/photon`](https://github.com/tienv2i/photon)) khai báo trực tiếp trong `Cargo.toml`:

```toml
[workspace.dependencies]
fw-protocol = { git = "https://github.com/tienv2i/photon-framework.git" }
fw-storage = { git = "https://github.com/tienv2i/photon-framework.git" }
fw-runtime = { git = "https://github.com/tienv2i/photon-framework.git" }
fw-observe = { git = "https://github.com/tienv2i/photon-framework.git", default-features = false }
fw-ipc = { git = "https://github.com/tienv2i/photon-framework.git", default-features = false }
fw-cli = { git = "https://github.com/tienv2i/photon-framework.git" }
fw-shell = { git = "https://github.com/tienv2i/photon-framework.git" }
fw-automation = { git = "https://github.com/tienv2i/photon-framework.git" }

comp-image = { git = "https://github.com/tienv2i/photon-framework.git" }
comp-dir-scan = { git = "https://github.com/tienv2i/photon-framework.git" }
comp-open = { git = "https://github.com/tienv2i/photon-framework.git" }
comp-egui-viewport = { git = "https://github.com/tienv2i/photon-framework.git" }
comp-egui-kit = { git = "https://github.com/tienv2i/photon-framework.git" }
```

Để phát triển đồng thời local với `photon`, có thể bỏ comment mục `[patch."https://github.com/tienv2i/photon-framework.git"]` trong `.cargo/config.toml` của `photon`.

## Lệnh Kiểm tra, Wrapper & Khởi tạo App

```bash
just list               # Liệt kê các crate L1 và L2
just build [target]     # Build toàn bộ hoặc theo lớp/crate (all | l1 | l2 | <crate>)
just test [target]      # Chạy unit/integration test (gồm fw-ipc --features server)
just dev [target]       # Vòng lặp dev nhanh: cargo check --all-targets + cargo test
just new-app <slug> --dest <dir>   # Khởi tạo ứng dụng 6-crate Automation-First mới nối vào photon-framework
just check              # Chạy check_deps.py, cargo fmt --check, clippy -D warnings, toàn bộ tests & fw-ipc --features server
just check-l1           # Kiểm tra thuần 8 crates L1
just check-l2           # Kiểm tra thuần 5 crates L2
just bump-phase         # Tăng phiên bản +1 bậc theo quy tắc 0.<minor>.<patch>-<stage>
just archive-walkthrough
```

## Tài liệu Liên quan

- [AGENTS.md](AGENTS.md) — Entry point cho mọi coding agent, luật kiến trúc L1/L2, 8 UI Design Rules & quy trình kiểm chứng.
- [docs/HANDOFF.md](docs/HANDOFF.md) — Trạng thái bàn giao liên phiên, quyết định kiến trúc, backlog ưu tiên & hướng dẫn tiếp tục.
- [opencode.json](opencode.json) — Cấu hình OpenCode tối giản cấp dự án (tái sử dụng `AGENTS.md`, `docs/HANDOFF.md` và `.agents/skills/`).
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Kiến trúc L1 + L2, mô hình automation/replay, Adaptive I/O và chuẩn DPI.
- [docs/COMPONENTS.md](docs/COMPONENTS.md) — Đặc tả chi tiết API từng crate trong `crates/components/*`.
- [docs/STATE.md](docs/STATE.md) — Trạng thái hiện tại (`0.1.7-dev`), lộ trình RFC L1 và giới hạn đã kiểm chứng.
- [docs/TEST-REPORT.md](docs/TEST-REPORT.md) — Báo cáo kiểm thử `just check` và đối chiếu lịch sử kiểm chứng.
- [docs/WALKTHROUGH.md](docs/WALKTHROUGH.md) — Nhật ký phát triển qua từng giai đoạn.
- [docs/MIGRATION.md](docs/MIGRATION.md) — Lịch sử bóc tách nền tảng L1/L2 ban đầu.

## Giấy phép

Phát hành theo [Apache License 2.0](LICENSE) — Copyright (c) 2026 `tienv2i`. Xem thêm [NOTICE](NOTICE).
