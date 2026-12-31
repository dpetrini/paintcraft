//! PaintCraft's document state and drawing logic. The panels and dialogs live in `ui`.

mod ui;

use crate::raster::{Brush, FillStyle, Img, ShapeKind, ShapePaint, bezier_points, lasso_mask};
use crate::text::{self, TextBox, TextStyle};
use crate::tools::Tool;
use ab_glyph::FontRef;
use eframe::egui::{self, Color32, Event, Painter, Rect, Shape, Stroke, TextureHandle, TextureOptions, Ui, Vec2, ViewportCommand, pos2, vec2};
use std::path::PathBuf;

// Classic gray desktop colours.
const FACE: Color32 = Color32::from_rgb(192, 192, 192);
const LIGHT: Color32 = Color32::from_rgb(223, 223, 223);
const SHADOW: Color32 = Color32::from_rgb(128, 128, 128);
const DARK: Color32 = Color32::from_rgb(0, 0, 0);
const NAVY: Color32 = Color32::from_rgb(0, 0, 128);
const DEFAULT_HINT: &str = "For Help, click Help Topics on the Help Menu.";

const DEFAULT_W: usize = 700;
const DEFAULT_H: usize = 460;

const PALETTE: [Color32; 28] = [
    Color32::from_rgb(0, 0, 0),
    Color32::from_rgb(128, 128, 128),
    Color32::from_rgb(128, 0, 0),
    Color32::from_rgb(128, 128, 0),
    Color32::from_rgb(0, 128, 0),
    Color32::from_rgb(0, 128, 128),
    Color32::from_rgb(0, 0, 128),
    Color32::from_rgb(128, 0, 128),
    Color32::from_rgb(128, 128, 64),
    Color32::from_rgb(0, 64, 64),
    Color32::from_rgb(0, 128, 255),
    Color32::from_rgb(0, 64, 128),
    Color32::from_rgb(64, 0, 255),
    Color32::from_rgb(128, 64, 0),
    Color32::from_rgb(255, 255, 255),
    Color32::from_rgb(192, 192, 192),
    Color32::from_rgb(255, 0, 0),
    Color32::from_rgb(255, 255, 0),
    Color32::from_rgb(0, 255, 0),
    Color32::from_rgb(0, 255, 255),
    Color32::from_rgb(0, 0, 255),
    Color32::from_rgb(255, 0, 255),
    Color32::from_rgb(255, 255, 128),
    Color32::from_rgb(0, 255, 128),
    Color32::from_rgb(128, 255, 255),
    Color32::from_rgb(128, 128, 255),
    Color32::from_rgb(255, 0, 128),
    Color32::from_rgb(255, 128, 64),
];

const BRUSHES: [Brush; 12] = [
    Brush::Round(8),
    Brush::Round(5),
    Brush::Round(2),
    Brush::Square(8),
    Brush::Square(5),
    Brush::Square(2),
    Brush::Slash(8),
    Brush::Slash(5),
    Brush::Slash(3),
    Brush::Backslash(8),
    Brush::Backslash(5),
    Brush::Backslash(3),
];
const ERASERS: [i32; 4] = [4, 6, 8, 10];
const AIRBRUSH: [i32; 3] = [5, 9, 13];
const MAGS: [f32; 4] = [1.0, 2.0, 6.0, 8.0];
const ZOOMS: [f32; 8] = [0.125, 0.25, 0.5, 1.0, 2.0, 4.0, 6.0, 8.0];

type P = (i32, i32);

#[derive(Clone)]
enum Op {
    None,
    Freehand { last: P, color: Color32, color_erase: bool },
    Airbrush { at: P, color: Color32 },
    Shape { start: P, cur: P, swap: bool },
    /// stage: 0 dragging the line, 1 waiting for first bend, 2 dragging it,
    /// 3 waiting for second bend, 4 dragging it.
    Curve { p0: P, p3: P, c1: P, c2: P, stage: u8, swap: bool },
    Polygon { pts: Vec<P>, dragging: bool, swap: bool },
    SelectDrag { start: P, cur: P },
    Lasso { pts: Vec<P> },
    MoveSel { grab: P },
    TextDrag { start: P, cur: P },
    Resize { edge: u8, cur: P },
}

impl Op {
    fn is_none(&self) -> bool {
        matches!(self, Op::None)
    }
}

#[derive(Clone)]
struct Selection {
    x: i32,
    y: i32,
    img: Img,
    mask: Option<Vec<bool>>,
    floating: bool,
}

impl Selection {
    fn contains(&self, p: P) -> bool {
        let lx = p.0 - self.x;
        let ly = p.1 - self.y;
        lx >= 0 && ly >= 0 && (lx as usize) < self.img.w && (ly as usize) < self.img.h
    }
}

#[derive(Clone, Copy, PartialEq)]
enum After {
    New,
    Open,
    Exit,
    OpenRecent(usize),
}

enum Dialog {
    About,
    HelpTopics,
    EditColors { slot: usize, color: Color32 },
    FlipRotate { choice: u8, angle: u8 },
    StretchSkew { sh: String, sv: String, kh: String, kv: String },
    Attributes { w: String, h: String },
    ConfirmSave(After),
    EnlargePaste(Img),
    Message(String, String),
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    New,
    Open,
    Save,
    SaveAs,
    OpenRecent(usize),
    Exit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    ClearSel,
    SelectAll,
    CopyTo,
    PasteFrom,
    ToggleToolBox,
    ToggleColorBox,
    ToggleStatus,
    ToggleTextBar,
    Zoom(f32),
    ToggleGrid,
    ToggleThumb,
    ViewBitmap,
    FlipRotate,
    StretchSkew,
    Invert,
    Attributes,
    ClearImage,
    ToggleOpaque,
    EditColors,
    HelpTopics,
    About,
}

pub struct PaintApp {
    base: Img,
    display: Img,
    tex: Option<TextureHandle>,
    need_upload: bool,
    undo: Vec<Img>,
    redo: Vec<Img>,

