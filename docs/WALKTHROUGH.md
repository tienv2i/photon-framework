# Nhật ký Triển khai Dự án (`WALKTHROUGH.md`)

Tài liệu tóm tắt các kết quả kiến trúc và kiểm chứng qua từng giai đoạn của workspace `photon-framework`.
*(Khi tệp vượt quá 220 dòng và có trên 2 phase, chạy `python3 scripts/archive_walkthrough.py` để tự động chuyển các phase cũ sang `docs/archive/walkthrough-archive.md`.)*

## Phase 1 — Deep Framework (`L1`), Cô lập Headless/CLI & Verification Viewer (`0.1-dev`)

- **Mục tiêu**: Thiết lập 1 Git repository / 1 Cargo workspace duy nhất theo PLAN v6, bóc tách và nâng cấp tầng hạ tầng sâu `fw-*` từ `tienv2i/photon`, trích 2 component tối giản (`comp-image`, `comp-egui-viewport`) và kiểm chứng toàn trình qua ứng dụng `image-viewer` đơn giản.
- **Kết quả chính**:
  - Hoàn thiện 8 crate L1 (`fw-protocol`, `fw-storage`, `fw-runtime`, `fw-observe`, `fw-ipc`, `fw-cli`, `fw-shell`, `fw-automation`) hoàn toàn không phụ thuộc GUI hay image decoder; bổ sung cô lập `(app_id, profile, instance_id)`, bộ nhớ đệm `idempotency_key`, giới hạn khung NDJSON `1 MiB`, kiểm tra UID `SO_PEERCRED` và router debug có deadline.
  - Tách riêng `viewer-headless` (`3.84 MiB`, chạy sạch khi gỡ `DISPLAY`/`WAYLAND_DISPLAY`), `viewer-cli` (`2.15 MiB`, 0 GUI/decoder/actor, tích hợp MCP `2024-11-05` `stdio`) và `viewer-gui` (`11.58 MiB` trên `eframe 0.37` `glow`).
  - Vượt qua toàn bộ kịch bản kiểm chứng A–G (screenshot OpenGL thật trên Wayland 125% fractional scale, click nút GUI thật qua `raw_input_hook`, replay `divergences = 0`, 9 bài kiểm thử lỗi và cô lập 2 `AppCore` trùng tên instance).

## Phase 2 — Shared GUI Kit (`comp-egui-kit`) & App-Local Viewer Components

- **Mục tiêu**: Xây dựng bộ Shared GUI Components mỏng dựa trên `egui 0.37` hỗ trợ đồng nhất **GNOME (Wayland/X11), KDE Plasma và Windows** (đặc biệt xử lý triệt để lỗi double scaling), đồng thời tổ chức lại các thành phần đặc thù của Image Viewer thành App-local components mà không phá vỡ khả năng headless, CLI, IPC, MCP hay automation.
- **Kết quả chính**:
  - **L2 `crates/components/comp-egui-kit`**:
    - `dpi`: Triển khai `PlatformDpiProbe`, `resolve_scale_state` và `DpiController` tách biệt `native_pixels_per_point`, `user_ui_scale` (`set_zoom_factor`) và `effective_font_scale`; chặn hoàn toàn double scaling từ `GDK_SCALE` / `Xft.dpi` trên GNOME Wayland và GNOME X11.
    - `fonts`: Tích hợp `egui_system_font_provider` + `fontique` (`fontconfig-dlopen` trên Linux, `DirectWrite` trên Windows) nạp font bằng `mmap`, tự động chọn họ chữ bản địa (`Adwaita Sans`/`Cantarell`, `Noto Sans`, `Segoe UI`) kèm fallback đa ngôn ngữ (Tiếng Việt, CJK).
    - `theme` & `icons`: Chuyển bảng màu trung tính Studio (`Dark`/`Light`/`System` qua `ThemePreference`) và `DesignTokens` sang `egui`; bổ sung `icons` vẽ vector trực tiếp trên `Painter`, khắc phục triệt để lỗi ô vuông `▯` của ký tự Unicode trên nút điều hướng ở Phase 1.
    - `dialogs` & `widgets`: Bổ sung `PendingDialog` gọi `rfd` bất đồng bộ ngoài luồng GUI (XDG Desktop Portal trên GNOME/KDE, Win32 `IFileDialog` trên Windows) và bộ shared widgets trả về `egui::Response` gốc.
  - **L3 App-local Components (`crates/apps/image-viewer/gui/src/components/*`)**:
    - Tách gọn `top_bar.rs`, `canvas_stage.rs`, `inspector_panel.rs` (hiển thị metadata ảnh + chẩn đoán DPI/Font thời gian thực), `appearance_popover.rs` (đổi trực tiếp Theme, UI Scale, Font Scale, Display Font) và `status_bar.rs`.

