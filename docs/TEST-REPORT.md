# Báo cáo Kiểm thử, Đồ thị Phụ thuộc & Đối chiếu Benchmark (`TEST-REPORT.md`)

> **Ghi chú giai đoạn**: Báo cáo tổng hợp kết quả kiểm thử hồi quy và đối chiếu hiệu năng **Trước (Phase 1) / Sau (Phase 2 — Shared GUI Kit & App-Local Components)** trên cùng máy kiểm chứng.

## 1. Môi trường Máy Kiểm chứng
- **Kho nguồn tham chiếu (`/home/huynhat/Projects/photon`)**: commit `8422969dab4ec73d9a2a9b1e618b84dafb8b1d31` *(giữ nguyên vẹn)*.
- **Hệ điều hành**: Arch Linux `x86_64` (`Linux 7.3.6-arch1-1`)
- **Desktop & Display Server thực tế**: KDE Plasma trên Wayland (`WAYLAND_DISPLAY=wayland-1`, `DISPLAY=:0`, `Native PPP = 1.25` — 125% fractional scaling).
- **Toolchain**: `rustc 1.100.0 (0ef1bc386 2026-11-09)` / `cargo 1.100.0` (`edition = "2024"`, `rust-version = "1.95"`).
- **GUI Stack**: `egui 0.37.0` + `eframe 0.37.0` (`Renderer::Glow`), `egui_system_font_provider 0.37.0` (`fontique 0.11.1`), `rfd 0.18.0` (`xdg-portal` + `wayland`).

---

## 2. Kết quả Lệnh Kiểm tra Hồi quy Phase 2

| Lệnh kiểm tra | Exit Code | Kết quả |
|---|---|---|
| `python3 scripts/check_deps.py` | `0` | **PASS** — 8 crate L1 (0 GUI/decoder/app); 3 crate L2 (`comp-image`, `comp-egui-viewport`, `comp-egui-kit` — 0 L1/L3); `viewer-headless` 0 GUI/`rfd`/`fontique`; `viewer-cli` 0 GUI/decoder/`fw-runtime` |
| `cargo fmt --all -- --check` | `0` | **PASS** |
| `cargo clippy --workspace --all-targets -- -D warnings` | `0` | **PASS** (0 cảnh báo trên toàn bộ 17 crate) |
| `cargo test --workspace && cargo test -p fw-ipc --features server` | `0` | **PASS** (**27/27** unit & integration tests pass, bao gồm 9 bài test mới của `comp-egui-kit` về chống double scaling GNOME Wayland/X11, KDE, Windows, FontManager, ThemeController, PendingDialog và Shared Widgets) |
| `cargo build --release -p viewer-headless -p viewer-cli -p viewer-gui` | `0` | **PASS** |
| `python3 scripts/verify_e2e_and_bench.py` | `0` | **PASS** (Scenarios A, B, C, D + kiểm chứng click mở `inspector-panel` & chụp `verified_phase2_inspector.png` + 10-run release benchmarks) |
| `python3 scripts/archive_walkthrough.py` | `0` | **PASS** (`docs/WALKTHROUGH.md` trong ngưỡng 220 dòng) |

---

## 3. Bằng chứng Trực quan & Hồi quy Kịch bản E2E (Phase 2)

- **Triệt tiêu lỗi Tofu ký tự & hiển thị Font hệ thống**: Trên `artifacts/verified_gui_cyan.png` và `artifacts/verified_phase2_inspector.png` (`1150×675` px ở 125% Wayland scale), toàn bộ biểu tượng (`Open`, `Prev`, `Next`, `Zoom -/+`, `Fit / Reset`, `Appearance`, `Info`, `Quit`) được vẽ bằng vector sắc nét, chữ hiển thị bằng `Noto Sans` của hệ thống (gồm cả dấu `×` và `·`), hoàn toàn không còn ô vuông `▯` như Phase 1.
- **Kiểm chứng App-local Inspector & DPI thực tế**: Sau lệnh click GUI thật `debug action --target-id btn-info --action click`, ngăn `inspector-panel` mở ra hiển thị chính xác `Desktop = kde_plasma`, `Window Backend = wayland`, `Native PPP = 1.25`, `User UI Scale = 100%`, và `debug ui-tree` báo đủ **13 semantic nodes**.
- **Bảo toàn 100% Headless / CLI / MCP / Replay**: `NormalizedViewerState` khớp tuyệt đối giữa Headless và GUI; `journal replay` đạt `divergences = 0`; MCP `2024-11-05` trả đủ 5 phản hồi JSON-RPC 2.0 sạch trên `stdio`.

