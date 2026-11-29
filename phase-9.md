# PHASE 9 — Photon Image Editor Foundation, Layer Engine & Optimized Tiled Canvas

## 1. Mission

Bắt đầu migration Photon Editor từ repository `tienv2i/photon` sang `tienv2i/photon-framework`.

Không port nguyên kiến trúc iced/wgpu cũ. Xây dựng Photon Image Editor độc lập trên kiến trúc L1/L2/L3, egui/eframe/glow và automation-first hiện tại của Photon Framework.

Trọng tâm Phase này:

- Editor Workspace UI hoàn chỉnh.
- Non-destructive Layer Engine thực sự hoạt động.
- Optimized Tiled Canvas Foundation.
- Chuẩn bị kiến trúc cho các công cụ chỉnh sửa ở những phase tiếp theo.

Không triển khai toàn bộ tính năng Editor cũ trong một phase.

## 2. Mandatory Repository Audit

Đọc toàn bộ các tài liệu và quy tắc có liên quan trong cả hai repository.

Photon Framework:
- AGENTS.md
- docs/ARCHITECTURE.md
- docs/CLI.md
- docs/STATE.md
- docs/WALKTHROUGH.md
- docs/TEST-REPORT.md
- .agents/skills/image-editor-engineer/SKILL.md
- .agents/skills/l2-components-engineer/SKILL.md
- AGENTS.md tại các thư mục liên quan.

Photon legacy:
- AGENTS.md
- docs/ARCHITECTURE.md
- crates/apps/photon/photon-image/
- crates/apps/photon/photon-editor/
- crates/apps/photon/photon-app-editor/
- crates/apps/photon/photon-canvas/
- crates/apps/photon/photon-protocol/

Ghi nhận branch và commit SHA của cả hai repo.

Lập migration mapping chi tiết theo file, module, API, nghiệp vụ, dependencies và test.

Phân loại từng thành phần:

- REUSE: tái sử dụng trực tiếp.
- PORT: chuyển nghiệp vụ và điều chỉnh dependency.
- REWRITE: viết lại theo egui hoặc kiến trúc mới.
- DEFER: chuyển sang phase tiếp theo.

Không sửa repository Photon legacy.

## 3. Architecture

Scaffold application `crates/apps/image-editor/` theo đúng cấu trúc của Image Viewer và Image Browser:

- editor-protocol
- editor-core
- editor-host
- editor-headless
- editor-cli
- editor GUI

Sử dụng naming convention thực tế của workspace.

Tích hợp build, install, install-dev, config, identity, CLI, IPC, MCP, sandbox và diagnostics thông qua infrastructure hiện có.

L1 phải hoàn toàn GUI-free và image-domain-free.

L2 không phụ thuộc L1 hoặc L3.

Editor Core và Headless không phụ thuộc GUI, GPU, egui, eframe, glow, wgpu hoặc iced.

CLI không kéo decoder, GUI hoặc fw-runtime.

Ưu tiên mở rộng comp-image, comp-open, comp-egui-kit và comp-egui-viewport.

Không tạo GUI framework riêng bao bọc egui. Không tạo crate L2 mới nếu chưa chứng minh nhu cầu.

Không thay đổi sâu L1.

## 4. Editor Workspace UI

Sử dụng Image Viewer và Image Browser mới làm chuẩn thiết kế giao diện.

Sử dụng Photon Editor legacy làm chuẩn workflow.

Triển khai:

- MenuBar.
- Customizable Quick Actions với Pin priority và responsive overflow.
- Multi-document tab bar.
- Left tool rail với tool groups và flyout.
- Context-sensitive Tool Options.
- Central Canvas.
- Dockable, collapsible, resizable, floating right panels.
- Layers Panel.
- History Panel.
- Status Bar và Zoom Controls.
- Rulers, guides và grid foundation.
- Foreground/background color controls.
- Settings và Appearance popover.

Tái sử dụng toàn bộ shared UI controls phù hợp của comp-egui-kit.

Tuân thủ Studio Dark/Light/System, DPI, UI Scale, Font Scale và popup/modal rules hiện tại.

Lưu config.json và ui_state.json độc lập cho Editor.

Các công cụ chưa triển khai phải disabled hoặc đánh dấu rõ chưa hỗ trợ. Không tạo functionality giả.

## 5. Non-Destructive Layer Engine

Đọc và kế thừa nghiệp vụ từ layer.rs, document.rs, tile.rs, ora.rs và các test của Photon legacy.

Thiết kế document và layer model với stable DocumentId và LayerId.

Thiết kế LayerContent có khả năng mở rộng Raster, Vector, Text, Group và Adjustment trong tương lai.

Phase này triển khai Raster Layer thực sự hoạt động:

- Add empty layer.
- Import image as layer.
- Delete.
- Duplicate bằng Copy-on-Write.
- Rename.
- Reorder bằng drag-and-drop.
- Layer selection và multi-selection.
- Visibility.
- Lock và alpha lock.
- Opacity.
- Blend modes.
- Layer position.
- Layer mask và clipping mask cơ bản.
- Layer thumbnails.