## Phase 3 — Fast Image Loading, Adaptive I/O, Virtualized Filmstrip & Per-App Build/Install/Config

- **Mục tiêu**: Tách hoàn toàn đường găng hiển thị ảnh đầu tiên khỏi việc quét thư mục lớn, điều tiết I/O thích ứng theo từng ổ đĩa (`SSD` vs `HDD` vs `NTFS/FUSE`), xây dựng pipeline thumbnail có trần RAM/GPU cùng thanh Filmstrip ảo hóa `O(visible)` ở tầng App-local, đồng thời chuẩn hóa hệ thống `build`, `install`, `install-dev` và `config.json` độc lập cho từng ứng dụng.
- **Kết quả chính**:
  - **L2 `comp-image` & `comp-dir-scan`**:
    - Bổ sung đọc nhanh header **EXIF Orientation (`1..=8`)** cho cả JPEG (`APP1`) và PNG (`eXIf`) cùng bộ tạo thumbnail giữ nguyên tỷ lệ khung hình theo bậc kích thước chuẩn **`128 / 192 / 256 / 384 px`**.
    - Tạo `comp-dir-scan` thuần dữ liệu: quét thư mục `name-first` theo lô (`batch_size = 256`) có cờ hủy hợp tác `AtomicBool` (chứng minh bằng `strace`: **0 lời gọi `stat` lên 999 tệp anh em** trong thư mục 1.000 tệp), sắp xếp tự nhiên bảo toàn `PathBuf` gốc không mất mát dữ liệu và tự nhận diện `tmpfs`, `LocalSsd (ROTA=0)`, `RotationalHdd (ROTA=1)`, `SlowMountOrFuse`, `NetworkOrRemote`.
  - **L3 `ViewerCore` Zero-Wait & `VolumeIoGate` (`viewer-core`)**:
    - Mở 1 ảnh đơn giải mã và xuất `content_ready` ngay (`~3.4–3.9 ms` ngay cả trong thư mục `10.000` tệp trên HDD cơ học `ext4`/`ntfs`), sau đó hợp nhất danh sách quét nền theo `ItemId` ổn định mà không giải mã lại ảnh hay reset zoom/pan.
    - `VolumeIoGate` giữ 1 slot riêng cho Foreground, cache thông tin thiết bị theo thư mục cha và tự động chặn/hoãn tác vụ nền trên ổ `Conservative` khi ảnh chính đang đọc (`deferred_bg_admissions` được ghi nhận đầy đủ qua `query io-diagnostics`).
  - **L3 App-Local Virtualized Filmstrip (`viewer-gui`)**:
    - Triển khai `filmstrip.rs` trên `ScrollArea::horizontal().show_viewport` (mặc định OFF `0 B` chi phí; khi ON với `10.000` ảnh chỉ tạo đúng `26` UI semantic nodes), `thumbnail_coordinator.rs` (hàng đợi `<= 64`, RAM LRU `32 MiB`, Negative Error Cache `15s` TTL) và `thumbnail_textures.rs` (GPU LRU `32 MiB`, `<= 3` uploads/frame, thu hồi ngay 100% VRAM thumbnail khi tắt strip). Khắc phục luôn độ tương phản chữ của nút `Secondary` trên nền sáng (`Color32::PLACEHOLDER`).
  - **Per-App Build / Install / `install-dev` & Independent Config (`justfile`, `scripts/app.py`, `ViewerConfig`)**:
    - Tách bạch `config.json` bền vững của từng app (`~/.config/photon-image-viewer[-dev]/config.json`, quản lý offline qua `photon-image-viewerctl config {path,show,init,validate}`) khỏi `ui_state.json` của từng cửa sổ.
    - Hỗ trợ `just build viewer`, `just build-headless viewer`, `just install-user viewer` và `just install-dev viewer` (tạo bộ `-dev` + `.Dev.desktop` chạy song song cô lập 100% với bản Prod và không đụng tới bộ `photon` cũ trên máy).

