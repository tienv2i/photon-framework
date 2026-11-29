# Trạng thái Dự án — Photon Framework (`STATE.md`)

- **Phiên bản hiện tại**: `0.1.7-dev`
- **Giai đoạn hiện tại**: **Tách thuần hạ tầng L1 + L2 (`photon-framework`), chuẩn hóa `DialogFooterSpec` & tách bộ ứng dụng L3 sang `tienv2i/photon`**
- **Phạm vi Repository**:
  - **L1 (`crates/framework/*` — `8` crates)**: `fw-protocol`, `fw-storage`, `fw-runtime`, `fw-observe`, `fw-ipc`, `fw-cli`, `fw-shell`, `fw-automation`.
  - **L2 (`crates/components/*` — `5` crates)**: `comp-image`, `comp-dir-scan`, `comp-open`, `comp-egui-viewport`, `comp-egui-kit`.
  - **L3 Applications (tách sang `tienv2i/photon`)**: `photon-image-viewer`, `photon-image-manager` (refactor từ `image-browser`), `photon-image-editor` phụ thuộc trực tiếp `photon-framework` qua Cargo Git dependency.

## Bảng phân loại Trạng thái (`Implemented` / `Verified` / `Deferred`)

| Hạng mục | Phân loại | Bằng chứng kiểm chứng |
|---|---|---|
| **L1 Deep Framework (`fw-*`, 8 crates)** | **Implemented & Verified** | `check_deps.py` (`0` L2/GUI/decoder), `clippy -D warnings`, `cargo test --workspace`, `fw-ipc --features server` |
| **L2 `comp-egui-kit`** (DPI, built-in Noto Sans, Theme, Vector/SVG Icons, `rfd`/XDG Portal `PickColor`, `color_picker_dialog`, `segmented_control`, `dual_list_organizer_with_priority`, `floating_panel`, `popup_menu_with_options`, `dialog_footer` / `DialogFooterSpec`) | **Implemented & Verified** | `30/30` unit tests trong `comp-egui-kit` + kiểm chứng tích hợp E2E trên Viewer, Manager, Editor |
| **L2 `comp-egui-viewport`** (`AutoFit`, `TiledViewportPool` `512×512`, `ThumbnailTexturePool`, `reader`, FPS-invariant `compute_scroll_zoom_factor`) | **Implemented & Verified** | `14/14` unit tests trong `comp-egui-viewport` + OpenGL verification |
| **L2 `comp-image` / `comp-dir-scan` / `comp-open`** (`24+` codecs + CBZ/ZIP/PDF + `.ora`/`.psd`, lazy `libheif.so.1`/`libturbojpeg.so.0`, `ThumbnailDiskCache`, `name-first` scan `0` eager `stat`, `VolumeIoGate` probe, `48` MIME + `VirtualEntryRef`) | **Implemented & Verified** | `9/9` `comp-image`, `5/5` `comp-dir-scan`, `3/3` `comp-open` + `strace` & ma trận ổ đĩa thật |
| **Tách Repo L1+L2 Thuần (`0.1.7-dev`)** | **Implemented & Verified** | `just check` pass trọn `13` crates (`0` Cargo manifest warnings, `0` L3 crates) |
| **L1 Child Process Supervisor & Cross-System Flow Control (`docs/plans/post-phase-9-backlog.md` #3)** | **Deferred (RFC Next)** | Giữ L1 đóng băng API chờ RFC thiết kế riêng |

## Giới hạn hiện tại (Ghi nhận trung thực)
1. **Môi trường OS đã kiểm chứng trực tiếp**: Đã kiểm chứng toàn diện trên Linux **KDE Plasma Wayland (125% fractional scale)**. GNOME Wayland/X11 và Windows 10/11 đã kiểm chứng logic DPI qua unit tests, chưa chạy trực tiếp binary trên máy Windows thật.
2. **Định dạng nén đặc thù & Tier-3 Streaming**: Archive `.cbz`/`.zip` dùng `zip` crate, `.pdf` rasterize qua Poppler (`pdfinfo` + `pdftoppm`); một số định dạng nén block phức tạp (`WebP`/`AVIF`/`JXL`/`EXR`) vượt `ram_budget_mib` trả về `RamBudgetExceeded`.
