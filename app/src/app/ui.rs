//! Menus, tool box, colour box, canvas view, status bar and dialogs.

use super::*;
use crate::tools::{self, TOOLS};
use eframe::egui::{CursorIcon, Frame, Key, KeyboardShortcut, Modifiers, Pos2, Sense};

impl PaintApp {
    pub(super) fn menu_bar(&mut self, root: &mut Ui) -> Option<Action> {
        let mut act = None;
        let mut hint = None;
        let has_sel = self.sel.is_some();
        let recent = self.recent.clone();
        let (tb, cb, sb, tt, grid, thumb, opaque) =
            (self.show_toolbox, self.show_colorbox, self.show_status, self.show_textbar, self.show_grid, self.show_thumb, !self.sel_transparent);
        let can_undo = !self.undo.is_empty() || self.textbox.is_some() || !self.op.is_none();
        let can_redo = !self.redo.is_empty();
        let zoom = self.zoom;
        let text_tool = self.tool == Tool::Text;
        egui::Panel::top("menu")
            .frame(Frame::new().fill(FACE).inner_margin(egui::Margin { left: 2, right: 2, top: 1, bottom: 1 }))
            .show(root, |ui| {
                egui::MenuBar::new().ui(ui, |ui| {
                    let h = &mut hint;
                    let a = &mut act;
                    ui.menu_button("File", |ui| {
                        if item(ui, h, "New", &cmd("N"), true, "Creates a new document.") {
                            *a = Some(Action::New)
                        }
                        if item(ui, h, "Open...", &cmd("O"), true, "Opens an existing document.") {
                            *a = Some(Action::Open)
                        }
                        if item(ui, h, "Save", &cmd("S"), true, "Saves the active document.") {
                            *a = Some(Action::Save)
                        }
                        if item(ui, h, "Save As...", "", true, "Saves the active document with a new name.") {
                            *a = Some(Action::SaveAs)
                        }
                        ui.separator();
                        item(ui, h, "From Scanner or Camera...", "", false, "Not available in this version.");
                        ui.separator();
                        item(ui, h, "Print Preview", "", false, "Not available in this version.");
                        item(ui, h, "Page Setup...", "", false, "Not available in this version.");
                        item(ui, h, "Print...", &cmd("P"), false, "Not available in this version.");
                        ui.separator();
                        item(ui, h, "Send...", "", false, "Not available in this version.");
                        ui.separator();
                        item(ui, h, "Set As Background (Tiled)", "", false, "Not available in this version.");
                        item(ui, h, "Set As Background (Centered)", "", false, "Not available in this version.");
                        if !recent.is_empty() {
                            ui.separator();
                            for (i, p) in recent.iter().enumerate() {
                                let name = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                                if item(ui, h, &format!("{} {}", i + 1, name), "", true, "Opens this document.") {
                                    *a = Some(Action::OpenRecent(i))
                                }
                            }
                        }
                        ui.separator();
                        let exit_sc = if cfg!(target_os = "macos") { "Cmd+Q" } else { "Alt+F4" };
                        if item(ui, h, "Exit", exit_sc, true, "Quits PaintCraft.") {
                            *a = Some(Action::Exit)
                        }
                    });
                    ui.menu_button("Edit", |ui| {
                        if item(ui, h, "Undo", &cmd("Z"), can_undo, "Undoes the last action.") {
                            *a = Some(Action::Undo)
                        }
                        if item(ui, h, "Repeat", &cmd("Y"), can_redo, "Redoes the previously undone action.") {
                            *a = Some(Action::Redo)
                        }
                        ui.separator();
                        if item(ui, h, "Cut", &cmd("X"), has_sel, "Cuts the selection and puts it on the Clipboard.") {
                            *a = Some(Action::Cut)
                        }
                        if item(ui, h, "Copy", &cmd("C"), has_sel, "Copies the selection and puts it on the Clipboard.") {
                            *a = Some(Action::Copy)
                        }
                        if item(ui, h, "Paste", &cmd("V"), true, "Inserts the contents of the Clipboard.") {
                            *a = Some(Action::Paste)
                        }
                        if item(ui, h, "Clear Selection", "Del", has_sel, "Deletes the selection.") {
                            *a = Some(Action::ClearSel)
                        }
                        if item(ui, h, "Select All", &cmd("A"), true, "Selects everything.") {
                            *a = Some(Action::SelectAll)
                        }
                        ui.separator();
                        if item(ui, h, "Copy To...", "", has_sel, "Copies the selection to a file.") {
                            *a = Some(Action::CopyTo)
                        }
                        if item(ui, h, "Paste From...", "", true, "Pastes a file into the selection.") {
                            *a = Some(Action::PasteFrom)
                        }
                    });
                    ui.menu_button("View", |ui| {
                        if check_item(ui, h, "Tool Box", &cmd("T"), tb, "Shows or hides the tool box.") {
                            *a = Some(Action::ToggleToolBox)
                        }
                        if check_item(ui, h, "Color Box", &cmd("L"), cb, "Shows or hides the color box.") {
                            *a = Some(Action::ToggleColorBox)
                        }
                        if check_item(ui, h, "Status Bar", "", sb, "Shows or hides the status bar.") {
                            *a = Some(Action::ToggleStatus)
                        }
                        if check_item_enabled(ui, h, "Text Toolbar", "", tt, text_tool, "Shows or hides the text toolbar.") {
                            *a = Some(Action::ToggleTextBar)
                        }
                        ui.separator();
                        ui.menu_button("Zoom", |ui| {
                            if item(ui, h, "Normal Size", &cmd("PgUp"), zoom != 1.0, "Displays your image at its normal size.") {
                                *a = Some(Action::Zoom(1.0))
                            }
                            if item(ui, h, "Large Size", &cmd("PgDn"), zoom != 4.0, "Displays your image at 400% of its normal size.") {
                                *a = Some(Action::Zoom(4.0))
                            }
                            ui.menu_button("Custom", |ui| {
                                for z in ZOOMS {
                                    let label = format!("{}%", z * 100.0);
                                    if check_item(ui, h, &label, "", zoom == z, "Zooms the picture.") {
                                        *a = Some(Action::Zoom(z))
                                    }
                                }
                            });
                            ui.separator();
                            if check_item_enabled(ui, h, "Show Grid", &cmd("G"), grid, zoom >= 4.0, "Shows or hides the grid (at 400% or larger).") {
                                *a = Some(Action::ToggleGrid)
                            }
                            if check_item_enabled(ui, h, "Show Thumbnail", "", thumb, zoom > 1.0, "Shows or hides the thumbnail view window.") {
                                *a = Some(Action::ToggleThumb)
                            }
                        });
                        if item(ui, h, "View Bitmap", &cmd("F"), true, "Displays the entire picture.") {
                            *a = Some(Action::ViewBitmap)
                        }
                    });
                    ui.menu_button("Image", |ui| {
                        if item(ui, h, "Flip/Rotate...", &cmd("R"), true, "Flips or rotates the picture or a selection.") {
                            *a = Some(Action::FlipRotate)
                        }
                        if item(ui, h, "Stretch/Skew...", &cmd("W"), true, "Stretches or skews the picture or a selection.") {
                            *a = Some(Action::StretchSkew)
                        }
                        if item(ui, h, "Invert Colors", &cmd("I"), true, "Inverts the colors of the picture or a selection.") {
                            *a = Some(Action::Invert)
                        }
                        if item(ui, h, "Attributes...", &cmd("E"), true, "Changes the size of the picture.") {
                            *a = Some(Action::Attributes)
                        }
                        if item(ui, h, "Clear Image", &cmd_shift("N"), true, "Clears the picture or selection.") {
                            *a = Some(Action::ClearImage)
                        }
                        if check_item(ui, h, "Draw Opaque", "", opaque, "Makes the current selection either opaque or transparent.") {
                            *a = Some(Action::ToggleOpaque)
                        }
                    });
                    ui.menu_button("Colors", |ui| {
                        if item(ui, h, "Edit Colors...", "", true, "Creates a new color.") {
                            *a = Some(Action::EditColors)
                        }
                    });
                    ui.menu_button("Help", |ui| {
                        if item(ui, h, "Help Topics", "", true, "Displays Help for the current task or command.") {
                            *a = Some(Action::HelpTopics)
                        }
                        ui.separator();
                        if item(ui, h, "About PaintCraft", "", true, "Displays program information and version number.") {
                            *a = Some(Action::About)
                        }
                    });
                });
            });
        if hint.is_some() {
            self.hint = hint;
        }
        act
    }

