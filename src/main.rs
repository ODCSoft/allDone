#![windows_subsystem = "windows"]
#![allow(non_snake_case)]
mod extra;
mod fx;
mod stats;
mod view;
use eframe::egui::{self, vec2, Color32, RichText, Sense};
use serde_json::{json, Map, Value};
use std::{fs, path::PathBuf, sync::mpsc, thread};

const HUES: [(u8, u8, u8); 7] = [(227,195,15),(91,140,255),(255,122,92),(56,189,248),(192,132,252),(251,146,60),(74,222,128)];

fn dir() -> PathBuf { PathBuf::from(std::env::var("APPDATA").unwrap_or_else(|_| ".".into())).join("TheOdisee") }
fn s(v: &Value) -> String { v.as_str().unwrap_or("").to_string() }
fn keys(v: &Value) -> Vec<String> { v.as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default() }
fn list(v: &Value) -> Vec<String> { v.as_array().map(|a| a.iter().map(s).collect()).unwrap_or_default() }
fn now() -> f64 { std::time::UNIX_EPOCH.elapsed().map(|d| d.as_secs_f64()).unwrap_or(0.0) }
fn icon_file(url: &str) -> PathBuf {
    let ext = if url.ends_with(".png") { "png" } else { "jpg" };
    dir().join("icons").join(format!("{:x}.{ext}", md5::compute(url)))
}
fn cover_file(id: &str) -> PathBuf { dir().join("icons").join(format!("cover_{id}.jpg")) }
fn download(url: &str, to: PathBuf) -> bool {
    if to.exists() { return true; }
    let mut b = Vec::new();
    let ok = ureq::get(url).call().ok()
        .map(|r| std::io::Read::read_to_end(&mut r.into_reader(), &mut b).is_ok()).unwrap_or(false);
    ok && fs::write(to, b).is_ok()
}
fn cover(id: &str) {
    for f in ["library_600x900.jpg", "header.jpg"] {
        if download(&format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{id}/{f}"), cover_file(id)) { break; }
    }
}
fn search(term: &str) -> Vec<(String, String)> {
    let page: Value = ureq::get("https://store.steampowered.com/search/results/")
        .query("term", term).query("category1", "998").query("count", "100").query("infinite", "1")
        .call().ok().and_then(|r| r.into_json().ok()).unwrap_or_default();
    s(&page["results_html"]).split("data-ds-appid=\"").skip(1).filter_map(|c| {
        let id = c.split('"').next()?.to_string();
        let name = c.split("<span class=\"title\">").nth(1)?.split("</span>").next()?;
        Some((id, name.replace("&amp;", "&").replace("&#39;", "'").replace("&quot;", "\"")))
    }).collect()
}
fn fetch(id: &str, step: &dyn Fn(f32)) -> Option<Vec<Value>> {
    let r: Value = ureq::get("https://api.steampowered.com/IPlayerService/GetGameAchievements/v1/")
        .query("appid", id).query("language", "english").call().ok()?.into_json().ok()?;
    let items = r["response"]["achievements"].as_array().cloned().unwrap_or_default();
    Some(items.iter().enumerate().map(|(n, a)| {
        step(n as f32 / items.len() as f32);
        let icon = format!("https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps/{id}/{}", s(&a["icon"]));
        download(&icon, icon_file(&icon));
        let pct = a["player_percent_unlocked"].as_f64().or_else(|| s(&a["player_percent_unlocked"]).parse().ok());
        json!({"id": a["internal_name"], "name": a["localized_name"], "desc": a["localized_desc"],
               "icon": icon, "percent": pct, "hidden": a["hidden"]})
    }).collect())
}

enum Msg { Progress(Option<(String, f32)>), Found(Vec<(String, String)>), Game(String, String, Option<Vec<Value>>), Redraw }

struct App {
    d: Value, tx: mpsc::Sender<Msg>, rx: mpsc::Receiver<Msg>,
    tab: usize, game: Option<String>, folder: Option<String>, find: String,
    adding: bool, term: String, results: Vec<(String, String)>, basket: Vec<(String, String)>,
    editing: Option<(String, String, Vec<String>)>, // old name, new name, games
    importing: bool, new_game: fx::NewGame, drag_y: f32, being: bool, stats: bool, settings_open: bool, excluded: std::collections::HashMap<String, egui::TextureHandle>, notes: Option<String>, loading: Option<(String, f32)>, banner: Option<view::Banner>, profiles_open: bool, rename_to: String,
    filter: usize, undo: Option<(String, String, Vec<String>)>, new_profile: String, status: String,
}

impl App {
    fn blank(d: Value, tx: mpsc::Sender<Msg>, rx: mpsc::Receiver<Msg>) -> Self {
        App { d, tx, rx, tab: 0, game: None, folder: None, find: String::new(), adding: false, term: String::new(),
              results: vec![], basket: vec![], editing: None, filter: 0, undo: None,
              new_profile: String::new(), status: String::new(), importing: false, new_game: Default::default(), drag_y: 0.0, being: false, stats: false, settings_open: false, excluded: Default::default(), notes: None, loading: None, banner: None, profiles_open: false, rename_to: String::new() }
    }
    fn new(cc: &eframe::CreationContext) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let mut v = egui::Visuals::dark();
        v.panel_fill = Color32::from_rgb(14, 15, 18);
        v.selection.bg_fill = Color32::from_rgb(79, 107, 255);
        extra::style(&cc.egui_ctx, v);
        let _ = fs::create_dir_all(dir().join("icons"));
        let file = dir().join("data.json");
        // An unreadable save must never be replaced by an empty one.
        let mut d: Value = match fs::read_to_string(&file) {
            Ok(t) => serde_json::from_str(&t).expect("data.json is unreadable; left untouched"),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => json!({"games": {}, "settings": {}}),
            Err(e) => panic!("cannot read data.json: {e}"),
        };
        let backup = dir().join("data.json.before-rust");
        if file.exists() && !backup.exists() { let _ = fs::copy(&file, backup); }
        if keys(&d["profiles"]).is_empty() { d["profiles"] = json!({"Default": {"games": {}}}); }
        if d["profiles"].get(s(&d["profile"])).is_none() { d["profile"] = json!(keys(&d["profiles"])[0]); }
        if let Some(m) = d["settings"].as_object_mut() { m.retain(|k, _| k != "xbl_key"); }
        let (tx, rx) = mpsc::channel();
        let owned: Vec<String> = keys(&d["games"]).into_iter().filter(|i| keys(&d["profiles"]).iter().any(|p| d["profiles"][p]["games"].get(i).is_some())).collect();
        let (ids, t, ctx) = (owned, tx.clone(), cc.egui_ctx.clone());
        thread::spawn(move || for id in ids.into_iter().filter(|i| i.parse::<u64>().is_ok()) {
            if !cover_file(&id).exists() { cover(&id); let _ = t.send(Msg::Redraw); ctx.request_repaint(); }
        });
        let being = d["profiles"][s(&d["profile"])]["beingDone"].is_string();
        let mut app = App::blank(d, tx, rx);
        app.being = being && app.opt("start_current");
        app.clean_pictures();
        app
    }
    fn save(&mut self) {
        let tmp = dir().join("data.json.tmp");
        let r = fs::write(&tmp, serde_json::to_string_pretty(&self.d).unwrap_or_default())
            .and_then(|_| fs::rename(&tmp, dir().join("data.json")));
        if let Err(e) = r { self.status = format!("Could not save: {e}"); }
    }
    fn who(&self) -> String { s(&self.d["profile"]) }
    fn prof(&self) -> &Value { &self.d["profiles"][self.who()] }
    fn prof_mut(&mut self) -> &mut Value { let p = self.who(); &mut self.d["profiles"][p] }
    fn name(&self, id: &str) -> String { s(&self.d["games"][id]["name"]) }
    fn mine(&self) -> Vec<String> { keys(&self.prof()["games"]).into_iter().filter(|i| self.d["games"].get(i).is_some()).collect() }
    fn members(&self, f: &str) -> Vec<String> {
        let mine = self.mine();
        list(&self.prof()["folders"][f]).into_iter().filter(|i| mine.contains(i)).collect()
    }
    fn folders(&self) -> Vec<String> {
        let order = list(&self.prof()["folder_order"]);
        let mut f = keys(&self.prof()["folders"]);
        f.sort_by_key(|n| (order.iter().position(|o| o == n).unwrap_or(usize::MAX), n.to_lowercase()));
        f
    }
    fn franchise(&self, id: &str) -> Option<String> { self.folders().into_iter().find(|f| self.members(f).iter().any(|i| i == id)) }
    fn hue(&self, f: Option<&str>) -> Color32 {
        let Some(f) = f else { return Color32::from_rgb(241, 242, 245) };
        let n = self.prof()["folder_hues"][f].as_u64().map(|n| n as usize)
            .unwrap_or_else(|| keys(&self.prof()["folders"]).iter().position(|k| k == f).unwrap_or(0));
        let (r, g, b) = HUES[n % HUES.len()];
        Color32::from_rgb(r, g, b)
    }
    fn count(&self, ids: &[String]) -> (usize, usize) {
        ids.iter().fold((0, 0), |(d, t), i| {
            let done = &self.prof()["games"][i.as_str()]["done"];
            let a = self.d["games"][i.as_str()]["achievements"].as_array();
            (d + a.map_or(0, |a| a.iter().filter(|x| done.get(s(&x["id"])).is_some()).count()), t + a.map_or(0, |a| a.len()))
        })
    }
    fn add(&mut self, id: String, name: String, new: Vec<Value>) {
        let old = self.d["games"][&id]["achievements"].as_array().cloned().unwrap_or_default();
        let mut all = new;
        if all.is_empty() { all = old.clone(); }
        for a in old {
            let aid = s(&a["id"]);
            if all.iter().any(|n| s(&n["id"]) == aid) { continue; }
            let same = all.iter().find(|n| s(&n["name"]) == s(&a["name"])).map(|n| s(&n["id"]));
            match same {
                Some(to) => for p in keys(&self.d["profiles"]) {
                    let done = &mut self.d["profiles"][&p]["games"];
                    if let Some(m) = done.get_mut(&id).and_then(|g| g["done"].as_object_mut()) {
                        if let Some(ts) = m.get(&aid).cloned() { m.entry(to.clone()).or_insert(ts); }
                    }
                },
                None => all.push(a), // custom or unmatched: keep
            }
        }
        self.d["games"][&id] = json!({"name": name, "achievements": all});
        let g = &mut self.prof_mut()["games"];
        if g.get(&id).is_none() { g[&id] = json!({"done": {}}); }
        self.save();
    }
    fn start_download(&mut self, games: Vec<(String, String)>, ctx: egui::Context) {
        self.status = format!("Downloading {} game(s)...", games.len());
        let tx = self.tx.clone();
        let total = games.len() as f32;
        thread::spawn(move || for (k, (id, name)) in games.into_iter().enumerate() {
            let step = |part: f32| {
                let _ = tx.send(Msg::Progress(Some((name.clone(), (k as f32 + part * 0.95) / total))));
                ctx.request_repaint();
            };
            step(0.0);
            let a = fetch(&id, &step);
            step(1.0);
            cover(&id);
            let _ = tx.send(Msg::Game(id, name, a));
            if k as f32 + 1.0 == total { let _ = tx.send(Msg::Progress(None)); }
            ctx.request_repaint();
        });
    }
    fn reorder(&mut self, group: &str, from: &str, to: &str) {
        let mut v = match group { "#" => self.folders(), "" => keys(&self.prof()["games"]), f => list(&self.prof()["folders"][f]) };
        let (Some(a), Some(b)) = (v.iter().position(|x| x == from), v.iter().position(|x| x == to)) else { return };
        let item = v.remove(a);
        v.insert(b, item);
        match group {
            "#" => self.prof_mut()["folder_order"] = json!(v),
            "" => {
                let old = self.prof()["games"].clone();
                self.prof_mut()["games"] = Value::Object(v.iter().map(|k| (k.clone(), old[k].clone())).collect::<Map<_, _>>());
            }
            f => self.prof_mut()["folders"][f] = json!(v),
        }
        self.save();
    }
    fn row(&mut self, ui: &mut egui::Ui, group: &str, key: &str, mut job: egui::text::LayoutJob) -> bool {
        let ids = if group == "#" { self.members(key) } else { vec![key.to_string()] };
        let (d, t) = self.count(&ids);
        let mark = job.sections.iter().map(|x| x.format.color).find(|c| *c != Color32::from_rgb(241, 242, 245)).unwrap_or(Color32::from_gray(60));
        let text = job.text.clone();
        let held = egui::DragAndDrop::payload::<(String, String, String)>(ui.ctx());
        let source = held.as_ref().is_some_and(|p| p.0 == group && p.1 == key);
        if source { for x in &mut job.sections { x.format.color = x.format.color.gamma_multiply(0.3); } }
        let r = ui.add(egui::Button::new(job).frame(false).wrap(false)
            .min_size(vec2(ui.available_width(), 34.0)).sense(Sense::click_and_drag()));
        if ui.is_rect_visible(r.rect) {
            ui.painter().rect_filled(egui::Rect::from_min_size(r.rect.left_top() + vec2(0.0, 5.0), vec2(5.0, r.rect.height() - 10.0)), 3.0, mark);
            let right = view::percent(d, t);
            let ink = if d > 0 { fx::tone(d, t) } else { Color32::from_gray(140) };
            ui.painter().text(r.rect.right_center() - vec2(6.0, 0.0), egui::Align2::RIGHT_CENTER, right, egui::FontId::proportional(13.0), ink);
        }
        r.dnd_set_drag_payload((group.to_string(), key.to_string(), text.trim().to_string()));
        if source { self.drag_y = r.rect.center().y; }
        if let Some(p) = r.dnd_hover_payload::<(String, String, String)>() {
            if p.0 == group && p.1 != key {
                // the line shows exactly where the item will land
                let y = if self.drag_y < r.rect.center().y { r.rect.bottom() + 1.0 } else { r.rect.top() - 1.0 };
                let accent = Color32::from_rgb(91, 140, 255);
                ui.painter().rect_filled(r.rect, 3.0, accent.gamma_multiply(0.15));
                ui.painter().hline(r.rect.x_range(), y, egui::Stroke::new(2.0, accent));
            }
        }
        if let Some(p) = r.dnd_release_payload::<(String, String, String)>() {
            if p.0 == group { self.reorder(group, &p.1, key); }
        }
        r.on_hover_cursor(egui::CursorIcon::Grab).clicked()
    }
    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if view::icon(ui, "home", "Home").clicked() { self.game = None; self.folder = None; self.being = false; self.stats = false; }
            if view::icon(ui, "star", "currentGame").clicked() { self.being = true; self.stats = false; }
            if view::icon(ui, "person", "Profile").clicked() { self.stats = true; }
            if view::icon(ui, "plus", "Add games").clicked() { self.adding = true; }
            if view::icon(ui, "gear", "Settings").clicked() { self.settings_open = !self.settings_open; }
        });
        ui.separator();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let mut used = vec![];
            if let Some(p) = egui::DragAndDrop::payload::<(String, String, String)>(ui.ctx()) {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                if let Some(at) = ui.ctx().pointer_interact_pos() {
                    egui::Area::new(egui::Id::new("ghost")).order(egui::Order::Tooltip).interactable(false)
                        .fixed_pos(at + vec2(14.0, 6.0)).show(ui.ctx(), |ui| egui::Frame::popup(ui.style())
                            .show(ui, |ui| ui.add(egui::Label::new(RichText::new(&p.2).strong()).wrap(false))));
                    let view = ui.clip_rect();
                    if at.y < view.top() + 30.0 { ui.scroll_with_delta(vec2(0.0, 9.0)); }
                    if at.y > view.bottom() - 30.0 { ui.scroll_with_delta(vec2(0.0, -9.0)); }
                    ui.ctx().request_repaint();
                }
            }
            for f in self.folders() {
                let ids = self.members(&f);
                let col = self.hue(Some(&f));
                let open = ui.make_persistent_id(&f);
                let mut shown = ui.data_mut(|m| m.get_temp::<bool>(open).unwrap_or(false));
                let arrow = if shown { "v" } else { ">" };
                if self.row(ui, "#", &f, fx::title_job(&format!("    {arrow} "), &f, "", Some(&f), col, 14.0)) {
                    shown = !shown;
                    ui.data_mut(|m| m.insert_temp(open, shown));
                }
                for id in &ids {
                    if shown { let job = self.title(id, "        ", 14.0); if self.row(ui, &f, id, job) { self.game = Some(id.clone()); self.being = false; self.stats = false; } }
                }
                used.extend(ids);
            }
            for id in self.mine() {
                if used.contains(&id) { continue; }
                let job = self.title(&id, "    ", 14.0);
                if self.row(ui, "", &id, job) { self.game = Some(id); self.being = false; self.stats = false; }
            }
        });
    }
    fn home(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (i, t) in ["All games", "Franchises", "Completed"].iter().enumerate() {
                if ui.selectable_label(self.tab == i, *t).clicked() { self.tab = i; self.folder = None; }
            }
            if self.tab == 1 && ui.button("+ Franchise folder").clicked() { self.editing = Some(Default::default()); }
            let (d, t) = self.count(&self.mine());
            ui.label(format!("{}% complete ({d}/{t})", 100 * d / t.max(1)));
            self.search_box(ui);
        });
        let folders = self.tab == 1 && self.folder.is_none();
        let mut items = match &self.folder { Some(f) => self.members(f), None if folders => self.folders(), None => self.mine() };
        if !folders { items.sort_by_key(|i| self.name(i).to_lowercase()); }
        let q = self.find.to_lowercase();
        items.retain(|i| {
            let (d, t) = self.count(std::slice::from_ref(i));
            (folders && i.to_lowercase().contains(&q))
                || (!folders && self.name(i).to_lowercase().contains(&q) && (self.tab != 2 || (t > 0 && d == t)))
        });
        if let Some(f) = self.folder.clone() {
            ui.horizontal(|ui| {
                ui.heading(&f);
                ui.menu_button("⋯", |ui| self.folder_menu(ui, &f));
            });
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::none().inner_margin(12.0).show(ui, |ui| ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(18.0, 18.0);
                for key in &items { self.tile(ui, key, folders); }
            }));
        });
    }
    fn windows(&mut self, ctx: &egui::Context) {
        let mut open = self.adding;
        egui::Window::new("Add games").open(&mut open).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Platform:");
                ui.selectable_value(&mut self.new_game.other, false, "Steam");
                ui.selectable_value(&mut self.new_game.other, true, "Other");
            });
            ui.separator();
            if let Some((name, part)) = &self.loading {
                ui.add(egui::ProgressBar::new(*part).fill(fx::ORANGE).text(format!("{:.0}%  {name}", part * 100.0)));
            }
            if self.new_game.other { return self.other_game(ui); }
            let r = ui.text_edit_singleline(&mut self.term);
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                let (term, tx, c) = (self.term.clone(), self.tx.clone(), ctx.clone());
                thread::spawn(move || { let _ = tx.send(Msg::Found(search(&term))); c.request_repaint(); });
            }
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| for g in self.results.clone() {
                let mut on = self.basket.contains(&g);
                if ui.checkbox(&mut on, g.1.as_str()).changed() {
                    if on { self.basket.push(g); } else { self.basket.retain(|x| x != &g); }
                }
            });
            if ui.button(format!("Add {} game(s)", self.basket.len())).clicked() && !self.basket.is_empty() {
                let games = std::mem::take(&mut self.basket);
                self.start_download(games, ctx.clone());
            }
        });
        self.adding &= open;
        let Some((old, mut name, mut pick)) = self.editing.take() else { return };
        let (mut open, mut done) = (true, false);
        egui::Window::new("Franchise folder").open(&mut open).show(ctx, |ui| {
            ui.label("Name of the series");
            ui.text_edit_singleline(&mut name);
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| for id in self.mine() {
                let mut on = pick.contains(&id);
                if ui.checkbox(&mut on, self.name(&id)).changed() {
                    if on { pick.push(id); } else { pick.retain(|x| x != &id); }
                }
            });
            let free = name == old || self.prof()["folders"].get(&name).is_none();
            done = ui.add_enabled(free && !name.trim().is_empty() && !pick.is_empty(), egui::Button::new("Save folder")).clicked();
        });
        if done {
            let n = HUES.len();
            let used: Vec<usize> = self.folders().iter().map(|f| (0..n).find(|i| {
                let (r, g, b) = HUES[*i]; self.hue(Some(f)) == Color32::from_rgb(r, g, b) }).unwrap_or(0)).collect();
            let hue = self.prof()["folder_hues"][&old].as_u64()
                .unwrap_or_else(|| (0..n).min_by_key(|i| used.iter().filter(|u| *u == i).count()).unwrap_or(0) as u64);
            let p = self.prof_mut();
            if !p["folders"].is_object() { p["folders"] = json!({}); }
            if let Some(m) = p["folders"].as_object_mut() {
                m.retain(|k, _| k != &old);
                for v in m.values_mut() { if let Some(a) = v.as_array_mut() { a.retain(|x| !pick.contains(&s(x))); } }
                m.insert(name.clone(), json!(pick));
            }
            p["folder_hues"][&name] = json!(hue);
            if let Some(art) = p["folder_art"].as_object_mut() {
                if let Some(v) = art.get(&old).cloned() { art.retain(|k, _| k != &old); art.insert(name.clone(), v); }
            }
            if let Some(order) = p["folder_order"].as_array_mut() {
                for o in order { if o.as_str() == Some(&old) { *o = json!(name); } }
            }
            self.save();
        } else if open {
            self.editing = Some((old, name, pick));
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Found(r) => { if r.is_empty() { self.status = "No results.".into(); } self.results = r; }
                Msg::Game(id, name, Some(a)) => {
                    let had = self.mine().contains(&id);
                    self.status = format!("{} {name}", if had { "Updated" } else { "Added" });
                    self.add(id, name, a);
                    if !had { self.find.clear(); }
                }
                Msg::Game(_, name, None) => self.status = format!("Could not download {name}"),
                Msg::Redraw => { self.excluded.clear(); self.banner = None; }
                Msg::Progress(p) => self.loading = p,
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.profiles_open { self.profiles_open = false; } else if self.settings_open { self.settings_open = false; } else if self.stats { self.stats = false; } else if self.being { self.being = false; } else if self.importing { self.importing = false; } else if self.adding { self.adding = false; } else if self.editing.take().is_none() && self.game.take().is_none() { self.folder = None; }
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::N)) { self.adding = true; }
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| ui.horizontal(|ui| {
            ui.label(&self.status);
            if let Some((name, part)) = &self.loading {
                ui.add(egui::ProgressBar::new(*part).desired_width(260.0).fill(fx::ORANGE).text(format!("{:.0}%  {name}", part * 100.0)));
            }
        }));
        let width = self.d["settings"]["side_width"].as_f64().unwrap_or(290.0) as f32;
        let side = egui::SidePanel::left("library").resizable(true).default_width(width).width_range(200.0..=700.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| { ui.set_height(48.0); extra::drag_bar(ui); extra::logo(ui); });
                self.sidebar(ui)
            });
        egui::TopBottomPanel::top("top").exact_height(52.0).show(ctx, |ui| { extra::drag_bar(ui); ui.horizontal_centered(|ui| {
            extra::window_buttons(ui, self);
        }); });
        let w = side.response.rect.width().round();
        if (w - width).abs() > 1.0 && !ctx.input(|i| i.pointer.any_down()) {
            self.d["settings"]["side_width"] = json!(w as i64);
            self.save();
        }
        egui::CentralPanel::default().show(ctx, |ui| match self.game.clone() {
            _ if self.stats => self.stats_page(ui),
            _ if self.being => self.being_done(ui),
            Some(id) if self.mine().contains(&id) => self.game_view(ui, id),
            _ => self.home(ui),
        });
        self.profile_window(ctx);
        self.windows(ctx);
        self.import_window(ctx);
        self.notes_window(ctx);
        self.settings_window(ctx);
        extra::resize_edges(ctx);
    }
}

