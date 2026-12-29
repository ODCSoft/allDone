//! Borderless window chrome, branding, and JSON import.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use egui::{CursorIcon, ResizeDirection as Dir, ViewportCommand as Cmd};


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
    let w = look::grip(ctx);
    let (l, rt, t, b) = (p.x < r.left() + w, p.x > r.right() - w, p.y < r.top() + w, p.y > r.bottom() - w);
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
/// Gives the name of the game, its achievements, and a warning when some rarities make no sense.
pub fn parse(text: &str, fallback: &str) -> Option<(String, Vec<Value>, String)> {
    let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let items = v.as_array().or_else(|| v["achievements"].as_array())?;
    let name = v["name"].as_str().unwrap_or(fallback).to_string();
    let (mut wrong, mut unknown) = (0, 0);
    let all: Vec<Value> = items.iter().filter_map(|a| {
        let title = a.as_str().or_else(|| a["name"].as_str()).or_else(|| a["title"].as_str())?;
        let desc = a["desc"].as_str().or_else(|| a["description"].as_str()).unwrap_or("");
        let id = a["id"].as_str().map(String::from).unwrap_or_else(|| format!("j-{title}"));
        let mut new = json!({"id": id, "name": title, "desc": desc, "icon": s(&a["icon"])});
        // "percent" is the older name
        let (rare, from) = if a["rarity"].is_null() { (&a["percent"], &a["percent_from"]) } else { (&a["rarity"], &a["rarity_from"]) };
        if let Some(p) = rarity::read(rare) {
            // "chosen" lasts until merge(): what the file says replaces what was there
            (new["percent"], new["percent_from"], new["chosen"]) = (json!(p), json!(from.as_str().unwrap_or(FILE)), json!(true));
        } else if !rare.is_null() { wrong += 1; }
        if !a["tags"].is_null() {
            let (known, other) = tags::read(&a["tags"]);
            unknown += other;
            new["tags"] = json!(known);
        }
        Some(new)
    }).collect();
    let mut note = vec![];
    if wrong > 0 { note.push(format!("{wrong} rarities were skipped: use common, uncommon, rare, epic, legendary or mythic, or a percentage from 0 to 100.")); }
    if unknown > 0 { note.push(format!("{unknown} tags were skipped: use missable, online or impossible.")); }
    let note = note.join(" ");
    (!all.is_empty()).then_some((name, all, note))
}
/// Where a rarity comes from when the file does not say.
pub const FILE: &str = "file";
/// A list others can import, icons included. It says nothing about what is unlocked.
fn shared(game: &Value) -> Value {
    let all: Vec<Value> = game["achievements"].as_array().into_iter().flatten().map(|a| {
        let mut out = json!({"name": a["name"], "description": s(&a["desc"])});
        let icon = s(&a["icon"]);
        if icon.starts_with("http") { out["icon"] = json!(icon); }
        else if let Some(b) = Some(icon_file(&icon)).filter(|_| !icon.is_empty()).and_then(|f| fs::read(f).ok()) {
            // pictures that only exist on this PC travel inside the file
            out["icon"] = json!(format!("data:image/{};base64,{}", if icon.ends_with(".png") { "png" } else { "jpeg" }, STANDARD.encode(b)));
        }
        if let Some(p) = a["percent"].as_f64() {
            out["rarity"] = json!(p);
            let from = a["percent_from"].as_str().unwrap_or("Steam");
            if from != FILE { out["rarity_from"] = json!(from); }
        }
        if let Some(t) = a["tags"].as_array().filter(|t| !t.is_empty()) { out["tags"] = json!(t); }
        out
    }).collect();
    json!({"name": game["name"], "achievements": all})
}
impl App {
    /// The name of a game, without the characters Windows refuses in file names.
    pub fn file_name(&self, id: &str) -> String {
        let name: String = self.name(id).chars().map(|c| if c.is_control() || "\\/:*?\"<>|".contains(c) { ' ' } else { c }).collect();
        name.split_whitespace().collect::<Vec<_>>().join(" ")
    }
    pub fn export(&mut self, id: &str) {
        let Some(to) = rfd::FileDialog::new().add_filter("JSON", &["json"]).set_file_name(format!("{}.json", self.file_name(id))).save_file() else { return };
        let text = serde_json::to_string_pretty(&shared(&self.d["games"][id])).unwrap_or_default();
        self.status = match fs::write(&to, text) { Ok(()) => format!("Exported to {}", to.display()), Err(e) => format!("Could not export: {e}") };
    }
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
            Some((name, mut all, note)) => {
                load_icons(&mut all, path, ctx);
                // Same name as an existing game: merge into it instead of duplicating.
                let id = keys(&self.d["games"]).into_iter().find(|i| self.name(i).eq_ignore_ascii_case(&name))
                    .unwrap_or_else(|| format!("json-{}", name.to_lowercase()));
                let mut merged = self.d["games"].get(&id).and_then(|g| g["achievements"].as_array().cloned()).unwrap_or_default();
                merge(&mut merged, all);
                self.imported(id.clone(), name, merged, vec![]);
                if !note.is_empty() { self.status = format!("{}. {note}", self.status); }
                let _ = self.tx.send(Msg::FindRarity(id));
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
        if let Some((kind, data)) = icon.strip_prefix("data:image/").and_then(|d| d.split_once(";base64,")) {
            let saved = STANDARD.decode(data).ok().filter(|b| image::load_from_memory(b).is_ok()).and_then(|b| {
                let key = format!("local:{:x}.{}", md5::compute(&b), if kind == "png" { "png" } else { "jpg" });
                fs::write(icon_file(&key), b).ok().map(|_| key)
            });
            a["icon"] = json!(saved.unwrap_or_default());
            continue;
        }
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
/// A rarity written in a file replaces the old one, any other only fills a gap.
pub fn merge(all: &mut Vec<Value>, new: Vec<Value>) {
    for mut a in new {
        let chosen = a.as_object_mut().and_then(|a| a.remove("chosen")).is_some();
        match all.iter_mut().find(|x| s(&x["name"]).eq_ignore_ascii_case(&s(&a["name"]))) {
            Some(old) => {
                if !s(&a["icon"]).is_empty() { old["icon"] = a["icon"].clone(); }
                if !a["tags"].is_null() { old["tags"] = a["tags"].clone(); }
                if (chosen || old["percent"].is_null()) && !a["percent"].is_null() { for k in ["percent", "percent_from"] { old[k] = a[k].clone(); } }
            }
            None => all.push(a),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_exported_list_can_be_imported() {
        std::env::set_var("APPDATA", std::env::temp_dir().join("alldone-test"));
        fs::create_dir_all(dir().join("icons")).unwrap();
        let mut png = std::io::Cursor::new(vec![]);
        image::RgbaImage::from_pixel(3, 3, image::Rgba([9, 8, 7, 255])).write_to(&mut png, image::ImageOutputFormat::Png).unwrap();
        let key = format!("local:{:x}.png", md5::compute(png.get_ref()));
        fs::write(icon_file(&key), png.get_ref()).unwrap();
        let game = json!({"name": "Game: \"é\"", "achievements": [{"id": "1", "name": "A", "desc": "First", "icon": key, "percent": 4.5},
            {"id": "2", "name": "B", "desc": "", "icon": "", "percent": 60.0, "percent_from": "TrueTrophies"}, {"id": "3", "name": "C", "desc": "x", "icon": "local:gone.png"}]});
        let text = shared(&game).to_string();
        fs::remove_file(icon_file(&key)).unwrap(); // the friend does not have it
        let (name, mut all, _) = parse(&text, "file").unwrap();
        load_icons(&mut all, std::path::Path::new("list.json"), &egui::Context::default());
        assert_eq!((name.as_str(), all.len()), ("Game: \"é\"", 3));
        assert_eq!((s(&all[0]["name"]), s(&all[0]["desc"]), s(&all[0]["icon"])), ("A".into(), "First".into(), key.clone()));
        assert_eq!(fs::read(icon_file(&key)).unwrap(), png.into_inner());
        assert_eq!((all[0]["percent"].as_f64(), s(&all[1]["percent_from"]), s(&all[2]["icon"])), (Some(4.5), "TrueTrophies".into(), String::new()));
        assert!(!text.contains("done"));
    }
    #[test]
    fn rarity_is_read_from_the_file() {
        let text = r#"[{"name": "A", "rarity": 4.5}, {"name": "B", "rarity": "12,5 %"}, {"name": "C", "rarity": "shiny"}, {"name": "D", "rarity": 140},
            {"name": "E", "percent": 3, "percent_from": "TrueTrophies"}, {"name": "F", "rarity": 0, "rarity_from": "Steam"}, "G"]"#;
        let (_, all, note) = parse(text, "x").unwrap();
        assert_eq!(all.iter().map(|a| a["percent"].as_f64()).collect::<Vec<_>>(), [Some(4.5), Some(12.5), None, None, Some(3.0), Some(0.0), None]);
        assert_eq!([&all[0], &all[4], &all[5]].map(|a| s(&a["percent_from"])), ["file", "TrueTrophies", "Steam"]);
        assert!(note.starts_with("2 rarities"), "{note}");
        // it wins over the old one, a link does not, and an entry without one changes nothing
        let mut game = vec![json!({"id": "1", "name": "a", "percent": 50.0}), json!({"id": "2", "name": "C", "percent": 9.0}), json!({"id": "3", "name": "Z", "percent": 8.0})];
        merge(&mut game, all);
        merge(&mut game, vec![json!({"name": "Z", "percent": 1.0, "percent_from": "TrueTrophies"})]);
        assert_eq!(game[..3].iter().map(|a| a["percent"].as_f64().unwrap()).collect::<Vec<_>>(), [4.5, 9.0, 8.0]);
        assert_eq!((s(&game[0]["id"]), game.len()), ("1".into(), 8));
        assert!(game.iter().all(|a| a.get("chosen").is_none()));
        // exported and read again, it is the same
        let again = parse(&shared(&json!({"name": "G", "achievements": game})).to_string(), "x").unwrap().1;
        assert_eq!((again[0]["percent"].as_f64(), s(&again[0]["percent_from"]), s(&again[1]["percent_from"])), (Some(4.5), "file".into(), "Steam".into()));
    }
    #[test]
    fn tags_travel_in_the_file() {
        let (_, all, note) = parse(r#"[{"name": "A", "tags": ["Missable", "online", "hard"]}, {"name": "B", "tags": "impossible"}, {"name": "C", "tags": []}, "D"]"#, "x").unwrap();
        assert_eq!([&all[0], &all[1], &all[2], &all[3]].map(|a| a["tags"].to_string()), [r#"["missable","online"]"#, r#"["impossible"]"#, "[]", "null"]);
        assert!(note.starts_with("1 tags"), "{note}");
        // the file decides when it says something about tags, and only then
        let mut game: Vec<Value> = ["A", "C", "D"].map(|n| json!({"id": n, "name": n, "tags": ["online"]})).to_vec();
        merge(&mut game, all);
        assert_eq!(game.iter().map(|a| a["tags"].as_array().map_or(0, |t| t.len())).collect::<Vec<_>>(), [2, 0, 1, 1]);
        let again = parse(&shared(&json!({"name": "G", "achievements": game})).to_string(), "x").unwrap().1;
        assert_eq!((&again[0]["tags"], again[1]["tags"].is_null()), (&json!(["missable", "online"]), true));
    }
    #[test]
    fn the_example_file_is_right() {
        let (name, all, note) = parse(include_str!("../example.json"), "x").unwrap();
        assert_eq!((name.as_str(), note.as_str(), all.len()), ("My Game", "", 4));
        assert!(all[..3].iter().all(|a| a["percent"].as_f64().is_some()));
    }
}