Giữ nguyên semantics layer order, blend, alpha và mask từ legacy nếu phù hợp. Dùng golden tests xác minh pixel output.

Tách layer metadata khỏi pixel storage.

Không bắt buộc mọi layer phải có buffer kích thước toàn canvas.

Layer pixels phải được thiết kế theo sparse tiled storage với Copy-on-Write.

Transparent empty layer không được cấp phát toàn bộ pixel buffer.

Thiết kế Undo/Redo theo metadata transaction và tile delta.

Không clone full document cho mỗi edit.

History phải có RAM budget, step budget và eviction policy xác định.

Các mutation phải đi qua typed Command, Envelope và CoreRuntime.

Core là single authoritative owner của document state.

GUI chỉ giữ ephemeral state, interaction state và transient preview.

Một drag hoặc opacity adjustment gesture chỉ tạo một committed history operation.

## 6. Optimized Canvas — Mandatory Foundation

Đọc kỹ:

- comp-egui-viewport/src/lib.rs
- comp-egui-viewport/src/tiled.rs
- comp-image/src/tiled.rs
- Legacy photon-image/src/tile.rs
- Legacy photon-canvas/src/lib.rs
- Legacy photon-canvas/src/gpu.rs

Không sử dụng full-document RGBA composite làm đường render mặc định cho mọi frame.

Triển khai kiến trúc:

Sparse Layer Storage → Dirty Tile Tracker → Incremental Compositor → CPU Tile Cache → LOD/Overview → GPU Tile Pool → Canvas Overlays.

### CPU Tile Storage

Kế thừa hoặc cải tiến TiledSurface 256×256 từ legacy.

Hỗ trợ sparse allocation, Copy-on-Write, tile revision, bounded memory, signed layer offsets, checked arithmetic và cancellation.

Tách CPU storage tile size khỏi GPU texture tile size.

Không tạo full-size transparent buffer cho empty layer hoặc duplicate layer.

Không tự động materialize toàn bộ layer khi chỉ cần render một vùng.

### Incremental Compositor

Cung cấp compositing theo tile và dirty region.

Hỗ trợ layer opacity, blend mode, alpha, mask và clipping.

Invalidate old/new bounds khi layer move.

Tính dependency invalidation cho reorder, clipping, mask và effects.

Metadata-only operations không được invalidate pixel cache.

Định nghĩa rõ straight alpha, premultiplied alpha, color conversion và compositing behavior.

CPU reference compositor phải deterministic và dùng được trong Headless.

### GPU Canvas

Ưu tiên eframe/glow hiện tại.

Tái sử dụng TiledViewportPool và các viewport geometry helpers phù hợp.

Giữ GPU texture recycling, guard border, LOD, bounded upload scheduling và VRAM budget.

Tuyệt đối không dùng document revision làm global generation để clear toàn bộ tile cache sau mỗi edit.

Tách document identity, structural generation và per-tile content revision.

Bổ sung incremental invalidation hoặc mutable tile provider phù hợp cho Editor mà không làm regression Viewer.

Overview phải hỗ trợ incremental invalidation.

Đảm bảo transparent detailed tiles không bị alpha double-compositing với overview.

Không build lại toàn bộ mip pyramid sau mỗi thao tác.

Không sync blocking compositing, decode hoặc full image conversion trên UI thread.

GPU preview và GPU compositor nâng cao phải có đường mở rộng riêng, không làm GPU trở thành authoritative document state.

Không tự ý chuyển toàn bộ framework sang wgpu.

### Scheduling

- Visible tiles first.
- Center-out priority.
- Bounded upload count, bytes và frame-time budget.
- Bounded worker queues.
- Cancellation và stale-result rejection.
- Deduplicate tile requests.
- Prefetch only when useful.
- LRU eviction.
- On-demand repaint.
- Idle canvas không continuous repaint nếu không có animation hoặc pending work.

### Interaction

Triển khai pan, cursor-anchored zoom, Fit, 1:1, DPI-correct pixel mapping, document coordinate conversion và hit testing foundation.

Tách input routing khỏi rendering.

Chuẩn bị overlay architecture cho selection, marching ants, brush cursor, transform handles, guides, vector handles và adjustment previews.

Overlay không được đi qua image AA hoặc image filters.

Pan/zoom không được trigger document recomposition.

## 7. Document, File Formats & Memory

Triển khai New Document, Open Image, Import Layer, Save As và Export cơ bản.

Kiểm tra tương thích OpenRaster và PSD layer import của legacy.

Ưu tiên ORA round-trip cho raster layers, offsets, visibility, opacity và các blend/mask semantics được hỗ trợ.

Không silently flatten khi lưu tài liệu nhiều layer.

Cảnh báo rõ khi format không hỗ trợ layer hoặc mask.

Sử dụng atomic save/export và backup phù hợp.

