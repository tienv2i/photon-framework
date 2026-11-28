//! Built-in `egui` fonts + OS System Font Provider (`fontique`: Linux fontconfig,
//! Windows DirectWrite) and non-blocking platform-preferred UI font family selection.
//!
//! Never spawns threads on import; font enumeration runs off the main thread only when
//! a GUI host explicitly calls [`FontManager::sync`], keeping first-frame latency fast.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use egui::{Context, FontFamily};
use serde::{Deserialize, Serialize};

use crate::dpi::DesktopEnvironment;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FontChoice {
    /// Preferred OS UI font (`Adwaita Sans`/`Cantarell` on GNOME, `Noto Sans` on KDE Plasma,
    /// `Segoe UI` on Windows) resolved asynchronously off the render thread.
    #[default]
    SystemUi,
    /// Built-in `egui` proportional font (`Ubuntu-Light`) + OS missing-glyph fallback.
    BuiltinSans,
    Cantarell,
    NotoSans,
    SegoeUi,
    DejaVuSans,
    Monospace,
}

impl FontChoice {
    pub const ALL: [Self; 7] = [
        Self::SystemUi,
        Self::BuiltinSans,
        Self::Cantarell,
        Self::NotoSans,
        Self::SegoeUi,
        Self::DejaVuSans,
        Self::Monospace,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::SystemUi => "System UI",
            Self::BuiltinSans => "Built-in Sans",
            Self::Cantarell => "Cantarell (GNOME)",
            Self::NotoSans => "Noto Sans (KDE)",
            Self::SegoeUi => "Segoe UI (Windows)",
            Self::DejaVuSans => "DejaVu Sans",
            Self::Monospace => "Monospace",
        }
    }

    pub fn candidate_families(self, desktop: DesktopEnvironment) -> &'static [&'static str] {
        match self {
            Self::SystemUi => match desktop {
                DesktopEnvironment::Gnome => &[
                    "Adwaita Sans",
                    "Cantarell",
                    "Inter",
                    "Noto Sans",
                    "DejaVu Sans",
                ],
                DesktopEnvironment::KdePlasma => &["Noto Sans", "Inter", "DejaVu Sans"],
                DesktopEnvironment::Windows => &["Segoe UI", "Arial", "Tahoma"],
                DesktopEnvironment::Other => {
                    &["Inter", "Noto Sans", "Cantarell", "Segoe UI", "DejaVu Sans"]
                }
            },
            Self::BuiltinSans => &[],
            Self::Cantarell => &["Cantarell", "Adwaita Sans", "Noto Sans"],
            Self::NotoSans => &["Noto Sans", "DejaVu Sans"],
            Self::SegoeUi => &["Segoe UI", "Noto Sans", "DejaVu Sans"],
            Self::DejaVuSans => &["DejaVu Sans", "Noto Sans"],
            Self::Monospace => &[
                "JetBrains Mono",
                "Adwaita Mono",
                "Noto Sans Mono",
                "Cascadia Mono",
                "Consolas",
                "DejaVu Sans Mono",
            ],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveFontInfo {
    pub choice: FontChoice,
    pub resolved_family_label: String,
    pub system_fallback_active: bool,
    #[serde(skip)]
    pub egui_family: FontFamily,
}

impl Default for ActiveFontInfo {
    fn default() -> Self {
        Self {
            choice: FontChoice::BuiltinSans,
            resolved_family_label: "Built-in Sans".to_owned(),
            system_fallback_active: false,
            egui_family: FontFamily::Proportional,
        }
    }
}

#[cfg(feature = "system-fonts")]
struct PendingFontLoad {
    choice: FontChoice,
    insert: Option<egui::epaint::text::FontInsert>,
    info: ActiveFontInfo,
}

pub struct FontManager {
    provider_installed: bool,
    enable_system_fonts: bool,
    resolved_cache: HashMap<FontChoice, ActiveFontInfo>,
    in_flight: Option<FontChoice>,
    #[cfg(feature = "system-fonts")]
    ready_slot: Arc<Mutex<Option<PendingFontLoad>>>,
}

impl FontManager {
    /// Construct a `FontManager`. Does not touch OS fonts until [`Self::sync`] is called.
    pub fn new(enable_system_fonts: bool) -> Self {
        Self {
            provider_installed: false,
            enable_system_fonts,
            resolved_cache: HashMap::new(),
            in_flight: None,
            #[cfg(feature = "system-fonts")]
            ready_slot: Arc::new(Mutex::new(None)),
        }
    }

    pub fn sync(
        &mut self,
        ctx: &Context,
        desktop: DesktopEnvironment,
        choice: FontChoice,
    ) -> ActiveFontInfo {
        #[cfg(feature = "system-fonts")]
        if self.enable_system_fonts && !self.provider_installed {
            ctx.add_font_provider(Arc::new(
                egui_system_font_provider::SystemFontProvider::new(),
            ));
            self.provider_installed = true;
        }

        // Drain any completed off-thread primary font resolution
        #[cfg(feature = "system-fonts")]
        if let Ok(mut guard) = self.ready_slot.lock()
            && let Some(done) = guard.take()
        {
            if let Some(insert) = done.insert {
                ctx.add_font(insert);
            }
            if self.in_flight == Some(done.choice) {
                self.in_flight = None;
            }
            self.resolved_cache.insert(done.choice, done.info);
        }

        if let Some(cached) = self.resolved_cache.get(&choice) {
            return cached.clone();
        }

        if choice == FontChoice::BuiltinSans || !self.enable_system_fonts {
            let _ = desktop;
            let info = ActiveFontInfo {
                choice,
                resolved_family_label: "Built-in Sans".to_owned(),
                system_fallback_active: self.provider_installed,
                egui_family: FontFamily::Proportional,
            };
            self.resolved_cache.insert(choice, info.clone());
            return info;
        }

        #[cfg(feature = "system-fonts")]
        if self.in_flight != Some(choice) {
            self.in_flight = Some(choice);
            let slot = self.ready_slot.clone();
            let ctx_wake = ctx.clone();
            let provider_installed = self.provider_installed;
            let _ = std::thread::Builder::new()
                .name("photon-primary-font".to_owned())
                .spawn(move || {
                    let loaded = resolve_os_font_blocking(desktop, choice, provider_installed);
                    if let Ok(mut guard) = slot.lock() {
                        *guard = Some(loaded);
                    }
                    ctx_wake.request_repaint();
                });
        }

        // Return immediate built-in fallback for Frame 1 while background lookup completes!
        ActiveFontInfo {
            choice,
            resolved_family_label: if choice == FontChoice::Monospace {
                "Built-in Monospace".to_owned()
            } else {
                "Built-in Sans (Loading System Font)".to_owned()
            },
            system_fallback_active: self.provider_installed,
            egui_family: if choice == FontChoice::Monospace {
                FontFamily::Monospace
            } else {
                FontFamily::Proportional
            },
        }
    }
}

#[cfg(feature = "system-fonts")]
fn resolve_os_font_blocking(
    desktop: DesktopEnvironment,
    choice: FontChoice,
    system_fallback_active: bool,
) -> PendingFontLoad {
    use egui::epaint::text::{FontData, FontInsert, FontPriority, InsertFontFamily};
    use fontique::{
        Collection, CollectionOptions, QueryFamily, QueryStatus, SourceCache, SourceCacheOptions,
    };

    let mut collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: true,
    });
    let mut source_cache = SourceCache::new(SourceCacheOptions::default());

    for &candidate in choice.candidate_families(desktop) {
        if collection.family_id(candidate).is_none() {
            continue;
        }
        let mut found = None;
        let mut query = collection.query(&mut source_cache);
        query.set_families([QueryFamily::Named(candidate)]);
        query.matches_with(|font| {
            found = Some(font.clone());
            QueryStatus::Stop
        });

        if let Some(font) = found {
            let egui_family_name: Arc<str> = Arc::from(format!("os-{candidate}"));
            let egui_family = FontFamily::Name(egui_family_name);
            let (blob, _) = font.blob.into_raw_parts();
            let insert = FontInsert {
                name: format!("primary:{candidate}:{}", font.index),
                data: FontData::from_blob(blob, font.index),
                families: vec![InsertFontFamily {
                    family: egui_family.clone(),
                    priority: FontPriority::Highest,
                }],
            };
            return PendingFontLoad {
                choice,
                insert: Some(insert),
                info: ActiveFontInfo {
                    choice,
                    resolved_family_label: candidate.to_owned(),
                    system_fallback_active,
                    egui_family,
                },
            };
        }
    }

    let fallback_family = if choice == FontChoice::Monospace {
        FontFamily::Monospace
    } else {
        FontFamily::Proportional
    };
    PendingFontLoad {
        choice,
        insert: None,
        info: ActiveFontInfo {
            choice,
            resolved_family_label: if choice == FontChoice::Monospace {
                "Built-in Monospace".to_owned()
            } else {
                "Built-in Sans (Fallback)".to_owned()
            },
            system_fallback_active,
            egui_family: fallback_family,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_font_manager_runs_without_spawning_system_scan() {
        let ctx = Context::default();
        let mut mgr = FontManager::new(false);
        let info = mgr.sync(&ctx, DesktopEnvironment::Gnome, FontChoice::SystemUi);
        assert_eq!(info.egui_family, FontFamily::Proportional);
        assert!(!info.system_fallback_active);
    }

    #[test]
    fn platform_font_candidates_prioritize_native_desktop_families() {
        assert_eq!(
            FontChoice::SystemUi.candidate_families(DesktopEnvironment::Gnome)[0],
            "Adwaita Sans"
        );
        assert_eq!(
            FontChoice::SystemUi.candidate_families(DesktopEnvironment::KdePlasma)[0],
            "Noto Sans"
        );
        assert_eq!(
            FontChoice::SystemUi.candidate_families(DesktopEnvironment::Windows)[0],
            "Segoe UI"
        );
    }
}
