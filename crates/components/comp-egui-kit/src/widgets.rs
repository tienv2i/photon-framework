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
    let font_id: FontId = ui
        .style()
        .text_styles
        .get(&TextStyle::Button)
        .cloned()
        .unwrap_or_else(|| FontId::proportional(DesignTokens::TEXT_CONTROL));
    let height = DesignTokens::CONTROL_HEIGHT.max(font_id.size + 12.0);
    sized_button(ui, label, icon, variant, enabled, height, 10.0)
}

fn sized_button(
    ui: &mut Ui,
    label: &str,
    icon: Option<Icon>,
    variant: ButtonVariant,
    enabled: bool,
    height: f32,
    pad_x: f32,
) -> Response {
    let pal = active_palette(ui.ctx());
    let font_id: FontId = ui
        .style()
        .text_styles
        .get(&TextStyle::Button)
        .cloned()
        .unwrap_or_else(|| FontId::proportional(DesignTokens::TEXT_CONTROL));

    let icon_side = (height * 0.56).clamp(11.0, 22.0);
    let galley = if label.is_empty() {
        None
    } else {
        Some(
            ui.painter()
                .layout_no_wrap(label.to_owned(), font_id.clone(), Color32::PLACEHOLDER),
        )
    };

    let gap = if icon.is_some() && galley.is_some() {
        6.0
    } else {
        0.0
    };
    let content_w =
        icon.map_or(0.0, |_| icon_side) + gap + galley.as_ref().map_or(0.0, |g| g.size().x);
    let desired = if label.is_empty() {
        Vec2::splat(height)
    } else {
        Vec2::new((content_w + pad_x * 2.0).max(height), height)
    };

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
    toolbar_icon_button(
        ui,
        icon,
        active,
        enabled,
        tooltip,
        DesignTokens::CONTROL_HEIGHT,
    )
}

/// Fixed-size square icon-only toolbar button for dense responsive toolbars.
pub fn toolbar_icon_button(
    ui: &mut Ui,
    icon: Icon,
    active: bool,
    enabled: bool,
    tooltip: &str,
    size_pt: f32,
) -> Response {
    let variant = if active {
        ButtonVariant::Toggle { active: true }
    } else {
        ButtonVariant::Ghost
    };
    let resp = sized_button(ui, "", Some(icon), variant, enabled, size_pt.max(18.0), 4.0);
    if !tooltip.is_empty() {
        resp.on_hover_text(tooltip)
    } else {
        resp
    }
}

pub fn toolbar_separator(ui: &mut Ui) {
    toolbar_separator_sized(ui, 8.0, 20.0);
}

pub fn toolbar_separator_sized(ui: &mut Ui, width_pt: f32, height_pt: f32) {
    let pal = active_palette(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width_pt, height_pt), Sense::hover());
    let x = rect.center().x;
    ui.painter().line_segment(
        [
            Pos2::new(x, rect.top() + 2.0),
            Pos2::new(x, rect.bottom() - 2.0),
        ],
        Stroke::new(1.0, pal.border),
    );
}

/// Configuration for the reusable Photon precision scrubber slider [`labeled_scrubber`]:
/// ```text
/// <attribute>                         < [num] >
/// [---------------o---------------------------]
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ScrubberSpec<'a> {
    pub id_salt: &'a str,
    pub label: &'a str,
    pub min: f32,
    pub max: f32,
    pub default_value: f32,
    pub step: f32,
    pub decimals: usize,
    pub suffix: &'a str,
}