    tool: Tool,
    prev_tool: Tool,
    fg: Color32,
    bg: Color32,
    palette: [Color32; 28],
    brush: Brush,
    eraser: i32,
    air: i32,
    line_w: i32,
    fill_style: FillStyle,
    sel_transparent: bool,
    text_opaque: bool,
    mag: f32,
    zoom: f32,
    scroll_to: Option<Vec2>,
    view_size: Vec2,

    show_toolbox: bool,
    show_colorbox: bool,
    show_status: bool,
    show_textbar: bool,
    show_grid: bool,
    show_thumb: bool,
    view_bitmap: bool,

    op: Op,
    pressing: bool,
    sel: Option<Selection>,
    textbox: Option<TextBox>,
    caret: Option<(i32, i32, i32)>,
    text_style: TextStyle,
    fonts: Vec<FontRef<'static>>,

    path: Option<PathBuf>,
    dirty: bool,
    recent: Vec<PathBuf>,
    hint: Option<String>,
    hover_px: Option<P>,
    dialog: Option<Dialog>,
    internal_clip: Option<Img>,
    allow_close: bool,
    rng: u64,
    title: String,

    frame_no: u64,
    screenshot: Option<PathBuf>,
    shot_sent: bool,
    shot: std::sync::Arc<std::sync::Mutex<Option<std::sync::Arc<egui::ColorImage>>>>,
}

fn cmd(k: &str) -> String {
    if cfg!(target_os = "macos") { format!("Cmd+{k}") } else { format!("Ctrl+{k}") }
}

fn cmd_shift(k: &str) -> String {
    if cfg!(target_os = "macos") { format!("Cmd+Shift+{k}") } else { format!("Ctrl+Shift+{k}") }
}

/// Raised or sunken 3D edge, like classic buttons.
fn bevel(p: &Painter, r: Rect, raised: bool) {
    let (o_tl, o_br, i_tl, i_br) = if raised { (Color32::WHITE, DARK, LIGHT, SHADOW) } else { (SHADOW, Color32::WHITE, DARK, LIGHT) };
    let edge = |r: Rect, tl: Color32, br: Color32| {
        let l = r.left() + 0.5;
        let t = r.top() + 0.5;
        let rr = r.right() - 0.5;
        let b = r.bottom() - 0.5;
        p.line_segment([pos2(l, b), pos2(l, t)], Stroke::new(1.0, tl));
        p.line_segment([pos2(l, t), pos2(rr, t)], Stroke::new(1.0, tl));
        p.line_segment([pos2(rr, t), pos2(rr, b)], Stroke::new(1.0, br));
        p.line_segment([pos2(rr, b), pos2(l - 0.5, b)], Stroke::new(1.0, br));
    };
    edge(r, o_tl, o_br);
    edge(r.shrink(1.0), i_tl, i_br);
}

fn thin_sunken(p: &Painter, r: Rect) {
    let l = r.left() + 0.5;
    let t = r.top() + 0.5;
    let rr = r.right() - 0.5;
    let b = r.bottom() - 0.5;
    p.line_segment([pos2(l, b), pos2(l, t)], Stroke::new(1.0, SHADOW));
    p.line_segment([pos2(l, t), pos2(rr, t)], Stroke::new(1.0, SHADOW));
    p.line_segment([pos2(rr, t), pos2(rr, b)], Stroke::new(1.0, Color32::WHITE));
    p.line_segment([pos2(rr, b), pos2(l, b)], Stroke::new(1.0, Color32::WHITE));
}

fn dashed_rect(p: &Painter, r: Rect, c: Color32) {
    let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    p.extend(Shape::dashed_line(&pts, Stroke::new(1.0, c), 3.0, 3.0));
}

/// A menu entry that reports its help line in the status bar.
fn item(ui: &mut Ui, hint: &mut Option<String>, label: &str, sc: &str, enabled: bool, tip: &str) -> bool {
    let r = ui.add_enabled(enabled, egui::Button::new(label).shortcut_text(sc).min_size(vec2(200.0, 0.0)));
    if ui.rect_contains_pointer(r.rect) {
        *hint = Some(tip.to_string());
    }
    if r.clicked() {
        ui.close();
        true
    } else {
        false
    }
}

fn check_item(ui: &mut Ui, hint: &mut Option<String>, label: &str, sc: &str, checked: bool, tip: &str) -> bool {
    check_item_enabled(ui, hint, label, sc, checked, true, tip)
}

fn check_item_enabled(ui: &mut Ui, hint: &mut Option<String>, label: &str, sc: &str, checked: bool, enabled: bool, tip: &str) -> bool {
    let text = format!("{}  {label}", if checked { "✔" } else { "    " });
    item(ui, hint, &text, sc, enabled, tip)
}

