# Đặc tả CLI, Per-App Config & MCP Contract (`CLI.md`)

> **Ghi chú giai đoạn**: Cú pháp dưới đây áp dụng cho cả Image Viewer (`photon-image-viewer*`) và Image Browser (`photon-image-browser*`) ở phiên bản **`0.1.4-dev`**. Khi cài kênh Dev qua `just install-dev viewer` / `just install-dev browser`, các lệnh tương ứng mang hậu tố `-dev` và mặc định `profile = dev` với tệp cấu hình riêng từng app.

## 1. Khởi chạy Instance (`GUI` & `Headless`)

```bash
# Mở 1 ảnh đơn (mặc định AutoFit cửa sổ theo màn hình + quét nền các ảnh anh em; hỗ trợ HEIC/WebP/AVIF/JXL/SVG/RAW & file:// URI)
photon-image-viewer /path/to/photo.heic

# Mở nhiều ảnh trong nhiều cửa sổ song song (chế độ MultiWindow mặc định, tự cấp slot default / win-2 / win-3...)
photon-image-viewer /path/to/a.png &
photon-image-viewer /path/to/b.webp &

# Hoặc dùng chế độ tái sử dụng 1 cửa sổ qua IPC (< 4 ms) bằng cờ hoặc config.window.instance_mode = "single_window_reuse"
photon-image-viewer --reuse-window /path/to/c.avif

# Mở cả một thư mục ảnh trực tiếp (chấp nhận cả URI file://%20... hoặc đường dẫn thường)
photon-image-viewer /path/to/photos_folder

# Mở danh sách nhiều tệp tường minh với instance chỉ định riêng
photon-image-viewer --profile sandbox --sandbox-dir /tmp/photon-sb --instance demo fixtures/a.png fixtures/b.jpg

# Chạy bản Headless thuần (0% dependency GUI, chạy sạch khi gỡ DISPLAY / WAYLAND_DISPLAY)
photon-image-viewer-headless --profile sandbox --sandbox-dir /tmp/photon-sb --instance headless fixtures/a.png
```

Tham số dùng chung:
- `--profile <dev|prod|sandbox>` (hoặc `PHOTON_VIEWER_PROFILE` / `PHOTON_VIEWER_SANDBOX_DIR`)
- `--sandbox-dir <PATH>`
- `--instance <ID>` (nếu truyền tường minh sẽ gắn chặt slot; nếu bỏ trống trên GUI sẽ áp dụng `config.window.instance_mode`: `MultiWindow` / `SingleWindowReuse`)
- `--new-window` / `--reuse-window` (ghi đè nhanh `config.window.instance_mode`)
- `--config <PATH>` (hoặc `PHOTON_VIEWER_CONFIG`; mặc định nạp `~/.config/photon-image-viewer[-dev]/config.json`)
- `--io-mode <auto|fast|conservative|manual>`

## 2. Lệnh điều khiển `photon-image-viewerctl`

Mọi lệnh đều xuất JSON chuẩn ra `stdout`, trả mã thoát `0` khi thành công và `!= 0` khi có lỗi. Thêm `--pretty` để in đẹp JSON nhiều dòng.