/// Shared two-row attribute scrubber control usable across Viewer, Browser, and Image Editor:
/// - Row 1: left attribute label (double-click resets to default) + right `< [num] >` stepper pill
/// - Row 2: interactive full-width track `[---o---]` with default-origin active fill and double-click reset.
pub fn labeled_scrubber(ui: &mut Ui, value: &mut f32, spec: &ScrubberSpec<'_>) -> Response {
    let pal = active_palette(ui.ctx());
    let span = (spec.max - spec.min).abs().max(1e-5);
    let mut changed = false;
    *value = value.clamp(spec.min, spec.max);
    let is_modified = (*value - spec.default_value).abs() > (spec.step * 0.05).max(1e-4);

    let out_resp = ui
        .vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;

            // Row 1: <attribute>        < [num] >
            ui.horizontal(|ui| {
                let lbl_color = if is_modified {
                    pal.text_primary
                } else {
                    pal.text_secondary
                };
                let lbl_resp = ui.add(
                    egui::Label::new(RichText::new(spec.label).color(lbl_color))
                        .sense(Sense::click()),
                );
                if lbl_resp.double_clicked() {
                    *value = spec.default_value.clamp(spec.min, spec.max);
                    changed = true;
                }
                let _ = lbl_resp.on_hover_text("Double-click to reset to default");

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;

                    let step_btn = |ui: &mut Ui, icon: Icon, tip: &str| -> Response {
                        let (r, resp) =
                            ui.allocate_exact_size(Vec2::new(18.0, 20.0), Sense::click());
                        if ui.is_rect_visible(r) {
                            let bg = if resp.is_pointer_button_down_on() {
                                pal.bg_pressed
                            } else if resp.hovered() {
                                pal.bg_hover
                            } else {
                                pal.bg_elevated
                            };
                            ui.painter().rect_filled(r, CornerRadius::same(3), bg);
                            paint_icon(
                                ui.painter(),
                                Rect::from_center_size(r.center(), Vec2::splat(11.0)),
                                icon,
                                if resp.hovered() {
                                    pal.text_primary
                                } else {
                                    pal.text_secondary
                                },
                            );
                        }
                        resp.on_hover_text(tip)
                    };

                    if step_btn(ui, Icon::ChevronRight, "Increase").clicked() {
                        *value = (*value + spec.step).clamp(spec.min, spec.max);
                        changed = true;
                    }

                    let mut v_edit = *value;
                    let drag_resp = ui.add(
                        egui::DragValue::new(&mut v_edit)
                            .range(spec.min..=spec.max)
                            .speed((span / 220.0).max(0.01))
                            .fixed_decimals(spec.decimals)
                            .suffix(spec.suffix),
                    );
                    if drag_resp.changed() {
                        *value = v_edit.clamp(spec.min, spec.max);
                        changed = true;
                    }

                    if step_btn(ui, Icon::ChevronLeft, "Decrease").clicked() {
                        *value = (*value - spec.step).clamp(spec.min, spec.max);
                        changed = true;
                    }
                });
            });

            // Row 2: [---------------o------------------------------]
            let avail_w = ui.available_width().max(80.0);
            let (hit_rect, mut track_resp) =
                ui.allocate_exact_size(Vec2::new(avail_w, 16.0), Sense::click_and_drag());
            let knob_r = if track_resp.hovered() || track_resp.dragged() {
                6.5
            } else {
                5.5
            };
            let track_left = hit_rect.left() + 7.0;
            let track_right = (hit_rect.right() - 7.0).max(track_left + 1.0);
            let track_w = track_right - track_left;
            let track_rect = Rect::from_min_max(
                Pos2::new(track_left, hit_rect.center().y - 2.0),
                Pos2::new(track_right, hit_rect.center().y + 2.0),
            );

            if track_resp.double_clicked() {
                *value = spec.default_value.clamp(spec.min, spec.max);
                changed = true;
            } else if (track_resp.dragged() || track_resp.clicked())
                && let Some(pos) = track_resp.interact_pointer_pos()
            {
                let t = ((pos.x - track_left) / track_w).clamp(0.0, 1.0);
                let raw = spec.min + t * span;
                let scale = 10_f32.powi(spec.decimals as i32);
                let quantized = (raw * scale).round() / scale;
                let snapped = if (quantized - spec.default_value).abs() < span * 0.012 {
                    spec.default_value
                } else {
                    quantized
                }
                .clamp(spec.min, spec.max);
                if (snapped - *value).abs() > 1e-5 {
                    *value = snapped;
                    changed = true;
                }
            }

            if ui.is_rect_visible(hit_rect) {
                let painter = ui.painter();
                painter.rect_filled(track_rect, CornerRadius::same(2), pal.bg_app);
                painter.rect_stroke(
                    track_rect,
                    CornerRadius::same(2),
                    Stroke::new(1.0, pal.border),
                    StrokeKind::Outside,
                );

                let t_zero = ((spec.default_value - spec.min) / span).clamp(0.0, 1.0);
                let t_val = ((*value - spec.min) / span).clamp(0.0, 1.0);
                let x_zero = track_left + t_zero * track_w;
                let x_val = track_left + t_val * track_w;

                let active_rect = Rect::from_min_max(
                    Pos2::new(x_zero.min(x_val), track_rect.top()),
                    Pos2::new(x_zero.max(x_val), track_rect.bottom()),
                );
                if active_rect.width() > 0.5 {
                    painter.rect_filled(active_rect, CornerRadius::same(2), pal.accent);
                }

                // Subtle neutral tick at default value
                painter.line_segment(
                    [
                        Pos2::new(x_zero, track_rect.top() - 2.0),
                        Pos2::new(x_zero, track_rect.bottom() + 2.0),
                    ],
                    Stroke::new(1.0, pal.border_strong),
                );

                let knob_pos = Pos2::new(x_val, track_rect.center().y);
                let knob_ring = if track_resp.hovered() || track_resp.dragged() {
                    pal.accent_hover
                } else {
                    pal.accent
                };
                painter.circle_filled(knob_pos, knob_r, pal.text_primary);
                painter.circle_stroke(knob_pos, knob_r, Stroke::new(1.8, knob_ring));
            }

            if changed {
                track_resp.mark_changed();
            }
            track_resp
        })
        .inner;

    ui.add_space(4.0);
    let _ = spec.id_salt;
    out_resp
}

