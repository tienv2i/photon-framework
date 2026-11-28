//! Custom in-app `egui` modal & popover dialog shells styled with [`PaletteTokens`] and
//! [`DesignTokens`] for Settings, confirmations, export options, and tool popovers across
//! all Photon applications (`Viewer`, `Browser`, `Editor`).

use egui::{Align2, Color32, Context, CornerRadius, Frame, Margin, Stroke, Ui, Window};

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
        });
        out.textures_delta.clear();
        assert!(open_modal);
        assert!(open_pop);
    }
}
