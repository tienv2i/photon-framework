# AI Agent Instructions — Photon Framework Workspace (`0.x-<dev|alpha|beta>`)

> **Lưu ý giai đoạn**: Dự án đang ở **giai đoạn phát triển hạ tầng Framework, Shared Components & Kiểm chứng trên Image Viewer (`0.x-dev`)**. Hai ứng dụng **`image-browser`** và **`image-editor`** thuộc lộ trình tiếp theo (chưa tạo crate rỗng, nhưng hệ thống `justfile` + `scripts/app.py`, thư viện `comp-open` và cơ chế `config.json` độc lập từng app đã sẵn sàng mở rộng).

Đọc kỹ `docs/ARCHITECTURE.md`, `docs/CLI.md`, `docs/STATE.md`, `docs/WALKTHROUGH.md` và `docs/TEST-REPORT.md` trước khi chỉnh sửa mã nguồn.

## 0. Phân cấp Agent Chuyên trách theo Tầng & Ứng dụng

Khi làm việc trong từng phạm vi (hoặc điều phối nhiều subagent/team), áp dụng thêm quy tắc & KPI chuyên biệt tương ứng (đọc `SKILL.md` / `AGENTS.md` con trước khi sửa code trong phân hệ đó):

| Phân hệ / Ứng dụng | Quy tắc Thư mục (`AGENTS.md`) | Skill Chuyên trách (`.agents/skills/`) | KPI & Trọng tâm Bắt buộc |
|---|---|---|---|
| **L1 Deep Framework** (`crates/framework/fw-*`) | [`crates/framework/AGENTS.md`](crates/framework/AGENTS.md) | `l1-framework-engineer` | Bền vững API, tính tất định replay, `0%` GUI / decoder / L2 / L3 |
| **L2 Shared Components** (`crates/components/comp-*`) | [`crates/components/AGENTS.md`](crates/components/AGENTS.md) | `l2-components-engineer` | UI Kit trực tiếp `egui`, an toàn decoder/lazy `dlopen`, `0` eager `stat` |
| **Image Viewer** (`crates/apps/image-viewer/*`) | [`crates/apps/image-viewer/AGENTS.md`](crates/apps/image-viewer/AGENTS.md) | `image-viewer-engineer` | **Tốc độ khởi động, Peak RSS thấp, mở file zero-wait & xử lý/hiển thị ảnh mượt** |
| **Image Browser** *(Roadmap)* | — *(tạo khi scaffold app)* | `image-browser-engineer` | Quét thư viện lớn `O(visible)`, disk cache thumbnail, handoff Viewer/Editor |
| **Image Editor** *(Roadmap)* | — *(tạo khi scaffold app)* | `image-editor-engineer` | Non-destructive edit stack, tile GPU/RAM cap, quản lý màu & export an toàn |

## 1. Ranh giới Kiến trúc Ba Tầng & Tổ chức Component (Non-negotiable)

1. **L1 — Deep Framework (`crates/framework/fw-*`)**:
   - Tuyệt đối KHÔNG phụ thuộc `crates/components/*`, `crates/apps/*`, bất kỳ toolkit GUI/windowing/renderer/dialog/font nào (`egui`, `eframe`, `winit`, `glow`, `wgpu`, `iced`, `rfd`, `fontique`) hay image decoder (`image`, `jxl-oxide`, `resvg`, `usvg`, `psd`), kể cả trong `dev-dependencies` và `build-dependencies`.
   - Không hardcode danh tính ứng dụng; mọi định danh đi qua `AppBranding` và bộ ba `(app_id, profile, instance_id)`.
   - Không thay đổi sâu tầng L1 nếu không có nhu cầu thực tế đã kiểm chứng.
