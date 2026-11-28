# Báo cáo Kiểm thử, Đồ thị Phụ thuộc & Benchmark (`TEST-REPORT.md`)

> **Ghi chú giai đoạn**: Kết quả kiểm chứng thực tế cho **Phase 1 — Giai đoạn Framework (`0.1-dev`)** theo PLAN v6 (sử dụng ứng dụng `image-viewer` đơn giản làm đối tượng kiểm chứng). Số liệu dưới đây đồng thời là **Baseline "Trước" (Before)** để đối chiếu hồi quy khi triển khai Phase 2 (Shared & App-Local GUI Components).

## 1. Môi trường & Nguồn tham chiếu
- **Kho nguồn tham chiếu (`/home/huynhat/Projects/photon`)**: commit `8422969dab4ec73d9a2a9b1e618b84dafb8b1d31` *(giữ nguyên vẹn, không chỉnh sửa)*.
- **Hệ điều hành**: Arch Linux `x86_64` (`Linux 7.3.6-arch1-1`)
- **Display Server thực tế**: Wayland (`WAYLAND_DISPLAY=wayland-1`, `DISPLAY=:0`, `native_pixels_per_point = 1.25` — fractional scaling 125%).
- **Toolchain**: `rustc 1.100.0 (0ef1bc386 2026-11-09)` / `cargo 1.100.0` (`edition = "2024"`, `rust-version = "1.95"`).
- **GUI Backend**: `egui 0.37.0` + `eframe 0.37.0` (`Renderer::Glow` OpenGL).

---

## 2. Kết quả Lệnh Kiểm tra & Dependency Gates

| Lệnh kiểm tra | Exit Code | Kết quả |
|---|---|---|
| `python3 scripts/check_deps.py` | `0` | **PASS** — 8 crate L1 (0 GUI, 0 decoder, 0 L2/L3 kể cả `dev-dependencies`); `fw-protocol` & `fw-storage` 0 `tokio`/`tracing-subscriber`; 2 crate L2 (0 L1/L3, `comp-image` 0 GUI); `viewer-headless` 0 GUI; `viewer-cli` 0 GUI/decoder/`fw-runtime` |
| `cargo fmt --all -- --check` | `0` | **PASS** |
| `cargo clippy --workspace --all-targets -- -D warnings` | `0` | **PASS** (0 cảnh báo) |
| `cargo test --workspace && cargo test -p fw-ipc --features server` | `0` | **PASS** (18 unit/integration tests pass 100%) |
| `cargo build --release -p viewer-headless -p viewer-cli -p viewer-gui` | `0` | **PASS** |
| `python3 scripts/verify_e2e_and_bench.py` | `0` | **PASS** (Scenarios A, B, C, D + 10-run release benchmarks) |

### Bằng chứng Đồ thị Phụ thuộc Thực tế (`cargo tree -e normal,build`)
- **Minimal L1 (`fw-protocol` / `fw-storage`)**: Chỉ gồm `serde`, `serde_json`, `schemars` — không kéo `tokio`, `fw-runtime`, `fw-ipc`, `tracing-subscriber` hay bất kỳ crate GUI nào.
- **CLI Controller (`viewer-cli`)**: Chỉ gồm `viewer-protocol`, `fw-protocol`, `fw-storage`, `fw-observe` (pure DTOs), `fw-ipc` (`client`), `fw-cli`, `fw-automation`, `clap`, `serde`, `serde_json`, `tokio` — **không có `viewer-core`, không có `comp-image`/`image`, không có `fw-runtime`, không có `egui`/`eframe`**.
- **Headless Service (`viewer-headless`)**: Gồm `viewer-core`, `viewer-host`, `comp-image`, `fw-*`, `tokio`, `tracing` — **hoàn toàn không có `egui`, `eframe`, `winit`, `glow`, `wayland-client`, `x11rb`**.

---

## 3. Kết quả Kịch bản Kiểm chứng E2E (Scenarios A – G)

