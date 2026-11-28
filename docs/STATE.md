# Trạng thái Dự án (`STATE.md`)

- **Phiên bản hiện tại**: `0.1.2-dev`
- **Giai đoạn hiện tại**: **Hoàn tất Phase 5 (`Glow` Tiled + Multi-Resolution LOD Large-Image Engine, Hardware Mipmaps, Streaming Scanline Guard, `dialogs::{system, custom}`, sửa chuẩn `AutoFit` Wayland & chuyển quy ước kiểm chứng mặc định sang bản `dev`)**
- **Phạm vi ứng dụng hiện tại**:
  - `image-viewer`: Triển khai và kiểm chứng đầy đủ kiến trúc 3 tầng, 3 chế độ decode/hiển thị (`SingleTexture`, `TiledLod` `512×512` `glTexSubImage2D`, `StreamedOverview` `O(width)`), mở ảnh tức thì `21` nhóm định dạng (`HEIC/AVIF/WebP/JXL/SVG/RAW`), mở đa cửa sổ (`MultiWindow`), `AutoFit` cửa sổ chính xác theo tỷ lệ ngang/dọc, khóa UI khi mở hộp thoại hệ thống, Filmstrip ảo hóa `O(1)` và cấu hình/cài đặt riêng từng app.
  - `image-browser`: Chưa triển khai (thuộc Roadmap giai đoạn tiếp theo; đã sẵn sàng agent profile `image-browser-engineer`).
  - `image-editor`: Chưa triển khai (thuộc Roadmap giai đoạn tiếp theo; đã sẵn sàng agent profile `image-editor-engineer`).

## Bảng phân loại Trạng thái (`Implemented` / `Verified` / `Planned` / `Deferred`)

| Hạng mục | Phân loại | Bằng chứng kiểm chứng |
|---|---|---|
| **Phase 1**: L1 `fw-*` (8 crates), cô lập `(app_id, profile, instance_id)`, IPC/CLI/MCP `2024-11-05`, Journal/Replay/Automation | **Implemented & Verified** | Unit & integration tests pass, `check_deps.py` pass |
| **Phase 2**: L2 `comp-egui-kit` (DPI chống Double Scaling GNOME/KDE/Windows, Studio Theme, Vector Icons, `rfd` Dialogs, Widgets) + App-local Viewer UI | **Implemented & Verified** | Kiểm chứng trực tiếp trên KDE Plasma Wayland 125% (`Native PPP = 1.25`), sửa triệt để tương phản chữ nút Light Theme |
| **Phase 3**: Zero-Wait Single-File Open, `comp-dir-scan` (`0` eager `stat`), `VolumeIoGate` (SSD/HDD/NTFS), EXIF `1..=8`, Virtualized Filmstrip `O(1)`, Per-App `build/install/install-dev` & `ViewerConfig` | **Implemented & Verified** | Bằng chứng `strace` `0` sibling `stat`, ma trận `1..10.000` tệp trên 4 ổ đĩa thật, 4 screenshots OpenGL |
| **Phase 4**: Built-in `NotoSans-Regular.ttf` duy nhất (`0` quét OS font cache) + `FontSourcePolicy` | **Implemented & Verified** | `strace` xác nhận **`0` lượt mở font hệ thống**, `Peak RSS` giảm về **`76.71 MiB`**, screenshot `verified_phase4_noto_multiformat.png` hiển thị chuẩn 100% tiếng Việt |
| **Phase 4**: Shared `comp-open` + `comp-image` đa định dạng (`HEIC/HEIF` lazy `dlopen`, `AVIF/WebP/JXL/SVG/PSD/RAW`), `recent.json`, Drag-and-Drop, Open Folder & Full `44` MIME + `install-dev` nhanh | **Implemented & Verified** | `strace` chứng minh `libheif_loaded_during_png_open = false`, giải mã + Filmstrip đồng thời `AVIF/HEIC/PNG/SVG/TIFF/WebP`, `install-dev ~2.0s` / `relink-dev 94.3 ms` |
| **Phase 4**: `StartupWindowFitMode::AutoFit`, `WindowInstanceMode::MultiWindow` (`win-2`.. + `--reuse-window` IPC `< 3.5 ms`), `paint_modal_lock_scrim` & Hệ thống Agents phân cấp | **Implemented & Verified** | Mở `4800×3200` tự thu khít `1258×918 px`, mở song song `default` + `win-2`, handoff `--reuse-window` `3.41 ms`, hoàn thiện `AGENTS.md` con & `.agents/skills/*` |
| **Phase 5**: `comp-egui-kit::dialogs::{system, custom}` (`settings_dialog`), `Icon`-only Toolbar, Canvas Edge Back/Next Hover Nav, `Glow` Hardware Mipmaps, `512×512` Tiled Pyramid + LOD (`TiledViewportPool` `glTexSubImage2D`), `O(width)` PNG Streaming Guard, `ViewportDiagnostics` & sửa `AutoFit` Wayland + Dev-First Verification | **Implemented & Verified** | Mở & pan `20,000×3,000` panorama (`> GL_MAX_TEXTURE_SIZE=16384`), `6,000×4,000` (24 MP), streaming `16,384×16,384` (`1.07 GiB` raw, RSS `156.3 MiB`), `0` idle frames trong 1.0 s, `AutoFit` khớp chuẩn 6 tỷ lệ ảnh, toolbar icon + 2 nút edge nav ẩn/hiện theo vùng ảnh & hộp thoại `Settings` modal 3 tab |
| Archive containers (`.cbz`, `.zip`, `.pdf`) | **Deferred** | Tạm hoãn có chủ đích theo chỉ đạo để ưu tiên tốc độ Viewer |
| `photon-image-browser` & `photon-image-editor` | **Deferred (Roadmap)** | Đã khai báo sẵn cấu trúc mở rộng trong `scripts/app.py` và `.agents/skills/` (chưa tạo crate rỗng) |

## Giới hạn hiện tại (Ghi nhận trung thực)
1. **Môi trường OS đã kiểm chứng trực tiếp**: Đã kiểm chứng GUI OpenGL và ma trận lưu trữ vật lý trên Linux **KDE Plasma Wayland (125% fractional scale)**. GNOME Wayland/X11 và Windows 10/11 đã kiểm chứng logic DPI qua unit tests, chưa chạy trực tiếp binary trên máy Windows thật.
2. **Streaming Guard cho định dạng non-PNG vượt RAM budget (`512 MiB`)**: Hiện `stream_png_overview` hỗ trợ giải mã quét từng dòng `O(width)` cho PNG khổng lồ (`e.g. 16384×16384`), các định dạng non-PNG vượt trần `ram_budget_mib` sẽ trả lỗi có cấu trúc `RamBudgetExceeded` thay vì tự động downscale OOM. Hộp thoại Settings trên nền `dialogs::custom::modal_dialog` sẵn sàng mở rộng ở Phase kế tiếp.
