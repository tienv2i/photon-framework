# Đặc tả CLI & MCP Contract (`CLI.md`)

> **Ghi chú giai đoạn**: Cú pháp dưới đây áp dụng cho bộ ba thực thi kiểm chứng framework (`0.1-dev`): `photon-image-viewer` (GUI), `photon-image-viewer-headless` (Headless service) và `photon-image-viewerctl` (CLI & MCP bridge).

## 1. Khởi chạy Instance

```bash
# Chạy bản GUI (mặc định dùng backend OpenGL glow trên Wayland/X11)
photon-image-viewer --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo fixtures/a.png fixtures/b.jpg

# Chạy bản Headless thuần (không phụ thuộc thư viện GUI hay biến môi trường DISPLAY)
photon-image-viewer-headless --profile sandbox --sandbox-dir /tmp/photon-sb --instance headless fixtures/a.png fixtures/b.jpg
```

Tham số định danh dùng chung cho mọi runner và controller:
- `--profile <dev|prod|sandbox>` (hoặc biến môi trường `PHOTON_VIEWER_PROFILE` / `PHOTON_VIEWER_SANDBOX_DIR`)
- `--sandbox-dir <PATH>` (thư mục gốc cô lập khi dùng `--profile sandbox`)
- `--instance <ID>` (mặc định: `default`; tách biệt hoàn toàn socket, lock, log, journal, screenshot theo từng instance)

## 2. Lệnh điều khiển `photon-image-viewerctl`

Mọi lệnh đều xuất JSON chuẩn ra `stdout`, trả mã thoát `0` khi thành công và `!= 0` khi có lỗi hoặc hết thời gian chờ (`--timeout-ms`, mặc định `5000`). Thêm `--pretty` để in đẹp JSON nhiều dòng.

```bash
# Trạng thái sống, cột mốc readiness và thông tin phiên bản
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo status

# Khả năng hỗ trợ thực tế của instance (headless vs GUI: screenshot, ui_tree, gui_input, ...)
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo capabilities

# Truy vấn domain state hoặc lịch sử/metadata
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo query state

# Điều khiển hiển thị ảnh đơn giản (cùng contract giữa GUI và Headless)
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo open fixtures/a.png
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo next
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo previous
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo zoom 1.5
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo pan --dx 24.0 --dy -12.0
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo reset-view

# Gỡ lỗi & Quan sát (trên Headless, screenshot và ui-tree trả lỗi có cấu trúc `unsupported`)
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo debug screenshot --output shot.png
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo debug ui-tree
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo debug inspect
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo debug action --target-id btn-next --action click

# Nhật ký, dấu vết khởi động, xuất/phát lại journal và kịch bản tự động
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo logs --last 50
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo trace startup
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo journal export --output session.jsonl
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo journal replay --input session.jsonl
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo automation run scenarios/smoke.json

# Khởi chạy cầu nối MCP JSON-RPC 2.0 qua stdio tới instance đang chạy
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo mcp

# Yêu cầu dừng ứng dụng an toàn và dọn dẹp socket/registry
photon-image-viewerctl --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo quit
```

## 3. Công cụ MCP (`stdio` JSON-RPC 2.0 — Protocol `2024-11-05`)

Khi chạy `photon-image-viewerctl ... mcp`, tiến trình đóng vai trò cầu nối tới cùng instance qua IPC (không tạo `AppCore` thứ hai, không ghi log ra `stdout`):
- `viewer_status`: Trả về readiness, instance metadata và revision hiện tại.
- `viewer_capabilities`: Trả về `CapabilitySet` thực tế của instance.
- `viewer_query`: Truy vấn `state` của `ViewerCore`.
- `viewer_dispatch`: Gửi lệnh nghiệp vụ có kiểu (`open`, `next`, `previous`, `set_zoom`, `pan`, `reset_view`) kèm `expected_revision` / `idempotency_key` tùy chọn.
- `viewer_screenshot`: Chụp khung hình GUI thật (với `min_revision` / `min_generation` tùy chọn); trả về đường dẫn artifact trong sandbox cùng kích thước/metadata, hoặc lỗi `unsupported` nếu nối vào instance headless.
- `viewer_ui_tree`: Trả về cây ngữ nghĩa (`SemanticNode`) của cửa sổ hiện tại (hoặc `unsupported` khi headless).
- `viewer_diagnostics`: Tổng hợp trạng thái runtime, IPC, readiness milestones và lỗi gần nhất.