2. **L2 — Shared Components (`crates/components/comp-*`)**:
   - **Ưu tiên tối đa sử dụng và mở rộng shared components sẵn có thay vì tạo crate mới**: Khi cần tính năng giao diện, dialog/popover, context menu, thanh kéo thông số, sidebar panel, clipboard, thao tác tệp hệ thống, hình học viewport / Dual / Manhwa hay decode ảnh, bắt buộc tái sử dụng hoặc bổ sung trực tiếp vào đúng crate `comp-*` hiện có (`comp-egui-kit`, `comp-egui-viewport`, `comp-image`, `comp-dir-scan`, `comp-open`) — **tuyệt đối không tự ý tạo crate mới** hay nhân bản component tương đương trong app `L3`. Chỉ đề xuất tách crate L2 mới khi ranh giới phụ thuộc bắt buộc phải cô lập hoàn toàn.
   - Không xây dựng GUI framework mới bao bọc hoặc thay thế `egui`; các component GUI làm việc trực tiếp trên `&egui::Context` / `&mut egui::Ui` và trả về `egui::Response` gốc.
   - `comp-image`: thuần Rust + lazy `dlopen` theo nhu cầu (không GUI, không L1/L3) — decode đa định dạng (`PNG/APNG`, `JPEG`, `WebP`, `GIF`, `BMP`, `AVIF`, `TIFF`, `QOI`, `TGA`, `ICO/CUR/ICNS`, `PNM`, `HDR`, `EXR`, `Farbfeld`, `DDS`, `JXL`, `SVG/SVGZ`, `PSD`, Camera `RAW`, cùng `HEIC/HEIF/HIF` qua lazy `dlopen("libheif.so.1")` với `0.00 ms` chi phí lúc khởi động), xử lý xoay EXIF (`1..=8`) và tạo thumbnail theo bậc DPI (`128 / 192 / 256 / 384 px`).
   - `comp-dir-scan`: thuần Rust (không GUI, không image decoder, không L1/L3) — quét thư mục `name-first` theo lô có huỷ hợp tác (`0` eager `stat()` trên tệp ứng viên), bảo toàn `PathBuf` không mất mát và phân loại ổ đĩa vật lý (`tmpfs`, `SSD`, `HDD ROTA=1`, `FUSE/NTFS`, `Network`).
   - `comp-open`: thuần Rust (không GUI, không image decoder, không L1/L3) — bảng định dạng & XDG MIME dùng chung cho Viewer/Browser/Editor, magic-byte sniffer (kể cả ISO-BMFF `ftyp` `heic`/`heif`/`avif`), giải mã `file://` URI, mở rộng thư mục và preset bộ lọc hộp thoại.
   - `comp-egui-viewport`: phép tính viewport ảnh, `GenerationTextureCache`, `ViewportCommand::Screenshot`, `SemanticCollector`.
   - `comp-egui-kit`: chuẩn hóa đa nền tảng cho **GNOME (Wayland/X11), KDE Plasma và Windows** gồm `dpi` (chống double scaling), `fonts` (mặc định nhúng 1 font duy nhất `NotoSans-Regular.ttf` `0` quét font cache hệ thống + chừa `FontSourcePolicy` cho custom/OS fonts sau này), `theme` (Studio Dark/Light/System + Design Tokens), `icons` (vector painter), `dialogs` (`rfd` bất đồng bộ), `drop_target` (kéo-thả tệp/thư mục) và `widgets` dùng chung.
   - **Quy tắc chống Double Scaling bắt buộc**: `egui-winit` đã tính `pixels_per_point = ctx.zoom_factor() * window.scale_factor()`. Tuyệt đối KHÔNG nhân `native_pixels_per_point`, `GDK_SCALE` hay `Xft.dpi / 96` vào `zoom_factor`. Trên X11 và Windows, `os_text_scale` luôn cố định `= 1.0`; chỉ đọc `text-scaling-factor` trên GNOME Wayland khi chưa được gộp vào `native_pixels_per_point`. Không nhân tích lũy `Style.text_styles` qua từng frame.
