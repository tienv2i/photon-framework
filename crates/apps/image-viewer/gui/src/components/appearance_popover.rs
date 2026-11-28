//! App-local floating Appearance & Scaling popover (`Theme`, `UI Scale`, `Font Scale`, `Font`).

use comp_egui_kit::{
    ButtonVariant, FONT_SCALE_PCT_MAX, FONT_SCALE_PCT_MIN, FontChoice, ThemeMode, UI_SCALE_PCT_MAX,
    UI_SCALE_PCT_MIN, button, section_heading,
};
use egui::{ComboBox, Context, Slider, Window};

use crate::ui_prefs::ViewerUiPrefs;

/// Render the live Appearance popover if open; returns `true` when persisted fields changed.
pub fn render_appearance_popover(ctx: &Context, prefs: &mut ViewerUiPrefs) -> bool {
    if !prefs.show_appearance_popover {
        return false;
    }

    let before = prefs.clone();
    let mut open = prefs.show_appearance_popover;

    Window::new("Appearance & Scaling")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(300.0)
        .show(ctx, |ui| {
            section_heading(ui, "Theme");
            ui.horizontal(|ui| {
                for mode in ThemeMode::ALL {
                    let r = button(
                        ui,
                        mode.label(),
                        None,
                        ButtonVariant::Toggle {
                            active: prefs.theme_mode == mode,
                        },
                        true,
                    );
                    if r.clicked() {
                        prefs.theme_mode = mode;
                    }
                }
            });

            ui.add_space(8.0);
            section_heading(ui, "UI Scale (Interface & Controls)");
            ui.add(
                Slider::new(&mut prefs.ui_scale_pct, UI_SCALE_PCT_MIN..=UI_SCALE_PCT_MAX)
                    .step_by(5.0)
                    .suffix("%"),
            );

            ui.add_space(6.0);
            section_heading(ui, "Font Scale (Typography)");
            ui.add(
                Slider::new(
                    &mut prefs.font_scale_pct,
                    FONT_SCALE_PCT_MIN..=FONT_SCALE_PCT_MAX,
                )
                .step_by(5.0)
                .suffix("%"),
            );

            ui.add_space(6.0);
            section_heading(ui, "Display Font");
            ComboBox::from_id_salt("viewer_font_choice")
                .selected_text(prefs.font_choice.label())
                .width(240.0)
                .show_ui(ui, |ui| {
                    for choice in FontChoice::ALL {
                        ui.selectable_value(&mut prefs.font_choice, choice, choice.label());
                    }
                });

            ui.add_space(10.0);
            ui.separator();
            ui.horizontal(|ui| {
                if button(ui, "Reset Defaults", None, ButtonVariant::Secondary, true).clicked() {
                    let keep_inspector = prefs.show_inspector;
                    let keep_filmstrip = prefs.show_filmstrip;
                    let keep_w = prefs.window_width;
                    let keep_h = prefs.window_height;
                    let keep_tile = prefs.tile_height_pt;
                    *prefs = ViewerUiPrefs {
                        window_width: keep_w,
                        window_height: keep_h,
                        show_inspector: keep_inspector,
                        show_filmstrip: keep_filmstrip,
                        tile_height_pt: keep_tile,
                        show_appearance_popover: true,
                        ..ViewerUiPrefs::default()
                    };
                }
            });
        });

    prefs.show_appearance_popover = open;
    prefs.theme_mode != before.theme_mode
        || prefs.ui_scale_pct != before.ui_scale_pct
        || prefs.font_scale_pct != before.font_scale_pct
        || prefs.font_choice != before.font_choice
}
