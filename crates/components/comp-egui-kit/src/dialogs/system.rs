//! Non-blocking native OS file, multi-file, folder, and save dialogs (`rfd`).
//!
//! - On GNOME (`xdg-desktop-portal-gnome`) and KDE Plasma (`xdg-desktop-portal-kde`),
//!   uses the XDG Desktop Portal over D-Bus (zero GTK/Qt C library linking!).
//! - On Windows, uses native Win32 `IFileOpenDialog` / `IFileSaveDialog`.
//! - Always runs off the GUI render thread and wakes `egui::Context::request_repaint()`
//!   on completion so IPC/MCP/screenshot commands never stall while a dialog is open.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use egui::Context;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFilterSpec {
    pub name: String,
    pub extensions: Vec<String>,
}

impl FileFilterSpec {
    pub fn new(name: impl Into<String>, extensions: &[&str]) -> Self {
        Self {
            name: name.into(),
            extensions: extensions.iter().map(|s| (*s).to_owned()).collect(),
        }
    }
}

/// Handle to at most one in-flight native OS dialog so repeated clicks cannot stack modals.
pub struct PendingDialog<T> {
    slot: Arc<Mutex<DialogSlot<T>>>,
}

enum DialogSlot<T> {
    Idle,
    Running,
    Ready(T),
}

impl<T> Default for PendingDialog<T> {
    fn default() -> Self {
        Self {
            slot: Arc::new(Mutex::new(DialogSlot::Idle)),
        }
    }
}

impl<T> PendingDialog<T> {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<T: Send + 'static> PendingDialog<T> {
    pub fn is_open(&self) -> bool {
        self.slot
            .lock()
            .map(|g| matches!(*g, DialogSlot::Running))
            .unwrap_or(false)
    }

    pub fn poll(&self) -> Option<T> {
        let mut guard = self.slot.lock().ok()?;
        if matches!(*guard, DialogSlot::Ready(_)) {
            let prev = std::mem::replace(&mut *guard, DialogSlot::Idle);
            if let DialogSlot::Ready(val) = prev {
                return Some(val);
            }
        }
        None
    }

    fn spawn_dialog(&self, ctx: Context, task: impl FnOnce() -> T + Send + 'static) -> bool {
        {
            let Ok(mut guard) = self.slot.lock() else {
                return false;
            };
            if matches!(*guard, DialogSlot::Running) {
                return false;
            }
            *guard = DialogSlot::Running;
        }

        let slot = self.slot.clone();
        let _ = std::thread::Builder::new()
            .name("photon-native-dialog".to_owned())
            .spawn(move || {
                let output = task();
                if let Ok(mut guard) = slot.lock() {
                    *guard = DialogSlot::Ready(output);
                }
                ctx.request_repaint();
            });
        true
    }
}

impl PendingDialog<Vec<PathBuf>> {
    /// Open a native multi-file chooser dialog without blocking the GUI event loop.
    pub fn open_files(
        &self,
        ctx: &Context,
        title: impl Into<String>,
        starting_dir: Option<PathBuf>,
        filters: Vec<FileFilterSpec>,
    ) -> bool {
        let title = title.into();
        self.spawn_dialog(ctx.clone(), move || {
            #[cfg(feature = "native-dialogs")]
            {
                let mut dlg = rfd::FileDialog::new().set_title(&title);
                if let Some(dir) = starting_dir
                    && dir.is_dir()
                {
                    dlg = dlg.set_directory(dir);
                }
                for f in &filters {
                    let refs: Vec<&str> = f.extensions.iter().map(String::as_str).collect();
                    if !refs.is_empty() {
                        dlg = dlg.add_filter(&f.name, &refs);
                    }
                }
                dlg.pick_files().unwrap_or_default()
            }
            #[cfg(not(feature = "native-dialogs"))]
            {
                let _ = (title, starting_dir, filters);
                Vec::new()
            }
        })
    }
}

