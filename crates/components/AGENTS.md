# L2 Shared Components Agent — `crates/components/` (`comp-*`)

> Áp dụng kế thừa toàn bộ luật chung tại [`../../AGENTS.md`](../../AGENTS.md). Tài liệu này quy định yêu cầu riêng cho các thư viện tái sử dụng tầng **L2**.

## Sứ mệnh & Yêu cầu Từng Module

1. **Nguyên tắc chung L2**:
   - **Ưu tiên tái sử dụng & mở rộng các crate L2 hiện có, không tự ý tạo crate mới**: Trước khi viết control/logic mới, luôn kiểm tra xem `comp-egui-kit`, `comp-egui-viewport`, `comp-image`, `comp-dir-scan` hoặc `comp-open` đã đáp ứng hay có thể mở rộng thêm module/hàm dùng chung hay chưa. Hạn chế tối đa phình to danh sách workspace crates.
   - Mọi crate trong `crates/components/` là thư viện chọn lọc **dùng chung cho nhiều ứng dụng** (`Viewer`, `Browser`, `Editor`). Tuyệt đối không chứa `ViewerCommand`, `ViewerState` hay phụ thuộc `fw-*` / `crates/apps/*`.
   - Mọi tính năng chỉ dùng riêng cho 1 app (như Filmstrip của Viewer hay Toolbar riêng) phải để App-local tại `crates/apps/<app>/`.

2. **UI Kit & Viewport (`comp-egui-kit`, `comp-egui-viewport`)**:
   - **Không bọc lại `egui`**: Widget nhận `&egui::Context` / `&mut egui::Ui` (hoặc closure nội dung) và trả về `egui::Response` / `InnerResponse<R>` gốc.
   - **Tuân thủ UI Design Rules (`[op1 | op2 | op3]`, Dropdown Màu, Settings Canh Phải & Dual-List)**: Dùng `segmented_control` liền khối có viền + separator dọc cho `2–3` tuỳ chọn ngang cấp; ưu tiên `ComboBox` cho tập `>= 4` mục hoặc có `Custom...`; **ô chọn màu** dùng 1 Dropdown duy nhất (mở `color_picker_dialog` khi chọn `Custom…` rồi hiển thị **`Custom #RRGGBB`** inline, **không vẽ ô màu rời bên ngoài**); mọi Settings item 1 dòng canh ô value/toggle switch thẳng một mép phải chung (`setting_row`, `setting_toggle_row` + `toggle_switch`, `setting_dimensions_row`); Quick Actions dùng `dual_list_organizer` 2 dãy + nút đẩy qua/lại/lên/xuống; modal backdrop luôn nằm `Order::Middle` dưới Dialog (`Order::Foreground`), resize dialog chỉ qua góc dưới bên phải.
   - **Theme & Token đồng nhất**: Mọi nút, toolbar, panel, popover/modal lấy màu từ `PaletteTokens` và kích thước từ `DesignTokens` (không hardcode màu lệch tone hay làm biến dạng độ tương phản Dark/Light).
   - **Anti-Double-Scaling**: Bảo toàn 4 bất biến DPI cho GNOME Wayland/X11, KDE Plasma và Windows. Không cộng dồn `Style.text_styles` giữa các frame.
   - **Zero Font-Cache Startup**: Giữ mặc định `FontSourcePolicy::BuiltinNotoOnly` (nhúng duy nhất `NotoSans-Regular.ttf`, `0 ms` quét font hệ thống); giữ `CustomFontFiles` và optional feature `system-fonts` sẵn sàng.

3. **Data & Media Components (`comp-image`, `comp-dir-scan`, `comp-open`)**:
   - **`comp-image`**: Luôn kiểm tra `DecodeLimits` (`max_file_bytes`, `max_dimension`, `max_pixels`) trước khi cấp phát đệm pixel; xử lý chuẩn EXIF Orientation (`1..=8`); cô lập codec nặng như `HEIC/HEIF/HIF` qua lazy `dlopen("libheif.so.1")` (`0.00 ms` chi phí khi không mở `.heic`).
   - **`comp-dir-scan`**: Duy trì quét `name-first` theo lô có `AtomicBool` huỷ hợp tác, **0 lời gọi `stat()` háo hức**, bảo toàn nguyên `PathBuf` (kể cả non-UTF8 Unix bytes).
   - **`comp-open`**: Một nguồn sự thật duy nhất cho danh sách định dạng/MIME/bộ lọc dialog, magic-byte sniffer (kể cả ISO-BMFF `ftyp`), giải mã `file://` URI và mở rộng thư mục — giữ `0` GUI và `0` image decoder để `viewer-cli` dùng trực tiếp mà vẫn nhẹ.

## Tiêu chuẩn Kiểm chứng trước khi Hoàn tất

- Kiểm tra `python3 scripts/check_deps.py`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p comp-image -p comp-dir-scan -p comp-open -p comp-egui-viewport -p comp-egui-kit`.
- Nếu sửa `comp-image` / `comp-egui-kit`: kiểm chứng thực tế trên ảnh thật (gồm `.heic`, `.webp`, `.svg`, EXIF xoay) và kiểm tra ảnh screenshot cả Dark & Light theme.
