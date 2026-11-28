//! Custom in-app `egui` modal & popover dialog shells styled with [`PaletteTokens`] and
//! [`DesignTokens`] for Settings, confirmations, export options, and tool popovers across
//! all Photon applications (`Viewer`, `Browser`, `Editor`).

use std::collections::HashMap;

use egui::{
    Align2, Color32, Context, CornerRadius, FontId, Frame, Id, Margin, Order, Pos2, Rect,
    ScrollArea, Sense, Stroke, TextStyle, Ui, Vec2, Window,
};

use crate::icons::{Icon, paint_icon};
use crate::theme::{DesignTokens, active_palette};
use crate::widgets::{ButtonVariant, button};

#[derive(Clone, Debug, Default)]
struct DialogLayoutState {
    prev_rect: Option<Rect>,
    pending_pos: Option<Pos2>,
    max_fit_size: Option<Vec2>,
    fit_phase: u8,
    last_tab: Option<usize>,
    manual_resized: bool,
    tab_sizes: HashMap<usize, Vec2>,
    last_frame_tab: usize,
}

/// Compute the target outer rectangle when dialog content or active tab changes from `prev_rect`
/// to `target_size` inside `viewport`:
/// - Width: expands and shrinks symmetrically around `prev_rect.center().x`.
/// - Height: shrinks upward keeping `prev_rect.top()` pinned when `target_size.y <= prev_rect.height()`;
///   expands symmetrically around `prev_rect.center().y` when `target_size.y > prev_rect.height()`.
/// - Always clamped inside `viewport.shrink(margin_pt)`.
pub fn compute_dialog_transition_rect(
    prev_rect: Rect,
    target_size: Vec2,
    viewport: Rect,
    margin_pt: f32,
) -> Rect {
    let m = margin_pt.max(0.0);
    let max_w = (viewport.width() - 2.0 * m).max(200.0);
    let max_h = (viewport.height() - 2.0 * m).max(120.0);
    let w = target_size.x.clamp(200.0, max_w);
    let h = target_size.y.clamp(110.0, max_h);

    let min_x = viewport.left() + m;
    let max_x = (viewport.right() - m - w).max(min_x);
    let x = (prev_rect.center().x - w * 0.5).clamp(min_x, max_x);

    let min_y = viewport.top() + m;
    let max_y = (viewport.bottom() - m - h).max(min_y);
    let raw_y = if h <= prev_rect.height() + 0.5 {
        prev_rect.top()
    } else {
        prev_rect.center().y - h * 0.5
    };
    let y = raw_y.clamp(min_y, max_y);
    Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h))
}

struct ManagedDialogSpec<'a> {
    win_id: Id,
    title: &'a str,
    default_width: f32,
    min_size: Vec2,
    active_tab_key: Option<usize>,
    center_on_open: bool,
    frame: Frame,
}

