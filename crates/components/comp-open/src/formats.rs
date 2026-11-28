//! Shared Format Registry, Magic-Byte Sniffer, Dialog Filter Presets, and XDG MIME Table
//! for Photon applications (`Viewer`, `Browser`, `Editor`), including multi-page
//! archive/document containers (`.cbz`, `.zip`, `.pdf`) supported by `Viewer`.

use std::ffi::OsStr;
use std::io::Read;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContainerFormatKind {
    Cbz,
    Zip,
    Pdf,
}

impl ContainerFormatKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cbz => "cbz",
            Self::Zip => "zip",
            Self::Pdf => "pdf",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ContainerFormatSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub extensions: &'static [&'static str],
    pub mime_types: &'static [&'static str],
}

pub const SUPPORTED_CONTAINER_SPECS: &[ContainerFormatSpec] = &[
    ContainerFormatSpec {
        id: "cbz",
        label: "Comic Book Archive (CBZ)",
        extensions: &["cbz"],
        mime_types: &["application/vnd.comicbook+zip", "application/x-cbz"],
    },
    ContainerFormatSpec {
        id: "zip",
        label: "ZIP Image Archive",
        extensions: &["zip"],
        mime_types: &["application/zip"],
    },
    ContainerFormatSpec {
        id: "pdf",
        label: "PDF Document",
        extensions: &["pdf"],
        mime_types: &["application/pdf"],
    },
];

pub fn container_kind_from_extension(ext: &str) -> Option<ContainerFormatKind> {
    if ext.eq_ignore_ascii_case("cbz") {
        Some(ContainerFormatKind::Cbz)
    } else if ext.eq_ignore_ascii_case("zip") {
        Some(ContainerFormatKind::Zip)
    } else if ext.eq_ignore_ascii_case("pdf") {
        Some(ContainerFormatKind::Pdf)
    } else {
        None
    }
}

pub fn is_supported_container_extension(ext: &str) -> bool {
    container_kind_from_extension(ext).is_some()
}

pub fn is_supported_container_filename(file_name: &OsStr) -> bool {
    let Some(ext) = Path::new(file_name).extension().and_then(|e| e.to_str()) else {
        return false;
    };
    is_supported_container_extension(ext)
}

pub fn sniff_container_from_magic(hdr: &[u8]) -> Option<ContainerFormatKind> {
    if hdr.starts_with(b"%PDF-") {
        return Some(ContainerFormatKind::Pdf);
    }
    if hdr.starts_with(b"PK\x03\x04") || hdr.starts_with(b"PK\x05\x06") {
        return Some(ContainerFormatKind::Zip);
    }
    None
}

/// Detect whether `path` is a `.cbz`, `.zip`, or `.pdf` container via extension or file magic bytes.
pub fn is_supported_container_path(path: &Path) -> Option<ContainerFormatKind> {
    if let Some(ext) = path.extension().and_then(|e| e.to_str())
        && let Some(kind) = container_kind_from_extension(ext)
    {
        return Some(kind);
    }
    if path.is_file()
        && let Ok(mut f) = std::fs::File::open(path)
    {
        let mut hdr = [0u8; 16];
        if let Ok(n) = f.read(&mut hdr) {
            return sniff_container_from_magic(&hdr[..n]);
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormatFamily {
    StandardRaster,
    ModernContainer,
    VectorOrLayered,
    HdrOrTechnical,
    CameraRaw,
}

#[derive(Debug, Clone, Copy)]
pub struct ImageFormatSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub family: FormatFamily,
    pub extensions: &'static [&'static str],
    pub mime_types: &'static [&'static str],
}