impl PaintApp {
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<PathBuf>, open: Option<PathBuf>) -> Self {
        setup_style(&cc.egui_ctx);
        let mut app = Self::blank(screenshot);
        if let Some(p) = open {
            app.load_file(&p);
        }
        app
    }

    fn blank(screenshot: Option<PathBuf>) -> Self {
        let base = Img::new(DEFAULT_W, DEFAULT_H, Color32::WHITE);
        Self {
            display: base.clone(),
            base,
            tex: None,
            need_upload: true,
            undo: Vec::new(),
            redo: Vec::new(),
            tool: Tool::Pencil,
            prev_tool: Tool::Pencil,
            fg: Color32::BLACK,
            bg: Color32::WHITE,
            palette: PALETTE,
            brush: Brush::Round(5),
            eraser: 8,
            air: 9,
            line_w: 1,
            fill_style: FillStyle::Outline,
            sel_transparent: false,
            text_opaque: false,
            mag: 4.0,
            zoom: 1.0,
            scroll_to: None,
            view_size: vec2(600.0, 400.0),
            show_toolbox: true,
            show_colorbox: true,
            show_status: true,
            show_textbar: true,
            show_grid: false,
            show_thumb: false,
            view_bitmap: false,
            op: Op::None,
            pressing: false,
            sel: None,
            textbox: None,
            caret: None,
            text_style: TextStyle { font: 0, size: 18.0, bold: false, italic: false, underline: false },
            fonts: text::load_fonts(),
            path: None,
            dirty: false,
            recent: Vec::new(),
            hint: None,
            hover_px: None,
            dialog: None,
            internal_clip: None,
            allow_close: false,
            rng: 0x2545_F491_4F6C_DD1D,
            title: String::new(),
            frame_no: 0,
            screenshot,
            shot_sent: false,
            shot: Default::default(),
        }
    }

    // ----- document -------------------------------------------------------

    fn doc_name(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "untitled".to_string())
    }

    fn push_undo(&mut self) {
        self.undo.push(self.base.clone());
        if self.undo.len() > 30 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.dirty = true;
        self.need_upload = true;
    }

    fn finish_pending(&mut self) {
        self.commit_text();
        self.commit_sel();
        match std::mem::replace(&mut self.op, Op::None) {
            Op::Curve { p0, p3, c1, c2, swap, .. } => {
                self.push_undo();
                let (c, _) = self.colors(swap);
                let pts = bezier_points(p0, c1, c2, p3);
                self.base.polyline(&pts, self.line_w, c);
            }
            Op::Polygon { pts, swap, .. } => self.commit_polygon(pts, swap),
            _ => {}
        }
        self.need_upload = true;
    }

    fn commit_sel(&mut self) {
        if let Some(s) = self.sel.take() {
            if s.floating {
                let t = if self.sel_transparent { Some(self.bg) } else { None };
                self.base.blit(&s.img, s.x, s.y, s.mask.as_deref(), t);
                self.dirty = true;
            }
            self.need_upload = true;
        }
    }

    fn commit_text(&mut self) {
        if let Some(tb) = self.textbox.take() {
            if !tb.text.is_empty() {
                self.push_undo();
                text::render(&mut self.base, &tb, &self.fonts, self.text_style, self.fg, self.bg, self.text_opaque);
            }
            self.caret = None;
            self.need_upload = true;
        }
    }

    fn lift_sel(&mut self) {
        let bg = self.bg;
        let lift = self.sel.as_ref().map(|s| !s.floating).unwrap_or(false);
        if lift {
            self.push_undo();
            if let Some(s) = &mut self.sel {
                s.img = self.base.crop(s.x, s.y, s.img.w, s.img.h, bg);
                self.base.fill_masked(s.x, s.y, s.img.w, s.img.h, s.mask.as_deref(), bg);
                s.floating = true;
            }
        }
    }

    fn colors(&self, swap: bool) -> (Color32, Color32) {
        if swap { (self.bg, self.fg) } else { (self.fg, self.bg) }
    }

    fn set_tool(&mut self, t: Tool) {
        if t != self.tool {
            self.finish_pending();
            if t == Tool::Picker {
                self.prev_tool = self.tool;
            }
            self.tool = t;
        }
    }

    fn new_doc(&mut self) {
        self.op = Op::None;
        self.sel = None;
        self.textbox = None;
        self.base = Img::new(DEFAULT_W, DEFAULT_H, Color32::WHITE);
        self.undo.clear();
        self.redo.clear();
        self.path = None;
        self.dirty = false;
        self.need_upload = true;
    }

    fn load_file(&mut self, p: &PathBuf) -> bool {
        match image::open(p) {
            Ok(im) => {
                let rgba = im.to_rgba8();
                self.op = Op::None;
                self.sel = None;
                self.textbox = None;
                self.base = Img::from_rgba(rgba.width() as usize, rgba.height() as usize, rgba.as_raw());
                self.undo.clear();
                self.redo.clear();
                self.path = Some(p.clone());
                self.dirty = false;
                self.need_upload = true;
                self.add_recent(p.clone());
                true
            }
            Err(e) => {
                let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                self.dialog = Some(Dialog::Message("PaintCraft".into(), format!("Cannot open {name}.\n{e}")));
                false
            }
        }
    }

    fn add_recent(&mut self, p: PathBuf) {
        self.recent.retain(|r| r != &p);
        self.recent.insert(0, p);
        self.recent.truncate(4);
    }

    fn write_image(img: &Img, p: &PathBuf) -> Result<(), String> {
        let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let (w, h) = (img.w as u32, img.h as u32);
        let rgba = image::RgbaImage::from_raw(w, h, img.to_rgba()).ok_or("bad image")?;
        let res = match ext.as_str() {
            "png" | "gif" => rgba.save(p),
            _ => image::DynamicImage::ImageRgba8(rgba).to_rgb8().save(p),
        };
        res.map_err(|e| e.to_string())
    }

    fn save_to(&mut self, p: PathBuf) -> bool {
        self.finish_pending();
        match Self::write_image(&self.base, &p) {
            Ok(()) => {
                self.path = Some(p.clone());
                self.dirty = false;
                self.add_recent(p);
                true
            }
            Err(e) => {
                self.dialog = Some(Dialog::Message("PaintCraft".into(), format!("Could not save the picture.\n{e}")));
                false
            }
        }
    }

    fn save_dialog(title: &str, name: &str) -> Option<PathBuf> {
        let mut p = rfd::FileDialog::new()
            .set_title(title)
            .set_file_name(name)
            .add_filter("PNG (*.PNG)", &["png"])
            .add_filter("24-bit Bitmap (*.bmp;*.dib)", &["bmp", "dib"])
            .add_filter("JPEG (*.JPG;*.JPEG;*.JPE;*.JFIF)", &["jpg", "jpeg", "jpe", "jfif"])
            .add_filter("GIF (*.GIF)", &["gif"])
            .add_filter("TIFF (*.TIF;*.TIFF)", &["tif", "tiff"])
            .save_file()?;
        if p.extension().is_none() {
            p.set_extension("png");
        }
        Some(p)
    }

    fn save(&mut self) -> bool {
        match self.path.clone() {
            Some(p) => self.save_to(p),
            None => self.save_as(),
        }
    }

    fn save_as(&mut self) -> bool {
        match Self::save_dialog("Save As", &self.doc_name()) {
            Some(p) => self.save_to(p),
            None => false,
        }
    }

    fn open_dialog() -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_title("Open")
            .add_filter("All Picture Files", &["png", "bmp", "dib", "jpg", "jpeg", "jpe", "jfif", "gif", "tif", "tiff"])
            .pick_file()
    }

    fn proceed(&mut self, ctx: &egui::Context, after: After) {
        match after {
            After::New => self.new_doc(),
            After::Open => {
                if let Some(p) = Self::open_dialog() {
                    self.load_file(&p);
                }
            }
            After::OpenRecent(i) => {
                if let Some(p) = self.recent.get(i).cloned() {
                    self.load_file(&p);
                }
            }
            After::Exit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    fn guarded(&mut self, ctx: &egui::Context, after: After) {
        self.finish_pending();
        if self.dirty {
            self.dialog = Some(Dialog::ConfirmSave(after));
        } else {
            self.proceed(ctx, after);
        }
    }

    // ----- clipboard ------------------------------------------------------

    fn selection_image(&self) -> Option<Img> {
        let s = self.sel.as_ref()?;
        let mut img = if s.floating { s.img.clone() } else { self.base.crop(s.x, s.y, s.img.w, s.img.h, self.bg) };
        if let Some(m) = &s.mask {
            for (i, keep) in m.iter().enumerate() {
                if !keep {
                    img.px[i] = self.bg;
                }
            }
        }
        Some(img)
    }

    fn copy(&mut self) {
        if let Some(img) = self.selection_image() {
            if let Ok(mut cb) = arboard::Clipboard::new() {
                let data = arboard::ImageData { width: img.w, height: img.h, bytes: img.to_rgba().into() };
                let _ = cb.set_image(data);
            }
            self.internal_clip = Some(img);
        }
    }

    fn clear_sel(&mut self) {
        if let Some(s) = self.sel.take() {
            if !s.floating {
                self.push_undo();
                self.base.fill_masked(s.x, s.y, s.img.w, s.img.h, s.mask.as_deref(), self.bg);
            }
            self.dirty = true;
            self.need_upload = true;
        }
    }

    fn clipboard_image(&self) -> Option<Img> {
        if let Ok(mut cb) = arboard::Clipboard::new()
            && let Ok(im) = cb.get_image()
            && im.width > 0
            && im.height > 0
            && let Some(bytes) = im.bytes.get(..im.width * im.height * 4)
        {
            return Some(Img::from_rgba(im.width, im.height, bytes));
        }
        self.internal_clip.clone()
    }

    fn paste_img(&mut self, img: Img) {
        if img.w > self.base.w || img.h > self.base.h {
            self.dialog = Some(Dialog::EnlargePaste(img));
            return;
        }
        self.place_floating(img);
    }

    fn place_floating(&mut self, img: Img) {
        self.finish_pending();
        self.push_undo();
        self.tool = Tool::Select;
        self.sel = Some(Selection { x: 0, y: 0, img, mask: None, floating: true });
        self.scroll_to = Some(Vec2::ZERO);
        self.need_upload = true;
    }

    // ----- actions --------------------------------------------------------

    fn act(&mut self, ctx: &egui::Context, a: Action) {
        match a {
            Action::New => self.guarded(ctx, After::New),
            Action::Open => self.guarded(ctx, After::Open),
            Action::OpenRecent(i) => self.guarded(ctx, After::OpenRecent(i)),
            Action::Save => {
                self.save();
            }
            Action::SaveAs => {
                self.save_as();
            }
            Action::Exit => self.guarded(ctx, After::Exit),
            Action::Undo => {
                if self.textbox.take().is_some() {
                    self.need_upload = true;
                    return;
                }
                if !self.op.is_none() {
                    self.op = Op::None;
                    self.need_upload = true;
                    return;
                }
                self.sel = None;
                if let Some(prev) = self.undo.pop() {
                    self.redo.push(std::mem::replace(&mut self.base, prev));
                    self.dirty = true;
                }
                self.need_upload = true;
            }
            Action::Redo => {
                self.finish_pending();
                if let Some(next) = self.redo.pop() {
                    self.undo.push(std::mem::replace(&mut self.base, next));
                    self.dirty = true;
                }
                self.need_upload = true;
            }
            Action::Copy => self.copy(),
            Action::Cut => {
                self.copy();
                self.clear_sel();
            }
            Action::ClearSel => self.clear_sel(),
            Action::Paste => {
                if let Some(img) = self.clipboard_image() {
                    self.paste_img(img);
                }
            }
            Action::SelectAll => {
                self.finish_pending();
                self.tool = Tool::Select;
                let img = self.base.clone();
                self.sel = Some(Selection { x: 0, y: 0, img, mask: None, floating: false });
            }
            Action::CopyTo => {
                if let Some(img) = self.selection_image()
                    && let Some(p) = Self::save_dialog("Copy To", "untitled")
                    && let Err(e) = Self::write_image(&img, &p)
                {
                    self.dialog = Some(Dialog::Message("PaintCraft".into(), e));
                }
            }
            Action::PasteFrom => {
                if let Some(p) = Self::open_dialog() {
                    match image::open(&p) {
                        Ok(im) => {
                            let rgba = im.to_rgba8();
                            let img = Img::from_rgba(rgba.width() as usize, rgba.height() as usize, rgba.as_raw());
                            self.paste_img(img);
                        }
                        Err(e) => self.dialog = Some(Dialog::Message("PaintCraft".into(), e.to_string())),
                    }
                }
            }
            Action::ToggleToolBox => self.show_toolbox = !self.show_toolbox,
            Action::ToggleColorBox => self.show_colorbox = !self.show_colorbox,
            Action::ToggleStatus => self.show_status = !self.show_status,
            Action::ToggleTextBar => self.show_textbar = !self.show_textbar,
            Action::Zoom(z) => {
                self.zoom = z;
                self.scroll_to = Some(Vec2::ZERO);
            }
            Action::ToggleGrid => self.show_grid = !self.show_grid,
            Action::ToggleThumb => self.show_thumb = !self.show_thumb,
            Action::ViewBitmap => {
                self.finish_pending();
                self.view_bitmap = true;
            }
            Action::FlipRotate => self.dialog = Some(Dialog::FlipRotate { choice: 0, angle: 0 }),
            Action::StretchSkew => {
                self.dialog = Some(Dialog::StretchSkew { sh: "100".into(), sv: "100".into(), kh: "0".into(), kv: "0".into() })
            }
            Action::Invert => self.transform(|img, _| img.invert()),
            Action::Attributes => {
                self.dialog = Some(Dialog::Attributes { w: self.base.w.to_string(), h: self.base.h.to_string() })
            }
            Action::ClearImage => {
                let bg = self.bg;
                if self.sel.is_some() {
                    self.clear_sel();
                } else {
                    self.finish_pending();
                    self.push_undo();
                    self.base.px.fill(bg);
                }
            }
            Action::ToggleOpaque => {
                self.sel_transparent = !self.sel_transparent;
                self.need_upload = true;
            }
            Action::EditColors => {
                let slot = self.palette.iter().position(|c| *c == self.fg).unwrap_or(0);
                self.dialog = Some(Dialog::EditColors { slot, color: self.fg });
            }
            Action::HelpTopics => self.dialog = Some(Dialog::HelpTopics),
            Action::About => self.dialog = Some(Dialog::About),
        }
    }

    /// Apply a picture change to the selection if there is one, otherwise to the whole picture.
    fn transform(&mut self, f: impl Fn(&mut Img, Color32)) {
        self.commit_text();
        self.op = Op::None;
        let bg = self.bg;
        if self.sel.is_some() {
            self.lift_sel();
            if let Some(s) = &mut self.sel {
                if let Some(m) = s.mask.take() {
                    for (i, keep) in m.iter().enumerate() {
                        if !keep {
                            s.img.px[i] = bg;
                        }
                    }
                }
                f(&mut s.img, bg);
            }
        } else {
            self.push_undo();
            f(&mut self.base, bg);
        }
        self.need_upload = true;
    }

    // ----- canvas input ---------------------------------------------------

    fn rand(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }

    fn spray(&mut self, at: P, c: Color32) {
        let r = self.air;
        let n = 6 + r as usize;
        for _ in 0..n {
            let dx = (self.rand() % (2 * r as u64 + 1)) as i32 - r;
            let dy = (self.rand() % (2 * r as u64 + 1)) as i32 - r;
            if dx * dx + dy * dy <= r * r {
                self.base.set(at.0 + dx, at.1 + dy, c);
            }
        }
        self.need_upload = true;
    }

    fn constrain(&self, start: P, cur: P, shift: bool) -> P {
        if !shift {
            return cur;
        }
        let dx = cur.0 - start.0;
        let dy = cur.1 - start.1;
        if matches!(self.tool, Tool::Line | Tool::Curve) {
            let (adx, ady) = (dx.abs(), dy.abs());
            if adx > ady * 2 {
                (cur.0, start.1)
            } else if ady > adx * 2 {
                (start.0, cur.1)
            } else {
                let m = adx.max(ady);
                (start.0 + m * dx.signum(), start.1 + m * dy.signum())
            }
        } else {
            let m = dx.abs().max(dy.abs());
            (start.0 + m * dx.signum(), start.1 + m * dy.signum())
        }
    }

    fn commit_polygon(&mut self, pts: Vec<P>, swap: bool) {
        if pts.len() < 2 {
            return;
        }
        self.push_undo();
        let (fg, bg) = self.colors(swap);
        let (outline, fill) = if self.fill_style == FillStyle::Fill { (fg, fg) } else { (fg, bg) };
        self.base.polygon(&pts, self.line_w, self.fill_style, outline, fill);
    }

    fn draw_shape(&self, img: &mut Img, a: P, b: P, swap: bool) {
        let (fg, bg) = self.colors(swap);
        let (outline, fill) = if self.fill_style == FillStyle::Fill { (fg, fg) } else { (fg, bg) };
        let kind = match self.tool {
            Tool::Line => {
                img.thick_line(a, b, self.line_w, fg);
                return;
            }
            Tool::Ellipse => ShapeKind::Ellipse,
            Tool::RoundRect => ShapeKind::RoundRect,
            _ => ShapeKind::Rect,
        };
        img.shape(kind, a, b, ShapePaint { width: self.line_w, style: self.fill_style, outline, fill });
    }

    fn on_press(&mut self, p: P, secondary: bool, double: bool) {
        let (fg, _) = self.colors(secondary);
        match self.tool {
            Tool::Pencil => {
                self.push_undo();
                self.base.set(p.0, p.1, fg);
                self.op = Op::Freehand { last: p, color: fg, color_erase: false };
            }
            Tool::Brush => {
                self.push_undo();
                self.base.stamp(p.0, p.1, self.brush, fg);
                self.op = Op::Freehand { last: p, color: fg, color_erase: false };
            }
            Tool::Eraser => {
                self.push_undo();
                if secondary {
                    self.base.replace_in_square(p.0, p.1, self.eraser, self.fg, self.bg);
                } else {
                    self.base.stamp(p.0, p.1, Brush::Square(self.eraser), self.bg);
                }
                self.op = Op::Freehand { last: p, color: self.bg, color_erase: secondary };
            }
            Tool::Airbrush => {
                self.push_undo();
                self.spray(p, fg);
                self.op = Op::Airbrush { at: p, color: fg };
            }
            Tool::Fill => {
                if self.base.get(p.0, p.1).is_some() {
                    self.push_undo();
                    self.base.flood_fill(p.0, p.1, fg);
                }
            }
            Tool::Picker => {
                if let Some(c) = self.base.get(p.0, p.1) {
                    if secondary {
                        self.bg = c;
                    } else {
                        self.fg = c;
                    }
                }
                self.tool = self.prev_tool;
            }
            Tool::Magnifier => {
                let nz = if self.zoom > 1.0 { 1.0 } else if self.mag > 1.0 { self.mag } else { 4.0 };
                let off = vec2(p.0 as f32 * nz, p.1 as f32 * nz) - self.view_size / 2.0;
                self.zoom = nz;
                self.scroll_to = Some(off.max(Vec2::ZERO));
            }
            Tool::Line | Tool::Rect | Tool::Ellipse | Tool::RoundRect => {
                self.op = Op::Shape { start: p, cur: p, swap: secondary };
            }
            Tool::Curve => {
                self.op = match self.op.clone() {
                    Op::Curve { p0, p3, swap, stage: 1, .. } => Op::Curve { p0, p3, c1: p, c2: p, stage: 2, swap },
                    Op::Curve { p0, p3, c1, swap, stage: 3, .. } => Op::Curve { p0, p3, c1, c2: p, stage: 4, swap },
                    _ => Op::Curve { p0: p, p3: p, c1: p, c2: p, stage: 0, swap: secondary },
                };
            }
            Tool::Polygon => {
                if let Op::Polygon { mut pts, dragging: false, swap } = self.op.clone() {
                    let first = pts[0];
                    let near = (p.0 - first.0).abs() <= 3 && (p.1 - first.1).abs() <= 3;
                    if double || near {
                        self.op = Op::None;
                        self.commit_polygon(pts, swap);
                    } else {
                        pts.push(p);
                        self.op = Op::Polygon { pts, dragging: true, swap };
                    }
                } else {
                    self.op = Op::Polygon { pts: vec![p, p], dragging: true, swap: secondary };
                }
            }
            Tool::Select | Tool::FreeSelect => {
                if self.sel.as_ref().map(|s| s.contains(p)).unwrap_or(false) {
                    self.lift_sel();
                    let s = self.sel.as_ref().unwrap();
                    self.op = Op::MoveSel { grab: (p.0 - s.x, p.1 - s.y) };
                } else {
                    self.commit_sel();
                    self.op = if self.tool == Tool::Select { Op::SelectDrag { start: p, cur: p } } else { Op::Lasso { pts: vec![p] } };
                }
            }
            Tool::Text => {
                let inside = self
                    .textbox
                    .as_ref()
                    .map(|t| p.0 >= t.x && p.1 >= t.y && p.0 < t.x + t.w && p.1 < t.y + t.h)
                    .unwrap_or(false);
                if !inside {
                    self.commit_text();
                    self.op = Op::TextDrag { start: p, cur: p };
                }
            }
        }
        self.need_upload = true;
    }

    fn on_drag(&mut self, p: P, shift: bool) {
        let (w, h) = (self.base.w as i32, self.base.h as i32);
        let clamp = |p: P| (p.0.clamp(0, w - 1), p.1.clamp(0, h - 1));
        match self.op.clone() {
            Op::Freehand { last, color, color_erase } => {
                if last != p {
                    match self.tool {
                        Tool::Pencil => self.base.brush_line(last, p, Brush::Square(1), color),
                        Tool::Brush => self.base.brush_line(last, p, self.brush, color),
                        _ => {
                            let (d, f, b) = (self.eraser, self.fg, self.bg);
                            let base = &mut self.base;
                            crate::raster::bresenham(last.0, last.1, p.0, p.1, |x, y| {
                                if color_erase {
                                    base.replace_in_square(x, y, d, f, b);
                                } else {
                                    base.stamp(x, y, Brush::Square(d), b);
                                }
                            });
                        }
                    }
                    self.op = Op::Freehand { last: p, color, color_erase };
                    self.need_upload = true;
                }
            }
            Op::Airbrush { color, .. } => self.op = Op::Airbrush { at: p, color },
            Op::Shape { start, swap, .. } => {
                let cur = self.constrain(start, p, shift);
                self.op = Op::Shape { start, cur, swap };
            }
            Op::Curve { p0, p3, c1, c2, stage, swap } => {
                self.op = match stage {
                    0 => Op::Curve { p0, p3: self.constrain(p0, p, shift), c1, c2, stage, swap },
                    2 => Op::Curve { p0, p3, c1: p, c2: p, stage, swap },
                    4 => Op::Curve { p0, p3, c1, c2: p, stage, swap },
                    _ => Op::Curve { p0, p3, c1, c2, stage, swap },
                };
            }
            Op::Polygon { mut pts, dragging: true, swap } => {
                let n = pts.len();
                pts[n - 1] = p;
                self.op = Op::Polygon { pts, dragging: true, swap };
            }
            Op::SelectDrag { start, .. } => self.op = Op::SelectDrag { start, cur: clamp(p) },
            Op::TextDrag { start, .. } => self.op = Op::TextDrag { start, cur: clamp(p) },
            Op::Lasso { mut pts } => {
                let p = clamp(p);
                if pts.last() != Some(&p) {
                    pts.push(p);
                }
                self.op = Op::Lasso { pts };
            }
            Op::MoveSel { grab } => {
                if let Some(s) = &mut self.sel {
                    s.x = p.0 - grab.0;
                    s.y = p.1 - grab.1;
                }
            }
            Op::Resize { edge, .. } => self.op = Op::Resize { edge, cur: p },
            _ => {}
        }
    }

    fn on_release(&mut self) {
        match self.op.clone() {
            Op::Freehand { .. } | Op::Airbrush { .. } | Op::MoveSel { .. } => self.op = Op::None,
            Op::Shape { start, cur, swap } => {
                self.op = Op::None;
                self.push_undo();
                let mut img = std::mem::replace(&mut self.base, Img::new(1, 1, Color32::WHITE));
                self.draw_shape(&mut img, start, cur, swap);
                self.base = img;
            }
            Op::Curve { p0, p3, c1, c2, stage, swap } => {
                if stage == 4 {
                    self.op = Op::None;
                    self.push_undo();
                    let (c, _) = self.colors(swap);
                    let pts = bezier_points(p0, c1, c2, p3);
                    self.base.polyline(&pts, self.line_w, c);
                } else {
                    let next = if stage == 0 || stage == 2 { stage + 1 } else { stage };
                    self.op = Op::Curve { p0, p3, c1, c2, stage: next, swap };
                }
            }
            Op::Polygon { pts, swap, .. } => self.op = Op::Polygon { pts, dragging: false, swap },
            Op::SelectDrag { start, cur } => {
                self.op = Op::None;
                let (x0, x1) = (start.0.min(cur.0), start.0.max(cur.0));
                let (y0, y1) = (start.1.min(cur.1), start.1.max(cur.1));
                if x1 > x0 && y1 > y0 {
                    let (w, h) = ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize);
                    let img = self.base.crop(x0, y0, w, h, self.bg);
                    self.sel = Some(Selection { x: x0, y: y0, img, mask: None, floating: false });
                }
            }
            Op::Lasso { pts } => {
                self.op = Op::None;
                if let Some((x, y, w, h, mask)) = lasso_mask(&pts) {
                    let img = self.base.crop(x, y, w, h, self.bg);
                    self.sel = Some(Selection { x, y, img, mask: Some(mask), floating: false });
                }
            }
            Op::TextDrag { start, cur } => {
                self.op = Op::None;
                let x = start.0.min(cur.0);
                let y = start.1.min(cur.1);
                let w = ((start.0 - cur.0).abs() + 1).max(60);
                let h = ((start.1 - cur.1).abs() + 1).max(30);
                self.textbox = Some(TextBox { x, y, w, h, text: String::new() });
            }
            Op::Resize { edge, cur } => {
                self.op = Op::None;
                let nw = if edge != 1 { cur.0.max(1) as usize } else { self.base.w };
                let nh = if edge != 0 { cur.1.max(1) as usize } else { self.base.h };
                if nw != self.base.w || nh != self.base.h {
                    self.push_undo();
                    self.base = self.base.resized(nw, nh, self.bg);
                }
            }
            Op::None => {}
        }
        self.need_upload = true;
    }

    fn build_display(&mut self) {
        let mut d = self.base.clone();
        if let Some(s) = &self.sel
            && s.floating
        {
            let t = if self.sel_transparent { Some(self.bg) } else { None };
            d.blit(&s.img, s.x, s.y, s.mask.as_deref(), t);
        }
        match &self.op {
            Op::Shape { start, cur, swap } => self.draw_shape(&mut d, *start, *cur, *swap),
            Op::Curve { p0, p3, c1, c2, swap, .. } => {
                let (c, _) = self.colors(*swap);
                d.polyline(&bezier_points(*p0, *c1, *c2, *p3), self.line_w, c);
            }
            Op::Polygon { pts, swap, .. } => {
                let (c, _) = self.colors(*swap);
                d.polyline(pts, self.line_w, c);
            }
            _ => {}
        }
        self.caret = None;
        if let Some(tb) = &self.textbox {
            self.caret = Some(text::render(&mut d, tb, &self.fonts, self.text_style, self.fg, self.bg, self.text_opaque));
        }
        self.display = d;
    }
}

