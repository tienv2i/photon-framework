//! Shared Open-File & Format Registry component (`L2` — zero GUI, zero image decoder,
//! zero `fw-*` or app-specific dependencies).
//!
//! Reusable across `photon-image-viewer`, `photon-image-browser`, and `photon-image-editor`
//! so every application shares one source of truth for supported image formats, magic-byte
//! sniffing, `file://` URI decoding, folder expansion, and OS dialog/MIME metadata.

pub mod formats;
pub mod resolver;

pub use formats::{
    FormatFamily, ImageFormatSpec, SUPPORTED_IMAGE_SPECS, all_supported_extensions,
    format_id_from_extension, is_supported_image_extension, is_supported_image_filename,
    sniff_format_from_magic, viewer_desktop_mime_string, viewer_dialog_filter_groups,
};
pub use resolver::{ResolvedOpenPlan, decode_uri_or_path, resolve_open_inputs, resolve_open_paths};