pub const SUPPORTED_IMAGE_SPECS: &[ImageFormatSpec] = &[
    // 1. Standard & Web/Mobile Raster
    ImageFormatSpec {
        id: "png",
        label: "PNG / APNG",
        family: FormatFamily::StandardRaster,
        extensions: &["png", "apng"],
        mime_types: &["image/png", "image/apng"],
    },
    ImageFormatSpec {
        id: "jpeg",
        label: "JPEG",
        family: FormatFamily::StandardRaster,
        extensions: &["jpg", "jpeg", "jpe", "jfif"],
        mime_types: &["image/jpeg"],
    },
    ImageFormatSpec {
        id: "webp",
        label: "WebP",
        family: FormatFamily::StandardRaster,
        extensions: &["webp"],
        mime_types: &["image/webp"],
    },
    ImageFormatSpec {
        id: "gif",
        label: "GIF",
        family: FormatFamily::StandardRaster,
        extensions: &["gif"],
        mime_types: &["image/gif"],
    },
    ImageFormatSpec {
        id: "bmp",
        label: "BMP",
        family: FormatFamily::StandardRaster,
        extensions: &["bmp", "dib"],
        mime_types: &["image/bmp"],
    },
    // 2. Modern High-Efficiency Containers (HEIC / HEIF / AVIF / JPEG XL / JPEG 2000)
    ImageFormatSpec {
        id: "heic",
        label: "HEIC / HEIF",
        family: FormatFamily::ModernContainer,
        extensions: &["heic", "heif", "hif"],
        mime_types: &[
            "image/heic",
            "image/heif",
            "image/heic-sequence",
            "image/heif-sequence",
        ],
    },
    ImageFormatSpec {
        id: "avif",
        label: "AVIF",
        family: FormatFamily::ModernContainer,
        extensions: &["avif"],
        mime_types: &["image/avif"],
    },
    ImageFormatSpec {
        id: "jxl",
        label: "JPEG XL",
        family: FormatFamily::ModernContainer,
        extensions: &["jxl"],
        mime_types: &["image/jxl"],
    },
    ImageFormatSpec {
        id: "jp2",
        label: "JPEG 2000",
        family: FormatFamily::ModernContainer,
        extensions: &["jp2", "j2k", "jpx", "jpf"],
        mime_types: &["image/jp2", "image/x-jp2", "image/jpx", "image/jpm"],
    },
    // 3. Vector & Layered Formats
    ImageFormatSpec {
        id: "svg",
        label: "SVG / SVGZ",
        family: FormatFamily::VectorOrLayered,
        extensions: &["svg", "svgz"],
        mime_types: &["image/svg+xml", "image/svg+xml-compressed"],
    },
    ImageFormatSpec {
        id: "psd",
        label: "Adobe Photoshop (PSD)",
        family: FormatFamily::VectorOrLayered,
        extensions: &["psd"],
        mime_types: &["image/vnd.adobe.photoshop"],
    },
    // 4. HDR, Icons & Technical Raster
    ImageFormatSpec {
        id: "tiff",
        label: "TIFF",
        family: FormatFamily::HdrOrTechnical,
        extensions: &["tif", "tiff"],
        mime_types: &["image/tiff"],
    },
    ImageFormatSpec {
        id: "qoi",
        label: "Quite OK Image (QOI)",
        family: FormatFamily::HdrOrTechnical,
        extensions: &["qoi"],
        mime_types: &["image/qoi"],
    },
    ImageFormatSpec {
        id: "tga",
        label: "Truevision TGA",
        family: FormatFamily::HdrOrTechnical,
        extensions: &["tga"],
        mime_types: &["image/x-tga"],
    },
    ImageFormatSpec {
        id: "ico",
        label: "ICO / CUR / ICNS",
        family: FormatFamily::HdrOrTechnical,
        extensions: &["ico", "cur", "icns"],
        mime_types: &[
            "image/vnd.microsoft.icon",
            "image/x-win-bitmap",
            "image/x-icns",
        ],
    },
    ImageFormatSpec {
        id: "pnm",
        label: "Portable AnyMap (PNM/PPM/PGM/PBM/PAM)",
        family: FormatFamily::HdrOrTechnical,
        extensions: &["pnm", "ppm", "pgm", "pbm", "pam"],
        mime_types: &[
            "image/x-portable-anymap",
            "image/x-portable-bitmap",
            "image/x-portable-graymap",
            "image/x-portable-pixmap",
        ],
    },
    ImageFormatSpec {
        id: "exr",
        label: "OpenEXR",
        family: FormatFamily::HdrOrTechnical,
        extensions: &["exr"],
        mime_types: &["image/x-exr"],
    },
    ImageFormatSpec {
        id: "hdr",
        label: "Radiance HDR",
        family: FormatFamily::HdrOrTechnical,
        extensions: &["hdr"],
        mime_types: &["image/vnd.radiance", "image/x-hdr"],
    },
    ImageFormatSpec {
        id: "ff",
        label: "Farbfeld",
        family: FormatFamily::HdrOrTechnical,
        extensions: &["ff"],
        mime_types: &["image/x-farbfeld"],
    },
    ImageFormatSpec {
        id: "dds",
        label: "DirectDraw Surface (DDS)",
        family: FormatFamily::HdrOrTechnical,
        extensions: &["dds"],
        mime_types: &["image/vnd.ms-dds"],
    },
    // 5. Camera RAW Formats
    ImageFormatSpec {
        id: "raw",
        label: "Camera RAW",
        family: FormatFamily::CameraRaw,
        extensions: &[
            "dng", "cr2", "cr3", "nef", "nrw", "arw", "srf", "sr2", "raf", "orf", "rw2", "pef",
            "erf", "kdc", "dcr", "mos", "mef", "iiq", "3fr", "fff", "srw", "rwl", "raw",
        ],
        mime_types: &[
            "image/x-adobe-dng",
            "image/x-canon-cr2",
            "image/x-canon-cr3",
            "image/x-nikon-nef",
            "image/x-sony-arw",
            "image/x-fuji-raf",
            "image/x-olympus-orf",
            "image/x-panasonic-rw2",
            "image/x-pentax-pef",
            "image/x-dcraw",
        ],
    },
];