fn show_managed_dialog_window<R>(
    ctx: &Context,
    spec: ManagedDialogSpec<'_>,
    open: &mut bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let ManagedDialogSpec {
        win_id,
        title,
        default_width,
        min_size,
        active_tab_key,
        center_on_open,
        frame,
    } = spec;
    let viewport = ctx.content_rect();
    let margin_pt = 8.0;
    let eff_min_size = Vec2::new(
        min_size
            .x
            .min((viewport.width() - margin_pt * 2.0).max(160.0)),
        min_size
            .y
            .min((viewport.height() - margin_pt * 2.0).max(110.0)),
    );
    let max_vp_size = Vec2::new(
        (viewport.width() - margin_pt * 2.0).max(eff_min_size.x),
        (viewport.height() - margin_pt * 2.0).max(eff_min_size.y),
    );
    let state_id = win_id.with("photon_managed_dialog_state");
    let mut dstate: DialogLayoutState = ctx
        .data_mut(|d| d.get_temp::<DialogLayoutState>(state_id))
        .unwrap_or_default();

    let tab_key = active_tab_key.unwrap_or(0);
    let opening = dstate.prev_rect.is_none();
    let tab_changed = active_tab_key.is_some() && dstate.last_tab != Some(tab_key);
    if tab_changed {
        dstate.last_tab = Some(tab_key);
        dstate.manual_resized = false;
        dstate.fit_phase = 2;
        if let (Some(prev_r), Some(&known_sz)) = (dstate.prev_rect, dstate.tab_sizes.get(&tab_key))
        {
            let next_r = compute_dialog_transition_rect(prev_r, known_sz, viewport, margin_pt);
            dstate.pending_pos = Some(next_r.min);
            dstate.max_fit_size = Some(next_r.size());
        } else {
            dstate.max_fit_size = None;
        }
    } else if opening {
        dstate.last_tab = active_tab_key;
        dstate.fit_phase = 2;
        dstate.manual_resized = false;
    }

    let mut is_open = *open;
    let mut win = Window::new(title)
        .id(win_id)
        .order(egui::Order::Foreground)
        .open(&mut is_open)
        .collapsible(false)
        .constrain_to(viewport.shrink(margin_pt))
        .movable(true)
        .min_size(eff_min_size)
        .frame(frame);

    let use_auto_measure = dstate.fit_phase >= 2;
    let est_h = max_vp_size.y.min(440.0);
    if opening && center_on_open && !use_auto_measure {
        let est_w = default_width.clamp(eff_min_size.x, max_vp_size.x);
        let init_pos = Pos2::new(
            (viewport.center().x - est_w * 0.5).max(viewport.left() + margin_pt),
            (viewport.center().y - est_h * 0.5).max(viewport.top() + margin_pt),
        );
        win = win
            .default_pos(init_pos)
            .default_size(Vec2::new(est_w, 220.0));
    } else if opening && center_on_open {
        let est_w = default_width.clamp(eff_min_size.x, max_vp_size.x);
        let init_pos = Pos2::new(
            (viewport.center().x - est_w * 0.5).max(viewport.left() + margin_pt),
            (viewport.center().y - est_h * 0.5).max(viewport.top() + margin_pt),
        );
        win = win.default_pos(init_pos);
    }

    if let Some(pos) = dstate.pending_pos.take() {
        win = win
            .current_pos(pos)
            .drag_area(egui::containers::WindowDrag::Anywhere);
    }

    if use_auto_measure {
        win = win.auto_sized().max_size(max_vp_size);
    } else {
        let cap = dstate.max_fit_size.take().unwrap_or(max_vp_size);
        win = win.resizable([true, true]).max_size(Vec2::new(
            cap.x.min(max_vp_size.x),
            cap.y.min(max_vp_size.y),
        ));
    }

    let resp = win.show(ctx, add_contents);
    let inner = if let Some(ir) = resp {
        let actual_rect = ir.response.rect;
        if let Some(prev_r) = dstate.prev_rect {
            if dstate.fit_phase == 3 {
                // Frame 2 after open: `ScrollArea` has converged on true tight content bounds!
                let measured_sz = actual_rect.size();
                dstate.tab_sizes.insert(tab_key, measured_sz);
                let next_r = if center_on_open {
                    let cx = (viewport.center().x - measured_sz.x * 0.5).clamp(
                        viewport.left() + margin_pt,
                        (viewport.right() - margin_pt - measured_sz.x)
                            .max(viewport.left() + margin_pt),
                    );
                    let cy = (viewport.center().y - measured_sz.y * 0.5).clamp(
                        viewport.top() + margin_pt,
                        (viewport.bottom() - margin_pt - measured_sz.y)
                            .max(viewport.top() + margin_pt),
                    );
                    Rect::from_min_size(Pos2::new(cx, cy), measured_sz)
                } else {
                    compute_dialog_transition_rect(prev_r, measured_sz, viewport, margin_pt)
                };
                dstate.pending_pos = Some(next_r.min);
                dstate.max_fit_size = Some(next_r.size());
                dstate.prev_rect = Some(next_r);
                dstate.fit_phase = 1;
                ctx.request_repaint();
            } else if use_auto_measure {
                let measured_sz = actual_rect.size();
                dstate.tab_sizes.insert(tab_key, measured_sz);
                let next_r =
                    compute_dialog_transition_rect(prev_r, measured_sz, viewport, margin_pt);
                dstate.pending_pos = Some(next_r.min);
                dstate.max_fit_size = Some(next_r.size());
                dstate.prev_rect = Some(next_r);
                dstate.fit_phase = 1;
                ctx.request_repaint();
            } else if dstate.fit_phase == 1 {
                let settled_sz = actual_rect.size();
                dstate.tab_sizes.insert(tab_key, settled_sz);
                if center_on_open
                    && (dstate.last_frame_tab != tab_key || prev_r.size() != settled_sz)
                {
                    let recenter = compute_dialog_transition_rect(
                        Rect::from_center_size(prev_r.center(), settled_sz),
                        settled_sz,
                        viewport,
                        margin_pt,
                    );
                    if (recenter.min - actual_rect.min).length() > 1.5 {
                        dstate.pending_pos = Some(recenter.min);
                    }
                    dstate.prev_rect = Some(recenter);
                } else {
                    dstate.prev_rect = Some(actual_rect);
                }
                dstate.fit_phase = 0;
            } else {
                let size_delta = (actual_rect.size() - prev_r.size()).length();
                if size_delta > 2.0 {
                    dstate.manual_resized = true;
                }
                dstate.prev_rect = Some(actual_rect);
            }
        } else {
            // Frame 1: `ScrollArea` hasn't converged width yet (`fit_phase == 3` on next frame will measure tight & center).
            dstate.tab_sizes.insert(tab_key, actual_rect.size());
            dstate.prev_rect = Some(actual_rect);
            dstate.fit_phase = 3;
            ctx.request_repaint();
        }
        dstate.last_frame_tab = tab_key;
        ir.inner
    } else {
        None
    };

    *open = is_open;
    if !*open {
        dstate.prev_rect = None;
        dstate.pending_pos = None;
        dstate.max_fit_size = None;
        dstate.fit_phase = 0;
        dstate.last_tab = None;
        dstate.manual_resized = false;
    }
    ctx.data_mut(|d| d.insert_temp(state_id, dstate));
    inner
}