    pub(super) fn status_bar(&mut self, root: &mut Ui) {
        if !self.show_status {
            return;
        }
        let msg = self.hint.clone().unwrap_or_else(|| DEFAULT_HINT.to_string());
        let coords = self.hover_px.map(|p| format!("{},{}", p.0, p.1)).unwrap_or_default();
        let size = match &self.op {
            Op::Shape { start, cur, .. } | Op::SelectDrag { start, cur } | Op::TextDrag { start, cur } => {
                format!("{}x{}", (cur.0 - start.0).abs() + 1, (cur.1 - start.1).abs() + 1)
            }
            Op::Resize { cur, .. } => format!("{}x{}", cur.0.max(1), cur.1.max(1)),
            _ => self.sel.as_ref().map(|s| format!("{}x{}", s.img.w, s.img.h)).unwrap_or_default(),
        };
        egui::Panel::bottom("status").exact_size(22.0).frame(Frame::new().fill(FACE)).show(root, |ui| {
            let r = ui.max_rect();
            let p = ui.painter();
            let cell_h = r.height() - 4.0;
            let w2 = 110.0;
            let main = Rect::from_min_max(pos2(r.left() + 2.0, r.top() + 2.0), pos2(r.right() - 2.0 * w2 - 22.0, r.top() + 2.0 + cell_h));
            let c1 = Rect::from_min_size(pos2(main.right() + 2.0, main.top()), vec2(w2, cell_h));
            let c2 = Rect::from_min_size(pos2(c1.right() + 2.0, main.top()), vec2(w2, cell_h));
            for (rect, text) in [(main, msg.as_str()), (c1, coords.as_str()), (c2, size.as_str())] {
                thin_sunken(p, rect);
                let clip = p.with_clip_rect(rect.shrink(1.0));
                clip.text(pos2(rect.left() + 4.0, rect.center().y), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(12.0), Color32::BLACK);
            }
            // Size grip.
            let g = r.right_bottom() - vec2(3.0, 3.0);
            for i in 0..3 {
                let o = 4.0 * i as f32 + 3.0;
                p.line_segment([g - vec2(o, 0.0), g - vec2(0.0, o)], Stroke::new(1.0, Color32::WHITE));
                p.line_segment([g - vec2(o - 1.0, 0.0), g - vec2(0.0, o - 1.0)], Stroke::new(1.0, SHADOW));
            }
        });
    }

