//! Putting typed text into the picture.

use crate::raster::Img;
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use eframe::egui::Color32;

#[derive(Clone)]
pub struct TextBox {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub text: String,
}

#[derive(Clone, Copy)]
pub struct TextStyle {
    pub font: usize,
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

pub const FONT_NAMES: [&str; 2] = ["Sans", "Mono"];
pub const SIZES: [f32; 14] = [8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 36.0, 48.0, 72.0];

pub fn load_fonts() -> Vec<FontRef<'static>> {
    vec![
        FontRef::try_from_slice(epaint_default_fonts::UBUNTU_LIGHT).expect("font"),
        FontRef::try_from_slice(epaint_default_fonts::HACK_REGULAR).expect("font"),
    ]
}

fn blend(dst: Color32, src: Color32, a: f32) -> Color32 {
    let a = a.clamp(0.0, 1.0);
    let m = |d: u8, s: u8| (d as f32 + (s as f32 - d as f32) * a).round() as u8;
    Color32::from_rgb(m(dst.r(), src.r()), m(dst.g(), src.g()), m(dst.b(), src.b()))
}

/// Draws the text box's text and returns where the caret is (picture pixels: x, y, height).
pub fn render(
    img: &mut Img,
    tb: &TextBox,
    fonts: &[FontRef<'static>],
    style: TextStyle,
    fg: Color32,
    bg: Color32,
    opaque: bool,
) -> (i32, i32, i32) {
    if opaque {
        img.fill_rect(tb.x, tb.y, tb.x + tb.w - 1, tb.y + tb.h - 1, bg);
    }
    let font = &fonts[style.font.min(fonts.len() - 1)];
    // Point size to pixel height, roughly like a 96 dpi screen.
    let px = style.size * 96.0 / 72.0;
    let scale = PxScale::from(px);
    let sf = font.as_scaled(scale);
    let line_h = (sf.ascent() - sf.descent() + sf.line_gap()).ceil();
    let mut x = 0.0f32;
    let mut line = 0;
    let mut prev = None;
    let left = tb.x as f32 + 2.0;
    let top = tb.y as f32 + 1.0;
    let maxw = (tb.w as f32 - 4.0).max(4.0);
    let clip = (tb.x, tb.y, tb.x + tb.w, tb.y + tb.h);
    let mut underline_runs: Vec<(f32, f32, f32)> = Vec::new();
    let mut run_start = 0.0f32;
    for ch in tb.text.chars() {
        if ch == '\n' {
            underline_runs.push((run_start, x, line as f32));
            x = 0.0;
            run_start = 0.0;
            line += 1;
            prev = None;
            continue;
        }
        let gid = font.glyph_id(ch);
        if let Some(p) = prev {
            x += sf.kern(p, gid);
        }
        let mut adv = sf.h_advance(gid);
        if style.bold {
            adv += 1.0;
        }
        if x + adv > maxw && x > 0.0 {
            underline_runs.push((run_start, x, line as f32));
            x = 0.0;
            run_start = 0.0;
            line += 1;
        }
        let baseline = top + line as f32 * line_h + sf.ascent();
        let glyph = gid.with_scale_and_position(scale, point(left + x, baseline));
        if let Some(outlined) = font.outline_glyph(glyph) {
            let b = outlined.px_bounds();
            let passes = if style.bold { 2 } else { 1 };
            outlined.draw(|gx, gy, cov| {
                let py = b.min.y as i32 + gy as i32;
                let shear = if style.italic { ((baseline - py as f32) * 0.22).round() as i32 } else { 0 };
                for pass in 0..passes {
                    let pxx = b.min.x as i32 + gx as i32 + shear + pass;
                    if pxx < clip.0 || pxx >= clip.2 || py < clip.1 || py >= clip.3 {
                        continue;
                    }
                    if let Some(d) = img.get(pxx, py) {
                        img.set(pxx, py, blend(d, fg, cov));
                    }
                }
            });
        }
        x += adv;
        prev = Some(gid);
    }
    underline_runs.push((run_start, x, line as f32));
    if style.underline {
        for (a, b, l) in underline_runs {
            if b > a {
                let y = (top + l * line_h + sf.ascent() + 2.0).round() as i32;
                if y < clip.3 {
                    for xx in (left + a) as i32..(left + b) as i32 {
                        if xx < clip.2 {
                            img.set(xx, y, fg);
                        }
                    }
                }
            }
        }
    }
    let caret_x = (left + x).round() as i32;
    let caret_y = (top + line as f32 * line_h).round() as i32;
    (caret_x, caret_y, line_h as i32)
}