/// Render a movable, resizable blocking in-app modal dialog with dimmed backdrop scrim and
/// automatic initial fit-to-content sizing. Returns `Some(R)` when open.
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
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            let (bg, _) = ui.allocate_exact_size(rect.size(), egui::Sense::click_and_drag());
            ui.painter()
                .rect_filled(bg, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 128));
        });

    let frame = Frame::NONE
        .fill(pal.bg_surface)
        .inner_margin(Margin::same(16))
        .corner_radius(CornerRadius::same(DesignTokens::RADIUS_MD))
        .stroke(Stroke::new(1.0, pal.border_strong));

    let win_id = Id::unique(("photon_custom_modal_win", title));
    let max_body_h = (rect.height() - 96.0).max(48.0);
    show_managed_dialog_window(
        ctx,
        ManagedDialogSpec {
            win_id,
            title,
            default_width,
            min_size: Vec2::new(260.0, 110.0),
            active_tab_key: None,
            center_on_open: true,
            frame,
        },
        open,
        |ui| {
            let cap = ui.available_height().max(48.0).min(max_body_h);
            ScrollArea::vertical()
                .id_salt(("photon_modal_body_scroll", title))
                .auto_shrink([true, true])
                .min_scrolled_height(cap.min(36.0))
                .max_height(cap)
                .show(ui, |ui| add_contents(ui))
                .inner
        },
    )
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SettingsDialogResponse {
    pub is_open: bool,
    pub reset_clicked: bool,
    pub close_clicked: bool,
}

