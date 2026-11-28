# L2 Shared Components Reference (`crates/components/comp-*`)

> Tài liệu chuẩn hóa bộ thư viện dùng chung tầng **L2** của **Photon Framework** (`Image Viewer`, `Image Browser`, `Image Editor`).
> Nguyên tắc cốt lõi: **tất cả widget GUI chạy trực tiếp trên `&egui::Context` / `&mut egui::Ui` (không bọc hay thay thế `egui`)**, không phụ thuộc `fw-*` hay domain app (`L3`), và luôn được ưu tiên dùng/mở rộng thay vì tạo crate mới.

---

## 1. `comp-egui-kit` — UI Kit Dùng Chung (GNOME / KDE / Windows)

| Module | Thành phần chính | Trách nhiệm & Thiết kế |
|---|---|---|
| **`theme`** | `ThemeMode`, `ThemeController`, `PaletteTokens`, `DesignTokens`, `AntiAliasingMode`, `apply_anti_aliasing`, `active_palette` | Đồng bộ Studio Dark/Light/System, bảng token màu & kích thước (`CONTROL_HEIGHT`, `TOOLBAR_HEIGHT`, `STATUSBAR_HEIGHT`, `RADIUS_*`), cấu hình khử răng cưa (`Off`/`Smooth`/`HighQuality`), chống tích lũy `text_styles`. |
| **`dpi`** | `DesktopEnvironment`, `WindowBackend`, `DpiController`, `resolve_scale_state` | Chuẩn hóa scaling trên GNOME Wayland/X11, KDE Plasma và Windows; tuyệt đối chống double-scaling (`effective_zoom == user_ui_scale`, `os_text_scale == 1.0` trên X11/Win32). |
| **`fonts`** | `FontManager`, `FontSourcePolicy`, `FontChoice`, `install_builtin_noto` | Mặc định `BuiltinNotoOnly` (`0 ms` quét OS font cache), chừa sẵn `CustomFontFiles` cho cấu hình người dùng. |
| **`icons`** | `Icon`, `paint_icon`, `set_use_svg_icons`, `use_svg_icons` | Hỗ trợ đồng thời **Vector Painter** thuần `egui` và **SVG Icons (Lucide 24×24 via `resvg`/`usvg`)** sắc nét mọi DPI: điều hướng (`ArrowLeft`...), zoom, xoay, lật, làm mới, chế độ đọc, bảng màu, browser & file (`Pin`, `ViewGrid/List/Table`, `Search`, `Eye`, `Star`, `Folder`, `Rename`, `Paste`, `Viewer`, `Copy`, `Trash`...). |
| **`widgets`** | `button`, **`sized_button`**, `icon_button`, **`toolbar_icon_button`**, `toolbar_separator_sized`, `edge_nav_button`, **`breadcrumbs_bar`**, **`filter_search_bar`**, **`setting_row`**, **`thumbnail_card`**, **`list_row`**, **`details_table_header`**, **`details_table_row`**, **`labeled_scrubber` (`ScrubberSpec`)**, `status_banner`, **`key_value_row`**, **`truncated_label`**, `section_heading` | - `toolbar_icon_button(ui, icon, active, enabled, tip, size_pt)`: nút icon vuông cố định.<br>- **`setting_row`**: hàng 2 cột căn thẳng mép phải `ComboBox` đồng bộ 100% với `labeled_scrubber`.<br>- `breadcrumbs_bar`, `filter_search_bar` (cố định chiều cao 1 hàng không tràn stage), `thumbnail_card`, `list_row`, `details_table_header` (mũi tên sort vector `Icon::ArrowUp`/`Down`) & `details_table_row`. |
| **`sidebar`** | **`sidebar_container`**, **`sidebar_container_side`**, **`sidebar_panel`**, **`sidebar_splitter`**, **`SidebarDockState`** *(Serde)* | Dock sidebar trái & phải (`SidebarSide::{Left, Right}`) dùng chung cho mọi app: nền trong suốt không viền ngoài (`TRANSPARENT`), **tiêu đề panel gọn không icon & không nút Pin**, hỗ trợ nút micro chữ ngắn ở titlebar (`options_text`, e.g. `/` trên Explorer), kéo-thả & `↑`/`↓` sắp xếp vị trí, nút **tắt (`✕`)**, nút **Options (`•••` / text) tự ẩn nếu `has_options == false`**, và thanh kéo **`sidebar_splitter`**. |
| **`dialogs::custom`** | **`menubar_row`**, **`modal_dialog`**, **`settings_dialog`**, **`confirm_dialog`**, **`popover_window`**, **`compute_dialog_transition_rect`**, **`popup_menu`**, **`popup_menu_with_rects`**, **`PopupMenuOutcome`**, **`compute_context_menu_pos`** | - `menubar_row` & `popup_menu_with_rects`: thanh Menu ngang chuẩn desktop (`File`, `Edit`, `View`, `Window`, `Help`) hỗ trợ hover-to-switch và neo `popup_menu` trả về cả toạ độ từng mục (`item_rects`) cho E2E/accessibility (tự bỏ `ScrollArea` khi menu ngắn để không kẹt 2 dòng).<br>- Modal `Order::Foreground` (luôn nằm trên topbar), thu gọn vùng cuộn nội bộ để giữ nguyên Titlebar & nút Footer ngay cả khi cửa sổ thu rất nhỏ. |
| **`dialogs::system`** | `PendingDialog`, **`ClipboardService`**, **`open_with_system_app_picker`**, `copy_file_to_dir`, `move_file_to_dir`, `move_to_trash`, `delete_file_permanently` | - `PendingDialog`: `rfd` bất đồng bộ kèm modal scrim chặn nền.<br>- `ClipboardService`: copy đường dẫn & nội dung ảnh RGBA qua `arboard` (`wayland-data-control`, X11, Win32).<br>- `open_with_system_app_picker`: gọi XDG Desktop Portal `OpenFile(ask: true)` qua lazy `dlopen("libdbus-1.so.3")` / `xdg-open`.<br>- `move_to_trash`: `gio trash` hoặc FreeDesktop Trash Spec `1.0` (`info` + `files`). |
| **`drop_target`** | `poll_file_drop`, `paint_drop_overlay` | Kéo-thả tệp/thư mục OS-level dùng chung. |