---

## 4. Đối chiếu Hiệu năng Trước (Phase 1) vs Sau (Phase 2) — 10 Vòng Chạy Release

### 4.1 Kích thước Binary (`target/release`, `strip = "symbols"`, `lto = "thin"`)
| Binary | Phase 1 (Trước) | Phase 2 (Sau) | Chênh lệch | Nhận xét |
|---|---:|---:|---:|---|
| `photon-image-viewerctl` (`viewer-cli`) | `2,249,944 B` (2.15 MiB) | `2,249,944 B` (2.15 MiB) | **+0 B (0.0%)** | Cô lập tuyệt đối — CLI không bị ảnh hưởng bởi `comp-egui-kit` |
| `photon-image-viewer-headless` | `4,025,080 B` (3.84 MiB) | `4,025,080 B` (3.84 MiB) | **+0 B (0.0%)** | Cô lập tuyệt đối — Headless giữ nguyên từng byte |
| `photon-image-viewer` (`viewer-gui`) | `12,144,720 B` (11.58 MiB) | `13,673,616 B` (13.04 MiB) | **+1.46 MiB (+12.6%)** | Bổ sung `fontique` (`skrifa` shaping), `egui_system_font_provider` & `rfd` XDG Portal |

### 4.2 Độ trễ Vòng đời & Bộ nhớ (Median / p95 qua 10 lần chạy Warm mỗi cấu hình)

| Chỉ số | Headless Trước (P1) | Headless Sau (P2) | GUI (`glow`) Trước (P1) | GUI (`glow`) Sau (P2) | Đánh giá |
|---|---:|---:|---:|---:|---|
| `core_ready_ms` | 1.98 ms *(p95: 2.65)* | **2.07 ms** *(p95: 2.36)* | 2.54 ms *(p95: 3.10)* | **2.94 ms** *(p95: 3.90)* | Không đổi (trong sai số ~0.4 ms) |
| `control_ready_ms` | 2.16 ms *(p95: 2.82)* | **2.28 ms** *(p95: 2.61)* | 2.87 ms *(p95: 3.29)* | **3.17 ms** *(p95: 4.25)* | Không đổi |
| `content_ready_ms` | 3.15 ms *(p95: 3.62)* | **3.15 ms** *(p95: 3.52)* | 3.86 ms *(p95: 4.36)* | **4.24 ms** *(p95: 5.62)* | Không đổi |
| `gui_frame_ready_ms` | *(N/A)* | *(N/A)* | 62.97 ms *(p95: 66.14)* | **68.34 ms** *(p95: 71.40)* | **Nhờ nạp font hệ thống bất đồng bộ ngoài luồng vẽ**, độ trễ frame 1 giảm từ `126.41 ms` (khi quét đồng bộ) xuống sát mức Phase 1 (`+5.37 ms`) |
| `cli_dispatch_roundtrip_ms` | 1.57 ms *(p95: 1.68)* | **1.51 ms** *(p95: 1.77)* | — | — | Giữ nguyên tốc độ phản hồi IPC ~1.5 ms |
| `quit_to_exit_ms` | 11.59 ms *(p95: 11.74)* | **11.76 ms** *(p95: 12.00)* | 42.58 ms *(p95: 48.95)* | **53.24 ms** *(p95: 71.26)* | Thoát sạch sẽ và xóa toàn bộ socket/registry |
| **Peak RSS (`ru_maxrss`)** | 23.74 MiB | **23.71 MiB** | 71.93 MiB | **80.11 MiB** | Headless không đổi; GUI tăng ~8.2 MiB do `mmap` bảng chỉ mục `fontique` cho font hệ thống |
