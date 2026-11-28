# Trạng thái Dự án (`STATE.md`)

- **Phiên bản hiện tại**: `0.1.0-dev` (Tag khởi tạo: `v0.1-dev`)
- **Giai đoạn hiện tại**: **Đang thực hiện giai đoạn Framework (`photon-framework`)**
- **Phạm vi ứng dụng hiện tại**:
  - `image-viewer`: Ứng dụng hiển thị ảnh đơn giản phục vụ kiểm chứng toàn bộ hợp đồng của tầng framework (L1) và shared components (L2), chưa triển khai sâu các tính năng sản phẩm nâng cao.
  - `image-browser`: Chưa triển khai (thuộc Roadmap giai đoạn tiếp theo).
  - `image-editor`: Chưa triển khai (thuộc Roadmap giai đoạn tiếp theo).

## Tiến độ theo lộ trình Framework (`0.1-dev`)

| Hạng mục | Trạng thái | Ghi chú |
|---|---|---|
| Khởi tạo Git, xác thực SSH & cấu trúc Cargo workspace 3 tầng | Hoàn tất | Một workspace duy nhất theo PLAN v6 |
| Tài liệu kiến trúc, migration map, CLI/MCP contract | Hoàn tất | Ghi rõ phạm vi giai đoạn framework |
| L1 `photon-framework` (`fw-protocol`, `fw-storage`, `fw-runtime`, `fw-observe`, `fw-ipc`, `fw-cli`, `fw-shell`, `fw-automation`) | Đang triển khai | Kiểm chứng không phụ thuộc GUI / app |
| L2 Shared Components (`comp-image`, `comp-egui-viewport`) | Đang triển khai | Tối giản, không xây GUI framework wrapper |
| L3 Simple Verification Viewer (`headless`, `cli`, `gui`) | Đang triển khai | Chỉ hiển thị ảnh đơn giản PNG/JPEG để kiểm chứng hạ tầng |
| Kiểm thử kịch bản A–G, dependency gates & benchmark | Đang triển khai | Kết quả chi tiết cập nhật tại `docs/TEST-REPORT.md` |
