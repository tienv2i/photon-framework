# AI Agent Instructions — Photon Framework Workspace (`0.1-dev`)

> **Lưu ý giai đoạn**: Dự án đang ở **giai đoạn phát triển hạ tầng Framework, Shared Components & Kiểm chứng trên Image Viewer (`0.1-dev`)**. Hai ứng dụng **`image-browser`** và **`image-editor`** thuộc lộ trình tiếp theo (chưa tạo crate rỗng, nhưng hệ thống `justfile` + `scripts/app.py` và cơ chế `config.json` độc lập từng app đã sẵn sàng mở rộng).

Đọc kỹ `docs/ARCHITECTURE.md`, `docs/CLI.md`, `docs/STATE.md`, `docs/WALKTHROUGH.md` và `docs/TEST-REPORT.md` trước khi chỉnh sửa mã nguồn.

## 1. Ranh giới Kiến trúc Ba Tầng & Tổ chức Component (Non-negotiable)

1. **L1 — Deep Framework (`crates/framework/fw-*`)**:
   - Tuyệt đối KHÔNG phụ thuộc `crates/components/*`, `crates/apps/*`, bất kỳ toolkit GUI/windowing/renderer/dialog/font nào (`egui`, `eframe`, `winit`, `glow`, `wgpu`, `iced`, `rfd`, `fontique`) hay image decoder (`image`), kể cả trong `dev-dependencies` và `build-dependencies`.
   - Không hardcode danh tính ứng dụng; mọi định danh đi qua `AppBranding` và bộ ba `(app_id, profile, instance_id)`.
   - Không thay đổi sâu tầng L1 nếu không có nhu cầu thực tế đã kiểm chứng.
2. **L2 — Shared Components (`crates/components/comp-*`)**:
   - Không xây dựng GUI framework mới bao bọc hoặc thay thế `egui`; các component GUI làm việc trực tiếp trên `&egui::Context` / `&mut egui::Ui` và trả về `egui::Response` gốc.
   - `comp-image`: thuần Rust (không GUI, không L1/L3) — decode PNG/JPEG có trần kích thước, xử lý xoay EXIF (`1..=8`) và tạo thumbnail theo bậc DPI (`128 / 192 / 256 / 384 px`).
   - `comp-dir-scan`: thuần Rust (không GUI, không image decoder, không L1/L3) — quét thư mục `name-first` theo lô có huỷ hợp tác (`0` eager `stat()` trên tệp ứng viên), bảo toàn `PathBuf` không mất mát và phân loại ổ đĩa vật lý (`tmpfs`, `SSD`, `HDD ROTA=1`, `FUSE/NTFS`, `Network`).
   - `comp-egui-viewport`: phép tính viewport ảnh, `GenerationTextureCache`, `ViewportCommand::Screenshot`, `SemanticCollector`.
   - `comp-egui-kit`: chuẩn hóa đa nền tảng cho **GNOME (Wayland/X11), KDE Plasma và Windows** gồm `dpi` (chống double scaling), `fonts`, `theme` (Studio Dark/Light/System + Design Tokens), `icons` (vector painter), `dialogs` (`rfd` bất đồng bộ), và `widgets` dùng chung.
   - **Quy tắc chống Double Scaling bắt buộc**: `egui-winit` đã tính `pixels_per_point = ctx.zoom_factor() * window.scale_factor()`. Tuyệt đối KHÔNG nhân `native_pixels_per_point`, `GDK_SCALE` hay `Xft.dpi / 96` vào `zoom_factor`. Trên X11 và Windows, `os_text_scale` luôn cố định `= 1.0`; chỉ đọc `text-scaling-factor` trên GNOME Wayland khi chưa được gộp vào `native_pixels_per_point`. Không nhân tích lũy `Style.text_styles` qua từng frame.
3. **L3 — Applications, Per-App Config & App-Local Components (`crates/apps/*`)**:
   - **Độc lập từng ứng dụng**: Mỗi ứng dụng biên dịch riêng qua `justfile` / `scripts/app.py` (`build`, `install`, `install-dev`), sở hữu schema cấu hình bền vững `config.json` riêng (`~/.config/<app-slug>[-dev]/config.json`) tách biệt với trạng thái phiên cửa sổ `ui_state.json`.
   - Các component mang ngữ nghĩa riêng của từng ứng dụng phải đặt **App-local** bên trong ứng dụng đó (ví dụ `crates/apps/image-viewer/gui/src/components/*`, `thumbnail_coordinator.rs`, `thumbnail_textures.rs`). Chỉ nâng lên tầng `crates/components/*` (L2) khi thực sự có nhu cầu tái sử dụng giữa nhiều ứng dụng.
   - Bảo toàn 100% khả năng headless & CLI nhẹ:
     - `viewer-headless` không kéo bất kỳ dependency GUI / `rfd` / `fontique` nào (`cargo tree -p viewer-headless -e normal,build`).
     - `viewer-cli` không kéo GUI, image decoder hay `fw-runtime` (`cargo tree -p viewer-cli -e normal,build`).
4. **Không tự khởi tạo ngầm**: Không crate thư viện nào tự sinh thread, runtime, socket, logger, font scanner hay renderer chỉ vì được import/link. Host executable sở hữu vòng đời khởi tạo và dọn dẹp.

## 2. Quy trình Kiểm chứng trước khi hoàn tất thay đổi

Luôn chạy đủ và kiểm tra kết quả thực tế (`just check`):
1. `python3 scripts/check_deps.py`
2. `cargo fmt --all -- --check`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo test --workspace && cargo test -p fw-ipc --features server`
5. Khi thay đổi GUI / runtime / pipeline: build `--release`, chạy `python3 scripts/verify_e2e_and_bench.py` (và `python3 scripts/bench_phase3_storage.py` khi chạm tới scanner/I/O/filmstrip), kiểm tra trực quan tệp screenshot thật và đối chiếu hiệu năng Trước/Sau.

## 3. Quy tắc Tài liệu, Lưu trữ Walkthrough & Git sau mỗi Phase (Bắt buộc)

1. **Cập nhật đầy đủ vào thư mục dự án**: Sau mỗi phase hoặc thay đổi kiến trúc, bắt buộc cập nhật trực tiếp `README.md` và bộ tài liệu trong `docs/` (`ARCHITECTURE.md`, `STATE.md`, `TEST-REPORT.md`, `WALKTHROUGH.md`, `CLI.md` nếu đổi CLI/MCP) ngay trong workspace dự án.
2. **Cơ chế Archive khi `docs/WALKTHROUGH.md` quá dài**:
   - Mọi tiến độ hoàn thành từng phase được ghi vào `docs/WALKTHROUGH.md` theo tiêu đề `## Phase <N> — ...`.
   - Luôn chạy `python3 scripts/archive_walkthrough.py` sau khi cập nhật `docs/WALKTHROUGH.md`. Khi tệp vượt ngưỡng (`220` dòng và có trên `2` mục `## Phase`), script tự động chuyển các phase cũ sang `docs/archive/walkthrough-archive.md`.
3. **Commit & Push sau mỗi Phase**: Sau khi toàn bộ bài kiểm thử và tài liệu của một phase hoàn tất, thực hiện `git commit` với thông điệp rõ ràng và `git push origin main` (khi môi trường có quyền truy cập remote).
