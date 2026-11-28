# Kiến trúc Photon Framework Workspace (`0.1-dev`)

> **Ghi chú giai đoạn**: Dự án đang ở giai đoạn hoàn thiện hạ tầng **L1 (`photon-framework`) + L2 (`Shared Components`)** và kiểm chứng thực tế trên **`image-viewer`** (bao gồm tổ chức App-local components). Hai ứng dụng `image-browser` và `image-editor` nằm trong lộ trình tiếp theo.

## 1. Mô hình Ba Tầng & Phân định Shared vs App-Local Components

### L1 — Deep Framework (`crates/framework/*`)
Hạ tầng sâu hoàn toàn độc lập với GUI, image codec và domain ứng dụng:
- `fw-protocol`: Hợp đồng `Envelope<C>`, `ProtocolCommand`, `CommandResponse`, `ProtocolError`, `ClientKind`, `UiText`.
- `fw-storage`: Quản lý định danh `AppBranding` / `AppIdentity`, đường dẫn cô lập theo `(app_id, profile, instance_id)`, lưu trữ nguyên tử có phục hồi lỗi, và nhật ký lệnh `Journal` (`commands.jsonl`).
- `fw-runtime`: Actor điều phối `AppCore` tùy chọn (`CoreRuntime`, `CoreHandle`, `RuntimeContext`), kiểm tra xung đột `expected_revision` và bộ nhớ đệm `idempotency_key` giới hạn kích thước.
- `fw-observe`: Hợp đồng debug độc lập GUI (`CapabilitySet`, `ReadinessMilestones`, `DebugRequest`/`DebugResponse`, `ScreenshotArtifact`, `UiTreeReport`, `SemanticNode`), `DebugRouter` có deadline, và JSONL tracing subscriber opt-in.
- `fw-ipc`: Giao thức NDJSON qua Unix domain socket (`0o600` + kiểm tra UID `SO_PEERCRED`), khung tin giới hạn kích thước, tách riêng feature `client` và `server`.
- `fw-cli`: Tiện ích in JSON ổn định và cầu nối MCP (`2024-11-05`) qua `stdio`.
- `fw-shell`: Khóa khởi chạy độc quyền `flock` (`LaunchLock`) và đăng ký phiên chạy (`InstanceRegistrationGuard`).
- `fw-automation`: Phát lại nhật ký lệnh (`replay`) trong sandbox cô lập và trình chạy kịch bản tự động JSON/JSONL ngoài actor.

### L2 — Shared Components (`crates/components/*`)
Các thư viện chức năng chọn lọc để tái sử dụng giữa Viewer, Browser và Editor — **không bọc hay thay thế `egui`**, không phụ thuộc L1/L3:
- `comp-image` *(Non-GUI)*: Giải mã PNG/JPEG có kiểm tra trần kích thước/số điểm ảnh trước khi cấp phát bộ nhớ, mã hóa PNG/JPEG phục vụ chụp màn hình ngoài luồng GUI và tạo fixture kiểm thử.
- `comp-egui-viewport` *(Direct `egui` helper)*: Phép tính hình học `fit / zoom / pan`, `GenerationTextureCache` (chỉ nạp lại GPU texture khi `content_generation` đổi), callback chụp `ViewportCommand::Screenshot` và `SemanticCollector`.
- `comp-egui-kit` *(Direct `egui` cross-desktop kit cho GNOME, KDE Plasma, Windows)*:
  - `dpi`: `PlatformDpiProbe`, `resolve_scale_state`, `DpiController` chuẩn hóa DPI, `UI Scale`, `Font Scale` và triệt tiêu lỗi double scaling trên GNOME Wayland/X11.
  - `fonts`: `FontManager` kết hợp built-in fonts với `egui_system_font_provider` + `fontique` (`fontconfig-dlopen` trên Linux, `DirectWrite` trên Windows), tự chọn font UI bản địa (`Adwaita Sans`/`Cantarell`, `Noto Sans`, `Segoe UI`) bằng cơ chế `mmap` không sao chép bộ nhớ.
  - `theme`: `PaletteTokens` trung tính chuẩn Studio (`Dark` / `Light`), `ThemeMode` (`System` / `Dark` / `Light` đồng bộ `ThemePreference`), `DesignTokens` và `ThemeController` có kiểm tra thay đổi (0 chi phí cấp phát mỗi frame khi cấu hình giữ nguyên).
  - `icons`: Bộ biểu tượng vector vẽ trực tiếp bằng `egui::Painter`, sắc nét ở mọi mức DPI và loại bỏ hoàn toàn hiện tượng thiếu ký tự (`▯`).
  - `dialogs`: `PendingDialog` bọc `rfd` chạy bất đồng bộ ngoài luồng GUI (XDG Desktop Portal trên GNOME/KDE, Win32 `IFileDialog` trên Windows), tự đánh thức `ctx.request_repaint()` khi chọn xong tệp.
  - `widgets`: Các điều khiển dùng chung (`button`, `icon_button`, `toolbar_separator`, `section_heading`, `key_value_row`, `status_banner`) trả về `egui::Response` gốc.