/// Fast, allocation-free check for whether an ASCII file extension is a supported image format.
pub fn is_supported_image_extension(ext: &str) -> bool {
    format_id_from_extension(ext).is_some()
}

/// Fast `OsStr` filename check used directly by `comp-dir-scan` (`0` syscalls).
pub fn is_supported_image_filename(file_name: &OsStr) -> bool {
    let Some(ext) = Path::new(file_name).extension().and_then(|e| e.to_str()) else {
        return false;
    };
    is_supported_image_extension(ext)
}

/// Map a case-insensitive extension to its canonical format ID (`"png"`, `"jpeg"`, `"heic"`, ...).
pub fn format_id_from_extension(ext: &str) -> Option<&'static str> {
    for spec in SUPPORTED_IMAGE_SPECS {
        for &candidate in spec.extensions {
            if ext.eq_ignore_ascii_case(candidate) {
                if spec.id == "heic" && ext.eq_ignore_ascii_case("heif") {
                    return Some("heif");
                }
                if spec.id == "ico" {
                    if ext.eq_ignore_ascii_case("cur") {
                        return Some("cur");
                    }
                    if ext.eq_ignore_ascii_case("icns") {
                        return Some("icns");
                    }
                }
                return Some(spec.id);
            }
        }
    }
    None
}

/// Sniff canonical format ID from the first `<= 64` magic bytes of a file (handles misnamed
/// or extensionless files, including ISO-BMFF `ftyp` brands for `heic`, `heif`, `avif`, `cr3`).
pub fn sniff_format_from_magic(hdr: &[u8]) -> Option<&'static str> {
    if hdr.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("png");
    }
    if hdr.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("jpeg");
    }
    if hdr.starts_with(b"GIF87a") || hdr.starts_with(b"GIF89a") {
        return Some("gif");
    }
    if hdr.len() >= 12 && &hdr[0..4] == b"RIFF" && &hdr[8..12] == b"WEBP" {
        return Some("webp");
    }
    if hdr.starts_with(b"BM") {
        return Some("bmp");
    }
    if hdr.starts_with(b"II\x2a\x00") || hdr.starts_with(b"MM\x00\x2a") {
        return Some("tiff");
    }
    if hdr.starts_with(b"qoif") {
        return Some("qoi");
    }
    if hdr.starts_with(b"\x76\x2f\x31\x01") {
        return Some("exr");
    }
    if hdr.starts_with(b"#?RADIANCE") || hdr.starts_with(b"#?RGBE") {
        return Some("hdr");
    }
    if hdr.starts_with(b"farbfeld") {
        return Some("ff");
    }
    if hdr.starts_with(b"DDS ") {
        return Some("dds");
    }
    if hdr.starts_with(b"8BPS") {
        return Some("psd");
    }
    if hdr.starts_with(b"icns") {
        return Some("icns");
    }
    if hdr.starts_with(&[0x00, 0x00, 0x01, 0x00]) {
        return Some("ico");
    }
    if hdr.starts_with(&[0x00, 0x00, 0x02, 0x00]) {
        return Some("cur");
    }
    if hdr.starts_with(&[0xFF, 0x0A]) || hdr.starts_with(b"\x00\x00\x00\x0cJXL \x0d\x0a\x87\x0a") {
        return Some("jxl");
    }
    if hdr.starts_with(b"\x00\x00\x00\x0cjP  \x0d\x0a\x87\x0a")
        || hdr.starts_with(&[0xFF, 0x4F, 0xFF, 0x51])
    {
        return Some("jp2");
    }
    if hdr.starts_with(&[0x1F, 0x8B]) {
        return Some("svgz");
    }

    // ISO Base Media File Format (`ftyp` box at offset 4..8): HEIC / HEIF / AVIF / CR3
    if hdr.len() >= 12 && &hdr[4..8] == b"ftyp" {
        let major = &hdr[8..12];
        match major {
            b"heic" | b"heix" | b"heim" | b"heis" => return Some("heic"),
            b"mif1" | b"msf1" | b"hevc" | b"hevx" => return Some("heif"),
            b"avif" | b"avis" | b"MA1B" | b"MA1A" => return Some("avif"),
            b"crx " => return Some("raw"),
            _ => {}
        }
        // Check compatible brands in bytes 16..min(hdr.len(), 64)
        let end = hdr.len().min(64);
        let mut off = 16usize;
        while off + 4 <= end {
            match &hdr[off..off + 4] {
                b"heic" | b"heix" => return Some("heic"),
                b"mif1" | b"hevc" => return Some("heif"),
                b"avif" | b"avis" => return Some("avif"),
                _ => {}
            }
            off += 4;
        }
    }

    // XML / SVG text prefix
    let trimmed = hdr
        .strip_prefix(&[0xEF, 0xBB, 0xBF])
        .unwrap_or(hdr)
        .iter()
        .copied()
        .skip_while(|b| b.is_ascii_whitespace())
        .take(48)
        .collect::<Vec<u8>>();
    if trimmed.starts_with(b"<svg")
        || (trimmed.starts_with(b"<?xml") && contains_subslice(hdr, b"<svg"))
    {
        return Some("svg");
    }

    None
}

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|w| w.eq_ignore_ascii_case(needle))
}

