# Trạng thái Dự án (`STATE.md`)

- **Phiên bản hiện tại**: `0.1.0-dev` (Tag khởi tạo: `v0.1-dev`)
- **Giai đoạn hiện tại**: **Đang thực hiện giai đoạn Framework (`photon-framework` — Hoàn tất Phase 1, chuẩn bị mở rộng Phase 2 Shared & App-Local GUI Components)**
- **Phạm vi ứng dụng hiện tại**:
  - `image-viewer`: Ứng dụng hiển thị ảnh đơn giản phục vụ kiểm chứng toàn bộ hợp đồng của tầng framework (L1) và shared components (L2), chưa triển khai sâu các tính năng sản phẩm nâng cao.
  - `image-browser`: Chưa triển khai (thuộc Roadmap giai đoạn tiếp theo).
  - `image-editor`: Chưa triển khai (thuộc Roadmap giai đoạn tiếp theo).

## Bảng phân loại Trạng thái Phase 1 (`Implemented` / `Verified` / `Deferred`)

| Hạng mục | Phân loại | Bằng chứng kiểm chứng |
|---|---|---|
| L1 `fw-protocol`, `fw-storage`, `fw-runtime`, `fw-observe`, `fw-ipc`, `fw-cli`, `fw-shell`, `fw-automation` | **Implemented & Verified** | 16/16 crate pass `clippy -D warnings`, `cargo test --workspace`, `check_deps.py` (0 GUI/decoder/app ở L1) |
| Cô lập đa ứng dụng `(app_id, profile, instance_id)` & 2 `AppCore` độc lập | **Implemented & Verified** | `crates/framework/fw-ipc/tests/multi_app_isolation.rs` + `fw-storage` unit tests |
| L2 `comp-image` (PNG/JPEG decode có trần kích thước, PNG/JPEG encode) | **Implemented & Verified** | Unit test + fault tests (`file_not_found`, `corrupt_image`, `dimensions_exceeded`) |
| L2 `comp-egui-viewport` (fit/zoom/pan math, `GenerationTextureCache`, `ViewportCommand::Screenshot`, `SemanticCollector`) | **Implemented & Verified** | Unit tests không cửa sổ + E2E GUI thật trên Wayland |
| L3 Verification Viewer (`viewer-protocol`, `viewer-core`, `viewer-host`, `viewer-headless`, `viewer-cli`, `viewer-gui`) | **Implemented & Verified** | Chạy thật cả `headless` (`env -u DISPLAY -u WAYLAND_DISPLAY`) và `gui` (`eframe 0.37` `glow`), so khớp 100% `NormalizedViewerState` |
| Screenshot framebuffer OpenGL thật + Barrier `min_generation` + GUI Click thật + MCP `2024-11-05` | **Implemented & Verified** | `artifacts/verified_gui_cyan.png` & `artifacts/verified_gui_red_after_click.png` đã kiểm tra cả tự động lẫn trực quan |
| Phase 2: Shared GUI Components (`comp-egui-kit`: DPI/anti-double-scale GNOME/KDE/Win, fonts, theme, native dialogs) & App-local Viewer components | **Planned (Next Step)** | Đã hoàn tất phân tích thiết kế & đo xong baseline hiệu năng Phase 1 ("Trước") |
| `photon-image-browser` & `photon-image-editor` | **Deferred (Roadmap)** | Không tạo crate rỗng ở giai đoạn hiện tại |

## Giới hạn hiện tại (Ghi nhận trung thực)
1. **Hỗ trợ hệ điều hành của IPC**: `fw-ipc` hiện triển khai đầy đủ trên Unix domain socket (`Linux`/`Unix` với `0o600` + `SO_PEERCRED` UID check); Named Pipe cho Windows đang ở dạng stub trả lỗi rõ ràng.
2. **Font mặc định của `egui` ở Phase 1**: `epaint_default_fonts` (`Ubuntu-Light`) thiếu một số ký tự hình học Unicode (như `◀`/`▶` trên nút toolbar hiện vẽ ô vuông `▯`) — đã được đưa vào mục tiêu xử lý trực tiếp ở Phase 2 thông qua `egui_system_font_provider` (`fontique`) + vector icon vẽ trực tiếp.
3. **Phạm vi Replay**: Replay phát lại tuần tự các lệnh nghiệp vụ có `is_replayable() == true` trong `ViewerCore` độc lập để đối chiếu `NormalizedViewerState`; không phát lại lệnh `quit` hoặc hiệu ứng cửa sổ hệ điều hành.
