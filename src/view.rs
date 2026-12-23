//! Cover library, game page, icon buttons and notes.
use super::*;
use egui::{epaint::Mesh, pos2, Align2, FontId, Rect, Shape, Stroke};

const BLUE: Color32 = Color32::from_rgb(91, 140, 255);
pub fn panel() -> egui::Frame { egui::Frame::none().fill(Color32::from_rgb(21, 23, 29)).rounding(10.0).inner_margin(14.0) }

/// Square button with a drawn icon, so no icon font is needed.
pub fn icon(ui: &mut egui::Ui, kind: &str, tip: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
    let col = if resp.hovered() { BLUE } else { Color32::from_gray(200) };
    let p = ui.painter();
    p.rect(r, 8.0, Color32::from_rgb(24, 26, 33), Stroke::new(1.0, if resp.hovered() { BLUE } else { Color32::from_gray(45) }));
    let (c, s) = (r.center(), Stroke::new(1.6, col));
    let at = |x: f32, y: f32| c + vec2(x, y);
    let line = |a, b| p.line_segment([a, b], s);
    match kind {
        "globe" => {
            p.circle_stroke(c, 9.0, s);
            line(at(-9.0, 0.0), at(9.0, 0.0));
            p.add(egui::epaint::EllipseShape::stroke(c, vec2(4.0, 9.0), s));
        }
        "book" => {
            for x in [-9.0, 9.0] {
                p.add(Shape::line(vec![at(0.0, -5.0), at(x, -8.0), at(x, 6.0), at(0.0, 9.0)], s));
            }
            line(at(0.0, -5.0), at(0.0, 9.0));
        }
        "note" => {
            p.rect_stroke(Rect::from_center_size(c, vec2(14.0, 18.0)), 2.0, s);
            for y in [-4.0, 0.0, 4.0] { line(at(-4.0, y), at(4.0, y)); }
        }
        "star" => {
            let pts = (0..10).map(|i| {
                let (a, k) = (i as f32 * 0.6283 - 1.5708, if i % 2 == 0 { 10.0 } else { 4.5 });
                at(a.cos() * k, a.sin() * k)
            }).collect();
            p.add(Shape::closed_line(pts, s));
        }
        "home" => {
            p.add(Shape::line(vec![at(-10.0, 0.0), at(0.0, -9.0), at(10.0, 0.0)], s));
            p.add(Shape::line(vec![at(-7.0, -2.0), at(-7.0, 9.0), at(7.0, 9.0), at(7.0, -2.0)], s));
        }
        "person" => {
            p.circle_stroke(at(0.0, -4.0), 4.5, s);
            p.add(Shape::line(vec![at(-8.0, 9.0), at(-6.0, 4.0), at(0.0, 2.5), at(6.0, 4.0), at(8.0, 9.0)], s));
        }
        "plus" => { line(at(-8.0, 0.0), at(8.0, 0.0)); line(at(0.0, -8.0), at(0.0, 8.0)); }
        "gear" => {
            p.circle_stroke(c, 6.0, s);
            p.circle_stroke(c, 2.0, s);
            for i in 0..8 {
                let v = egui::Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
                line(c + v * 6.0, c + v * 10.0);
            }
        }
        _ => for x in [-7.0, 0.0, 7.0] { p.circle_filled(at(x, 0.0), 2.0, col); },
    }
    resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand)
}
/// Trophy tile for achievements that have no picture of their own.
fn placeholder(ui: &mut egui::Ui, has: bool) {
    let (r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
    let (fill, col) = if has { (Color32::from_rgb(40, 56, 120), Color32::WHITE) } else { (Color32::from_gray(34), Color32::from_gray(95)) };
    let (p, c, s) = (ui.painter(), r.center(), Stroke::new(2.0, col));
    let at = |x: f32, y: f32| c + vec2(x, y);
    p.rect_filled(r, 6.0, fill);
    p.add(Shape::line(vec![at(-8.0, -11.0), at(8.0, -11.0), at(6.0, -1.0), at(0.0, 3.0), at(-6.0, -1.0), at(-8.0, -11.0)], s));
    for x in [-1.0f32, 1.0] { p.add(Shape::line(vec![at(8.0 * x, -9.0), at(13.0 * x, -8.0), at(11.0 * x, -3.0), at(6.0 * x, -2.0)], s)); }
    p.line_segment([at(0.0, 3.0), at(0.0, 10.0)], s);
    p.line_segment([at(-7.0, 11.0), at(7.0, 11.0)], s);
}
/// Draws the cover cropped to fill the whole case.
pub fn fill_cover(ui: &egui::Ui, id: &str, r: Rect) -> bool {
    let file = cover_file(id);
    if !file.exists() { return false; }
    let uri = format!("file://{}", file.display());
    let Ok(egui::load::TexturePoll::Ready { texture }) = ui.ctx().try_load_texture(&uri, Default::default(), Default::default()) else { return false };
    let k = (r.width() / r.height()) / (texture.size.x / texture.size.y);
    let size = if k < 1.0 { vec2(k, 1.0) } else { vec2(1.0, 1.0 / k) };
    ui.painter().image(texture.id, r, Rect::from_center_size(pos2(0.5, 0.5), size), Color32::WHITE);
    true
}
impl App {
    /// Settings toggles; everything is on until switched off.
    pub fn opt(&self, key: &str) -> bool { self.d["settings"]["opt"][key].as_bool().unwrap_or(true) }
    fn cover_art(&mut self, ui: &egui::Ui, id: &str, r: Rect, finished: bool) -> bool {
        if !(finished && self.opt("exclude")) { return fill_cover(ui, id, r); }
        if !self.excluded.contains_key(id) {
            let Some(img) = fs::read(cover_file(id)).ok().and_then(|b| image::load_from_memory(&b).ok()) else { return false };
            let mut img = img.thumbnail(300, 450).into_rgba8();
            let (w, h) = img.dimensions();
            for (x, y, px) in img.enumerate_pixels_mut() {
                // difference with a blue to platinum layer, at 70% strength
                let k = (x as f32 / w as f32 + y as f32 / h as f32) / 2.0;
                for (n, (a, b)) in [(30.0, 150.0), (80.0, 170.0), (230.0, 200.0)].into_iter().enumerate() {
                    let (base, top) = (px[n] as f32, a + (b - a) * k);
                    px[n] = (base + 0.7 * ((base - top).abs() - base)).clamp(0.0, 255.0) as u8;
                }
            }
            let color = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
            self.excluded.insert(id.to_string(), ui.ctx().load_texture(id, color, Default::default()));
        }
        let tex = &self.excluded[id];
        let k = (r.width() / r.height()) / (tex.size()[0] as f32 / tex.size()[1] as f32);
        let size = if k < 1.0 { vec2(k, 1.0) } else { vec2(1.0, 1.0 / k) };
        ui.painter().image(tex.id(), r, Rect::from_center_size(pos2(0.5, 0.5), size), Color32::WHITE);
        true
    }
    pub fn settings_window(&mut self, ctx: &egui::Context) {
        let mut open = self.settings_open;
        egui::Window::new("Settings").open(&mut open).resizable(false).show(ctx, |ui| {
            for (key, label) in [("glow", "Glow on completed games"), ("shine", "Iridescent shine on completed games"),
                ("exclude", "Difference effect on completed covers"), ("rarity", "Show rarity percentages"),
                ("start_current", "Open currentGame when the app starts")] {
                let mut on = self.opt(key);
                if ui.checkbox(&mut on, label).changed() {
                    self.d["settings"]["opt"][key] = json!(on);
                    self.save();
                }
            }
        });
        self.settings_open = open;
    }
    pub fn tile(&mut self, ui: &mut egui::Ui, key: &str, folder: bool) {
        let ids = if folder { self.members(key) } else { vec![key.to_string()] };
        let (d, t) = self.count(&ids);
        let (r, resp) = ui.allocate_exact_size(vec2(150.0, 225.0), Sense::click());
        if !ui.is_rect_visible(r) { return; }
        ui.painter().rect_filled(r, 4.0, Color32::from_rgb(28, 31, 40));
        let custom = folder.then(|| s(&self.prof()["folder_art"][key])).filter(|a| !a.is_empty());
        let has_art = custom.or_else(|| ids.first().cloned()).is_some_and(|a| self.cover_art(ui, &a, r, t > 0 && d == t));
        let hover = ui.ctx().animate_bool(resp.id, resp.hovered());
        // folders and games without art always show their name
        let show = if folder || !has_art { 1.0 } else { hover };
        if show > 0.0 {
            let mut m = Mesh::default();
            let dark = Color32::from_black_alpha((240.0 * show) as u8);
            for (p, c) in [(pos2(r.left(), r.top() + 60.0), Color32::TRANSPARENT), (pos2(r.right(), r.top() + 60.0), Color32::TRANSPARENT), (r.left_bottom(), dark), (r.right_bottom(), dark)] {
                m.colored_vertex(p, c);
            }
            m.add_triangle(0, 1, 2);
            m.add_triangle(1, 2, 3);
            ui.painter().add(Shape::mesh(m));
            let fran = if folder { Some(key.to_string()) } else { self.franchise(key) };
            let title = if folder { key.to_string() } else { self.name(key) };
            let mut job = fx::title_job("", &title, "", fran.as_deref(), self.hue(fran.as_deref()), 14.0);
            job.wrap.max_width = r.width() - 16.0;
            for x in &mut job.sections { x.format.color = x.format.color.gamma_multiply(show); }
            let galley = ui.painter().layout_job(job);
            ui.painter().galley(pos2(r.left() + 8.0, r.bottom() - 30.0 - galley.size().y), galley, Color32::WHITE);
            let info = if folder { format!("{} complete", percent(d, t)) } else { format!("{d}/{t} · {}%", 100 * d / t.max(1)) };
            ui.painter().text(pos2(r.left() + 8.0, r.bottom() - 14.0), Align2::LEFT_BOTTOM, info, FontId::proportional(12.0), Color32::from_white_alpha((200.0 * show) as u8));
            ui.painter().rect_filled(Rect::from_min_size(pos2(r.left() + 8.0, r.bottom() - 9.0), vec2((r.width() - 16.0) * d as f32 / t.max(1) as f32, 3.0)), 2.0, fx::tone(d, t).gamma_multiply(show));
        }
        if t > 0 && d == t {
            let time = ui.input(|i| i.time) as f32;
            if self.opt("shine") {
                ui.painter().add(fx::iridescent(r, time, false));
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
            }
            if self.opt("glow") {
                fx::glow(ui.painter(), r, ui.input(|i| i.time) as f32);
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
            }
        } else {
            // games under way shimmer orange
            if d > 0 && self.opt("shine") {
                ui.painter().add(fx::iridescent(r, ui.input(|i| i.time) as f32, true));
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
            }
            let edge = if d > 0 { 0.6 + 0.4 * hover } else { hover };
            ui.painter().rect_stroke(r, 4.0, Stroke::new(2.0, fx::ORANGE.gamma_multiply(edge)));
        }
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        if resp.clicked() {
            if folder { self.folder = Some(key.into()); } else { self.game = Some(key.into()); }
        }
        if folder { resp.context_menu(|ui| self.folder_menu(ui, key)); }
    }
    pub fn folder_menu(&mut self, ui: &mut egui::Ui, key: &str) {
        if ui.button("Edit folder").clicked() {
            self.editing = Some((key.into(), key.into(), self.members(key)));
            ui.close_menu();
        }
        if ui.button("Change picture").clicked() {
            ui.close_menu();
            self.change_folder_art(ui.ctx(), key);
        }
        if ui.button("Reset picture").clicked() {
            ui.close_menu();
            self.forget_folder_art(ui.ctx(), key);
        }
        if ui.button("Delete folder").clicked() {
            self.forget_folder_art(ui.ctx(), key);
            if let Some(m) = self.prof_mut()["folders"].as_object_mut() { m.retain(|k, _| k != key); }
            self.folder = None;
            self.save();
            ui.close_menu();
        }
    }
    fn add_custom_file(&mut self, ctx: &egui::Context, id: &str) {
        let Some(p) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() else { return };
        let Some((_, mut new)) = fs::read_to_string(&p).ok().and_then(|t| extra::parse(&t, "custom")) else {
            self.status = "That file has no achievements I can read (see example.json).".into();
            return;
        };
        extra::load_icons(&mut new, &p, ctx);
        for a in &mut new { a["id"] = json!(format!("custom-{}", s(&a["name"]))); }
        if let Some(all) = self.d["games"][id]["achievements"].as_array_mut() { extra::merge(all, new); }
        self.save();
    }
    pub fn game_view(&mut self, ui: &mut egui::Ui, id: String) {
        let (d, t) = self.count(std::slice::from_ref(&id));
        let all = self.d["games"][&id]["achievements"].as_array().cloned().unwrap_or_default();
        let who = self.who();
        let undo = self.undo.as_ref().filter(|u| u.0 == who && u.1 == id).map(|u| u.2.clone());
        if !self.being && ui.add(egui::Button::new("← Library").frame(false)).clicked() { self.game = None; }
        panel().show(ui, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(60.0, 90.0), Sense::hover());
                self.cover_art(ui, &id, r, t > 0 && d == t);
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(self.title(&id, "", 22.0)).wrap(true));
                    ui.add(egui::ProgressBar::new(d as f32 / t.max(1) as f32).desired_height(6.0).fill(fx::tone(d, t)));
                    ui.label(RichText::new(format!("{d} of {t} · {}%", 100 * d / t.max(1))).weak());
                    ui.horizontal(|ui| {
                        let name = self.name(&id);
                        if icon(ui, "globe", "MapGenie map").clicked() { stats::open_map(ui, &name); }
                        if icon(ui, "book", "Achievement guide").clicked() { stats::open_guide(ui, &id, &name); }
                        if icon(ui, "note", "Notes and counters").clicked() { self.notes = Some(id.clone()); }
                        let on = self.grinding().as_deref() == Some(id.as_str());
                        if icon(ui, "star", if on { "Remove from currentGame" } else { "Set as currentGame" }).clicked() {
                            self.set_grinding((!on).then(|| id.clone()));
                            self.being = !on;
                        }
                        let more = icon(ui, "more", "More");
                        let pop = ui.make_persistent_id("game-more");
                        if more.clicked() { ui.memory_mut(|m| m.toggle_popup(pop)); }
                        egui::popup_below_widget(ui, pop, &more, |ui| {
                            ui.set_min_width(220.0);
                            if ui.button("Add custom achievements (JSON)").clicked() { self.add_custom_file(ui.ctx(), &id); }
                            if ui.button(if undo.is_some() { "Undo unlock all" } else { "Unlock all" }).clicked() {
                                if let Some(done) = self.prof_mut()["games"][&id]["done"].as_object_mut() {
                                    if let Some(added) = &undo {
                                        done.retain(|k, _| !added.contains(k));
                                        self.undo = None;
                                    } else {
                                        let added: Vec<String> = all.iter().map(|a| s(&a["id"])).filter(|a| !done.contains_key(a)).collect();
                                        for a in &added { done.insert(a.clone(), json!(now())); }
                                        self.undo = Some((who.clone(), id.clone(), added));
                                    }
                                }
                                self.save();
                            }
                            if id.parse::<u64>().is_ok() && ui.button("Refresh from Steam").clicked() {
                                self.start_download(vec![(id.clone(), name.clone())], ui.ctx().clone());
                            }
                            if ui.button("Change picture").clicked() { self.change_cover(ui.ctx(), &id); }
                            if ui.button("Reset picture").clicked() { self.reset_cover(ui.ctx(), &id); }
                            if ui.button("Remove game").clicked() {
                                if let Some(m) = self.prof_mut()["games"].as_object_mut() { m.retain(|k, _| k != &id); }
                                self.game = None;
                                self.save();
                                self.forget_cover(ui.ctx(), &id);
                            }
                        });
                    });
                });
            });
        });
        ui.add_space(8.0);
        if all.is_empty() {
            ui.label("This game has no Steam achievements.");
            if ui.add(egui::Button::new(RichText::new("Find them on TrueAchievements").color(Color32::BLACK)).fill(fx::ORANGE)).clicked() {
                stats::open_true(ui, &self.name(&id));
            }
            return;
        }
        ui.horizontal(|ui| {
            for (i, n) in ["All", "Locked", "Unlocked"].iter().enumerate() {
                if ui.selectable_label(self.filter == i, *n).clicked() { self.filter = i; }
            }
            self.search_box(ui);
        });
        let q = self.find.to_lowercase();
        let done = self.prof()["games"][&id]["done"].clone();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| for a in &all {
            let aid = s(&a["id"]);
            let mut has = done.get(&aid).is_some();
            if (self.filter != 0 && (self.filter == 2) != has) || !s(&a["name"]).to_lowercase().contains(&q) { continue; }
            panel().inner_margin(10.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut has, "").changed() {
                        if let Some(m) = self.prof_mut()["games"][&id]["done"].as_object_mut() {
                            if has { m.insert(aid.clone(), json!(now())); } else { m.retain(|k, _| k != &aid); }
                        }
                        self.save();
                    }
                    let p = icon_file(&s(&a["icon"]));
                    if p.exists() {
                        let tint = if has { Color32::WHITE } else { Color32::from_gray(90) };
                        ui.add(egui::Image::new(format!("file://{}", p.display())).fit_to_exact_size(vec2(44.0, 44.0)).rounding(6.0).tint(tint));
                    } else {
                        placeholder(ui, has);
                    }
                    ui.vertical(|ui| {
                        ui.set_max_width((ui.available_width() - 80.0).max(100.0));
                        ui.label(RichText::new(s(&a["name"])).strong());
                        ui.label(RichText::new(s(&a["desc"])).weak());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if aid.starts_with("custom-") || aid.starts_with("j-") {
                            ui.menu_button("⋯", |ui| if ui.button("Remove achievement").clicked() {
                                if let Some(list) = self.d["games"][&id]["achievements"].as_array_mut() { list.retain(|x| s(&x["id"]) != aid); }
                                self.save();
                                ui.close_menu();
                            });
                        }
                        if let Some(pc) = a["percent"].as_f64().filter(|_| self.opt("rarity")) { ui.label(RichText::new(format!("{pc:.1}%")).weak()); }
                    });
                });
            });
        });
    }
    pub fn notes_window(&mut self, ctx: &egui::Context) {
        let Some(id) = self.notes.clone() else { return };
        let mut note = s(&self.prof()["games"][&id]["note"]);
        let mut counters = self.prof()["games"][&id]["counters"].as_array().cloned().unwrap_or_default();
        let (mut open, mut changed) = (true, false);
        egui::Window::new(format!("Notes · {}", self.name(&id))).id(egui::Id::new("notes")).open(&mut open).default_width(380.0).show(ctx, |ui| {
            changed |= ui.add(egui::TextEdit::multiline(&mut note).desired_rows(8).desired_width(f32::INFINITY).hint_text("Write anything...")).changed();
            let mut gone = None;
            for (i, c) in counters.iter_mut().enumerate() {
                let mut label = s(&c["name"]);
                let (mut n, mut goal) = (c["n"].as_u64().unwrap_or(0), c["goal"].as_u64().unwrap_or(10));
                panel().inner_margin(8.0).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        changed |= ui.add(egui::TextEdit::singleline(&mut label).hint_text("Counter name").desired_width(150.0)).changed();
                        if ui.button("−").clicked() { n = n.saturating_sub(1); changed = true; }
                        changed |= ui.add(egui::DragValue::new(&mut n)).changed();
                        if ui.button("+").clicked() { n += 1; changed = true; }
                        ui.label("/");
                        changed |= ui.add(egui::DragValue::new(&mut goal).clamp_range(1..=10_000_000u64)).changed();
                        if ui.button("✕").clicked() { gone = Some(i); }
                    });
                    ui.add(egui::ProgressBar::new(n as f32 / goal.max(1) as f32).desired_height(5.0).fill(BLUE));
                });
                *c = json!({"name": label, "n": n, "goal": goal});
            }
            if let Some(i) = gone { counters.remove(i); changed = true; }
            if ui.button("+ Insert counter").clicked() { counters.push(json!({"name": "", "n": 0, "goal": 10})); changed = true; }
        });
        if changed {
            let g = &mut self.prof_mut()["games"][&id];
            g["note"] = json!(note);
            g["counters"] = json!(counters);
            self.save();
        }
        if !open { self.notes = None; }
    }
}

