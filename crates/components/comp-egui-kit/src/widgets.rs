//! Thin, idiomatic shared `egui` widgets styled with [`PaletteTokens`] & [`DesignTokens`].
//!
//! Every control returns a native [`egui::Response`] so keyboard focus, hover tooltips,
//! synthetic pointer clicks, and `SemanticCollector` bounds work seamlessly.

use egui::{
    Align, Color32, CornerRadius, FontId, Layout, Pos2, Rect, Response, RichText, Sense, Stroke,
    StrokeKind, TextStyle, Ui, UiBuilder, Vec2,
};

use crate::icons::{Icon, paint_icon};
use crate::theme::{DesignTokens, active_palette};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
    Toggle { active: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerKind {
    Idle,
    Loading,
    Error,
}

/// Styled button supporting an optional vector [`Icon`] + text label while returning `egui::Response`.
pub fn button(
    ui: &mut Ui,
    label: &str,
    icon: Option<Icon>,
    variant: ButtonVariant,
    enabled: bool,
) -> Response {
    let pal = active_palette(ui.ctx());
    let font_id: FontId = ui
        .style()
        .text_styles
        .get(&TextStyle::Button)
        .cloned()
        .unwrap_or_else(|| FontId::proportional(DesignTokens::TEXT_CONTROL));

    let icon_side = (font_id.size * 1.18).clamp(12.0, 22.0);
    let galley = if label.is_empty() {
        None
    } else {
        Some(
            ui.painter()
                .layout_no_wrap(label.to_owned(), font_id.clone(), Color32::PLACEHOLDER),
        )
    };

    let pad_x = 10.0;
    let gap = if icon.is_some() && galley.is_some() {
        6.0
    } else {
        0.0
    };
    let content_w =
        icon.map_or(0.0, |_| icon_side) + gap + galley.as_ref().map_or(0.0, |g| g.size().x);
    let height = DesignTokens::CONTROL_HEIGHT.max(font_id.size + 12.0);
    let desired = Vec2::new((content_w + pad_x * 2.0).max(height), height);

    ui.add_enabled_ui(enabled, |ui| {
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, resp) = ui.allocate_exact_size(desired, sense);

        if ui.is_rect_visible(rect) {
            let (mut bg, mut fg, mut border) = match variant {
                ButtonVariant::Primary => (pal.accent, pal.accent_text, pal.accent),
                ButtonVariant::Secondary => (pal.bg_elevated, pal.text_primary, pal.border),
                ButtonVariant::Ghost => (
                    Color32::TRANSPARENT,
                    pal.text_secondary,
                    Color32::TRANSPARENT,
                ),
                ButtonVariant::Danger => (pal.danger, pal.accent_text, pal.danger),
                ButtonVariant::Toggle { active: true } => (pal.accent, pal.accent_text, pal.accent),
                ButtonVariant::Toggle { active: false } => {
                    (pal.bg_elevated, pal.text_primary, pal.border)
                }
            };

            if enabled {
                if resp.is_pointer_button_down_on() {
                    bg = pal.bg_pressed;
                } else if resp.hovered() {
                    match variant {
                        ButtonVariant::Primary => bg = pal.accent_hover,
                        ButtonVariant::Ghost => {
                            bg = pal.bg_hover;
                            fg = pal.text_primary;
                        }
                        ButtonVariant::Toggle { active: true } => bg = pal.accent_hover,
                        ButtonVariant::Secondary | ButtonVariant::Toggle { active: false } => {
                            bg = pal.bg_hover;
                            border = pal.border_strong;
                        }
                        ButtonVariant::Danger => bg = pal.danger.gamma_multiply(0.88),
                    }
                }
            } else {
                bg = bg.gamma_multiply(0.45);
                fg = fg.gamma_multiply(0.45);
                border = border.gamma_multiply(0.45);
            }

            let cr = CornerRadius::same(DesignTokens::RADIUS_SM);
            if bg != Color32::TRANSPARENT {
                ui.painter().rect_filled(rect, cr, bg);
            }
            if border != Color32::TRANSPARENT {
                ui.painter()
                    .rect_stroke(rect, cr, Stroke::new(1.0, border), StrokeKind::Inside);
            }

            let mut cursor_x = rect.center().x - content_w * 0.5;
            if let Some(ic) = icon {
                let ic_rect = Rect::from_min_size(
                    Pos2::new(cursor_x, rect.center().y - icon_side * 0.5),
                    Vec2::splat(icon_side),
                );
                paint_icon(ui.painter(), ic_rect, ic, fg);
                cursor_x += icon_side + gap;
            }
            if let Some(g) = galley {
                let text_pos = Pos2::new(cursor_x, rect.center().y - g.size().y * 0.5);
                ui.painter().galley(text_pos, g, fg);
            }
        }
        resp
    })
    .inner
}

