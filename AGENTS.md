# AI Agent Instructions — Photon Framework (`0.1.7-dev`, Pure L1 + L2)

> **Phạm vi kho mã nguồn**: `photon-framework` chứa **duy nhất tầng hạ tầng L1 (`crates/framework/fw-*`, `8` crates)** và **bộ thư viện dùng chung L2 (`crates/components/comp-*`, `5` crates)**. Bộ ứng dụng sản phẩm **L3** (`photon-image-viewer`, `photon-image-manager`, `photon-image-editor`) được tách riêng tại repository [`tienv2i/photon`](https://github.com/tienv2i/photon) và phụ thuộc `photon-framework` qua Cargo Git dependency.

Đọc kỹ [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), [`docs/COMPONENTS.md`](docs/COMPONENTS.md), [`docs/STATE.md`](docs/STATE.md), [`docs/WALKTHROUGH.md`](docs/WALKTHROUGH.md) và [`docs/TEST-REPORT.md`](docs/TEST-REPORT.md) trước khi chỉnh sửa mã nguồn.

## 0. Phân cấp Agent Chuyên trách theo Tầng

| Phân hệ | Quy tắc Thư mục (`AGENTS.md`) | Skill Chuyên trách (`.agents/skills/`) | KPI & Trọng tâm Bắt buộc |
|---|---|---|---|
| **L1 Deep Framework** (`crates/framework/fw-*`) | [`crates/framework/AGENTS.md`](crates/framework/AGENTS.md) | `l1-framework-engineer` | Bền vững API, tính tất định replay, `0%` GUI / decoder / L2 / L3 |
| **L2 Shared Components** (`crates/components/comp-*`) | [`crates/components/AGENTS.md`](crates/components/AGENTS.md) | `l2-components-engineer` | UI Kit trực tiếp `egui`, an toàn decoder/lazy `dlopen`, `0` eager `stat` |

## 1. Ranh giới Kiến trúc L1 & L2 (Non-negotiable)

1. **L1 — Deep Framework (`crates/framework/fw-*`)**:
   - Tuyệt đối KHÔNG phụ thuộc `crates/components/*`, bất kỳ ứng dụng L3 nào (`crates/apps/*`), bất kỳ toolkit GUI/windowing/renderer/dialog/font nào (`egui`, `eframe`, `winit`, `glow`, `wgpu`, `iced`, `rfd`, `fontique`) hay image decoder (`image`, `jxl-oxide`, `resvg`, `usvg`, `psd`), kể cả trong `dev-dependencies` và `build-dependencies`.
   - Không hardcode danh tính ứng dụng; mọi định danh đi qua `AppBranding` và bộ ba `(app_id, profile, instance_id)`.
   - `fw-protocol` và `fw-storage` tuyệt đối không kéo `tokio`, `fw-runtime`, `fw-ipc` hay `tracing-subscriber` để CLI downstream giữ chi phí khởi động tối thiểu.
   - Không thay đổi breaking API tầng L1 nếu không có nhu cầu thực tế đã kiểm chứng trên ít nhất 2 ứng dụng L3.
2. **L2 — Shared Components (`crates/components/comp-*`)**:
   - **Ưu tiên tối đa sử dụng và mở rộng shared components sẵn có thay vì tạo crate mới**: Khi cần tính năng giao diện, dialog/popover, context menu, thanh kéo thông số, sidebar panel, clipboard, thao tác tệp hệ thống, hình học viewport / Dual / Manhwa hay decode ảnh, bắt buộc bổ sung trực tiếp vào đúng crate `comp-*` hiện có (`comp-egui-kit`, `comp-egui-viewport`, `comp-image`, `comp-dir-scan`, `comp-open`) — **tuyệt đối không tự ý tạo crate mới**.
   - Không phụ thuộc ngược vào `fw-*` (L1) hay bất kỳ domain app L3 nào.
   - Không xây dựng GUI framework mới bao bọc hoặc thay thế `egui`; các component GUI làm việc trực tiếp trên `&egui::Context` / `&mut egui::Ui` và trả về `egui::Response` / `InnerResponse<R>` gốc.
   - `comp-image`: thuần Rust + lazy `dlopen` (`libheif.so.1`, `libturbojpeg.so.0`) theo nhu cầu (`0%` GUI, `0.00 ms` startup overhead).
   - `comp-dir-scan`: thuần Rust (`0%` GUI, `0%` image decoder) — quét `name-first` theo lô có huỷ hợp tác (`0` eager `stat()`), bảo toàn `PathBuf`, phân loại ổ đĩa (`tmpfs`, `SSD`, `HDD ROTA=1`, `FUSE/NTFS`, `Network`).
   - `comp-open`: thuần Rust (`0%` GUI, `0%` image decoder) — bảng định dạng, container & XDG MIME dùng chung cho Viewer/Manager/Editor, magic-byte sniffer, `VirtualEntryRef` (`photon-zip://`, `photon-pdf://`), giải mã `file://` URI, mở rộng thư mục.
   - `comp-egui-viewport`: phép tính viewport ảnh, `GenerationTextureCache`, `TiledViewportPool`, `ThumbnailTexturePool`, `reader`, `compute_scroll_zoom_factor`, `SemanticCollector`, `ViewportCommand::Screenshot`.
   - `comp-egui-kit`: chuẩn hóa đa nền tảng cho **GNOME (Wayland/X11), KDE Plasma và Windows** gồm `dpi` (chống double scaling), `fonts` (nhúng 1 font duy nhất `NotoSans-Regular.ttf`, `0` quét font cache hệ thống + `FontSourcePolicy`), `theme` (Studio Dark/Light/System + Design Tokens), `icons` (vector painter + SVG), `dialogs` (`system` via `rfd`/XDG Portal + `custom` + `color_picker`), `drop_target`, `sidebar` (dock + floating multi-edge resize) và `widgets` dùng chung.
   - **Quy tắc chống Double Scaling bắt buộc**: `egui-winit` đã tính `pixels_per_point = ctx.zoom_factor() * window.scale_factor()`. Tuyệt đối KHÔNG nhân `native_pixels_per_point`, `GDK_SCALE` hay `Xft.dpi / 96` vào `zoom_factor`. Trên X11 và Windows, `os_text_scale` luôn cố định `= 1.0`; chỉ đọc `text-scaling-factor` trên GNOME Wayland khi chưa được gộp vào `native_pixels_per_point`. Không nhân tích lũy `Style.text_styles` qua từng frame.
3. **Không tự khởi tạo ngầm**: Không crate thư viện nào tự sinh thread, runtime, socket, logger, font scanner hay renderer chỉ vì được import/link. Host executable L3 sở hữu vòng đời khởi tạo và dọn dẹp.

## 2. Quy trình Kiểm chứng trước khi Hoàn tất Thay đổi

Luôn chạy đủ và kiểm tra kết quả thực tế (`just check`):
1. `python3 scripts/check_deps.py` (xác nhận không có L3 crate và 100% bất biến L1/L2)
2. `cargo fmt --all -- --check`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo test --workspace && cargo test -p fw-ipc --features server`
5. Khi cập nhật API ảnh hưởng L3 (`comp-egui-kit`, `comp-egui-viewport`, `fw-*`), kiểm chứng tích hợp sang workspace `/home/huynhat/Projects/photon` (có thể dùng `[patch."https://github.com/tienv2i/photon-framework.git"]` trong `.cargo/config.toml` khi dev local song song).

## 3. Quy tắc Tăng Phiên bản, Tài liệu, Lưu trữ Walkthrough & Git sau mỗi Phase (Bắt buộc)

1. **Tự động tăng phiên bản sau mỗi Phase (`just bump-phase` / `python3 scripts/bump_version.py`)**:
   - Định dạng `0.<minor>.<patch>-<stage>` (`dev` -> `alpha` -> `beta`, `<minor>` `1..=9`, `<patch>` `0..=9`; tuyệt đối không tự nhảy lên `1.0.0`).
   - Sau khi bump `Cargo.toml`, cập nhật đồng bộ `Cargo.lock` và số phiên bản trong `docs/STATE.md` / `docs/WALKTHROUGH.md`.
2. **Cập nhật đầy đủ tài liệu trong workspace**: `README.md` và `docs/{ARCHITECTURE,COMPONENTS,STATE,TEST-REPORT,WALKTHROUGH}.md`.
3. **Cơ chế Archive khi `docs/WALKTHROUGH.md` quá dài**: Luôn chạy `python3 scripts/archive_walkthrough.py` (ngưỡng `220` dòng và trên `2` mục `## Phase`, tự chuyển phase cũ sang `docs/archive/walkthrough-archive.md`).
4. **Commit & Push sau mỗi Phase**: Kiểm thử pass -> bump version -> cập nhật docs -> `git commit` -> `git push origin main`.

## 4. Luật Thiết kế Giao diện Dùng Chung trong `comp-egui-kit` (UI Design Rules — Bắt buộc)

1. **Segmented Control `[op1 | op2 | op3]` (`segmented_control`)**: Khối liền lạc duy nhất có viền bao quanh (`border_strong`) và separator dọc; chỉ dùng cho `2–3` tuỳ chọn rời rạc ngang cấp.
2. **Ưu tiên Dropdown (`ComboBox`)**: Cho tập `>= 4` mục hoặc có `Custom...`.
3. **Bố cục Settings Grid 2 cột & Canh phải đồng đều**: `setting_row`, `setting_toggle_row`, `setting_dimensions_row`, `preset_color_dropdown`, `labeled_scrubber` thẳng một mép phải chung; không animate resize dialog khi chuyển tab.
4. **Color Option Dropdown + Color Picker**: 1 Dropdown duy nhất (không swatch rời bên ngoài), chọn `Custom…` mở `color_picker_dialog` (HSV wheel + Value + `#RRGGBB` + `Pick`), giá trị hiển thị `Custom #RRGGBB`.
5. **Quick Actions Dual-List**: Dùng `dual_list_organizer` / `dual_list_organizer_with_priority` (2 cột + `Add >`/`< Remove` + `Up`/`Down` + `Pin`/`PinOff`).
6. **Modal Layering & Dialog Resize**: Backdrop ở `Order::Middle` (`move_to_top`), thấp hơn `Order::Foreground` của Dialog; modal cấp 2 dùng `Order::Tooltip`; resize dialog chỉ qua góc dưới bên phải.
7. **Toggle Popover / Menu (`popup_menu_with_options`)**: Truyền `trigger_rect` (nhấn 1 mở, nhấn 2 đóng), dùng `trailing_check: true` + `stay_open_ids` cho các mục toggle trực tiếp.
8. **Dialog Footer & Deferred Staged Draft (`dialog_footer` / `DialogFooterSpec`)**: Mặc định cho dialog cấu hình dùng `DialogFooterSpec::restore_ok_cancel_apply` (`Restore Default` trái `---` `OK` | `Cancel` | `Apply` phải), mọi widget chỉ cập nhật bản nháp (`draft`) cho tới khi bấm `Apply` hoặc `OK`.