fn setup_style(ctx: &egui::Context) {
    let mut v = egui::Visuals::light();
    v.panel_fill = FACE;
    v.window_fill = FACE;
    v.extreme_bg_color = Color32::WHITE;
    v.faint_bg_color = LIGHT;
    v.window_stroke = Stroke::new(1.0, DARK);
    v.window_corner_radius = 0.into();
    v.menu_corner_radius = 0.into();
    v.window_shadow = egui::epaint::Shadow { offset: [2, 2], blur: 0, spread: 0, color: Color32::from_black_alpha(90) };
    v.popup_shadow = egui::epaint::Shadow { offset: [2, 2], blur: 0, spread: 0, color: Color32::from_black_alpha(90) };
    v.selection.bg_fill = NAVY;
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    v.hyperlink_color = NAVY;
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = 0.into();
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Color32::BLACK);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, SHADOW);
    v.widgets.noninteractive.bg_fill = FACE;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::BLACK);
    v.widgets.inactive.bg_fill = FACE;
    v.widgets.inactive.weak_bg_fill = FACE;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, SHADOW);
    for w in [&mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        w.bg_fill = NAVY;
        w.weak_bg_fill = NAVY;
        w.bg_stroke = Stroke::NONE;
    }
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        use egui::{FontFamily, FontId, TextStyle as TS};
        s.text_styles.insert(TS::Body, FontId::new(13.0, FontFamily::Proportional));
        s.text_styles.insert(TS::Button, FontId::new(13.0, FontFamily::Proportional));
        s.text_styles.insert(TS::Small, FontId::new(10.0, FontFamily::Proportional));
        s.spacing.button_padding = vec2(8.0, 2.0);
        s.spacing.item_spacing = vec2(4.0, 3.0);
        s.spacing.menu_margin = egui::Margin::same(3);
    });
}

