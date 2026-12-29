#![windows_subsystem = "windows"]
#![allow(non_snake_case)]
mod extra;
mod fx;
mod glass;
mod icon;
mod link;
mod look;
mod pixel;
mod card;
mod kosmos;
mod medal;
mod rarity;
mod showcase;
mod secret;
mod silver;
mod stats;
mod tags;
mod vapor;
mod theme;
mod view;
mod xbox;
use eframe::egui::{self, vec2, Color32, RichText, Sense};
use serde_json::{json, Map, Value};
use std::{fs, path::PathBuf, sync::mpsc, thread};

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
fn steam_list(id: &str) -> Option<Vec<Value>> {
    let r: Value = ureq::get("https://api.steampowered.com/IPlayerService/GetGameAchievements/v1/")
        .query("appid", id).query("language", "english").call().ok()?.into_json().ok()?;
    Some(r["response"]["achievements"].as_array().cloned().unwrap_or_default())
}
fn steam_percent(a: &Value) -> Option<f64> { a["player_percent_unlocked"].as_f64().or_else(|| s(&a["player_percent_unlocked"]).parse().ok()) }
fn fetch(id: &str, step: &dyn Fn(f32)) -> Option<Vec<Value>> {
    let items = steam_list(id)?;
    Some(items.iter().enumerate().map(|(n, a)| {
        step(n as f32 / items.len() as f32);
        let icon = format!("https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps/{id}/{}", s(&a["icon"]));
        download(&icon, icon_file(&icon));
        json!({"id": a["internal_name"], "name": a["localized_name"], "desc": a["localized_desc"],
               "icon": icon, "percent": steam_percent(a), "hidden": a["hidden"]})
    }).collect())
}

enum Msg { Progress(Option<(String, f32)>), Found(Vec<(String, String)>), Game(String, String, Option<Vec<Value>>), Link(Option<String>, Result<link::Found, String>), FindRarity(String), Rarity(String, std::collections::HashMap<String, f64>, bool), Redraw }

/// Something that waits for the user to say yes.
enum Confirm { Game(String), Folder(String), Imported(String) }

struct App {
    d: Value, tx: mpsc::Sender<Msg>, rx: mpsc::Receiver<Msg>,
    tab: usize, game: Option<String>, folder: Option<String>, find: String,
    adding: bool, term: String, results: Vec<(String, String)>, basket: Vec<(String, String)>,
    editing: Option<(String, String, Vec<String>)>, // old name, new name, games
    importing: bool, new_game: fx::NewGame, link: link::Link, drag_y: f32, being: bool, stats: bool, settings_open: bool, excluded: std::collections::HashMap<String, egui::TextureHandle>, notes: Option<String>, loading: Option<(String, f32)>, profiles_open: bool, rename_to: String,
    filter: usize, undo: Option<(String, String, Vec<String>)>, confirm: Option<Confirm>, new_profile: String, status: String,
    secret: secret::Secret, card: Option<card::Card>, pile: Option<stats::Pile>, pile_find: String, year: Option<i64>, // None: the last 12 months
}

