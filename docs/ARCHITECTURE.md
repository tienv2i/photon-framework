# Kiến trúc Photon Framework (`0.1.7-dev`, Pure L1 + L2)

> **Phạm vi**: Tài liệu này đặc tả kiến trúc hai tầng nền tảng trong repository **`photon-framework`** (`L1` + `L2`). Bộ ứng dụng đầu cuối **L3** (`photon-image-viewer`, `photon-image-manager`, `photon-image-editor`) được phát triển và kiểm chứng tại repository [`tienv2i/photon`](https://github.com/tienv2i/photon).

## 1. Mô hình Hai Tầng trong `photon-framework` & Ranh giới Crate

### L1 — Deep Framework (`crates/framework/*`, `8` crates)
Hạ tầng sâu hoàn toàn độc lập với GUI, image codec và domain ứng dụng:
- `fw-protocol`: Hợp đồng `Envelope<C>`, `ProtocolCommand`, `CommandResponse`, `ProtocolError`, `ClientKind`, `UiText`.
- `fw-storage`: Định danh `AppBranding` / `AppIdentity`, đường dẫn cô lập theo `(app_id, profile, instance_id)` (`config.json` tách khỏi `ui_state.json`), ghi JSON/bytes nguyên tử tự phục hồi lỗi, `RecentItemsFile` (`recent.json`), và nhật ký `Journal`.
- `fw-runtime`: Actor điều phối `AppCore` (`CoreRuntime`, `CoreHandle`, `RuntimeContext`), kiểm tra `expected_revision` và bộ đệm `idempotency_key`.
- `fw-observe`: Hợp đồng debug độc lập GUI (`CapabilitySet`, `ReadinessMilestones`, `DebugRequest`/`DebugResponse` gồm `Screenshot`, `UiTree`, `GuiAction`, `ResizeWindow`, `WindowControl`, `Inspect`), `DebugRouter` có deadline, JSONL tracing subscriber.
- `fw-ipc`: Giao thức NDJSON qua Unix domain socket (`1 MiB` max, `0o600` + kiểm tra UID `SO_PEERCRED`), tách riêng feature `client` (kèm `wait_for_ready_status` & `graceful_shutdown` cho tiến trình con) và `server`.
- `fw-cli`: Tiện ích in JSON ổn định, cầu nối MCP (`2024-11-05`) qua `stdio` và helper schema/parse dùng chung cho lệnh điều khiển cửa sổ (`window_resize_tool_def`, `window_control_tool_def`).
- `fw-shell`: Khóa khởi chạy độc quyền `flock` (`LaunchLock`), đăng ký phiên chạy (`InstanceRegistrationGuard`) và module sơ bộ quản lý tiến trình con **`fw_shell::child`** (`ChildSpec`, `ChildHandle` với `wait_socket_ready` & `SIGTERM -> SIGKILL` `terminate`, và `StdioChildPipe` NDJSON bounded `1 MiB`).
- `fw-automation`: Phát lại nhật ký lệnh (`replay`) trong sandbox cô lập và trình chạy kịch bản tự động JSON/JSONL (hỗ trợ `dispatch`, `query_assert`, `wait_status`, `screenshot`, `resize_window`, `window_control`).

### L2 — Shared Components (`crates/components/*`, `5` crates)
> Xem tài liệu chi tiết từng API tại [`docs/COMPONENTS.md`](COMPONENTS.md). **Luôn ưu tiên sử dụng và mở rộng trực tiếp `comp-*` sẵn có thay vì tạo crate mới.**

Các thư viện chức năng chọn lọc để tái sử dụng giữa các ứng dụng L3 (`Image Viewer`, `Image Manager`, `Image Editor`) — **không bọc hay thay thế `egui`**, không phụ thuộc L1/L3:
- `comp-image` *(Non-GUI)*: Giải mã đa định dạng + `.ora`/`.psd` stack + `.cbz`/`.zip`/`.pdf` container (`container.rs`), lazy `dlopen("libheif.so.1")` và `dlopen("libturbojpeg.so.0")` (`0.00 ms` startup overhead), **3 chế độ `DecodeBudget`** (`SingleTexture` / `TiledLod` / `StreamedOverview`), xoay EXIF (`1..=8`), `ThumbnailDiskCache` (QOI `.phth`), và mã hóa RGBA8.
- `comp-dir-scan` *(Non-GUI, 0 image decoder)*: Quét thư mục `name-first` theo lô (`batch_size = 256`) có cờ huỷ hợp tác `AtomicBool` (**0 lời gọi `stat()` háo hức**), sắp xếp tự nhiên bảo toàn `PathBuf`, dò phương tiện lưu trữ (`tmpfs`/`SSD`/`HDD`/`FUSE`/`Network`), cùng `browser` (sorting/filtering/range) và `fs_ops` (Trash/Copy/Move/Rename).
- `comp-open` *(Non-GUI, 0 image decoder)*: Bảng định dạng + container dùng chung (`cbz/zip/pdf/ora`, `48` MIME), `VirtualEntryRef` (`photon-zip://`, `photon-pdf://`), magic-byte sniffer, giải mã `file://` URI, mở rộng thư mục và bộ lọc hộp thoại OS.
- `comp-egui-viewport` *(Direct `egui` helper)*: Hình học `fit / zoom / pan`, `compute_startup_window_fit` (`AutoFit`), FPS-invariant `compute_scroll_zoom_factor`, `compute_edge_nav_overlap`, `GenerationTextureCache`, `TiledViewportPool` (`512×512` `glTexSubImage2D`), `ThumbnailTexturePool`, `reader` (Dual spread + Manhwa strip), `ViewportCommand::Screenshot`, `SemanticCollector`, và `window_control` (`WindowCommandController` đa-frame cho resize/wake-up/restore an toàn trên Wayland/X11/Windows).
- `comp-egui-kit` *(Direct `egui` UI Kit cho GNOME, KDE Plasma, Windows)*: `dpi`, `fonts` (duy nhất `NotoSans-Regular.ttf` `0` OS font scan + `FontSourcePolicy`), `theme`, `icons` (vector + SVG), `dialogs::{system, custom, color_picker}` (`DialogFooterSpec` + deferred draft pattern), `sidebar` (dock + floating multi-edge resize, tabbed panels, `sidebar_spring` / `sidebar_spring_reserving`), `drop_target` và `widgets`.

## 2. Command Wrappers (`justfile` + `scripts/fw.py`)

- `just list` / `just build` / `just test` / `just dev` / `just check` / `just check-l1` / `just check-l2`: điều phối nhanh theo layer (`l1`, `l2`) hoặc từng crate.
- `just new-app <slug> --dest <dir>`: khởi tạo ứng dụng 6-crate Automation-First mới (`protocol`, `core`, `host`, `headless`, `cli`, `gui`) gắn sẵn `DebugRouter` + `WindowCommandController` trên `photon-framework`.
- `just archive-walkthrough`: tự động xoay vòng các phase cũ trong `docs/WALKTHROUGH.md` sang `docs/archive/walkthrough-archive.md` theo ngưỡng dòng & dung lượng.

## 3. Cơ chế Chuẩn hóa DPI & Chống Double Scaling (GNOME / KDE / Windows)

`comp-egui-kit::dpi` duy trì 4 bất biến:
1. Không bao giờ nhân `native_pixels_per_point`, `GDK_SCALE` hay `Xft.dpi / 96` vào `ctx.set_zoom_factor(...)` (`effective_zoom_factor == user_ui_scale`).
2. Trên X11 và Windows, cố định `os_text_scale = 1.0`.
3. Trên GNOME Wayland thuần, chỉ áp dụng `text-scaling-factor` vào `os_text_scale` khi chưa bị gộp vào `native_pixels_per_point`.
4. Không nhân tích lũy `Style.text_styles` qua từng frame.

## 3. Tự động hóa CI & Tính sẵn sàng Đa nền tảng

- [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) chạy trên cả **`ubuntu-24.04`** (`check_deps.py`, `cargo fmt --check`, `clippy --locked -D warnings`, `cargo test --locked --workspace`, `fw-ipc --features server`) và **`windows-latest`** (`cargo check/test --locked --workspace`).
- Lưu ý nền tảng Windows: `fw-ipc` hiện cung cấp `client` fallback cho `not(unix)` nhưng `fw_ipc::server` mới triển khai trên `#[cfg(all(feature = "server", unix))]` — các ứng dụng L3 (`*-host`) cần bổ sung transport/stub `server` cho Windows trước khi build full stack GUI/Headless trên Windows.
