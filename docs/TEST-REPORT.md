# Báo cáo Kiểm thử, Đồ thị Phụ thuộc & Đối chiếu Benchmark (`TEST-REPORT.md`)

> **Ghi chú giai đoạn**: Báo cáo tổng hợp kết quả kiểm thử hồi quy và đối chiếu hiệu năng qua **Phase 1 → Phase 2 → Phase 3** (bao gồm ma trận 4 môi trường lưu trữ vật lý thật: `tmpfs`, **SSD `ext4`**, **HDD `ext4`**, **HDD `ntfs`**) trên cùng máy kiểm chứng.

## 1. Môi trường Máy & Phần cứng Lưu trữ Kiểm chứng
- **Kho nguồn tham chiếu (`/home/huynhat/Projects/photon`)**: commit `8422969dab4ec73d9a2a9b1e618b84dafb8b1d31` *(giữ nguyên vẹn 100%)*.
- **Hệ điều hành & Hiển thị**: Arch Linux `x86_64` (`Linux 7.3.6-arch1-1`), KDE Plasma Wayland (`Native PPP = 1.25`).
- **Toolchain & Stack**: `rustc 1.100.0` (`edition = "2024"`), `egui 0.37.0` + `eframe 0.37.0` (`Glow`), `strace 7.3`, `just 1.59.0`.
- **Ma trận ổ đĩa vật lý thật trên máy**:
  1. `/tmp` — `tmpfs` (RAM)
  2. `/mnt/sdd-data` (`/dev/sdb3`, `ROTA=0`) — **SSD vật lý (`ext4`)**
  3. `/mnt/hdd-data-2` (`/dev/sda2`, `ROTA=1`) — **HDD cơ học quay đĩa thật (`ext4`)**
  4. `/mnt/hdd-data` (`/dev/sda1`, `ROTA=1`) — **HDD cơ học quay đĩa thật (`ntfs`)**

---

## 2. Kết quả Toàn Bộ Cổng Kiểm Tra Hồi Quy Phase 3 (`18` Crates)

| Lệnh kiểm tra | Exit Code | Kết quả |
|---|---|---|
| `python3 scripts/check_deps.py` | `0` | **PASS** — 8 crate L1 (0 GUI/decoder/app); 4 crate L2 (`comp-image`, `comp-dir-scan`, `comp-egui-viewport`, `comp-egui-kit` — 0 L1/L3, `comp-dir-scan` 0 GUI/decoder); `viewer-headless` 0 GUI; `viewer-cli` 0 GUI/decoder/`fw-runtime` |
| `cargo fmt --all -- --check` | `0` | **PASS** |
| `cargo clippy --workspace --all-targets -- -D warnings` | `0` | **PASS** (0 cảnh báo trên toàn bộ 18 crate) |
| `cargo test --workspace && cargo test -p fw-ipc --features server` | `0` | **PASS** (**35/35** unit & integration tests pass, gồm `BarrierDelayedScanner`, `VolumeIoGate` HDD reservation & hysteresis, EXIF orientation `1..=8`, thumbnail buckets, RAM/GPU LRU & negative cache) |
| `just build-headless viewer && just build-cli viewer && just build-release viewer --with-headless` | `0` | **PASS** (biên dịch độc lập từng role/app không kéo GUI vào headless/CLI) |
| `python3 scripts/verify_e2e_and_bench.py` | `0` | **PASS** (Scenarios A, B, C, D + 8 MCP tools + 10-run release benchmarks) |
| `python3 scripts/bench_phase3_storage.py` | `0` | **PASS** (`config` CLI, `install-dev`/`uninstall-dev`, `strace` 0 eager stat, 4 screenshots Filmstrip OpenGL, ma trận `1..10.000` tệp trên 4 ổ đĩa thật, dọn sạch 100% thư mục tạm) |

---

## 3. Bằng chứng Kỹ thuật Trọng tâm của Phase 3

1. **Bằng chứng `strace` (0 Eager Metadata Syscalls)**:
   - Khi mở 1 ảnh trong thư mục trộn `1.000` tệp (`800` ảnh `.png` + `200` tệp `.txt`), `strace -f -e trace=statx,newfstatat,stat,lstat` ghi nhận đúng **`0` lời gọi `stat`** lên 999 tệp anh em chưa mở (`sibling_stat_syscalls = 0`), trong khi vẫn liệt kê đủ `800` ảnh vào playlist!
