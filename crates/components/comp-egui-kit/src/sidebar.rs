//! Shared right-side dockable Sidebar container & reorderable/collapsible Panel cards (`L2`).
//!
//! Designed for reuse across Photon applications (`Viewer`, `Browser`, `Editor`) so multiple
//! domain panels (`Inspector`, `Color & Light`, future `Layers`, `Histogram`) share one clean,
//! scrollable dock with:
//! - Per-panel title bar (collapse chevron, icon, title, drag/button up-down reordering)
//! - Conditional `Options` button (strictly hidden when `has_options == false`)
//! - Per-panel Close button (`✕`), hiding the sidebar automatically when 0 panels remain open.

use std::collections::BTreeSet;

use egui::{
    Align, CornerRadius, Frame, Layout, Margin, Pos2, Rect, Response, RichText, ScrollArea, Sense,
    Stroke, StrokeKind, Ui, Vec2,
};

use crate::icons::{Icon, paint_icon};
use crate::theme::{DesignTokens, active_palette};

/// Tracks panel vertical stacking order, collapsed state, and live drag-reorder state.
#[derive(Debug, Clone, Default)]
pub struct SidebarDockState {
    order: Vec<String>,
    collapsed: BTreeSet<String>,
    dragging_id: Option<String>,
}

impl SidebarDockState {
    pub fn new(default_order: &[&str]) -> Self {
        Self {
            order: default_order.iter().map(|s| (*s).to_owned()).collect(),
            collapsed: BTreeSet::new(),
            dragging_id: None,
        }
    }

    /// Return `active_ids` sorted by current sidebar dock order, appending any unseen IDs at the end.
    pub fn ordered_visible_ids<'a>(&mut self, active_ids: &[&'a str]) -> Vec<&'a str> {
        for &id in active_ids {
            if !self.order.iter().any(|existing| existing == id) {
                self.order.push(id.to_owned());
            }
        }
        let mut out = Vec::with_capacity(active_ids.len());
        for existing in &self.order {
            if let Some(&id) = active_ids.iter().find(|&&cand| cand == existing) {
                out.push(id);
            }
        }
        out
    }

    pub fn is_collapsed(&self, id: &str) -> bool {
        self.collapsed.contains(id)
    }

    pub fn set_collapsed(&mut self, id: &str, collapsed: bool) {
        if collapsed {
            self.collapsed.insert(id.to_owned());
        } else {
            self.collapsed.remove(id);
        }
    }

    /// Move `id` one visible slot up (`delta = -1`) or down (`delta = +1`) inside the sidebar.
    pub fn move_step(&mut self, id: &str, visible_ids: &[&str], delta: isize) -> bool {
        let Some(vis_pos) = visible_ids.iter().position(|&v| v == id) else {
            return false;
        };
        let target_vis = (vis_pos as isize) + delta;
        if target_vis < 0 || target_vis >= visible_ids.len() as isize {
            return false;
        }
        let neighbor_id = visible_ids[target_vis as usize];
        let Some(idx_a) = self.order.iter().position(|s| s == id) else {
            return false;
        };
        let Some(idx_b) = self.order.iter().position(|s| s == neighbor_id) else {
            return false;
        };
        self.order.swap(idx_a, idx_b);
        true
    }

    /// Reorder `dragged_id` directly before or after `target_id` inside `self.order`.
    pub fn move_relative(&mut self, dragged_id: &str, target_id: &str, place_after: bool) -> bool {
        if dragged_id == target_id {
            return false;
        }
        let Some(from_idx) = self.order.iter().position(|s| s == dragged_id) else {
            return false;
        };
        let item = self.order.remove(from_idx);
        let Some(target_idx) = self.order.iter().position(|s| s == target_id) else {
            self.order.push(item);
            return false;
        };
        let insert_idx = if place_after {
            target_idx + 1
        } else {
            target_idx
        };
        self.order.insert(insert_idx.min(self.order.len()), item);
        true
    }

    pub fn dragging_id(&self) -> Option<&str> {
        self.dragging_id.as_deref()
    }

    pub fn set_dragging_id(&mut self, id: Option<&str>) {
        self.dragging_id = id.map(ToOwned::to_owned);
    }
}

/// Interaction output returned by [`sidebar_panel`].
pub struct SidebarPanelOutcome {
    pub response: Response,
    pub close_clicked: bool,
    pub options_clicked: bool,
    pub options_anchor: Option<Pos2>,
    pub move_delta: isize,
    pub header_rect: Rect,
    pub header_drag_started: bool,
    pub header_dragging: bool,
    pub header_drag_stopped: bool,
}