fn art_name(name: &str) -> bool {
    let Some((stem, ext)) = name.rsplit_once('.') else { return false };
    (ext == "jpg" || ext == "png") && (stem.starts_with("cover_") || (stem.len() == 32 && stem.chars().all(|c| c.is_ascii_hexdigit())))
}
impl App {
    fn owned(&self, id: &str) -> bool { keys(&self.d["profiles"]).iter().any(|p| self.d["profiles"][p]["games"].get(id).is_some()) }
    /// Run at startup only, so a download in progress is never touched.
    pub fn clean_pictures(&self) {
        let mut used = std::collections::HashSet::new();
        for id in keys(&self.d["games"]) {
            if self.owned(&id) { used.insert(cover_file(&id)); }
            for a in self.d["games"][&id]["achievements"].as_array().into_iter().flatten() { used.insert(icon_file(&s(&a["icon"]))); }
        }
        for p in keys(&self.d["profiles"]) {
            if let Some(m) = self.d["profiles"][&p]["folder_art"].as_object() { used.extend(m.values().map(|v| cover_file(&s(v)))); }
        }
        for f in fs::read_dir(dir().join("icons")).into_iter().flatten().flatten() {
            if art_name(&f.file_name().to_string_lossy()) && !used.contains(&f.path()) { let _ = fs::remove_file(f.path()); }
        }
    }
    fn drop_art(&mut self, ctx: &egui::Context, art: &str) {
        let file = cover_file(art);
        ctx.forget_image(&format!("file://{}", file.display()));
        self.excluded.remove(art);
        self.banner = None;
        let _ = fs::remove_file(file);
    }
    pub fn forget_cover(&mut self, ctx: &egui::Context, id: &str) {
        if !self.owned(id) { self.drop_art(ctx, id); }
    }
    pub fn forget_folder_art(&mut self, ctx: &egui::Context, folder: &str) {
        let old = s(&self.prof()["folder_art"][folder]);
        if let Some(m) = self.prof_mut().get_mut("folder_art").and_then(|m| m.as_object_mut()) { m.retain(|k, _| k != folder); }
        if !old.is_empty() { self.drop_art(ctx, &old); }
        self.save();
    }
    fn pick_picture(&mut self) -> Option<Vec<u8>> {
        let p = rfd::FileDialog::new().add_filter("Image", &["png", "jpg", "jpeg"]).pick_file()?;
        let bytes = fs::read(p).ok().filter(|b| image::load_from_memory(b).is_ok());
        if bytes.is_none() { self.status = "That picture could not be read.".into(); }
        bytes
    }
    /// The new picture overwrites the old file, so nothing is left behind.
    pub fn change_cover(&mut self, ctx: &egui::Context, id: &str) {
        let Some(bytes) = self.pick_picture() else { return };
        self.drop_art(ctx, id);
        if let Err(e) = fs::write(cover_file(id), bytes) { self.status = format!("Picture not saved: {e}"); }
    }
    pub fn reset_cover(&mut self, ctx: &egui::Context, id: &str) {
        self.drop_art(ctx, id);
        if id.parse::<u64>().is_ok() {
            let (id, tx, ctx) = (id.to_string(), self.tx.clone(), ctx.clone());
            thread::spawn(move || { cover(&id); let _ = tx.send(Msg::Redraw); ctx.request_repaint(); });
        }
    }
    pub fn change_folder_art(&mut self, ctx: &egui::Context, folder: &str) {
        let Some(bytes) = self.pick_picture() else { return };
        let art = format!("folder-{}", (now() * 1000.0) as u64);
        if let Err(e) = fs::write(cover_file(&art), bytes) { self.status = format!("Picture not saved: {e}"); return; }
        self.forget_folder_art(ctx, folder);
        self.prof_mut()["folder_art"][folder] = json!(art);
        self.save();
    }
}