3. **L3 — Applications, Per-App Config & App-Local Components (`crates/apps/*`)**:
   - **Độc lập từng ứng dụng**: Mỗi ứng dụng biên dịch riêng qua `justfile` / `scripts/app.py` (`build`, `install`, `install-dev`), sở hữu schema cấu hình bền vững `config.json` riêng (`~/.config/<app-slug>[-dev]/config.json`) tách biệt với trạng thái phiên cửa sổ `ui_state.json`.
   - Các component mang ngữ nghĩa riêng của từng ứng dụng phải đặt **App-local** bên trong ứng dụng đó (ví dụ `crates/apps/image-viewer/gui/src/components/*`, `thumbnail_coordinator.rs`, `thumbnail_textures.rs`). Chỉ nâng lên tầng `crates/components/*` (L2) khi thực sự có nhu cầu tái sử dụng giữa nhiều ứng dụng.
   - Bảo toàn 100% khả năng headless & CLI nhẹ:
     - `viewer-headless` không kéo bất kỳ dependency GUI / `rfd` / `fontique` nào (`cargo tree -p viewer-headless -e normal,build`).
     - `viewer-cli` không kéo GUI, image decoder hay `fw-runtime` (`cargo tree -p viewer-cli -e normal,build`).
4. **Không tự khởi tạo ngầm**: Không crate thư viện nào tự sinh thread, runtime, socket, logger, font scanner hay renderer chỉ vì được import/link. Host executable sở hữu vòng đời khởi tạo và dọn dẹp.

## 2. Quy trình Kiểm chứng trước khi hoàn tất thay đổi

Luôn chạy đủ và kiểm tra kết quả thực tế (`just check`):
1. `python3 scripts/check_deps.py`
2. `cargo fmt --all -- --check`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo test --workspace && cargo test -p fw-ipc --features server`
5. Khi thay đổi GUI / runtime / pipeline: build bản dev (`just build viewer --with-headless` / `just install-dev viewer`), chạy `python3 scripts/verify_e2e_and_bench.py` (và `python3 scripts/bench_phase3_storage.py` khi chạm tới scanner/I/O/filmstrip), kiểm tra trực quan tệp screenshot thật và đối chiếu hiệu năng Trước/Sau. Chỉ build và kiểm tra `--release` (`just build-release viewer --with-headless`, thêm `--release` vào các script kiểm chứng) khi được người dùng yêu cầu.

## 3. Quy tắc Tăng Phiên bản, Tài liệu, Lưu trữ Walkthrough & Git sau mỗi Phase (Bắt buộc)

1. **Tự động tăng phiên bản sau mỗi Phase (`just bump-phase` / `python3 scripts/bump_version.py`)**:
   - Mỗi lần hoàn tất 1 phase, bắt buộc chạy `python3 scripts/bump_version.py` để tăng `[workspace.package].version` trong `Cargo.toml` thêm 1 bậc theo quy tắc cố định:
     - Định dạng `0.<minor>.<patch>-<stage>` với `<stage>` đi theo thứ tự `dev` -> `alpha` -> `beta`, `<minor>` thuộc `1..=9`, `<patch>` thuộc `0..=9`.
     - Tăng tuần tự phần cuối: `0.1.0-dev` -> `0.1.1-dev` -> `0.1.2-dev` ... -> `0.1.9-dev`.
     - Khi chạm `.9` thì cuốn lên số giữa: `0.1.9-dev` -> `0.2.0-dev` ... -> `0.9.9-dev`.
     - **Tuyệt đối KHÔNG tự động tăng major lên `1.0`**: khi vượt quá `0.9.9-dev` thì chuyển sang giai đoạn kế tiếp từ `0.1.0`:
       - `0.9.9-dev` -> `0.1.0-alpha`
       - `0.9.9-alpha` -> `0.1.0-beta`
       - Chạm `0.9.9-beta` phải dừng lại và xin quyết định phát hành chính thức của người dùng, không tự nhảy lên `1.0.0`.
   - Sau khi bump `Cargo.toml`, cập nhật đồng bộ `Cargo.lock` và số phiên bản trong `docs/STATE.md` / `docs/WALKTHROUGH.md`.
2. **Cập nhật đầy đủ vào thư mục dự án**: Sau mỗi phase hoặc thay đổi kiến trúc, bắt buộc cập nhật trực tiếp `README.md` và bộ tài liệu trong `docs/` (`ARCHITECTURE.md`, `STATE.md`, `TEST-REPORT.md`, `WALKTHROUGH.md`, `CLI.md` nếu đổi CLI/MCP) ngay trong workspace dự án.
3. **Cơ chế Archive khi `docs/WALKTHROUGH.md` quá dài**:
   - Mọi tiến độ hoàn thành từng phase được ghi vào `docs/WALKTHROUGH.md` theo tiêu đề `## Phase <N> — ...`.
   - Luôn chạy `python3 scripts/archive_walkthrough.py` sau khi cập nhật `docs/WALKTHROUGH.md`. Khi tệp vượt ngưỡng (`220` dòng và có trên `2` mục `## Phase`), script tự động chuyển các phase cũ sang `docs/archive/walkthrough-archive.md`.
