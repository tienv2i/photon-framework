//! Domain-agnostic persistence, `(app_id, profile, instance_id)` identity & paths,
//! atomic file/JSON storage, and append-only command journal.
//!
//! Intentionally free of async runtimes, logging subscribers, and GUI dependencies.

pub mod identity;
pub mod journal;
pub mod paths;
pub mod store;

pub use identity::{AppBranding, AppIdentity, DEFAULT_INSTANCE_ID, Profile, sanitize_instance_id};
pub use journal::{
    JOURNAL_SCHEMA_VERSION, Journal, JournalRecord, JournalStage, now_ms, sanitize_path,
};
pub use paths::AppPaths;
pub use store::{
    backup_existing_file, load_json_or_recover, write_bytes_atomically, write_json_atomically,
};
