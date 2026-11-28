//! Crisp, DPI-independent vector icons painted directly with `egui::Painter`.
//!
//! Eliminates font-glyph tofu (`▯`) across minimal Linux containers, GNOME, KDE, and Windows.

use egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    ImageFile,
    FolderOpen,
    Refresh,
    ChevronLeft,
    ChevronRight,
    ChevronUp,
    ChevronDown,
    ZoomIn,
    ZoomOut,
    ActualSize,
    FitView,
    Fullscreen,
    FullscreenExit,
    RotateLeft,
    RotateRight,
    ResetRotate,
    FlipHorizontal,
    FlipVertical,
    ColorTune,
    MoreHorizontal,
    Copy,
    CopyPath,
    ExternalOpen,
    CopyTo,
    MoveTo,
    Trash,
    DeleteForever,
    Filmstrip,
    ViewSingle,
    ViewDual,
    ViewManhwa,
    Sliders,
    Settings,
    Info,
    Pin,
    Close,
}

pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let side = rect.width().min(rect.height()).max(8.0);
    let r = Rect::from_center_size(rect.center(), Vec2::splat(side));
    let stroke_w = (side * 0.11).clamp(1.3, 2.2);
    let stroke = Stroke::new(stroke_w, color);
    let c = r.center();

    match icon {
        Icon::ImageFile => {
            let box_r = Rect::from_min_max(
                Pos2::new(r.left() + side * 0.14, r.top() + side * 0.16),
                Pos2::new(r.right() - side * 0.14, r.bottom() - side * 0.16),
            );
            painter.rect_stroke(box_r, 2.0, stroke, egui::StrokeKind::Middle);
            painter.circle_filled(
                Pos2::new(
                    box_r.left() + box_r.width() * 0.30,
                    box_r.top() + box_r.height() * 0.32,
                ),
                side * 0.075,
                color,
            );
            let y_base = box_r.bottom() - box_r.height() * 0.18;
            let p1 = Pos2::new(box_r.left() + box_r.width() * 0.14, y_base);
            let p2 = Pos2::new(
                box_r.left() + box_r.width() * 0.44,
                box_r.top() + box_r.height() * 0.48,
            );
            let p3 = Pos2::new(
                box_r.left() + box_r.width() * 0.62,
                box_r.top() + box_r.height() * 0.68,
            );
            let p4 = Pos2::new(
                box_r.left() + box_r.width() * 0.76,
                box_r.top() + box_r.height() * 0.54,
            );
            let p5 = Pos2::new(box_r.right() - box_r.width() * 0.12, y_base);
            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p2, p3], stroke);
            painter.line_segment([p3, p4], stroke);
            painter.line_segment([p4, p5], stroke);
        }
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
        Icon::ChevronUp => {
            let dx = side * 0.30;
            let dy = side * 0.18;
            let p_left = Pos2::new(c.x - dx, c.y + dy);
            let p_mid = Pos2::new(c.x, c.y - dy);
            let p_right = Pos2::new(c.x + dx, c.y + dy);
            painter.line_segment([p_left, p_mid], stroke);
            painter.line_segment([p_mid, p_right], stroke);
        }
        Icon::ChevronDown => {
            let dx = side * 0.30;
            let dy = side * 0.18;
            let p_left = Pos2::new(c.x - dx, c.y - dy);
            let p_mid = Pos2::new(c.x, c.y + dy);
            let p_right = Pos2::new(c.x + dx, c.y - dy);
            painter.line_segment([p_left, p_mid], stroke);
            painter.line_segment([p_mid, p_right], stroke);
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
        Icon::ActualSize => {
            let box_r = Rect::from_min_max(
                Pos2::new(r.left() + side * 0.14, r.top() + side * 0.22),
                Pos2::new(r.right() - side * 0.14, r.bottom() - side * 0.22),
            );
            painter.rect_stroke(box_r, 2.0, stroke, egui::StrokeKind::Middle);
            let h = side * 0.26;
            let lx = c.x - side * 0.17;
            let rx = c.x + side * 0.17;
            painter.line_segment(
                [Pos2::new(lx, c.y - h * 0.5), Pos2::new(lx, c.y + h * 0.5)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(rx, c.y - h * 0.5), Pos2::new(rx, c.y + h * 0.5)],
                stroke,
            );
            painter.circle_filled(Pos2::new(c.x, c.y - side * 0.06), stroke_w * 0.65, color);
            painter.circle_filled(Pos2::new(c.x, c.y + side * 0.06), stroke_w * 0.65, color);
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
        Icon::Fullscreen => {
            let m = side * 0.14;
            let arm = side * 0.22;
            let b = r.shrink(m);
            let tl = b.left_top();
            let tr = b.right_top();
            let bl = b.left_bottom();
            let br = b.right_bottom();
            for (corner, sx, sy) in [
                (tl, 1.0, 1.0),
                (tr, -1.0, 1.0),
                (bl, 1.0, -1.0),
                (br, -1.0, -1.0),
            ] {
                painter.line_segment([corner, Pos2::new(corner.x + sx * arm, corner.y)], stroke);
                painter.line_segment([corner, Pos2::new(corner.x, corner.y + sy * arm)], stroke);
                painter.line_segment(
                    [
                        corner,
                        Pos2::new(corner.x + sx * arm * 0.9, corner.y + sy * arm * 0.9),
                    ],
                    stroke,
                );
            }
        }
        Icon::FullscreenExit => {
            let m = side * 0.28;
            let arm = side * 0.18;
            let b = r.shrink(m);
            let tl = b.left_top();
            let tr = b.right_top();
            let bl = b.left_bottom();
            let br = b.right_bottom();
            for (corner, sx, sy) in [
                (tl, -1.0, -1.0),
                (tr, 1.0, -1.0),
                (bl, -1.0, 1.0),
                (br, 1.0, 1.0),
            ] {
                painter.line_segment([corner, Pos2::new(corner.x + sx * arm, corner.y)], stroke);
                painter.line_segment([corner, Pos2::new(corner.x, corner.y + sy * arm)], stroke);
            }
        }
        Icon::RotateLeft | Icon::RotateRight => {
            let rad = side * 0.30;
            let steps = 16usize;
            let ccw = icon == Icon::RotateLeft;
            let (a0, a1) = if ccw {
                (
                    -std::f32::consts::FRAC_PI_4 * 3.0,
                    std::f32::consts::PI * 0.85,
                )
            } else {
                (-std::f32::consts::FRAC_PI_4, -std::f32::consts::PI * 1.85)
            };
            let pts: Vec<Pos2> = (0..=steps)
                .map(|i| {
                    let t = (i as f32) / (steps as f32);
                    let ang = a0 + (a1 - a0) * t;
                    Pos2::new(c.x + rad * ang.cos(), c.y + rad * ang.sin())
                })
                .collect();
            for pair in pts.windows(2) {
                painter.line_segment([pair[0], pair[1]], stroke);
            }
            let tip = pts[0];
            let aw = side * 0.14;
            if ccw {
                painter.line_segment([tip, Pos2::new(tip.x + aw, tip.y)], stroke);
                painter.line_segment([tip, Pos2::new(tip.x, tip.y - aw)], stroke);
            } else {
                painter.line_segment([tip, Pos2::new(tip.x - aw, tip.y)], stroke);
                painter.line_segment([tip, Pos2::new(tip.x, tip.y - aw)], stroke);
            }
        }
        Icon::ResetRotate => {
            let rad = side * 0.29;
            let steps = 16usize;
            let a0 = -std::f32::consts::FRAC_PI_2;
            let a1 = std::f32::consts::PI * 1.15;
            let pts: Vec<Pos2> = (0..=steps)
                .map(|i| {
                    let t = (i as f32) / (steps as f32);
                    let ang = a0 + (a1 - a0) * t;
                    Pos2::new(c.x + rad * ang.cos(), c.y + rad * ang.sin())
                })
                .collect();
            for pair in pts.windows(2) {
                painter.line_segment([pair[0], pair[1]], stroke);
            }
            let tip = pts[0];
            let aw = side * 0.13;
            painter.line_segment([tip, Pos2::new(tip.x - aw, tip.y - aw * 0.6)], stroke);
            painter.line_segment([tip, Pos2::new(tip.x - aw * 0.6, tip.y + aw)], stroke);
            painter.circle_filled(c, side * 0.08, color);
        }
        Icon::FlipHorizontal => {
            // Dashed/solid vertical axis + mirrored left/right triangles
            painter.line_segment(
                [
                    Pos2::new(c.x, r.top() + side * 0.14),
                    Pos2::new(c.x, r.bottom() - side * 0.14),
                ],
                stroke,
            );
            let gap = side * 0.10;
            let dx = side * 0.30;
            let dy = side * 0.24;
            let l_pts = vec![
                Pos2::new(c.x - gap, c.y - dy),
                Pos2::new(c.x - gap - dx, c.y),
                Pos2::new(c.x - gap, c.y + dy),
            ];
            painter.add(egui::Shape::closed_line(l_pts, stroke));
            let r_pts = vec![
                Pos2::new(c.x + gap, c.y - dy),
                Pos2::new(c.x + gap + dx, c.y),
                Pos2::new(c.x + gap, c.y + dy),
            ];
            painter.add(egui::Shape::closed_line(r_pts, stroke));
        }
        Icon::FlipVertical => {
            painter.line_segment(
                [
                    Pos2::new(r.left() + side * 0.14, c.y),
                    Pos2::new(r.right() - side * 0.14, c.y),
                ],
                stroke,
            );
            let gap = side * 0.10;
            let dx = side * 0.24;
            let dy = side * 0.30;
            let t_pts = vec![
                Pos2::new(c.x - dx, c.y - gap),
                Pos2::new(c.x, c.y - gap - dy),
                Pos2::new(c.x + dx, c.y - gap),
            ];
            painter.add(egui::Shape::closed_line(t_pts, stroke));
            let b_pts = vec![
                Pos2::new(c.x - dx, c.y + gap),
                Pos2::new(c.x, c.y + gap + dy),
                Pos2::new(c.x + dx, c.y + gap),
            ];
            painter.add(egui::Shape::closed_line(b_pts, stroke));
        }
        Icon::ColorTune => {
            let rad = side * 0.34;
            painter.circle_stroke(c, rad, stroke);
            // Half-moon / contrast arc + gleam ray
            let rays = [
                (
                    Pos2::new(c.x, c.y - rad * 0.55),
                    Pos2::new(c.x, c.y + rad * 0.55),
                ),
                (
                    Pos2::new(c.x, c.y),
                    Pos2::new(c.x + rad * 0.72, c.y - rad * 0.42),
                ),
                (
                    Pos2::new(c.x, c.y + rad * 0.30),
                    Pos2::new(c.x + rad * 0.78, c.y + rad * 0.08),
                ),
            ];
            for (a, b) in rays {
                painter.line_segment([a, b], stroke);
            }
        }
        Icon::MoreHorizontal => {
            let dot_r = (side * 0.085).max(1.5);
            for dx in [-side * 0.28, 0.0, side * 0.28] {
                painter.circle_filled(Pos2::new(c.x + dx, c.y), dot_r, color);
            }
        }
        Icon::Copy => {
            let back = Rect::from_min_max(
                Pos2::new(r.left() + side * 0.16, r.top() + side * 0.14),
                Pos2::new(r.right() - side * 0.28, r.bottom() - side * 0.28),
            );
            let front = Rect::from_min_max(
                Pos2::new(r.left() + side * 0.30, r.top() + side * 0.28),
                Pos2::new(r.right() - side * 0.14, r.bottom() - side * 0.14),
            );
            painter.rect_stroke(front, 1.5, stroke, egui::StrokeKind::Middle);
            painter.line_segment([back.left_bottom(), back.left_top()], stroke);
            painter.line_segment([back.left_top(), back.right_top()], stroke);
        }
        Icon::CopyPath => {
            let w = side * 0.24;
            let h = side * 0.14;
            let left = Rect::from_center_size(Pos2::new(c.x - side * 0.12, c.y), Vec2::new(w, h));
            let right = Rect::from_center_size(Pos2::new(c.x + side * 0.12, c.y), Vec2::new(w, h));
            painter.rect_stroke(left, 3.0, stroke, egui::StrokeKind::Middle);
            painter.rect_stroke(right, 3.0, stroke, egui::StrokeKind::Middle);
        }
        Icon::ExternalOpen => {
            let box_r = Rect::from_min_max(
                Pos2::new(r.left() + side * 0.16, r.top() + side * 0.26),
                Pos2::new(r.right() - side * 0.22, r.bottom() - side * 0.14),
            );
            painter.line_segment(
                [box_r.left_top(), Pos2::new(c.x + side * 0.04, box_r.top())],
                stroke,
            );
            painter.line_segment([box_r.left_top(), box_r.left_bottom()], stroke);
            painter.line_segment([box_r.left_bottom(), box_r.right_bottom()], stroke);
            painter.line_segment(
                [box_r.right_bottom(), Pos2::new(box_r.right(), c.y)],
                stroke,
            );
            let tip = Pos2::new(r.right() - side * 0.14, r.top() + side * 0.14);
            let aw = side * 0.18;
            painter.line_segment(
                [Pos2::new(c.x - side * 0.02, c.y + side * 0.04), tip],
                stroke,
            );
            painter.line_segment([tip, Pos2::new(tip.x - aw, tip.y)], stroke);
            painter.line_segment([tip, Pos2::new(tip.x, tip.y + aw)], stroke);
        }
        Icon::CopyTo | Icon::MoveTo => {
            let box_r = Rect::from_min_max(
                Pos2::new(r.left() + side * 0.34, r.top() + side * 0.20),
                Pos2::new(r.right() - side * 0.14, r.bottom() - side * 0.20),
            );
            painter.rect_stroke(box_r, 1.5, stroke, egui::StrokeKind::Middle);
            let x0 = r.left() + side * 0.12;
            let x1 = r.left() + side * 0.56;
            let aw = side * 0.12;
            painter.line_segment([Pos2::new(x0, c.y), Pos2::new(x1, c.y)], stroke);
            painter.line_segment([Pos2::new(x1, c.y), Pos2::new(x1 - aw, c.y - aw)], stroke);
            painter.line_segment([Pos2::new(x1, c.y), Pos2::new(x1 - aw, c.y + aw)], stroke);
            if icon == Icon::CopyTo {
                painter.circle_filled(Pos2::new(x0, c.y - side * 0.18), stroke_w * 0.85, color);
            }
        }
        Icon::Trash | Icon::DeleteForever => {
            let top_y = r.top() + side * 0.26;
            painter.line_segment(
                [
                    Pos2::new(r.left() + side * 0.16, top_y),
                    Pos2::new(r.right() - side * 0.16, top_y),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - side * 0.12, r.top() + side * 0.16),
                    Pos2::new(c.x + side * 0.12, r.top() + side * 0.16),
                ],
                stroke,
            );
            let can = Rect::from_min_max(
                Pos2::new(r.left() + side * 0.24, top_y),
                Pos2::new(r.right() - side * 0.24, r.bottom() - side * 0.14),
            );
            painter.rect_stroke(can, 1.5, stroke, egui::StrokeKind::Middle);
            if icon == Icon::DeleteForever {
                let d = side * 0.11;
                painter.line_segment(
                    [
                        Pos2::new(can.center().x - d, can.center().y - d),
                        Pos2::new(can.center().x + d, can.center().y + d),
                    ],
                    stroke,
                );
                painter.line_segment(
                    [
                        Pos2::new(can.center().x + d, can.center().y - d),
                        Pos2::new(can.center().x - d, can.center().y + d),
                    ],
                    stroke,
                );
            } else {
                painter.line_segment(
                    [
                        Pos2::new(can.center().x - side * 0.08, can.top() + side * 0.10),
                        Pos2::new(can.center().x - side * 0.08, can.bottom() - side * 0.10),
                    ],
                    stroke,
                );
                painter.line_segment(
                    [
                        Pos2::new(can.center().x + side * 0.08, can.top() + side * 0.10),
                        Pos2::new(can.center().x + side * 0.08, can.bottom() - side * 0.10),
                    ],
                    stroke,
                );
            }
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
        Icon::ViewSingle => {
            let box_r = Rect::from_min_max(
                Pos2::new(r.left() + side * 0.22, r.top() + side * 0.14),
                Pos2::new(r.right() - side * 0.22, r.bottom() - side * 0.14),
            );
            painter.rect_stroke(box_r, 2.0, stroke, egui::StrokeKind::Middle);
        }
        Icon::ViewDual => {
            let box_r = Rect::from_min_max(
                Pos2::new(r.left() + side * 0.10, r.top() + side * 0.18),
                Pos2::new(r.right() - side * 0.10, r.bottom() - side * 0.18),
            );
            painter.rect_stroke(box_r, 2.0, stroke, egui::StrokeKind::Middle);
            painter.line_segment(
                [Pos2::new(c.x, box_r.top()), Pos2::new(c.x, box_r.bottom())],
                stroke,
            );
        }
        Icon::ViewManhwa => {
            let w = side * 0.44;
            let x0 = c.x - w * 0.5;
            let x1 = c.x + w * 0.5;
            let top_r = Rect::from_min_max(
                Pos2::new(x0, r.top() + side * 0.12),
                Pos2::new(x1, c.y - side * 0.06),
            );
            let bot_r = Rect::from_min_max(
                Pos2::new(x0, c.y + side * 0.06),
                Pos2::new(x1, r.bottom() - side * 0.12),
            );
            painter.rect_stroke(top_r, 1.5, stroke, egui::StrokeKind::Middle);
            painter.rect_stroke(bot_r, 1.5, stroke, egui::StrokeKind::Middle);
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
        Icon::Settings => {
            let inner_r = side * 0.14;
            let ring_r = side * 0.27;
            let tooth_r = side * 0.38;
            painter.circle_stroke(c, inner_r, stroke);
            painter.circle_stroke(c, ring_r, stroke);
            for k in 0..8 {
                let ang = (k as f32) * std::f32::consts::FRAC_PI_4;
                let dir = Vec2::new(ang.cos(), ang.sin());
                painter.line_segment([c + dir * ring_r, c + dir * tooth_r], stroke);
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
        Icon::Pin => {
            let head_w = side * 0.24;
            let bar_w = side * 0.36;
            // Pin top cap
            painter.line_segment(
                [
                    Pos2::new(c.x - head_w, r.top() + side * 0.16),
                    Pos2::new(c.x + head_w, r.top() + side * 0.16),
                ],
                stroke,
            );
            // Stem tapering out to horizontal flange
            painter.line_segment(
                [
                    Pos2::new(c.x - head_w * 0.65, r.top() + side * 0.16),
                    Pos2::new(c.x - bar_w * 0.72, c.y + side * 0.08),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x + head_w * 0.65, r.top() + side * 0.16),
                    Pos2::new(c.x + bar_w * 0.72, c.y + side * 0.08),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - bar_w, c.y + side * 0.08),
                    Pos2::new(c.x + bar_w, c.y + side * 0.08),
                ],
                stroke,
            );
            // Pin needle
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y + side * 0.08),
                    Pos2::new(c.x, r.bottom() - side * 0.12),
                ],
                stroke,
            );
        }
        Icon::Refresh => {
            let radius = side * 0.31;
            let steps = 18;
            let start_ang = -std::f32::consts::FRAC_PI_4;
            let sweep = std::f32::consts::PI * 1.55;
            let mut pts = Vec::with_capacity(steps + 1);
            for idx in 0..=steps {
                let ang = start_ang - sweep * (idx as f32 / steps as f32);
                pts.push(c + Vec2::new(ang.cos(), ang.sin()) * radius);
            }
            for win in pts.windows(2) {
                painter.line_segment([win[0], win[1]], stroke);
            }
            let tip = pts[0];
            let arr = side * 0.16;
            painter.line_segment([tip, tip + Vec2::new(-arr, -arr * 0.25)], stroke);
            painter.line_segment([tip, tip + Vec2::new(arr * 0.2, -arr)], stroke);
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