/// Compact square icon-only toolbar button with hover tooltip.
pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    active: bool,
    enabled: bool,
    tooltip: &str,
) -> Response {
    let variant = if active {
        ButtonVariant::Toggle { active: true }
    } else {
        ButtonVariant::Ghost
    };
    let resp = button(ui, "", Some(icon), variant, enabled);
    if !tooltip.is_empty() {
        resp.on_hover_text(tooltip)
    } else {
        resp
    }
}

pub fn toolbar_separator(ui: &mut Ui) {
    let pal = active_palette(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(Vec2::new(8.0, 20.0), Sense::hover());
    let x = rect.center().x;
    ui.painter().line_segment(
        [
            Pos2::new(x, rect.top() + 2.0),
            Pos2::new(x, rect.bottom() - 2.0),
        ],
        Stroke::new(1.0, pal.border),
    );
}

pub fn section_heading(ui: &mut Ui, title: &str) {
    let pal = active_palette(ui.ctx());
    ui.label(RichText::new(title).strong().color(pal.text_secondary));
}

pub fn key_value_row(ui: &mut Ui, key: &str, value: &str) {
    let pal = active_palette(ui.ctx());
    ui.horizontal(|ui| {
        ui.label(RichText::new(key).color(pal.text_muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).color(pal.text_primary));
        });
    });
}

pub fn status_banner(ui: &mut Ui, rect: Rect, title: &str, detail: Option<&str>, kind: BannerKind) {
    let pal = active_palette(ui.ctx());
    let (bg, fg_title) = match kind {
        BannerKind::Idle => (pal.bg_canvas, pal.text_muted),
        BannerKind::Loading => (pal.bg_canvas, pal.text_secondary),
        BannerKind::Error => (
            Color32::from_rgba_unmultiplied(pal.danger.r(), pal.danger.g(), pal.danger.b(), 28),
            pal.danger,
        ),
    };
    ui.painter().rect_filled(rect, 0.0, bg);
    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.add_space((rect.height() * 0.42).max(16.0));
            ui.label(RichText::new(title).strong().color(fg_title));
            if let Some(sub) = detail {
                ui.add_space(4.0);
                ui.label(RichText::new(sub).color(pal.text_secondary));
            }
        });
    });
}

/// Lock the entire `egui` window behind a translucent scrim while an OS modal dialog or blocking
/// modal overlay is active, swallowing pointer clicks/drags/scroll deltas.
pub fn paint_modal_lock_scrim(ctx: &egui::Context, message: &str) {
    let rect = ctx.content_rect();
    let pal = active_palette(ctx);
    egui::Area::new(egui::Id::unique("photon_modal_lock_scrim"))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            let (bg_rect, resp) = ui.allocate_exact_size(rect.size(), Sense::click_and_drag());
            let _ = resp.on_hover_cursor(egui::CursorIcon::NotAllowed);
            if ui.rect_contains_pointer(bg_rect) {
                ui.ctx().input_mut(|i| {
                    i.smooth_scroll_delta = Vec2::ZERO;
                });
            }
            let painter = ui.painter();
            painter.rect_filled(bg_rect, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 128));

            let font_id = FontId::proportional(DesignTokens::TEXT_BODY);
            let galley = painter.layout_no_wrap(message.to_owned(), font_id, Color32::PLACEHOLDER);
            let pill_size = galley.size() + Vec2::new(32.0, 18.0);
            let pill_rect = Rect::from_center_size(bg_rect.center(), pill_size);
            painter.rect_filled(
                pill_rect,
                CornerRadius::same(DesignTokens::RADIUS_MD),
                pal.bg_surface,
            );
            painter.rect_stroke(
                pill_rect,
                CornerRadius::same(DesignTokens::RADIUS_MD),
                Stroke::new(1.0, pal.border_strong),
                StrokeKind::Inside,
            );
            let text_pos = Pos2::new(
                pill_rect.center().x - galley.size().x * 0.5,
                pill_rect.center().y - galley.size().y * 0.5,
            );
            painter.galley(text_pos, galley, pal.text_primary);
        });
}

