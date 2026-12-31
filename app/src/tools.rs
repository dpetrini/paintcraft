//! The sixteen tools, their help lines and hand-drawn icons.

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke, vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    FreeSelect,
    Select,
    Eraser,
    Fill,
    Picker,
    Magnifier,
    Pencil,
    Brush,
    Airbrush,
    Text,
    Line,
    Curve,
    Rect,
    Polygon,
    Ellipse,
    RoundRect,
}

pub const TOOLS: [Tool; 16] = [
    Tool::FreeSelect,
    Tool::Select,
    Tool::Eraser,
    Tool::Fill,
    Tool::Picker,
    Tool::Magnifier,
    Tool::Pencil,
    Tool::Brush,
    Tool::Airbrush,
    Tool::Text,
    Tool::Line,
    Tool::Curve,
    Tool::Rect,
    Tool::Polygon,
    Tool::Ellipse,
    Tool::RoundRect,
];

impl Tool {
    pub fn name(self) -> &'static str {
        match self {
            Tool::FreeSelect => "Free-Form Select",
            Tool::Select => "Select",
            Tool::Eraser => "Eraser/Color Eraser",
            Tool::Fill => "Fill With Color",
            Tool::Picker => "Pick Color",
            Tool::Magnifier => "Magnifier",
            Tool::Pencil => "Pencil",
            Tool::Brush => "Brush",
            Tool::Airbrush => "Airbrush",
            Tool::Text => "Text",
            Tool::Line => "Line",
            Tool::Curve => "Curve",
            Tool::Rect => "Rectangle",
            Tool::Polygon => "Polygon",
            Tool::Ellipse => "Ellipse",
            Tool::RoundRect => "Rounded Rectangle",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Tool::FreeSelect => "Selects a free-form part of the picture to move, copy, or edit.",
            Tool::Select => "Selects a rectangular part of the picture to move, copy, or edit.",
            Tool::Eraser => "Erases with the background color. Right-drag erases only the foreground color.",
            Tool::Fill => "Fills an area with the current drawing color.",
            Tool::Picker => "Picks up a color from the picture for drawing.",
            Tool::Magnifier => "Changes the magnification.",
            Tool::Pencil => "Draws a free-form line one pixel wide.",
            Tool::Brush => "Draws using a brush with the selected shape and size.",
            Tool::Airbrush => "Draws using an airbrush of the selected size.",
            Tool::Text => "Inserts text into the picture.",
            Tool::Line => "Draws a straight line with the selected line width.",
            Tool::Curve => "Draws a curved line: drag a line, then click twice to bend it.",
            Tool::Rect => "Draws a rectangle with the selected fill style.",
            Tool::Polygon => "Draws a polygon: click each corner, double-click to finish.",
            Tool::Ellipse => "Draws an ellipse with the selected fill style.",
            Tool::RoundRect => "Draws a rounded rectangle with the selected fill style.",
        }
    }
}

const INK: Color32 = Color32::BLACK;

fn stroke(w: f32, c: Color32) -> Stroke {
    Stroke::new(w, c)
}