impl eframe::App for PaintApp {
    fn ui(&mut self, root: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = &root.ctx().clone();
        self.frame_no += 1;
        self.hint = None;

        let title = format!("{}{} - PaintCraft", self.doc_name(), if self.dirty { "*" } else { "" });
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }

        // Ask before closing with unsaved changes.
        if ctx.input(|i| i.viewport().close_requested()) && self.dirty && !self.allow_close {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.finish_pending();
            self.dialog = Some(Dialog::ConfirmSave(After::Exit));
        }

        for a in self.keyboard(ctx) {
            self.act(ctx, a);
        }
        if let Some(a) = self.menu_bar(root) {
            self.act(ctx, a);
        }
        self.status_bar(root);
        self.color_box(root);
        self.tool_box(root);

        let animating = !self.op.is_none() || self.textbox.is_some() || self.sel.as_ref().map(|s| s.floating).unwrap_or(false);
        if self.need_upload || animating || self.tex.is_none() {
            self.build_display();
            let ci = self.display.to_color_image();
            match &mut self.tex {
                Some(t) => t.set(ci, TextureOptions::NEAREST),
                None => self.tex = Some(ctx.load_texture("canvas", ci, TextureOptions::NEAREST)),
            }
            self.need_upload = false;
        }
        self.canvas(root);
        if self.need_upload {
            ctx.request_repaint();
        }
        self.text_toolbar(ctx);
        self.thumbnail(ctx);
        self.dialogs(ctx);
        self.view_bitmap_layer(ctx);

