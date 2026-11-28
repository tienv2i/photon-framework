# Photon Framework Workspace (`0.1-dev`)

> **Trạng thái hiện tại (Phase 3 Completed — Fast Image Loading, Adaptive I/O, Virtualized Filmstrip & Per-App Build/Install/Config)**: Dự án đang xây dựng nền tảng đa ứng dụng Photon theo kiến trúc 3 tầng. Toàn bộ hạ tầng sâu **L1 (`photon-framework`)**, thành phần dùng chung **L2 (`comp-image`, `comp-dir-scan`, `comp-egui-viewport`, `comp-egui-kit`)**, hệ thống **build / install / install-dev / config riêng từng ứng dụng** và ứng dụng **`photon-image-viewer`** (mở ảnh zero-wait, quét thư mục không `stat()`, điều tiết I/O thích ứng SSD/HDD/NTFS và Filmstrip ảo hóa `O(1)`) đã được triển khai và kiểm chứng thực tế. Hai ứng dụng **`photon-image-browser`** và **`photon-image-editor`** nằm trong lộ trình tiếp theo.

## Kiến trúc 3 tầng

Một Git repository và một Cargo workspace duy nhất với ranh giới phụ thuộc được kiểm tra tự động bằng `scripts/check_deps.py`:

```text
Photon Workspace (0.1.0-dev)
├── L3 Applications (crates/apps/*) — Độc lập từng app (build, install, install-dev & config.json riêng)
│   ├── image-viewer/
│   │   ├── protocol          [Commands, Queries, Events, ViewerConfig (config.json), ViewerUiState, Diagnostics]
│   │   ├── core              [Zero-wait single-file open, VolumeIoGate, background scan, directional prefetch — 0% GUI]
│   │   ├── host / headless   [IPC server, config/state loader, pure headless service & journal replay — 0% GUI]
│   │   ├── cli               [bin: photon-image-viewerctl — CLI, offline config manager & MCP 2024-11-05 stdio]
│   │   └── gui               [bin: photon-image-viewer — egui/eframe glow + App-local Filmstrip & Thumbnail pipeline]
│   │       ├── src/components/*             [top_bar, canvas_stage, filmstrip, inspector_panel, appearance_popover, status_bar]
│   │       └── src/thumbnail_{coordinator,textures}.rs
│   ├── image-browser/        [Roadmap — chưa tạo crate]
│   └── image-editor/         [Roadmap — chưa tạo crate]
│
├── L2 Shared Components (crates/components/*) — Thư viện chức năng tùy chọn, KHÔNG bọc lại egui, 0% L1/L3
│   ├── comp-image            [Non-GUI: PNG/JPEG decode/encode, EXIF orientation 1..8, thumbnail buckets 128..384px]
│   ├── comp-dir-scan         [Non-GUI: Name-first batched read_dir (0 eager stat), natural sort, SSD/HDD/NTFS/FUSE probe]
│   ├── comp-egui-viewport    [egui helper: fit/zoom/pan math, GenerationTextureCache, screenshot callback, SemanticCollector]
│   └── comp-egui-kit         [egui kit GNOME/KDE/Windows: anti-double-scale DPI, fonts, Studio Dark/Light/System theme, vector icons, rfd dialogs, widgets]
│
└── L1 Deep Framework (crates/framework/*) — Hạ tầng sâu, hoàn toàn không GUI / không nghiệp vụ ảnh
    ├── fw-protocol           [Envelope, ClientKind, ProtocolCommand, CommandResponse, ProtocolError, UiText]
    ├── fw-storage            [AppBranding, AppIdentity, (app_id, profile, instance_id) AppPaths, atomic JSON, Journal]
    ├── fw-runtime            [Generic AppCore actor, CoreRuntime, CoreHandle, revision check, idempotency cache]
    ├── fw-observe            [Debug contract/router, CapabilitySet, Readiness milestones, JSONL tracing subscriber]
    ├── fw-ipc                [Bounded NDJSON Unix socket client/server, socket ownership/permissions, control+domain mux]
    ├── fw-cli                [JSON CLI output helpers & MCP 2024-11-05 stdio server bridge]
    ├── fw-shell              [flock LaunchLock & instance registration guards]
    └── fw-automation         [Sandbox journal replay & JSON/JSONL scenario runner]
```

## Điểm nhấn Kỹ thuật

