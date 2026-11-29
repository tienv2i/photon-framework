# Photon Framework Workspace (`0.1.6-dev`)

> **Trạng thái hiện tại (Phase 9 Completed — Photon Image Editor `9A–9E` & Scroll/Filmstrip Bugfixes)**: Nền tảng đa ứng dụng Photon gồm **L1 (`fw-*`, `8` crates)**, **L2 (`comp-*`, `5` crates)** và đầy đủ 3 ứng dụng độc lập: **`photon-image-viewer`** (mở trực tiếp `.cbz`/`.zip`/`.pdf`, Tier-3 streaming cho ảnh lớn ngoài PNG, Filmstrip `O(visible)`, Manga Dual / Manhwa Vertical, Color & Light, sửa overlap Filmstrip/Edge-Nav), **`photon-image-browser`** (`Grid | List | Details` ảo hóa `O(visible)` với disk cache QOI `.phth`, Quick Access / Explorer `/`, Review/Info, Viewer handoff), và **`photon-image-editor`** (`0.1.6-dev`: engine `256×256` sparse Copy-on-Write tiles, 7 W3C blend modes, mask/clipping, Undo/Redo tile-delta + gesture coalescing, OpenRaster `.ora` round-trip, `.psd` layer-stack import, Export an toàn không silent flatten + atomic `.tmp`/`.bak`, `512×512` `CompositorWorker` + `TiledViewportPool`, chuẩn hóa scroll zoom độc lập FPS dùng chung).

## Kiến trúc 3 tầng

Một Git repository và một Cargo workspace duy nhất với ranh giới phụ thuộc được kiểm tra tự động bằng `scripts/check_deps.py`:

```text
Photon Workspace (0.1.6-dev — 31 crates)
├── L3 Applications (crates/apps/*) — Độc lập từng app (build, install, install-dev & config.json riêng)
│   ├── image-viewer/
│   │   ├── protocol          [Commands, Queries, ViewerConfig (Ungrouped Quick Actions + pinned priority, ViewportBackground, DecodeBudget/GPU Tile/WindowConfig)]
│   │   ├── core              [Zero-wait single-file open, Container (.cbz/.zip/.pdf) playlist, DecodeBudget 3-tier, VolumeIoGate, background scan — 0% GUI]
│   │   ├── host / headless   [IPC server, MultiWindow pooled slots / IPC handoff, recent.json, replay — 0% GUI]
│   │   ├── cli               [bin: photon-image-viewerctl — CLI, formats/recent, offline config, viewport-diagnostics & MCP]
│   │   └── gui               [bin: photon-image-viewer — egui/eframe glow + TiledViewportPool, Dual/Manhwa + Color & Light, Virtual Filmstrip, Floating Panels]
│   ├── image-browser/
│   │   ├── protocol          [BrowserCommands/Queries/State/BrowserConfig (~/.config/photon-image-browser[-dev]/config.json)]
│   │   ├── core              [Tách biệt headless/GUI: scan/sort/selection, file ops (Copy/Move/Rename/Trash/Duplicate), Open -> Viewer]
│   │   ├── host / headless   [bin: photon-image-browser-headless — IPC server, LaunchLock, journal replay, xdg_activation_v1]
│   │   ├── cli               [bin: photon-image-browserctl — CLI navigation/ops/config/thumb-diagnostics & MCP 2024-11-05]
│   │   └── gui               [bin: photon-image-browser — MenuBar + QuickActions, Unified Address+Browser Canvas, Virtualized Grid/List/Details]
│   └── image-editor/
│       ├── protocol          [EditorCommand/Query/State/EditorConfig (~/.config/photon-image-editor[-dev]/config.json)]
│       ├── core              [Sparse CoW 256×256 TiledSurface/TiledMask, 7 W3C blend modes, Clipping, CpuCompositeCache, .ora/.psd/atomic Export — 0% GUI]
│       ├── host / headless   [bin: photon-image-editor-headless — IPC server, LaunchLock, recent.json, journal replay — 0% GUI]
│       ├── cli               [bin: photon-image-editorctl — CLI document/layer/mask/history/export/journal/diagnostics & MCP 2024-11-05]
│       └── gui               [bin: photon-image-editor — eframe glow + CompositorWorker + TiledViewportPool, Layers/History panels, Save/Export flatten modal]
│
├── L2 Shared Components (crates/components/*) — Thư viện chức năng tùy chọn, KHÔNG bọc lại egui, 0% L1/L3
│   ├── comp-image            [Non-GUI: 24+ codec + CBZ/ZIP/PDF (`pdfinfo`/`pdftoppm`), lazy `libheif.so.1` + `libturbojpeg.so.0`, EXIF 1..=8, thumbnails, LOD MipPyramid, streaming overview]
│   ├── comp-dir-scan         [Non-GUI: Name-first batched read_dir (0 eager stat), natural sort, SSD/HDD/NTFS/FUSE probe]
│   ├── comp-open             [Non-GUI: Format + container registry (`cbz/zip/pdf`, `48` MIME), `VirtualEntryRef`, magic-byte sniffer, `file://` URI & folder resolver]
│   ├── comp-egui-viewport    [egui helper: fit/zoom/pan, StartupWindowFit (AutoFit), GenerationTextureCache (mipmaps), TiledViewportPool (glTexSubImage2D)]
│   └── comp-egui-kit         [egui UI Kit: anti-double-scale DPI, Noto Sans built-in, Theme, icons, dialogs::{system, custom}, floating multi-edge sidebar, dual_list_organizer_with_priority]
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
just build browser --with-headless
just build editor --with-headless
just build-release viewer --with-headless   # Tuỳ chọn phát hành / benchmark --release

# 3. Cài đặt bản Prod hoặc bản Dev chạy song song vào ~/.local (không cần sudo)
just install-user viewer
just install-dev viewer        # ~2s incremental (tạo photon-image-viewer-dev + .Dev.desktop)
just install-dev browser       # Cài song song photon-image-browser-dev + .Dev.desktop
just install-dev editor        # Cài song song photon-image-editor-dev + .Dev.desktop
just relink-dev viewer         # ~110 ms cập nhật wrapper/.desktop không build lại

# 4. Chạy trọn bộ kiểm tra kiến trúc, clippy, unit/integration tests, E2E Viewer/Browser/Editor trên bản dev
just check
python3 scripts/verify_phase9_editor.py
python3 scripts/verify_phase8_containers_and_streaming.py
python3 scripts/verify_phase7_browser.py
python3 scripts/verify_phase6_ux_reader_modes.py
python3 scripts/verify_e2e_and_bench.py
python3 scripts/verify_phase4_open_and_formats.py
python3 scripts/verify_phase5_glow_tiled_lod.py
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

Phát hành theo giấy phép [Apache License 2.0](LICENSE) — Copyright (c) 2026 `tienv2i`. Mọi bản phân phối lại hoặc sản phẩm phái sinh cần giữ nguyên thông tin ghi công tác giả theo tệp [NOTICE](NOTICE).
