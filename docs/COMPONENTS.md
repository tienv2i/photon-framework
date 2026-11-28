# L2 Shared Components Reference (`crates/components/comp-*`)

> Tài liệu chuẩn hóa bộ thư viện dùng chung tầng **L2** của **Photon Framework** (`Image Viewer`, `Image Browser`, `Image Editor`).
> Nguyên tắc cốt lõi: **tất cả widget GUI chạy trực tiếp trên `&egui::Context` / `&mut egui::Ui` (không bọc hay thay thế `egui`)**, không phụ thuộc `fw-*` hay domain app (`L3`), và luôn được ưu tiên dùng/mở rộng thay vì tạo crate mới.

---

## 1. `comp-egui-kit` — UI Kit Dùng Chung (GNOME / KDE / Windows)

| Module | Thành phần chính | Trách nhiệm & Thiết kế |
|---|---|---|
| **`theme`** | `ThemeMode`, `ThemeController`, `PaletteTokens`, `DesignTokens`, `active_palette` | Đồng bộ Studio Dark/Light/System, bảng token màu & kích thước (`CONTROL_HEIGHT`, `TOOLBAR_HEIGHT`, `STATUSBAR_HEIGHT`, `RADIUS_*`), chống tích lũy `text_styles`. |
| **`dpi`** | `DesktopEnvironment`, `WindowBackend`, `DpiController`, `resolve_scale_state` | Chuẩn hóa scaling trên GNOME Wayland/X11, KDE Plasma và Windows; tuyệt đối chống double-scaling (`effective_zoom == user_ui_scale`, `os_text_scale == 1.0` trên X11/Win32). |
| **`fonts`** | `FontManager`, `FontSourcePolicy`, `FontChoice`, `install_builtin_noto` | Mặc định `BuiltinNotoOnly` (`0 ms` quét OS font cache), chừa sẵn `CustomFontFiles` cho cấu hình người dùng. |
| **`icons`** | `Icon`, `paint_icon` | Bộ vector icon thuần `egui::Painter` sắc nét mọi DPI: điều hướng, zoom (`ZoomIn`/`Out`/`ActualSize`/`FitView`), xoay (`RotateLeft`/`Right`/`ResetRotate`), lật (`FlipHorizontal`/`FlipVertical`), làm mới (`Refresh`), chế độ đọc (`ViewSingle`/`ViewDual`/`ViewManhwa`), bảng màu (`ColorTune`), menu & tệp (`MoreHorizontal`, `Copy`, `CopyPath`, `ExternalOpen`, `CopyTo`, `MoveTo`, `Trash`, `DeleteForever`), `ChevronUp`/`Down`. |
| **`widgets`** | `button`, `icon_button`, **`toolbar_icon_button`**, `toolbar_separator_sized`, `edge_nav_button`, **`labeled_scrubber` (`ScrubberSpec`)**, `status_banner`, **`key_value_row`**, **`truncated_label`**, `section_heading` | - `toolbar_icon_button`: nút icon vuông cố định (`24 pt` cho toolbar mật độ cao có overflow từng nút).<br>- `labeled_scrubber`: thanh kéo precision chung giữa Viewer/Browser/Editor dạng `<thuộc tính> < [num] >` + thanh track `[---o---]` (double-click reset mặc định, `<` / `>` tinh chỉnh từng bước).<br>- `key_value_row` & `truncated_label`: ép giới hạn bề rộng từng cột với elide `...` + tooltip toàn văn khi hover, chặn chồng chữ trên cùng một hàng khi tên file dài.<br>- `edge_nav_button`: vùng `Area` `.constrain(false).movable(false)` giữ resize mượt, nổi viền khi ảnh chạm biên. |
| **`sidebar`** | **`sidebar_container`**, **`sidebar_panel`** (`SidebarPanelSpec`, `SidebarPanelOutcome`), **`sidebar_splitter`**, **`SidebarDockState`** | Dock sidebar phải dùng chung cho mọi app: nền trong suốt không viền ngoài (`TRANSPARENT`, `show_separator_line(false)`), chứa danh sách panel thu/mở tự dịch chiếm chỗ khi thanh trên/dưới auto-hide, **nút ghim (`Pin`)** giữ panel đầu ngăn xếp, **title bar kéo-thả sắp xếp vị trí** + nút **di chuyển lên/xuống (`↑` / `↓`)**, nút **tắt (`✕`)**, nút **Options (`⚙`) tự ẩn hoàn toàn nếu `has_options == false`**, và thanh kéo **`sidebar_splitter`** chỉ hiện giữa hai panel kề nhau (phía dưới trượt lên che/cắt gọn phía trên thay vì resize tự do). |
| **`dialogs::custom`** | **`modal_dialog`**, **`settings_dialog`**, **`confirm_dialog`**, **`popover_window`**, **`compute_dialog_transition_rect`**, **`popup_menu`**, **`compute_context_menu_pos`** | - Thư viện dialog in-app hỗ trợ **kéo thả di chuyển** (`movable`), **thay đổi kích thước** (`resizable`), **tự động thu gọn kích thước vừa nội dung**.<br>- **Quy tắc neo khi chuyển tab (`compute_dialog_transition_rect`)**: tab mới **giữ cố định cạnh trên (`top`) thu lên trên khi dư height**, **bung cân đối hai chiều quanh tâm dọc khi thiếu height**, và **bung/thu cân đối quanh tâm ngang đối với width**.<br>- **`popup_menu`**: tự lật tọa độ khi gần biên (`compute_context_menu_pos`), scroll fallback và cộng đệm phải bằng `bar_width + 14 pt` để scrollbar không đè phím tắt. |
| **`dialogs::system`** | `PendingDialog`, **`ClipboardService`**, **`open_with_system_app_picker`**, `copy_file_to_dir`, `move_file_to_dir`, `move_to_trash`, `delete_file_permanently` | - `PendingDialog`: `rfd` bất đồng bộ kèm modal scrim chặn nền.<br>- `ClipboardService`: copy đường dẫn & nội dung ảnh RGBA qua `arboard` (`wayland-data-control`, X11, Win32).<br>- `open_with_system_app_picker`: gọi XDG Desktop Portal `OpenFile(ask: true)` qua lazy `dlopen("libdbus-1.so.3")` / `xdg-open`.<br>- `move_to_trash`: `gio trash` hoặc FreeDesktop Trash Spec `1.0` (`info` + `files`). |
| **`drop_target`** | `poll_file_drop`, `paint_drop_overlay` | Kéo-thả tệp/thư mục OS-level dùng chung. |

