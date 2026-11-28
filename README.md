# Photon Framework Workspace (`0.1.3-dev`)

> **Trạng thái hiện tại (Phase 6 Completed — UI/UX Polish, Reorderable Right Sidebar, Color & Light Scrubbers, Resizable Tab-Anchored Dialogs & Manga Dual / Manhwa Vertical Modes)**: Nền tảng đa ứng dụng Photon gồm **L1 (`fw-*`)**, **L2 (`comp-image`, `comp-dir-scan`, `comp-open`, `comp-egui-viewport`, `comp-egui-kit`)** và ứng dụng **`photon-image-viewer`** hiện hoàn thiện trải nghiệm xem ảnh thế hệ mới: focus/khôi phục cửa sổ khi mở lại cùng ảnh, auto-hide toolbar/statusbar theo biên ảnh, toolbar thông minh thu gọn từng nút (`...` giữ `Back/Fullscreen/Next`), menu chuột phải ngữ cảnh + XDG `Open With...` + clipboard `arboard` + Trash/Delete, Sidebar phải sắp xếp kéo-thả (Inspector + Color & Light tạm thời trên phiên), hộp thoại tự thu gọn vừa nội dung hỗ trợ kéo/resize/chuyển tab giữ cạnh trên, cùng **Dual View (Manga RTL/LTR)** và **Vertical Strip (Manhwa)** mượt mà.

## Kiến trúc 3 tầng

Một Git repository và một Cargo workspace duy nhất với ranh giới phụ thuộc được kiểm tra tự động bằng `scripts/check_deps.py`:

```text
Photon Workspace (0.1.3-dev)
├── L3 Applications (crates/apps/*) — Độc lập từng app (build, install, install-dev & config.json riêng)
│   ├── image-viewer/
│   │   ├── protocol          [Commands, Queries (gồm ViewportDiagnostics), ViewerConfig (DecodeBudget/GPU Tile/WindowConfig)]
│   │   ├── core              [Zero-wait single-file open, DecodeBudget 3-tier, VolumeIoGate, background scan — 0% GUI]
│   │   ├── host / headless   [IPC server, MultiWindow pooled slots / IPC handoff, recent.json, replay — 0% GUI]
│   │   ├── cli               [bin: photon-image-viewerctl — CLI, formats/recent, offline config, viewport-diagnostics & MCP]
│   │   └── gui               [bin: photon-image-viewer — egui/eframe glow + TiledViewportPool, AutoFit, Modal UI Lock & Filmstrip]
│   │       ├── src/components/*             [top_bar (icon-only), canvas_stage (3-tier Glow + Edge Back/Next), filmstrip, inspector_panel, settings_dialog, status_bar]
│   │       └── src/thumbnail_{coordinator,textures}.rs
│   ├── image-browser/        [Roadmap — chưa tạo crate]
│   └── image-editor/         [Roadmap — chưa tạo crate]
│
├── L2 Shared Components (crates/components/*) — Thư viện chức năng tùy chọn, KHÔNG bọc lại egui, 0% L1/L3
│   ├── comp-image            [Non-GUI: 24+ codec (+ lazy libheif), EXIF 1..=8, thumbnails, LOD MipPyramid, padded 512px tiles & O(width) PNG streaming]
│   ├── comp-dir-scan         [Non-GUI: Name-first batched read_dir (0 eager stat), natural sort, SSD/HDD/NTFS/FUSE probe]
│   ├── comp-open             [Non-GUI: Format registry (44 MIME), magic-byte sniffer (ftyp heic/heif/avif), file:// URI & folder resolver]
│   ├── comp-egui-viewport    [egui helper: fit/zoom/pan, StartupWindowFit (AutoFit), GenerationTextureCache (mipmaps), TiledViewportPool (glTexSubImage2D)]
│   └── comp-egui-kit         [egui UI Kit: anti-double-scale DPI, Noto Sans built-in, Studio Dark/Light/System, icons, dialogs::{system, custom}, drop_target]
│
└── L1 Deep Framework (crates/framework/*) — Hạ tầng sâu, hoàn toàn không GUI / không nghiệp vụ ảnh
    ├── fw-protocol           [Envelope, ClientKind, ProtocolCommand, CommandResponse, ProtocolError, UiText]
    ├── fw-storage            [AppBranding, AppIdentity, AppPaths, atomic JSON, RecentItemsFile (recent.json), Journal]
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

# 2. Build riêng từng app / từng vai trò (mặc định bản dev nhanh; chỉ dùng build-release khi có yêu cầu)
just build viewer --with-headless
just build-release viewer --with-headless   # Tuỳ chọn phát hành / benchmark --release
just build-headless viewer
just build-cli viewer

# 3. Cài đặt bản Prod hoặc bản Dev chạy song song vào ~/.local (không cần sudo, đủ 44 MIME ảnh)
just install-user viewer
just install-dev viewer        # ~2s incremental (tạo photon-image-viewer-dev + .Dev.desktop)
just relink-dev viewer         # ~110 ms cập nhật wrapper/.desktop không build lại
just uninstall-dev viewer

# 4. Chạy trọn bộ kiểm tra kiến trúc, clippy, unit/integration tests, E2E & Phase 4-5 trên bản dev (thêm `--release` nếu kiểm tra release)
just check
python3 scripts/verify_e2e_and_bench.py
python3 scripts/verify_phase4_open_and_formats.py
python3 scripts/verify_phase5_glow_tiled_lod.py
python3 scripts/bench_phase3_storage.py
python3 scripts/archive_walkthrough.py
```

## Tài liệu Dự án

- [AGENTS.md](AGENTS.md) — Quy tắc bắt buộc cho AI Agent, ưu tiên tái sử dụng/mở rộng shared components, ranh giới 3 tầng và quy trình cập nhật/archive tài liệu.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Kiến trúc 3 tầng, Adaptive I/O, Filmstrip pipeline, Per-app Build/Install/Config & chống Double Scaling.
- [docs/COMPONENTS.md](docs/COMPONENTS.md) — Tài liệu đầy đủ bộ thư viện L2 Shared Components (`comp-egui-kit`, `comp-egui-viewport`, `comp-image`, `comp-dir-scan`, `comp-open`).
- [docs/WALKTHROUGH.md](docs/WALKTHROUGH.md) — Nhật ký triển khai qua từng Phase (tự động archive sang `docs/archive/` khi dài).
- [docs/MIGRATION.md](docs/MIGRATION.md) — Bản đồ bóc tách và kế thừa từ mã nguồn `tienv2i/photon`.
- [docs/CLI.md](docs/CLI.md) — Đặc tả cú pháp CLI (`photon-image-viewerctl`), lệnh `config`/`filmstrip`/`io-mode` và MCP tools.
- [docs/STATE.md](docs/STATE.md) — Trạng thái hiện tại (`Implemented / Verified / Planned / Deferred`) và giới hạn.
- [docs/TEST-REPORT.md](docs/TEST-REPORT.md) — Báo cáo kiểm thử hồi quy, bằng chứng `strace`, screenshots OpenGL và bảng Benchmark trên `tmpfs` / SSD `ext4` / HDD `ext4` / HDD `ntfs`.

## Giấy phép

Phát hành theo giấy phép [MIT License](LICENSE) — Copyright (c) 2026 `tienv2i`.