    pub(super) fn color_box(&mut self, root: &mut Ui) {
        if !self.show_colorbox {
            return;
        }
        let mut hint = None;
        egui::Panel::bottom("colors").exact_size(48.0).frame(Frame::new().fill(FACE)).show(root, |ui| {
            let r = ui.max_rect();
            let p = ui.painter().clone();
            p.line_segment([r.left_top() + vec2(0.0, 0.5), r.right_top() + vec2(0.0, 0.5)], Stroke::new(1.0, Color32::WHITE));
            // Current colours: foreground on top, background behind.
            let ind = Rect::from_min_size(r.min + vec2(4.0, 6.0), vec2(32.0, 34.0));
            p.rect_filled(ind, 0.0, Color32::WHITE);
            for y in (0..34).step_by(2) {
                for x in (0..32).step_by(2) {
                    if (x / 2 + y / 2) % 2 == 0 {
                        p.rect_filled(Rect::from_min_size(ind.min + vec2(x as f32, y as f32), vec2(1.0, 1.0)), 0.0, FACE);
                    }
                }
            }
            bevel(&p, ind, false);
            let bgr = Rect::from_min_size(ind.min + vec2(13.0, 14.0), vec2(14.0, 14.0));
            p.rect_filled(bgr, 0.0, self.bg);
            bevel(&p, bgr, true);
            let fgr = Rect::from_min_size(ind.min + vec2(5.0, 5.0), vec2(14.0, 14.0));
            p.rect_filled(fgr, 0.0, self.fg);
            bevel(&p, fgr, true);
            if ui.rect_contains_pointer(ind) {
                hint = Some("Shows the foreground (top) and background (bottom) colors.".to_string());
            }
            // Palette.
            let start = pos2(ind.right() + 3.0, ind.top() + 1.0);
            for i in 0..28 {
                let col = i % 14;
                let row = i / 14;
                let cell = Rect::from_min_size(start + vec2(col as f32 * 16.0, row as f32 * 16.0), vec2(16.0, 16.0));
                p.rect_filled(cell.shrink(2.0), 0.0, self.palette[i]);
                bevel(&p, cell, false);
                let resp = ui.interact(cell, ui.scope_id().with(("pal", i)), Sense::click());
                if resp.hovered() {
                    hint = Some("Selects colors. Left-click for foreground, right-click for background. Double-click to edit.".into());
                }
                if resp.double_clicked() {
                    self.dialog = Some(Dialog::EditColors { slot: i, color: self.palette[i] });
                } else if resp.clicked() {
                    self.fg = self.palette[i];
                    self.need_upload = true;
                } else if resp.secondary_clicked() {
                    self.bg = self.palette[i];
                    self.need_upload = true;
                }
            }
        });
        if hint.is_some() {
            self.hint = hint;
        }
    }

    pub(super) fn tool_box(&mut self, root: &mut Ui) {
        if !self.show_toolbox {
            return;
        }
        let mut hint = None;
        let mut new_tool = None;
        egui::Panel::left("tools").exact_size(60.0).resizable(false).frame(Frame::new().fill(FACE)).show(root, |ui| {
            let r = ui.max_rect();
            let p = ui.painter().clone();
            let bs = 25.0;
            let origin = r.min + vec2(5.0, 4.0);
            for (i, t) in TOOLS.iter().enumerate() {
                let cell = Rect::from_min_size(origin + vec2((i % 2) as f32 * bs, (i / 2) as f32 * bs), vec2(bs, bs));
                let resp = ui.interact(cell, ui.scope_id().with(("tool", i)), Sense::click());
                let selected = *t == self.tool;
                if selected {
                    // Pressed-in button with a dithered face.
                    p.rect_filled(cell, 0.0, Color32::WHITE);
                    for y in 0..25 {
                        for x in ((y % 2)..25).step_by(2) {
                            p.rect_filled(Rect::from_min_size(cell.min + vec2(x as f32, y as f32), vec2(1.0, 1.0)), 0.0, FACE);
                        }
                    }
                } else {
                    p.rect_filled(cell, 0.0, FACE);
                }
                bevel(&p, cell, !selected);
                let shift = if selected { vec2(1.0, 1.0) } else { Vec2::ZERO };
                let icon = Rect::from_center_size(cell.center() + shift, vec2(16.0, 16.0));
                tools::draw_icon(&p, icon, *t);
                if resp.hovered() {
                    hint = Some(t.hint().to_string());
                }
                let resp = resp.on_hover_text(t.name());
                if resp.clicked() {
                    new_tool = Some(*t);
                }
            }
            let ob = Rect::from_min_size(origin + vec2(4.0, 8.0 * bs + 6.0), vec2(42.0, 66.0));
            self.option_box(ui, &p, ob);
        });
        if let Some(t) = new_tool {
            self.set_tool(t);
        }
        if hint.is_some() {
            self.hint = hint;
        }
    }