        // --screenshot: draw ~120 frames, save the window picture, quit.
        if let Some(path) = self.screenshot.clone() {
            ctx.request_repaint();
            if self.frame_no >= 120 && !self.shot_sent {
                self.shot_sent = true;
                let slot = self.shot.clone();
                let c2 = ctx.clone();
                ctx.request_screenshot(move |img| {
                    *slot.lock().unwrap() = Some(img);
                    c2.request_repaint();
                });
            }
            let shot = self.shot.lock().unwrap().take();
            if let Some(img) = shot {
                let [w, h] = img.resolution();
                let mut bytes = Vec::with_capacity(w * h * 4);
                for c in img.pixels() {
                    bytes.extend_from_slice(&[c.r(), c.g(), c.b(), 255]);
                }
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if let Err(e) = image::save_buffer(&path, &bytes, w as u32, h as u32, image::ColorType::Rgba8) {
                    eprintln!("could not save screenshot: {e}");
                }
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            if self.frame_no > 1500 {
                eprintln!("screenshot never arrived");
                std::process::exit(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(img: &Img, c: Color32) -> usize {
        img.px.iter().filter(|p| **p == c).count()
    }

    fn drag(app: &mut PaintApp, a: P, b: P, secondary: bool) {
        app.on_press(a, secondary, false);
        app.on_drag(((a.0 + b.0) / 2, (a.1 + b.1) / 2), false);
        app.on_drag(b, false);
        app.on_release();
    }

    #[test]
    fn pencil_brush_and_undo() {
        let mut app = PaintApp::blank(None);
        drag(&mut app, (10, 10), (100, 10), false);
        assert_eq!(count(&app.base, Color32::BLACK), 91);
        app.tool = Tool::Brush;
        app.fg = Color32::RED;
        drag(&mut app, (10, 50), (100, 50), false);
        assert!(count(&app.base, Color32::RED) > 300);
        app.act(&egui::Context::default(), Action::Undo);
        assert_eq!(count(&app.base, Color32::RED), 0);
        app.act(&egui::Context::default(), Action::Redo);
        assert!(count(&app.base, Color32::RED) > 300);
    }

    #[test]
    fn shapes_fill_and_picker() {
        let mut app = PaintApp::blank(None);
        app.tool = Tool::Rect;
        drag(&mut app, (10, 10), (59, 39), false);
        assert_eq!(count(&app.base, Color32::BLACK), 2 * 50 + 2 * 28);
        app.tool = Tool::Fill;
        app.fg = Color32::GREEN;
        app.on_press((20, 20), false, false);
        app.on_release();
        assert_eq!(count(&app.base, Color32::GREEN), 48 * 28);
        app.tool = Tool::Picker;
        app.prev_tool = Tool::Fill;
        app.on_press((20, 20), true, false);
        app.on_release();
        assert_eq!(app.bg, Color32::GREEN);
        assert_eq!(app.tool, Tool::Fill);
        app.tool = Tool::Ellipse;
        app.fill_style = FillStyle::Fill;
        app.fg = Color32::BLUE;
        drag(&mut app, (200, 200), (299, 299), false);
        let n = count(&app.base, Color32::BLUE);
        assert!((7500..8100).contains(&n), "ellipse area {n}");
    }

    #[test]
    fn polygon_and_curve() {
        let mut app = PaintApp::blank(None);
        app.tool = Tool::Polygon;
        app.fill_style = FillStyle::Fill;
        drag(&mut app, (10, 10), (110, 10), false);
        app.on_press((110, 110), false, false);
        app.on_release();
        app.on_press((10, 110), false, false);
        app.on_release();
        app.on_press((10, 110), false, true);
        app.on_release();
        assert!(app.op.is_none());
        assert!(count(&app.base, Color32::BLACK) > 9000);
        app.tool = Tool::Curve;
        app.fg = Color32::RED;
        drag(&mut app, (200, 200), (300, 200), false);
        drag(&mut app, (250, 150), (250, 120), false);
        assert!(!app.op.is_none());
        drag(&mut app, (260, 260), (260, 280), false);
        assert!(app.op.is_none());
        assert!(count(&app.base, Color32::RED) > 100);
    }

    #[test]
    fn select_move_and_text() {
        let mut app = PaintApp::blank(None);
        app.base.fill_rect(10, 10, 19, 19, Color32::RED);
        app.tool = Tool::Select;
        drag(&mut app, (5, 5), (25, 25), false);
        assert!(app.sel.is_some());
        drag(&mut app, (15, 15), (115, 15), false);
        app.commit_sel();
        assert_eq!(app.base.get(15, 15), Some(Color32::WHITE));
        assert_eq!(app.base.get(115, 15), Some(Color32::RED));
        assert_eq!(count(&app.base, Color32::RED), 100);
        app.set_tool(Tool::Text);
        drag(&mut app, (100, 100), (300, 160), false);
        app.textbox.as_mut().unwrap().text = "Hello".into();
        app.set_tool(Tool::Pencil);
        assert!(app.base.px.iter().filter(|c| c.r() < 128 && c.g() < 128).count() > 50);
    }

    #[test]
    fn image_menu_operations() {
        let mut app = PaintApp::blank(None);
        app.base.set(0, 0, Color32::RED);
        app.transform(|img, _| *img = img.flip_h());
        assert_eq!(app.base.get(DEFAULT_W as i32 - 1, 0), Some(Color32::RED));
        app.transform(|img, _| *img = img.rotate_cw());
        assert_eq!((app.base.w, app.base.h), (DEFAULT_H, DEFAULT_W));
        app.transform(|img, _| img.invert());
        assert_eq!(count(&app.base, Color32::BLACK), DEFAULT_W * DEFAULT_H - 1);
        app.transform(|img, _| *img = img.stretch(50, 200));
        assert_eq!((app.base.w, app.base.h), (DEFAULT_H / 2, DEFAULT_W * 2));
    }
}