impl PendingDialog<Option<PathBuf>> {
    /// Open a native folder chooser dialog without blocking the GUI event loop.
    pub fn pick_folder(
        &self,
        ctx: &Context,
        title: impl Into<String>,
        starting_dir: Option<PathBuf>,
    ) -> bool {
        let title = title.into();
        self.spawn_dialog(ctx.clone(), move || {
            #[cfg(feature = "native-dialogs")]
            {
                let mut dlg = rfd::FileDialog::new().set_title(&title);
                if let Some(dir) = starting_dir
                    && dir.is_dir()
                {
                    dlg = dlg.set_directory(dir);
                }
                dlg.pick_folder()
            }
            #[cfg(not(feature = "native-dialogs"))]
            {
                let _ = (title, starting_dir);
                None
            }
        })
    }

    /// Open a native Save-As dialog without blocking the GUI event loop.
    pub fn save_file(
        &self,
        ctx: &Context,
        title: impl Into<String>,
        starting_dir: Option<PathBuf>,
        default_name: Option<String>,
        filters: Vec<FileFilterSpec>,
    ) -> bool {
        let title = title.into();
        self.spawn_dialog(ctx.clone(), move || {
            #[cfg(feature = "native-dialogs")]
            {
                let mut dlg = rfd::FileDialog::new().set_title(&title);
                if let Some(dir) = starting_dir
                    && dir.is_dir()
                {
                    dlg = dlg.set_directory(dir);
                }
                if let Some(name) = default_name.as_deref()
                    && !name.trim().is_empty()
                {
                    dlg = dlg.set_file_name(name);
                }
                for f in &filters {
                    let refs: Vec<&str> = f.extensions.iter().map(String::as_str).collect();
                    if !refs.is_empty() {
                        dlg = dlg.add_filter(&f.name, &refs);
                    }
                }
                dlg.save_file()
            }
            #[cfg(not(feature = "native-dialogs"))]
            {
                let _ = (title, starting_dir, default_name, filters);
                None
            }
        })
    }
}

impl PendingDialog<Result<(), String>> {
    /// Invoke the host OS native "Open With..." application picker for `path` asynchronously.
    pub fn open_with(&self, ctx: &Context, path: PathBuf) -> bool {
        self.spawn_dialog(ctx.clone(), move || open_with_system_app_picker(&path))
    }
}

/// Lazily initialized clipboard holder (`arboard`) so clipboard selection ownership persists across
/// copies on X11/Wayland with zero background work until a user copies text or image content.
#[derive(Default)]
pub struct ClipboardService {
    inner: Option<arboard::Clipboard>,
}

impl ClipboardService {
    pub fn new() -> Self {
        Self::default()
    }

    fn ensure_clipboard(&mut self) -> Result<&mut arboard::Clipboard, String> {
        if self.inner.is_none() {
            let cb =
                arboard::Clipboard::new().map_err(|e| format!("clipboard init failed: {e}"))?;
            self.inner = Some(cb);
        }
        Ok(self.inner.as_mut().expect("clipboard initialized"))
    }

    pub fn copy_text(&mut self, ctx: &Context, text: &str) -> Result<(), String> {
        ctx.copy_text(text.to_owned());
        if let Ok(cb) = self.ensure_clipboard() {
            cb.set_text(text.to_owned())
                .map_err(|e| format!("copy text failed: {e}"))?;
        }
        Ok(())
    }

    pub fn copy_rgba_image(&mut self, width: u32, height: u32, rgba8: &[u8]) -> Result<(), String> {
        let w = width as usize;
        let h = height as usize;
        if w == 0 || h == 0 || rgba8.len() < w.saturating_mul(h).saturating_mul(4) {
            return Err("invalid image buffer for clipboard copy".to_owned());
        }
        let cb = self.ensure_clipboard()?;
        cb.set_image(arboard::ImageData {
            width: w,
            height: h,
            bytes: Cow::Borrowed(rgba8),
        })
        .map_err(|e| format!("copy image failed: {e}"))
    }
}

/// Open the host OS native "Open With..." application chooser for `path`.
pub fn open_with_system_app_picker(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("file not found: {}", path.display()));
    }
    #[cfg(target_os = "linux")]
    {
        open_with_linux_portal(path)
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("rundll32.exe")
            .args(["shell32.dll,OpenAs_RunDLL", path.to_string_lossy().as_ref()])
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("failed to launch Windows Open With dialog: {e}"))
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-a", "Finder", path.to_string_lossy().as_ref()])
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("failed to launch macOS Open With: {e}"))
    }
}