    fn option_box(&mut self, ui: &mut Ui, p: &Painter, ob: Rect) {
        p.rect_filled(ob, 0.0, FACE);
        thin_sunken(p, ob);
        let inner = ob.shrink(2.0);
        let click = |ui: &mut Ui, r: Rect, k: usize| -> bool { ui.interact(r, ui.scope_id().with(("opt", k)), Sense::click()).clicked() };
        let sel_bg = |r: Rect, on: bool| {
            if on {
                p.rect_filled(r, 0.0, NAVY);
            }
        };
        let ink = |on: bool| if on { Color32::WHITE } else { DARK };
        match self.tool {
            Tool::Select | Tool::FreeSelect | Tool::Text => {
                let cur_transparent = if self.tool == Tool::Text { !self.text_opaque } else { self.sel_transparent };
                for k in 0..2 {
                    let r = Rect::from_min_size(inner.min + vec2(0.0, k as f32 * 31.0), vec2(inner.width(), 30.0));
                    sel_bg(r, cur_transparent == (k == 1));
                    tools::draw_selection_mode(p, Rect::from_center_size(r.center(), vec2(30.0, 20.0)), k == 1);
                    if click(ui, r, k) {
                        if self.tool == Tool::Text {
                            self.text_opaque = k == 0;
                        } else {
                            self.sel_transparent = k == 1;
                        }
                        self.need_upload = true;
                    }
                }
            }
            Tool::Eraser => {
                for (k, s) in ERASERS.iter().enumerate() {
                    let r = Rect::from_min_size(inner.min + vec2(0.0, k as f32 * 15.5), vec2(inner.width(), 15.0));
                    let on = self.eraser == *s;
                    sel_bg(r, on);
                    p.rect_filled(Rect::from_center_size(r.center(), vec2(*s as f32, *s as f32)), 0.0, ink(on));
                    if click(ui, r, k) {
                        self.eraser = *s;
                    }
                }
            }
            Tool::Magnifier => {
                for (k, m) in MAGS.iter().enumerate() {
                    let r = Rect::from_min_size(inner.min + vec2(0.0, k as f32 * 15.5), vec2(inner.width(), 15.0));
                    let on = self.mag == *m;
                    sel_bg(r, on);
                    p.text(r.center(), egui::Align2::CENTER_CENTER, format!("{m}x"), egui::FontId::proportional(11.0), ink(on));
                    if click(ui, r, k) {
                        self.mag = *m;
                    }
                }
            }
            Tool::Brush => {
                for (k, b) in BRUSHES.iter().enumerate() {
                    let r = Rect::from_min_size(inner.min + vec2((k % 3) as f32 * 12.6, (k / 3) as f32 * 15.5), vec2(12.6, 15.0));
                    let on = self.brush == *b;
                    sel_bg(r, on);
                    let c = ink(on);
                    let ctr = r.center();
                    match b {
                        Brush::Round(d) => {
                            p.circle_filled(ctr, (*d as f32 / 2.0).max(0.8), c);
                        }
                        Brush::Square(d) => {
                            p.rect_filled(Rect::from_center_size(ctr, vec2(*d as f32, *d as f32)), 0.0, c);
                        }
                        Brush::Slash(l) => {
                            let h = *l as f32 / 2.0;
                            p.line_segment([ctr + vec2(-h, h), ctr + vec2(h, -h)], Stroke::new(1.5, c));
                        }
                        Brush::Backslash(l) => {
                            let h = *l as f32 / 2.0;
                            p.line_segment([ctr + vec2(-h, -h), ctr + vec2(h, h)], Stroke::new(1.5, c));
                        }
                    }
                    if click(ui, r, k) {
                        self.brush = *b;
                    }
                }
            }
            Tool::Airbrush => {
                let cells = [
                    Rect::from_min_size(inner.min, vec2(19.0, 30.0)),
                    Rect::from_min_size(inner.min + vec2(19.0, 0.0), vec2(19.0, 30.0)),
                    Rect::from_min_size(inner.min + vec2(0.0, 31.0), vec2(inner.width(), 30.0)),
                ];
                for (k, r) in cells.iter().enumerate() {
                    let on = self.air == AIRBRUSH[k];
                    sel_bg(*r, on);
                    let c = ink(on);
                    let rad = AIRBRUSH[k] as f32 * 0.9;
                    let mut seed = 7u32 + k as u32;
                    for _ in 0..(10 + k * 8) {
                        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
                        let a = (seed >> 8) as f32 / 16777216.0 * std::f32::consts::TAU;
                        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
                        let d = ((seed >> 8) as f32 / 16777216.0).sqrt() * rad;
                        p.rect_filled(Rect::from_min_size(r.center() + vec2(a.cos() * d, a.sin() * d), vec2(1.0, 1.0)), 0.0, c);
                    }
                    if click(ui, *r, k) {
                        self.air = AIRBRUSH[k];
                    }
                }
            }
            Tool::Line | Tool::Curve => {
                for k in 0..5 {
                    let r = Rect::from_min_size(inner.min + vec2(0.0, k as f32 * 12.4), vec2(inner.width(), 12.0));
                    let on = self.line_w == k as i32 + 1;
                    sel_bg(r, on);
                    p.rect_filled(Rect::from_center_size(r.center(), vec2(inner.width() - 8.0, k as f32 + 1.0)), 0.0, ink(on));
                    if click(ui, r, k) {
                        self.line_w = k as i32 + 1;
                    }
                }
            }
            Tool::Rect | Tool::Ellipse | Tool::RoundRect | Tool::Polygon => {
                let styles = [FillStyle::Outline, FillStyle::OutlineFill, FillStyle::Fill];
                for (k, s) in styles.iter().enumerate() {
                    let r = Rect::from_min_size(inner.min + vec2(0.0, k as f32 * 20.6), vec2(inner.width(), 20.0));
                    let on = self.fill_style == *s;
                    sel_bg(r, on);
                    let sw = Rect::from_center_size(r.center(), vec2(26.0, 12.0));
                    let c = ink(on);
                    match s {
                        FillStyle::Outline => {
                            p.rect_stroke(sw, 0.0, Stroke::new(1.0, c), egui::StrokeKind::Inside);
                        }
                        FillStyle::OutlineFill => {
                            p.rect_filled(sw, 0.0, SHADOW);
                            p.rect_stroke(sw, 0.0, Stroke::new(1.0, c), egui::StrokeKind::Inside);
                        }
                        FillStyle::Fill => {
                            p.rect_filled(sw, 0.0, SHADOW);
                        }
                    }
                    if click(ui, r, k) {
                        self.fill_style = *s;
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn canvas(&mut self, root: &mut Ui) {
        let ctx = &root.ctx().clone();
        let blocked = self.dialog.is_some() || self.view_bitmap;
        egui::CentralPanel::default().frame(Frame::new().fill(SHADOW)).show(root, |ui| {
            let mut sa = egui::ScrollArea::both().auto_shrink([false, false]).scroll_source(egui::containers::scroll_area::ScrollSource { drag: egui::containers::scroll_area::DragScroll::Never, ..Default::default() });
            if let Some(off) = self.scroll_to.take() {
                sa = sa.scroll_offset(off);
            }
            let out = sa.show(ui, |ui| {
                let z = self.zoom;
                let csize = vec2(self.base.w as f32 * z, self.base.h as f32 * z);
                let (area, _) = ui.allocate_exact_size(csize + vec2(14.0, 14.0), Sense::hover());
                let crect = Rect::from_min_size((area.min + vec2(3.0, 3.0)).round(), csize);
                let resp = ui.interact(crect, ui.scope_id().with("canvas"), Sense::click_and_drag());
                let painter = ui.painter().clone();
                if let Some(t) = &self.tex {
                    painter.image(t.id(), crect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                }
                let to_screen = |p: P| crect.min + vec2(p.0 as f32 * z, p.1 as f32 * z);

                if self.show_grid && z >= 4.0 {
                    let clip = ui.clip_rect().intersect(crect);
                    let x0 = ((clip.left() - crect.left()) / z).floor() as i32;
                    let x1 = ((clip.right() - crect.left()) / z).ceil() as i32;
                    let y0 = ((clip.top() - crect.top()) / z).floor() as i32;
                    let y1 = ((clip.bottom() - crect.top()) / z).ceil() as i32;
                    let gs = Stroke::new(1.0, Color32::from_rgba_unmultiplied(128, 128, 128, 160));
                    for x in x0..=x1 {
                        let sx = crect.left() + x as f32 * z;
                        painter.line_segment([pos2(sx, clip.top()), pos2(sx, clip.bottom())], gs);
                    }
                    for y in y0..=y1 {
                        let sy = crect.top() + y as f32 * z;
                        painter.line_segment([pos2(clip.left(), sy), pos2(clip.right(), sy)], gs);
                    }
                }

                // Handles for resizing the picture.
                let handles = [
                    Rect::from_min_size(pos2(crect.right(), crect.center().y - 2.0), vec2(4.0, 4.0)),
                    Rect::from_min_size(pos2(crect.center().x - 2.0, crect.bottom()), vec2(4.0, 4.0)),
                    Rect::from_min_size(crect.right_bottom(), vec2(4.0, 4.0)),
                ];
                for h in handles {
                    painter.rect_filled(h, 0.0, NAVY);
                }
                let mut over_handle = None;
                for (i, h) in handles.iter().enumerate() {
                    if ui.rect_contains_pointer(h.expand(2.0)) {
                        over_handle = Some(i as u8);
                    }
                }

                // Overlays.
                if let Some(s) = &self.sel {
                    let r = Rect::from_min_max(to_screen((s.x, s.y)), to_screen((s.x + s.img.w as i32, s.y + s.img.h as i32)));
                    dashed_rect(&painter, r, NAVY);
                }
                match &self.op {
                    Op::SelectDrag { start, cur } | Op::TextDrag { start, cur } => {
                        let a = (start.0.min(cur.0), start.1.min(cur.1));
                        let b = (start.0.max(cur.0) + 1, start.1.max(cur.1) + 1);
                        dashed_rect(&painter, Rect::from_min_max(to_screen(a), to_screen(b)), NAVY);
                    }
                    Op::Lasso { pts } => {
                        let v: Vec<Pos2> = pts.iter().map(|p| to_screen(*p) + vec2(z / 2.0, z / 2.0)).collect();
                        painter.add(Shape::line(v, Stroke::new(1.0, NAVY)));
                    }
                    Op::Resize { edge, cur } => {
                        let w = if *edge != 1 { cur.0.max(1) } else { self.base.w as i32 };
                        let h = if *edge != 0 { cur.1.max(1) } else { self.base.h as i32 };
                        dashed_rect(&painter, Rect::from_min_max(to_screen((0, 0)), to_screen((w, h))), DARK);
                    }
                    _ => {}
                }
                if let Some(tb) = &self.textbox {
                    let r = Rect::from_min_max(to_screen((tb.x, tb.y)), to_screen((tb.x + tb.w, tb.y + tb.h)));
                    dashed_rect(&painter, r, NAVY);
                    if let Some((cx, cy, ch)) = self.caret {
                        let a = to_screen((cx, cy));
                        painter.line_segment([a, a + vec2(0.0, ch as f32 * z)], Stroke::new(1.0, DARK));
                    }
                }

                // Pointer.
                let pos = ctx.input(|i| i.pointer.interact_pos().or(i.pointer.latest_pos()));
                let to_px = |p: Pos2| (((p.x - crect.left()) / z).floor() as i32, ((p.y - crect.top()) / z).floor() as i32);
                let hovered = resp.hovered() || ui.rect_contains_pointer(crect);
                self.hover_px = None;
                let Some(pp) = pos else { return };
                let px = to_px(pp);
                if hovered && px.0 >= 0 && px.1 >= 0 && (px.0 as usize) < self.base.w && (px.1 as usize) < self.base.h {
                    self.hover_px = Some(px);
                }
                if blocked {
                    return;
                }
                let resizing = if let Op::Resize { edge, .. } = self.op { Some(edge) } else { None };
                if let Some(e) = over_handle.or(resizing) {
                    ctx.set_cursor_icon(match e {
                        0 => CursorIcon::ResizeHorizontal,
                        1 => CursorIcon::ResizeVertical,
                        _ => CursorIcon::ResizeNwSe,
                    });
                } else if hovered {
                    let moving = matches!(self.op, Op::MoveSel { .. })
                        || (matches!(self.tool, Tool::Select | Tool::FreeSelect) && self.sel.as_ref().map(|s| s.contains(px)).unwrap_or(false));
                    ctx.set_cursor_icon(if moving {
                        CursorIcon::Move
                    } else {
                        match self.tool {
                            Tool::Text => CursorIcon::Text,
                            Tool::Magnifier => CursorIcon::ZoomIn,
                            _ => CursorIcon::Crosshair,
                        }
                    });
                }
                let (p_pressed, s_pressed, down, released, double, shift) = ctx.input(|i| {
                    (
                        i.pointer.primary_pressed(),
                        i.pointer.secondary_pressed(),
                        i.pointer.primary_down() || i.pointer.secondary_down(),
                        i.pointer.any_released(),
                        i.pointer.button_double_clicked(egui::PointerButton::Primary),
                        i.modifiers.shift,
                    )
                });
                if (p_pressed || s_pressed) && !self.pressing {
                    if let Some(e) = over_handle {
                        self.finish_pending();
                        self.pressing = true;
                        self.op = Op::Resize { edge: e, cur: (self.base.w as i32, self.base.h as i32) };
                    } else if hovered {
                        self.pressing = true;
                        self.on_press(px, s_pressed && !p_pressed, double);
                    }
                } else if self.pressing && down {
                    let target = if let Op::Resize { .. } = self.op {
                        (((pp.x - crect.left()) / z).round() as i32, ((pp.y - crect.top()) / z).round() as i32)
                    } else {
                        px
                    };
                    self.on_drag(target, shift);
                }
                if self.pressing && (released || !down) {
                    self.pressing = false;
                    self.on_release();
                }
                if let Op::Airbrush { at, color } = self.op {
                    self.spray(at, color);
                    ctx.request_repaint();
                }
            });
            self.view_size = out.inner_rect.size();
        });
    }

    pub(super) fn text_toolbar(&mut self, ctx: &egui::Context) {
        if self.tool != Tool::Text || !self.show_textbar || self.textbox.is_none() {
            return;
        }
        let mut st = self.text_style;
        show_win(ctx, "Fonts", false, |ui| {
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("font").selected_text(text::FONT_NAMES[st.font]).show_ui(ui, |ui| {
                    for (i, n) in text::FONT_NAMES.iter().enumerate() {
                        ui.selectable_value(&mut st.font, i, *n);
                    }
                });
                egui::ComboBox::from_id_salt("size").width(50.0).selected_text(format!("{}", st.size)).show_ui(ui, |ui| {
                    for s in text::SIZES {
                        ui.selectable_value(&mut st.size, s, format!("{s}"));
                    }
                });
                ui.toggle_value(&mut st.bold, egui::RichText::new("B"));
                ui.toggle_value(&mut st.italic, egui::RichText::new("I").italics());
                ui.toggle_value(&mut st.underline, egui::RichText::new("U").underline());
            });
        });
        let old = self.text_style;
        if st.font != old.font || st.size != old.size || st.bold != old.bold || st.italic != old.italic || st.underline != old.underline {
            self.text_style = st;
            self.need_upload = true;
        }
    }

    pub(super) fn thumbnail(&mut self, ctx: &egui::Context) {
        if !self.show_thumb || self.zoom <= 1.0 {
            return;
        }
        let Some(tex) = self.tex.clone() else { return };
        let (w, h) = (self.base.w as f32, self.base.h as f32);
        show_win(ctx, "Thumbnail", false, |ui| {
            let s = (180.0 / w).min(140.0 / h).min(1.0);
            ui.image((tex.id(), vec2(w * s, h * s)));
        });
    }

    pub(super) fn view_bitmap_layer(&mut self, ctx: &egui::Context) {
        if !self.view_bitmap {
            return;
        }
        let screen = ctx.content_rect();
        let tex = self.tex.clone();
        let (w, h) = (self.base.w as f32, self.base.h as f32);
        let mut close = false;
        egui::Area::new(egui::Id::unique("viewbitmap")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(r, 0.0, Color32::from_rgb(0, 128, 128));
            if let Some(t) = &tex {
                let s = (r.width() / w).min(r.height() / h).min(1.0);
                let ir = Rect::from_center_size(r.center(), vec2(w * s, h * s));
                ui.painter().image(t.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            let key = ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Key { pressed: true, .. })));
            if resp.clicked() || resp.secondary_clicked() || key {
                close = true;
            }
        });
        if close {
            self.view_bitmap = false;
        }
    }

    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.dialog.take() else { return };
        let mut close = false;
        type Then = Box<dyn FnOnce(&mut PaintApp, &egui::Context)>;
        let mut after: Option<Then> = None;
        let name = self.doc_name();
        let palette = self.palette;
        match &mut d {
            Dialog::About => {
                show_win(ctx, "About PaintCraft", true, |ui| {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
                        tools::draw_icon(ui.painter(), r, Tool::Brush);
                        ui.vertical(|ui| {
                            ui.strong("PaintCraft");
                            ui.label("Version 0.1");
                            ui.label("A simple painting program for drawing by hand.");
                        });
                    });
                    ui.separator();
                    ui.vertical_centered(|ui| {
                        if ui.button("   OK   ").clicked() {
                            close = true;
                        }
                    });
                });
            }
            Dialog::HelpTopics => {
                show_win(ctx, "PaintCraft Help", true, |ui| {
                    ui.label("Pick a tool on the left, pick a color at the bottom and draw on the white canvas.");
                    ui.label("The left button draws with the foreground color, the right button with the background color.");
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                        egui::Grid::new("help").show(ui, |ui| {
                            for t in TOOLS {
                                ui.strong(t.name());
                                ui.label(t.hint());
                                ui.end_row();
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.label("Hold Shift while drawing lines and shapes to keep them straight or square.");
                    ui.label("Drag the small squares at the canvas edges to change the picture size.");
                    ui.vertical_centered(|ui| {
                        if ui.button("   OK   ").clicked() {
                            close = true;
                        }
                    });
                });
            }
            Dialog::Message(title, msg) => {
                show_win(ctx, title, true, |ui| {
                    ui.label(msg.as_str());
                    ui.vertical_centered(|ui| {
                        if ui.button("   OK   ").clicked() {
                            close = true;
                        }
                    });
                });
            }
            Dialog::EditColors { slot, color } => {
                show_win(ctx, "Edit Colors", true, |ui| {
                    ui.label("Basic colors:");
                    egui::Grid::new("basic").spacing(vec2(3.0, 3.0)).show(ui, |ui| {
                        for (i, c) in palette.iter().enumerate() {
                            let (r, resp) = ui.allocate_exact_size(vec2(18.0, 14.0), Sense::click());
                            ui.painter().rect_filled(r, 0.0, *c);
                            if i == *slot {
                                ui.painter().rect_stroke(r.expand(1.0), 0.0, Stroke::new(1.0, DARK), egui::StrokeKind::Outside);
                            }
                            if resp.clicked() {
                                *slot = i;
                                *color = *c;
                            }
                            if i % 14 == 13 {
                                ui.end_row();
                            }
                        }
                    });
                    ui.separator();
                    egui::color_picker::color_picker_color32(ui, color, egui::color_picker::Alpha::Opaque);
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("   OK   ").clicked() {
                            let (s, c) = (*slot, *color);
                            after = Some(Box::new(move |app: &mut PaintApp, _| {
                                app.palette[s] = c;
                                app.fg = c;
                                app.need_upload = true;
                            }));
                            close = true;
                        }
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                    });
                });
            }
            Dialog::FlipRotate { choice, angle } => {
                show_win(ctx, "Flip and Rotate", true, |ui| {
                    ui.label("Flip or rotate");
                    ui.radio_value(choice, 0, "Flip horizontal");
                    ui.radio_value(choice, 1, "Flip vertical");
                    ui.radio_value(choice, 2, "Rotate by angle");
                    let rot = *choice == 2;
                    ui.add_enabled_ui(rot, |ui| {
                        ui.indent("angles", |ui| {
                            ui.radio_value(angle, 0, "90°");
                            ui.radio_value(angle, 1, "180°");
                            ui.radio_value(angle, 2, "270°");
                        });
                    });
                    ui.horizontal(|ui| {
                        if ui.button("   OK   ").clicked() {
                            let (c, a) = (*choice, *angle);
                            after = Some(Box::new(move |app: &mut PaintApp, _| {
                                app.transform(move |img, _| {
                                    *img = match (c, a) {
                                        (0, _) => img.flip_h(),
                                        (1, _) => img.flip_v(),
                                        (_, 0) => img.rotate_cw(),
                                        (_, 1) => img.rotate_cw().rotate_cw(),
                                        _ => img.rotate_cw().rotate_cw().rotate_cw(),
                                    }
                                });
                            }));
                            close = true;
                        }
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                    });
                });
            }
            Dialog::StretchSkew { sh, sv, kh, kv } => {
                show_win(ctx, "Stretch and Skew", true, |ui| {
                    ui.strong("Stretch");
                    egui::Grid::new("stretch").show(ui, |ui| {
                        ui.label("Horizontal:");
                        ui.add(egui::TextEdit::singleline(sh).desired_width(50.0));
                        ui.label("%");
                        ui.end_row();
                        ui.label("Vertical:");
                        ui.add(egui::TextEdit::singleline(sv).desired_width(50.0));
                        ui.label("%");
                        ui.end_row();
                    });
                    ui.strong("Skew");
                    egui::Grid::new("skew").show(ui, |ui| {
                        ui.label("Horizontal:");
                        ui.add(egui::TextEdit::singleline(kh).desired_width(50.0));
                        ui.label("Degrees");
                        ui.end_row();
                        ui.label("Vertical:");
                        ui.add(egui::TextEdit::singleline(kv).desired_width(50.0));
                        ui.label("Degrees");
                        ui.end_row();
                    });
                    ui.horizontal(|ui| {
                        if ui.button("   OK   ").clicked() {
                            let parse = |s: &str, d: i32| s.trim().parse::<i32>().unwrap_or(d);
                            let a = parse(sh, 100).clamp(1, 500) as u32;
                            let b = parse(sv, 100).clamp(1, 500) as u32;
                            let c = parse(kh, 0).clamp(-89, 89);
                            let e = parse(kv, 0).clamp(-89, 89);
                            after = Some(Box::new(move |app: &mut PaintApp, _| {
                                app.transform(move |img, bg| {
                                    let mut out = if a != 100 || b != 100 { img.stretch(a, b) } else { img.clone() };
                                    if c != 0 || e != 0 {
                                        out = out.skew(c, e, bg);
                                    }
                                    *img = out;
                                });
                            }));
                            close = true;
                        }
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                    });
                });
            }
            Dialog::Attributes { w, h } => {
                show_win(ctx, "Attributes", true, |ui| {
                    egui::Grid::new("attr").show(ui, |ui| {
                        ui.label("Width:");
                        ui.add(egui::TextEdit::singleline(w).desired_width(60.0));
                        ui.label("pixels");
                        ui.end_row();
                        ui.label("Height:");
                        ui.add(egui::TextEdit::singleline(h).desired_width(60.0));
                        ui.label("pixels");
                        ui.end_row();
                    });
                    ui.horizontal(|ui| {
                        if ui.button("   OK   ").clicked() {
                            let nw = w.trim().parse::<usize>().unwrap_or(DEFAULT_W).clamp(1, 8000);
                            let nh = h.trim().parse::<usize>().unwrap_or(DEFAULT_H).clamp(1, 8000);
                            after = Some(Box::new(move |app: &mut PaintApp, _| {
                                app.finish_pending();
                                if nw != app.base.w || nh != app.base.h {
                                    app.push_undo();
                                    app.base = app.base.resized(nw, nh, app.bg);
                                }
                            }));
                            close = true;
                        }
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                        if ui.button("Default").clicked() {
                            *w = DEFAULT_W.to_string();
                            *h = DEFAULT_H.to_string();
                        }
                    });
                });
            }
            Dialog::ConfirmSave(next) => {
                let next = *next;
                show_win(ctx, "PaintCraft", true, |ui| {
                    ui.label(format!("Save changes to {name}?"));
                    ui.horizontal(|ui| {
                        if ui.button("  Yes  ").clicked() {
                            after = Some(Box::new(move |app: &mut PaintApp, ctx| {
                                if app.save() {
                                    app.proceed(ctx, next);
                                }
                            }));
                            close = true;
                        }
                        if ui.button("  No  ").clicked() {
                            after = Some(Box::new(move |app: &mut PaintApp, ctx| {
                                app.dirty = false;
                                app.proceed(ctx, next);
                            }));
                            close = true;
                        }
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                    });
                });
            }
            Dialog::EnlargePaste(img) => {
                show_win(ctx, "PaintCraft", true, |ui| {
                    ui.label("The image in the clipboard is larger than the bitmap.");
                    ui.label("Would you like the bitmap enlarged?");
                    ui.horizontal(|ui| {
                        if ui.button("  Yes  ").clicked() {
                            let im = img.clone();
                            after = Some(Box::new(move |app: &mut PaintApp, _| {
                                app.finish_pending();
                                let (nw, nh) = (app.base.w.max(im.w), app.base.h.max(im.h));
                                app.push_undo();
                                app.base = app.base.resized(nw, nh, app.bg);
                                // One undo step for enlarge + paste.
                                let before = app.undo.pop();
                                app.place_floating(im);
                                if let (Some(b), Some(last)) = (before, app.undo.last_mut()) {
                                    *last = b;
                                }
                            }));
                            close = true;
                        }
                        if ui.button("  No  ").clicked() {
                            let im = img.clone();
                            after = Some(Box::new(move |app: &mut PaintApp, _| app.place_floating(im)));
                            close = true;
                        }
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                    });
                });
            }
        }
        if !close {
            self.dialog = Some(d);
        }
        if let Some(f) = after {
            f(self, ctx);
        }
    }