## Phase 4 — Single Built-in `Noto Sans`, Shared `comp-open`, Multi-Format Codecs, Full MIME, `AutoFit`, `MultiWindow` & Modal Lock (`0.1.1-dev`)

- **Mục tiêu**: Tối ưu khởi động bằng 1 font `Noto Sans` nhúng duy nhất (`0` đọc OS font cache), tạo component dùng chung `comp-open`, mở rộng định dạng ảnh hiện đại (gồm lazy `dlopen` `libheif.so.1` cho `HEIC/HEIF`), đăng ký đầy đủ `44` MIME ảnh khi cài đặt + tối ưu `install-dev` siêu nhanh, đồng thời tinh chỉnh `AutoFit` kích thước cửa sổ lúc mở, đa cửa sổ `MultiWindow`, khóa UI khi mở modal hệ thống và thiết lập hệ thống Agent phân cấp.
- **Kết quả chính**:
  - **L2 `comp-egui-kit` (Font `0`-Cache, Drag-Drop & Modal UI Lock)**:
    - Tắt `default_fonts` của `egui`/`eframe` và chuyển `system-fonts` thành feature tùy chọn; nhúng duy nhất `NotoSans-Regular.ttf` (`607.9 KiB` `SIL OFL-1.1`), giữ `FontSourcePolicy` (`BuiltinNotoOnly`, `CustomFontFiles`, `SystemCatalog`) sẵn sàng. Chứng minh bằng `strace`: **`0` lời gọi đọc font hệ thống**, giảm Peak RSS xuống **`76.71 MiB`**.
    - Bổ sung `drop_target` (`poll_file_drop`, `paint_drop_overlay`) và `paint_modal_lock_scrim` phủ `Order::Foreground` nuốt toàn bộ thao tác chuột/cuộn khi modal hệ thống (`Open File` / `Open Folder`) đang mở.
  - **L2 `comp-open` & `comp-image` + L1 `fw-storage` `recent.json`**:
    - Tạo crate L2 `comp-open` (`0%` GUI/decoder): đăng ký `21` nhóm định dạng (`61` đuôi, `44` MIME XDG — tạm hoãn `cbz/zip/pdf`), magic-byte sniffer (gồm `ftyp` `heic`/`heif`/`avif`), giải mã `file://` URI, mở rộng thư mục và bộ lọc hộp thoại.
    - Mở rộng `comp-image` hỗ trợ `PNG/APNG`, `JPEG`, `WebP`, `GIF`, `BMP`, `TIFF`, `QOI`, `TGA`, `ICO/CUR/ICNS`, `PNM`, `HDR`, `EXR`, `Farbfeld`, `DDS`, `AVIF`, `JXL`, `SVG/SVGZ`, `PSD`, Camera `RAW` và lazy `dlopen("libheif.so.1")` cho `HEIC/HEIF/HIF` (`libheif_loaded_during_png_open = false`).
  - **L3 `AutoFit`, `MultiWindow`, Full MIME `install-dev` & Hierarchical Agents**:
    - Bổ sung `WindowConfig` (`WindowInstanceMode::{MultiWindow, SingleWindowReuse}` + pooled slots `default` / `win-2`... + `--reuse-window`, `StartupWindowFitMode::{AutoFit, RememberLastSize, FixedSize}`) trong `ViewerConfig`; `compute_startup_window_fit` tự thu cửa sổ ảnh `4800×3200` về `1258×918 px`.
    - Đưa `44` MIME ảnh vào `.desktop.in` + `scripts/app.py`, tối ưu `install-dev` (`~2.0s` incremental, `relink-dev 94.29 ms`).
    - Thiết lập quy tắc Agent phân cấp (`AGENTS.md` tầng L1/L2/`image-viewer`, `.agents/skills/*`) và script `scripts/bump_version.py` (`0.1.0-dev -> 0.1.1-dev`).

## Phase 5 — `Glow` Tiled + Multi-Resolution LOD, Streaming PNG Guard, `dialogs::{system, custom}`, Wayland `AutoFit` & Dev-First Verification (`0.1.2-dev`)

