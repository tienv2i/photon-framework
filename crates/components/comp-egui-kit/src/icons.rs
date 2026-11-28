//! Crisp, DPI-independent vector icons painted directly with `egui::Painter`.
//!
//! Eliminates font-glyph tofu (`▯`) across minimal Linux containers, GNOME, KDE, and Windows.

use egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    FolderOpen,
    ChevronLeft,
    ChevronRight,
    ZoomIn,
    ZoomOut,
    FitView,
    Filmstrip,
    Sliders,
    Info,
    Close,
}

pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let side = rect.width().min(rect.height()).max(8.0);
    let r = Rect::from_center_size(rect.center(), Vec2::splat(side));
    let stroke_w = (side * 0.11).clamp(1.3, 2.2);
    let stroke = Stroke::new(stroke_w, color);
    let c = r.center();

    match icon {
        Icon::ChevronLeft => {
            let dx = side * 0.18;
            let dy = side * 0.30;
            let p_top = Pos2::new(c.x + dx, c.y - dy);
            let p_mid = Pos2::new(c.x - dx, c.y);
            let p_bot = Pos2::new(c.x + dx, c.y + dy);
            painter.line_segment([p_top, p_mid], stroke);
            painter.line_segment([p_mid, p_bot], stroke);
        }
        Icon::ChevronRight => {
            let dx = side * 0.18;
            let dy = side * 0.30;
            let p_top = Pos2::new(c.x - dx, c.y - dy);
            let p_mid = Pos2::new(c.x + dx, c.y);
            let p_bot = Pos2::new(c.x - dx, c.y + dy);
            painter.line_segment([p_top, p_mid], stroke);
            painter.line_segment([p_mid, p_bot], stroke);
        }
        Icon::ZoomIn | Icon::ZoomOut => {
            let rad = side * 0.26;
            let lens_c = Pos2::new(c.x - side * 0.06, c.y - side * 0.06);
            painter.circle_stroke(lens_c, rad, stroke);
            let h_start = lens_c + Vec2::splat(rad * 0.72);
            let h_end = Pos2::new(c.x + side * 0.34, c.y + side * 0.34);
            painter.line_segment([h_start, h_end], stroke);
            let bar = rad * 0.52;
            painter.line_segment(
                [
                    Pos2::new(lens_c.x - bar, lens_c.y),
                    Pos2::new(lens_c.x + bar, lens_c.y),
                ],
                stroke,
            );
            if icon == Icon::ZoomIn {
                painter.line_segment(
                    [
                        Pos2::new(lens_c.x, lens_c.y - bar),
                        Pos2::new(lens_c.x, lens_c.y + bar),
                    ],
                    stroke,
                );
            }
        }
        Icon::FitView => {
            let m = side * 0.16;
            let arm = side * 0.20;
            let box_r = r.shrink(m);
            // Four corner brackets
            let tl = box_r.left_top();
            let tr = box_r.right_top();
            let bl = box_r.left_bottom();
            let br = box_r.right_bottom();
            painter.line_segment([tl, Pos2::new(tl.x + arm, tl.y)], stroke);
            painter.line_segment([tl, Pos2::new(tl.x, tl.y + arm)], stroke);
            painter.line_segment([tr, Pos2::new(tr.x - arm, tr.y)], stroke);
            painter.line_segment([tr, Pos2::new(tr.x, tr.y + arm)], stroke);
            painter.line_segment([bl, Pos2::new(bl.x + arm, bl.y)], stroke);
            painter.line_segment([bl, Pos2::new(bl.x, bl.y - arm)], stroke);
            painter.line_segment([br, Pos2::new(br.x - arm, br.y)], stroke);
            painter.line_segment([br, Pos2::new(br.x, br.y - arm)], stroke);
        }
        Icon::FolderOpen => {
            let box_r = Rect::from_min_max(
                Pos2::new(r.left() + side * 0.12, r.top() + side * 0.28),
                Pos2::new(r.right() - side * 0.12, r.bottom() - side * 0.16),
            );
            let tab_top = r.top() + side * 0.18;
            painter.line_segment(
                [
                    Pos2::new(box_r.left(), box_r.top()),
                    Pos2::new(box_r.left() + side * 0.06, tab_top),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(box_r.left() + side * 0.06, tab_top),
                    Pos2::new(box_r.left() + side * 0.34, tab_top),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(box_r.left() + side * 0.34, tab_top),
                    Pos2::new(box_r.left() + side * 0.42, box_r.top()),
                ],
                stroke,
            );
            painter.rect_stroke(box_r, 2.0, stroke, egui::StrokeKind::Middle);
        }
        Icon::Filmstrip => {
            let box_r = Rect::from_min_max(
                Pos2::new(r.left() + side * 0.12, r.top() + side * 0.24),
                Pos2::new(r.right() - side * 0.12, r.bottom() - side * 0.24),
            );
            painter.rect_stroke(box_r, 2.0, stroke, egui::StrokeKind::Middle);
            let w = box_r.width();
            for frac in [0.33_f32, 0.67] {
                let x = box_r.left() + w * frac;
                painter.line_segment(
                    [Pos2::new(x, box_r.top()), Pos2::new(x, box_r.bottom())],
                    stroke,
                );
            }
        }
        Icon::Sliders => {
            for (i, knob_t) in [0.30_f32, 0.70, 0.45].into_iter().enumerate() {
                let y = r.top() + side * (0.24 + (i as f32) * 0.26);
                let x0 = r.left() + side * 0.16;
                let x1 = r.right() - side * 0.16;
                painter.line_segment([Pos2::new(x0, y), Pos2::new(x1, y)], stroke);
                let kx = x0 + (x1 - x0) * knob_t;
                painter.circle_filled(Pos2::new(kx, y), side * 0.09, color);
            }
        }
        Icon::Info => {
            painter.circle_stroke(c, side * 0.36, stroke);
            painter.circle_filled(Pos2::new(c.x, c.y - side * 0.15), stroke_w * 0.85, color);
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y - side * 0.02),
                    Pos2::new(c.x, c.y + side * 0.22),
                ],
                stroke,
            );
        }
        Icon::Close => {
            let d = side * 0.24;
            painter.line_segment(
                [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)],
                stroke,
            );
        }
    }
}