Không overwrite file nguồn ngoài ý muốn.

Tách decode budget của ảnh đơn khỏi total document memory budget.

Quản lý riêng:

- Layer tile storage.
- Undo/Redo.
- CPU composite cache.
- Overview/LOD cache.
- GPU tile cache.
- Thumbnail cache.
- In-flight decode/compositing jobs.

Đối với ảnh vượt RAM budget, không giả vờ hỗ trợ full-resolution editing bằng streamed overview.

Nếu chưa có tile-backed decoding hoặc out-of-core storage phù hợp, báo giới hạn rõ ràng và không OOM.

## 8. Observability & Automation

Tích hợp fw-observe và semantic descriptors theo chuẩn Viewer/Browser.

Expose Editor diagnostics qua CLI/IPC/MCP.

Diagnostics tối thiểu:

- Document ID và document revision.
- Layer count.
- Active Layer ID.
- Dirty tile count.
- Composite tiles computed.
- Cache hits/misses.
- GPU uploads và uploaded bytes.
- CPU cache memory.
- Estimated GPU memory.
- Undo/Redo memory.
- Pending jobs.
- Cancelled/stale jobs.
- Frame time p50/p95/p99.

Không gửi full pixel buffers trong state snapshot, journal hoặc JSON IPC.

Dữ liệu ảnh lớn đi qua cơ chế nội bộ hoặc tham chiếu payload phù hợp, có lifecycle rõ ràng.

## 9. Verification

Đo baseline trước khi thay đổi shared components.

Tạo deterministic fixtures và golden tests đối chiếu legacy.

Bắt buộc test:

- Layer ordering.
- Blend modes.
- Mask/clipping correctness.
- Transparent compositing.
- Sparse allocation.
- Copy-on-Write.
- Tile invalidation correctness.
- Undo/Redo pixel correctness.
- Replay correctness.
- Stale-result cancellation.
- Coordinate mapping tại nhiều DPI.
- Tile seams tại fractional zoom.
- Document switching và cache isolation.
- Atomic save/export.

Benchmark các kích thước 4K, 8K và canvas sparse 16K; thử 1, 10, 50 layers.

Đo riêng cold startup, first content ready, pan/zoom, opacity drag, layer move, layer thumbnail generation, peak RSS và GPU uploads.

Phân biệt dense layers và sparse layers.

Performance targets là mục tiêu kiểm chứng, không phải số liệu giả:

- 60 FPS khi pan/zoom trên môi trường tham chiếu nếu phần cứng cho phép.
- Frame time p95 hướng đến dưới 16.7 ms.
- Zero pixel compositing khi rename layer.
- Zero document recompositing khi chỉ pan/zoom.
- Zero GPU tile upload khi idle ổn định.
- Không full-document allocation cho empty layer.
- Memory budget được thực thi và đo đạc.
- Không regression Viewer/Browser.

Chạy just check và toàn bộ verification bắt buộc trong AGENTS.md.

Bổ sung Editor E2E verification và benchmark scripts.

Build dev, chạy ứng dụng thật và kiểm tra screenshot thật nếu môi trường hỗ trợ.

Không claim PASS cho GPU, real-window hoặc performance nếu chưa thực sự kiểm chứng.

## 10. Execution Milestones

Thực hiện tuần tự:

9A — Audit, migration mapping, architecture decision và baseline.

9B — Editor scaffold, protocol, core, host, CLI và workspace UI.

9C — Raster Layer Engine, sparse storage, history và Layers Panel.

9D — Incremental compositor, optimized tiled canvas và diagnostics.

9E — Persistence, integration, regression tests, E2E và benchmark.

Mỗi milestone phải build được và có test phù hợp.

Nếu phát hiện architectural blocker, ghi rõ nguyên nhân, phương án và ảnh hưởng trước khi thay đổi lớn.

Không mở rộng sang Brush, Liquify, Healing, AI Plugins, Vector Editing, Text Editing hoặc advanced filters trong phase này.

## 11. Deliverables

- Source code Editor hoạt động.
- Migration mapping document.
- Canvas architecture document.
- Layer/document model specification.
- Test report.
- Benchmark before/after.
- Real-window screenshots nếu đã chạy được.
- Danh sách feature parity đã đạt và feature deferred.
- Roadmap phase tiếp theo.

Cập nhật README.md, ARCHITECTURE.md, STATE.md, CLI.md, TEST-REPORT.md và WALKTHROUGH.md.

Chỉ bump version khi Phase hoàn tất và đạt verification gates.

Chạy archive_walkthrough.py theo quy tắc workspace.

Tuân thủ quy trình Git của AGENTS.md. Không commit/push phase chưa hoàn tất hoặc còn failing tests.

Không sửa Photon legacy và không gây regression Image Viewer hoặc Image Browser.

Bắt đầu ngay bằng repository audit. Sau audit tiếp tục triển khai tuần tự, ưu tiên correctness, memory safety và canvas architecture hơn số lượng tính năng.