4. **Commit & Push sau mỗi Phase**: Sau khi toàn bộ bài kiểm thử, bump version và tài liệu của một phase hoàn tất, thực hiện `git commit` với thông điệp rõ ràng (ghi kèm số phiên bản mới) và `git push origin main` (khi môi trường có quyền truy cập remote).

## 4. Luật Thiết kế Giao diện Dùng Chung (UI Design Rules — Bắt buộc)

Mọi giao diện mới hoặc chỉnh sửa trên tầng **L2 (`comp-egui-kit`)** và **L3 (`image-viewer`, `image-browser`, `image-editor`)** phải tuân thủ:
1. **Segmented Control `[op1 | op2 | op3]` (`comp_egui_kit::segmented_control`)**:
   - Chỉ dùng cho nhóm `2–3` tuỳ chọn rời rạc, ngắn gọn và ngang cấp (ví dụ `Dark | Light | System`, `Grid | List | Details`, `Asc | Desc`).
   - Bắt buộc render thành **một khối liền lạc duy nhất** có **viền bao quanh** (`border_strong`) và **separator dọc** giữa các đoạn (không tách thành nhiều nút rời rạc).
2. **Ưu tiên Dropdown (`ComboBox`) cho tập tuỳ chọn lớn hoặc có Custom Option**:
   - Tuyệt đối KHÔNG dùng segmented control khi có nhiều lựa chọn (`>= 4` mục) hoặc chứa tuỳ chọn tuỳ chỉnh (`Custom...`); luôn ưu tiên **Dropdown (`ComboBox`)** trong `setting_row` (ví dụ `Display Font`, `Viewport Background`, `I/O Profile`, `Thumbnail Size`, `Sort Field`, `Startup Folder`).
3. **Bố cục Settings dạng Grid 2 cột & Canh phải đồng đều**:
   - Mọi Settings item 1 dòng (`setting_row`, `setting_toggle_row`, `setting_dimensions_row`, `preset_color_dropdown`, giá trị `<num>` trên `labeled_scrubber`) phải đặt phần nhãn bên trái và **phần ô value / toggle switch / control canh về bên phải, dóng đều thẳng hàng một mép phải chung**; loại bỏ hiệu ứng mở rộng/thu nhỏ (animate resize) dialog khi chuyển tab.
4. **Quy tắc Thiết kế Tuỳ chọn Màu sắc (`Color Option` Dropdown + Color Picker)**:
   - Ô chọn màu (như `Viewport Background Color`) dùng dạng **Dropdown xổ xuống một ô duy nhất, KHÔNG vẽ thêm ô swatch màu rời bên ngoài**.
   - Chọn mục `Custom…` trong dropdown sẽ mở component bảng chọn màu dùng chung (`color_picker_dialog` với Color Wheel HSV, thanh độ sáng, mã màu `#RRGGBB`, và nút pick màu `Pick`).
   - Sau khi chọn màu xong, mục và giá trị hiển thị của dropdown trở thành **`Custom #RRGGBB`** (kèm ô màu nhỏ inline bên trong dropdown nếu hiển thị gọn).
5. **Tuỳ chỉnh Quick Actions (Office Dual-List Style)**:
   - Giao diện tuỳ chỉnh Quick Actions sử dụng mẫu 2 cột dùng chung (`dual_list_organizer`): danh sách bên trái liệt kê toàn bộ nút, danh sách bên phải chứa các nút đang kích hoạt, cặp nút `Add >` / `< Remove` ở giữa và cặp nút `Up` / `Down` để đổi thứ tự hiển thị.