- **Mục tiêu**: Nâng cấp động cơ render ảnh trên `egui + eframe + Glow` để xử lý mượt từ ảnh thường đến ảnh khổng lồ vượt `GL_MAX_TEXTURE_SIZE` và vượt trần RAM, tách `dialogs::{system, custom}` cho UI Kit, khắc phục triệt để căn chiều ngang `AutoFit` lúc khởi động trên Wayland, và chuẩn hóa quy trình kiểm chứng mặc định bằng bản `dev` (`--release` chỉ chạy khi được yêu cầu).
- **Kết quả chính**:
  - **L2 `comp-egui-kit` (`dialogs::{system, custom}`, `Icon` & `edge_nav_button`)**: Tách `dialogs.rs` thành `dialogs/system.rs` (`PendingDialog`, `FileFilterSpec`) và `dialogs/custom.rs` (`modal_dialog`, `confirm_dialog`, `popover_window`, `settings_dialog` kèm scrim khóa UI, tabs & footer chuẩn); bổ sung `Icon::ImageFile`, `Icon::Settings` và widget `edge_nav_button` (`56 pt` vùng viền trái/phải canvas: luôn hiện khi có lề, tự ẩn khi ảnh tràn mép và hiện lại khi hover).
  - **L3 UI Toolbar Icon, Edge Navigation & Settings Modal (`viewer-gui`)**: Chuyển toàn bộ nút trên `top_bar.rs` sang icon + tooltip (`min_width_pt = 560 pt`, status bar cắt chữ tránh tràn khi cửa sổ hẹp), gắn 2 nút Back/Next cạnh canvas (`canvas_stage.rs` + `compute_edge_nav_overlap`), thay popover rời bằng `settings_dialog.rs` 3 tab (`Appearance`, `Window & Startup`, `I/O & Cache`).
  - **L2 `comp-image::tiled` + `DecodeBudget`**: Tách biệt `DecodeLimits` (an toàn tới `32,768 px` / `300 MP`) khỏi `DecodeBudget` (`ram_budget_mib = 512`, `single_tex_max_edge = min(GL_MAX_TEXTURE_SIZE, 4096)`, `64 MiB`). Sinh Base Overview (`<= 2048 px`) + `MipPyramid` + hàm cắt tile `512×512` (`510×510` nội dung + `1 px` viền clamp), cùng `stream_png_overview` (`png::Decoder::next_row` tốn `O(width)` RAM cho PNG khổng lồ như `16,384×16,384` `1.07 GiB` raw).
  - **L2 `comp-egui-viewport::tiled` (`TiledViewportPool`)**: Kích hoạt hardware mipmap (`OVERVIEW_TEXTURE_OPTIONS`) cho ảnh thường và Base Overview; vẽ tile `512×512` với UV `[1/512 .. (1 + content)/512]` không vết nối, ưu tiên tâm màn hình + vành prefetch `1` tile (tối đa `4` uploads/frame), thu hồi và tái sử dụng slot GPU qua `TextureHandle::set_partial` (`glTexSubImage2D`).
- **L3 `AutoFit` Wayland Fix & Telemetry (`viewer-protocol`, `viewer-core`, `viewer-gui`, `viewer-cli`)**: Chờ Frame 0 hoàn tất map cửa sổ (`frame_id >= 1`, kiểm tra hội tụ `content_rect` tối đa 4 nhịp và nâng `min_width_pt` lên `760 pt`) khắc phục việc KWin Wayland ghi đè `InnerSize` khiến ảnh mọi tỷ lệ mở ra khớp chuẩn chiều ngang lẫn chiều dọc (`1920×1080 -> 1499×918 px`, `2400×600 -> 1633×550 px`, `20000×3000 -> 1633×550 px`); bổ sung `ViewerQuery::ViewportDiagnostics` và mục `Glow Viewport & LOD` trong Inspector.
  - **Quy ước Dev-First Verification (`0.1.2-dev`)**: Cập nhật `AGENTS.md`, `justfile` và toàn bộ 4 script `verify_*.py` / `bench_phase3_storage.py` sang mặc định kiểm chứng trên `target/debug` (`--release` là tuỳ chọn khi yêu cầu).