/// Banner: art on the right half, black fade, and the warm shader applied with a real
/// Difference blend. It is computed per pixel at low resolution because egui has no blend modes.
pub fn banner(art: Option<&image::RgbaImage>, size: egui::Vec2, t: f32, shine: bool) -> egui::ColorImage {
    let r = Rect::from_min_size(pos2(0.0, 0.0), size);
    let w = (r.width() as usize).clamp(200, 1280);
    let h = ((w as f32 * r.height() / r.width()) as usize).max(20);
    let mut px = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            // 0 on the black side, 1 on the far right
            let k = ((u - 0.42) / 0.45).clamp(0.0, 1.0);
            let fade = k * k * (3.0 - 2.0 * k);
            let mut base = [13.0, 14.0, 20.0];
            if let Some(img) = art.filter(|_| u >= 0.5) {
                let (iw, ih) = (img.width() as f32, img.height() as f32);
                let scale = (r.width() * 0.5 / iw).max(r.height() / ih);
                let sx = (iw / 2.0 + (u - 0.75) * r.width() / scale).clamp(0.0, iw - 1.0);
                let sy = (ih * 0.35 + (v - 0.5) * r.height() / scale).clamp(0.0, ih - 1.0);
                // blend the four nearest pixels so enlarged art stays smooth
                let (x0, y0) = (sx as u32, sy as u32);
                let (x1, y1) = ((x0 + 1).min(img.width() - 1), (y0 + 1).min(img.height() - 1));
                let (fx_, fy) = (sx.fract(), sy.fract());
                for n in 0..3 {
                    let at = |x, y| img.get_pixel(x, y)[n] as f32;
                    let top = at(x0, y0) + (at(x1, y0) - at(x0, y0)) * fx_;
                    let low = at(x0, y1) + (at(x1, y1) - at(x0, y1)) * fx_;
                    base[n] += (top + (low - top) * fy - base[n]) * fade;
                }
            }
            let mut out = base;
            if shine && fade > 0.0 {
                // the end of the loop fades into its own start, so there is no jump
                let snap = |a: f32| (a / BANNER_PIXEL).floor() * BANNER_PIXEL + BANNER_PIXEL / 2.0;
                let at = vec2(snap(u * r.width()), snap(v * r.height())) / 70.0;
                let (now_, before) = (fx::shade(at, t, true).0, fx::shade(at, t - LOOP, true).0);
                let top: [f32; 3] = std::array::from_fn(|n| now_[n] + (before[n] - now_[n]) * t / LOOP);
                // Difference at the same strength as before
                for n in 0..3 { out[n] = base[n] + 0.85 * fade * ((base[n] - top[n]).abs() - base[n]); }
            }
            px.push(Color32::from_rgb(out[0] as u8, out[1] as u8, out[2] as u8));
        }
    }
    egui::ColorImage { size: [w, h], pixels: px }
}

