# AI Agent Instructions — Photon Framework (`0.1.7-dev`, Pure L1 + L2)

> **Entry point chung cho mọi coding agent** (Antigravity, OpenCode, Codex, v.v.).
> **Phạm vi kho mã nguồn**: `photon-framework` chứa **duy nhất tầng hạ tầng L1 (`crates/framework/fw-*`, `8` crates)** và **bộ thư viện dùng chung L2 (`crates/components/comp-*`, `5` crates)**. Bộ ứng dụng sản phẩm **L3** (`photon-image-viewer`, `photon-image-manager`, `photon-image-editor`) nằm tại [`tienv2i/photon`](https://github.com/tienv2i/photon) và phụ thuộc repo này qua Cargo Git dependency.

## 0. Progressive Disclosure (Tiết kiệm Token & Context)

1. **Luôn đọc khi bắt đầu phiên**: `AGENTS.md` (tệp này) + [`docs/HANDOFF.md`](docs/HANDOFF.md).
2. **Đọc theo phạm vi sửa mã**:
   - Sửa `crates/framework/fw-*`: đọc [`crates/framework/AGENTS.md`](crates/framework/AGENTS.md) và `.agents/skills/l1-framework-engineer/SKILL.md`.
   - Sửa `crates/components/comp-*`: đọc [`crates/components/AGENTS.md`](crates/components/AGENTS.md) và `.agents/skills/l2-components-engineer/SKILL.md`.
3. **Chỉ đọc tài liệu sâu khi task yêu cầu**:
   - API chi tiết L2 shared components: [`docs/COMPONENTS.md`](docs/COMPONENTS.md)
   - Kiến trúc tổng thể & DPI: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
   - Backlog RFC L1 (#3): [`docs/plans/post-phase-9-backlog.md`](docs/plans/post-phase-9-backlog.md)
   - Lịch sử / trạng thái / benchmark: [`docs/STATE.md`](docs/STATE.md), [`docs/TEST-REPORT.md`](docs/TEST-REPORT.md), [`docs/WALKTHROUGH.md`](docs/WALKTHROUGH.md)

## Application-Driven Parallel Development

- `photon` và `photon-framework` được phát triển song song như một hệ sinh thái thống nhất.
- Ưu tiên hoàn thiện tính năng, UX/UI và workflow thực tế tại tầng ứng dụng L3.
- Framework L1/L2 được mở rộng theo nhu cầu thực tế của ứng dụng.
- Không trì hoãn tính năng ứng dụng chỉ để hoàn thiện framework mang tính giả định.
- Không trừu tượng hóa quá sớm hoặc tạo abstraction không có nhu cầu rõ ràng.
- Cho phép thay đổi đồng thời cả hai repository thông qua local Cargo patch.
- Giữ nghiêm ranh giới trách nhiệm và hướng phụ thuộc L1/L2/L3.
- Bảo toàn Automation-First, CLI, Headless, MCP, Journal và Replay.
- Mọi thay đổi framework phải có kiểm thử và không gây hồi quy cho các ứng dụng hiện có.
- Khi thay đổi cả hai repository, commit framework trước, đồng bộ dependency tại Photon sau.
- Cập nhật tài liệu và trạng thái triển khai theo bằng chứng kiểm thử thực tế.

## 1. Ranh giới Kiến trúc L1 & L2 (Non-negotiable)

1. **L1 — Deep Framework (`crates/framework/fw-*`)**:
   - Tuyệt đối KHÔNG phụ thuộc `crates/components/*`, `crates/apps/*`, toolkit GUI/windowing/renderer/dialog/font (`egui`, `eframe`, `winit`, `glow`, `wgpu`, `iced`, `rfd`, `fontique`) hay image decoder (`image`, `jxl-oxide`, `resvg`, `usvg`, `psd`), kể cả `dev-dependencies`/`build-dependencies`.
   - Không hardcode danh tính app; mọi định danh đi qua `AppBranding` và `(app_id, profile, instance_id)`.
   - `fw-protocol` và `fw-storage` tuyệt đối không kéo `tokio`, `fw-runtime`, `fw-ipc` hay `tracing-subscriber`.
   - Không breaking API tầng L1 nếu chưa kiểm chứng nhu cầu thực tế trên ít nhất 2 ứng dụng L3.
2. **L2 — Shared Components (`crates/components/comp-*`)**:
   - **Ưu tiên mở rộng shared components sẵn có (`comp-egui-kit`, `comp-egui-viewport`, `comp-image`, `comp-dir-scan`, `comp-open`) — tuyệt đối không tự ý tạo crate mới**.
   - Không phụ thuộc ngược vào `fw-*` (L1) hay bất kỳ domain app L3 nào.
   - Không bọc hoặc thay thế `egui`; widget làm việc trực tiếp trên `&egui::Context` / `&mut egui::Ui` và trả về `egui::Response` / `InnerResponse<R>` gốc.
   - `comp-image`: thuần Rust + lazy `dlopen` (`libheif.so.1`, `libturbojpeg.so.0`), `0%` GUI, `0.00 ms` startup overhead.
   - `comp-dir-scan`: thuần Rust (`0%` GUI, `0%` image decoder), quét `name-first` theo lô (`0` eager `stat()`), bảo toàn `PathBuf`, phân loại ổ đĩa.
   - `comp-open`: thuần Rust (`0%` GUI, `0%` image decoder), format/MIME registry, magic sniffer, `VirtualEntryRef`, `file://` URI.
   - **Chống Double Scaling (`comp-egui-kit::dpi`)**: Tuyệt đối KHÔNG nhân `native_pixels_per_point`, `GDK_SCALE` hay `Xft.dpi / 96` vào `zoom_factor`; X11 & Windows cố định `os_text_scale = 1.0`; không nhân tích lũy `Style.text_styles`; giữ font mặc định nhúng duy nhất `NotoSans-Regular.ttf` (`0` quét OS font cache).
3. **Không tự khởi tạo ngầm**: Không crate thư viện nào tự sinh thread, runtime, socket, logger, font scanner hay renderer lúc import/link.

## 2. Kiểm chứng Bắt buộc trước khi Hoàn tất Thay đổi

```bash
just check   # chạy scripts/check_deps.py, cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace, cargo test -p fw-ipc --features server
```

Khi thay đổi API công khai ảnh hưởng L3 (`comp-*`, `fw-*`), kiểm chứng tích hợp sang `/home/huynhat/Projects/photon` (có thể bật `[patch."https://github.com/tienv2i/photon-framework.git"]` trong `.cargo/config.toml` khi dev local song song).

### 2.1 Thao tác Đặc biệt — Dừng và Nhờ Người dùng (Human-in-the-loop)

- **Agent tự làm**: `build`, `fmt`, `clippy`, `test`, chạy script verify, đọc log, `debug screenshot` / `ui-tree` / `debug resize` (với kích thước `>= min_inner_size` ở cửa sổ floating/maximized/fullscreen) / `debug wake-up` / `debug restore`, restart app bằng script có sẵn.
- **Phải dừng và nhờ người dùng** khi cần: kéo thả/gỡ tile cứng trên WM khi compositor từ chối `InnerSize`, test kích thước dưới `min_inner_size` nếu không bật override, đổi theme desktop bằng tay trên WM (KWin, GNOME), đổi độ phân giải, sửa cấu hình desktop, cài gói hệ thống, thao tác cần quyền root, sửa `config.json` / `ui_state.json` của người dùng, hoặc thao tác GUI không có API/IPC ổn định.
- Khi nhờ phải nêu đủ: **cần gì – vì sao – cách làm – tiêu chí kiểm chứng**, rồi chờ; không tự nghĩ đường vòng.
- **Cấm workaround để "đủ" checklist**: Xvfb / nested compositor, script DBus/KWin, `kwinrulesrc`, vá config người dùng, kill session, đổi resolution màn hình.
- Checklist kiểm chứng ghi rõ `[auto]` / `[manual]`. Mục `[manual]` chưa chạy **không chặn code**, chỉ chặn câu "đã kiểm chứng đầy đủ" — phải ghi rõ "chưa kiểm chứng" + lý do.
- Người dùng làm xong: agent chỉ chạy phần đọc (`screenshot`, `ui-tree`) và ghi lại bằng chứng.

## 3. Versioning, Docs & Git sau mỗi Phase

1. Tăng version: `python3 scripts/bump_version.py` (`0.<minor>.<patch>-<stage>`, không nhảy lên `1.0.0`) + đồng bộ `Cargo.lock`, `docs/STATE.md`, `docs/WALKTHROUGH.md`.
2. Cập nhật `README.md`, `docs/{ARCHITECTURE,COMPONENTS,STATE,TEST-REPORT,WALKTHROUGH,HANDOFF}.md`.
3. Chạy `python3 scripts/archive_walkthrough.py` (giữ `docs/WALKTHROUGH.md` gọn).
4. Chỉ sau khi `just check` pass mới commit và `git push origin main`.

## 4. Luật Thiết kế Giao diện Dùng Chung (`comp-egui-kit` — Bắt buộc)

1. **Segmented Control `[op1 | op2 | op3]` (`segmented_control`)**: Liền khối có `border_strong` + separator dọc; chỉ dùng cho `2–3` tuỳ chọn ngang cấp.
2. **Dropdown (`ComboBox`)**: Cho tập `>= 4` mục hoặc có `Custom…`.
3. **Settings Grid 2 cột & Canh phải đồng đều**: `setting_row`, `setting_toggle_row`, `setting_dimensions_row`, `preset_color_dropdown`, `labeled_scrubber` thẳng một mép phải chung; không animate resize dialog khi đổi tab.
4. **Color Dropdown + Picker**: 1 Dropdown duy nhất (không swatch rời bên ngoài), `Custom…` mở `color_picker_dialog` (HSV wheel + Value + `#RRGGBB` + `Pick`), hiển thị `Custom #RRGGBB`.
5. **Quick Actions Dual-List**: `dual_list_organizer` / `dual_list_organizer_with_priority` (2 cột + `Add >`/`< Remove` + `Up`/`Down` + `Pin`/`PinOff`).
6. **Modal Layering & Resize**: Backdrop `Order::Middle` dưới Dialog `Order::Foreground`; modal cấp 2 `Order::Tooltip`; resize dialog chỉ qua góc dưới phải.
7. **Toggle Popover (`popup_menu_with_options`)**: Truyền `trigger_rect` (nhấn 1 mở, nhấn 2 đóng), dùng `trailing_check: true` + `stay_open_ids`.
8. **Dialog Footer & Deferred Staged Draft (`DialogFooterSpec`)**: Mặc định dialog cấu hình dùng `DialogFooterSpec::restore_ok_cancel_apply` (`Restore Default` trái `---` `OK` | `Cancel` | `Apply` phải); mọi widget chỉ sửa `draft` cho tới khi bấm `Apply` hoặc `OK`.
9. **Spacing & Border Models (2 chế độ, không trộn)**: **Card** (Viewer/Manager) = panel độc lập, gutter `>= SPACE_SM`, border/radius riêng; **Seamless** (Editor) = dock liền mạch, border collapse thành **1 divider dùng chung**, chỉ padding nội bộ. Primitive/style thuộc L2 (`crates/components/AGENTS.md`); chi tiết từng app nằm trong `crates/apps/<app>/AGENTS.md` tại repo `photon`. Border không bao giờ thay thế gap/padding.
