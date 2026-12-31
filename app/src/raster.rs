//! Pixel picture and all the drawing operations that change it.

use eframe::egui::{Color32, ColorImage};

#[derive(Clone)]
pub struct Img {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Color32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Brush {
    Round(i32),
    Square(i32),
    Slash(i32),
    Backslash(i32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FillStyle {
    Outline,
    OutlineFill,
    Fill,
}

/// How a rectangle, ellipse or rounded rectangle is painted.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ShapePaint {
    /// Outline thickness in pixels (at least 1).
    pub width: i32,
    pub style: FillStyle,
    pub outline: Color32,
    pub fill: Color32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShapeKind {
    Rect,
    Ellipse,
    RoundRect,
}

/// Visit every pixel on the line between two points.
pub fn bresenham(x0: i32, y0: i32, x1: i32, y1: i32, mut f: impl FnMut(i32, i32)) {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let (mut x, mut y) = (x0, y0);
    loop {
        f(x, y);
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

pub fn bezier_points(p0: (i32, i32), c1: (i32, i32), c2: (i32, i32), p3: (i32, i32)) -> Vec<(i32, i32)> {
    let f = |a: i32| a as f32;
    let steps = 64;
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let u = 1.0 - t;
            let x = u * u * u * f(p0.0) + 3.0 * u * u * t * f(c1.0) + 3.0 * u * t * t * f(c2.0) + t * t * t * f(p3.0);
            let y = u * u * u * f(p0.1) + 3.0 * u * u * t * f(c1.1) + 3.0 * u * t * t * f(c2.1) + t * t * t * f(p3.1);
            (x.round() as i32, y.round() as i32)
        })
        .collect()
}

impl Img {
    pub fn new(w: usize, h: usize, c: Color32) -> Self {
        Self { w, h, px: vec![c; w * h] }
    }

    pub fn from_rgba(w: usize, h: usize, bytes: &[u8]) -> Self {
        let (chunks, _rest) = bytes.as_chunks::<4>();
        let px = chunks
            .iter()
            .map(|c| {
                // Flatten any transparency onto white, as an opaque bitmap would.
                let a = c[3] as u32;
                let mix = |v: u8| ((v as u32 * a + 255 * (255 - a)) / 255) as u8;
                Color32::from_rgb(mix(c[0]), mix(c[1]), mix(c[2]))
            })
            .collect();
        Self { w, h, px }
    }

    pub fn to_rgba(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.w * self.h * 4);
        for c in &self.px {
            out.extend_from_slice(&[c.r(), c.g(), c.b(), 255]);
        }
        out
    }

    pub fn to_color_image(&self) -> ColorImage {
        ColorImage::new([self.w, self.h], self.px.clone())
    }

    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Option<Color32> {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            None
        } else {
            Some(self.px[y as usize * self.w + x as usize])
        }
    }

    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: Color32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.px[y as usize * self.w + x as usize] = c;
        }
    }

    /// Fill an inclusive rectangle, clipped to the picture.
    pub fn fill_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Color32) {
        let (ax, bx) = (x0.min(x1).max(0), x0.max(x1).min(self.w as i32 - 1));
        let (ay, by) = (y0.min(y1).max(0), y0.max(y1).min(self.h as i32 - 1));
        for y in ay..=by {
            for x in ax..=bx {
                self.px[y as usize * self.w + x as usize] = c;
            }
        }
    }

    pub fn stamp(&mut self, x: i32, y: i32, brush: Brush, c: Color32) {
        match brush {
            Brush::Round(d) => {
                if d <= 1 {
                    self.set(x, y, c);
                    return;
                }
                let cc = (d - 1) as f32 / 2.0;
                let r2 = (d as f32 / 2.0) * (d as f32 / 2.0);
                let off = (d - 1) / 2;
                for dy in 0..d {
                    for dx in 0..d {
                        let fx = dx as f32 - cc;
                        let fy = dy as f32 - cc;
                        if fx * fx + fy * fy <= r2 {
                            self.set(x + dx - off, y + dy - off, c);
                        }
                    }
                }
            }
            Brush::Square(d) => {
                let off = (d - 1) / 2;
                self.fill_rect(x - off, y - off, x - off + d - 1, y - off + d - 1, c);
            }
            Brush::Slash(l) => {
                let off = l / 2;
                for i in 0..l {
                    self.set(x - off + i, y + off - i, c);
                    self.set(x - off + i + 1, y + off - i, c);
                }
            }
            Brush::Backslash(l) => {
                let off = l / 2;
                for i in 0..l {
                    self.set(x - off + i, y - off + i, c);
                    self.set(x - off + i + 1, y - off + i, c);
                }
            }
        }
    }

    pub fn brush_line(&mut self, a: (i32, i32), b: (i32, i32), brush: Brush, c: Color32) {
        bresenham(a.0, a.1, b.0, b.1, |x, y| self.stamp(x, y, brush, c));
    }

    pub fn thick_line(&mut self, a: (i32, i32), b: (i32, i32), width: i32, c: Color32) {
        let brush = if width <= 2 { Brush::Square(width) } else { Brush::Round(width) };
        self.brush_line(a, b, brush, c);
    }

    pub fn polyline(&mut self, pts: &[(i32, i32)], width: i32, c: Color32) {
        if pts.len() == 1 {
            self.thick_line(pts[0], pts[0], width, c);
        }
        for w in pts.windows(2) {
            self.thick_line(w[0], w[1], width, c);
        }
    }

    /// Replace only pixels of colour `from` with `to` inside a square (the colour eraser).
    pub fn replace_in_square(&mut self, x: i32, y: i32, d: i32, from: Color32, to: Color32) {
        let off = (d - 1) / 2;
        for yy in y - off..y - off + d {
            for xx in x - off..x - off + d {
                if self.get(xx, yy) == Some(from) {
                    self.set(xx, yy, to);
                }
            }
        }
    }

    pub fn shape(&mut self, kind: ShapeKind, a: (i32, i32), b: (i32, i32), paint: ShapePaint) {
        let ShapePaint { width, style, outline, fill } = paint;
        let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
        let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
        let w = width.max(1) as f32;
        let bw = (x1 - x0 + 1) as f32;
        let bh = (y1 - y0 + 1) as f32;
        let inside = |px: f32, py: f32, inset: f32| -> bool {
            let l = x0 as f32 + inset;
            let t = y0 as f32 + inset;
            let r = x1 as f32 + 1.0 - inset;
            let btm = y1 as f32 + 1.0 - inset;
            if r <= l || btm <= t {
                return false;
            }
            match kind {
                ShapeKind::Rect => px >= l && px < r && py >= t && py < btm,
                ShapeKind::Ellipse => {
                    let cx = (l + r) / 2.0;
                    let cy = (t + btm) / 2.0;
                    let rx = (r - l) / 2.0;
                    let ry = (btm - t) / 2.0;
                    let dx = (px - cx) / rx;
                    let dy = (py - cy) / ry;
                    dx * dx + dy * dy <= 1.0
                }
                ShapeKind::RoundRect => {
                    // Corner radius of this (possibly inset) rectangle. It must never
                    // exceed half of the rectangle's own width/height, otherwise the
                    // corner centres cross over (min > max) and clamping would panic.
                    let outer_rad = 8.0f32.min(bw / 2.0).min(bh / 2.0);
                    let rad = (outer_rad - inset).max(0.0).min((r - l) / 2.0).min((btm - t) / 2.0);
                    let cx = px.max(l + rad).min(r - rad);
                    let cy = py.max(t + rad).min(btm - rad);
                    let dx = px - cx;
                    let dy = py - cy;
                    px >= l && px < r && py >= t && py < btm && dx * dx + dy * dy <= rad * rad + 0.25
                }
            }
        };
        for y in y0..=y1 {
            for x in x0..=x1 {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                if !inside(px, py, 0.0) {
                    continue;
                }
                let inner = inside(px, py, w);
                match style {
                    FillStyle::Outline => {
                        if !inner {
                            self.set(x, y, outline)
                        }
                    }
                    FillStyle::OutlineFill => self.set(x, y, if inner { fill } else { outline }),
                    FillStyle::Fill => self.set(x, y, fill),
                }
            }
        }
    }

    pub fn polygon(&mut self, pts: &[(i32, i32)], width: i32, style: FillStyle, outline: Color32, fill: Color32) {
        if pts.is_empty() {
            return;
        }
        if style != FillStyle::Outline && pts.len() >= 3 {
            let miny = pts.iter().map(|p| p.1).min().unwrap();
            let maxy = pts.iter().map(|p| p.1).max().unwrap();
            for y in miny..=maxy {
                let fy = y as f32 + 0.5;
                let mut xs = Vec::new();
                for i in 0..pts.len() {
                    let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                    let (ay, by) = (a.1 as f32 + 0.5, b.1 as f32 + 0.5);
                    if (ay <= fy && by > fy) || (by <= fy && ay > fy) {
                        let t = (fy - ay) / (by - ay);
                        xs.push(a.0 as f32 + 0.5 + t * (b.0 - a.0) as f32);
                    }
                }
                xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
                for pair in xs.chunks(2) {
                    if pair.len() == 2 {
                        let xa = (pair[0] - 0.5).ceil() as i32;
                        let xb = (pair[1] - 0.5).floor() as i32;
                        for x in xa..=xb {
                            self.set(x, y, fill);
                        }
                    }
                }
            }
        }
        if style != FillStyle::Fill {
            let mut closed = pts.to_vec();
            closed.push(pts[0]);
            self.polyline(&closed, width, outline);
        }
    }

    pub fn flood_fill(&mut self, x: i32, y: i32, c: Color32) {
        let Some(target) = self.get(x, y) else { return };
        if target == c {
            return;
        }
        let w = self.w as i32;
        let mut stack = vec![(x, y)];
        while let Some((sx, sy)) = stack.pop() {
            if self.get(sx, sy) != Some(target) {
                continue;
            }
            let mut l = sx;
            while l > 0 && self.get(l - 1, sy) == Some(target) {
                l -= 1;
            }
            let mut r = sx;
            while r < w - 1 && self.get(r + 1, sy) == Some(target) {
                r += 1;
            }
            for xx in l..=r {
                self.set(xx, sy, c);
            }
            for ny in [sy - 1, sy + 1] {
                let mut xx = l;
                while xx <= r {
                    if self.get(xx, ny) == Some(target) {
                        stack.push((xx, ny));
                        while xx <= r && self.get(xx, ny) == Some(target) {
                            xx += 1;
                        }
                    }
                    xx += 1;
                }
            }
        }
    }

    pub fn crop(&self, x: i32, y: i32, w: usize, h: usize, outside: Color32) -> Img {
        let mut out = Img::new(w, h, outside);
        for yy in 0..h {
            for xx in 0..w {
                if let Some(c) = self.get(x + xx as i32, y + yy as i32) {
                    out.px[yy * w + xx] = c;
                }
            }
        }
        out
    }

    /// Draw another picture on top. `mask` limits which pixels count, and with
    /// `transparent` set, pixels of that colour are skipped.
    pub fn blit(&mut self, src: &Img, ox: i32, oy: i32, mask: Option<&[bool]>, transparent: Option<Color32>) {
        for yy in 0..src.h {
            for xx in 0..src.w {
                let i = yy * src.w + xx;
                if let Some(m) = mask
                    && !m.get(i).copied().unwrap_or(false)
                {
                    continue;
                }
                let c = src.px[i];
                if Some(c) == transparent {
                    continue;
                }
                self.set(ox + xx as i32, oy + yy as i32, c);
            }
        }
    }

    pub fn fill_masked(&mut self, ox: i32, oy: i32, w: usize, h: usize, mask: Option<&[bool]>, c: Color32) {
        for yy in 0..h {
            for xx in 0..w {
                if mask.map(|m| m[yy * w + xx]).unwrap_or(true) {
                    self.set(ox + xx as i32, oy + yy as i32, c);
                }
            }
        }
    }

    /// New size, keeping the top-left part and filling new space with `bg`.
    pub fn resized(&self, w: usize, h: usize, bg: Color32) -> Img {
        self.crop(0, 0, w.max(1), h.max(1), bg)
    }

    pub fn flip_h(&self) -> Img {
        let mut o = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                o.px[y * self.w + x] = self.px[y * self.w + (self.w - 1 - x)];
            }
        }
        o
    }

    pub fn flip_v(&self) -> Img {
        let mut o = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                o.px[y * self.w + x] = self.px[(self.h - 1 - y) * self.w + x];
            }
        }
        o
    }

    pub fn rotate_cw(&self) -> Img {
        let mut o = Img::new(self.h, self.w, Color32::WHITE);
        for y in 0..self.h {
            for x in 0..self.w {
                let nx = self.h - 1 - y;
                let ny = x;
                o.px[ny * o.w + nx] = self.px[y * self.w + x];
            }
        }
        o
    }

    pub fn stretch(&self, pct_h: u32, pct_v: u32) -> Img {
        let nw = ((self.w as u64 * pct_h as u64) / 100).max(1) as usize;
        let nh = ((self.h as u64 * pct_v as u64) / 100).max(1) as usize;
        let mut o = Img::new(nw, nh, Color32::WHITE);
        for y in 0..nh {
            let sy = (y * self.h / nh).min(self.h - 1);
            for x in 0..nw {
                let sx = (x * self.w / nw).min(self.w - 1);
                o.px[y * nw + x] = self.px[sy * self.w + sx];
            }
        }
        o
    }

    pub fn skew(&self, deg_h: i32, deg_v: i32, bg: Color32) -> Img {
        let th = (deg_h as f32).to_radians().tan();
        let tv = (deg_v as f32).to_radians().tan();
        let extra_w = (self.h as f32 * th.abs()).round() as usize;
        let extra_h = (self.w as f32 * tv.abs()).round() as usize;
        let nw = self.w + extra_w;
        let nh = self.h + extra_h;
        let mut o = Img::new(nw, nh, bg);
        for y in 0..nh {
            for x in 0..nw {
                // Undo the shear to find the source pixel.
                let mut sx = x as f32;
                let mut sy = y as f32;
                if th >= 0.0 {
                    sx -= (self.h as f32 - sy.min(self.h as f32)) * th;
                } else {
                    sx -= sy.min(self.h as f32) * -th;
                }
                if tv >= 0.0 {
                    sy -= (self.w as f32 - sx.clamp(0.0, self.w as f32)) * tv;
                } else {
                    sy -= sx.clamp(0.0, self.w as f32) * -tv;
                }
                if let Some(c) = self.get(sx.floor() as i32, sy.floor() as i32) {
                    o.px[y * nw + x] = c;
                }
            }
        }
        o
    }

    pub fn invert(&mut self) {
        for c in &mut self.px {
            *c = Color32::from_rgb(255 - c.r(), 255 - c.g(), 255 - c.b());
        }
    }

}

