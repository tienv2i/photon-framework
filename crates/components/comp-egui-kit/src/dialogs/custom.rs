//! Custom in-app `egui` modal & popover dialog shells styled with [`PaletteTokens`] and
//! [`DesignTokens`] for Settings, confirmations, export options, and tool popovers across
//! all Photon applications (`Viewer`, `Browser`, `Editor`).

use egui::{Align2, Color32, Context, CornerRadius, Frame, Margin, ScrollArea, Stroke, Ui, Window};

use crate::theme::{DesignTokens, active_palette};
use crate::widgets::{ButtonVariant, button};

/// Render a centered blocking in-app modal dialog with a dimmed backdrop scrim that swallows
/// pointer interactions underneath. Returns `Some(R)` when open.
pub fn modal_dialog<R>(
    ctx: &Context,
    title: &str,
    default_width: f32,
    open: &mut bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    if !*open {
        return None;
    }

    let rect = ctx.content_rect();
    let pal = active_palette(ctx);
    egui::Area::new(egui::Id::unique(("photon_custom_modal_backdrop", title)))
        .order(egui::Order::Middle)
        .fixed_pos(rect.min)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            let (bg, _) = ui.allocate_exact_size(rect.size(), egui::Sense::click_and_drag());
            ui.painter()
                .rect_filled(bg, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 128));
        });

    let mut is_open = *open;
    let frame = Frame::NONE
        .fill(pal.bg_surface)
        .inner_margin(Margin::same(16))
        .corner_radius(CornerRadius::same(DesignTokens::RADIUS_MD))
        .stroke(Stroke::new(1.0, pal.border_strong));

    let inner = Window::new(title)
        .id(egui::Id::unique(("photon_custom_modal_win", title)))
        .open(&mut is_open)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .default_width(default_width)
        .frame(frame)
        .show(ctx, add_contents)
        .and_then(|ir| ir.inner);

    *open = is_open;
    inner
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SettingsDialogResponse {
    pub is_open: bool,
    pub reset_clicked: bool,
    pub close_clicked: bool,
}

/// Reusable tabbed modal Settings dialog shell with dimmed backdrop scrim, Esc-to-close,
/// segmented tab bar, bounded scrollable body, and standardized footer (`Reset` / `Close`).
#[allow(clippy::too_many_arguments)]
pub fn settings_dialog(
    ctx: &Context,
    title: &str,
    default_width: f32,
    tabs: &[(&str, &str)],
    active_tab: &mut usize,
    open: &mut bool,
    reset_label: Option<&str>,
    close_label: &str,
    add_tab_body: impl FnOnce(&mut Ui, usize),
) -> SettingsDialogResponse {
    if !*open {
        return SettingsDialogResponse::default();
    }

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open = false;
        return SettingsDialogResponse::default();
    }

    let mut reset_clicked = false;
    let mut close_clicked = false;
    let mut next_tab = *active_tab;

    modal_dialog(ctx, title, default_width, open, |ui| {
        if !tabs.is_empty() {
            next_tab = next_tab.min(tabs.len() - 1);
            ui.horizontal_wrapped(|ui| {
                for (idx, (_, label)) in tabs.iter().enumerate() {
                    if button(
                        ui,
                        label,
                        None,
                        ButtonVariant::Toggle {
                            active: idx == next_tab,
                        },
                        true,
                    )
                    .clicked()
                    {
                        next_tab = idx;
                    }
                }
            });
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
        }

        ScrollArea::vertical()
            .id_salt(("photon_settings_body", title))
            .max_height(360.0)
            .show(ui, |ui| {
                add_tab_body(ui, next_tab);
            });

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if let Some(rl) = reset_label
                && button(ui, rl, None, ButtonVariant::Secondary, true).clicked()
            {
                reset_clicked = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if button(ui, close_label, None, ButtonVariant::Primary, true).clicked() {
                    close_clicked = true;
                }
            });
        });
    });

    *active_tab = next_tab;
    if close_clicked {
        *open = false;
    }

    SettingsDialogResponse {
        is_open: *open,
        reset_clicked,
        close_clicked,
    }
}

/// Ready-to-use confirmation modal returning `Some(true)` on confirm, `Some(false)` on cancel,
/// or `None` while still awaiting user decision.
pub fn confirm_dialog(
    ctx: &Context,
    title: &str,
    message: &str,
    confirm_label: &str,
    cancel_label: &str,
    open: &mut bool,
) -> Option<bool> {
    let mut choice = None;
    modal_dialog(ctx, title, 360.0, open, |ui| {
        ui.label(message);
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if button(ui, cancel_label, None, ButtonVariant::Secondary, true).clicked() {
                choice = Some(false);
            }
            if button(ui, confirm_label, None, ButtonVariant::Primary, true).clicked() {
                choice = Some(true);
            }
        });
    });
    if choice.is_some() {
        *open = false;
    }
    choice
}

/// Non-blocking styled floating popover window (e.g. Appearance, quick filters).
pub fn popover_window<R>(
    ctx: &Context,
    title: &str,
    default_width: f32,
    open: &mut bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    if !*open {
        return None;
    }
    let pal = active_palette(ctx);
    let mut is_open = *open;
    let frame = Frame::NONE
        .fill(pal.bg_surface)
        .inner_margin(Margin::same(12))
        .corner_radius(CornerRadius::same(DesignTokens::RADIUS_MD))
        .stroke(Stroke::new(1.0, pal.border_strong));

    let inner = Window::new(title)
        .open(&mut is_open)
        .collapsible(false)
        .resizable(false)
        .default_width(default_width)
        .frame(frame)
        .show(ctx, add_contents)
        .and_then(|ir| ir.inner);

    *open = is_open;
    inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fonts::install_builtin_noto;

    #[test]
    fn custom_modal_and_popover_render_cleanly_without_window() {
        let ctx = Context::default();
        install_builtin_noto(&ctx);
        let mut open_modal = true;
        let mut open_pop = true;
        let mut open_settings = true;
        let mut tab = 0usize;

        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = confirm_dialog(
                ui.ctx(),
                "Confirm Action",
                "Apply settings changes?",
                "Apply",
                "Cancel",
                &mut open_modal,
            );
            let _ = popover_window(ui.ctx(), "Quick Tool", 240.0, &mut open_pop, |ui| {
                ui.label("Inside popover");
            });
            let _ = settings_dialog(
                ui.ctx(),
                "Settings",
                420.0,
                &[("appearance", "Appearance"), ("window", "Window")],
                &mut tab,
                &mut open_settings,
                Some("Reset"),
                "Close",
                |ui, active| {
                    ui.label(format!("Tab {active}"));
                },
            );
        });
        out.textures_delta.clear();
        assert!(open_modal);
        assert!(open_pop);
        assert!(open_settings);
    }
}