/// Share of achievements; small values keep a decimal so progress never reads as zero.
pub fn percent(done: usize, total: usize) -> String {
    let p = 100.0 * done as f32 / total.max(1) as f32;
    if done > 0 && p < 10.0 { format!("{p:.1}%") } else { format!("{}%", p as u32) }
}

/// The banner is large, so its shader blocks are three times the size of the covers' ones.
const BANNER_PIXEL: f32 = 3.0 * fx::PIXEL;
const LOOP: f32 = 6.0;
const FPS: f32 = 15.0;

/// The banner animation, rendered once in the background and then only played back.
pub struct Banner { key: (String, u32, bool), rx: mpsc::Receiver<egui::ColorImage>, frames: Vec<egui::TextureHandle> }

impl App {
    pub fn play_banner(&mut self, ui: &mut egui::Ui, area: Rect) {
        let shine = self.opt("shine");
        let id = self.grinding().unwrap_or_default();
        let key = (id, (area.width() / 100.0).round() as u32, shine);
        // wait for a window resize to finish before rendering again
        let stale = self.banner.as_ref().map_or(true, |b| b.key != key && !ui.input(|i| i.pointer.any_down()));
        if stale {
            let (tx, rx) = mpsc::channel();
            let (file, size, ctx) = (cover_file(&key.0), area.size(), ui.ctx().clone());
            thread::spawn(move || {
                let art = fs::read(file).ok().and_then(|b| image::load_from_memory(&b).ok()).map(|i| i.into_rgba8());
                let count = if shine { (LOOP * FPS) as usize } else { 1 };
                for n in 0..count {
                    if tx.send(banner(art.as_ref(), size, n as f32 / FPS, shine)).is_err() { break; }
                    ctx.request_repaint();
                }
            });
            self.banner = Some(Banner { key, rx, frames: vec![] });
        }
        let Some(b) = &mut self.banner else { return };
        // a few uploads per frame keeps scrolling smooth while the loop is being made
        for img in b.rx.try_iter().take(3) {
            b.frames.push(ui.ctx().load_texture("banner", img, egui::TextureOptions::NEAREST));
        }
        if b.frames.is_empty() {
            ui.painter().rect_filled(area, 0.0, Color32::from_rgb(13, 14, 20));
            return;
        }
        let ready = b.frames.len() == (LOOP * FPS) as usize;
        let n = if ready { (ui.input(|i| i.time) * FPS as f64) as usize % b.frames.len() } else { 0 };
        ui.painter().image(b.frames[n].id(), area, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        if shine { ui.ctx().request_repaint_after(std::time::Duration::from_secs_f32(1.0 / FPS)); }
    }
}
