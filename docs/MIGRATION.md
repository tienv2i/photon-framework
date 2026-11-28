# Bản đồ Bóc tách & Di chuyển Mã nguồn (`MIGRATION.md`)

- ** Kho nguồn tham chiếu**: `/home/huynhat/Projects/photon` (`tienv2i/photon`)
- **Commit nguồn baseline**: `8422969dab4ec73d9a2a9b1e618b84dafb8b1d31`
- **Giấy phép gốc**: MIT License (`Copyright (c) 2026 tienv2i`) — giữ nguyên trong kho mới.
- **Trạng thái kho nguồn**: Giữ nguyên vẹn 100%, không chỉnh sửa hay xóa bất kỳ tệp nào của Photon gốc.

## Bảng ánh xạ chi tiết (Source → Destination)

| Đường dẫn nguồn (`photon`) | Đích (`photon-framework`) | Quyết định | Chi tiết thay đổi & Kiểm thử |
|---|---|---|---|
| `crates/framework/fw-protocol` | `crates/framework/fw-protocol` | **Giữ & Mở rộng nhỏ** | Giữ nguyên `Envelope`, `ClientKind`, `ProtocolCommand`, `CommandResponse`, `ProtocolError`, `UiText`. Kiểm thử tuần tự hóa JSON và schema. |
| `crates/framework/fw-storage/src/{identity,paths,store,journal}.rs` | `crates/framework/fw-storage` | **Tổng quát hóa** | Tách bỏ `tracing-appender`/`tracing-subscriber` khỏi `fw-storage` để giữ crate tối giản. Mở rộng `AppIdentity` & `AppPaths` hỗ trợ đầy đủ bộ ba `(app_id, profile, instance_id)` chống xung đột đa app / đa instance; nâng cấp `JournalRecord` có số thứ tự `seq` và `schema_version`. |
| `crates/framework/fw-storage/src/logging.rs` | `crates/framework/fw-observe` | **Tách & Nâng cấp** | Đưa khởi tạo JSONL subscriber sang feature opt-in `subscriber` của `fw-observe`, bổ sung `MilestoneTracker` (monotonic clock) và hợp đồng + router debug độc lập GUI (`DebugRouter`, `CapabilitySet`, `ScreenshotRequest`, `UiTreeReport`). |
| `crates/framework/fw-runtime` | `crates/framework/fw-runtime` | **Giữ & Bổ sung** | Giữ `AppCore`, `CoreRuntime`, `CoreHandle`, `RuntimeContext`; bổ sung hỗ trợ `spawn_on(&tokio::runtime::Handle)` dùng lại runtime của host và bộ nhớ đệm thực thi `idempotency_key` có giới hạn. |
| `crates/framework/fw-ipc` | `crates/framework/fw-ipc` | **Nâng cấp** | Tách feature `client` (mặc định, không kéo `fw-runtime`) và `server`; bổ sung giới hạn kích thước dòng NDJSON (`MAX_IPC_MESSAGE_BYTES`), kiểm tra `protocol` version, kiểm tra UID sở hữu socket trên Unix và ghép kênh điều khiển/debug (`status`, `capabilities`, `debug`, `quit`). |
| `crates/framework/fw-cli` | `crates/framework/fw-cli` | **Giữ & Nâng cấp** | Giữ định dạng đầu ra JSON và máy chủ MCP `stdio` (`2024-11-05`), bổ sung timeout hữu hạn và ánh xạ công cụ theo `CapabilitySet` thực tế của instance. |
| `crates/framework/fw-shell/src/launch_lock.rs` | `crates/framework/fw-shell` | **Tổng quát hóa** | Giữ `LaunchLock` (`flock`) và tổng quát hóa cơ chế đăng ký phiên chạy (`InstanceRecord`, `InstanceRegistrationGuard`) từ `photon-ipc::viewer_registry` thành hạ tầng dùng chung theo `(app_id, profile, instance_id)` không gắn với nghiệp vụ ảnh. |
| `crates/framework/fw-shell/src/window_activation.rs` | *(Để lại nguồn)* | **Để lại** | Kịch bản kích hoạt cửa sổ riêng của KWin/Photon desktop chưa cần trong giai đoạn kiểm chứng framework. |
| `crates/framework/{fw-ui,fw-panels,fw-dialogs}` | *(Để lại nguồn)* | **Để lại** | Phụ thuộc trực tiếp `iced 0.14`; theo PLAN v6 không xây GUI framework bao bọc toolkit và Viewer kiểm chứng dùng trực tiếp `egui`/`eframe 0.37.0`. |
| *(Mới từ logic replay trong `photon-cli`)* | `crates/framework/fw-automation` | **Viết mới / Tổng quát hóa** | Trích cơ chế phát lại nhật ký lệnh (`replay`) trong sandbox cô lập và bổ sung trình chạy kịch bản JSON/JSONL (`dispatch`, `query`, `wait`, `screenshot`) ngoài actor. |
| `crates/apps/photon/photon-app-viewer` (phần decode cơ bản) | `crates/components/comp-image` | **Trích gọn** | Tách thành component thuần giải mã PNG/JPEG có giới hạn chiều/số điểm ảnh và mã hóa PNG, không kéo `ArchiveSession`/RAW/PSD/HEIC của Photon đầy đủ. |
| `crates/components/comp-file-browser` | *(Hoãn sang giai đoạn Browser)* | **Hoãn (Deferred)** | Viewer kiểm chứng hiện tại chỉ nhận danh sách tệp truyền vào, chưa quét thư mục đồng bộ lúc khởi động. |
| *(Mới trên `egui 0.37.0`)* | `crates/components/comp-egui-viewport` | **Viết mới (nhỏ)** | Helper tính hình học `fit/zoom/pan`, quản lý texture theo `content_generation`, callback chụp màn hình `ViewportCommand::Screenshot` và thu thập `SemanticNode`. |
| *(Mới cho kiểm chứng L3)* | `crates/apps/image-viewer/*` | **Viết mới (gọn nhẹ)** | Ứng dụng Viewer đơn giản gồm `viewer-protocol`, `viewer-core`, `viewer-host`, `viewer-headless`, `viewer-cli`, `viewer-gui` phục vụ kiểm chứng toàn diện tầng framework. |

## Ghi chú thiếu sót từ Baseline nguồn đã được khắc phục trong thiết kế mới
1. `Envelope.idempotency_key` ở nguồn chỉ có trường dữ liệu mà chưa xử lý chống lặp tại runtime → được cài đặt đầy đủ kèm unit test trong `fw-runtime`.
2. `fw-storage` ở nguồn kéo theo `tracing-subscriber` và dùng biến tĩnh toàn cục → được tách sang `fw-observe` (feature `subscriber`).
3. `fw-ipc` ở nguồn đọc dòng không giới hạn độ dài (`next_line()`) → được bổ sung giới hạn kích thước khung tin nhằm tránh cấp phát bộ nhớ quá mức khi gặp dữ liệu lỗi.