```bash
# 1. Quản lý cấu hình độc lập, định dạng hỗ trợ & lịch sử mở (chạy offline tức thì)
photon-image-viewerctl --pretty config path
photon-image-viewerctl --pretty config show
photon-image-viewerctl --pretty config init
photon-image-viewerctl --pretty config validate
photon-image-viewerctl --pretty formats
photon-image-viewerctl --pretty recent [--clear]

# 2. Trạng thái, khả năng hỗ trợ & truy vấn chẩn đoán
photon-image-viewerctl status
photon-image-viewerctl capabilities
photon-image-viewerctl query state
photon-image-viewerctl query normalized-state
photon-image-viewerctl query io-diagnostics
photon-image-viewerctl query filmstrip-status
photon-image-viewerctl query viewport-diagnostics
photon-image-viewerctl query config
photon-image-viewerctl query supported-formats

# 3. Điều hướng ảnh, chế độ I/O & điều khiển Filmstrip (idempotent)
photon-image-viewerctl open /path/to/photo.jpg
photon-image-viewerctl select 2
photon-image-viewerctl next
photon-image-viewerctl previous
photon-image-viewerctl zoom 1.5
photon-image-viewerctl pan --dx 24.0 --dy -12.0
photon-image-viewerctl actual-size
photon-image-viewerctl reset-view
photon-image-viewerctl rotate-left
photon-image-viewerctl rotate-right
photon-image-viewerctl reset-rotation
photon-image-viewerctl flip-horizontal
photon-image-viewerctl flip-vertical
photon-image-viewerctl view-mode <single|dual|vertical>
photon-image-viewerctl reader-options [--rtl true|false] [--cover-separate true|false] [--gap 8] [--manhwa-fit auto|width|original]
photon-image-viewerctl focus
photon-image-viewerctl io-mode conservative
photon-image-viewerctl filmstrip                        # Xem thống kê cache/viewport (trả unsupported trên Headless)
photon-image-viewerctl filmstrip --visible true         # Hiện Filmstrip idempotent
photon-image-viewerctl filmstrip --visible false        # Ẩn Filmstrip & giải phóng ngay GPU textures
photon-image-viewerctl filmstrip --clear-cache          # Xoá RAM + GPU thumbnail cache

# 4. Gỡ lỗi, chụp Screenshot OpenGL (hỗ trợ chờ visible thumbnails ổn định) & thao tác UI
photon-image-viewerctl debug screenshot --min-generation 1 --wait-thumbnails --output shot.png
photon-image-viewerctl debug ui-tree
photon-image-viewerctl debug inspect
photon-image-viewerctl debug action --target-id filmstrip-tile-2 --action click

# 5. Nhật ký, dấu vết khởi động, xuất/phát lại journal, automation, MCP & thoát sạch
photon-image-viewerctl logs --last 50
photon-image-viewerctl trace startup
photon-image-viewerctl journal export --output session.jsonl
photon-image-viewerctl journal replay --input session.jsonl
photon-image-viewerctl automation run scenarios/smoke.json
photon-image-viewerctl mcp
photon-image-viewerctl quit
```

## 3. Công cụ MCP (`stdio` JSON-RPC 2.0 — Protocol `2024-11-05`, 8 Tools)

- `viewer_status`: Trả về readiness, instance metadata và revision hiện tại.
- `viewer_capabilities`: Trả về `CapabilitySet` thực tế của instance.
- `viewer_query`: Truy vấn `state`, `normalized_state`, `io_diagnostics`, `filmstrip_status`, `viewport_diagnostics`, `config`, `supported_formats` hoặc `schema`.
- `viewer_dispatch`: Gửi lệnh nghiệp vụ có kiểu (`open`, `open_files`, `select_index`, `next`, `previous`, `set_zoom`, `zoom_by`, `pan_by`, `reset_view`, `set_io_mode`).
- `viewer_filmstrip`: Xem `FilmstripDiagnostics` hoặc bật/tắt idempotent `visible: true|false` (trả `unsupported` khi nối vào instance headless).
- `viewer_screenshot`: Chụp khung hình OpenGL thật (hỗ trợ `min_revision`, `min_generation`, `wait_thumbnails`).
- `viewer_ui_tree`: Trả về cây ngữ nghĩa (`SemanticNode`) của các phần tử đang hiển thị trong viewport.
- `viewer_diagnostics`: Tổng hợp trạng thái runtime, IPC, readiness milestones và lỗi gần nhất.

---

## 4. CLI & MCP cho `photon-image-browserctl`

```bash
# Khởi chạy Browser GUI hoặc Headless
photon-image-browser /path/to/library
photon-image-browser-headless --profile sandbox --sandbox-dir /tmp/sb --instance hl /path/to/library

# Điều hướng, hiển thị, sắp xếp & truy vấn Browser
photon-image-browserctl status
photon-image-browserctl query state
photon-image-browserctl query thumb-diagnostics
photon-image-browserctl open-folder /path/to/folder
photon-image-browserctl select /path/to/image.png
photon-image-browserctl view-mode grid | list | details
photon-image-browserctl sort name|modified|size|kind --order asc|desc
photon-image-browserctl thumb-size xs|s|m|l|xl
photon-image-browserctl debug ui-tree
photon-image-browserctl debug action --target-id btn-settings --action click
photon-image-browserctl debug screenshot --output shot.png
photon-image-browserctl mcp     # MCP 2024-11-05 tools: browser_status, browser_query, browser_dispatch, browser_screenshot, browser_ui_tree
photon-image-browserctl quit
```
