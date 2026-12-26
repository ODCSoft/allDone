//! Borderless window chrome, branding, and JSON import.
use super::*;
use egui::{CursorIcon, ResizeDirection as Dir, ViewportCommand as Cmd};

/// The name, with the ticked "o" its typeface keeps for it, level with the window buttons. Themes only change its colours.
pub fn logo(ui: &mut egui::Ui) {
    let font = theme::brand(27.0);
    let look = look::look();
    let mut at = egui::pos2(ui.max_rect().left(), ui.ctx().screen_rect().top() + 28.0);
    for (part, colour) in [("all", look.bar_ink), ("D\u{2611}ne", look.bar_accent)] {
        at.x = ui.painter().text(at, egui::Align2::LEFT_CENTER, part, font.clone(), if look.flat && part == "all" { Color32::WHITE } else { colour }).right();
    }
}
/// Call before adding the bar's widgets, so they stay clickable on top.
pub fn drag_bar(ui: &mut egui::Ui) {
    let r = ui.interact(ui.max_rect(), ui.id().with("drag"), Sense::click_and_drag());
    if r.double_clicked() { toggle_max(ui.ctx()); }
    else if r.drag_started_by(egui::PointerButton::Primary) { ui.ctx().send_viewport_cmd(Cmd::StartDrag); }
}
fn toggle_max(ctx: &egui::Context) {
    let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    ctx.send_viewport_cmd(Cmd::Maximized(!max));
}
pub fn window_buttons(ui: &mut egui::Ui, app: &mut App) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        // drawn by hand so all three glyphs share one 10 px box and centre
        for kind in 0..3 {
            let (r, resp) = ui.allocate_exact_size(vec2(36.0, 30.0), Sense::click());
            let mut ink = Color32::from_gray(220);
            if !look::look().flat {
                ink = look::caption_button(ui.painter(), r.shrink2(vec2(2.0, 1.0)), look::app_corner(), kind == 0, resp.hovered());
            } else if resp.hovered() {
                let fill = if kind == 0 { Color32::from_rgb(196, 43, 28) } else { Color32::from_gray(40) };
                ui.painter().rect_filled(r, 0.0, fill);
            }
            let s = egui::Stroke::new(if look::look().flat { 1.4 } else { 1.8 }, ink);
            let g = egui::Rect::from_center_size(r.center(), vec2(10.0, 10.0));
            match kind {
                0 => {
                    ui.painter().line_segment([g.left_top(), g.right_bottom()], s);
                    ui.painter().line_segment([g.right_top(), g.left_bottom()], s);
                }
                1 => { ui.painter().rect_stroke(g, 0.0, s); }
                _ => { ui.painter().line_segment([g.left_center(), g.right_center()], s); }
            }
            if resp.clicked() {
                match kind {
                    0 => ui.ctx().send_viewport_cmd(Cmd::Close),
                    1 => toggle_max(ui.ctx()),
                    _ => ui.ctx().send_viewport_cmd(Cmd::Minimized(true)),
                }
            }
        }
        ui.add_space(18.0);
        app.greeting(ui);
    });
}
pub fn resize_edges(ctx: &egui::Context) {
    let (r, p, down, max) = ctx.input(|i| (i.screen_rect(), i.pointer.hover_pos(), i.pointer.primary_pressed(), i.viewport().maximized.unwrap_or(false)));
    let Some(p) = p else { return };
    let (l, rt, t, b) = (p.x < r.left() + 5.0, p.x > r.right() - 5.0, p.y < r.top() + 5.0, p.y > r.bottom() - 5.0);
    let (dir, cur) = match (l, rt, t, b) {
        _ if max => return,
        (true, _, true, _) => (Dir::NorthWest, CursorIcon::ResizeNwSe),
        (_, true, true, _) => (Dir::NorthEast, CursorIcon::ResizeNeSw),
        (true, _, _, true) => (Dir::SouthWest, CursorIcon::ResizeNeSw),
        (_, true, _, true) => (Dir::SouthEast, CursorIcon::ResizeNwSe),
        (true, ..) => (Dir::West, CursorIcon::ResizeHorizontal),
        (_, true, ..) => (Dir::East, CursorIcon::ResizeHorizontal),
        (_, _, true, _) => (Dir::North, CursorIcon::ResizeVertical),
        (.., true) => (Dir::South, CursorIcon::ResizeVertical),
        _ => return,
    };
    ctx.set_cursor_icon(cur);
    if down { ctx.send_viewport_cmd(Cmd::BeginResize(dir)); }
}
/// Accepts a list, or {"name": ..., "achievements": [...]}; items are names or objects.
pub fn parse(text: &str, fallback: &str) -> Option<(String, Vec<Value>)> {
    let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let items = v.as_array().or_else(|| v["achievements"].as_array())?;
    let name = v["name"].as_str().unwrap_or(fallback).to_string();
    let all: Vec<Value> = items.iter().filter_map(|a| {
        let title = a.as_str().or_else(|| a["name"].as_str()).or_else(|| a["title"].as_str())?;
        let desc = a["desc"].as_str().or_else(|| a["description"].as_str()).unwrap_or("");
        let id = a["id"].as_str().map(String::from).unwrap_or_else(|| format!("j-{title}"));
        Some(json!({"id": id, "name": title, "desc": desc, "icon": s(&a["icon"])}))
    }).collect();
    (!all.is_empty()).then_some((name, all))
}
impl App {
    /// Adds or updates a game. Ticks are only ever added here, never removed.
    pub fn imported(&mut self, id: String, name: String, all: Vec<Value>, done: Vec<String>) {
        self.status = format!("Imported {name} ({} achievements)", all.len());
        self.add(id.clone(), name, all);
        if let Some(m) = self.prof_mut()["games"][&id]["done"].as_object_mut() {
            for a in done { m.entry(a).or_insert(json!(now())); }
        }
        self.save();
    }
    fn json_import(&mut self, path: &std::path::Path, ctx: &egui::Context) {
        let stem = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        match fs::read_to_string(path).ok().and_then(|t| parse(&t, &stem)) {
            Some((name, mut all)) => {
                load_icons(&mut all, path, ctx);
                // Same name as an existing game: merge into it instead of duplicating.
                let id = keys(&self.d["games"]).into_iter().find(|i| self.name(i).eq_ignore_ascii_case(&name))
                    .unwrap_or_else(|| format!("json-{}", name.to_lowercase()));
                let mut merged = self.d["games"].get(&id).and_then(|g| g["achievements"].as_array().cloned()).unwrap_or_default();
                merge(&mut merged, all);
                self.imported(id, name, merged, vec![]);
            }
            None => self.status = "That file has no achievements I can read (see example.json).".into(),
        }
    }
    pub fn import_window(&mut self, ctx: &egui::Context) {
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())) {
            // with an import window open, the file belongs there
            if self.link.game().is_some() || (self.adding && self.link.source != 0) {
                let found = link::read_file(&p, ctx);
                self.linked(self.link.game(), found);
            } else {
                self.json_import(&p, ctx);
            }
        }
        let mut open = self.importing;
        egui::Window::new("Import").open(&mut open).show(ctx, |ui| {
            if ui.button("Choose a JSON file...").clicked() {
                if let Some(p) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() { self.json_import(&p, ui.ctx()); }
            }
            ui.label("or drop the file on the window");
            ui.label(&self.status);
        });
        self.importing = open;
    }
}