## Phase 6 — UI/UX Polish, Reorderable Sidebar, Color Scrubbers, Smart Dialogs & Manga Dual / Manhwa Vertical Modes (`0.1.3-dev`)

- **Mục tiêu**: Nâng cấp trọn vẹn trải nghiệm tương tác của Image Viewer đồng thời mở rộng bộ L2 shared components (`comp-egui-kit`, `comp-egui-viewport`, `comp-image`) và tài liệu chuẩn ([`docs/COMPONENTS.md`](COMPONENTS.md)) cho các ứng dụng kế tiếp (`image-browser`, `image-editor`).
- **Kết quả chính**:
  - **Cửa sổ, Focus & Smooth Resize (`viewer-host`, `viewer-core`, `viewer-gui`, `comp-image`)**: Thêm `probe_oriented_dimensions` & lưu kích thước màn hình cuối vào `ui_state.json` để mở cửa sổ vừa khít ngay Frame 0; hỗ trợ `ViewerCommand::ActivateWindow` truyền `XDG_ACTIVATION_TOKEN` / `DESKTOP_STARTUP_ID` qua `xdg_activation_v1` (kèm `winit`/`RequestUserAttention` fallback) để restore + focus cửa sổ khi `--reuse-window` / `focus`; tạm thời tắt chặn trùng ảnh ở chế độ `MultiWindow` (`PREVENT_DUPLICATE_IMAGE_WINDOWS = false`) để mở tự do nhiều cửa sổ cùng 1 ảnh; thêm `[profile.dev] opt-level = 1`, `.constrain(false).movable(false)` cho edge nav và trì hoãn upload tile khi đang resize.
  - **Auto-Hide Bars, Toolbar thông minh, Nút Refresh & Menu chuột phải (`top_bar.rs`, `status_bar.rs`, `comp-egui-kit`)**: Sửa dò va chạm toolbar trong Manhwa strip (chỉ auto-hide khi nội dung cuộn chạm vùng top, giữ thanh toolbar hiện khi ở đầu trang), dùng `hover_pos()` để thoát cửa sổ không kẹt hover; giữ duy nhất nút `Open` (icon `FolderOpen`) ở trái, đưa `Refresh (F5)` vào cụm giữa ngay trước `Zoom` và đưa `Filmstrip` ra sau cụm chế độ xem ngay trước `Color & Light`; giữ cứng `Back`/`Fullscreen`/`Next` và menu chuột phải có `Open With...`, `ClipboardService`, Trash/Delete.
  - **Unified Borderless Right Sidebar (Ghim, Splitter & Session-Only) (`comp-egui-kit::{sidebar,widgets}`)**: Gỡ viền/nền của `sidebar_container` (`clear_color = bg_canvas`), tự động dịch các panel sidebar lên sát đỉnh (`44 pt -> 8 pt`) khi top toolbar ẩn; bổ sung nút ghim (`Icon::Pin` trong `SidebarDockState`), thanh kéo `sidebar_splitter` chỉ xuất hiện giữa 2 panel kề nhau (phía dưới trượt lên che/cắt gọn phía trên), `truncated_label` & thu gọn chữ `...` trong `key_value_row`, đồng thời không lưu trạng thái mở panel/filmstrip qua các lần khởi động lại.
  - **Dual View (Manga RTL/LTR) & Vertical Strip View (Manhwa)**: Bổ sung `ViewerViewMode::{Single, Dual, Vertical}`, `ViewerCommand::{SetViewMode, SetReaderOptions, SyncActiveIndex}`, `SharedReaderHub` (dò kích thước header nền + decode trang theo vùng nhìn giới hạn LRU trên `VolumeIoGate`), tính hình học Spread/Strip trong `comp-egui-viewport::reader` và điều khiển đầy đủ qua toolbar/phím tắt (`S`/`D`/`M`), popover Reader Options và `viewer-cli`.

## Phase 7 — Photon Image Browser, Shared L2 Expansion, Sidebar Header Polish & Viewer Viewport Background (`0.1.4-dev`)