---

## 2. `comp-egui-viewport` — Phép tính Viewport, Reader & LOD

| Module | Thành phần chính | Trách nhiệm & Thiết kế |
|---|---|---|
| **Root** | `compute_viewport_transform_dpi`, **`compute_safe_fit_rect`**, **`compute_top_bottom_bar_overlap`**, `compute_edge_nav_overlap`, `compute_startup_window_fit`, `paint_transformed_texture_rect`, `rotation_deg_to_quarters`, `GenerationTextureCache`, `SemanticCollector`, `request_viewport_screenshot` | Fit vùng an toàn trừ bù top toolbar + bottom statusbar khi mở ảnh (`0`-clipping); báo va chạm biên trên/dưới để auto-hide overlay; vẽ `Mesh` xoay 90°/180°/270° & lật H/V ngay trên GPU không copy pixel. |
| **`tiled`** | `TiledViewportPool`, `TiledPaintCtx` (gồm `defer_tile_uploads`, `rotation_quarters`, `flip_h`, `flip_v`) | Tái sử dụng tile VRAM `512×512` qua `glTexSubImage2D`, xoay/lật từng tile đồng nhất và trì hoãn upload khi đang kéo resize cửa sổ. |
| **`thumb_pool`** | `ThumbnailTexturePool` | GPU LRU bounded texture pool dùng chung (giới hạn byte & `MAX_THUMB_UPLOADS_PER_FRAME = 4`) cho Browser Grid & Editor Asset Strip. |
| **`reader`** | `ManhwaFitKind`, **`compute_dual_spreads`**, **`dual_spread_slots`**, **`step_dual_spread_index`**, **`compute_dual_page_rects`**, **`compute_manhwa_strip_layout`**, **`manhwa_index_at_y`** | Thuật toán chuẩn Manga dual spread (tách trang bìa, giữ ảnh ngang đơn trang, ghép đôi LTR/RTL) và cột dọc Manhwa liên tục theo aspect ratio. |

---

## 3. `comp-image`, `comp-dir-scan`, `comp-open` — Media, Lưu trữ & Định dạng

- **`comp-image`** *(0% GUI, 0% L1/L3)*: Decode đa định dạng + lazy `dlopen("libheif.so.1")` cho HEIC/HEIF/HIF, **`probe_oriented_dimensions`**, **`transform_rgba8`**, **`ColorAdjustParams` / `ColorAdjustLut`**, mip pyramid + padded tile, thumbnail 4 bậc DPI và **`thumb_cache::ThumbnailDiskCache`** (atomic QOI `.phth` disk cache có kiểm chứng kích thước/mtime & cắt trần dung lượng).
- **`comp-dir-scan`** *(0% GUI, 0% decoder)*: Quét thư mục `name-first` theo lô, **0 eager `stat()`**, phân loại `SSD/HDD/FUSE/Network`, cùng **`browser`** (định dạng kích thước/ngày, sort field/order, lọc substring/regex & visible range) và **`fs_ops`** (copy, move, rename, mkdir, duplicate, trash `gio`/FreeDesktop 1.0, delete).
- **`comp-open`** *(0% GUI, 0% decoder)*: Bảng 21 định dạng / 44 XDG MIME, magic-byte sniffer, giải mã `file://` URI, mở rộng thư mục.
