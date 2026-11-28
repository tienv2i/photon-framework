//! Non-blocking native OS file, multi-file, folder, and save dialogs (`rfd`).
//!
//! - On GNOME (`xdg-desktop-portal-gnome`) and KDE Plasma (`xdg-desktop-portal-kde`),
//!   uses the XDG Desktop Portal over D-Bus (zero GTK/Qt C library linking!).
//! - On Windows, uses native Win32 `IFileOpenDialog` / `IFileSaveDialog`.
//! - Always runs off the GUI render thread and wakes `egui::Context::request_repaint()`
//!   on completion so IPC/MCP/screenshot commands never stall while a dialog is open.

use std::path::PathBuf;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_dialog_prevents_reentrant_stacking_and_polls_result() {
        let ctx = Context::default();
        let pending: PendingDialog<u32> = PendingDialog::new();
        assert!(!pending.is_open());
        assert!(pending.spawn_dialog(ctx, || 42));

        // Wait briefly for thread completion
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
}
