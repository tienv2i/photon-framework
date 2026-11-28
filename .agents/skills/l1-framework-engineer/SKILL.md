---
name: l1-framework-engineer
description: >-
  Specialist guidelines for editing L1 Deep Framework crates under crates/framework/fw-*
  (protocol, storage, runtime, observe, ipc, cli, shell, automation). Activate whenever
  changing core runtime contracts, IPC, journaling, persistence, or sandbox replay.
---

# L1 Deep Framework Engineer (`crates/framework/fw-*`)

Đọc và tuân thủ đầy đủ [crates/framework/AGENTS.md](../../../crates/framework/AGENTS.md) và [AGENTS.md](../../../AGENTS.md).

## Checklist Hành động Bắt buộc
1. **Giữ bất biến L1**: Không thêm bất kỳ dependency GUI (`egui`, `eframe`, `winit`, `glow`, `rfd`, `fontique`), image decoder hay L2/L3 crate nào vào `crates/framework/*/Cargo.toml`.
2. **Bảo toàn tính tất định**: Mọi thay đổi ở `fw-runtime` / `fw-storage` phải giữ nguyên replay `0` sai khác trên `fw-automation`.
3. **Kiểm tra gọn trước khi xong**:
   ```bash
   python3 scripts/check_deps.py
   cargo test -p fw-protocol -p fw-storage -p fw-runtime -p fw-observe -p fw-shell -p fw-automation -p fw-cli
   cargo test -p fw-ipc --features server
   ```