2. **Bằng chứng Trực quan Screenshots OpenGL Thật (`artifacts/`)**:
   - `verified_phase3_filmstrip_off.png`: Filmstrip mặc định OFF (`0` RAM/GPU thumbnail entries), vùng ảnh chính chiếm trọn chiều cao cửa sổ.
   - `verified_phase3_filmstrip_on_settled.png`: Bật Filmstrip hiển thị chuẩn tỷ lệ khung hình cho ảnh ngang (`360×140`), ảnh dọc (`140×340`), ảnh vuông (`260×260`), ảnh xoay **EXIF Orientation 6** (`300×150 -> 150×300`) và ô báo lỗi `!` riêng cho tệp hỏng (`05_corrupt.png`, lưu trong negative cache không retry lặp).
   - `verified_phase3_filmstrip_selected_click.png`: Bấm chuột thật vào `filmstrip-tile-2` đổi ảnh chính sang `03_blue_square.png` và cập nhật viền chọn.
   - `verified_phase3_light_hidpi.png`: Giao diện Studio Light + cấu hình riêng `ui_scale_pct = 115%`, `font_scale_pct = 110%` mở đồng thời cả Filmstrip và Inspector (đã khắc phục luôn lỗi tương phản màu chữ nút trên nền sáng).
3. **Ảo hóa `O(visible)` & Thoát Tức Thì Giữa Tải Lớn**:
   - Với thư mục **`10.000` ảnh** khi bật Filmstrip, `debug ui-tree` chỉ tạo đúng **`26` semantic nodes** (`11` ô thumbnail đang nhìn thấy = `540 KiB` GPU VRAM, `14` ô trong RAM = `688 KiB`).
   - Gửi lệnh `quit` ngay khi đang quét và nạp thumbnail cho thư mục `10.000` ảnh thoát sạch (`exit_code = 0`) trong **`67.5 ms` (tmpfs) – `83.9 ms` (HDD)** mà không chờ cạn hàng đợi.

---

## 4. Đối chiếu Hiệu năng 10 Vòng Chạy Release: Phase 1 vs Phase 2 vs Phase 3 (Filmstrip OFF Default)

### 4.1 Kích thước Binary (`target/release`, `strip = "symbols"`, `lto = "thin"`)
| Binary | Phase 1 | Phase 2 | Phase 3 | Chênh lệch P2 → P3 |
|---|---:|---:|---:|---|
| `photon-image-viewerctl` (`viewer-cli`) | `2.15 MiB` | `2.15 MiB` | **`2.30 MiB`** (`2,413,072 B`) | `+0.15 MiB` (thêm `config`, `filmstrip`, `io-mode`, `select` & MCP tool thứ 8; vẫn nhẹ hơn **12.3×** so với `photonctl` cũ `29.6 MiB`) |
| `photon-image-viewer-headless` | `3.84 MiB` | `3.84 MiB` | **`4.18 MiB`** (`4,385,352 B`) | `+0.34 MiB` (thêm `comp-dir-scan`, `VolumeIoGate`, EXIF & `ViewerConfig`; **0% GUI**) |
| `photon-image-viewer` (`viewer-gui`) | `11.58 MiB` | `13.04 MiB` | **`13.58 MiB`** (`14,239,648 B`) | `+0.54 MiB` (thêm Virtualized Filmstrip, Thumbnail Coordinator & GPU Texture LRU) |

### 4.2 Độ trễ Khởi động & Vòng đời (Median qua 10 lần chạy Warm)
| Chỉ số | Headless P2 | Headless P3 | GUI (`glow`) P2 | GUI (`glow`) P3 | Đánh giá |
|---|---:|---:|---:|---:|---|
| `core_ready_ms` | 2.07 ms | **1.98 ms** | 2.94 ms | **2.32 ms** | Nhanh hơn / giữ nguyên |
| `control_ready_ms` | 2.28 ms | **2.16 ms** | 3.17 ms | **2.48 ms** | Nhanh hơn / giữ nguyên |
| `content_ready_ms` | 3.15 ms | **3.04 ms** | 4.24 ms | **3.76 ms** | Không có bất kỳ suy giảm nào từ scanner/filmstrip |
| `gui_frame_ready_ms` | — | — | 68.34 ms | **60.77 ms** | **Nhanh hơn ~7.5 ms** nhờ Filmstrip mặc định OFF lười hoàn toàn |
| `quit_to_exit_ms` | 11.76 ms | **11.66 ms** | 53.24 ms | **52.86 ms** | Thoát sạch sẽ, xóa hết socket/instance |
| **Peak RSS (`ru_maxrss`)** | 23.71 MiB | **24.13 MiB** | 80.11 MiB | **80.59 MiB** | Không đổi (`+0.48 MiB`) |