/// Draw a tool's icon into `r` (a square). Coordinates are on a 16x16 grid.
pub fn draw_icon(p: &Painter, r: Rect, tool: Tool) {
    let s = r.width() / 16.0;
    let q = |x: f32, y: f32| -> Pos2 { r.min + vec2(x, y) * s };
    let line = |pts: &[(f32, f32)], w: f32, c: Color32| {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| q(x, y)).collect();
        p.add(Shape::line(v, stroke(w * s.max(1.0) * 0.8, c)));
    };
    let poly = |pts: &[(f32, f32)], fill: Color32, w: f32, c: Color32| {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| q(x, y)).collect();
        p.add(Shape::convex_polygon(v, fill, stroke(w, c)));
    };
    let dashed = |pts: &[(f32, f32)]| {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| q(x, y)).collect();
        p.extend(Shape::dashed_line(&v, stroke(1.0, INK), 2.0 * s, 2.0 * s));
    };
    match tool {
        Tool::FreeSelect => {
            let mut pts = Vec::new();
            for i in 0..=10 {
                let a = std::f32::consts::PI * 2.0 * i as f32 / 10.0 - std::f32::consts::FRAC_PI_2;
                let rad = if i % 2 == 0 { 7.0 } else { 3.2 };
                pts.push((8.0 + a.cos() * rad, 8.5 + a.sin() * rad));
            }
            dashed(&pts);
        }
        Tool::Select => {
            dashed(&[(2.0, 3.0), (14.0, 3.0), (14.0, 13.0), (2.0, 13.0), (2.0, 3.0)]);
        }
        Tool::Eraser => {
            poly(&[(2.0, 11.0), (6.0, 7.0), (14.0, 7.0), (10.0, 11.0)], Color32::from_rgb(255, 230, 130), 1.0, INK);
            poly(&[(2.0, 11.0), (10.0, 11.0), (10.0, 13.0), (2.0, 13.0)], Color32::from_rgb(230, 170, 60), 1.0, INK);
            poly(&[(10.0, 11.0), (14.0, 7.0), (14.0, 9.0), (10.0, 13.0)], Color32::from_rgb(200, 140, 40), 1.0, INK);
        }
        Tool::Fill => {
            poly(&[(3.0, 7.0), (8.0, 2.0), (13.0, 7.0), (8.0, 12.0)], Color32::WHITE, 1.0, INK);
            poly(&[(4.5, 7.0), (11.5, 7.0), (8.0, 10.5)], Color32::from_rgb(0, 128, 160), 0.0, INK);
            line(&[(3.0, 7.0), (2.0, 10.0), (2.0, 14.0)], 2.0, Color32::from_rgb(0, 128, 160));
            line(&[(8.0, 2.0), (10.0, 0.5)], 1.2, INK);
        }
        Tool::Picker => {
            line(&[(3.0, 14.0), (10.0, 6.0)], 1.6, INK);
            line(&[(3.0, 14.0), (5.0, 12.0)], 2.0, Color32::from_rgb(0, 160, 200));
            p.circle_filled(q(11.5, 4.5), 2.6 * s, INK);
            line(&[(8.5, 4.5), (11.5, 7.5)], 1.6, INK);
        }
        Tool::Magnifier => {
            p.circle(q(6.5, 6.5), 4.3 * s, Color32::from_rgb(200, 230, 255), stroke(1.6 * s, INK));
            line(&[(9.6, 9.6), (14.0, 14.0)], 2.6, INK);
        }
        Tool::Pencil => {
            poly(&[(4.0, 12.0), (12.0, 2.0), (14.0, 4.0), (6.0, 14.0)], Color32::from_rgb(255, 210, 0), 1.0, INK);
            poly(&[(4.0, 12.0), (6.0, 14.0), (2.5, 15.0)], Color32::from_rgb(240, 200, 160), 1.0, INK);
            poly(&[(12.0, 2.0), (13.0, 1.0), (15.0, 3.0), (14.0, 4.0)], Color32::from_rgb(230, 80, 80), 1.0, INK);
        }
        Tool::Brush => {
            poly(&[(7.0, 1.0), (9.0, 1.0), (9.0, 8.0), (7.0, 8.0)], Color32::from_rgb(170, 110, 40), 1.0, INK);
            poly(&[(5.0, 8.0), (11.0, 8.0), (11.0, 10.0), (5.0, 10.0)], Color32::from_rgb(180, 180, 180), 1.0, INK);
            poly(&[(5.0, 10.0), (11.0, 10.0), (11.0, 14.0), (5.0, 14.0)], Color32::from_rgb(40, 40, 40), 1.0, INK);
        }
        Tool::Airbrush => {
            poly(&[(7.0, 6.0), (10.0, 3.0), (15.0, 8.0), (12.0, 11.0)], Color32::from_rgb(0, 0, 160), 1.0, INK);
            poly(&[(6.0, 7.0), (7.0, 6.0), (8.0, 7.0), (7.0, 8.0)], INK, 0.0, INK);
            for (x, y) in [(2.0, 4.0), (3.5, 6.0), (1.5, 8.0), (4.0, 9.0), (2.5, 11.0), (4.5, 3.0), (1.0, 5.5)] {
                p.rect_filled(Rect::from_min_size(q(x, y), vec2(s, s)), 0.0, Color32::from_rgb(0, 0, 160));
            }
        }
        Tool::Text => {
            p.text(
                q(8.0, 8.5),
                egui::Align2::CENTER_CENTER,
                "A",
                egui::FontId::new(15.0 * s, egui::FontFamily::Proportional),
                INK,
            );
            p.text(
                q(8.3, 8.5),
                egui::Align2::CENTER_CENTER,
                "A",
                egui::FontId::new(15.0 * s, egui::FontFamily::Proportional),
                INK,
            );
        }
        Tool::Line => line(&[(3.0, 3.0), (13.0, 13.0)], 1.3, INK),
        Tool::Curve => {
            let pts: Vec<(f32, f32)> = (0..=20)
                .map(|i| {
                    let t = i as f32 / 20.0;
                    (8.0 + (t * std::f32::consts::PI * 2.0).sin() * 3.0 * (1.0 - t * 0.3), 2.0 + t * 12.0)
                })
                .collect();
            line(&pts, 1.3, INK);
        }
        Tool::Rect => {
            p.rect_stroke(Rect::from_min_max(q(2.0, 4.0), q(14.0, 12.0)), 0.0, stroke(1.2 * s, INK), egui::StrokeKind::Inside);
        }
        Tool::Polygon => {
            line(&[(5.0, 3.0), (14.0, 3.0), (11.0, 13.0), (2.0, 13.0), (5.0, 3.0)], 1.2, INK);
        }
        Tool::Ellipse => {
            p.add(Shape::ellipse_stroke(q(8.0, 8.0), vec2(6.5, 4.5) * s, stroke(1.2 * s, INK)));
        }
        Tool::RoundRect => {
            p.rect_stroke(Rect::from_min_max(q(2.0, 4.0), q(14.0, 12.0)), 3.0 * s, stroke(1.2 * s, INK), egui::StrokeKind::Inside);
        }
    }
}

/// Small icon used in the option box for opaque / transparent selection.
pub fn draw_selection_mode(p: &Painter, r: Rect, transparent: bool) {
    let s = r.height() / 16.0;
    let q = |x: f32, y: f32| r.min + vec2(x, y) * s;
    if !transparent {
        p.rect_filled(Rect::from_min_max(q(8.0, 2.0), q(22.0, 14.0)), 0.0, Color32::WHITE);
    }
    p.rect_filled(Rect::from_min_max(q(2.0, 4.0), q(8.0, 14.0)), 1.0, Color32::from_rgb(0, 0, 200));
    p.circle_filled(q(6.0, 13.0), 2.0 * s, Color32::from_rgb(220, 0, 0));
    p.rect_filled(Rect::from_min_max(q(11.0, 5.0), q(18.0, 11.0)), 0.0, Color32::from_rgb(0, 190, 0));
    p.rect_filled(Rect::from_min_max(q(14.0, 3.0), q(21.0, 9.0)), 0.0, Color32::from_rgb(120, 230, 120));
    let pts = [q(8.0, 2.0), q(22.0, 2.0), q(22.0, 14.0), q(8.0, 14.0), q(8.0, 2.0)];
    p.extend(Shape::dashed_line(&pts, Stroke::new(1.0, INK), 2.0, 2.0));
}