fn icon() -> egui::IconData {
    let img = image::load_from_memory(include_bytes!("../assets/icon.png")).expect("built-in icon").into_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData { rgba: img.into_raw(), width, height }
}

fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1120.0, 740.0]).with_min_inner_size([760.0, 480.0]).with_decorations(false).with_icon(icon()),
        ..Default::default()
    };
    eframe::run_native("allDone", opts, Box::new(|cc| Box::new(App::new(cc))))
}

#[cfg(test)]
mod readd_tests {
    use super::*;
    #[test]
    fn removed_game_comes_back_with_its_list() {
        std::env::set_var("APPDATA", std::env::temp_dir().join("alldone-test"));
        fs::create_dir_all(dir()).unwrap();
        for new in [vec![], vec![json!({"id": "a", "name": "A"})]] {
            let (tx, rx) = mpsc::channel();
            let d = json!({"profile": "p", "profiles": {"p": {"games": {}}},
                           "games": {"1": {"name": "G", "achievements": [{"id": "a", "name": "A"}]}}});
            let mut app = App::blank(d, tx, rx);
            app.add("1".into(), "G".into(), new);
            assert_eq!(app.mine(), vec!["1".to_string()]);
            assert_eq!(app.count(&["1".to_string()]), (0, 1));
        }
    }
}
