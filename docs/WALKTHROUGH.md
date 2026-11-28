# Nhật ký Triển khai Dự án (`WALKTHROUGH.md`)

Tài liệu tóm tắt các kết quả kiến trúc và kiểm chứng qua từng giai đoạn của workspace `photon-framework`.
*(Khi tệp vượt quá 220 dòng và có trên 2 phase, chạy `python3 scripts/archive_walkthrough.py` để tự động chuyển các phase cũ sang `docs/archive/walkthrough-archive.md`.)*

## Phase 1 — Deep Framework (`L1`), Cô lập Headless/CLI & Verification Viewer (`0.1-dev`)

- **Mục tiêu**: Thiết lập 1 Git repository / 1 Cargo workspace duy nhất theo PLAN v6, bóc tách và nâng cấp tầng hạ tầng sâu `fw-*` từ `tienv2i/photon`, trích 2 component tối giản (`comp-image`, `comp-egui-viewport`) và kiểm chứng toàn trình qua ứng dụng `image-viewer` đơn giản.
- **Kết quả chính**:
  - Hoàn thiện 8 crate L1 (`fw-protocol`, `fw-storage`, `fw-runtime`, `fw-observe`, `fw-ipc`, `fw-cli`, `fw-shell`, `fw-automation`) hoàn toàn không phụ thuộc GUI hay image decoder; bổ sung cô lập `(app_id, profile, instance_id)`, bộ nhớ đệm `idempotency_key`, giới hạn khung NDJSON `1 MiB`, kiểm tra UID `SO_PEERCRED` và router debug có deadline.
  - Tách riêng `viewer-headless` (`3.84 MiB`, chạy sạch khi gỡ `DISPLAY`/`WAYLAND_DISPLAY`), `viewer-cli` (`2.15 MiB`, 0 GUI/decoder/actor, tích hợp MCP `2024-11-05` `stdio`) và `viewer-gui` (`11.58 MiB` trên `eframe 0.37` `glow`).
  - Vượt qua toàn bộ kịch bản kiểm chứng A–G (screenshot OpenGL thật trên Wayland 125% fractional scale, click nút GUI thật qua `raw_input_hook`, replay `divergences = 0`, 9 bài kiểm thử lỗi và cô lập 2 `AppCore` trùng tên instance).

## Phase 2 — Shared GUI Kit (`comp-egui-kit`) & App-Local Viewer Components

- **Mục tiêu**: Xây dựng bộ Shared GUI Components mỏng dựa trên `egui 0.37` hỗ trợ đồng nhất **GNOME (Wayland/X11), KDE Plasma và Windows** (đặc biệt xử lý triệt để lỗi double scaling), đồng thời tổ chức lại các thành phần đặc thù của Image Viewer thành App-local components mà không phá vỡ khả năng headless, CLI, IPC, MCP hay automation.
- **Kết quả chính**:
  - **L2 `crates/components/comp-egui-kit`**:
    - `dpi`: Triển khai `PlatformDpiProbe`, `resolve_scale_state` và `DpiController` tách biệt `native_pixels_per_point`, `user_ui_scale` (`set_zoom_factor`) và `effective_font_scale`; chặn hoàn toàn double scaling từ `GDK_SCALE` / `Xft.dpi` trên GNOME Wayland và GNOME X11.
    - `fonts`: Tích hợp `egui_system_font_provider` + `fontique` (`fontconfig-dlopen` trên Linux, `DirectWrite` trên Windows) nạp font bằng `mmap`, tự động chọn họ chữ bản địa (`Adwaita Sans`/`Cantarell`, `Noto Sans`, `Segoe UI`) kèm fallback đa ngôn ngữ (Tiếng Việt, CJK).
    - `theme` & `icons`: Chuyển bảng màu trung tính Studio (`Dark`/`Light`/`System` qua `ThemePreference`) và `DesignTokens` sang `egui`; bổ sung `icons` vẽ vector trực tiếp trên `Painter`, khắc phục triệt để lỗi ô vuông `▯` của ký tự Unicode trên nút điều hướng ở Phase 1.
    - `dialogs` & `widgets`: Bổ sung `PendingDialog` gọi `rfd` bất đồng bộ ngoài luồng GUI (XDG Desktop Portal trên GNOME/KDE, Win32 `IFileDialog` trên Windows) và bộ shared widgets trả về `egui::Response` gốc.
  - **L3 App-local Components (`crates/apps/image-viewer/gui/src/components/*`)**:
    - Tách gọn `top_bar.rs`, `canvas_stage.rs`, `inspector_panel.rs` (hiển thị metadata ảnh + chẩn đoán DPI/Font thời gian thực), `appearance_popover.rs` (đổi trực tiếp Theme, UI Scale, Font Scale, Display Font) và `status_bar.rs`.

