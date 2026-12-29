//! Cover library, game page, icon buttons and notes.
use super::*;
use egui::{pos2, Align2, Rect, Shape, Stroke};


/// Drawn icon, so no icon font is needed.
pub fn glyph(p: &egui::Painter, kind: &str, c: egui::Pos2, col: Color32) {
    let s = Stroke::new(1.8, col);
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
            p.rect_stroke(Rect::from_center_size(c, vec2(14.0, 18.0)), 0.0, s);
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
        "chart" => for (x, h) in [(-7.0, 8.0), (0.0, 17.0), (7.0, 12.0)] { p.rect_filled(Rect::from_min_max(at(x - 2.5, 9.0 - h), at(x + 2.5, 9.0)), 0.0, col); },
        "open" => {
            line(at(-8.0, 0.0), at(7.0, 0.0));
            p.add(Shape::line(vec![at(1.0, -6.0), at(7.0, 0.0), at(1.0, 6.0)], s));
        }
        "gear" => {
            for (y, x) in [(-6.0, 4.0), (0.0, -4.0), (6.0, 2.0)] {
                line(at(-9.0, y), at(9.0, y));
                p.rect_filled(Rect::from_center_size(at(x, y), vec2(4.0, 6.0)), 0.0, col);
            }
        }
        _ => for x in [-7.0, 0.0, 7.0] { p.rect_filled(Rect::from_center_size(at(x, 0.0), vec2(4.0, 4.0)), 0.0, col); },
    }
}
/// Trophy tile for achievements that have no picture of their own.
pub fn placeholder(ui: &mut egui::Ui, has: bool) {
    let (r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
    trophy(ui, r, has);
}
pub fn trophy(ui: &egui::Ui, r: Rect, has: bool) {
    let (fill, col) = if has { (Color32::from_rgb(40, 56, 120), Color32::WHITE) } else { (Color32::from_gray(34), Color32::from_gray(95)) };
    let (p, c, s) = (ui.painter(), r.center(), Stroke::new(2.0, col));
    let at = |x: f32, y: f32| c + vec2(x, y);
    p.rect_filled(r, theme::icon_corner(ui), fill);
    p.add(Shape::line(vec![at(-8.0, -11.0), at(8.0, -11.0), at(6.0, -1.0), at(0.0, 3.0), at(-6.0, -1.0), at(-8.0, -11.0)], s));
    for x in [-1.0f32, 1.0] { p.add(Shape::line(vec![at(8.0 * x, -9.0), at(13.0 * x, -8.0), at(11.0 * x, -3.0), at(6.0 * x, -2.0)], s)); }
    p.line_segment([at(0.0, 3.0), at(0.0, 10.0)], s);
    p.line_segment([at(-7.0, 11.0), at(7.0, 11.0)], s);
}
const WHOLE: Rect = Rect { min: pos2(0.0, 0.0), max: pos2(1.0, 1.0) };
fn pixel_cover(ui: &egui::Ui, file: &std::path::Path, r: Rect, finished: bool) -> bool {
    let Some(t) = pixel::art(ui.ctx(), file, r.size(), pixel::COVER, finished) else { return false };
    ui.painter().image(t.id(), r, WHOLE, Color32::WHITE);
    true
}
/// Picture of an achievement.
pub fn paint_icon(ui: &egui::Ui, file: &std::path::Path, r: Rect, most: f32, tint: Color32) {
    if !pixel::on() { return egui::Image::new(format!("file://{}", file.display())).rounding(theme::icon_corner(ui).min(most)).tint(tint).paint_at(ui, r); }
    if !ui.is_rect_visible(r) { return; }
    if let Some(t) = pixel::art(ui.ctx(), file, r.size(), pixel::ICON, false) { ui.painter().image(t.id(), r, WHOLE, tint); }
}
pub fn icon(ui: &mut egui::Ui, file: &std::path::Path, tint: Color32) {
    if pixel::on() {
        let (r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
        return paint_icon(ui, file, r, 0.0, tint);
    }
    ui.add(egui::Image::new(format!("file://{}", file.display())).fit_to_exact_size(vec2(44.0, 44.0)).rounding(theme::icon_corner(ui)).tint(tint));
}
/// Draws the cover cropped to fill the whole case.
pub fn fill_cover(ui: &egui::Ui, id: &str, r: Rect, round: egui::Rounding) -> bool {
    let file = cover_file(id);
    if !file.exists() { return false; }
    if pixel::on() { return pixel_cover(ui, &file, r, false); }
    let uri = format!("file://{}", file.display());
    let Ok(egui::load::TexturePoll::Ready { texture }) = ui.ctx().try_load_texture(&uri, Default::default(), Default::default()) else { return false };
    let k = (r.width() / r.height()) / (texture.size.x / texture.size.y);
    let size = if k < 1.0 { vec2(k, 1.0) } else { vec2(1.0, 1.0 / k) };
    ui.painter().add(look::picture(texture.id, r, Rect::from_center_size(pos2(0.5, 0.5), size), round));
    true
}
impl App {
    /// Settings toggles; everything is on until switched off.
    pub fn opt(&self, key: &str) -> bool { self.d["settings"]["opt"][key].as_bool().unwrap_or(true) }
    fn cover_art(&mut self, ui: &egui::Ui, id: &str, r: Rect, finished: bool, round: egui::Rounding) -> bool {
        if !(finished && self.opt("exclude")) { return fill_cover(ui, id, r, round); }
        if pixel::on() { return pixel_cover(ui, &cover_file(id), r, true); }
        if !self.excluded.contains_key(id) {
            let Some(img) = fs::read(cover_file(id)).ok().and_then(|b| image::load_from_memory(&b).ok()) else { return false };
            let mut img = img.thumbnail(300, 450).into_rgba8();
            let (w, h) = img.dimensions();
            for (x, y, px) in img.enumerate_pixels_mut() {
                let c = fx::negative([px[0], px[1], px[2]], (x as f32 / w as f32 + y as f32 / h as f32) / 2.0);
                *px = image::Rgba([c.r(), c.g(), c.b(), px[3]]);
            }
            let color = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
            self.excluded.insert(id.to_string(), ui.ctx().load_texture(id, color, Default::default()));
        }
        let tex = &self.excluded[id];
        let k = (r.width() / r.height()) / (tex.size()[0] as f32 / tex.size()[1] as f32);
        let size = if k < 1.0 { vec2(k, 1.0) } else { vec2(1.0, 1.0 / k) };
        ui.painter().add(look::picture(tex.id(), r, Rect::from_center_size(pos2(0.5, 0.5), size), round));
        true
    }
    pub fn settings_window(&mut self, ctx: &egui::Context) {
        let mut open = self.settings_open;
        theme::window(ctx, "Settings").open(&mut open).show(ctx, |ui| {
            ui.set_width(if pixel::on() { 410.0 } else { 340.0 });
            ui.label("Theme");
            // the list opens on the theme in use
            let (seen, frame) = (egui::Id::new("themes-seen"), ui.ctx().frame_nr());
            let fresh = ui.data_mut(|m| m.get_temp::<u64>(seen).map_or(true, |f| f + 1 < frame));
            ui.data_mut(|m| m.insert_temp(seen, frame));
            theme::window_card(ui, theme::MENU_GAP, |ui| {
                ui.set_width(ui.available_width());
                egui::ScrollArea::vertical().id_source("themes").max_height(3.5 * (theme::TARGET + 4.0)).auto_shrink([false, true]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    for l in &look::LOOKS {
                        if !self.offered(l.key) { continue; }
                        let on = look::look().key == l.key;
                        let line = ui.allocate_ui_with_layout(vec2(ui.available_width() - 8.0, theme::TARGET), egui::Layout::top_down_justified(egui::Align::Min), |ui| ui.add(egui::SelectableLabel::new(on, l.label))).inner;
                        if on && fresh { line.scroll_to_me(Some(egui::Align::Center)); }
                        if line.clicked() {
                            self.prof_mut()["look"] = json!(l.key);
                            self.save();
                        }
                    }
                });
            });
            // a small window still reaches the last option
            let room = (ctx.screen_rect().height() - 330.0).max(80.0);
            egui::ScrollArea::vertical().id_source("options").max_height(room).auto_shrink([false, true]).show(ui, |ui| {
              for (key, label) in [("glow", "Glow on completed games"), ("shine", "Iridescent shine on completed games"),
                ("exclude", "Negative effect on completed covers"), ("card", "Show a card when a game is completed"),
                ("impossible", "Leave out impossible achievements"), ("rarity", "Show rarity"),
                ("drift", "Moving cover on the Stats page"), ("motion", "Animated transitions"), ("start_current", "Open Now playing when the app starts")] {
                let mut on = self.opt(key);
                if ui.checkbox(&mut on, label).changed() {
                    self.d["settings"]["opt"][key] = json!(on);
                    self.save();
                }
              }
              if look::look().key == "xp" {
                let mut on = self.address_shown();
                if ui.checkbox(&mut on, "Address bar").changed() {
                    self.d["settings"]["address_bar"] = json!(on);
                    self.save();
                }
              }
            });
        });
        self.settings_open = open;
    }
    pub fn tile(&mut self, ui: &mut egui::Ui, key: &str, folder: bool) {
        let ids = if folder { self.members(key) } else { vec![key.to_string()] };
        let (d, t) = self.count(&ids);
        // cover on top, name and progress always readable underneath
        let (whole, resp) = ui.allocate_exact_size(vec2(160.0, 312.0), Sense::click());
        if !ui.is_rect_visible(whole) { return; }
        let title = if folder { key.to_string() } else { self.name(key) };
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, &title));
        // lifts off its shadow under the pointer
        let lift = theme::glide(ui.ctx(), egui::Id::new(("tile", folder, key)), resp.hovered() || resp.has_focus());
        let whole = whole.translate(vec2(0.0, -5.0 * lift));
        let look = look::look();
        look::cover_shadow(ui.painter(), whole, lift);
        let top = egui::Rounding { nw: look.tile, ne: look.tile, sw: 0.0, se: 0.0 };
        let r = Rect::from_min_size(whole.min, vec2(whole.width(), 236.0));
        let finished = t > 0 && d == t;
        look::cover_body(ui.painter(), whole);
        let custom = folder.then(|| s(&self.prof()["folder_art"][key])).filter(|a| !a.is_empty());
        let has_art = custom.or_else(|| ids.first().cloned()).is_some_and(|a| self.cover_art(ui, &a, r, finished, top));
        if !has_art {
            ui.painter().rect_filled(r, top, look.blank);
            let initial = title.chars().next().unwrap_or('?').to_uppercase().to_string();
            ui.painter().text(r.center(), Align2::CENTER_CENTER, initial, theme::brand(84.0), theme::line());
        }
        let time = ui.input(|i| i.time) as f32;
        if self.opt("shine") && d > 0 {
            ui.painter().add(fx::iridescent(r, time, !finished));
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(if finished { 33 } else { 50 }));
        }
        let fran = if folder { Some(key.to_string()) } else { self.franchise(key) };
        let mut job = fx::title_job("", &title, "", fran.as_deref(), self.hue(fran.as_deref()), 13.0);
        job.wrap = egui::text::TextWrapping { max_width: whole.width() - 20.0, max_rows: 2, ..Default::default() };
        let galley = ui.painter().layout_job(job);
        let p = ui.painter();
        p.galley(pos2(whole.left() + 10.0, r.bottom() + 5.0), galley, Color32::WHITE);
        let base = whole.bottom() - 12.0;
        let info = if t > 0 { format!("{d}/{t}") } else { "No achievements".into() };
        p.text(pos2(whole.left() + 10.0, base), Align2::LEFT_BOTTOM, info, theme::text(13.0), theme::muted_ink());
        if t > 0 { p.text(pos2(whole.right() - 10.0, base), Align2::RIGHT_BOTTOM, percent(d, t), theme::brand(12.0), if d > 0 { fx::tone(d, t) } else { theme::muted_ink() }); }
        // round corners leave no room for a bar on the very edge
        let bar = if look.flat { Rect::from_min_max(pos2(whole.left(), whole.bottom() - 7.0), whole.right_bottom()) }
            else { Rect::from_min_max(pos2(whole.left() + 9.0, whole.bottom() - 11.0), whole.right_bottom() - vec2(9.0, 4.0)) };
        theme::paint_bar(p, bar, d as f32 / t.max(1) as f32 * theme::grow(ui.ctx()), fx::fill(d, t));
        p.rect_stroke(whole, look.tile, theme::edge(theme::mix(look.line, look.edge_hot, lift)));
        if finished && self.opt("glow") {
            fx::glow(p, whole, time);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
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
        if ui.button("Delete folder...").clicked() {
            self.confirm = Some(Confirm::Folder(key.into()));
            ui.close_menu();
        }
    }
    /// Asks before anything that loses work.
    pub fn confirm_window(&mut self, ctx: &egui::Context) {
        let (head, text, yes) = match &self.confirm {
            Some(Confirm::Game(id)) => {
                let (d, _) = self.count(std::slice::from_ref(id));
                (format!("Remove {}?", self.name(id)), format!("Your progress in this profile ({d} unlocked) and its notes will be deleted."), "Remove game")
            }
            Some(Confirm::Folder(f)) => (format!("Delete {f}?"), "The games stay in your library.".into(), "Delete folder"),
            Some(Confirm::Imported(id)) => {
                let n = self.imported_count(id);
                let left = self.d["games"][id]["achievements"].as_array().map_or(0, |a| a.len()) - n;
                let rest = if left > 0 { format!(" The {left} from Steam stay.") } else { String::new() };
                (format!("Delete {n} imported achievements?"), format!("They are removed from {} in every profile.{rest} Your ticks come back if you import the same ones again.", self.name(id)), "Delete them")
            }
            None => return,
        };
        let (mut keep, mut go) = (false, false);
        egui::Window::new(theme::caption(head)).id(egui::Id::new("confirm")).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .collapsible(false).resizable(false).default_width(380.0).show(ctx, |ui| {
                ui.add(egui::Label::new(text).wrap(true));
                ui.add_space(8.0);
                ui.horizontal(|ui| { keep = ui.button("Cancel").clicked(); go = ui.add(theme::danger(yes)).clicked(); });
            });
        if keep { self.confirm = None; }
        if !go { return; }
        match self.confirm.take() {
            Some(Confirm::Game(id)) => {
                if let Some(m) = self.prof_mut()["games"].as_object_mut() { m.retain(|k, _| k != &id); }
                self.game = None;
                self.save();
                self.forget_cover(ctx, &id);
            }
            Some(Confirm::Folder(key)) => {
                self.forget_folder_art(ctx, &key);
                if let Some(m) = self.prof_mut()["folders"].as_object_mut() { m.retain(|k, _| *k != key); }
                self.folder = None;
                self.save();
            }
            Some(Confirm::Imported(id)) => {
                self.delete_imported(&id);
                self.status = "Imported achievements deleted".into();
            }
            None => {}
        }
    }
    pub fn game_view(&mut self, ui: &mut egui::Ui, id: String) {
        let before = self.finished(&id);
        self.game_page(ui, id.clone());
        if !before && self.opt("card") && self.finished(&id) { self.open_card(ui.ctx(), &id, true); }
    }
    fn game_page(&mut self, ui: &mut egui::Ui, id: String) {
        let (d, t) = self.count(std::slice::from_ref(&id));
        let all = self.d["games"][&id]["achievements"].as_array().cloned().unwrap_or_default();
        let who = self.who();
        let undo = self.undo.as_ref().filter(|u| u.0 == who && u.1 == id).map(|u| u.2.clone());
        if !self.being && ui.button("← Library").clicked() { self.game = None; }
        theme::card(ui, theme::CARD_GAP, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(96.0, 144.0), Sense::hover());
                let round = theme::corner(ui);
                ui.painter().rect_filled(r, round, look::look().blank);
                self.cover_art(ui, &id, r, t > 0 && d == t, round.into());
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(self.title(&id, "", 26.0)).wrap(true));
                    let out = all.len() - t;
                    let rest = if out > 0 { format!("   ·   {out} impossible") } else { String::new() };
                    ui.label(theme::muted(format!("{d} of {t} unlocked   ·   {}{rest}", percent(d, t))));
                    theme::bar(ui, ui.available_width(), 10.0, d, t);
                    ui.horizontal_wrapped(|ui| {
                        let name = self.name(&id);
                        if theme::action(ui, "globe", "Map", false, false).on_hover_text("Look for a MapGenie map").clicked() { stats::open_map(ui, &name); }
                        if theme::action(ui, "book", "Guide", false, false).on_hover_text("Look for an achievement guide").clicked() { stats::open_guide(ui, &id, &name, self.imported_count(&id) < all.len()); }
                        if theme::action(ui, "note", "Notes", false, false).on_hover_text("Notes and counters").clicked() { self.notes = Some(id.clone()); }
                        let on = self.grinding().as_deref() == Some(id.as_str());
                        if theme::action(ui, "star", "Now playing", on, false).on_hover_text(if on { "Remove from Now playing" } else { "Set as Now playing" }).clicked() {
                            self.set_grinding((!on).then(|| id.clone()));
                            self.being = !on;
                        }
                        let more = theme::action(ui, "more", "More", false, false);
                        let pop = ui.make_persistent_id("game-more");
                        if more.clicked() { ui.memory_mut(|m| m.toggle_popup(pop)); }
                        egui::popup_below_widget(ui, pop, &more, |ui| {
                            ui.set_min_width(260.0);
                            if t > 0 && d == t && ui.button("Completion card...").on_hover_text("A picture to share").clicked() { self.open_card(ui.ctx(), &id, false); }

                            if ui.button("Import achievements...").clicked() { self.open_link(&id); }
                            if !all.is_empty() && ui.button("Export as JSON...").on_hover_text("A file others can import. Your progress is not in it.").clicked() { self.export(&id); }
                            if self.imported_count(&id) > 0 && ui.button("Delete imported...").clicked() { self.confirm = Some(Confirm::Imported(id.clone())); }
                            if self.imported_count(&id) > 0 && self.lacks_rarity(&id) && ui.button("Find rarity").on_hover_text("Uses the same game on Steam, if there is one").clicked() { self.find_rarity(ui.ctx(), &id, true); }
                            if ui.button(if undo.is_some() { "Undo unlock all" } else { "Unlock all" }).clicked() {
                                if let Some(done) = self.prof_mut()["games"][&id]["done"].as_object_mut() {
                                    if let Some(added) = &undo {
                                        done.retain(|k, _| !added.contains(k));
                                        self.undo = None;
                                    } else {
                                        let added: Vec<String> = all.iter().filter(|a| !tags::has(a, "impossible")).map(|a| s(&a["id"])).filter(|a| !done.contains_key(a)).collect();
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
                            if ui.button("Remove game...").clicked() { self.confirm = Some(Confirm::Game(id.clone())); }
                        });
                        // a menu that covers its own button would stay open otherwise
                        if !more.clicked() && ui.memory(|m| m.is_popup_open(pop)) && ui.input(|i| i.pointer.any_click()) { ui.memory_mut(|m| m.close_popup()); }
                    });
                });
            });
        });
        ui.add_space(8.0);
        if all.is_empty() {
            theme::empty(ui, "No achievements yet", "Import the list from Xbox, TrueTrophies, Steam or a JSON file.");
            ui.horizontal(|ui| {
                if ui.add(theme::primary("Import achievements")).clicked() { self.open_link(&id); }
                if ui.button("Find them on TrueTrophies").clicked() { stats::open_true(ui, &self.name(&id)); }
            });
            return;
        }
        ui.horizontal(|ui| {
            for (i, n) in ["All", "Locked", "Unlocked"].iter().enumerate() {
                if ui.add(egui::SelectableLabel::new(self.filter == i, *n)).clicked() { self.filter = i; }
            }
            self.sort_menu(ui, all.iter().any(|a| a["percent"].as_f64().is_some()));
            self.search_box(ui);
        });
        let sort = self.sort();
        theme::appear(ui, "list", &format!("{} {sort}", self.filter));
        let q = self.find.to_lowercase();
        let done = self.prof()["games"][&id]["done"].clone();
        let mut shown: Vec<_> = all.iter().filter(|a| {
            let has = done.get(s(&a["id"])).is_some();
            (self.filter == 0 || ((self.filter == 2) == has && self.counted(a))) && matches(a, &q)
        }).collect();
        arrange(&mut shown, sort);
        if shown.is_empty() {
            let (head, hint) = if !q.is_empty() { ("Nothing found", "No achievement matches your search.") }
                else if self.filter == 1 { ("All done", "Every achievement of this game is unlocked.") } else { ("Nothing unlocked yet", "Tick an achievement to unlock it.") };
            return theme::empty(ui, head, hint);
        }
        egui::ScrollArea::vertical().id_source(("achievements", &id, sort)).auto_shrink([false, false]).show(ui, |ui| { for a in shown {
            let aid = s(&a["id"]);
            let mut has = done.get(&aid).is_some();
            let out = !self.counted(a);
            let lit = theme::glide(ui.ctx(), egui::Id::new(("tick", &id, &aid)), has && !out);
            let fade = |c: Color32| if out { c.gamma_multiply(0.55) } else { c };
            let card = theme::card(ui, theme::ROW_GAP, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if ui.add_enabled(!out, egui::Checkbox::new(&mut has, "")).on_disabled_hover_text("Tagged impossible, so it does not count").changed() {
                        if let Some(m) = self.prof_mut()["games"][&id]["done"].as_object_mut() {
                            if has { m.insert(aid.clone(), json!(now())); } else { m.retain(|k, _| k != &aid); }
                        }
                        self.save();
                    }
                    let p = icon_file(&s(&a["icon"]));
                    if p.exists() {
                        // locked icons sink into the card
                        let dim = if look::look().light { Color32::WHITE.gamma_multiply(0.38) } else { Color32::from_gray(90) };
                        let tint = theme::mix(dim, Color32::WHITE, lit);
                        icon(ui, &p, if out { tint.gamma_multiply(0.6) } else { tint });
                    } else {
                        placeholder(ui, has && !out);
                    }
                    ui.vertical(|ui| {
                        ui.set_max_width((ui.available_width() - 195.0).max(100.0));
                        ui.spacing_mut().item_spacing.y = 2.0;
                        let name = theme::title(s(&a["name"]), 14.0).color(fade(theme::ink()));
                        if tags::any(a) {
                            ui.spacing_mut().interact_size.y = ui.fonts(|f| f.row_height(&theme::brand(14.0)));
                            ui.horizontal_wrapped(|ui| {
                                ui.label(name);
                                tags::chips(ui, a);
                            });
                        } else { ui.label(name); }
                        ui.label(theme::muted(s(&a["desc"])).color(fade(theme::muted_ink())));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.menu_button("⋯", |ui| {
                            self.tag_boxes(ui, &id, a);

                            if extra::is_imported(&id, &aid) && ui.button("Remove achievement").clicked() {
                                if let Some(list) = self.d["games"][&id]["achievements"].as_array_mut() { list.retain(|x| s(&x["id"]) != aid); }
                                self.save();
                                ui.close_menu();
                            }
                        }).response.on_hover_text("Tags");
                        // locked ones keep the room, so everything stays in line
                        let (spot, _) = ui.allocate_exact_size(vec2(26.0, 28.0), Sense::hover());
                        if has { self.heart_in(ui, spot, &id, &aid); }
                        if self.opt("rarity") { rarity::badge(ui, a, 13.0, &fade); }
                    });
                });
            }).response.rect;
            if lit > 0.0 {
                let look = look::look();
                // the left edge of the card itself, so it follows its corners
                let strip = Rect::from_min_size(card.min, vec2(6.0 * lit, card.height()));
                ui.painter().with_clip_rect(strip.intersect(ui.clip_rect())).rect_filled(card, look.card, look.fills[1]);
            }
        } theme::list_end(ui); });
    }
    fn sort(&self) -> usize {
        let saved = self.d["settings"]["sort"].as_str();
        SORTS.iter().position(|o| Some(o.0) == saved).unwrap_or(0)
    }
    /// The order is remembered, and shared by every game.
    fn sort_menu(&mut self, ui: &mut egui::Ui, rated: bool) {
        let now = self.sort();
        // a small window has no room for the current order as well as the search
        let label = if ui.available_width() < 270.0 { "Sort".to_string() } else { format!("Sort: {}", SORTS[now].1) };
        ui.menu_button(label, |ui| {
            for (i, (key, name)) in SORTS.iter().enumerate() {
                let usable = rated || i < 3;
                if ui.add_enabled(usable, egui::SelectableLabel::new(now == i, *name)).on_disabled_hover_text("The rarity of these achievements is not known").clicked() {
                    self.d["settings"]["sort"] = json!(key);
                    self.save();
                    ui.close_menu();
                }
            }
        }).response.on_hover_text("Change the order of the list");
    }
    pub fn notes_window(&mut self, ctx: &egui::Context) {
        let Some(id) = self.notes.clone() else { return };
        let mut note = s(&self.prof()["games"][&id]["note"]);
        let mut counters = self.prof()["games"][&id]["counters"].as_array().cloned().unwrap_or_default();
        let (mut open, mut changed) = (true, false);
        theme::window(ctx, format!("Notes · {}", self.name(&id))).id(egui::Id::new("notes")).open(&mut open).default_width(440.0).show(ctx, |ui| {
            changed |= ui.add(egui::TextEdit::multiline(&mut note).desired_rows(8).desired_width(f32::INFINITY).hint_text("Write anything...")).changed();
            let mut gone = None;
            for (i, c) in counters.iter_mut().enumerate() {
                let mut label = s(&c["name"]);
                let (mut n, mut goal) = (c["n"].as_u64().unwrap_or(0), c["goal"].as_u64().unwrap_or(10));
                theme::window_card(ui, 8.0, |ui| {
                    ui.horizontal(|ui| {
                        changed |= ui.add(theme::field(&mut label).hint_text("Counter name").desired_width(150.0)).changed();
                        if ui.button("−").clicked() { n = n.saturating_sub(1); changed = true; }
                        changed |= ui.add(egui::DragValue::new(&mut n)).changed();
                        if ui.button("+").clicked() { n += 1; changed = true; }
                        ui.label("/");
                        changed |= ui.add(egui::DragValue::new(&mut goal).clamp_range(1..=10_000_000u64)).changed();
                        if ui.button("×").on_hover_text("Remove this counter").clicked() { gone = Some(i); }
                    });
                    theme::bar(ui, ui.available_width(), 8.0, n as usize, goal as usize);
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
        self.excluded.remove(&format!("soft {art}"));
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

impl App {
    /// The cover of the game being played, slightly blurred, drifting slowly and melting into the background on its left.
    pub fn banner(&mut self, ui: &egui::Ui, area: Rect) {
        let Some(id) = self.grinding() else { return };
        let file = cover_file(&id);
        if !file.exists() { return; }
        let key = format!("soft {id}");
        if !self.excluded.contains_key(&key) {
            let Some(img) = fs::read(&file).ok().and_then(|b| image::load_from_memory(&b).ok()) else { return };
            // always the same size first, so every cover is blurred alike
            let (color, how) = if pixel::on() { (pixel::banner(&img), egui::TextureOptions::NEAREST) } else {
                let img = img.thumbnail(320, 480).blur(2.2).into_rgba8();
                (egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), Default::default())
            };
            self.excluded.insert(key.clone(), ui.ctx().load_texture(&key, color, how));
        }
        let texture = &self.excluded[&key];
        let size = texture.size_vec2();
        let art = Rect::from_min_max(pos2(area.left() + area.width() * 0.28, area.top()), area.max - vec2(0.0, if look::look().flat { 0.0 } else { 6.0 }));
        let round = look::look().card;
        // part of the picture that is visible, never stretched
        let tall = art.height() / art.width() * size.x / size.y;
        let part = vec2(1.0, tall) * (0.92 / tall.max(1.0));
        let moving = self.opt("drift");
        let t = if moving { ui.input(|i| i.time) as f32 } else { 0.0 };
        let sway = |seconds: f32| (t * std::f32::consts::TAU / seconds).sin();
        let x = 0.5 + (1.0 - part.x) / 2.0 * sway(70.0);
        let y = (0.42 + 0.18 * sway(100.0)).clamp(part.y / 2.0, 1.0 - part.y / 2.0);
        let seen = Rect::from_center_size(pos2(x, y), part);
        // text covers more of a narrow banner, so the picture steps back
        let strongest = ((area.width() - 400.0) / 600.0).clamp(0.3, 0.95);
        let mut m = egui::Mesh::with_texture(texture.id());
        let steps: u32 = if round > 0.0 { 160 } else { 64 };
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let k = (u / 0.85).min(1.0);
            let fade = k * k * k * (k * (k * 6.0 - 15.0) + 10.0);
            let color = Color32::from_rgba_premultiplied(255, 255, 255, 255).gamma_multiply(strongest * fade);
            // the top right corner follows the shape of the banner
            let inside = (art.width() * (1.0 - u)).min(round);
            let cut = (round - (round * round - (round - inside).powi(2)).max(0.0).sqrt()) / art.height();
            for v in [cut, 1.0] {
                m.vertices.push(egui::epaint::Vertex { pos: art.lerp_inside(vec2(u, v)), uv: seen.lerp_inside(vec2(u, v)), color });
            }
            if i < steps {
                m.add_triangle(2 * i, 2 * i + 1, 2 * i + 2);
                m.add_triangle(2 * i + 1, 2 * i + 2, 2 * i + 3);
            }
        }
        ui.painter().add(Shape::mesh(m));
        if moving { ui.ctx().request_repaint_after(std::time::Duration::from_millis(33)); }
    }
}

/// Orders of an achievement list: saved name, then label. The first keeps the order of the source.
const SORTS: [(&str, &str); 5] = [("default", "Default"), ("name", "Name A-Z"), ("name_desc", "Name Z-A"), ("rarest", "Rarest first"), ("common", "Most common first")];
/// Achievements without a percentage come last in both rarity orders.
fn arrange(list: &mut [&Value], sort: usize) {
    let name = |a: &Value| s(&a["name"]).trim().to_lowercase();
    match SORTS[sort].0 {
        "name" => list.sort_by_cached_key(|a| name(a)),
        "name_desc" => list.sort_by_cached_key(|a| std::cmp::Reverse(name(a))),
        order @ ("rarest" | "common") => list.sort_by(|a, b| match (a["percent"].as_f64(), b["percent"].as_f64()) {
            (Some(x), Some(y)) => if order == "rarest" { x.total_cmp(&y) } else { y.total_cmp(&x) },
            (x, y) => y.is_some().cmp(&x.is_some()),
        }),
        _ => {}
    }
}
/// The search of a game looks at names and descriptions, and knows the tags. `q` is in lower case.
fn matches(a: &Value, q: &str) -> bool { ["name", "desc"].iter().any(|k| s(&a[*k]).to_lowercase().contains(q)) || tags::has(a, q.trim()) }

/// Share of achievements; small values keep a decimal so progress never reads as zero.
pub fn percent(done: usize, total: usize) -> String {
    let p = 100.0 * done as f32 / total.max(1) as f32;
    if done > 0 && p < 10.0 { format!("{p:.1}%") } else { format!("{}%", p as u32) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_search_reads_descriptions_and_tags() {
        let a = json!({"name": "Greenhorn", "desc": "Earn 15,000g", "tags": ["online"]});
        for (q, found) in [("", true), ("green", true), ("earn 15", true), ("online", true), ("missable", false), ("gold", false)] { assert_eq!(matches(&a, q), found, "{q}"); }
    }
    #[test]
    fn sorts_by_name_and_rarity() {
        let all = [json!({"id": "1", "name": "beta", "percent": 20.0}), json!({"id": "2", "name": "Alpha"}), json!({"id": "3", "name": "Gamma", "percent": 1.5}), json!({"id": "4", "name": "delta", "percent": 90.0})];
        for (sort, want) in [(0, "1234"), (1, "2143"), (2, "3412"), (3, "3142"), (4, "4132")] {
            let mut list: Vec<_> = all.iter().collect();
            arrange(&mut list, sort);
            assert_eq!(list.iter().map(|a| s(&a["id"])).collect::<String>(), want, "{}", SORTS[sort].1);
        }
    }
}