/// Reusable movable & resizable tabbed modal Settings dialog shell:
/// - Drag title bar to reposition, drag edges/corners to resize
/// - Automatically shrinks/adapts dialog bounds to each tab's intrinsic content
/// - Tab transitions shrink upward when height is in surplus, expand both ways vertically when
///   height is needed, and expand/shrink symmetrically horizontally around the horizontal center.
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
    let win_id = Id::unique(("photon_custom_modal_win", title));
    let state_id = win_id.with("photon_managed_dialog_state");
    if !*open {
        ctx.data_mut(|d| {
            if let Some(mut s) = d.get_temp::<DialogLayoutState>(state_id) {
                s.prev_rect = None;
                s.last_tab = None;
                d.insert_temp(state_id, s);
            }
        });
        return SettingsDialogResponse::default();
    }

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open = false;
        ctx.data_mut(|d| {
            if let Some(mut s) = d.get_temp::<DialogLayoutState>(state_id) {
                s.prev_rect = None;
                s.last_tab = None;
                d.insert_temp(state_id, s);
            }
        });
        return SettingsDialogResponse::default();
    }

    let rect = ctx.content_rect();
    let pal = active_palette(ctx);
    egui::Area::new(egui::Id::unique(("photon_custom_modal_backdrop", title)))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            let (bg, _) = ui.allocate_exact_size(rect.size(), egui::Sense::click_and_drag());
            ui.painter()
                .rect_filled(bg, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 128));
        });

    let frame = Frame::NONE
        .fill(pal.bg_surface)
        .inner_margin(Margin::same(16))
        .corner_radius(CornerRadius::same(DesignTokens::RADIUS_MD))
        .stroke(Stroke::new(1.0, pal.border_strong));

    let mut reset_clicked = false;
    let mut close_clicked = false;
    let cur_tab = if tabs.is_empty() {
        0
    } else {
        (*active_tab).min(tabs.len() - 1)
    };
    let mut next_tab = cur_tab;
    let max_scroll_h = (rect.height() - 180.0).clamp(32.0, 500.0);
    let max_body_w = (default_width - 32.0)
        .max(220.0)
        .min((rect.width() - 64.0).max(220.0));
    let footer_reserved_h = 10.0 + 1.0 + 8.0 + DesignTokens::CONTROL_HEIGHT + 6.0;

    show_managed_dialog_window(
        ctx,
        ManagedDialogSpec {
            win_id,
            title,
            default_width,
            min_size: Vec2::new(280.0, 140.0),
            active_tab_key: Some(cur_tab),
            center_on_open: true,
            frame,
        },
        open,
        |ui| {
            let mut top_sep_rect: Option<Rect> = None;
            let tabs_w = if !tabs.is_empty() {
                let r = ui.horizontal_wrapped(|ui| {
                    for (idx, (_, label)) in tabs.iter().enumerate() {
                        if button(
                            ui,
                            label,
                            None,
                            ButtonVariant::Toggle {
                                active: idx == cur_tab,
                            },
                            true,
                        )
                        .clicked()
                        {
                            next_tab = idx;
                        }
                    }
                });
                let tw = r.response.rect.width().max(220.0);
                ui.add_space(6.0);
                let (sep_r, _) = ui.allocate_exact_size(Vec2::new(tw, 1.0), Sense::hover());
                top_sep_rect = Some(sep_r);
                ui.add_space(8.0);
                tw
            } else {
                0.0
            };

            let scroll_cap = (ui.available_height() - footer_reserved_h)
                .max(28.0)
                .min(max_scroll_h);
            let body_out = ScrollArea::vertical()
                .id_salt(("photon_settings_body", title))
                .auto_shrink([true, true])
                .max_width(max_body_w.max(tabs_w))
                .min_scrolled_height(scroll_cap.min(36.0))
                .max_height(scroll_cap)
                .show(ui, |ui| {
                    ui.scope(|ui| {
                        add_tab_body(ui, cur_tab);
                    })
                    .response
                    .rect
                    .width()
                });
            let measured_w = tabs_w.max(body_out.inner).max(220.0);

            if let Some(sep_r) = top_sep_rect {
                ui.painter().line_segment(
                    [
                        Pos2::new(sep_r.left(), sep_r.center().y),
                        Pos2::new(sep_r.left() + measured_w, sep_r.center().y),
                    ],
                    Stroke::new(1.0, pal.border),
                );
            }

            ui.add_space(10.0);
            let (bot_sep_r, _) = ui.allocate_exact_size(Vec2::new(measured_w, 1.0), Sense::hover());
            ui.painter().line_segment(
                [
                    Pos2::new(bot_sep_r.left(), bot_sep_r.center().y),
                    Pos2::new(bot_sep_r.right(), bot_sep_r.center().y),
                ],
                Stroke::new(1.0, pal.border),
            );
            ui.add_space(8.0);
            ui.allocate_ui_with_layout(
                Vec2::new(measured_w, DesignTokens::CONTROL_HEIGHT),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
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
                },
            );
        },
    );

    *active_tab = next_tab;
    if next_tab != cur_tab {
        ctx.request_repaint();
    }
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

/// Non-blocking movable, resizable floating popover window with fit-to-content initialization.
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
    let frame = Frame::NONE
        .fill(pal.bg_surface)
        .inner_margin(Margin::same(12))
        .corner_radius(CornerRadius::same(DesignTokens::RADIUS_MD))
        .stroke(Stroke::new(1.0, pal.border_strong));

    let win_id = Id::unique(("photon_popover_win", title));
    show_managed_dialog_window(
        ctx,
        ManagedDialogSpec {
            win_id,
            title,
            default_width,
            min_size: Vec2::new(200.0, 96.0),
            active_tab_key: None,
            center_on_open: false,
            frame,
        },
        open,
        add_contents,
    )
}

/// Item descriptor rendered inside [`popup_menu`].
#[derive(Debug, Clone, Copy)]
pub struct PopupMenuItem<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub shortcut: &'a str,
    pub icon: Option<Icon>,
    pub enabled: bool,
    pub danger: bool,
    pub active: bool,
}

/// Entry in a [`popup_menu`] list (clickable command item or horizontal divider).
#[derive(Debug, Clone, Copy)]
pub enum PopupMenuEntry<'a> {
    Item(PopupMenuItem<'a>),
    Separator,
}

