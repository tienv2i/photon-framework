# Development Handoff — `photon-framework`

> **Dành cho mọi coding agent** (Antigravity, OpenCode, Codex, v.v.). Tệp này là điểm đồng bộ trạng thái chính thức giữa các phiên làm việc. Chỉ cập nhật khi trạng thái/phase/quyết định thay đổi.

## 1. Trạng thái & Git hiện tại

- **Mục tiêu hiện tại**: Chuẩn hóa nền tảng thuần **L1 + L2 (`photon-framework`)** với bộ command wrapper (`scripts/fw.py`, `just new-app`/`build`/`test`/`dev`), hạ tầng sơ bộ giao tiếp tiến trình con (`fw-shell::child`, `fw-ipc`), điều khiển cửa sổ an toàn Wayland (`fw-observe`, `comp-egui-viewport::window_control`), đồng thời thu gọn `WALKTHROUGH.md` và tài liệu sau khi tách bộ ứng dụng L3 sang [`tienv2i/photon`](https://github.com/tienv2i/photon).
- **Repository**: `/home/huynhat/Projects/photon-framework` (`origin`: `git@github.com:tienv2i/photon-framework.git` / `https://github.com/tienv2i/photon-framework.git`)
- **Branch / Phase / Version**: `main` — `0.1.7-dev` (Phase 10.3: Command wrappers, child-process IPC, window resize/wake-up/restore, docs normalization & walkthrough compaction).
- **Working tree**: Đã chuẩn hóa và đồng bộ sạch sẽ cùng `tienv2i/photon`.

## 2. Việc đã hoàn thành

- **L1 (`crates/framework/fw-*`, 8 crates)**: `fw-protocol`, `fw-storage`, `fw-runtime`, `fw-observe` (kèm `ResizeWindow`, `WindowControl`, `WindowGeometryReport`), `fw-ipc` (NDJSON Unix socket + `wait_for_ready_status` / `graceful_shutdown`), `fw-cli` (MCP `2024-11-05` + window-control tool helpers), `fw-shell` (`LaunchLock`, `InstanceRegistrationGuard`, **`child`**: `ChildSpec`/`ChildHandle`/`StdioChildPipe`), `fw-automation` (`replay` + JSON/JSONL scenario runner gồm `ResizeWindow`/`WindowControl`).
- **L2 (`crates/components/comp-*`, 5 crates)**:
  - `comp-egui-kit`: anti-double-scale DPI (GNOME/KDE/Windows), built-in `NotoSans-Regular.ttf` (`0` OS font scan), Studio Dark/Light/System theme, vector + SVG icons, `dialogs::{system, custom, color_picker}` (`DialogFooterSpec`), `floating_panel` multi-edge resize, `popup_menu_with_options`, `dual_list_organizer_with_priority`, `sidebar` (tabbed panels, `PanelChrome` / `SidebarDockStyle` `Card` vs `Seamless`, `sidebar_seamless_splitter`, `sidebar_spring` / `sidebar_spring_reserving`).
  - `comp-egui-viewport`: `AutoFit`, `TiledViewportPool` (`512×512` `glTexSubImage2D`), `ThumbnailTexturePool`, FPS-invariant `compute_scroll_zoom_factor`, Manga Dual & Manhwa Strip `reader`, và **`window_control::WindowCommandController`** (đa-frame unfullscreen/unmaximize → `InnerSize` → kiểm chứng hội tụ).
  - `comp-image`, `comp-dir-scan`, `comp-open`: giải mã `24+` codecs + `.cbz`/`.zip`/`.pdf`/`.ora`/`.psd`, quét `name-first` (`0` eager `stat`), `48` MIME + `VirtualEntryRef`.
- **Command Wrappers & Docs (`scripts/fw.py`, `scripts/archive_walkthrough.py`, `docs/*`)**: Thêm `just list/build/test/dev/new-app`, xoay vòng `WALKTHROUGH.md` sang `docs/archive/walkthrough-archive.md`, thu gọn `TEST-REPORT.md` về đúng phạm vi L1+L2.

## 3. Quyết định Kiến trúc & Bất biến Cốt lõi

1. **Tách đôi repo**: `photon-framework` chỉ chứa L1+L2; `tienv2i/photon` tiêu thụ qua Cargo Git dependency (`git = "https://github.com/tienv2i/photon-framework.git"`), có mẫu `[patch]` trong `photon/.cargo/config.toml` cho local co-dev.
2. **Giữ module `comp_dir_scan::browser`**: Dù ứng dụng L3 đã đổi tên thành `Photon Image Manager`, module L2 `comp_dir_scan::browser` giữ nguyên tên để tránh breaking API không cần thiết.
3. **Ranh giới tuyệt đối**:
   - L1 (`fw-*`): `0%` GUI, `0%` image decoder, `0%` L2/L3; `fw-protocol`/`fw-storage` không kéo `tokio`/`fw-runtime`/`fw-ipc`.
   - L2 (`comp-*`): không phụ thuộc `fw-*` hay L3; không tạo crate `comp-*` mới; không bọc lại `egui`; không tự sinh thread/runtime/socket/font scan khi import.
   - `comp-egui-kit` tuân thủ 9 UI Design Rules trong `AGENTS.md` & `crates/components/AGENTS.md` §4.

## 4. Known Debt & Việc tiếp theo theo Ưu tiên

| Ưu tiên | Hạng mục | Crate / File liên quan | Trạng thái & Ghi chú |
|---|---|---|---|
| **P1 (Chờ RFC)** | Backlog #3: L1 Child Process Supervisor & Cross-System Flow Control | [`docs/plans/post-phase-9-backlog.md`](plans/post-phase-9-backlog.md#L81-L108), `fw-shell`, `fw-protocol`, `fw-ipc`, `fw-runtime`, `fw-observe` | **Chưa viết RFC** — phải viết `docs/plans/l1-process-supervisor-rfc.md` và được user duyệt trước khi sửa API L1 |
| **P2** | Bổ sung `fw_ipc::server` cho Windows (`not(unix)`) & kiểm chứng native GNOME Shell / Windows thật | `crates/framework/fw-ipc/src/lib.rs`, `comp-egui-kit::{dpi,fonts,dialogs}`, `.github/workflows/ci.yml` | `fw_ipc::server` mới có `#[cfg(unix)]`; KDE Wayland & X11 (Xwayland) & GNOME `GDK_SCALE=2` sim đã kiểm chứng sống, Windows/GNOME thật chờ runner CI / máy thật |
| **P3** | Mở rộng Tier-3 streaming cho block-compressed codecs (`WebP`/`AVIF`/`JXL`/`EXR`) | `comp-image/src/{tiled,extended}.rs` | Hiện trả `RamBudgetExceeded` có cấu trúc thay vì downscale |

## 5. Trạng thái Build/Test & Lệnh Kiểm chứng

- **Kiểm chứng gần nhất (`0.1.7-dev`)**: `just check` + `cargo check --locked --workspace --all-targets` **PASS** toàn bộ `13` crates (`8` L1 + `5` L2), `0` workspace/clippy warnings (`comp-egui-kit 37/37`, `comp-egui-viewport 17/17`, `comp-image 9/9`, `comp-dir-scan 5/5`, `comp-open 3/3`, `fw-*` + `fw-ipc --features server 2/2`). `.github/workflows/ci.yml` đã cấu hình cho `ubuntu-24.04` và `windows-latest`.
- **Lệnh kiểm chứng bắt buộc cho mọi thay đổi**:
  - `just check`
  - Nếu sửa L1/L2 public API: kiểm chứng tích hợp sang `/home/huynhat/Projects/photon` (`just check` + `verify_*.py` tương ứng).

## 6. Việc đang làm dở & Vấn đề chờ User quyết định

- **Việc đang làm dở**: Không có tính năng code nào đang làm dở; cả working tree code và repo L3 đang ở trạng thái sạch, đồng bộ `0.1.7-dev` (Phase 10.1 đã commit framework trước, sau đó photon).
- **Ghi chú phối hợp**: L3 tiêu thụ bản framework đã push; khi dev song song bật `[patch."https://github.com/tienv2i/photon-framework.git"]` trong `photon/.cargo/config.toml` (đã khôi phục cấu hình gốc sau kiểm chứng).
- **Chờ user quyết định trước khi code tiếp**:
  1. Chọn hướng kế tiếp cho framework: mở RFC **Backlog #3 (`l1-process-supervisor-rfc.md`)** hay tập trung phát triển tính năng L3 bên `/home/huynhat/Projects/photon` trước?
  2. Có cần thiết lập kiểm thử trực tiếp trên máy Windows / GNOME thật ở phase tới hay giữ CI/unit test hiện tại?
