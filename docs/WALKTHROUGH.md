# Nhật ký Triển khai Dự án (`WALKTHROUGH.md`)

Tài liệu tóm tắt các kết quả kiến trúc và kiểm chứng qua từng giai đoạn của workspace `photon-framework`.
*(Khi tệp vượt quá 220 dòng và có trên 2 phase, chạy `python3 scripts/archive_walkthrough.py` để tự động chuyển các phase cũ sang `docs/archive/walkthrough-archive.md`.)*

- Lịch sử các phase trước đã được lưu trữ tại: [docs/archive/walkthrough-archive.md](archive/walkthrough-archive.md)

## Phase 10.2 — Panel nhiều tab trên title & sidebar full-height (`0.1.7-dev`)

- **Mục tiêu**: Cho phép một sidebar panel mang nhiều tab trên thanh tiêu đề, chuyển Tool Options của Editor thành panel tab (`<Tên công cụ> Options` + `History`) trong right sidebar, và chuẩn hóa sidebar ưu tiên mở rộng hết chiều cao, không tự float.
- **Kết quả chính**:
  - **L2 `comp-egui-kit::sidebar`**: Thêm `SidebarPanelTab { id, label }`, `SidebarPanelSpec::tabs`, `sidebar_panel_tabbed`, `floating_panel_tabbed`; `SidebarPanelOutcome` bổ sung `active_tab` + `tab_rects`. Tab vẽ bằng painter (hover, gạch chân accent), index tự kẹp, body nhận tab đang chọn, kéo tiêu đề/close/pin/float/collapse giữ nguyên. Thêm unit test `tabbed_panel_renders_tabs_and_clamps_active_index` (`31/31`).
  - **L3 Editor**: Bỏ Tool Options bar dưới document tabs; right dock gom tab động **`Move Options` / `Hand Options` / ... + `History`**, nội dung tool options dời sang `right_panels.rs`; `active_utility_tab` được persist (serde default tương thích state cũ). Chiều cao panel tính từ chiều cao dock thật (không phụ thuộc ScrollArea nội dung) nên 2 panel chia đều và lấp đầy dock; trạng thái floating cũ bị hạ về dock khi nạp, floating chỉ còn là thao tác chủ động.
  - **Kiểm chứng**: GUI thật XWayland `1.25×` (IPC `debug screenshot`/`ui-tree`/`ui-action`): tab `History` chuyển body đúng, `Hand` đổi nhãn thành `Hand Options`, 1920×988 và 1024×620 đều full-height, Dark + Light; `just check` PASS ở `photon-framework` và `photon`.

## Phase 10.3 — Command Wrappers, Child-Process IPC, Window Resize/Wake-Up/Restore & Docs Normalization (`0.1.7-dev`)

- **Mục tiêu**: Chuẩn hóa bộ command wrapper (`scripts/fw.py` + `justfile`), bổ sung hạ tầng sơ bộ giao tiếp tiến trình con ở L1 (`fw-shell::child`, `fw-ipc`), hoàn thiện cơ chế điều khiển cửa sổ đa-frame an toàn cho Wayland/X11/Windows (`fw-observe`, `fw-automation`, `fw-cli`, `comp-egui-viewport::window_control`), đồng bộ quy tắc `sidebar_spring_reserving`, và thu gọn tài liệu + `WALKTHROUGH.md`.
- **Kết quả chính**:
  - **L1 (`fw-shell::child`, `fw-ipc`, `fw-observe`, `fw-automation`, `fw-cli`)**: Thêm `ChildSpec` / `ChildHandle` (`wait_socket_ready`, `SIGTERM -> SIGKILL` `terminate`) & `StdioChildPipe` (NDJSON bounded `1 MiB`); thêm `wait_for_ready_status` & `graceful_shutdown` trên `fw-ipc::client`; mở rộng `DebugRequest::{ResizeWindow, WindowControl}` (`WakeUp`, `Restore`, `Unmaximize`, `Maximize`, `Minimize`) + `WindowGeometryReport`, automation steps và MCP schema helpers.
  - **L2 (`comp-egui-viewport::window_control`, `comp-egui-kit::{theme,sidebar,widgets}`)**: Thêm `WindowCommandController` xử lý tuần tự đa-frame `Maximized(false)` / `Fullscreen(false)` → `InnerSize` → kiểm chứng hội tụ `content_rect` kèm `3` unit tests; bổ sung `PaletteTokens::app_clear_color` & `SidebarDockStyle::CardTransparent` cho quy ước màu 3 tầng (wrapper & gutter trùng `bg_app`), chuẩn hóa `PanelChrome`/`SidebarDockStyle::{Card,Seamless}`, `sidebar_seamless_splitter` overlay 1pt hairline cho Editor, header `30pt` chuẩn, body khôi phục `item_spacing.y`, `sidebar_spring_reserving`, và `labeled_scrubber` `22pt` đồng đều (`comp-egui-kit 38/38`).
  - **Command Wrapper & Docs**: Tạo `scripts/fw.py` (`list`, `build`, `test`, `dev`, `new-app` tạo app 6-crate hoàn chỉnh, `check`), nâng cấp `scripts/archive_walkthrough.py` (ngưỡng dòng + dung lượng), chuẩn hóa `docs/` và xoay vòng `WALKTHROUGH.md`.