/// Descriptor for a single panel inside [`sidebar_container`].
#[derive(Debug, Clone, Copy)]
pub struct SidebarPanelSpec<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub icon: Option<Icon>,
    pub has_options: bool,
}

fn header_micro_btn(ui: &mut Ui, icon: Icon, enabled: bool, tooltip: &str) -> Response {
    let pal = active_palette(ui.ctx());
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), sense);
    if ui.is_rect_visible(rect) {
        if enabled && resp.is_pointer_button_down_on() {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(4), pal.bg_pressed);
        } else if enabled && resp.hovered() {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(4), pal.bg_hover);
        }
        let fg = if !enabled {
            pal.text_muted.gamma_multiply(0.35)
        } else if resp.hovered() {
            pal.text_primary
        } else {
            pal.text_secondary
        };
        paint_icon(
            ui.painter(),
            Rect::from_center_size(rect.center(), Vec2::splat(11.5)),
            icon,
            fg,
        );
    }
    if enabled && !tooltip.is_empty() {
        resp.on_hover_text(tooltip)
    } else {
        resp
    }
}

/// Render the outer dockable Right Sidebar panel (`top_inset_pt` / `bottom_inset_pt` leave room
/// for overlay toolbars & status bars) containing scrollable child panels.
pub fn sidebar_container(
    ui: &mut Ui,
    id_salt: &str,
    top_inset_pt: f32,
    bottom_inset_pt: f32,
    default_width_pt: f32,
    add_panels: impl FnOnce(&mut Ui),
) -> Response {
    let pal = active_palette(ui.ctx());
    let frame = Frame::NONE
        .fill(pal.bg_app)
        .inner_margin(Margin {
            left: 8,
            right: 8,
            top: top_inset_pt.round().max(0.0) as i8,
            bottom: bottom_inset_pt.round().max(0.0) as i8,
        })
        .stroke(Stroke::new(1.0, pal.border));

    let resp = egui::Panel::right(id_salt)
        .default_size(default_width_pt)
        .size_range(235.0..=400.0)
        .frame(frame)
        .show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt(("photon_sidebar_scroll", id_salt))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    add_panels(ui);
                });
        });

    resp.response
}

