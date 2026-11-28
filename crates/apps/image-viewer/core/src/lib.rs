//! Authoritative `ViewerCore` domain state machine and bounded background decode pipeline.
//!
//! Shared identically by both `viewer-headless` and `viewer-gui`.
//! Pixel buffers (`Arc<Vec<u8>>`) live in an in-process `SharedFrameStore` and are never
//! serialized into JSON snapshots or journals.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use comp_image::{DecodeLimits, DecodedImage, ImageCodecError, decode_rgba8};
use fw_protocol::{CommandResponse, ERR_INVALID_REQUEST, Envelope, ProtocolError};
use fw_runtime::{AppCore, RuntimeContext};
use tokio::sync::{Semaphore, watch};
use viewer_protocol::{
    ImageSummary, LoadStatus, ViewerCommand, ViewerEvent, ViewerQuery, ViewerState,
    protocol_schemas,
};

pub const MIN_ZOOM: f32 = 0.05;
pub const MAX_ZOOM: f32 = 64.0;
pub const DEFAULT_DECODE_CONCURRENCY: usize = 2;

#[derive(Debug, Clone)]
pub struct ActiveDecodedFrame {
    pub content_generation: u64,
    pub revision: u64,
    pub path: String,
    pub image: DecodedImage,
}

#[derive(Clone)]
pub struct SharedFrameStore {
    tx: Arc<watch::Sender<Option<ActiveDecodedFrame>>>,
    rx: watch::Receiver<Option<ActiveDecodedFrame>>,
}

impl SharedFrameStore {
    pub fn new() -> Self {
        let (tx, rx) = watch::channel(None);
        Self {
            tx: Arc::new(tx),
            rx,
        }
    }

    pub fn publish(&self, frame: Option<ActiveDecodedFrame>) {
        let _ = self.tx.send(frame);
    }

    pub fn latest(&self) -> Option<ActiveDecodedFrame> {
        self.rx.borrow().clone()
    }

    pub fn subscribe(&self) -> watch::Receiver<Option<ActiveDecodedFrame>> {
        self.rx.clone()
    }
}

impl Default for SharedFrameStore {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug)]
pub enum ViewerCustomMsg {
    DecodeCompleted {
        job_id: u64,
        path: String,
        result: Result<DecodedImage, ImageCodecError>,
    },
}

pub type ContentSettledHook = Arc<dyn Fn(u64, Option<&ProtocolError>) + Send + Sync>;

pub struct ViewerCore {
    state: ViewerState,
    limits: DecodeLimits,
    frames: SharedFrameStore,
    decode_sem: Arc<Semaphore>,
    latest_job_id: Arc<AtomicU64>,
    pending_decode: Option<(u64, String)>,
    stale_drops: u64,
    on_content_settled: Option<ContentSettledHook>,
}

impl ViewerCore {
    pub fn new(
        limits: DecodeLimits,
        frames: SharedFrameStore,
        on_content_settled: Option<ContentSettledHook>,
    ) -> Self {
        Self {
            state: ViewerState::default(),
            limits,
            frames,
            decode_sem: Arc::new(Semaphore::new(DEFAULT_DECODE_CONCURRENCY)),
            latest_job_id: Arc::new(AtomicU64::new(0)),
            pending_decode: None,
            stale_drops: 0,
            on_content_settled,
        }
    }

    pub fn stale_drops(&self) -> u64 {
        self.stale_drops
    }

    pub fn state(&self) -> &ViewerState {
        &self.state
    }

    fn schedule_decode(&mut self, path: String) -> u64 {
        let job_id = self.latest_job_id.fetch_add(1, Ordering::SeqCst) + 1;
        self.state.load_status = LoadStatus::Loading;
        self.state.image_info = None;
        self.state.last_error = None;
        self.pending_decode = Some((job_id, path));
        job_id
    }

    fn apply_decode_outcome(
        &mut self,
        job_id: u64,
        path: String,
        result: Result<DecodedImage, ImageCodecError>,
    ) -> Option<ViewerEvent> {
        let current_job = self.latest_job_id.load(Ordering::SeqCst);
        if job_id != current_job || self.state.current_path.as_deref() != Some(path.as_str()) {
            self.stale_drops += 1;
            return None;
        }

        self.state.revision += 1;
        self.state.content_generation += 1;
        let rev = self.state.revision;
        let generation = self.state.content_generation;

        match result {
            Ok(decoded) => {
                let width = decoded.width;
                let height = decoded.height;
                self.state.load_status = LoadStatus::Ready;
                self.state.image_info = Some(ImageSummary {
                    width,
                    height,
                    format: decoded.format.as_str().to_owned(),
                    file_bytes: decoded.file_bytes,
                });
                self.state.last_error = None;
                self.frames.publish(Some(ActiveDecodedFrame {
                    content_generation: generation,
                    revision: rev,
                    path: path.clone(),
                    image: decoded,
                }));
                if let Some(hook) = &self.on_content_settled {
                    hook(generation, None);
                }
                Some(ViewerEvent::ContentReady {
                    revision: rev,
                    content_generation: generation,
                    path,
                    width,
                    height,
                })
            }
            Err(err) => {
                let proto_err = ProtocolError::new(err.code(), err.to_string());
                self.state.load_status = LoadStatus::Error;
                self.state.image_info = None;
                self.state.last_error = Some(proto_err.clone());
                self.frames.publish(None);
                if let Some(hook) = &self.on_content_settled {
                    hook(generation, Some(&proto_err));
                }
                Some(ViewerEvent::ContentFailed {
                    revision: rev,
                    content_generation: generation,
                    path,
                    error: proto_err,
                })
            }
        }
    }