---

## 5. Kết quả Benchmark Ma Trận Lưu Trữ Vật Lý Thật (`N = 1 .. 10.000` ảnh, Median 3 vòng/điểm)

| Môi trường Lưu trữ Thật (`VolumeIoGate` tự dò) | Cỡ thư mục `N` | Strip OFF: `content_ready` / `gui_frame` | Strip ON: `content_ready` / `gui_frame` | Quét xong `N` tệp (`scan_settled`) | Hiện đủ Visible Thumbs (`strip_on`) | Peak RSS (OFF / ON) |
|---|---:|---:|---:|---:|---:|---:|
| **`tmpfs`** (`/tmp` → `fast`) | `1` | `3.98 ms` / `61.67 ms` | `4.63 ms` / `67.81 ms` | `76.7 ms` | `148.7 ms` | `76.7` / `80.9 MiB` |
| **`tmpfs`** (`/tmp` → `fast`) | `10,000` | **`2.97 ms`** / `61.23 ms` | **`3.51 ms`** / `69.63 ms` | `97.7 ms` | `229.7 ms` | `82.6` / `88.2 MiB` |
| **SSD `ext4`** (`/mnt/sdd-data`, `ROTA=0` → `fast`) | `1` | `3.37 ms` / `57.59 ms` | `3.65 ms` / `60.73 ms` | `75.3 ms` | `130.6 ms` | `76.3` / `81.7 MiB` |
| **SSD `ext4`** (`/mnt/sdd-data`, `ROTA=0` → `fast`) | `1,000` | `3.90 ms` / `61.65 ms` | `3.36 ms` / `61.97 ms` | `77.6 ms` | `227.4 ms` | `79.6` / `82.9 MiB` |
| **SSD `ext4`** (`/mnt/sdd-data`, `ROTA=0` → `fast`) | `10,000` | **`3.07 ms`** / `61.55 ms` | **`3.36 ms`** / `64.40 ms` | **`92.3 ms`** | `233.0 ms` | `83.3` / `89.3 MiB` |
| **HDD `ext4`** (`/mnt/hdd-data-2`, `ROTA=1` → `conservative`) | `1` | `3.21 ms` / `60.21 ms` | `3.22 ms` / `58.97 ms` | `76.5 ms` | `139.0 ms` | `76.6` / `84.1 MiB` |
| **HDD `ext4`** (`/mnt/hdd-data-2`, `ROTA=1` → `conservative`) | `1,000` | `3.32 ms` / `59.40 ms` | `3.14 ms` / `64.27 ms` | `79.9 ms` | `206.9 ms` | `77.2` / `82.1 MiB` |
| **HDD `ext4`** (`/mnt/hdd-data-2`, `ROTA=1` → `conservative`) | `10,000` | **`3.65 ms`** / `60.39 ms` | **`3.44 ms`** / `64.88 ms` | **`89.5 ms`** | `228.1 ms` | `83.3` / `88.9 MiB` |
| **HDD `ntfs`** (`/mnt/hdd-data`, `ROTA=1` → `conservative`) | `1` | `3.45 ms` / `63.78 ms` | `3.18 ms` / `61.02 ms` | `75.9 ms` | `130.2 ms` | `76.7` / `80.8 MiB` |
| **HDD `ntfs`** (`/mnt/hdd-data`, `ROTA=1` → `conservative`) | `1,000` | `3.35 ms` / `59.03 ms` | `4.29 ms` / `62.44 ms` | `75.5 ms` | `233.0 ms` | `77.0` / `82.2 MiB` |
| **HDD `ntfs`** (`/mnt/hdd-data`, `ROTA=1` → `conservative`) | `10,000` | **`3.62 ms`** / `59.99 ms` | **`3.88 ms`** / `62.77 ms` | **`91.3 ms`** | `214.6 ms` | `83.5` / `88.7 MiB` |

*(Số liệu chi tiết đầy đủ bao gồm cả `N = 100`, `min / median / p95 / max` và `deferred_bg_admissions` được lưu tại `artifacts/phase3_storage_bench.json`.)*
