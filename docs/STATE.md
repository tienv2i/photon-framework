# Trạng thái Dự án — Photon Framework (`STATE.md`)

- **Phiên bản hiện tại**: `0.1.7-dev`
- **Giai đoạn hiện tại**: **Tách thuần hạ tầng L1 + L2 (`photon-framework`), chuẩn hóa `DialogFooterSpec` & tách bộ ứng dụng L3 sang `tienv2i/photon`**
- **Phạm vi Repository**:
  - **L1 (`crates/framework/*` — `8` crates)**: `fw-protocol`, `fw-storage`, `fw-runtime`, `fw-observe`, `fw-ipc`, `fw-cli`, `fw-shell`, `fw-automation`.
  - **L2 (`crates/components/*` — `5` crates)**: `comp-image`, `comp-dir-scan`, `comp-open`, `comp-egui-viewport`, `comp-egui-kit`.
  - **L3 Applications (tách sang `tienv2i/photon`)**: `photon-image-viewer`, `photon-image-manager` (refactor từ `image-browser`), `photon-image-editor` phụ thuộc trực tiếp `photon-framework` qua Cargo Git dependency.

## Bảng phân loại Trạng thái (`Implemented` / `Verified` / `Deferred`)

| Hạng mục | Phân loại | Bằng chứng kiểm chứng |
|---|---|---|
| **L1 Deep Framework (`fw-*`, 8 crates)** | **Implemented & Verified** | `check_deps.py` (`0` L2/GUI/decoder), `clippy -D warnings`, `cargo test --workspace`, `fw-ipc --features server` |
| **L1 Sơ bộ Giao tiếp Tiến trình con (`fw-shell::child`, `fw-ipc`)** | **Implemented & Verified** | `ChildSpec`/`ChildHandle` (`wait_socket_ready`, `SIGTERM -> SIGKILL`), `StdioChildPipe` (bounded `1 MiB` NDJSON), `wait_for_ready_status` & `graceful_shutdown` pass unit + IPC integration tests |
| **L1/L2 Điều khiển Cửa sổ (`fw-observe`, `fw-cli`, `fw-automation`, `comp-egui-viewport::window_control`)** | **Implemented & Verified** | `DebugRequest::{ResizeWindow, WindowControl}` + `WindowCommandController` đa-frame (`unfullscreen/unmaximize -> InnerSize -> verify`) kèm `3` unit tests & MCP/CLI helpers |
| **Command Wrappers & Scaffold (`scripts/fw.py`, `justfile`)** | **Implemented & Verified** | `just list/build/test/dev/check/new-app/archive-walkthrough`; app mẫu tạo từ `new-app` pass `cargo clippy --all-targets -D warnings` |
| **L2 `comp-egui-kit`** (DPI, built-in Noto Sans, Theme `PaletteTokens::app_clear_color`, Vector/SVG Icons, `rfd`/XDG Portal `PickColor`, `color_picker_dialog`, `segmented_control`, `dual_list_organizer_with_priority`, `floating_panel`, panel nhiều tab, `PanelChrome`/`SidebarDockStyle::{Card, CardTransparent, Seamless}`, `sidebar_seamless_splitter`, `sidebar_spring_reserving`, `labeled_scrubber` `22pt` uniform `< [num] >`, `popup_menu_with_options`, `dialog_footer` / `DialogFooterSpec`) | **Implemented & Verified** | `38/38` unit tests trong `comp-egui-kit` + kiểm chứng tích hợp E2E & screenshot Dark/Light trên Viewer, Manager, Editor |
| **L2 `comp-egui-viewport`** (`AutoFit`, `TiledViewportPool` `512×512`, `ThumbnailTexturePool`, `reader`, FPS-invariant `compute_scroll_zoom_factor`, `window_control`) | **Implemented & Verified** | `17/17` unit tests trong `comp-egui-viewport` + OpenGL verification |
| **L2 `comp-image` / `comp-dir-scan` / `comp-open`** (`24+` codecs + CBZ/ZIP/PDF + `.ora`/`.psd`, lazy `libheif.so.1`/`libturbojpeg.so.0`, `ThumbnailDiskCache`, `name-first` scan `0` eager `stat`, `VolumeIoGate` probe, `48` MIME + `VirtualEntryRef`) | **Implemented & Verified** | `9/9` `comp-image`, `5/5` `comp-dir-scan`, `3/3` `comp-open` + `strace` & ma trận ổ đĩa thật |
| **Tách Repo L1+L2 Thuần & CI (`0.1.7-dev`)** | **Implemented & Verified** | `just check` + `cargo check --locked` pass trọn `13` crates (`0` Cargo manifest warnings, `0` L3 crates); `.github/workflows/ci.yml` (`ubuntu-24.04` + `windows-latest`) đã thiết lập |
| **L1 Full Child Process Supervisor (Backoff, Circuit Breaker & Credit Backpressure — `post-phase-9-backlog.md` #3)** | **Deferred (RFC Next)** | Đã có lớp sơ bộ (`fw-shell::child` + `fw-ipc`); phần supervisor policy nâng cao chờ RFC thiết kế riêng |

## Giới hạn hiện tại (Ghi nhận trung thực)
1. **Môi trường OS & Backend đã kiểm chứng**: Đã kiểm chứng trực tiếp GUI OpenGL trên Linux **KDE Plasma Wayland (`1.25×`)**, **X11 via Xwayland (`1.25×`)**, và **mô phỏng biến môi trường GNOME X11/Wayland (`GDK_SCALE=2`)** (`0` double scaling). **Windows (`fw_ipc::server` mới có `#[cfg(all(feature = "server", unix))]`, cần stub/named-pipe để các host L3 biên dịch full trên Windows)** và **GNOME Shell thật** đã có unit tests DPI + job `windows-check` trong CI, chưa chạy trực tiếp trên máy Windows/GNOME thật.
2. **Định dạng nén đặc thù & Tier-3 Streaming**: Archive `.cbz`/`.zip` dùng `zip` crate, `.pdf` rasterize qua Poppler (`pdfinfo` + `pdftoppm`); một số định dạng nén block phức tạp (`WebP`/`AVIF`/`JXL`/`EXR`) vượt `ram_budget_mib` trả về `RamBudgetExceeded`.