    pub(super) fn keyboard(&mut self, ctx: &egui::Context) -> Vec<Action> {
        let mut acts = Vec::new();
        if self.dialog.is_some() || ctx.egui_wants_keyboard_input() {
            return acts;
        }
        let typing = self.textbox.is_some();
        // Copy / cut / paste arrive as their own events.
        let events = ctx.input(|i| i.events.clone());
        for e in &events {
            match e {
                Event::Copy => acts.push(Action::Copy),
                Event::Cut => acts.push(Action::Cut),
                Event::Paste(s) => {
                    if typing {
                        if let Some(tb) = &mut self.textbox {
                            tb.text.push_str(s);
                            self.need_upload = true;
                        }
                    } else {
                        acts.push(Action::Paste);
                    }
                }
                Event::Text(s) if typing => {
                    if let Some(tb) = &mut self.textbox {
                        tb.text.push_str(s);
                        self.need_upload = true;
                    }
                }
                Event::Key { key, pressed: true, modifiers, .. } if typing && !modifiers.command => {
                    if let Some(tb) = &mut self.textbox {
                        match key {
                            Key::Backspace => {
                                tb.text.pop();
                            }
                            Key::Enter => tb.text.push('\n'),
                            _ => {}
                        }
                        self.need_upload = true;
                    }
                }
                _ => {}
            }
        }
        let shortcuts: [(Modifiers, Key, Action); 17] = [
            (Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::N, Action::ClearImage),
            (Modifiers::COMMAND, Key::N, Action::New),
            (Modifiers::COMMAND, Key::O, Action::Open),
            (Modifiers::COMMAND, Key::S, Action::Save),
            (Modifiers::COMMAND, Key::Z, Action::Undo),
            (Modifiers::COMMAND, Key::Y, Action::Redo),
            (Modifiers::COMMAND, Key::A, Action::SelectAll),
            (Modifiers::COMMAND, Key::T, Action::ToggleToolBox),
            (Modifiers::COMMAND, Key::L, Action::ToggleColorBox),
            (Modifiers::COMMAND, Key::PageUp, Action::Zoom(1.0)),
            (Modifiers::COMMAND, Key::PageDown, Action::Zoom(4.0)),
            (Modifiers::COMMAND, Key::G, Action::ToggleGrid),
            (Modifiers::COMMAND, Key::F, Action::ViewBitmap),
            (Modifiers::COMMAND, Key::R, Action::FlipRotate),
            (Modifiers::COMMAND, Key::W, Action::StretchSkew),
            (Modifiers::COMMAND, Key::I, Action::Invert),
            (Modifiers::COMMAND, Key::E, Action::Attributes),
        ];
        for (m, k, a) in shortcuts {
            if ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(m, k))) {
                acts.push(a);
            }
        }
        if !typing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Delete)) {
            acts.push(Action::ClearSel);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if typing {
                self.commit_text();
            } else if !self.op.is_none() {
                self.finish_pending();
            } else {
                self.commit_sel();
            }
        }
        acts
    }
}

/// A small window with a classic navy caption bar.
fn show_win(ctx: &egui::Context, title: &str, centered: bool, add: impl FnOnce(&mut Ui)) {
    let mut w = egui::Window::new(title.to_string())
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .frame(Frame::new().fill(FACE).stroke(Stroke::new(1.0, DARK)).inner_margin(egui::Margin::same(3)));
    w = if centered { w.anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]) } else { w.default_pos(pos2(430.0, 380.0)) };
    w.show(ctx, |ui| {
        let top = ui.cursor().min;
        ui.add_space(22.0);
        egui::Frame::new().inner_margin(egui::Margin::symmetric(6, 2)).show(ui, |ui| add(ui));
        let width = ui.min_rect().width().max(120.0);
        let bar = Rect::from_min_size(top, vec2(width, 19.0));
        ui.painter().rect_filled(bar, 0.0, NAVY);
        ui.painter().text(bar.left_center() + vec2(5.0, 0.0), egui::Align2::LEFT_CENTER, title, egui::FontId::proportional(13.0), Color32::WHITE);
    });
}
