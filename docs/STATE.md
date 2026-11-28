# Trạng thái Dự án (`STATE.md`)

- **Phiên bản hiện tại**: `0.1.0-dev`
- **Giai đoạn hiện tại**: **Hoàn tất Phase 1, Phase 2 & Phase 3 (`photon-framework` + `comp-egui-kit` + `comp-dir-scan` + Zero-Wait Fast Loading, Adaptive I/O, Virtualized Filmstrip & Per-App Build/Install/Config); đang thẩm định kế hoạch Phase 4 (Single Built-in `Noto Sans` + `egui_glow` Tiled/LOD Large-Image Engine)**
- **Phạm vi ứng dụng hiện tại**:
  - `image-viewer`: Triển khai và kiểm chứng đầy đủ kiến trúc 3 tầng, mở ảnh tức thì trong thư mục lớn, điều tiết I/O thích ứng SSD/HDD/NTFS, Filmstrip ảo hóa `O(1)` và cấu hình/cài đặt riêng từng app.
  - `image-browser`: Chưa triển khai (thuộc Roadmap giai đoạn tiếp theo).
  - `image-editor`: Chưa triển khai (thuộc Roadmap giai đoạn tiếp theo).

## Bảng phân loại Trạng thái (`Implemented` / `Verified` / `Planned` / `Deferred`)

| Hạng mục | Phân loại | Bằng chứng kiểm chứng |
|---|---|---|
| **Phase 1**: L1 `fw-*` (8 crates), cô lập `(app_id, profile, instance_id)`, IPC/CLI/MCP `2024-11-05`, Journal/Replay/Automation | **Implemented & Verified** | Unit & integration tests pass, `check_deps.py` pass |
| **Phase 2**: L2 `comp-egui-kit` (DPI chống Double Scaling GNOME/KDE/Windows, Fonts, Studio Theme, Vector Icons, `rfd` Dialogs, Widgets) + App-local Viewer UI | **Implemented & Verified** | Kiểm chứng trực tiếp trên KDE Plasma Wayland 125% (`Native PPP = 1.25`), sửa triệt để tương phản chữ nút Light Theme |
| **Phase 3**: Zero-Wait Single-File Open + `comp-dir-scan` Name-First Batched Scanner + EXIF Orientation (`1..=8`) | **Implemented & Verified** | Unit test `BarrierDelayedScanner` + bằng chứng `strace` **0 lời gọi `stat` trên 999 tệp anh em** trong thư mục 1.000 tệp |
| **Phase 3**: Adaptive `VolumeIoGate` (`SSD` vs `HDD ROTA=1` vs `NTFS/FUSE`) + Directional Prefetch | **Implemented & Verified** | Tự nhận diện chính xác `tmpfs`, `local_ssd` (`ext4`), `rotational_hdd` (`ext4` & `ntfs`) trên phần cứng thật; giữ `content_ready ~ 3.4–3.9 ms` ngay cả với thư mục `10.000` ảnh trên HDD |
| **Phase 3**: App-Local Virtualized Filmstrip (`ScrollArea::show_viewport`) + Bounded RAM/GPU LRU (`32 MiB` + `32 MiB`) + Negative Error Cache | **Implemented & Verified** | 4 screenshots OpenGL thật (`OFF`, `ON settled`, `Click tile đổi ảnh`, `Studio Light HiDPI`), `26` UI nodes cố định trên thư mục `10.000` ảnh, thoát giữa tải `67–84 ms` |
| **Phase 3**: Per-App `build`, `install`, `install-dev` (`justfile` + `scripts/app.py`) & Per-App `ViewerConfig` (`config.json` tách `ui_state.json`) | **Implemented & Verified** | Kiểm chứng cài đặt/gỡ `photon-image-viewer-dev` + `.Dev.desktop` chạy song song cô lập `profile = dev` không đụng bản Prod |
| **Phase 4**: Single Built-in `Noto Sans` (0 đọc font cache) + `egui + eframe + Glow` Hardware Mipmaps, Zero-Copy Upload & `512×512` Tiled/LOD Large-Image Engine | **Planned (Audited — Awaiting Approval)** | Bản audit & kế hoạch chi tiết đã hoàn tất, chờ duyệt trước khi sửa code |
| `photon-image-browser` & `photon-image-editor` | **Deferred (Roadmap)** | Đã khai báo sẵn cấu trúc mở rộng trong `scripts/app.py` (chưa tạo crate rỗng) |

## Giới hạn hiện tại (Ghi nhận trung thực)
1. **Môi trường OS đã kiểm chứng trực tiếp**: Đã kiểm chứng GUI OpenGL và ma trận lưu trữ vật lý (`tmpfs`, SSD `ext4`, HDD `ext4`, HDD `ntfs`) trên Linux **KDE Plasma Wayland (125% fractional scale)**. GNOME Wayland/X11 và Windows 10/11 đã kiểm chứng qua unit tests, chưa chạy trực tiếp binary trên máy Windows thật.
2. **Ảnh vượt `GL_MAX_TEXTURE_SIZE` (`> 16384 px`) & Font Cache RSS**: Hiện ảnh chính vẫn nạp 1 texture đơn và `comp-egui-kit` còn bật `system-fonts` mặc định (`~80 MiB` RSS) — hai điểm này đã được audit đầy đủ để giải quyết triệt để ở **Phase 4**.