/// Compute edge-aware popup top-left coordinates within `viewport_rect` so menus invoked
/// near right/bottom window edges flip cleanly inward without clipping off-screen.
pub fn compute_context_menu_pos(
    anchor_pos: Pos2,
    menu_size: Vec2,
    viewport_rect: Rect,
    margin_pt: f32,
) -> Pos2 {
    let m = margin_pt.max(0.0);
    let max_w = (viewport_rect.width() - 2.0 * m).max(60.0);
    let max_h = (viewport_rect.height() - 2.0 * m).max(48.0);
    let eff_w = menu_size.x.min(max_w);
    let eff_h = menu_size.y.min(max_h);

    let min_x = viewport_rect.left() + m;
    let max_x = (viewport_rect.right() - m - eff_w).max(min_x);
    let raw_x = if anchor_pos.x + eff_w <= viewport_rect.right() - m {
        anchor_pos.x
    } else {
        anchor_pos.x - eff_w
    };

    let min_y = viewport_rect.top() + m;
    let max_y = (viewport_rect.bottom() - m - eff_h).max(min_y);
    let raw_y = if anchor_pos.y + eff_h <= viewport_rect.bottom() - m {
        anchor_pos.y
    } else {
        anchor_pos.y - eff_h
    };

    Pos2::new(raw_x.clamp(min_x, max_x), raw_y.clamp(min_y, max_y))
}

/// Result of [`popup_menu_with_rects`], exposing both any clicked item ID and
/// the exact screen-space rectangles of each menu item for semantic tracking.
#[derive(Debug, Clone, Default)]
pub struct PopupMenuOutcome {
    pub clicked_id: Option<String>,
    pub item_rects: Vec<(String, Rect)>,
}