6. **Modal Layering & Dialog Resize**:
   - Nền mờ modal backdrop đặt ở `Order::Middle` (`move_to_top` trong `Middle`), luôn thấp hơn `Order::Foreground` của Dialog Window để khi bấm ra ngoài không bao giờ đẩy scrim lên che mờ chính dialog hay làm kẹt UI; các modal con cấp 2 (như Color Picker bật từ Settings) dùng tầng `Order::Tooltip` trên nền Settings.
   - Dialog chỉ cho phép resize duy nhất qua grip tại **góc dưới bên phải**.
7. **Nút Toggle Popover / Menu & Cơ chế `Appearance & Settings` (`popup_menu_with_options`)**:
   - Mọi nút toggle bật/tắt menu hoặc popover (`Appearance & Settings`, `Reader Options`, `Sort`, overflow `...`, v.v.) bắt buộc tuân thủ quy tắc **ấn lần 1 mở, ấn lần 2 đóng** — truyền `trigger_rect` (vùng nút kích hoạt) vào `PopupMenuOptions` để click-outside dismissal không tự đóng sớm lúc mouse-down rồi bị click handler mở lại ngay trên cùng lần nhấn.
   - Các tuỳ chọn dạng **toggle trực tiếp** bên trong popover (như bật/tắt panel `Image Inspector`, `Color & Light`, `Thumbnail Filmstrip`, `Quick Access`, `Explorer`, `Preview`, `Info`, chuyển theme `Dark | Light | System` trong `Appearance & Settings`, hay `RTL` / `Separate Cover Page`) **KHÔNG tự đóng popover khi bấm** (`stay_open_ids`), giúp người dùng bật/tắt liên tục nhiều mục trong một lần mở; các mục hành động / mở cửa sổ khác (như `Reset Panel Layout`, `Settings…`) thực thi và **đóng popover ngay**.
   - Các mục tuỳ chọn bật/tắt trong popover **`Appearance & Settings`** (và các popover toggle tương đương) sử dụng chế độ **`trailing_check: true`**: hiển thị bằng **ẩn/hiện dấu check (`Icon::Check`) ở cuối bên phải hàng** thay vì tô đổi màu nền hàng.
8. **Bộ nút Footer Dialog & Cơ chế Draft Không Lưu Trực Tiếp (`dialog_footer` / `DialogFooterSpec`)**:
   - **Bố cục mặc định cho Settings & các dialog cấu hình/tham số tương đương**: sử dụng thanh chân trang dùng chung (`dialog_footer` / `DialogFooterSpec::restore_ok_cancel_apply`) với **`Restore Default`** canh trái `-------` **`OK` | `Cancel` | `Apply`** canh phải (theo đúng thứ tự trái-sang-phải: `OK` là nút `Primary`; `Restore Default`, `Cancel`, `Apply` là `Secondary`).
   - **Không lưu trực tiếp (Deferred/Staged Commit)**: Khi mở dialog cấu hình (`Settings` hoặc dialog nhiều tham số tương đương), mọi thay đổi trên widget chỉ cập nhật vào bản nháp (**`draft`**), tuyệt đối **không** áp dụng live hoặc ghi `config.json` ngay lập tức:
     - **`Apply`**: áp dụng `draft` vào cấu hình sống và lưu đĩa, **giữ nguyên dialog mở** (enable theo trạng thái có thay đổi `dirty`).
     - **`OK`**: áp dụng `draft` (nếu có thay đổi), lưu đĩa và **đóng dialog**.
     - **`Cancel`** (hoặc `Esc` / nút `×`): huỷ bỏ toàn bộ thay đổi chưa commit trong `draft` và **đóng dialog** mà không làm thay đổi cấu hình đã lưu.
     - **`Restore Default`**: khôi phục giá trị mặc định vào **`draft`** để người dùng xem trước và tự quyết định `Apply`, `OK` hoặc `Cancel`.
   - **Linh hoạt theo từng loại dialog (không fix cứng)**: Mỗi loại dialog tự cấu hình `DialogFooterSpec` phù hợp với ngữ cảnh — ví dụ hộp thoại xác nhận (`confirm_dialog`: `[Xác nhận] | [Cancel]`), nhập tên/tạo mới (`[Rename/Create] | [Cancel]`, hoặc kèm `Restore Default` cho dialog tham số như `New Document`), chọn màu (`color_picker_dialog`: `[OK] | [Cancel]`), hay hộp thoại thông tin (`[Close]`).