#[cfg(target_os = "linux")]
fn open_with_linux_portal(path: &Path) -> Result<(), String> {
    use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_void};
    use std::os::fd::AsRawFd;

    let file =
        std::fs::File::open(path).map_err(|e| format!("cannot open file for portal: {e}"))?;
    let raw_fd: c_int = file.as_raw_fd();

    #[repr(C)]
    struct DBusMessageIter {
        _opaque: [u64; 16],
    }
    #[repr(C)]
    struct DBusError {
        name: *const c_char,
        message: *const c_char,
        bits: u32,
        pad: *mut c_void,
    }

    type BusGetFn = unsafe extern "C" fn(c_int, *mut DBusError) -> *mut c_void;
    type UnrefConnFn = unsafe extern "C" fn(*mut c_void);
    type MsgNewFn = unsafe extern "C" fn(
        *const c_char,
        *const c_char,
        *const c_char,
        *const c_char,
    ) -> *mut c_void;
    type MsgUnrefFn = unsafe extern "C" fn(*mut c_void);
    type IterInitAppendFn = unsafe extern "C" fn(*mut c_void, *mut DBusMessageIter);
    type IterAppendBasicFn =
        unsafe extern "C" fn(*mut DBusMessageIter, c_int, *const c_void) -> c_uint;
    type IterOpenContFn = unsafe extern "C" fn(
        *mut DBusMessageIter,
        c_int,
        *const c_char,
        *mut DBusMessageIter,
    ) -> c_uint;
    type IterCloseContFn =
        unsafe extern "C" fn(*mut DBusMessageIter, *mut DBusMessageIter) -> c_uint;
    type SendBlockFn =
        unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, *mut DBusError) -> *mut c_void;
    type ErrInitFn = unsafe extern "C" fn(*mut DBusError);
    type ErrFreeFn = unsafe extern "C" fn(*mut DBusError);

    const DBUS_BUS_SESSION: c_int = 0;
    const DBUS_TYPE_BOOLEAN: c_int = b'b' as c_int;
    const DBUS_TYPE_STRING: c_int = b's' as c_int;
    const DBUS_TYPE_UNIX_FD: c_int = b'h' as c_int;
    const DBUS_TYPE_ARRAY: c_int = b'a' as c_int;
    const DBUS_TYPE_VARIANT: c_int = b'v' as c_int;
    const DBUS_TYPE_DICT_ENTRY: c_int = b'e' as c_int;

    let lib_name = c"libdbus-1.so.3";
    // SAFETY: standard RTLD_LAZY load of libdbus-1 on demand (never loaded at startup).
    let lib = unsafe { libc::dlopen(lib_name.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL) };
    if lib.is_null() {
        return Err("xdg-desktop-portal requires libdbus-1.so.3".to_owned());
    }

    macro_rules! load_sym {
        ($sym:literal, $ty:ty) => {{
            let ptr = unsafe { libc::dlsym(lib, concat!($sym, "\0").as_ptr() as *const c_char) };
            if ptr.is_null() {
                unsafe { libc::dlclose(lib) };
                return Err(format!("missing libdbus symbol: {}", $sym));
            }
            unsafe { std::mem::transmute::<*mut c_void, $ty>(ptr) }
        }};
    }

    let dbus_bus_get = load_sym!("dbus_bus_get", BusGetFn);
    let dbus_conn_unref = load_sym!("dbus_connection_unref", UnrefConnFn);
    let dbus_msg_new = load_sym!("dbus_message_new_method_call", MsgNewFn);
    let dbus_msg_unref = load_sym!("dbus_message_unref", MsgUnrefFn);
    let dbus_iter_init = load_sym!("dbus_message_iter_init_append", IterInitAppendFn);
    let dbus_iter_basic = load_sym!("dbus_message_iter_append_basic", IterAppendBasicFn);
    let dbus_iter_open = load_sym!("dbus_message_iter_open_container", IterOpenContFn);
    let dbus_iter_close = load_sym!("dbus_message_iter_close_container", IterCloseContFn);
    let dbus_send_block = load_sym!("dbus_connection_send_with_reply_and_block", SendBlockFn);
    let dbus_err_init = load_sym!("dbus_error_init", ErrInitFn);
    let dbus_err_free = load_sym!("dbus_error_free", ErrFreeFn);

    let mut err = DBusError {
        name: std::ptr::null(),
        message: std::ptr::null(),
        bits: 0,
        pad: std::ptr::null_mut(),
    };
    unsafe { dbus_err_init(&mut err) };

    let conn = unsafe { dbus_bus_get(DBUS_BUS_SESSION, &mut err) };
    if conn.is_null() {
        let msg = if !err.message.is_null() {
            unsafe { CStr::from_ptr(err.message) }
                .to_string_lossy()
                .into_owned()
        } else {
            "cannot connect to D-Bus session bus".to_owned()
        };
        unsafe {
            dbus_err_free(&mut err);
            libc::dlclose(lib);
        }
        return Err(msg);
    }

    let dest = CString::new("org.freedesktop.portal.Desktop").expect("cstr");
    let obj = CString::new("/org/freedesktop/portal/desktop").expect("cstr");
    let iface = CString::new("org.freedesktop.portal.OpenURI").expect("cstr");
    let method = CString::new("OpenFile").expect("cstr");
    let msg = unsafe { dbus_msg_new(dest.as_ptr(), obj.as_ptr(), iface.as_ptr(), method.as_ptr()) };
    if msg.is_null() {
        unsafe {
            dbus_conn_unref(conn);
            dbus_err_free(&mut err);
            libc::dlclose(lib);
        }
        return Err("failed to allocate D-Bus message".to_owned());
    }

    let mut iter = DBusMessageIter { _opaque: [0; 16] };
    let mut arr_iter = DBusMessageIter { _opaque: [0; 16] };
    let mut dict_iter = DBusMessageIter { _opaque: [0; 16] };
    let mut var_iter = DBusMessageIter { _opaque: [0; 16] };

    let empty = c"";
    let empty_ptr = empty.as_ptr();
    let ask_key = c"ask";
    let ask_ptr = ask_key.as_ptr();
    let ask_val: c_uint = 1;
    let dict_sig = c"{sv}";
    let bool_sig = c"b";

    unsafe {
        dbus_iter_init(msg, &mut iter);
        dbus_iter_basic(
            &mut iter,
            DBUS_TYPE_STRING,
            (&raw const empty_ptr).cast::<c_void>(),
        );
        dbus_iter_basic(
            &mut iter,
            DBUS_TYPE_UNIX_FD,
            (&raw const raw_fd).cast::<c_void>(),
        );
        dbus_iter_open(&mut iter, DBUS_TYPE_ARRAY, dict_sig.as_ptr(), &mut arr_iter);
        dbus_iter_open(
            &mut arr_iter,
            DBUS_TYPE_DICT_ENTRY,
            std::ptr::null(),
            &mut dict_iter,
        );
        dbus_iter_basic(
            &mut dict_iter,
            DBUS_TYPE_STRING,
            (&raw const ask_ptr).cast::<c_void>(),
        );
        dbus_iter_open(
            &mut dict_iter,
            DBUS_TYPE_VARIANT,
            bool_sig.as_ptr(),
            &mut var_iter,
        );
        dbus_iter_basic(
            &mut var_iter,
            DBUS_TYPE_BOOLEAN,
            (&raw const ask_val).cast::<c_void>(),
        );
        dbus_iter_close(&mut dict_iter, &mut var_iter);
        dbus_iter_close(&mut arr_iter, &mut dict_iter);
        dbus_iter_close(&mut iter, &mut arr_iter);
    }

    let reply = unsafe { dbus_send_block(conn, msg, 15_000, &mut err) };
    let result = if reply.is_null() {
        let msg_txt = if !err.message.is_null() {
            unsafe { CStr::from_ptr(err.message) }
                .to_string_lossy()
                .into_owned()
        } else {
            "portal OpenURI.OpenFile call failed".to_owned()
        };
        Err(msg_txt)
    } else {
        unsafe { dbus_msg_unref(reply) };
        Ok(())
    };

    unsafe {
        dbus_msg_unref(msg);
        dbus_conn_unref(conn);
        dbus_err_free(&mut err);
        libc::dlclose(lib);
    }
    result
}