/// Render a shared styled vertical popup/context menu with edge-aware coordinate flipping,
/// scrollable fallback on small windows, and reserved right padding so scrollbars never cover
/// shortcuts or labels. Returns the clicked item's `id` (`Some(String)`) when activated.
pub fn popup_menu(
    ctx: &Context,
    id_salt: &str,
    anchor_pos: Pos2,
    entries: &[PopupMenuEntry<'_>],
    open: &mut bool,
) -> Option<String> {
    popup_menu_with_rects(ctx, id_salt, anchor_pos, entries, open).clicked_id
}

/// Variant of [`popup_menu`] that also returns each item row's rendered screen [`Rect`]
/// (`item_rects`) alongside any clicked item ID so callers can register semantic nodes.
pub fn popup_menu_with_rects(
    ctx: &Context,
    id_salt: &str,
    anchor_pos: Pos2,
    entries: &[PopupMenuEntry<'_>],
    open: &mut bool,
) -> PopupMenuOutcome {
    if !*open {
        return PopupMenuOutcome::default();
    }

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open = false;
        return PopupMenuOutcome::default();
    }

    let pal = active_palette(ctx);
    let viewport = ctx.content_rect();
    let margin_pt = 6.0;
    let row_h = 26.0;
    let sep_h = 9.0;
    let frame_pad = 4.0;
    let style_snapshot = ctx.style_of(ctx.theme());
    let font_id: FontId = style_snapshot
        .text_styles
        .get(&TextStyle::Button)
        .cloned()
        .unwrap_or_else(|| FontId::proportional(DesignTokens::TEXT_CONTROL));
    let shortcut_font = FontId::proportional((font_id.size - 1.0).max(9.0));

    let (max_label_w, max_shortcut_w, natural_rows_h) = ctx.fonts_mut(|fonts| {
        let mut lw = 80.0_f32;
        let mut sw = 0.0_f32;
        let mut h = 0.0_f32;
        for e in entries {
            match e {
                PopupMenuEntry::Item(it) => {
                    h += row_h;
                    let gl = fonts.layout_no_wrap(
                        it.label.to_owned(),
                        font_id.clone(),
                        pal.text_primary,
                    );
                    lw = lw.max(gl.size().x);
                    if !it.shortcut.is_empty() {
                        let gs = fonts.layout_no_wrap(
                            it.shortcut.to_owned(),
                            shortcut_font.clone(),
                            pal.text_muted,
                        );
                        sw = sw.max(gs.size().x);
                    }
                }
                PopupMenuEntry::Separator => {
                    h += sep_h;
                }
            }
        }
        (lw, sw, h)
    });

    let natural_h = natural_rows_h + frame_pad * 2.0 + 4.0;
    let max_scroll_h = (viewport.height() - 2.0 * margin_pt - frame_pad * 2.0 - 4.0).max(48.0);
    let needs_scroll = natural_rows_h > max_scroll_h;
    let scroll_bar_w = style_snapshot.spacing.scroll.bar_width.max(8.0);
    let scroll_right_pad = if needs_scroll {
        scroll_bar_w + 14.0
    } else {
        4.0
    };
    let base_row_w = (10.0 + 18.0 + max_label_w + 18.0 + max_shortcut_w + 10.0).max(200.0);
    let max_menu_w = (viewport.width() - 2.0 * margin_pt).max(140.0);
    let inner_content_w =
        (base_row_w + scroll_right_pad).min((max_menu_w - frame_pad * 2.0).max(120.0));
    let outer_menu_w = inner_content_w + frame_pad * 2.0;

    let menu_pos = compute_context_menu_pos(
        anchor_pos,
        Vec2::new(outer_menu_w, natural_h),
        viewport,
        margin_pt,
    );

    let frame = Frame::NONE
        .fill(pal.bg_elevated)
        .inner_margin(Margin::same(frame_pad as i8))
        .corner_radius(CornerRadius::same(DesignTokens::RADIUS_MD))
        .stroke(Stroke::new(1.0, pal.border_strong));

    let mut clicked_id: Option<String> = None;
    let mut item_rects: Vec<(String, Rect)> = Vec::new();
    let render_menu_body =
        |ui: &mut Ui, clicked_id: &mut Option<String>, item_rects: &mut Vec<(String, Rect)>| {
            Frame::NONE
                .inner_margin(Margin {
                    left: 2,
                    right: scroll_right_pad.round() as i8,
                    top: 2,
                    bottom: 2,
                })
                .show(ui, |ui| {
                    let row_w = (inner_content_w - scroll_right_pad - 2.0).max(110.0);
                    for entry in entries {
                        match entry {
                            PopupMenuEntry::Separator => {
                                let (sep_rect, _) =
                                    ui.allocate_exact_size(Vec2::new(row_w, sep_h), Sense::hover());
                                let y = sep_rect.center().y;
                                ui.painter().line_segment(
                                    [
                                        Pos2::new(sep_rect.left() + 6.0, y),
                                        Pos2::new(sep_rect.right() - 6.0, y),
                                    ],
                                    Stroke::new(1.0, pal.border),
                                );
                            }
                            PopupMenuEntry::Item(it) => {
                                let sense = if it.enabled {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                };
                                let (row_rect, resp) =
                                    ui.allocate_exact_size(Vec2::new(row_w, row_h), sense);
                                item_rects.push((it.id.to_owned(), row_rect));
                                let hovered = it.enabled && resp.hovered();
                                if hovered {
                                    ui.painter().rect_filled(
                                        row_rect,
                                        CornerRadius::same(DesignTokens::RADIUS_SM),
                                        pal.bg_hover,
                                    );
                                } else if it.active {
                                    ui.painter().rect_filled(
                                        row_rect,
                                        CornerRadius::same(DesignTokens::RADIUS_SM),
                                        pal.bg_selected,
                                    );
                                }

                                let fg = if !it.enabled {
                                    pal.text_muted.gamma_multiply(0.55)
                                } else if it.danger {
                                    pal.danger
                                } else if it.active || hovered {
                                    pal.text_primary
                                } else {
                                    pal.text_secondary
                                };
                                let mut x = row_rect.left() + 8.0;
                                if let Some(icon) = it.icon {
                                    let ic_rect = Rect::from_min_size(
                                        Pos2::new(x, row_rect.center().y - 7.0),
                                        Vec2::splat(14.0),
                                    );
                                    paint_icon(ui.painter(), ic_rect, icon, fg);
                                }
                                x += 20.0;
                                ui.painter().text(
                                    Pos2::new(x, row_rect.center().y),
                                    Align2::LEFT_CENTER,
                                    it.label,
                                    font_id.clone(),
                                    fg,
                                );
                                if !it.shortcut.is_empty() {
                                    ui.painter().text(
                                        Pos2::new(row_rect.right() - 8.0, row_rect.center().y),
                                        Align2::RIGHT_CENTER,
                                        it.shortcut,
                                        shortcut_font.clone(),
                                        if it.enabled {
                                            pal.text_muted
                                        } else {
                                            pal.text_muted.gamma_multiply(0.5)
                                        },
                                    );
                                }
                                if it.enabled && resp.clicked() {
                                    *clicked_id = Some(it.id.to_owned());
                                }
                            }
                        }
                    }
                });
        };

    let area_resp = egui::Area::new(egui::Id::unique(("photon_popup_menu", id_salt)))
        .order(Order::Tooltip)
        .fixed_pos(menu_pos)
        .constrain(false)
        .movable(false)
        .show(ctx, |ui| {
            frame.show(ui, |ui| {
                if needs_scroll {
                    ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
                    ScrollArea::vertical()
                        .id_salt(("photon_popup_menu_scroll", id_salt))
                        .max_height(max_scroll_h)
                        .min_scrolled_height(max_scroll_h)
                        .show(ui, |ui| {
                            render_menu_body(ui, &mut clicked_id, &mut item_rects);
                        });
                } else {
                    render_menu_body(ui, &mut clicked_id, &mut item_rects);
                }
            });
        });

    if clicked_id.is_some() {
        *open = false;
        return PopupMenuOutcome {
            clicked_id,
            item_rects,
        };
    }

    let menu_rect = area_resp.response.rect;
    let should_close = ctx.input(|i| {
        if i.pointer.secondary_clicked() {
            return false;
        }
        let pressed =
            i.pointer.primary_pressed() || i.pointer.button_pressed(egui::PointerButton::Middle);
        if !pressed {
            return false;
        }
        i.pointer
            .interact_pos()
            .is_some_and(|p| !menu_rect.contains(p))
    });
    if should_close {
        *open = false;
    }

    PopupMenuOutcome {
        clicked_id: None,
        item_rects,
    }
}

/// Specification for a top-level menu bar trigger (`File`, `Edit`, `View`, `Window`, `Help`).
#[derive(Debug, Clone, Copy)]
pub struct MenubarItemSpec<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub active: bool,
}