    /// Synchronous deterministic execution path used strictly for isolated sandbox journal replay.
    pub fn apply_sync_for_replay(&mut self, envelope: Envelope<ViewerCommand>) -> CommandResponse {
        let resp = self.dispatch(envelope);
        if let Some((job_id, path)) = self.pending_decode.take() {
            let decoded = decode_rgba8(Path::new(&path), &self.limits);
            let _ = self.apply_decode_outcome(job_id, path, decoded);
        }
        resp
    }
}

impl AppCore for ViewerCore {
    type State = ViewerState;
    type Command = ViewerCommand;
    type Query = ViewerQuery;
    type Event = ViewerEvent;
    type Custom = ViewerCustomMsg;

    fn snapshot(&self) -> Self::State {
        self.state.clone()
    }

    fn revision(&self) -> u64 {
        self.state.revision
    }

    fn dispatch(&mut self, envelope: Envelope<Self::Command>) -> CommandResponse {
        match envelope.command {
            ViewerCommand::OpenFiles { paths } => {
                let cleaned: Vec<String> = paths
                    .into_iter()
                    .map(|p| p.trim().to_owned())
                    .filter(|p| !p.is_empty())
                    .collect();
                if cleaned.is_empty() {
                    return CommandResponse::failed(
                        envelope.id,
                        self.state.revision,
                        ProtocolError::new(ERR_INVALID_REQUEST, "paths list cannot be empty"),
                    );
                }
                let first = cleaned[0].clone();
                self.state.playlist = cleaned;
                self.state.current_index = Some(0);
                self.state.current_path = Some(first.clone());
                self.state.fit_to_window = true;
                self.state.zoom = 1.0;
                self.state.pan_x = 0.0;
                self.state.pan_y = 0.0;
                self.state.revision += 1;
                let job_id = self.schedule_decode(first);
                CommandResponse::accepted(
                    envelope.id,
                    self.state.revision,
                    format!("decode-{job_id}"),
                )
            }
            ViewerCommand::Open { path } => {
                let trimmed = path.trim().to_owned();
                if trimmed.is_empty() {
                    return CommandResponse::failed(
                        envelope.id,
                        self.state.revision,
                        ProtocolError::new(ERR_INVALID_REQUEST, "path cannot be empty"),
                    );
                }
                let idx = if let Some(pos) = self.state.playlist.iter().position(|p| p == &trimmed)
                {
                    pos
                } else {
                    self.state.playlist.push(trimmed.clone());
                    self.state.playlist.len() - 1
                };
                self.state.current_index = Some(idx);
                self.state.current_path = Some(trimmed.clone());
                self.state.fit_to_window = true;
                self.state.zoom = 1.0;
                self.state.pan_x = 0.0;
                self.state.pan_y = 0.0;
                self.state.revision += 1;
                let job_id = self.schedule_decode(trimmed);
                CommandResponse::accepted(
                    envelope.id,
                    self.state.revision,
                    format!("decode-{job_id}"),
                )
            }
            ViewerCommand::SelectIndex { index } => {
                let Some(path) = self.state.playlist.get(index).cloned() else {
                    return CommandResponse::failed(
                        envelope.id,
                        self.state.revision,
                        ProtocolError::new(
                            ERR_INVALID_REQUEST,
                            format!(
                                "index {index} out of bounds (playlist length {})",
                                self.state.playlist.len()
                            ),
                        ),
                    );
                };
                self.state.current_index = Some(index);
                self.state.current_path = Some(path.clone());
                self.state.pan_x = 0.0;
                self.state.pan_y = 0.0;
                self.state.revision += 1;
                let job_id = self.schedule_decode(path);
                CommandResponse::accepted(
                    envelope.id,
                    self.state.revision,
                    format!("decode-{job_id}"),
                )
            }
            ViewerCommand::Next => {
                if self.state.playlist.is_empty() {
                    return CommandResponse::failed(
                        envelope.id,
                        self.state.revision,
                        ProtocolError::new(ERR_INVALID_REQUEST, "playlist is empty"),
                    );
                }
                let len = self.state.playlist.len();
                let next_idx = self.state.current_index.map(|i| (i + 1) % len).unwrap_or(0);
                let path = self.state.playlist[next_idx].clone();
                self.state.current_index = Some(next_idx);
                self.state.current_path = Some(path.clone());
                self.state.pan_x = 0.0;
                self.state.pan_y = 0.0;
                self.state.revision += 1;
                let job_id = self.schedule_decode(path);
                CommandResponse::accepted(
                    envelope.id,
                    self.state.revision,
                    format!("decode-{job_id}"),
                )
            }
            ViewerCommand::Previous => {
                if self.state.playlist.is_empty() {
                    return CommandResponse::failed(
                        envelope.id,
                        self.state.revision,
                        ProtocolError::new(ERR_INVALID_REQUEST, "playlist is empty"),
                    );
                }
                let len = self.state.playlist.len();
                let prev_idx = self
                    .state
                    .current_index
                    .map(|i| if i == 0 { len - 1 } else { i - 1 })
                    .unwrap_or(0);
                let path = self.state.playlist[prev_idx].clone();
                self.state.current_index = Some(prev_idx);
                self.state.current_path = Some(path.clone());
                self.state.pan_x = 0.0;
                self.state.pan_y = 0.0;
                self.state.revision += 1;
                let job_id = self.schedule_decode(path);
                CommandResponse::accepted(
                    envelope.id,
                    self.state.revision,
                    format!("decode-{job_id}"),
                )
            }
            ViewerCommand::SetZoom { zoom } => {
                if !zoom.is_finite() || zoom <= 0.0 {
                    return CommandResponse::failed(
                        envelope.id,
                        self.state.revision,
                        ProtocolError::new(
                            ERR_INVALID_REQUEST,
                            format!("zoom must be finite and > 0.0 (got {zoom})"),
                        ),
                    );
                }
                self.state.zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
                self.state.revision += 1;
                CommandResponse::completed(envelope.id, self.state.revision)
            }
            ViewerCommand::ZoomBy { factor } => {
                if !factor.is_finite() || factor <= 0.0 {
                    return CommandResponse::failed(
                        envelope.id,
                        self.state.revision,
                        ProtocolError::new(
                            ERR_INVALID_REQUEST,
                            format!("zoom factor must be finite and > 0.0 (got {factor})"),
                        ),
                    );
                }
                self.state.zoom = (self.state.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
                self.state.revision += 1;
                CommandResponse::completed(envelope.id, self.state.revision)
            }
            ViewerCommand::PanBy { dx, dy } => {
                if !dx.is_finite() || !dy.is_finite() {
                    return CommandResponse::failed(
                        envelope.id,
                        self.state.revision,
                        ProtocolError::new(ERR_INVALID_REQUEST, "pan offsets must be finite"),
                    );
                }
                self.state.pan_x += dx;
                self.state.pan_y += dy;
                self.state.revision += 1;
                CommandResponse::completed(envelope.id, self.state.revision)
            }
            ViewerCommand::ResetView => {
                self.state.fit_to_window = true;
                self.state.zoom = 1.0;
                self.state.pan_x = 0.0;
                self.state.pan_y = 0.0;
                self.state.revision += 1;
                CommandResponse::completed(envelope.id, self.state.revision)
            }
        }
    }

    fn query(&self, query: Self::Query) -> Result<serde_json::Value, ProtocolError> {
        match query {
            ViewerQuery::State => Ok(serde_json::to_value(&self.state).unwrap_or_default()),
            ViewerQuery::NormalizedState => {
                Ok(serde_json::to_value(self.state.normalized()).unwrap_or_default())
            }
            ViewerQuery::Schema => Ok(protocol_schemas()),
        }
    }

    fn on_dispatch_done(
        &mut self,
        _envelope: &Envelope<Self::Command>,
        response: &CommandResponse,
        ctx: &RuntimeContext<Self>,
    ) {
        if response.ok {
            ctx.emit_event(ViewerEvent::StateChanged {
                revision: self.state.revision,
                current_index: self.state.current_index,
            });
        }

        if let Some((job_id, path)) = self.pending_decode.take() {
            let sender = ctx.custom_sender();
            let sem = self.decode_sem.clone();
            let latest = self.latest_job_id.clone();
            let limits = self.limits;

            tokio::spawn(async move {
                let Ok(_permit) = sem.acquire_owned().await else {
                    return;
                };
                // Cooperative cancellation BEFORE expensive blocking decode if already superseded!
                if latest.load(Ordering::SeqCst) != job_id {
                    let _ = sender
                        .send(ViewerCustomMsg::DecodeCompleted {
                            job_id,
                            path,
                            result: Err(ImageCodecError::Io {
                                path: String::new(),
                                reason: "superseded".to_owned(),
                            }),
                        })
                        .await;
                    return;
                }
                let p = path.clone();
                let res = tokio::task::spawn_blocking(move || decode_rgba8(Path::new(&p), &limits))
                    .await
                    .unwrap_or_else(|e| {
                        Err(ImageCodecError::CorruptImage(format!(
                            "decode worker panicked: {e}"
                        )))
                    });
                let _ = sender
                    .send(ViewerCustomMsg::DecodeCompleted {
                        job_id,
                        path,
                        result: res,
                    })
                    .await;
            });
        }
    }

    fn handle_custom(&mut self, msg: Self::Custom, ctx: &RuntimeContext<Self>) {
        match msg {
            ViewerCustomMsg::DecodeCompleted {
                job_id,
                path,
                result,
            } => {
                if let Some(ev) = self.apply_decode_outcome(job_id, path, result) {
                    ctx.emit_event(ev);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use comp_image::encode_png_rgba8;
    use fw_protocol::ClientKind;
    use fw_runtime::CoreRuntime;

    #[test]
    fn stale_decode_results_are_dropped_by_generation_guard() {
        let frames = SharedFrameStore::new();
        let mut core = ViewerCore::new(DecodeLimits::default(), frames.clone(), None);

        let r1 = core.dispatch(Envelope::new(
            "1",
            ClientKind::Cli,
            ViewerCommand::OpenFiles {
                paths: vec!["a.png".to_owned(), "b.png".to_owned()],
            },
        ));
        assert!(r1.ok);
        let (job1, _) = core.pending_decode.take().unwrap();

        let r2 = core.dispatch(Envelope::new("2", ClientKind::Cli, ViewerCommand::Next));
        assert!(r2.ok);
        let (job2, _) = core.pending_decode.take().unwrap();

        // Late arrival of job1 must be ignored!
        let fake_img = DecodedImage {
            width: 2,
            height: 2,
            format: comp_image::ImageFormatKind::Png,
            file_bytes: 32,
            rgba8: Arc::new(vec![255; 16]),
        };
        assert!(
            core.apply_decode_outcome(job1, "a.png".to_owned(), Ok(fake_img.clone()))
                .is_none()
        );
        assert_eq!(core.stale_drops(), 1);
        assert_eq!(core.state().content_generation, 0);

        // Current job2 succeeds and advances content_generation to 1
        let ev = core
            .apply_decode_outcome(job2, "b.png".to_owned(), Ok(fake_img))
            .unwrap();
        assert!(matches!(
            ev,
            ViewerEvent::ContentReady {
                content_generation: 1,
                ..
            }
        ));
        assert_eq!(core.state().load_status, LoadStatus::Ready);
        assert_eq!(frames.latest().unwrap().path, "b.png");
    }

    #[tokio::test]
    async fn async_decode_and_missing_file_error_are_structured() {
        let dir = std::env::temp_dir().join(format!("viewer-core-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let ok_file = dir.join("ok.png");
        let png = encode_png_rgba8(4, 3, &[0u8, 255, 0, 255].repeat(12)).unwrap();
        std::fs::write(&ok_file, png).unwrap();

        let frames = SharedFrameStore::new();
        let handle = CoreRuntime::spawn(ViewerCore::new(
            DecodeLimits::default(),
            frames.clone(),
            None,
        ));
        let mut events = handle.subscribe_events();

        let _ = handle
            .dispatch(Envelope::new(
                "open-1",
                ClientKind::Cli,
                ViewerCommand::OpenFiles {
                    paths: vec![
                        ok_file.to_string_lossy().into_owned(),
                        dir.join("missing.png").to_string_lossy().into_owned(),
                    ],
                },
            ))
            .await
            .unwrap();

        // Wait for ContentReady event
        loop {
            if let ViewerEvent::ContentReady { width, height, .. } = events.recv().await.unwrap() {
                assert_eq!((width, height), (4, 3));
                break;
            }
        }
        assert_eq!(handle.latest_snapshot().load_status, LoadStatus::Ready);

        // Next -> missing.png -> ContentFailed without panic
        let _ = handle
            .dispatch(Envelope::new(
                "next-1",
                ClientKind::Cli,
                ViewerCommand::Next,
            ))
            .await
            .unwrap();
        loop {
            if let ViewerEvent::ContentFailed { error, .. } = events.recv().await.unwrap() {
                assert_eq!(error.code, "file_not_found");
                break;
            }
        }
        assert_eq!(handle.latest_snapshot().load_status, LoadStatus::Error);
        assert!(frames.latest().is_none());

        handle.shutdown().await;
        let _ = std::fs::remove_dir_all(&dir);
    }
}