pub fn section_heading(ui: &mut Ui, title: &str) {
    let pal = active_palette(ui.ctx());
    ui.label(RichText::new(title).strong().color(pal.text_secondary));
}

/// Single-line label that strictly bounds itself to `max_width_pt` and elides overflow with `...`,
/// preventing horizontal collisions inside dense multi-column or key/value rows.
pub fn truncated_label(
    ui: &mut Ui,
    text: impl Into<egui::WidgetText>,
    max_width_pt: f32,
) -> Response {
    let widget_text = text.into();
    let max_w = max_width_pt.max(8.0);
    let full_str = widget_text.text().to_owned();
    let line_h = ui.text_style_height(&TextStyle::Body).max(16.0);
    let gal = widget_text.clone().into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    let truncated = gal.size().x > max_w - 0.5;
    let out = ui
        .allocate_ui_with_layout(
            Vec2::new(max_w, line_h.max(gal.size().y)),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_max_width(max_w);
                ui.add(egui::Label::new(widget_text).truncate())
            },
        )
        .inner;
    if truncated {
        out.on_hover_text(full_str)
    } else {
        out
    }
}

pub fn key_value_row(ui: &mut Ui, key: &str, value: &str) {
    let pal = active_palette(ui.ctx());
    let row_w = ui.available_width().max(1.0);
    let gap = ui.spacing().item_spacing.x.max(8.0);
    let body_font = TextStyle::Body.resolve(ui.style());
    let key_galley = ui
        .painter()
        .layout_no_wrap(key.to_owned(), body_font.clone(), pal.text_muted);
    let val_galley = ui
        .painter()
        .layout_no_wrap(value.to_owned(), body_font, pal.text_primary);
    let line_h = ui
        .spacing()
        .interact_size
        .y
        .max(key_galley.size().y)
        .max(val_galley.size().y);

    let max_key_w = (row_w * 0.48).max(40.0).min((row_w - gap - 24.0).max(20.0));
    let key_w = key_galley.size().x.min(max_key_w);
    let val_max_w = (row_w - key_w - gap).max(16.0);
    let key_elided = key_galley.size().x > key_w + 0.5;
    let val_elided = val_galley.size().x > val_max_w - 0.5;

    ui.allocate_ui_with_layout(
        Vec2::new(row_w, line_h),
        Layout::left_to_right(Align::Center),
        |ui| {
            let key_resp = ui
                .allocate_ui_with_layout(
                    Vec2::new(key_w, line_h),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.set_max_width(key_w);
                        ui.add(
                            egui::Label::new(RichText::new(key).color(pal.text_muted)).truncate(),
                        )
                    },
                )
                .inner;
            if key_elided {
                let _ = key_resp.on_hover_text(key);
            }

            let val_resp = ui
                .allocate_ui_with_layout(
                    Vec2::new(val_max_w, line_h),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        ui.set_max_width(val_max_w);
                        ui.add(
                            egui::Label::new(RichText::new(value).color(pal.text_primary))
                                .truncate(),
                        )
                    },
                )
                .inner;
            if val_elided {
                let _ = val_resp.on_hover_text(value);
            }
        },
    );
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
        .constrain(false)
        .movable(false)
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
            ui.allocate_ui(Vec2::new(220.0, 28.0), |ui| {
                key_value_row(
                    ui,
                    "File",
                    "extremely_long_filename_that_must_truncate_without_overlapping_the_key_column_2026_11_28.png",
                );
            });
            let trunc = truncated_label(
                ui,
                "Another long single-line status string that must elide cleanly",
                120.0,
            );
            assert!(trunc.rect.width() <= 121.0);
            let mut exposure = 0.0_f32;
            let sr = labeled_scrubber(
                ui,
                &mut exposure,
                &ScrubberSpec {
                    id_salt: "test-exp",
                    label: "Exposure",
                    min: -2.0,
                    max: 2.0,
                    default_value: 0.0,
                    step: 0.05,
                    decimals: 2,
                    suffix: " EV",
                },
            );
            assert!(sr.rect.width() >= 80.0);
            assert!(r1.rect.width() > 30.0);
            assert!(r2.rect.height() >= DesignTokens::CONTROL_HEIGHT);
            paint_modal_lock_scrim(ui.ctx(), "Waiting for dialog...");
        });
        out.textures_delta.clear();
    }
}