/// Mask of the pixels inside a free-form outline, relative to its bounding box.
pub fn lasso_mask(pts: &[(i32, i32)]) -> Option<(i32, i32, usize, usize, Vec<bool>)> {
    if pts.len() < 3 {
        return None;
    }
    let minx = pts.iter().map(|p| p.0).min()?;
    let maxx = pts.iter().map(|p| p.0).max()?;
    let miny = pts.iter().map(|p| p.1).min()?;
    let maxy = pts.iter().map(|p| p.1).max()?;
    let w = (maxx - minx + 1) as usize;
    let h = (maxy - miny + 1) as usize;
    if w < 2 || h < 2 {
        return None;
    }
    let mut tmp = Img::new(w, h, Color32::BLACK);
    let local: Vec<(i32, i32)> = pts.iter().map(|p| (p.0 - minx, p.1 - miny)).collect();
    tmp.polygon(&local, 1, FillStyle::OutlineFill, Color32::WHITE, Color32::WHITE);
    let mask = tmp.px.iter().map(|c| *c == Color32::WHITE).collect();
    Some((minx, miny, w, h, mask))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rounded rectangles of every size, line width and fill style must draw
    /// without panicking (small or thin shapes used to crash).
    #[test]
    fn round_rect_never_panics() {
        let styles = [FillStyle::Outline, FillStyle::OutlineFill, FillStyle::Fill];
        let mut img = Img::new(64, 64, Color32::WHITE);
        for w in 0..40 {
            for h in 0..40 {
                for width in 1..=5 {
                    for style in styles {
                        let paint = ShapePaint { width, style, outline: Color32::BLACK, fill: Color32::RED };
                        img.shape(ShapeKind::RoundRect, (2, 2), (2 + w, 2 + h), paint);
                    }
                }
            }
        }
    }

    #[test]
    fn round_rect_has_rounded_corners() {
        let mut img = Img::new(64, 64, Color32::WHITE);
        let paint = ShapePaint { width: 1, style: FillStyle::Fill, outline: Color32::BLACK, fill: Color32::BLACK };
        img.shape(ShapeKind::RoundRect, (0, 0), (39, 29), paint);
        // The very corner stays empty, the middle of each edge is painted.
        assert_eq!(img.get(0, 0), Some(Color32::WHITE));
        assert_eq!(img.get(20, 0), Some(Color32::BLACK));
        assert_eq!(img.get(0, 15), Some(Color32::BLACK));
    }
}