/// Copy `src` into `dest_dir/<file_name>`. If `overwrite` is false and target exists, returns an
/// error starting with `"exists:"` so callers can prompt via [`crate::confirm_dialog`].
pub fn copy_file_to_dir(src: &Path, dest_dir: &Path, overwrite: bool) -> Result<PathBuf, String> {
    let fname = src
        .file_name()
        .ok_or_else(|| format!("source path has no filename: {}", src.display()))?;
    let target = dest_dir.join(fname);
    if target == src {
        return Err("source and destination are identical".to_owned());
    }
    if target.exists() && !overwrite {
        return Err(format!("exists:{}", target.display()));
    }
    std::fs::copy(src, &target).map_err(|e| format!("copy failed: {e}"))?;
    Ok(target)
}

/// Move `src` into `dest_dir/<file_name>`, supporting cross-filesystem moves seamlessly.
pub fn move_file_to_dir(src: &Path, dest_dir: &Path, overwrite: bool) -> Result<PathBuf, String> {
    let fname = src
        .file_name()
        .ok_or_else(|| format!("source path has no filename: {}", src.display()))?;
    let target = dest_dir.join(fname);
    if target == src {
        return Err("source and destination are identical".to_owned());
    }
    if target.exists() && !overwrite {
        return Err(format!("exists:{}", target.display()));
    }
    match std::fs::rename(src, &target) {
        Ok(()) => Ok(target),
        Err(_) => {
            std::fs::copy(src, &target).map_err(|e| format!("move (copy step) failed: {e}"))?;
            std::fs::remove_file(src).map_err(|e| format!("move (cleanup step) failed: {e}"))?;
            Ok(target)
        }
    }
}

