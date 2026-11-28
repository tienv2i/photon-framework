---
name: l2-components-engineer
description: >-
  Specialist guidelines for L2 Shared Components under crates/components/comp-*
  (comp-egui-kit theme/widgets/dpi/fonts, comp-egui-viewport, comp-image, comp-dir-scan, comp-open).
  Activate when creating or updating reusable UI controls, themes, image codecs, scanners, or file resolvers.
---

# L2 Shared Components Engineer (`crates/components/comp-*`)

Đọc và tuân thủ đầy đủ [crates/components/AGENTS.md](../../../crates/components/AGENTS.md) và [AGENTS.md](../../../AGENTS.md).

## Checklist Hành động Bắt buộc
0. **Tái sử dụng trước khi tạo mới**: Luôn ưu tiên dùng và mở rộng trực tiếp `comp-*` sẵn có; không tự ý tạo crate mới hay sao chép component tương đương sang L3.
1. **UI Kit (`comp-egui-kit`)**: Thiết kế button, toolbar, panel, popover/modal dưới dạng hàm hoặc trait mở rộng nhận `&mut egui::Ui` / `&egui::Context` và trả về `egui::Response` / `InnerResponse<R>` gốc; dùng `PaletteTokens` & `DesignTokens`; giữ chống double scaling GNOME/KDE/Windows và font mặc định built-in `Noto Sans`.
2. **Codecs & Open (`comp-image`, `comp-open`, `comp-dir-scan`)**: Giữ `comp-dir-scan` và `comp-open` hoàn toàn `0%` GUI và `0%` image decoder; giữ `libheif` dạng lazy `dlopen` (`0.00 ms` startup); không đưa logic riêng của một app vào L2.
3. **Kiểm chứng**:
   - Chạy `python3 scripts/check_deps.py && cargo clippy --workspace --all-targets -- -D warnings`.
   - Chạy `cargo test -p comp-image -p comp-dir-scan -p comp-open -p comp-egui-viewport -p comp-egui-kit`.