/// Reusable collapsible/reorderable Sidebar Panel card component:
/// - Title bar with optional icon, clickable collapse chevron, draggable header, Up/Down move
///   arrows, conditional `Options` button (hidden unless `spec.has_options == true`), and `Close`.
/// - Padded inner content area rendered whenever `!collapsed`.
#[allow(clippy::too_many_arguments)]
pub fn sidebar_panel(
    ui: &mut Ui,
    spec: SidebarPanelSpec<'_>,
    collapsed: &mut bool,
    can_move_up: bool,
    can_move_down: bool,
    add_body: impl FnOnce(&mut Ui),
) -> SidebarPanelOutcome {
    let pal = active_palette(ui.ctx());
    let mut close_clicked = false;
    let mut options_clicked = false;
    let mut options_anchor: Option<Pos2> = None;
    let mut move_delta: isize = 0;
    let mut header_rect = Rect::NOTHING;
    let mut header_drag_started = false;
    let mut header_dragging = false;
    let mut header_drag_stopped = false;

    let card_frame = Frame::NONE
        .fill(pal.bg_surface)
        .corner_radius(CornerRadius::same(DesignTokens::RADIUS_MD))
        .stroke(Stroke::new(1.0, pal.border));

    let card_resp = card_frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());

        // Title bar strip
        let hdr_frame = Frame::NONE
            .fill(pal.bg_elevated)
            .inner_margin(Margin::symmetric(8, 5))
            .corner_radius(CornerRadius {
                nw: DesignTokens::RADIUS_MD,
                ne: DesignTokens::RADIUS_MD,
                sw: if *collapsed {
                    DesignTokens::RADIUS_MD
                } else {
                    0
                },
                se: if *collapsed {
                    DesignTokens::RADIUS_MD
                } else {
                    0
                },
            });

        let hdr_out = hdr_frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                // Right-side controls first so left title area takes remaining width cleanly
                let mut right_edge_x = ui.max_rect().right();
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;

                    let close_btn = header_micro_btn(ui, Icon::Close, true, "Close panel");
                    if close_btn.clicked() {
                        close_clicked = true;
                    }

                    // Conditional Options button: ONLY shown when `spec.has_options == true`!
                    if spec.has_options {
                        let opt_btn =
                            header_micro_btn(ui, Icon::MoreHorizontal, true, "Panel options");
                        if opt_btn.clicked() {
                            options_clicked = true;
                            options_anchor =
                                Some(Pos2::new(opt_btn.rect.left(), opt_btn.rect.bottom() + 4.0));
                        }
                    }

                    if header_micro_btn(ui, Icon::ChevronDown, can_move_down, "Move panel down")
                        .clicked()
                    {
                        move_delta = 1;
                    }
                    if header_micro_btn(ui, Icon::ChevronUp, can_move_up, "Move panel up").clicked()
                    {
                        move_delta = -1;
                    }

                    // Left side: Collapse chevron + Icon + Title (draggable to reorder!)
                    let title_zone_w = (ui.available_width()).max(40.0);
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.set_max_width(title_zone_w);
                        let toggle_ic = if *collapsed {
                            Icon::ChevronRight
                        } else {
                            Icon::ChevronDown
                        };
                        if header_micro_btn(
                            ui,
                            toggle_ic,
                            true,
                            if *collapsed { "Expand" } else { "Collapse" },
                        )
                        .clicked()
                        {
                            *collapsed = !*collapsed;
                        }
                        if let Some(ic) = spec.icon {
                            let (ic_r, _) =
                                ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                            paint_icon(ui.painter(), ic_r, ic, pal.text_secondary);
                        }
                        let drag_lbl = ui.add(
                            egui::Label::new(
                                RichText::new(spec.title).strong().color(pal.text_primary),
                            )
                            .truncate()
                            .sense(Sense::click_and_drag()),
                        );
                        if drag_lbl.double_clicked() {
                            *collapsed = !*collapsed;
                        }
                        header_drag_started = drag_lbl.drag_started();
                        header_dragging = drag_lbl.dragged();
                        header_drag_stopped = drag_lbl.drag_stopped();
                        let _ = drag_lbl
                            .on_hover_cursor(egui::CursorIcon::Grab)
                            .on_hover_text("Drag to reorder or double-click to collapse");
                    });
                    right_edge_x = close_btn.rect.right();
                });
                let _ = (right_edge_x, spec.id);
            });
        });
        header_rect = hdr_out.response.rect;

        if !*collapsed {
            ui.painter().line_segment(
                [
                    Pos2::new(card_outer_left(header_rect), header_rect.bottom()),
                    Pos2::new(header_rect.right(), header_rect.bottom()),
                ],
                Stroke::new(1.0, pal.border),
            );
            Frame::NONE.inner_margin(Margin::same(10)).show(ui, |ui| {
                add_body(ui);
            });
        }
    });

    if header_dragging {
        ui.painter().rect_stroke(
            card_resp.response.rect,
            CornerRadius::same(DesignTokens::RADIUS_MD),
            Stroke::new(1.5, pal.accent),
            StrokeKind::Inside,
        );
    }

    SidebarPanelOutcome {
        response: card_resp.response,
        close_clicked,
        options_clicked,
        options_anchor,
        move_delta,
        header_rect,
        header_drag_started,
        header_dragging,
        header_drag_stopped,
    }
}

fn card_outer_left(rect: Rect) -> f32 {
    rect.left()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_dock_reorders_stepwise_and_hides_options_unless_enabled() {
        let mut dock = SidebarDockState::new(&["inspector", "color_adjust"]);
        let vis = dock.ordered_visible_ids(&["inspector", "color_adjust"]);
        assert_eq!(vis, vec!["inspector", "color_adjust"]);

        assert!(dock.move_step("color_adjust", &vis, -1));
        assert_eq!(
            dock.ordered_visible_ids(&["inspector", "color_adjust"]),
            vec!["color_adjust", "inspector"]
        );

        let ctx = egui::Context::default();
        crate::fonts::install_builtin_noto(&ctx);
        let mut collapsed = false;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            sidebar_container(ui, "test-sidebar", 36.0, 24.0, 265.0, |ui| {
                let r1 = sidebar_panel(
                    ui,
                    SidebarPanelSpec {
                        id: "no-opt",
                        title: "Inspector",
                        icon: Some(Icon::Info),
                        has_options: false,
                    },
                    &mut collapsed,
                    false,
                    true,
                    |ui| {
                        ui.label("Metadata");
                    },
                );
                assert!(!r1.options_clicked && r1.options_anchor.is_none());

                let r2 = sidebar_panel(
                    ui,
                    SidebarPanelSpec {
                        id: "with-opt",
                        title: "Color & Light",
                        icon: Some(Icon::ColorTune),
                        has_options: true,
                    },
                    &mut collapsed,
                    true,
                    false,
                    |ui| {
                        ui.label("Sliders");
                    },
                );
                assert!(!r2.close_clicked);
            });
        });
        out.textures_delta.clear();
    }
}