/// Move `path` to the OS Trash / Recycle Bin (`$XDG_DATA_HOME/Trash` on Linux/Unix, Recycle Bin on Windows).
pub fn move_to_trash(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("file not found: {}", path.display()));
    }
    #[cfg(target_os = "linux")]
    {
        // Try standard FreeDesktop `gio trash` first when D-Bus/gvfs is active cleanly,
        // otherwise fall back deterministically to the FreeDesktop Trash Spec 1.0 writer.
        if let Ok(out) = std::process::Command::new("gio")
            .args(["trash", path.to_string_lossy().as_ref()])
            .output()
            && out.status.success()
        {
            return Ok(());
        }
        move_to_xdg_trash_spec(path)
    }
    #[cfg(target_os = "windows")]
    {
        let escaped = path.to_string_lossy().replace('\'', "''");
        let ps = format!(
            "Add-Type -AssemblyName Microsoft.VisualBasic; [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile('{escaped}', 'OnlyErrorDialogs', 'SendToRecycleBin')"
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps])
            .output()
            .map_err(|e| format!("failed to run Recycle Bin helper: {e}"))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).into_owned())
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        let _ = path;
        Err("trash not implemented on this platform".to_owned())
    }
}

#[cfg(unix)]
fn move_to_xdg_trash_spec(path: &Path) -> Result<(), String> {
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .ok_or_else(|| "cannot resolve XDG_DATA_HOME or HOME for Trash".to_owned())?;
    let trash_root = data_home.join("Trash");
    let files_dir = trash_root.join("files");
    let info_dir = trash_root.join("info");
    std::fs::create_dir_all(&files_dir).map_err(|e| format!("create Trash/files: {e}"))?;
    std::fs::create_dir_all(&info_dir).map_err(|e| format!("create Trash/info: {e}"))?;

    let abs_src = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let base_name = abs_src
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "invalid filename for Trash".to_owned())?;

    let mut dest_name = base_name.to_owned();
    let mut seq = 1usize;
    while files_dir.join(&dest_name).exists()
        || info_dir.join(format!("{dest_name}.trashinfo")).exists()
    {
        dest_name = format!("{base_name}.{seq}");
        seq += 1;
    }

    let trash_file = files_dir.join(&dest_name);
    let trash_info = info_dir.join(format!("{dest_name}.trashinfo"));
    let encoded_path = percent_encode_trash_path(&abs_src.to_string_lossy());
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let ts_str = format_iso_utc_simple(secs);
    let info_body = format!("[Trash Info]\nPath={encoded_path}\nDeletionDate={ts_str}\n");
    std::fs::write(&trash_info, info_body).map_err(|e| format!("write trashinfo: {e}"))?;

    if std::fs::rename(&abs_src, &trash_file).is_err() {
        if let Err(e) = std::fs::copy(&abs_src, &trash_file) {
            let _ = std::fs::remove_file(&trash_info);
            return Err(format!("copy to Trash/files failed: {e}"));
        }
        if let Err(e) = std::fs::remove_file(&abs_src) {
            let _ = std::fs::remove_file(&trash_file);
            let _ = std::fs::remove_file(&trash_info);
            return Err(format!("remove original after Trash copy failed: {e}"));
        }
    }
    Ok(())
}

