# AI Agent Instructions — Photon Framework Workspace (`0.1-dev`)

> **Lưu ý giai đoạn**: Dự án hiện đang ở **giai đoạn phát triển và kiểm chứng Framework (`0.1-dev`)**. Ứng dụng `crates/apps/image-viewer/*` hiện là **viewer hiển thị ảnh đơn giản dùng để kiểm chứng end-to-end các hợp đồng của framework**, không mở rộng thành sản phẩm phức tạp ở giai đoạn này.

Đọc kỹ `docs/ARCHITECTURE.md`, `docs/MIGRATION.md`, `docs/CLI.md` và `docs/STATE.md` trước khi chỉnh sửa mã nguồn.

## Ranh giới Dependency bắt buộc (Non-negotiable)

1. **L1 — `crates/framework/fw-*`**:
   - Tuyệt đối KHÔNG phụ thuộc `crates/components/*`, `crates/apps/*`, bất kỳ toolkit GUI/windowing/renderer nào (`egui`, `eframe`, `winit`, `glow`, `wgpu`, `iced`) hoặc image decoder (`image`), kể cả trong `dev-dependencies` hay `build-dependencies`.
   - Không hardcode danh tính ứng dụng (`"viewer"`, `"photon"`, v.v.); mọi định danh đi qua `AppBranding` và bộ ba `(app_id, profile, instance_id)`.
   - Không tự khởi tạo thread, runtime, socket, logger hay renderer khi chỉ được import/link.
2. **L2 — `crates/components/comp-*`**:
   - Là các thư viện chức năng nhỏ tùy chọn (thuần Rust như `comp-image`, hoặc helper trực tiếp trên `egui` như `comp-egui-viewport`), **không phải GUI Framework bao bọc toàn bộ toolkit**.
   - Tuyệt đối KHÔNG phụ thuộc `crates/apps/*`, không sở hữu `AppCore`, IPC, MCP hay domain state của ứng dụng.
3. **L3 — `crates/apps/*`**:
   - Composition root nối L1, L2 và toolkit.
   - `viewer-headless` không được kéo bất kỳ dependency GUI nào (`cargo tree -p viewer-headless -e normal,build`).
   - `viewer-cli` không được kéo GUI, image decoder hay actor runtime (`cargo tree -p viewer-cli -e normal,build`).
   - Không tạo crate rỗng cho `image-browser` hoặc `image-editor` khi chưa đến giai đoạn triển khai chúng.

## Quy trình Kiểm chứng trước khi hoàn tất thay đổi

- Luôn chạy đủ:
  1. `cargo fmt --all -- --check`
  2. `cargo clippy --workspace --all-targets -- -D warnings`
  3. `cargo test --workspace`
  4. `python3 scripts/check_deps.py`
- Không tuyên bố tính năng GUI hoặc screenshot đã hoạt động nếu chưa khởi chạy thực tế và kiểm tra kết quả (hoặc phải ghi rõ `not verified` nếu thiếu môi trường hiển thị).
