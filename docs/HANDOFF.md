# Development Handoff — `photon-framework`

> **Dành cho mọi coding agent** (Antigravity, OpenCode, Codex, v.v.). Tệp này là điểm đồng bộ trạng thái chính thức giữa các phiên làm việc. Chỉ cập nhật khi trạng thái/phase/quyết định thay đổi.

## 1. Trạng thái & Git hiện tại

- **Mục tiêu hiện tại**: Tạm dừng phát triển tính năng mới để bàn giao sạch nền tảng thuần **L1 + L2** sau khi tách bộ ứng dụng L3 sang [`tienv2i/photon`](https://github.com/tienv2i/photon), bổ sung CI (`.github/workflows/ci.yml`), xác minh `Cargo.lock` và kiểm thử đa nền tảng.
- **Repository**: `/home/huynhat/Projects/photon-framework` (`origin`: `git@github.com:tienv2i/photon-framework.git` / `https://github.com/tienv2i/photon-framework.git`)
- **Branch / Phase / Version**: `main` — `0.1.7-dev` (Phase 10: `DialogFooterSpec`, refactor `image-manager`, tách L1+L2 thuần, CI; Phase 10.1: polish UX thực tế; Phase 10.2: sidebar panel nhiều tab & full-height dock).
- **Working tree**: `main` sạch sau commit Phase 10.2 (`SidebarPanelTab` + `sidebar_panel_tabbed`/`floating_panel_tabbed`, Editor gom `<Tool> Options` + `History` vào right dock full-height); `Cargo.lock` xác minh chứa đủ 13 crate L1+L2 và `0` crate L3.

## 2. Việc đã hoàn thành

- **L1 (`crates/framework/fw-*`, 8 crates)**: `fw-protocol`, `fw-storage`, `fw-runtime`, `fw-observe`, `fw-ipc`, `fw-cli`, `fw-shell`, `fw-automation` — deterministic replay (`0` divergences), NDJSON Unix IPC (`0o600`, `SO_PEERCRED`), MCP `2024-11-05` `stdio` bridge.
- **L2 (`crates/components/comp-*`, 5 crates)**:
  - `comp-egui-kit`: anti-double-scale DPI (GNOME/KDE/Windows), built-in `NotoSans-Regular.ttf` (`0` OS font scan), Studio Dark/Light/System theme, vector + SVG icons, `dialogs::{system, custom, color_picker}` (`DialogFooterSpec` + `Restore Default | OK | Cancel | Apply`), `floating_panel` multi-edge resize, `popup_menu_with_options`, `dual_list_organizer_with_priority`.
  - **Phase 10.2**: `comp-egui-kit::sidebar` hỗ trợ panel nhiều tab trên title (`SidebarPanelTab`, `sidebar_panel_tabbed`, `floating_panel_tabbed`, `active_tab`/`tab_rects`); Editor L3 dời Tool Options vào right dock dưới dạng tab động `<Tool> Options` + `History`, dock luôn ưu tiên full chiều cao và không khôi phục floating cũ.
  - `comp-egui-viewport`: `AutoFit`, `TiledViewportPool` (`512×512` `glTexSubImage2D`), `ThumbnailTexturePool`, FPS-invariant `compute_scroll_zoom_factor`, Manga Dual & Manhwa Strip `reader`.
  - `comp-image`: `24+` codecs + `.cbz`/`.zip`/`.pdf` + `.ora`/`.psd` stack, lazy `dlopen` (`libheif.so.1`, `libturbojpeg.so.0`), 3-tier `DecodeBudget` (`SingleTexture`, `TiledLod`, `StreamedOverview`), EXIF `1..=8`, QOI `.phth` disk cache.
  - `comp-dir-scan`: `name-first` batched scan (`0` eager `stat()`), `SSD/HDD/FUSE/Network` probe, `browser` module, `fs_ops` (XDG Trash/Copy/Move/Rename).
  - `comp-open`: `48` MIME + `.cbz`/`.zip`/`.pdf`/`.ora`, `VirtualEntryRef`, magic-byte sniffer, `file://` URI resolver.
- **Tách repo thuần L1+L2**: Gỡ toàn bộ L3 `crates/apps/*`, `packaging/`, `fixtures/`, `scenarios/` sang `tienv2i/photon`; `scripts/check_deps.py` khóa cứng không cho L3 quay lại repo này.

## 3. Quyết định Kiến trúc & Bất biến Cốt lõi

1. **Tách đôi repo**: `photon-framework` chỉ chứa L1+L2; `tienv2i/photon` tiêu thụ qua Cargo Git dependency (`git = "https://github.com/tienv2i/photon-framework.git"`), có mẫu `[patch]` trong `photon/.cargo/config.toml` cho local co-dev.
2. **Giữ module `comp_dir_scan::browser`**: Dù ứng dụng L3 đã đổi tên thành `Photon Image Manager`, module L2 `comp_dir_scan::browser` giữ nguyên tên để tránh breaking API không cần thiết.
3. **Ranh giới tuyệt đối**:
   - L1 (`fw-*`): `0%` GUI, `0%` image decoder, `0%` L2/L3; `fw-protocol`/`fw-storage` không kéo `tokio`/`fw-runtime`/`fw-ipc`.
   - L2 (`comp-*`): không phụ thuộc `fw-*` hay L3; không tạo crate `comp-*` mới; không bọc lại `egui`; không tự sinh thread/runtime/socket/font scan khi import.
   - `comp-egui-kit` tuân thủ 8 UI Design Rules trong `AGENTS.md`.

## 4. Known Debt & Việc tiếp theo theo Ưu tiên

| Ưu tiên | Hạng mục | Crate / File liên quan | Trạng thái & Ghi chú |
|---|---|---|---|
| **P1 (Chờ RFC)** | Backlog #3: L1 Child Process Supervisor & Cross-System Flow Control | [`docs/plans/post-phase-9-backlog.md`](plans/post-phase-9-backlog.md#L81-L108), `fw-shell`, `fw-protocol`, `fw-ipc`, `fw-runtime`, `fw-observe` | **Chưa viết RFC** — phải viết `docs/plans/l1-process-supervisor-rfc.md` và được user duyệt trước khi sửa API L1 |
| **P2** | Bổ sung `fw_ipc::server` cho Windows (`not(unix)`) & kiểm chứng native GNOME Shell / Windows thật | `crates/framework/fw-ipc/src/lib.rs`, `comp-egui-kit::{dpi,fonts,dialogs}`, `.github/workflows/ci.yml` | `fw_ipc::server` mới có `#[cfg(unix)]`; KDE Wayland & X11 (Xwayland) & GNOME `GDK_SCALE=2` sim đã kiểm chứng sống, Windows/GNOME thật chờ runner CI / máy thật |
| **P3** | Mở rộng Tier-3 streaming cho block-compressed codecs (`WebP`/`AVIF`/`JXL`/`EXR`) | `comp-image/src/{tiled,extended}.rs` | Hiện trả `RamBudgetExceeded` có cấu trúc thay vì downscale |

## 5. Trạng thái Build/Test & Lệnh Kiểm chứng

- **Kiểm chứng gần nhất (`0.1.7-dev`)**: `just check` + `cargo check --locked --workspace --all-targets` **PASS** toàn bộ `13` crates (`8` L1 + `5` L2), `0` workspace/clippy warnings (`comp-egui-kit 30/30`, `comp-egui-viewport 14/14`, `comp-image 9/9`, `comp-dir-scan 5/5`, `comp-open 3/3`, `fw-*` + `fw-ipc --features server`). `.github/workflows/ci.yml` đã cấu hình cho `ubuntu-24.04` và `windows-latest`.
- **Lệnh kiểm chứng bắt buộc cho mọi thay đổi**:
  - `just check`
  - Nếu sửa L1/L2 public API: kiểm chứng tích hợp sang `/home/huynhat/Projects/photon` (`just check` + `verify_*.py` tương ứng).

## 6. Việc đang làm dở & Vấn đề chờ User quyết định

- **Việc đang làm dở**: Không có tính năng code nào đang làm dở; cả working tree code và repo L3 đang ở trạng thái sạch, đồng bộ `0.1.7-dev` (Phase 10.1 đã commit framework trước, sau đó photon).
- **Ghi chú phối hợp**: L3 tiêu thụ bản framework đã push; khi dev song song bật `[patch."https://github.com/tienv2i/photon-framework.git"]` trong `photon/.cargo/config.toml` (đã khôi phục cấu hình gốc sau kiểm chứng).
- **Chờ user quyết định trước khi code tiếp**:
  1. Chọn hướng kế tiếp cho framework: mở RFC **Backlog #3 (`l1-process-supervisor-rfc.md`)** hay tập trung phát triển tính năng L3 bên `/home/huynhat/Projects/photon` trước?
  2. Có cần thiết lập kiểm thử trực tiếp trên máy Windows / GNOME thật ở phase tới hay giữ CI/unit test hiện tại?
