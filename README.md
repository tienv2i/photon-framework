# Photon Framework (`0.1-dev`)

> **Trạng thái hiện tại (Framework Stage — `0.1-dev`)**: Dự án đang trong **giai đoạn xây dựng và kiểm chứng hạ tầng `photon-framework` (L1)** cùng các thành phần dùng chung chọn lọc (L2). Ứng dụng `photon-image-viewer` trong workspace hiện chỉ đóng vai trò **ứng dụng hiển thị ảnh đơn giản để kiểm chứng kiến trúc** (core độc lập GUI, headless runner, IPC, CLI/MCP, chụp screenshot framebuffer thật, semantic UI tree, journal/replay), chưa triển khai sâu nghiệp vụ sản phẩm. Hai ứng dụng `photon-image-browser` và `photon-image-editor` nằm trong lộ trình tiếp theo (roadmap).

## Kiến trúc 3 tầng (PLAN v6)

Một Git repository và một Cargo workspace duy nhất với ranh giới dependency nghiêm ngặt, được kiểm tra tự động qua `cargo metadata`:

```text
Photon Workspace (0.1.0-dev)
├── L3 Applications (crates/apps/*) — Composition root, domain state, runners
│   ├── image-viewer/      [Đang dùng để kiểm chứng framework — hiển thị ảnh đơn giản]
│   ├── image-browser/     [Roadmap — chưa tạo crate]
│   └── image-editor/      [Roadmap — chưa tạo crate]
│
├── L2 Shared Components (crates/components/*) — Thư viện chức năng tùy chọn, KHÔNG phải GUI framework
│   ├── comp-image         [Non-GUI: decode PNG/JPEG có giới hạn kích thước, encode PNG]
│   └── comp-egui-viewport [Direct egui helper: fit/zoom/pan math, texture cache, screenshot callback, semantic nodes]
│
└── L1 Deep Framework (crates/framework/*) — Hạ tầng sâu, hoàn toàn không GUI / không nghiệp vụ ảnh
    ├── fw-protocol        [Envelope, ClientKind, ProtocolCommand, CommandResponse, ProtocolError, UiText]
    ├── fw-storage         [AppBranding, AppIdentity, (app_id, profile, instance_id) AppPaths, atomic JSON, Journal]
    ├── fw-runtime         [Generic AppCore actor, CoreRuntime, CoreHandle, revision check, idempotency cache]
    ├── fw-observe         [Debug contract/router, CapabilitySet, Readiness milestones, JSONL tracing subscriber]
    ├── fw-ipc             [Bounded NDJSON Unix socket client/server, socket ownership/permissions, control+domain mux]
    ├── fw-cli             [JSON CLI output helpers & MCP 2024-11-05 stdio server bridge]
    ├── fw-shell           [flock LaunchLock & instance registration guards]
    └── fw-automation      [Sandbox journal replay & JSON/JSONL scenario runner]
```

### Nguyên tắc kiến trúc bất biến
1. **L1 (`fw-*`) hoàn toàn không biết GUI, component hay ứng dụng**: Không phụ thuộc `egui`/`eframe`/`iced`/`wgpu`/`image`.
2. **Không bọc GUI Framework mới quanh toolkit**: Ứng dụng GUI chọn trực tiếp `egui`/`eframe` (`glow` OpenGL trên Wayland/X11) và chỉ dùng component L2 nơi thực sự hữu ích.
3. **Headless-first & Tách biệt package**:
   - `viewer-headless` (`photon-image-viewer-headless`): chạy cùng `ViewerCore` và IPC không cần `DISPLAY` / `WAYLAND_DISPLAY`, không biên dịch bất kỳ thư viện GUI nào.
   - `viewer-cli` (`photon-image-viewerctl`): trình điều khiển CLI & MCP stdio nhẹ, không kéo GUI, image decoder hay actor runtime.
   - `viewer-gui` (`photon-image-viewer`): giao diện hiển thị ảnh đơn giản phục vụ kiểm chứng, kết nối cùng `ViewerCore` và cung cấp Debug Bridge thật (`egui::Context::request_screenshot` + semantic UI tree).
4. **Cô lập đa ứng dụng & đa phiên**: Mọi tài nguyên runtime (socket, lock, config, log, journal, screenshot artifact) được phân tách theo `(app_id, profile, instance_id)`.

## Yêu cầu môi trường

- Hệ điều hành kiểm chứng chính: **Linux** (Wayland / X11 cho `viewer-gui`; không cần display server cho `viewer-headless`, `viewer-cli` và toàn bộ `fw-*`).
- Toolchain: **Rust `>= 1.95`** (`edition = "2024"`, đã kiểm chứng trên `rustc 1.100.0`).

## Lệnh Build & Kiểm thử cơ bản

```bash
# Kiểm tra format, lint và toàn bộ workspace
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Kiểm tra tự động ranh giới dependency L1 / L2 / L3 (normal, build, dev)
python3 scripts/check_deps.py

# Build độc lập từng thành phần để xác minh cô lập đồ thị phụ thuộc
cargo build --release -p viewer-headless
cargo build --release -p viewer-cli
cargo build --release -p viewer-gui
```

## Vận hành nhanh (Verification Viewer)

```bash
# 1. Chạy bản Headless trong sandbox cô lập (không cần DISPLAY / WAYLAND_DISPLAY)
env -u DISPLAY -u WAYLAND_DISPLAY \
  cargo run -p viewer-headless -- --profile sandbox --sandbox-dir /tmp/photon-demo --instance demo fixtures/sample_a.png fixtures/sample_b.jpg

# 2. Điều khiển qua CLI từ terminal khác
cargo run -p viewer-cli -- --profile sandbox --sandbox-dir /tmp/photon-demo --instance demo status
cargo run -p viewer-cli -- --profile sandbox --sandbox-dir /tmp/photon-demo --instance demo query state
cargo run -p viewer-cli -- --profile sandbox --sandbox-dir /tmp/photon-demo --instance demo next
cargo run -p viewer-cli -- --profile sandbox --sandbox-dir /tmp/photon-demo --instance demo zoom 1.5
cargo run -p viewer-cli -- --profile sandbox --sandbox-dir /tmp/photon-demo --instance demo quit

# 3. Khi chạy bản GUI (photon-image-viewer), có thể chụp framebuffer thật & đọc UI tree:
cargo run -p viewer-cli -- --profile sandbox --sandbox-dir /tmp/photon-demo --instance gui debug screenshot --output /tmp/shot.png
cargo run -p viewer-cli -- --profile sandbox --sandbox-dir /tmp/photon-demo --instance gui debug ui-tree
```

## Tài liệu chi tiết

- [AGENTS.md](AGENTS.md) — Quy tắc bắt buộc cho AI Agent và lập trình viên.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Kiến trúc 3 tầng, lifecycle, debug bridge và roadmap đa ứng dụng.
- [docs/MIGRATION.md](docs/MIGRATION.md) — Bản đồ đối chiếu và bóc tách từ mã nguồn `tienv2i/photon`.
- [docs/CLI.md](docs/CLI.md) — Đặc tả cú pháp CLI (`photon-image-viewerctl`) và MCP tools qua stdio.
- [docs/STATE.md](docs/STATE.md) — Trạng thái triển khai hiện tại (giai đoạn Framework `0.1-dev`) và giới hạn.
- [docs/TEST-REPORT.md](docs/TEST-REPORT.md) — Bằng chứng kiểm thử, đồ thị dependency và kết quả benchmark.

## Giấy phép

Phát hành theo giấy phép [MIT License](LICENSE) — Copyright (c) 2026 `tienv2i`.