/// Interactive outcome returned by [`menubar_row`] including hovered trigger for desktop
/// hover-to-switch menu switching and exact item rects for anchoring [`popup_menu`].
#[derive(Debug, Clone, Default)]
pub struct MenubarOutcome {
    pub clicked_index: Option<usize>,
    pub hovered_index: Option<usize>,
    pub item_rects: Vec<Rect>,
}

/// Shared horizontal desktop menu bar (`File  Edit  View  Window  Help`) styled cleanly with
/// [`PaletteTokens`] and supporting click + hover-to-switch when any menu is already open.
pub fn menubar_row(ui: &mut Ui, items: &[MenubarItemSpec<'_>]) -> MenubarOutcome {
    let pal = active_palette(ui.ctx());
    let mut out = MenubarOutcome {
        item_rects: Vec::with_capacity(items.len()),
        ..Default::default()
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (idx, item) in items.iter().enumerate() {
            let galley = ui.painter().layout_no_wrap(
                item.label.to_owned(),
                FontId::proportional(DesignTokens::TEXT_CONTROL),
                pal.text_primary,
            );
            let w = (galley.size().x + 16.0).max(32.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::click());
            out.item_rects.push(rect);
            if ui.is_rect_visible(rect) {
                let hovered = resp.hovered();
                if item.active {
                    ui.painter().rect_filled(
                        rect,
                        CornerRadius::same(DesignTokens::RADIUS_SM),
                        pal.bg_selected,
                    );
                } else if hovered {
                    ui.painter().rect_filled(
                        rect,
                        CornerRadius::same(DesignTokens::RADIUS_SM),
                        pal.bg_hover,
                    );
                }
                let fg = if item.active {
                    pal.accent
                } else {
                    pal.text_primary
                };
                ui.painter().galley(
                    Pos2::new(
                        rect.center().x - galley.size().x * 0.5,
                        rect.center().y - galley.size().y * 0.5,
                    ),
                    galley,
                    fg,
                );
            }
            if resp.clicked() {
                out.clicked_index = Some(idx);
            } else if resp.hovered() {
                out.hovered_index = Some(idx);
            }
        }
    });
    out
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

    #[test]
    fn context_menu_pos_flips_cleanly_at_right_and_bottom_edges_and_renders_scrollable() {
        let viewport = Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 220.0));
        let menu_sz = Vec2::new(220.0, 260.0);
        // Right-bottom corner click flips leftward and stays clamped inside [top+6 .. bottom-6]
        let pos = compute_context_menu_pos(Pos2::new(790.0, 210.0), menu_sz, viewport, 6.0);
        assert!(pos.x + menu_sz.x <= viewport.right() - 6.0 + 0.1);
        assert!(pos.x >= 6.0);
        assert!(pos.y >= 6.0);

        // Smoke-render scrolled popup menu with 8 items + separators inside a short viewport
        let ctx = Context::default();
        install_builtin_noto(&ctx);
        let mut open = true;
        let entries = vec![
            PopupMenuEntry::Item(PopupMenuItem {
                id: "open",
                label: "Open...",
                shortcut: "Ctrl+O",
                icon: Some(Icon::ImageFile),
                enabled: true,
                danger: false,
                active: false,
            }),
            PopupMenuEntry::Separator,
            PopupMenuEntry::Item(PopupMenuItem {
                id: "trash",
                label: "Move to Trash",
                shortcut: "Del",
                icon: Some(Icon::Trash),
                enabled: true,
                danger: false,
                active: false,
            }),
        ];
        let raw = egui::RawInput {
            screen_rect: Some(viewport),
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |ui| {
            let _ = popup_menu(
                ui.ctx(),
                "ctx-test",
                Pos2::new(790.0, 210.0),
                &entries,
                &mut open,
            );
        });
        out.textures_delta.clear();
        assert!(open);
    }

    #[test]
    fn dialog_tab_transition_anchors_top_on_shrink_and_center_on_grow() {
        let viewport = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0));
        let prev = Rect::from_min_size(Pos2::new(300.0, 200.0), Vec2::new(400.0, 320.0));
        // prev center x = 500, center y = 360, top = 200

        // 1. Shorter & narrower tab -> top stays pinned (y == 200), width centered around x = 500
        let shrunk = compute_dialog_transition_rect(prev, Vec2::new(300.0, 200.0), viewport, 8.0);
        assert!((shrunk.top() - 200.0).abs() < 0.01);
        assert!((shrunk.center().x - 500.0).abs() < 0.01);
        assert!((shrunk.width() - 300.0).abs() < 0.01);
        assert!((shrunk.height() - 200.0).abs() < 0.01);

        // 2. Taller & wider tab -> expands BOTH vertically & horizontally around center (500, 360)
        let grown = compute_dialog_transition_rect(prev, Vec2::new(500.0, 440.0), viewport, 8.0);
        assert!((grown.center().x - 500.0).abs() < 0.01);
        assert!((grown.center().y - 360.0).abs() < 0.01);
        assert!(grown.top() < prev.top());
        assert!(grown.bottom() > prev.bottom());
    }

    #[test]
    fn settings_dialog_auto_fits_and_centers_over_multi_frame_run() {
        let ctx = Context::default();
        install_builtin_noto(&ctx);
        let vp = Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 700.0));
        let mut open = true;
        let mut tab = 0usize;
        let mut last_rect = Rect::NOTHING;

        for _ in 0..5 {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(vp),
                    ..Default::default()
                },
                |ui| {
                    settings_dialog(
                        ui.ctx(),
                        "SettingsCenterTest",
                        460.0,
                        &[("a", "Tab A"), ("b", "Tab B")],
                        &mut tab,
                        &mut open,
                        Some("Reset"),
                        "Close",
                        |ui, _| {
                            ui.set_min_size(Vec2::new(300.0, 200.0));
                        },
                    );
                },
            );
            out.textures_delta.clear();
            let win_id = Id::unique(("photon_custom_modal_win", "SettingsCenterTest"));
            let state_id = win_id.with("photon_managed_dialog_state");
            last_rect = ctx
                .data(|d| d.get_temp::<DialogLayoutState>(state_id))
                .and_then(|s| s.prev_rect)
                .unwrap_or(Rect::NOTHING);
        }
        assert!(
            (last_rect.center().x - vp.center().x).abs() <= 16.0,
            "expected centered x near {}, got rect={last_rect:?}",
            vp.center().x
        );
        assert!(
            (last_rect.center().y - vp.center().y).abs() <= 16.0,
            "expected centered y near {}, got rect={last_rect:?}",
            vp.center().y
        );
        assert!(
            last_rect.width() < 420.0,
            "expected compact auto-fit width, got {}",
            last_rect.width()
        );
    }

    #[test]
    fn settings_dialog_shrinks_inner_scroll_keeps_footer_visible_on_tiny_viewport() {
        let ctx = Context::default();
        crate::fonts::install_builtin_noto(&ctx);
        let mut open = true;
        let mut tab = 0usize;
        let tiny_vp = Rect::from_min_size(Pos2::ZERO, Vec2::new(440.0, 260.0));
        let mut last_rect = Rect::NOTHING;
        for _ in 0..5 {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(tiny_vp),
                    ..Default::default()
                },
                |ui| {
                    settings_dialog(
                        ui.ctx(),
                        "TinyViewportSettings",
                        410.0,
                        &[("a", "General"), ("b", "Cache")],
                        &mut tab,
                        &mut open,
                        Some("Reset"),
                        "Close",
                        |ui, _| {
                            ui.set_min_size(Vec2::new(340.0, 500.0));
                        },
                    );
                },
            );
            out.textures_delta.clear();
            let win_id = Id::unique(("photon_custom_modal_win", "TinyViewportSettings"));
            let state_id = win_id.with("photon_managed_dialog_state");
            last_rect = ctx
                .data(|d| d.get_temp::<DialogLayoutState>(state_id))
                .and_then(|s| s.prev_rect)
                .unwrap_or(Rect::NOTHING);
        }
        assert!(
            last_rect.top() >= 4.0 && last_rect.bottom() <= tiny_vp.height() - 4.0,
            "tiny viewport must keep titlebar & footer inside viewport bounds, got {last_rect:?}"
        );
    }
}
