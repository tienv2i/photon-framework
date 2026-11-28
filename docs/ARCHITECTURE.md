# Kiến trúc Photon Framework Workspace (`0.1-dev`)

> **Ghi chú giai đoạn**: Dự án đang thực hiện **giai đoạn Framework (`0.1-dev`)**. Trọng tâm hiện tại là hoàn thiện và kiểm chứng chặt chẽ tầng hạ tầng sâu `photon-framework` (L1) cùng cơ chế phối hợp 3 tầng. Ứng dụng `image-viewer` (L3) ở giai đoạn này được giữ tối giản (mở/hiển thị ảnh PNG/JPEG, fit/zoom/pan/next/prev) nhằm kiểm chứng thực tế mọi hợp đồng của framework.

## 1. Mô hình Ba Tầng (PLAN v6)

- **L1 — Deep Framework (`crates/framework/*`)**:
  - `fw-protocol`: Hợp đồng `Envelope<C>`, `ProtocolCommand`, `CommandResponse`, `ProtocolError`, `ClientKind`, `UiText`.
  - `fw-storage`: Quản lý định danh `AppBranding` / `AppIdentity`, đường dẫn cô lập theo `(app_id, profile, instance_id)`, lưu trữ JSON nguyên tử có phục hồi lỗi, và nhật ký lệnh `Journal` (`commands.jsonl`).
  - `fw-runtime`: Actor điều phối `AppCore` tùy chọn (`CoreRuntime`, `CoreHandle`, `RuntimeContext`), kiểm tra xung đột `expected_revision`, bộ nhớ đệm `idempotency_key` giới hạn kích thước, kênh `watch` cho snapshot nhẹ và `broadcast` cho sự kiện.
  - `fw-observe`: Hợp đồng debug độc lập GUI (`CapabilitySet`, `ReadinessReport`, `MilestoneTracker`, `DebugRequest`, `DebugResponse`, `ScreenshotRequest`, `ScreenshotArtifact`, `UiTreeReport`, `SemanticNode`), bộ định tuyến `DebugRouter` có deadline/hủy yêu cầu, và khởi tạo structured JSONL logging (opt-in qua feature `subscriber`).
  - `fw-ipc`: Giao thức NDJSON qua Unix domain socket (`0o600` + kiểm tra UID chủ sở hữu trên Unix), giới hạn kích thước bản tin chống tràn bộ nhớ, hỗ trợ tách riêng `client` (nhẹ cho CLI) và `server` (nối `CoreHandle` + `DebugRouter` + lifecycle).
  - `fw-cli`: Tiện ích in JSON ổn định cho agent và máy chủ MCP (`2024-11-05`) qua `stdio` (đảm bảo `stdout` chỉ chứa JSON-RPC).
  - `fw-shell`: Khóa khởi chạy độc quyền `flock` (`LaunchLock`) và quản lý vòng đời tệp đăng ký phiên chạy (`InstanceRegistryGuard`).
  - `fw-automation`: Bộ chạy kịch bản tự động JSON/JSONL qua IPC client và bộ phát lại nhật ký lệnh (`replay`) trong sandbox cô lập.

- **L2 — Shared Components (`crates/components/*`)**:
  - **Không phải GUI Framework thứ hai**; ứng dụng làm việc trực tiếp với toolkit (`egui`/`eframe`).
  - `comp-image`: Giải mã ảnh PNG/JPEG thuần Rust, đọc kích thước, kiểm soát giới hạn kích thước/số điểm ảnh tối đa và mã hóa PNG cho tệp chụp màn hình ngoài luồng GUI.
  - `comp-egui-viewport`: Phép tính hình học `fit / zoom / pan` tổng quát, quản lý vòng đời `egui::TextureHandle` theo `content_generation`, callback chụp khung hình qua `egui::ViewportCommand::Screenshot` và thu thập `SemanticNode`.

- **L3 — Applications (`crates/apps/*`)**:
  - `image-viewer` *(Verification App hiện tại)*: Tách thành 6 crate (`viewer-protocol`, `viewer-core`, `viewer-host`, `viewer-headless`, `viewer-cli`, `viewer-gui`) để đảm bảo sự cô lập tuyệt đối ở mức đồ thị Cargo.
  - `image-browser` *(Roadmap)*: Quét thư mục, lọc/sắp xếp, thumbnail, quản lý tệp — sẽ dùng lại L1 + `comp-image` + scanner component khi triển khai.
  - `image-editor` *(Roadmap)*: Tài liệu nhiều lớp, công cụ chỉnh sửa không phá hủy, xuất ảnh — sẽ dùng lại L1 + `comp-image` và tự chọn toolkit/pipeline kết xuất phù hợp.

## 2. Luồng Vận hành, Readiness & Debug Bridge

```text
CLI / MCP (viewer-cli)
   │  NDJSON over Unix Socket (0o600, bounded frame)
   ▼
viewer-host (IPC Server + Readiness + Shutdown Coordinator)
   ├── Domain Dispatch / Query ──► fw-runtime (ViewerCore)
   │                                  ├── revision++ & Journal append
   │                                  └── background decode (comp-image, generation ID)
   └── Control / Debug Request ──► fw-observe (DebugRouter with deadline)
                                      ├── [Headless] -> trả DebugError::Unsupported
                                      └── [GUI]      -> L3 Debug Bridge (viewer-gui)
                                                           ├── chờ frame >= min_revision / min_generation
                                                           ├── egui::Context::request_screenshot (glow read_screen_rgba)
                                                           └── ghi PNG nguyên tử ngoài luồng GUI -> trả Artifact metadata
```

### Bốn cột mốc sẵn sàng (Readiness Milestones)
1. `core_ready`: `AppCore` đã khởi tạo xong trạng thái ban đầu.
2. `control_ready`: Unix socket IPC đã `bind` và sẵn sàng nhận kết nối.
3. `content_ready`: Ảnh đầu tiên (nếu có truyền lúc khởi động) đã giải mã xong hoặc báo lỗi rõ ràng.
4. `gui_frame_ready`: Khung hình GUI đầu tiên đã được vẽ xong (chỉ có trên runner GUI).

### Chính sách tắt ứng dụng (Bounded Cooperative Shutdown)
Một bộ điều phối duy nhất tại `viewer-host` xử lý đồng nhất lệnh `quit` qua IPC, tín hiệu `SIGINT`/`SIGTERM` và sự kiện đóng cửa sổ GUI:
1. Gửi phản hồi xác nhận (`ACK`) cho lệnh `quit` trước khi đóng kết nối điều khiển.
2. Ngừng nhận yêu cầu mới, hủy các yêu cầu debug đang chờ với mã `ShuttingDown`.
3. Đóng cửa sổ GUI (nếu có), đồng bộ nhật ký/trạng thái cần thiết và dọn sạch tệp socket + tệp đăng ký instance qua guard trước khi tiến trình kết thúc.