### L3 — Applications & App-Local Components (`crates/apps/*`)
- **Nguyên tắc App-local**: Các thành phần giao diện gắn với trạng thái và hành vi riêng của một ứng dụng được giữ nội bộ trong crate GUI của ứng dụng đó (`crates/apps/image-viewer/gui/src/components/*`), không tách crate rời hay đẩy lên L2 khi chưa có ứng dụng thứ hai dùng lại:
  - `top_bar.rs`: Thanh điều hướng ảnh của Viewer (`Open`, `Prev`, `Next`, `Zoom -/+`, `Fit / Reset`, `Appearance`, `Info`, `Quit`).
  - `canvas_stage.rs`: Vùng hiển thị ảnh trung tâm kèm kéo chuột pan và cuộn chuột zoom của Viewer.
  - `inspector_panel.rs`: Ngăn bên phải hiển thị metadata tệp ảnh đang mở và thông số chẩn đoán DPI/Font trực tiếp.
  - `appearance_popover.rs`: Cửa sổ nổi chỉnh nhanh `Theme`, `UI Scale`, `Font Scale` và `Display Font` lưu vào `ui_state.json`.
  - `status_bar.rs`: Thanh trạng thái dưới cùng hiển thị vị trí playlist và tóm tắt tỷ lệ hiển thị.

---

## 2. Cơ chế Chuẩn hóa DPI & Chống Double Scaling (GNOME / KDE / Windows)

Trong `egui-winit`, hệ số điểm ảnh vật lý được tính theo công thức:
`pixels_per_point = egui_ctx.zoom_factor() * window.scale_factor()`.

`comp-egui-kit::dpi` đảm bảo tính nhất quán trên mọi môi trường thông qua 4 quy tắc bất biến:
1. **Không bao giờ nhân `native_pixels_per_point`, `GDK_SCALE` hoặc `Xft.dpi / 96` vào `ctx.set_zoom_factor(...)`**: `effective_zoom_factor` chỉ bằng đúng `user_ui_scale` (`0.50..=2.50`, mặc định `1.0`). Nhờ đó trên GNOME Wayland 200% kể cả khi môi trường có `GDK_SCALE=2`, `effective_pixels_per_point` luôn chuẩn xác bằng `2.0` thay vì bị nhân đôi thành `4.0`.
2. **Trên X11 (GNOME X11 / Xwayland / KDE X11) và Windows, cố định `os_text_scale = 1.0`**: Trên GNOME X11, `gsd-xsettings` đã nhân sẵn `Gdk/WindowScalingFactor × text-scaling-factor` vào `Xft.dpi`, và `winit` đã đưa giá trị này vào `window.scale_factor()`. Giữ `os_text_scale = 1.0` ngăn chặn việc nhân trùng `text-scaling-factor` lần thứ hai.
3. **Trên GNOME Wayland thuần, tách biệt `text-scaling-factor`**: Giao thức `wp_fractional_scale_v1` của Mutter chỉ báo tỷ lệ màn hình, không gộp `text-scaling-factor` trợ năng của GNOME. `PlatformDpiProbe` đọc `text-scaling-factor` một lần lúc khởi tạo để áp dụng riêng vào `os_text_scale` cho cỡ chữ, kèm chốt bảo vệ tự trả về `1.0` nếu phát hiện `native_pixels_per_point` đã khớp `Xft.dpi / 96`.
4. **Không nhân tích lũy cỡ chữ theo frame**: `ThemeController` luôn tính cỡ chữ từ hằng số gốc `DesignTokens::TEXT_* × effective_font_scale` và chỉ cập nhật `Style` khi giá trị cấu hình thay đổi.