/// Steam's own achievements are the only ones not imported.
pub fn is_imported(game: &str, achievement: &str) -> bool {
    game.parse::<u64>().is_err() || achievement.starts_with("custom-") || achievement.starts_with("j-")
}
impl App {
    pub fn imported_count(&self, id: &str) -> usize {
        self.d["games"][id]["achievements"].as_array().map_or(0, |a| a.iter().filter(|a| is_imported(id, &s(&a["id"]))).count())
    }
    /// Ticks stay in the save, so importing the right list again brings them back.
    pub fn delete_imported(&mut self, id: &str) {
        if let Some(a) = self.d["games"][id]["achievements"].as_array_mut() { a.retain(|a| !is_imported(id, &s(&a["id"]))); }
        self.save();
    }
}

/// Fetches or copies each icon into the app's own folder. Paths are relative to the JSON file.
pub fn load_icons(all: &mut [Value], json_file: &std::path::Path, ctx: &egui::Context) {
    let base = json_file.parent().unwrap_or(std::path::Path::new("."));
    let mut links = vec![];
    for a in all.iter_mut() {
        let icon = s(&a["icon"]);
        if icon.is_empty() { continue; }
        if icon.starts_with("https://") || icon.starts_with("http://") { links.push(icon); continue; }
        let path = base.join(&icon);
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let copied = ["png", "jpg", "jpeg"].contains(&ext.as_str()).then(|| fs::read(&path).ok()).flatten().and_then(|bytes| {
            let key = format!("local:{:x}.{}", md5::compute(&bytes), if ext == "png" { "png" } else { "jpg" });
            fs::write(icon_file(&key), bytes).ok().map(|_| key)
        });
        a["icon"] = json!(copied.unwrap_or_default()); // unreadable: keep the trophy placeholder
    }
    let ctx = ctx.clone();
    thread::spawn(move || for url in links {
        download(&url, icon_file(&url));
        ctx.request_repaint();
    });
}
/// Adds new achievements; ones already there only gain an icon or a rarity, so ticks are untouched.
pub fn merge(all: &mut Vec<Value>, new: Vec<Value>) {
    for a in new {
        match all.iter_mut().find(|x| s(&x["name"]).eq_ignore_ascii_case(&s(&a["name"]))) {
            Some(old) => {
                if !s(&a["icon"]).is_empty() { old["icon"] = a["icon"].clone(); }
                if old["percent"].is_null() && !a["percent"].is_null() { for k in ["percent", "percent_from"] { old[k] = a[k].clone(); } }
            }
            None => all.push(a),
        }
    }
}