1. **Mở Ảnh Tức Thì (`Zero-Wait`) & Adaptive I/O (`SSD` vs `HDD` vs `NTFS/FUSE`)**:
   - Mở 1 ảnh đơn giải mã và hiển thị ngay (`content_ready ~ 3.6 ms` kể cả trong thư mục `10.000` tệp trên ổ HDD quay cơ!); quét thư mục cha chạy nền bằng chế độ `name-first` (`strace` chứng minh **0 lời gọi `statx`/`newfstatat`** lên 999 tệp anh em).
   - `VolumeIoGate` tự nhận diện `tmpfs`, `SSD (ROTA=0)` và `HDD cơ học (ROTA=1, ext4/ntfs)` không cần quyền root, luôn dành riêng 1 slot ưu tiên cho ảnh chính và tự động chặn/hoãn tác vụ nền khi ảnh chính đang đọc trên ổ chậm.
2. **Virtualized Filmstrip `O(visible)` & Cache Đa Tầng Có Trần**:
   - Dùng `ScrollArea::horizontal().show_viewport` tạo tối đa `~11–14` tile hiển thị ngay cả với thư mục `10.000+` ảnh; giới hạn RAM LRU (`32 MiB`), GPU Texture LRU (`32 MiB`, `<= 3 uploads/frame`) và Negative Error Cache (`15s` TTL). Mặc định **OFF** (`0 B` chi phí khi ẩn hoặc chạy headless); khi tắt thu hồi ngay `100%` GPU textures.
3. **Build, Install, `install-dev` Song Song & Config Độc Lập Từng App**:
   - `just build viewer`, `just install-user viewer` (kênh Prod) và `just install-dev viewer` (kênh Dev hậu tố `-dev` + `.Dev.desktop` chạy song song hoàn toàn không ghi đè Prod hay bộ `photon` cũ trên máy).
   - Mỗi ứng dụng sở hữu tệp `config.json` riêng (`~/.config/photon-image-viewer[-dev]/config.json`) tách biệt với `ui_state.json`.

## Lệnh Build, Cài đặt & Kiểm thử

```bash
# 1. Xem danh sách ứng dụng, gói biên dịch chọn lọc và đường dẫn config riêng từng app
just apps

# 2. Build riêng từng app / từng vai trò (không kéo các app khác hay GUI khi build headless/cli)
just build viewer
just build-release viewer --with-headless
just build-headless viewer
just build-cli viewer

# 3. Cài đặt bản Prod hoặc bản Dev chạy song song vào ~/.local (không cần sudo)
just install-user viewer
just install-dev viewer        # tạo photon-image-viewer-dev, photon-image-viewerctl-dev & .Dev.desktop
just uninstall-dev viewer

# 4. Chạy trọn bộ kiểm tra kiến trúc, clippy, unit/integration tests, E2E & Storage Matrix
just check
python3 scripts/verify_e2e_and_bench.py
python3 scripts/bench_phase3_storage.py
python3 scripts/archive_walkthrough.py
```

## Tài liệu Dự án

- [AGENTS.md](AGENTS.md) — Quy tắc bắt buộc cho AI Agent, ranh giới 3 tầng và quy trình cập nhật/archive tài liệu.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Kiến trúc 3 tầng, Adaptive I/O, Filmstrip pipeline, Per-app Build/Install/Config & chống Double Scaling.
- [docs/WALKTHROUGH.md](docs/WALKTHROUGH.md) — Nhật ký triển khai qua từng Phase (tự động archive sang `docs/archive/` khi dài).
- [docs/MIGRATION.md](docs/MIGRATION.md) — Bản đồ bóc tách và kế thừa từ mã nguồn `tienv2i/photon`.
- [docs/CLI.md](docs/CLI.md) — Đặc tả cú pháp CLI (`photon-image-viewerctl`), lệnh `config`/`filmstrip`/`io-mode` và MCP tools.
- [docs/STATE.md](docs/STATE.md) — Trạng thái hiện tại (`Implemented / Verified / Planned / Deferred`) và giới hạn.
- [docs/TEST-REPORT.md](docs/TEST-REPORT.md) — Báo cáo kiểm thử hồi quy, bằng chứng `strace`, screenshots OpenGL và bảng Benchmark trên `tmpfs` / SSD `ext4` / HDD `ext4` / HDD `ntfs`.

## Giấy phép

Phát hành theo giấy phép [MIT License](LICENSE) — Copyright (c) 2026 `tienv2i`.
