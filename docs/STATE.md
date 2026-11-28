# Trạng thái Dự án (`STATE.md`)

- **Phiên bản hiện tại**: `0.1.0-dev`
- **Giai đoạn hiện tại**: **Hoàn tất Phase 1 & Phase 2 (`photon-framework` + `comp-egui-kit` + App-Local Viewer UI); đã hoàn thành phân tích kiến trúc cho Phase 3 (Fast Image Loading, Adaptive I/O, Thumbnail Pipeline & Filmstrip)**
- **Phạm vi ứng dụng hiện tại**:
  - `image-viewer`: Ứng dụng kiểm chứng thực tế kiến trúc 3 tầng, Shared GUI Kit đa nền tảng và App-local components.
  - `image-browser`: Chưa triển khai (thuộc Roadmap giai đoạn tiếp theo).
  - `image-editor`: Chưa triển khai (thuộc Roadmap giai đoạn tiếp theo).

## Bảng phân loại Trạng thái (`Implemented` / `Verified` / `Planned` / `Deferred`)

| Hạng mục | Phân loại | Bằng chứng kiểm chứng |
|---|---|---|
| **Phase 1**: L1 `fw-*` (8 crates), cô lập `(app_id, profile, instance_id)`, IPC/CLI/MCP `2024-11-05`, Journal/Replay/Automation | **Implemented & Verified** | 27/27 unit & integration tests pass, `check_deps.py` pass |
| **Phase 1**: L2 `comp-image` & `comp-egui-viewport` + L3 `viewer-{protocol,core,host,headless,cli,gui}` | **Implemented & Verified** | Headless (`DISPLAY`/`WAYLAND_DISPLAY` unset) khớp 100% `NormalizedViewerState` với GUI |
| **Phase 2**: L2 `comp-egui-kit` — DPI & chống Double Scaling cho GNOME (Wayland/X11), KDE Plasma và Windows | **Implemented & Verified** | 4 unit tests ma trận GNOME Wayland/X11 + KDE + Windows multi-monitor + kiểm chứng thực tế trên KDE Wayland 125% (`Native PPP = 1.25`) |
| **Phase 2**: L2 `comp-egui-kit` — Built-in + OS System Fonts (`fontique` nạp nền bất đồng bộ), Studio Dark/Light/System Theme, Vector Icons, Async Native Dialogs (`rfd`), Shared Widgets | **Implemented & Verified** | Triệt tiêu hoàn toàn lỗi ô vuông `▯` ở Phase 1, nạp `Noto Sans` tự động mà vẫn giữ `gui_frame_ready_ms = 68.34 ms` |
| **Phase 2**: L3 App-local Components (`top_bar`, `canvas_stage`, `inspector_panel`, `appearance_popover`, `status_bar`) + lưu `ui_state.json` | **Implemented & Verified** | Screenshot thật `artifacts/verified_phase2_inspector.png` & `debug ui-tree` (13 semantic nodes) |
| **Phase 3**: Fast Single-File Open, Name-First Folder Scanner, Adaptive I/O (`SSD`/`HDD`/`NTFS`), Bounded Thumbnail Pipeline & Virtualized Filmstrip | **Planned (Analyzed)** | Đặc tả tại `docs/plans/plan-phase-3.md` — sẵn sàng triển khai |
| `photon-image-browser` & `photon-image-editor` | **Deferred (Roadmap)** | Không tạo crate rỗng ở giai đoạn hiện tại |

## Giới hạn hiện tại (Ghi nhận trung thực)
1. **Môi trường đã chạy GUI trực tiếp**: Đã kiểm chứng cửa sổ OpenGL thật trên Linux **KDE Plasma Wayland (125% fractional scale)**. Các tổ hợp GNOME Wayland/X11 và Windows 10/11 đã được kiểm chứng logic qua bộ unit test mô phỏng `PlatformDpiProbe` / `FontChoice`, chưa chạy binary trực tiếp trên máy Windows thật (`not verified on live Windows host`).
2. **IPC trên Windows**: `fw-ipc` hiện triển khai đầy đủ trên Unix domain socket; Named Pipe cho Windows đang ở dạng stub trả lỗi rõ ràng.