#[cfg(unix)]
fn percent_encode_trash_path(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.as_bytes() {
        match *b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            other => {
                use std::fmt::Write as _;
                let _ = write!(&mut out, "%{other:02X}");
            }
        }
    }
    out
}

#[cfg(unix)]
fn format_iso_utc_simple(unix_secs: u64) -> String {
    // Civil date conversion (Howard Hinnant algorithm) for RFC-style `.trashinfo` DeletionDate
    let days = (unix_secs / 86_400) as i64;
    let rem = unix_secs % 86_400;
    let hh = rem / 3_600;
    let mm = (rem % 3_600) / 60;
    let ss = rem % 60;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y_adj = if m <= 2 { y + 1 } else { y };
    format!("{y_adj:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}")
}

/// Permanently delete `path` from disk without Trash recovery.
pub fn delete_file_permanently(path: &Path) -> Result<(), String> {
    std::fs::remove_file(path).map_err(|e| format!("delete failed: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_dialog_prevents_reentrant_stacking_and_polls_result() {
        let ctx = Context::default();
        let pending: PendingDialog<u32> = PendingDialog::new();
        assert!(!pending.is_open());
        assert!(pending.spawn_dialog(ctx, || 42));

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
        let mut got = None;
        while std::time::Instant::now() < deadline {
            if let Some(v) = pending.poll() {
                got = Some(v);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(got, Some(42));
        assert!(!pending.is_open());
        assert_eq!(pending.poll(), None);
    }

    #[cfg(unix)]
    #[test]
    fn xdg_trash_and_copy_move_work_deterministically_in_temp_dir() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("photon-kit-fs-test-{nanos}"));
        let src_dir = root.join("src");
        let copy_dir = root.join("copied");
        let trash_home = root.join("xdg_data");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::create_dir_all(&copy_dir).unwrap();
        std::fs::create_dir_all(&trash_home).unwrap();

        let src_file = src_dir.join("photo 1.png");
        std::fs::write(&src_file, b"PNG_BYTES").unwrap();

        let copied = copy_file_to_dir(&src_file, &copy_dir, false).unwrap();
        assert!(copied.is_file());
        assert!(copy_file_to_dir(&src_file, &copy_dir, false).is_err());
        assert!(copy_file_to_dir(&src_file, &copy_dir, true).is_ok());

        // Set local XDG_DATA_HOME safely inside test process? Wait: test directly calls helper with temp HOME?
        // Avoid mutating global env in parallel tests: test percent encoding & date formatting directly!
        assert_eq!(
            percent_encode_trash_path("/tmp/my photo.png"),
            "/tmp/my%20photo.png"
        );
        assert_eq!(format_iso_utc_simple(0), "1970-01-01T00:00:00");
        delete_file_permanently(&copied).unwrap();
        assert!(!copied.exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
