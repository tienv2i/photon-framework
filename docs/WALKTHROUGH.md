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
    - Tách gọn `top_bar.rs`, `canvas_stage.rs`, `inspector_panel.rs` (hiển thị metadata ảnh + chẩn đoán DPI/Font thời gian thực), `appearance_popover.rs` (đổi trực tiếp Theme, UI Scale, Font Scale, Display Font lưu vào `ui_state.json`) và `status_bar.rs`.
  - **Bảo toàn & Hiệu năng**: `viewer-headless` và `viewer-cli` giữ nguyên 0% dependency GUI; toàn bộ kịch bản hồi quy A–G và đối chiếu benchmark Trước/Sau được cập nhật đầy đủ trong `docs/TEST-REPORT.md`.