/// Return all supported image extensions in canonical order.
pub fn all_supported_extensions() -> Vec<&'static str> {
    let mut out = Vec::new();
    for spec in SUPPORTED_IMAGE_SPECS {
        out.extend_from_slice(spec.extensions);
    }
    out
}

/// Return all supported Viewer extensions including `.cbz`, `.zip`, and `.pdf` containers.
pub fn all_supported_viewer_extensions() -> Vec<&'static str> {
    let mut out = all_supported_extensions();
    for spec in SUPPORTED_CONTAINER_SPECS {
        out.extend_from_slice(spec.extensions);
    }
    out
}

/// Return grouped `(filter_label, extensions)` pairs for native Open Image/Document dialogs.
pub fn viewer_dialog_filter_groups() -> Vec<(&'static str, Vec<&'static str>)> {
    let by_family = |fam: FormatFamily| -> Vec<&'static str> {
        let mut v = Vec::new();
        for spec in SUPPORTED_IMAGE_SPECS {
            if spec.family == fam {
                v.extend_from_slice(spec.extensions);
            }
        }
        v
    };

    let mut common = by_family(FormatFamily::StandardRaster);
    common.extend(by_family(FormatFamily::ModernContainer));
    let mut containers = Vec::new();
    for spec in SUPPORTED_CONTAINER_SPECS {
        containers.extend_from_slice(spec.extensions);
    }

    vec![
        (
            "All Supported Images & Documents",
            all_supported_viewer_extensions(),
        ),
        ("All Supported Images", all_supported_extensions()),
        ("Comics, Archives & PDF (CBZ, ZIP, PDF)", containers),
        (
            "Photos & Modern Formats (JPEG, PNG, WebP, HEIC, AVIF, JXL)",
            common,
        ),
        (
            "Vector & Layered (SVG, PSD)",
            by_family(FormatFamily::VectorOrLayered),
        ),
        (
            "HDR, Icons & Technical (TIFF, EXR, HDR, QOI, TGA, ICO)",
            by_family(FormatFamily::HdrOrTechnical),
        ),
        ("Camera RAW", by_family(FormatFamily::CameraRaw)),
    ]
}

/// Return all registered XDG MIME types for `.desktop` installation (semicolon-terminated).
pub fn viewer_desktop_mime_string() -> String {
    let mut mimes = Vec::new();
    for spec in SUPPORTED_IMAGE_SPECS {
        for &m in spec.mime_types {
            if !mimes.contains(&m) {
                mimes.push(m);
            }
        }
    }
    for spec in SUPPORTED_CONTAINER_SPECS {
        for &m in spec.mime_types {
            if !mimes.contains(&m) {
                mimes.push(m);
            }
        }
    }
    let mut joined = mimes.join(";");
    joined.push(';');
    joined
}
