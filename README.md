# Photon Framework Workspace (`0.1-dev`)

> **Trạng thái hiện tại (Phase 2 Completed — Framework & Shared GUI Kit Stage)**: Dự án đang xây dựng nền tảng đa ứng dụng Photon theo kiến trúc 3 tầng. Hiện tại toàn bộ tầng hạ tầng sâu **L1 (`photon-framework`)**, tầng thành phần dùng chung **L2 (`comp-image`, `comp-egui-viewport`, `comp-egui-kit`)** và tổ chức **App-local components** đã được triển khai và kiểm chứng thực tế trên **`photon-image-viewer`**. Hai ứng dụng sản phẩm tiếp theo (**`photon-image-browser`**, **`photon-image-editor`**) nằm trong lộ trình (roadmap).

## Kiến trúc 3 tầng

Một Git repository và một Cargo workspace duy nhất với ranh giới phụ thuộc được kiểm tra tự động bằng `scripts/check_deps.py`:

```text
Photon Workspace (0.1.0-dev)
├── L3 Applications (crates/apps/*) — Composition root, domain state, runners & App-local UI
│   ├── image-viewer/
│   │   ├── protocol / core / host / headless / cli   [0% GUI dependencies]
│   │   └── gui (bin: photon-image-viewer)
│   │       └── src/components/*                      [App-local: top_bar, canvas_stage, inspector_panel, appearance_popover, status_bar]
│   ├── image-browser/                                [Roadmap — chưa tạo crate]
│   └── image-editor/                                 [Roadmap — chưa tạo crate]
│
├── L2 Shared Components (crates/components/*) — Thư viện chức năng tùy chọn, KHÔNG bọc lại egui
│   ├── comp-image          [Non-GUI: decode PNG/JPEG có trần kích thước, encode PNG/JPEG]
│   ├── comp-egui-viewport  [egui helper: fit/zoom/pan math, GenerationTextureCache, screenshot callback, SemanticCollector]
│   └── comp-egui-kit       [egui kit đa nền tảng GNOME/KDE/Windows: DPI & chống double-scale, built-in + OS system fonts, Studio Dark/Light/System theme & design tokens, vector icons, native dialogs rfd, shared widgets]
│
└── L1 Deep Framework (crates/framework/*) — Hạ tầng sâu, hoàn toàn không GUI / không nghiệp vụ ảnh
    ├── fw-protocol         [Envelope, ClientKind, ProtocolCommand, CommandResponse, ProtocolError, UiText]
    ├── fw-storage          [AppBranding, AppIdentity, (app_id, profile, instance_id) AppPaths, atomic JSON, Journal]
    ├── fw-runtime          [Generic AppCore actor, CoreRuntime, CoreHandle, revision check, idempotency cache]
    ├── fw-observe          [Debug contract/router, CapabilitySet, Readiness milestones, JSONL tracing subscriber]
    ├── fw-ipc              [Bounded NDJSON Unix socket client/server, socket ownership/permissions, control+domain mux]
    ├── fw-cli              [JSON CLI output helpers & MCP 2024-11-05 stdio server bridge]
    ├── fw-shell            [flock LaunchLock & instance registration guards]
    └── fw-automation       [Sandbox journal replay & JSON/JSONL scenario runner]
```

## Điểm nhấn Kỹ thuật

1. **Chuẩn hóa Đa nền tảng (GNOME Wayland/X11, KDE Plasma, Windows) & Chống Double Scaling**:
   - Phân tách trực giao `native_pixels_per_point` (do Wayland `wp_fractional_scale_v1`, X11 `Xft.dpi`, hoặc Windows Per-Monitor v2 cung cấp), `user_ui_scale` (`ctx.set_zoom_factor`), và `effective_font_scale` (`os_text_scale * user_font_scale`).
   - Chặn triệt để lỗi nhân đôi tỷ lệ trên GNOME Wayland (khi tồn tại `GDK_SCALE` / `Xft.dpi`) và GNOME X11 (nơi `Xft.dpi` đã gộp sẵn `text-scaling-factor`).
2. **System Fonts & Built-in Fonts không Tofu**:
   - Tích hợp `egui_system_font_provider` + `fontique` (`fontconfig-dlopen` trên Linux GNOME/KDE, `DirectWrite` trên Windows) tự động ưu tiên họ chữ bản địa (`Adwaita Sans`/`Cantarell`, `Noto Sans`, `Segoe UI`) kèm vector icons vẽ trực tiếp sắc nét ở mọi mức DPI.
3. **Native Dialogs bất đồng bộ (`rfd`)**:
   - Gọi hộp thoại chọn tệp gốc qua XDG Desktop Portal trên GNOME/KDE (không cần link cứng thư viện C GTK/Qt) và Win32 `IFileDialog` trên Windows mà không chặn vòng lặp render hay IPC.
4. **Headless-first & Cô lập Đồ thị Cargo**:
   - `viewer-headless` chạy đầy đủ domain, decode, IPC và replay khi gỡ bỏ `DISPLAY` / `WAYLAND_DISPLAY`.
   - `viewer-cli` điều khiển qua CLI và MCP `2024-11-05` `stdio` với kích thước gọn nhẹ, không kéo GUI, decoder hay actor runtime.

## Lệnh Build, Kiểm thử & Vận hành

```bash
# Kiểm tra ranh giới dependency, định dạng, clippy và toàn bộ unit/integration tests
python3 scripts/check_deps.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace && cargo test -p fw-ipc --features server

# Build release độc lập từng binary & chạy bộ kiểm chứng E2E + Benchmark 10 vòng
cargo build --release -p viewer-headless -p viewer-cli -p viewer-gui
python3 scripts/verify_e2e_and_bench.py

# Kiểm tra/lưu trữ tự động docs/WALKTHROUGH.md nếu vượt ngưỡng độ dài
python3 scripts/archive_walkthrough.py
```

## Tài liệu Dự án

- [AGENTS.md](AGENTS.md) — Quy tắc bắt buộc cho AI Agent, ranh giới tầng và quy trình cập nhật/archive tài liệu.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Kiến trúc 3 tầng, cơ chế DPI/Font/Theme/Dialogs, App-local vs Shared components.
- [docs/WALKTHROUGH.md](docs/WALKTHROUGH.md) — Nhật ký triển khai qua từng Phase (kèm cơ chế lưu trữ tự động vào `docs/archive/`).
- [docs/MIGRATION.md](docs/MIGRATION.md) — Bản đồ bóc tách và kế thừa từ mã nguồn `tienv2i/photon`.
- [docs/CLI.md](docs/CLI.md) — Đặc tả cú pháp CLI (`photon-image-viewerctl`) và MCP tools qua `stdio`.
- [docs/STATE.md](docs/STATE.md) — Trạng thái hiện tại, phân loại `Implemented / Verified / Deferred` và giới hạn.
- [docs/TEST-REPORT.md](docs/TEST-REPORT.md) — Bằng chứng kiểm thử hồi quy và bảng so sánh Benchmark Trước/Sau (Phase 1 vs Phase 2).

## Giấy phép

Phát hành theo giấy phép [MIT License](LICENSE) — Copyright (c) 2026 `tienv2i`.