impl App {
    fn blank(d: Value, tx: mpsc::Sender<Msg>, rx: mpsc::Receiver<Msg>) -> Self {
        App { d, tx, rx, tab: 0, game: None, folder: None, find: String::new(), adding: false, term: String::new(),
              results: vec![], basket: vec![], editing: None, filter: 0, undo: None, confirm: None,
              new_profile: String::new(), status: String::new(), importing: false, new_game: Default::default(), link: Default::default(), drag_y: 0.0, being: false, stats: false, settings_open: false, excluded: Default::default(), notes: None, loading: None, profiles_open: false, rename_to: String::new(), secret: Default::default(), card: None, pile: None, pile_find: String::new(), year: None }
    }
    fn new(cc: &eframe::CreationContext) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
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
        let moved = secret::split_by_profile(&mut d);
        glass::prepare(cc);
        look::choose(&cc.egui_ctx, &secret::worn(&d["profiles"][s(&d["profile"])]));
        let (tx, rx) = mpsc::channel();
        let owned: Vec<String> = keys(&d["games"]).into_iter().filter(|i| keys(&d["profiles"]).iter().any(|p| d["profiles"][p]["games"].get(i).is_some())).collect();
        let (ids, t, ctx) = (owned, tx.clone(), cc.egui_ctx.clone());
        thread::spawn(move || for id in ids.into_iter().filter(|i| i.parse::<u64>().is_ok()) {
            if !cover_file(&id).exists() { cover(&id); let _ = t.send(Msg::Redraw); ctx.request_repaint(); }
        });
        let being = d["profiles"][s(&d["profile"])]["beingDone"].is_string();
        let mut app = App::blank(d, tx, rx);
        if moved { app.save(); }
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
        let hues = &look::look().hues;
        f.map_or(theme::ink(), |f| hues[self.hue_index(f) % hues.len()])
    }
    fn hue_index(&self, f: &str) -> usize {
        self.prof()["folder_hues"][f].as_u64().map(|n| n as usize)
            .unwrap_or_else(|| keys(&self.prof()["folders"]).iter().position(|k| k == f).unwrap_or(0))
    }
    /// Impossible achievements are left out of every number, unless the settings ask for true completion.
    fn counted(&self, a: &Value) -> bool { !(tags::has(a, "impossible") && self.opt("impossible")) }
    fn count(&self, ids: &[String]) -> (usize, usize) {
        ids.iter().fold((0, 0), |(d, t), i| {
            let done = &self.prof()["games"][i.as_str()]["done"];
            let a: Vec<_> = self.d["games"][i.as_str()]["achievements"].as_array().into_iter().flatten().filter(|a| self.counted(a)).collect();
            (d + a.iter().filter(|x| done.get(s(&x["id"])).is_some()).count(), t + a.len())
        })
    }
    fn add(&mut self, id: String, name: String, new: Vec<Value>) {
        let old = self.d["games"][&id]["achievements"].as_array().cloned().unwrap_or_default();
        let mut all = new;
        if all.is_empty() { all = old.clone(); }
        for a in old {
            let aid = s(&a["id"]);
            // tags were put by hand, so a fresh list does not know them
            if let Some(n) = all.iter_mut().find(|n| s(&n["id"]) == aid || s(&n["name"]) == s(&a["name"])) {
                if n["tags"].is_null() && !a["tags"].is_null() { n["tags"] = a["tags"].clone(); }
            }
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
        self.welcome(&id);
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
    /// One line of the sidebar. `fold` is how far a franchise is open, None for a game.
    fn row(&mut self, ui: &mut egui::Ui, group: &str, key: &str, mut job: egui::text::LayoutJob, fold: Option<f32>) -> bool {
        let ids = if group == "#" { self.members(key) } else { vec![key.to_string()] };
        let (d, t) = self.count(&ids);
        let mark = job.sections.iter().map(|x| x.format.color).find(|c| *c != theme::ink()).unwrap_or(theme::line());
        let text = job.text.clone();
        let held = egui::DragAndDrop::payload::<(String, String, String)>(ui.ctx());
        let source = held.as_ref().is_some_and(|p| p.0 == group && p.1 == key);
        if source { for x in &mut job.sections { x.format.color = x.format.color.gamma_multiply(0.3); } }
        // long titles end in "…" instead of running under the percentage
        let indent = if group == "#" || group.is_empty() { 0.0 } else { 20.0 }; // game inside a franchise
        let before = if fold.is_some() { 30.0 } else { 14.0 };
        job.wrap = egui::text::TextWrapping { max_width: ui.available_width() - 62.0 - indent - before, max_rows: 1, break_anywhere: true, ..Default::default() };
        let text_line = ui.fonts(|f| f.layout_job(job));
        let (mut rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), theme::TARGET), Sense::click_and_drag());
        rect.min.x += indent;
        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, &text));
        let open = group != "#" && !self.being && !self.stats && self.game.as_deref() == Some(key);
        let id = egui::Id::new(("row", group, key));
        let hot = theme::glide(ui.ctx(), id.with("hot"), r.hovered() || r.has_focus());
        let on = theme::glide(ui.ctx(), id.with("on"), open);
        let look = look::look();
        let round = if matches!(look.key, "glass" | "chrome" | "kosmos") { theme::corner(ui).min(8.0) } else { 0.0 };
        ui.painter().rect_filled(rect, round, theme::mix(theme::mix(look.row[0], look.row[1], hot), look.row[2], on));
        // the game being played shimmers; a closed franchise does it for the game it hides
        if let Some(playing) = self.grinding().filter(|g| ids.contains(g) && self.opt("shine") && ui.is_rect_visible(rect)) {
            let (d, t) = self.count(&[playing]);
            let time = ui.input(|i| i.time) as f32;
            let under_way = t == 0 || d < t;
            ui.painter().add(fx::shimmer(rect, time, under_way, if silver::on() { 1.0 } else { 0.6 } * (1.0 - fold.unwrap_or(0.0))));
            if ui.input(|i| i.focused) { ui.ctx().request_repaint_after(std::time::Duration::from_millis(50)); }
        }
        if let Some(k) = fold {
            // the arrow turns from right to down
            let (sin, cos) = (k * std::f32::consts::FRAC_PI_2).sin_cos();
            let tip = |x: f32, y: f32| rect.left_center() + vec2(18.0 + x * cos - y * sin, x * sin + y * cos);
            ui.painter().add(egui::Shape::line(vec![tip(-2.5, -4.5), tip(2.5, 0.0), tip(-2.5, 4.5)], egui::Stroke::new(1.8f32, theme::ink())));
        }
        ui.painter().galley(egui::pos2(rect.left() + before, rect.center().y - text_line.size().y / 2.0), text_line, theme::ink());
        if ui.is_rect_visible(r.rect) {
            if pixel::on() && hot.max(on) > 0.5 { pixel::cursor(ui.painter(), rect, 1.0); }
            else { ui.painter().rect_filled(egui::Rect::from_min_size(rect.left_top() + vec2(0.0, 4.0), vec2(5.0, r.rect.height() - 8.0)), 0.0, mark); }
            let right = view::percent(d, t);
            let ink = if d > 0 { fx::tone(d, t) } else { theme::muted_ink() };
            ui.painter().text(r.rect.right_center() - vec2(6.0, 0.0), egui::Align2::RIGHT_CENTER, right, theme::brand(12.0), ink);
        }
        r.dnd_set_drag_payload((group.to_string(), key.to_string(), text.trim().to_string()));
        if source { self.drag_y = r.rect.center().y; }
        if let Some(p) = r.dnd_hover_payload::<(String, String, String)>() {
            if p.0 == group && p.1 != key {
                // the line shows exactly where the item will land
                let y = if self.drag_y < r.rect.center().y { r.rect.bottom() + 1.0 } else { r.rect.top() - 1.0 };
                let accent = look.fills[1];
                ui.painter().rect_filled(r.rect, round, accent.gamma_multiply(0.15));
                ui.painter().hline(r.rect.x_range(), y, egui::Stroke::new(2.0, accent));
            }
        }
        if let Some(p) = r.dnd_release_payload::<(String, String, String)>() {
            if p.0 == group { self.reorder(group, &p.1, key); }
        }
        r.on_hover_cursor(egui::CursorIcon::Grab).clicked()
    }
    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.y = 2.0;
        let library = !self.being && !self.stats && self.game.is_none();
        if theme::action(ui, "home", "Library", library, true).clicked() { self.game = None; self.folder = None; self.being = false; self.stats = false; }
        if theme::action(ui, "star", "Now playing", self.being && !self.stats, true).clicked() { self.being = true; self.stats = false; }
        if theme::action(ui, "chart", "Stats", self.stats, true).clicked() { self.stats = true; }
        if theme::action(ui, "gear", "Settings", self.settings_open, true).clicked() { self.settings_open = !self.settings_open; }
        ui.add_space(10.0);
        // the list leaves room for the button under it
        let room = (ui.available_height() - 40.0 - 16.0).max(40.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).max_height(room).show(ui, |ui| {
            let mut used = vec![];
            if let Some(p) = egui::DragAndDrop::payload::<(String, String, String)>(ui.ctx()) {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                if let Some(at) = ui.ctx().pointer_interact_pos() {
                    egui::Area::new(egui::Id::new("ghost")).order(egui::Order::Tooltip).interactable(false)
                        .fixed_pos(at + vec2(14.0, 6.0)).show(ui.ctx(), |ui| egui::Frame::popup(ui.style())
                            .show(ui, |ui| ui.add(egui::Label::new(RichText::new(&p.2).color(theme::ink())).wrap(false))));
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
                let k = theme::glide(ui.ctx(), open.with("fold"), shown);
                if self.row(ui, "#", &f, fx::title_job("", &f, "", Some(&f), col, 14.0), Some(k)) {
                    shown = !shown;
                    ui.data_mut(|m| m.insert_temp(open, shown));
                }
                if k > 0.0 && !ids.is_empty() {
                    // the games slide out from under their franchise and push the rest down
                    let full = vec2(ui.available_width(), ids.len() as f32 * (theme::TARGET + 2.0) - 2.0);
                    let (area, _) = ui.allocate_exact_size(vec2(full.x, full.y * k), Sense::hover());
                    let place = egui::Rect::from_min_size(area.min - vec2(0.0, 16.0 * (1.0 - k)), full);
                    let mut inner = ui.child_ui_with_id_source(place, *ui.layout(), ("fold", &f));
                    inner.set_clip_rect(area.expand2(vec2(0.0, 2.0)).intersect(ui.clip_rect()));
                    inner.set_opacity(k);
                    for id in &ids {
                        let job = self.title(id, "", 14.0);
                        if self.row(&mut inner, &f, id, job, None) { self.game = Some(id.clone()); self.being = false; self.stats = false; }
                    }
                }
                used.extend(ids);
            }
            for id in self.mine() {
                if used.contains(&id) { continue; }
                let job = self.title(&id, "", 14.0);
                if self.row(ui, "", &id, job, None) { self.game = Some(id); self.being = false; self.stats = false; }
            }
            self.secret_row(ui);
        });
        ui.add_space(6.0);
        if ui.add(theme::primary("+ Add games").min_size(vec2(ui.available_width(), 40.0))).on_hover_text("Ctrl+N").clicked() { self.adding = true; }
    }
    fn home(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        let (d, t) = self.count(&self.mine());
        ui.horizontal(|ui| {
            ui.label(theme::title("Library", 30.0));
            ui.add_space(8.0);
            ui.label(theme::muted(format!("{} complete   ·   {d} of {t} achievements", view::percent(d, t))));
        });
        ui.horizontal(|ui| {
            for (i, t) in ["All games", "Franchises", "Completed"].iter().enumerate() {
                if ui.add(egui::SelectableLabel::new(self.tab == i, *t)).clicked() { self.tab = i; self.folder = None; }
            }
            if self.tab == 1 && ui.button("+ Franchise folder").clicked() { self.editing = Some(Default::default()); }
            self.search_box(ui);
        });
        ui.add_space(4.0);
        theme::appear(ui, "grid", &format!("{} {:?}", self.tab, self.folder));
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
                if ui.button("← Franchises").clicked() { self.folder = None; }
                ui.heading(&f);
                ui.menu_button("Edit", |ui| self.folder_menu(ui, &f));
            });
        }
        let secret = self.tab == 0 && self.folder.is_none() && self.any_secret() && "secret".contains(&q);
        if items.is_empty() && !secret {
            if !q.is_empty() {
                theme::empty(ui, "Nothing found", "No title matches your search.");
                if ui.button("Clear search").clicked() { self.find.clear(); }
            } else if folders {
                theme::empty(ui, "No franchises yet", "Group the games of a series to follow them together.");
                if ui.add(theme::primary("+ Franchise folder")).clicked() { self.editing = Some(Default::default()); }
            } else if self.tab == 2 {
                theme::empty(ui, "Nothing completed yet", "Games you finish to 100% show up here.");
            } else {
                theme::empty(ui, "Your library is empty", "Add a game to start tracking its achievements.");
                if ui.add(theme::primary("+ Add games")).clicked() { self.adding = true; }
            }
            return;
        }
        egui::ScrollArea::vertical().id_source(("library", self.tab, &self.folder)).auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::none().inner_margin(12.0).show(ui, |ui| ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(18.0, 18.0);
                for key in &items { self.tile(ui, key, folders); }
                if secret { self.secret_tile(ui); }
            }));
            theme::list_end(ui);
        });
    }
    fn windows(&mut self, ctx: &egui::Context) {
        let mut open = self.adding;
        theme::window(ctx, "Add games").open(&mut open).default_width(460.0).show(ctx, |ui| {
            self.platform_tabs(ui);
            if let Some((name, part)) = &self.loading {
                theme::loading(ui, name, *part);
            }
            if self.link.source != 0 {
                let room = ctx.screen_rect().height() - 190.0;
                egui::ScrollArea::vertical().id_source("add-other").max_height(room).show(ui, |ui| self.other_game(ui));
                return;
            }
            ui.horizontal(|ui| {
                let r = ui.add(theme::field(&mut self.term).hint_text("Search the Steam store").desired_width(320.0));
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (ui.button("Search").clicked() || enter) && !self.term.trim().is_empty() {
                    let (term, tx, c) = (self.term.clone(), self.tx.clone(), ctx.clone());
                    self.status = "Searching Steam...".into();
                    thread::spawn(move || { let _ = tx.send(Msg::Found(search(&term))); c.request_repaint(); });
                }
            });
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| for g in self.results.clone() {
                let mut on = self.basket.contains(&g);
                if ui.checkbox(&mut on, g.1.as_str()).changed() {
                    if on { self.basket.push(g); } else { self.basket.retain(|x| x != &g); }
                }
            });
            let label = match self.basket.len() { 0 => "Select games to add".into(), 1 => "Add 1 game".into(), n => format!("Add {n} games") };
            if ui.add_enabled(!self.basket.is_empty(), theme::primary(&label)).clicked() {
                let games = std::mem::take(&mut self.basket);
                self.start_download(games, ctx.clone());
            }
        });
        self.adding &= open;
        let Some((old, mut name, mut pick)) = self.editing.take() else { return };
        let (mut open, mut done) = (true, false);
        theme::window(ctx, "Franchise folder").open(&mut open).default_width(380.0).show(ctx, |ui| {
            ui.label("Name of the series");
            ui.add(theme::field(&mut name).desired_width(f32::INFINITY));
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| for id in self.mine() {
                let mut on = pick.contains(&id);
                if ui.checkbox(&mut on, self.name(&id)).changed() {
                    if on { pick.push(id); } else { pick.retain(|x| x != &id); }
                }
            });
            let free = name == old || self.prof()["folders"].get(&name).is_none();
            done = ui.add_enabled(free && !name.trim().is_empty() && !pick.is_empty(), theme::primary("Save folder")).clicked();
        });
        if done {
            let n = look::look().hues.len();
            let used: Vec<usize> = self.folders().iter().map(|f| self.hue_index(f) % n).collect();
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
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) { self.draw(ctx); }
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] { if matches!(look::look().key, "glass" | "chrome") { [0.0; 4] } else { look::look().bg.to_normalized_gamma_f32() } }
}