## Phase 3 — Fast Image Loading, Adaptive I/O, Virtualized Filmstrip & Per-App Build/Install/Config

- **Mục tiêu**: Tách hoàn toàn đường găng hiển thị ảnh đầu tiên khỏi việc quét thư mục lớn, điều tiết I/O thích ứng theo từng ổ đĩa (`SSD` vs `HDD` vs `NTFS/FUSE`), xây dựng pipeline thumbnail có trần RAM/GPU cùng thanh Filmstrip ảo hóa `O(visible)` ở tầng App-local, đồng thời chuẩn hóa hệ thống `build`, `install`, `install-dev` và `config.json` độc lập cho từng ứng dụng.
- **Kết quả chính**:
  - **L2 `comp-image` & `comp-dir-scan`**:
    - Bổ sung đọc nhanh header **EXIF Orientation (`1..=8`)** cho cả JPEG (`APP1`) và PNG (`eXIf`) cùng bộ tạo thumbnail giữ nguyên tỷ lệ khung hình theo bậc kích thước chuẩn **`128 / 192 / 256 / 384 px`**.
    - Tạo `comp-dir-scan` thuần dữ liệu: quét thư mục `name-first` theo lô (`batch_size = 256`) có cờ hủy hợp tác `AtomicBool` (chứng minh bằng `strace`: **0 lời gọi `stat` lên 999 tệp anh em** trong thư mục 1.000 tệp), sắp xếp tự nhiên bảo toàn `PathBuf` gốc không mất mát dữ liệu và tự nhận diện `tmpfs`, `LocalSsd (ROTA=0)`, `RotationalHdd (ROTA=1)`, `SlowMountOrFuse`, `NetworkOrRemote`.
  - **L3 `ViewerCore` Zero-Wait & `VolumeIoGate` (`viewer-core`)**:
    - Mở 1 ảnh đơn giải mã và xuất `content_ready` ngay (`~3.4–3.9 ms` ngay cả trong thư mục `10.000` tệp trên HDD cơ học `ext4`/`ntfs`), sau đó hợp nhất danh sách quét nền theo `ItemId` ổn định mà không giải mã lại ảnh hay reset zoom/pan.
    - `VolumeIoGate` giữ 1 slot riêng cho Foreground, cache thông tin thiết bị theo thư mục cha và tự động chặn/hoãn tác vụ nền trên ổ `Conservative` khi ảnh chính đang đọc (`deferred_bg_admissions` được ghi nhận đầy đủ qua `query io-diagnostics`).
  - **L3 App-Local Virtualized Filmstrip (`viewer-gui`)**:
    - Triển khai `filmstrip.rs` trên `ScrollArea::horizontal().show_viewport` (mặc định OFF `0 B` chi phí; khi ON với `10.000` ảnh chỉ tạo đúng `26` UI semantic nodes), `thumbnail_coordinator.rs` (hàng đợi `<= 64`, RAM LRU `32 MiB`, Negative Error Cache `15s` TTL) và `thumbnail_textures.rs` (GPU LRU `32 MiB`, `<= 3` uploads/frame, thu hồi ngay 100% VRAM thumbnail khi tắt strip). Khắc phục luôn độ tương phản chữ của nút `Secondary` trên nền sáng (`Color32::PLACEHOLDER`).
  - **Per-App Build / Install / `install-dev` & Independent Config (`justfile`, `scripts/app.py`, `ViewerConfig`)**:
    - Tách bạch `config.json` bền vững của từng app (`~/.config/photon-image-viewer[-dev]/config.json`, quản lý offline qua `photon-image-viewerctl config {path,show,init,validate}`) khỏi `ui_state.json` của từng cửa sổ.
    - Hỗ trợ `just build viewer`, `just build-headless viewer`, `just install-user viewer` và `just install-dev viewer` (tạo bộ `-dev` + `.Dev.desktop` chạy song song cô lập 100% với bản Prod và không đụng tới bộ `photon` cũ trên máy).