- **Mục tiêu**: Xây dựng ứng dụng **`photon-image-browser`** (độc lập build/install/config, chưa gồm Batch & Plugins) ưu tiên mở rộng bộ **L2 Shared Components (`comp-*`)**, chuẩn hóa bố cục Browser theo Menu Bar + Quick Actions và vùng Address/Controls/Grid dùng chung một nền `bg_canvas`, đồng thời bỏ icon phía trước tiêu đề mọi panel Sidebar và thêm tuỳ chọn màu nền Viewport trong Settings của Image Viewer.
- **Kết quả chính**:
  - **Mở rộng L2 Shared Components (`0%` duplicate logic, vượt qua 100% `check_deps.py`)**:
    - `comp-dir-scan`: Bổ sung `browser.rs` (entry formatting, natural sort, substring/regex filter, visible linear/grid range math, subfolder tree listing) và `fs_ops.rs` (copy/move/rename/new folder/duplicate/trash `gio`/FreeDesktop Trash 1.0/delete).
    - `comp-image::thumb_cache`: Bộ nhớ đệm ổ đĩa bền vững định dạng QOI (`PHT1` `.phth`, atomic writes, kiểm tra `(file_bytes, modified_ms, bucket_px)`, cắt trần dung lượng).
    - `comp-egui-viewport::thumb_pool`: Bộ `ThumbnailTexturePool` GPU LRU có ngân sách bytes và giới hạn `<= 4` uploads/frame dùng chung cho Browser/Filmstrip/Editor.
    - `comp-egui-kit`: Bổ sung **`menubar_row`**, **`setting_row`** (`ComboBox` giãn thẳng hàng mép phải), `breadcrumbs_bar`, `filter_search_bar` (giới hạn chiều cao 1 hàng không tràn stage), `thumbnail_card`, `list_row`, **`details_table_header` / `details_table_row`** (mũi tên sort vector), `sidebar_container_side` (`Left`/`Right` không viền, `SidebarDockState` serialize), bỏ icon & nút Pin trên header `sidebar_panel`, hỗ trợ **SVG Icons (Lucide 24×24 via `resvg`/`usvg`)**, **`AntiAliasingMode`**, sửa `popup_menu` ngắn không kẹt `ScrollArea` 2 dòng và cố định Modal `Order::Foreground` + co gọn vùng cuộn bên trong khi cửa sổ nhỏ để luôn giữ Titlebar & Footer.
  - **Ứng dụng `photon-image-browser` (`6` crates: `browser-{protocol,core,host,headless,cli,gui}` + Packaging)**:
    - Menu Bar + Quick Actions (`Copy | Paste | Rename | Trash | Refresh`, progressive `...`, chỉ giữ `Settings` bên phải), vùng Address Bar (`Open Folder`, `Parent`, Breadcrumbs/Path edit, `Filter Ctrl+F`, `Show Hidden`, `Sort`, `XS..XL`, `Grid | List | Details`) và khung nội dung `O(visible)` nằm gọn chung trong **một card panel `bg_surface` nổi** đồng bộ với các dock xung quanh.
    - Hai dock Left (`Quick Access`, `Explorer` kèm nút toggle **`Show System Tree (/)`** duyệt cây toàn hệ thống chỉ hiển thị thư mục & tự bung nhánh tới thư mục hiện tại) & Right (`Preview`, `Info & Inspector`).
    - Hỗ trợ tuỳ chọn **lưu & khôi phục trạng thái giao diện (`ui_state.json`)** cùng chính sách **`StartupFolderMode`** (`Reopen Last Folder` / `Open Custom Folder` kèm `Browse…` / `Default`).
    - Đầy đủ Headless (`photon-image-browser-headless`), CLI + MCP `2024-11-05` (`photon-image-browserctl`), journal replay (`0` divergences), `install-dev` (`photon-image-browser-dev` + `.Dev.desktop` & icon SVG), và mở ảnh trực tiếp sang `photon-image-viewer`.
  - **Nâng cấp UI/Graphics & Settings cho Viewer (`viewer-{protocol,gui}`)**:
    - Làm gọn hộp thoại Settings sang **Dropdown (`ComboBox`) + Scrubber**, bổ sung **`ViewportBackground`**, **Use SVG Icons**, **Anti-Aliasing**, **Hardware Acceleration (Glow GPU)** và thêm nút **`Back to Photon Browser` (`Icon::ArrowLeft`)** cuối cụm công cụ giữa.