| Kịch bản | Kết quả | Chi tiết bằng chứng |
|---|---|---|
| **A. Live GUI + Real OpenGL Screenshot + GUI Action** | **Verified (PASS)** | Khởi chạy `photon-image-viewer` trên Wayland (`1150x675` physical px ở 125% scale); `next` → `zoom 1.5` → `pan (20, -10)` → `debug screenshot --min-generation 2`: ảnh chụp thật có tâm `RGBA(21, 215, 225, 255)` khớp `fixture_cyan.jpg`. Gọi `debug action --target-id btn-next --action click` bơm sự kiện chuột thật qua `raw_input_hook`: ảnh quay về `fixture_red.png`, screenshot tiếp theo có tâm `RGBA(235, 35, 45, 255)`. `debug ui-tree` trả 9 `SemanticNode` có tọa độ thật. |
| **B. Pure Headless + Replay + Automation** | **Verified (PASS)** | Chạy với `DISPLAY` & `WAYLAND_DISPLAY` bị gỡ bỏ; `NormalizedViewerState` khớp 100% với bản GUI; `screenshot` & `ui-tree` trả mã lỗi `unsupported`; `journal export` (4 bản ghi) + `journal replay` đạt `divergences = 0`; `automation run scenarios/smoke.json` thực thi 7 bước thành công; dọn sạch `control.sock` & `instance.json` sau `quit`. |
| **C. MCP Stdio Bridge (`2024-11-05`)** | **Verified (PASS)** | Kiểm chứng `initialize`, `notifications/initialized`, `tools/list` (7 tools), `tools/call` (`viewer_status`, `viewer_dispatch`, `viewer_screenshot`) trên `stdio` sạch 100% JSON-RPC 2.0, không lẫn log. |
| **D. Fault & Resilience (9 phép thử lỗi)** | **Verified (PASS)** | Instance không tồn tại, dọn stale socket trước khi bind, từ chối trùng tên instance đang sống, tệp thiếu (`file_not_found`), ảnh hỏng (`corrupt_image`), ảnh vượt giới hạn kích thước (`dimensions_exceeded`), xung đột `expected_revision` (`revision_conflict`), JSON IPC lỗi & khung tin `> 1 MiB` bị chặn an toàn, đổi ảnh liên tục 12 lần rồi `quit` ngay khi đang decode không treo/panic. |
| **E. Shared Components độc lập** | **Verified (PASS)** | `cargo test -p comp-image` và `cargo test -p comp-egui-viewport` chạy độc lập không cần `fw-*` hay `viewer-*`. |
| **F. Minimal Deep Library** | **Verified (PASS)** | `cargo test -p fw-protocol` và `cargo test -p fw-storage` chạy độc lập không kéo runtime/IPC/GUI. |
| **G. Multi-App & Multi-Instance Isolation** | **Verified (PASS)** | `fw-ipc/tests/multi_app_isolation.rs`: 2 `AppCore` khác nhau (`AlphaCore` & `BetaCore`) dùng chung thư mục sandbox và cùng `--instance demo` không đụng socket, config, journal hay định tuyến lệnh. |

---

## 4. Benchmark Baseline Phase 1 (Release Build — 10 lần chạy Warm mỗi cấu hình)

- **Phương pháp đo**: Bản build `--release` (`lto = "thin"`, `strip = "symbols"`), cùng máy Arch Linux Wayland 125% scale, hai fixture cố định (`320x240` PNG + JPEG), chạy 10 vòng độc lập liên tiếp cho Headless (`DISPLAY`/`WAYLAND_DISPLAY` unset) và 10 vòng độc lập cho GUI (`eframe 0.37` `glow`). Peak RSS thu thập từ nhân Linux qua `wait4` (`ru_maxrss`). Lưu ý: `gui_frame_ready_ms` đo thời điểm hoàn tất vẽ & gửi khung hình OpenGL đầu tiên của ứng dụng (không đồng nghĩa thời điểm compositor quét lên màn hình vật lý).

### 4.1 Kích thước Binary (`target/release`)
| Binary | Crate | Kích thước (Bytes) | Kích thước (MiB) |
|---|---|---:|---:|
| `photon-image-viewerctl` | `viewer-cli` | `2,249,944` | **2.15 MiB** |
| `photon-image-viewer-headless` | `viewer-headless` | `4,025,080` | **3.84 MiB** |
| `photon-image-viewer` | `viewer-gui` (`egui/eframe` `glow`) | `12,144,720` | **11.58 MiB** |

### 4.2 Độ trễ Vòng đời & Bộ nhớ (10 vòng lặp / cấu hình)
| Chỉ số đo | Headless Median | Headless p95 | GUI (`glow`) Median | GUI (`glow`) p95 |
|---|---:|---:|---:|---:|
| `core_ready_ms` | **1.98 ms** | 2.65 ms | **2.54 ms** | 3.10 ms |
| `control_ready_ms` (IPC listening) | **2.16 ms** | 2.82 ms | **2.87 ms** | 3.29 ms |
| `content_ready_ms` (initial PNG decoded) | **3.15 ms** | 3.62 ms | **3.86 ms** | 4.36 ms |
| `gui_frame_ready_ms` (first GL frame) | *(N/A)* | *(N/A)* | **62.97 ms** | 66.14 ms |
| `cli_dispatch_roundtrip_ms` (`zoom`) | **1.57 ms** | 1.68 ms | — | — |
| `screenshot_capture_ms` (GL read + PNG write) | *(Unsupported)* | *(Unsupported)* | **40.71 ms** | 63.68 ms |
| `quit_to_exit_ms` (IPC `quit` → process exit) | **11.59 ms** | 11.74 ms | **42.58 ms** | 48.95 ms |
| **Peak RSS (`ru_maxrss`)** | **23.74 MiB** | 23.74 MiB | **71.93 MiB** | 72.78 MiB |