impl App {
    fn draw(&mut self, ctx: &egui::Context) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Found(r) => { self.status = if r.is_empty() { "No Steam game found. Try another spelling.".into() } else { format!("{} games found", r.len()) }; self.results = r; }
                Msg::Game(id, name, Some(a)) => {
                    let had = self.mine().contains(&id);
                    self.status = format!("{} {name}", if had { "Updated" } else { "Added" });
                    self.add(id, name, a);
                    if !had { self.find.clear(); }
                }
                Msg::Game(_, name, None) => self.status = format!("Could not download {name}"),
                Msg::Link(game, found) => self.linked(game, found),
                Msg::FindRarity(id) => self.find_rarity(ctx, &id, false),
                Msg::Rarity(id, found, asked) => self.rarity_found(&id, &found, asked),
                Msg::Redraw => self.excluded.clear(),
                Msg::Progress(p) => self.loading = p,
            }
        }
        // finished covers are kept in the colours of the theme
        if look::choose(ctx, &secret::worn(self.prof())) { self.excluded.clear(); }
        theme::set_motion(ctx, self.opt("motion"));
        self.listen(ctx);
        look::backdrop(ctx);
        look::leave_room(ctx);
        let lines = look::look().flat;

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.confirm.take().is_some() {} else if self.secret.open.take().is_some() {} else if self.card.take().is_some() {} else if self.pile.take().is_some() {} else if self.link.close() {} else if self.profiles_open { self.profiles_open = false; } else if self.settings_open { self.settings_open = false; } else if self.stats { self.stats = false; } else if self.being { self.being = false; } else if self.importing { self.importing = false; } else if self.adding { self.adding = false; } else if self.editing.take().is_none() && self.game.take().is_none() { self.folder = None; }
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::N)) { self.adding = true; }
        let status = egui::TopBottomPanel::bottom("status").show_separator_line(lines);
        if self.address_shown() {
            status.exact_height(42.0).show(ctx, |ui| { look::status_bar(ui); self.address_bar(ui); });
        } else {
            status.show(ctx, |ui| ui.horizontal(|ui| {
                look::status_bar(ui);
                ui.label(&self.status);
                if let Some((name, part)) = &self.loading {
                    theme::loading(ui, name, *part);
                }
            }));
        }
        let width = self.d["settings"]["side_width"].as_f64().unwrap_or(280.0) as f32;
        let side = egui::SidePanel::left("library").show_separator_line(lines).resizable(true).default_width(width).width_range(200.0..=700.0)
            .show(ctx, |ui| {
                look::sidebar(ui);
                theme::set_corner(ui, look::in_sidebar());
                ui.horizontal(|ui| { ui.set_height(48.0); extra::drag_bar(ui); self.logo(ui); });
                self.sidebar(ui)
            });
        egui::TopBottomPanel::top("top").show_separator_line(lines).exact_height(52.0).show(ctx, |ui| { look::title_bar(ui); extra::drag_bar(ui); ui.horizontal_centered(|ui| {
            extra::window_buttons(ui, self);
        }); });
        let w = side.response.rect.width().round();
        if (w - width).abs() > 1.0 && !ctx.input(|i| i.pointer.any_down()) {
            self.d["settings"]["side_width"] = json!(w as i64);
            self.save();
        }
        let mut page = egui::Frame::central_panel(&ctx.style());
        if !lines { page.inner_margin.bottom = 0.0; } // the page runs under the status bar
        egui::CentralPanel::default().frame(page).show(ctx, |ui| {
            if !lines {
                let mut seen = ui.clip_rect();
                seen.max.y = ui.max_rect().bottom();
                ui.set_clip_rect(seen);
            }
            let game = self.game.clone().filter(|id| self.mine().contains(id));
            let page = if self.stats { "stats" } else if self.being { "playing" } else if self.secrets_open() { "secret page" } else { game.as_deref().unwrap_or("library") };
            theme::appear(ui, "page", page);
            match game {
                _ if self.stats => self.stats_page(ui),
                _ if self.being => self.being_done(ui),
                _ if self.secrets_open() => self.secret_page(ui),
                Some(id) => self.game_view(ui, id),
                None => self.home(ui),
            }
            look::page_end(ui);
        });
        self.profile_window(ctx);
        self.windows(ctx);
        self.import_window(ctx);
        self.link_window(ctx);
        self.notes_window(ctx);
        self.settings_window(ctx);
        self.pile_window(ctx);
        self.secret_window(ctx);
        self.confirm_window(ctx);
        self.card_window(ctx);

        theme::raise_windows(ctx);
        look::finish(ctx);
        look::rim(ctx);
        extra::resize_edges(ctx);
    }
}

fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1120.0, 740.0]).with_min_inner_size([760.0, 480.0]).with_decorations(false).with_transparent(true).with_icon(egui::IconData::default()) /* the theme sets it, see icon.rs */,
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