---

## 2. `comp-egui-viewport` — Phép tính Viewport, Reader & LOD

| Module | Thành phần chính | Trách nhiệm & Thiết kế |
|---|---|---|
| **Root** | `compute_viewport_transform_dpi`, **`compute_safe_fit_rect`**, **`compute_top_bottom_bar_overlap`**, `compute_edge_nav_overlap`, `compute_startup_window_fit`, `paint_transformed_texture_rect`, `rotation_deg_to_quarters`, `GenerationTextureCache`, `SemanticCollector`, `request_viewport_screenshot` | Fit vùng an toàn trừ bù top toolbar + bottom statusbar khi mở ảnh (`0`-clipping); báo va chạm biên trên/dưới để auto-hide overlay; vẽ `Mesh` xoay 90°/180°/270° & lật H/V ngay trên GPU không copy pixel. |
| **`tiled`** | `TiledViewportPool`, `TiledPaintCtx` (gồm `defer_tile_uploads`, `rotation_quarters`, `flip_h`, `flip_v`) | Tái sử dụng tile VRAM `512×512` qua `glTexSubImage2D`, xoay/lật từng tile đồng nhất và trì hoãn upload khi đang kéo resize cửa sổ. |
| **`reader`** | `ManhwaFitKind`, **`compute_dual_spreads`**, **`dual_spread_slots`**, **`step_dual_spread_index`**, **`compute_dual_page_rects`**, **`compute_manhwa_strip_layout`**, **`manhwa_index_at_y`** | Thuật toán chuẩn Manga dual spread (tách trang bìa, giữ ảnh ngang đơn trang, ghép đôi LTR/RTL) và cột dọc Manhwa liên tục theo aspect ratio. |

---

## 3. `comp-image`, `comp-dir-scan`, `comp-open` — Media, Lưu trữ & Định dạng

- **`comp-image`** *(0% GUI, 0% L1/L3)*: Decode đa định dạng + lazy `dlopen("libheif.so.1")` cho HEIC/HEIF/HIF, **`probe_oriented_dimensions`** (đọc kích thước đã xoay EXIF chỉ từ header file trong `< 0.2 ms` phục vụ `AutoFit` trước khi mở cửa sổ và layout Manga/Manhwa), **`transform_rgba8`**, **`ColorAdjustParams` / `ColorAdjustLut`** (LUT 256 phần tử cho Brightness / Exposure / Contrast / Highlights / Shadows / Saturation / Temperature / Tint không lưu disk), mip pyramid + padded tile & thumbnail 4 bậc DPI.
- **`comp-dir-scan`** *(0% GUI, 0% decoder)*: Quét thư mục `name-first` theo lô, **0 eager `stat()`**, phân loại `SSD/HDD/FUSE/Network`.
- **`comp-open`** *(0% GUI, 0% decoder)*: Bảng 21 định dạng / 44 XDG MIME, magic-byte sniffer, giải mã `file://` URI, mở rộng thư mục.