/// Overlay Prev/Next button along the left or right edge of an image canvas.
///
/// - When `auto_hide` is `false` (canvas has empty margin outside the image), the button stays
///   visibly docked along the edge.
/// - When `auto_hide` is `true` (image overflows into the edge zone), the pill hides transparently
///   to avoid occluding pixels and reveals on pointer hover.
pub fn edge_nav_button(
    ui: &mut Ui,
    id_source: &str,
    zone_rect: Rect,
    is_next: bool,
    auto_hide: bool,
    enabled: bool,
    tooltip: &str,
) -> (Response, bool) {
    let interactive = enabled && ui.is_enabled();
    let pal = active_palette(ui.ctx());

    let area_resp = egui::Area::new(egui::Id::unique(("photon_edge_nav", id_source)))
        .order(if interactive {
            egui::Order::Middle
        } else {
            egui::Order::Background
        })
        .fixed_pos(zone_rect.min)
        .interactable(interactive)
        .show(ui.ctx(), |ui| {
            ui.set_clip_rect(zone_rect);
            let sense = if interactive {
                Sense::click()
            } else {
                Sense::hover()
            };
            let (rect, resp) = ui.allocate_exact_size(zone_rect.size(), sense);
            let hovered = interactive
                && (resp.hovered()
                    || resp.is_pointer_button_down_on()
                    || ui.rect_contains_pointer(rect));
            let visible = interactive && (!auto_hide || hovered);

            if visible && ui.is_rect_visible(rect) {
                let pressed = resp.is_pointer_button_down_on();
                if hovered || pressed {
                    let strip_bg = if pressed {
                        pal.bg_elevated.gamma_multiply(0.45)
                    } else {
                        pal.bg_elevated.gamma_multiply(0.24)
                    };
                    ui.painter().rect_filled(rect, 0.0, strip_bg);
                }

                let pill_w = 36.0_f32.min((rect.width() - 8.0).max(20.0));
                let pill_h = 52.0_f32.min((rect.height() - 16.0).max(28.0));
                let pill_rect = Rect::from_center_size(rect.center(), Vec2::new(pill_w, pill_h));
                let cr = CornerRadius::same(10);
                let pill_bg = if pressed {
                    pal.bg_pressed.gamma_multiply(0.94)
                } else if hovered {
                    pal.bg_elevated.gamma_multiply(0.92)
                } else {
                    pal.bg_elevated.gamma_multiply(0.72)
                };
                let pill_border = if hovered || pressed {
                    pal.border_strong
                } else {
                    pal.border
                };
                let fg = if hovered || pressed {
                    pal.text_primary
                } else {
                    pal.text_secondary
                };

                ui.painter().rect_filled(pill_rect, cr, pill_bg);
                ui.painter().rect_stroke(
                    pill_rect,
                    cr,
                    Stroke::new(1.0, pill_border),
                    StrokeKind::Inside,
                );
                let ic_rect = Rect::from_center_size(pill_rect.center(), Vec2::splat(18.0));
                let icon = if is_next {
                    Icon::ChevronRight
                } else {
                    Icon::ChevronLeft
                };
                paint_icon(ui.painter(), ic_rect, icon, fg);
            }

            if visible && !tooltip.is_empty() {
                (resp.on_hover_text(tooltip), true)
            } else {
                (resp, visible)
            }
        });

    area_resp.inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Context;

    #[test]
    fn shared_widgets_render_and_report_bounds_without_window() {
        let ctx = Context::default();
        crate::fonts::install_builtin_noto(&ctx);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let r1 = button(
                ui,
                "Open",
                Some(Icon::FolderOpen),
                ButtonVariant::Secondary,
                true,
            );
            let r2 = icon_button(ui, Icon::Info, true, true, "Inspector");
            toolbar_separator(ui);
            section_heading(ui, "Metadata");
            key_value_row(ui, "Size", "320x240");
            assert!(r1.rect.width() > 30.0);
            assert!(r2.rect.height() >= DesignTokens::CONTROL_HEIGHT);
            paint_modal_lock_scrim(ui.ctx(), "Waiting for dialog...");
        });
        out.textures_delta.clear();
    }
}
