# Báo cáo Kiểm thử & Cổng Kiến trúc — Photon Framework (`TEST-REPORT.md`)

> **Phạm vi**: Báo cáo kiểm thử cho **13 crates nền tảng thuần L1 + L2** trong repository `tienv2i/photon-framework` (`0.1.7-dev`). Báo cáo E2E, `strace` và benchmark của 3 ứng dụng đầu cuối (`image-viewer`, `image-manager`, `image-editor`) được lưu trữ tại [`tienv2i/photon/docs/TEST-REPORT.md`](https://github.com/tienv2i/photon/blob/main/docs/TEST-REPORT.md).

## 1. Môi trường Kiểm chứng

- **Hệ điều hành & Hiển thị**: Arch Linux `x86_64`, KDE Plasma Wayland (`Native PPP = 1.25`).
- **Toolchain & Stack**: `rustc` (`edition = "2024"`), `egui 0.37.0` + `eframe 0.37.0` (`Glow`), `just`, Python 3.
- **CI tự động ([`.github/workflows/ci.yml`](../.github/workflows/ci.yml))**: `ubuntu-24.04` (full L1+L2 + `fw-ipc --features server`) & `windows-latest` (`cargo check/test --locked --workspace`).

---

## 2. Cổng Kiểm tra Bắt buộc (`just check` — `0.1.7-dev`)

| Lệnh kiểm tra | Phạm vi | Kết quả |
|---|---|---|
| `python3 scripts/check_deps.py` | 8 L1 + 5 L2 crates (`0` L3) | **PASS** — L1 `0` GUI/`image`/L2; `fw-protocol`/`fw-storage` `0` `tokio`/`fw-runtime`/`fw-ipc`; L2 `0` L1/L3 |
| `cargo fmt --all -- --check` | Toàn workspace | **PASS** |
| `cargo clippy --workspace --all-targets -- -D warnings` | Toàn workspace (`13` crates) | **PASS** (`0` warnings) |
| `cargo test --workspace` | L1 + L2 unit & integration tests | **PASS** (gồm `comp-egui-kit 38/38`, `comp-egui-viewport 17/17`, `comp-image 9/9`, `comp-dir-scan 5/5`, `comp-open 3/3`, `fw-shell 3/3`, `fw-storage 3/3`, `fw-protocol 2/2`, `fw-automation 2/2`, `fw-runtime 1/1`, `fw-cli 1/1`) |
| `cargo test -p fw-ipc --features server` | IPC server + child readiness/shutdown | **PASS** (`2/2` tests: roundtrip/malformed/readiness/quit + multi-app isolation) |

---

## 3. Kiểm chứng Bổ sung Phase 10.3

1. **Giao tiếp tiến trình con sơ bộ (`fw-shell::child`, `fw-ipc`)**:
   - `stdio_child_pipe_exchanges_bounded_ndjson_and_terminates`: xác nhận trao đổi NDJSON bounded `1 MiB` hai chiều với tiến trình con và đóng `stdin` / `terminate` sạch sẽ.
   - `child_handle_detects_early_exit_before_socket_ready`: xác nhận `wait_socket_ready` phát hiện ngay khi child thoát sớm trước khi bind socket (không treo chờ hết timeout).
   - `ipc_roundtrip_malformed_oversized_and_quit_ack`: xác nhận `wait_for_ready_status` và `graceful_shutdown` giao tiếp đúng với `serve_with_control`.
2. **State machine điều khiển cửa sổ (`comp-egui-viewport::window_control`)**:
   - `resize_rejects_below_min_unless_allowed`: xác nhận chặn kích thước dưới `min_inner_size` khi `allow_below_min=false`.
   - `resize_unmaximizes_first_then_issues_inner_size_and_verifies`: xác nhận không gửi `InnerSize` cùng frame với `Maximized(false)` mà đợi compositor thoát maximized trước rồi mới gửi `InnerSize` và đối chiếu `content_rect` quy đổi `px/pt` ở `ppp=1.25`.
   - `restore_and_wake_up_emit_expected_viewport_commands`: xác nhận phát đủ `Visible(true)`, `Minimized(false)`, `Maximized(false)`, `Fullscreen(false)`.
3. **Command wrapper & App scaffolding (`scripts/fw.py`)**:
   - `python3 scripts/fw.py new-app demo-tool --dest /tmp/photon-scaffold-test --local-framework ...` tạo project 6-crate biên dịch sạch dưới `cargo clippy --workspace --all-targets -- -D warnings`.
4. **Spacing & Border Models (`comp-egui-kit::{sidebar,widgets}`)**:
   - `card_dock_preserves_space_sm_gutter_between_panels` (`lower.top() >= upper.bottom() + SPACE_SM`), `seamless_dock_tiles_zero_gap_and_splitter_overlay_tracks_drag` (`|upper.bottom() - lower.top()| <= 0.5` + overlay drag), `seamless_expanded_panel_with_collapsed_sibling_fits_dock_without_overflow` (`30pt` collapsed header + 0 outer scrollbar), & `labeled_scrubber_aligns_value_box_and_step_buttons_without_overflow` (`22pt` `< [num] >` uniform height + clear vertical spacing).
