//! Completion glow, iridescent finish and partial franchise colouring.
use super::*;
use egui::{epaint::Mesh, text::LayoutJob, FontId, Rect, Shape, TextFormat};

fn noise(x: f32, y: f32) -> f32 {
    let hash = |i: f32, j: f32| ((i * 127.1 + j * 311.7).sin() * 43758.547).rem_euclid(1.0);
    let (i, j) = (x.floor(), y.floor());
    let ease = |v: f32| v * v * (3.0 - 2.0 * v);
    let (u, v) = (ease(x - i), ease(y - j));
    let top = hash(i, j) + (hash(i + 1.0, j) - hash(i, j)) * u;
    let low = hash(i, j + 1.0) + (hash(i + 1.0, j + 1.0) - hash(i, j + 1.0)) * u;
    top + (low - top) * v
}
/// Oil-film finish that drifts by itself: warped noise picks the colour and the shine.
pub const ORANGE: Color32 = Color32::from_rgb(255, 170, 20);
pub const BLUE: Color32 = Color32::from_rgb(91, 140, 255);
/// Blue means finished, orange means still being completed.
pub fn tone(done: usize, total: usize) -> Color32 { if total > 0 && done == total { BLUE } else { ORANGE } }
/// Colour and strength of the finish at one point.
pub fn shade(p: egui::Vec2, t: f32, warm: bool) -> ([f32; 3], f32) {
    let stops = if warm { [[255.0, 90.0, 0.0], [255.0, 180.0, 0.0], [255.0, 240.0, 90.0], [255.0, 130.0, 0.0], [255.0, 90.0, 0.0]] }
        else { [[20.0, 40.0, 200.0], [0.0, 220.0, 255.0], [245.0, 245.0, 250.0], [170.0, 110.0, 255.0], [20.0, 40.0, 200.0]] };
    let warp = noise(p.x + t * 0.25, p.y - t * 0.18);
    let flow = noise(p.x * 0.8 + warp * 2.0 - t * 0.2, p.y * 0.8 + warp * 2.0);
    let k = (flow * 2.0 + (p.x + p.y) * 0.15 + t * 0.08).rem_euclid(1.0) * 4.0;
    let (i, fr) = ((k as usize).min(3), k.fract());
    let streak = ((p.x + p.y * 0.6 + warp * 3.0) * 2.2 - t * 1.3).sin().max(0.0).powi(5);
    (std::array::from_fn(|n| stops[i][n] + (stops[i + 1][n] - stops[i][n]) * fr), 0.08 + 0.22 * flow * flow + 0.3 * streak)
}
/// Size of one shader "pixel", in points.
pub const PIXEL: f32 = 8.0;
fn block(m: &mut Mesh, r: Rect, colour: Color32) {
    let n = m.vertices.len() as u32;
    for p in [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()] { m.colored_vertex(p, colour); }
    m.add_triangle(n, n + 1, n + 2);
    m.add_triangle(n, n + 2, n + 3);
}
/// Flat squares with hard edges: one colour each, no blending between neighbours.
pub fn iridescent(r: Rect, t: f32, warm: bool) -> Shape {
    let r = r.shrink(1.0);
    let mut m = Mesh::default();
    for y in 0..(r.height() / PIXEL).ceil() as u32 {
        for x in 0..(r.width() / PIXEL).ceil() as u32 {
            let min = r.left_top() + vec2(x as f32, y as f32) * PIXEL;
            let cell = Rect::from_min_size(min, vec2(PIXEL, PIXEL)).intersect(r);
            let (rgb, alpha) = shade((cell.center() - r.left_top()) / 70.0, t, warm);
            block(&mut m, cell, Color32::from_rgb(rgb[0] as u8, rgb[1] as u8, rgb[2] as u8).gamma_multiply(alpha));
        }
    }
    Shape::mesh(m)
}
/// Pixel glow: three rings of squares, with a bright run travelling around them.
pub fn glow(p: &egui::Painter, r: Rect, t: f32) {
    let size = 5.0;
    let pulse = 0.65 + 0.35 * (t * 2.2).sin();
    let mut m = Mesh::default();
    for ring in 0..3 {
        let o = r.expand(size * (ring as f32 + 1.0));
        let (nx, ny) = ((o.width() / size).round() as i32, (o.height() / size).round() as i32);
        let (sx, sy) = (o.width() / nx as f32, o.height() / ny as f32);
        let count = 2 * (nx + ny) - 4;
        let head = (t * 0.35).rem_euclid(1.0) * count as f32;
        for i in 0..count {
            // walk the border clockwise from the top-left square
            let (x, y) = if i < nx { (i, 0) }
                else if i < nx + ny - 1 { (nx - 1, i - nx + 1) }
                else if i < 2 * nx + ny - 2 { (2 * nx + ny - 3 - i, ny - 1) }
                else { (0, count - i) };
            let spark = (1.0 - (head - i as f32).rem_euclid(count as f32) / 14.0).max(0.0);
            let strength = [0.9, 0.45, 0.18][ring] * pulse;
            let base = Color32::from_rgb(60, 140, 255).gamma_multiply(strength);
            let colour = if spark > 0.0 && ring == 0 { Color32::from_rgb(190, 225, 255).gamma_multiply(0.4 + 0.6 * spark) } else { base };
            block(&mut m, Rect::from_min_size(o.left_top() + vec2(x as f32 * sx, y as f32 * sy), vec2(sx, sy)), colour);
        }
    }
    p.add(Shape::mesh(m));
}
fn plain(w: &str) -> String { w.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase() }
/// Which words of a title belong to the franchise name (or its acronym, e.g. GTA).
fn matching(words: &[&str], franchise: &str) -> (usize, usize) {
    let t: Vec<String> = words.iter().map(|w| plain(w)).collect();
    let f: Vec<String> = franchise.split_whitespace().map(plain).filter(|w| !w.is_empty()).collect();
    if f.is_empty() { return (0, 0); }
    if let Some(a) = t.windows(f.len()).position(|w| w == f.as_slice()) { return (a, a + f.len()); }
    let short = plain(franchise);
    for n in 2..=t.len() {
        if t[..n].iter().filter_map(|w| w.chars().next()).collect::<String>() == short { return (0, n); }
    }
    (0, t.iter().zip(&f).take_while(|(a, b)| a == b).count())
}
pub fn title_job(before: &str, title: &str, after: &str, franchise: Option<&str>, hue: Color32, size: f32) -> LayoutJob {
    let white = Color32::from_rgb(241, 242, 245);
    let words: Vec<&str> = title.split_whitespace().collect();
    let (a, b) = franchise.map_or((0, 0), |f| matching(&words, f));
    let mut job = LayoutJob::default();
    let mut add = |text: &str, color| job.append(text, 0.0, TextFormat { font_id: FontId::proportional(size), color, ..Default::default() });
    add(before, white);
    for (i, w) in words.iter().enumerate() {
        add(&format!("{}{w}", if i > 0 { " " } else { "" }), if i >= a && i < b { hue } else { white });
    }
    add(after, white);
    job
}
impl App {
    pub fn title(&self, id: &str, before: &str, size: f32) -> LayoutJob {
        let f = self.franchise(id);
        title_job(before, &self.name(id), "", f.as_deref(), self.hue(f.as_deref()), size)
    }
    pub fn search_box(&mut self, ui: &mut egui::Ui) {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut self.find).hint_text("Search (Ctrl+K)").desired_width(220.0));
            if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::K)) { r.request_focus(); }
        });
    }
    pub fn grinding(&self) -> Option<String> {
        self.prof()["beingDone"].as_str().map(String::from).filter(|i| self.mine().contains(i))
    }
    pub fn set_grinding(&mut self, id: Option<String>) {
        self.prof_mut()["beingDone"] = json!(id);
        self.save();
    }
    pub fn being_done(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("currentGame").size(20.0).color(Color32::from_rgb(91, 140, 255)).strong());
        if let Some(id) = self.grinding() { return self.game_view(ui, id); }
        ui.horizontal(|ui| { ui.label("Choose the game you are grinding to 100%"); self.search_box(ui); });
        let q = self.find.to_lowercase();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| for id in self.mine() {
            let (d, t) = self.count(std::slice::from_ref(&id));
            if (t == 0 || d < t) && self.name(&id).to_lowercase().contains(&q) {
                let job = self.title(&id, "", 16.0);
                if ui.add(egui::Button::new(job).min_size(vec2(ui.available_width(), 32.0))).clicked() {
                    self.find.clear();
                    self.set_grinding(Some(id));
                }
            }
        });
    }
    /// "hello, NAME !" with the name opening the profile window.
    pub fn greeting(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label(RichText::new(" !").size(16.0));
        let name = RichText::new(self.who()).size(16.0).strong().color(Color32::from_rgb(91, 140, 255));
        if ui.add(egui::Button::new(name).frame(false)).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            self.rename_to = self.who();
            self.profiles_open = true;
        }
        ui.label(RichText::new("hello, ").size(16.0));
    }
    fn switch(&mut self, who: String) {
        self.d["profile"] = json!(who);
        (self.game, self.folder, self.undo) = (None, None, None);
        self.being = self.grinding().is_some();
        self.rename_to = self.who();
        self.save();
    }
    pub fn profile_window(&mut self, ctx: &egui::Context) {
        let mut open = self.profiles_open;
        egui::Window::new("Profiles").open(&mut open).show(ctx, |ui| {
            for p in keys(&self.d["profiles"]) {
                if ui.selectable_label(p == self.who(), &p).clicked() { self.switch(p); }
            }
            ui.separator();
            ui.text_edit_singleline(&mut self.rename_to);
            let new = self.rename_to.trim().to_string();
            if ui.button("Rename current profile").clicked() && !new.is_empty() && self.d["profiles"].get(&new).is_none() {
                let old = self.who();
                if let Some(m) = self.d["profiles"].as_object() {
                    let renamed = m.iter().map(|(k, v)| (if *k == old { new.clone() } else { k.clone() }, v.clone())).collect();
                    self.d["profiles"] = Value::Object(renamed);
                    self.switch(new);
                }
            }
            ui.separator();
            ui.text_edit_singleline(&mut self.new_profile);
            let new = self.new_profile.trim().to_string();
            if ui.button("Create profile").clicked() && !new.is_empty() && self.d["profiles"].get(&new).is_none() {
                self.d["profiles"][&new] = json!({"games": {}});
                self.new_profile.clear();
                self.switch(new);
            }
        });
        self.profiles_open = open;
    }
}

#[derive(Default)]
pub struct NewGame { pub other: bool, name: String, lines: String, cover: Option<PathBuf>, json: Vec<Value> }

impl App {
    /// Form for a game that is not on Steam.
    pub fn other_game(&mut self, ui: &mut egui::Ui) {
        ui.label("Game name");
        ui.text_edit_singleline(&mut self.new_game.name);
        ui.label("Achievements, one per line:  Name | requirement (optional)");
        egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
            ui.add(egui::TextEdit::multiline(&mut self.new_game.lines).desired_rows(8).desired_width(f32::INFINITY));
        });
        ui.horizontal(|ui| {
            if ui.button("Choose cover image (optional)").clicked() {
                self.new_game.cover = rfd::FileDialog::new().add_filter("Image", &["png", "jpg", "jpeg"]).pick_file();
            }
            if let Some(n) = self.new_game.cover.as_ref().and_then(|p| p.file_name()) { ui.label(n.to_string_lossy()); }
        });
        if ui.button("Upload achievements JSON").clicked() {
            if let Some(p) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                let stem = p.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                match fs::read_to_string(&p).ok().and_then(|t| extra::parse(&t, &stem)) {
                    Some((name, mut all)) => {
                        extra::load_icons(&mut all, &p, ui.ctx());
                        if self.new_game.name.trim().is_empty() { self.new_game.name = name; }
                        self.new_game.json = all;
                    }
                    None => self.status = "That file has no achievements I can read (see example.json).".into(),
                }
            }
        }
        if !self.new_game.json.is_empty() { ui.label(format!("{} achievements loaded from the file", self.new_game.json.len())); }
        let name = self.new_game.name.trim().to_string();
        if !ui.add_enabled(!name.is_empty(), egui::Button::new("Add game")).clicked() { return; }
        // same name as a saved game: reuse it, so nothing is duplicated or overwritten
        let id = keys(&self.d["games"]).into_iter().find(|i| self.name(i).eq_ignore_ascii_case(&name))
            .unwrap_or_else(|| format!("other-{}", (now() * 1000.0) as u64));
        let mut all = self.d["games"].get(&id).and_then(|g| g["achievements"].as_array().cloned()).unwrap_or_default();
        for line in self.new_game.lines.lines() {
            let (title, desc) = line.split_once('|').unwrap_or((line, ""));
            let title = title.trim();
            if !title.is_empty() && !all.iter().any(|a| s(&a["name"]).eq_ignore_ascii_case(title)) {
                all.push(json!({"id": format!("custom-{title}"), "name": title, "desc": desc.trim(), "icon": ""}));
            }
        }
        extra::merge(&mut all, self.new_game.json.clone());
        if let Some(p) = &self.new_game.cover {
            if let Err(e) = fs::copy(p, cover_file(&id)) { self.status = format!("Cover not copied: {e}"); }
            ui.ctx().forget_all_images();
            self.excluded.remove(&id);
        }
        if all.is_empty() {
            self.d["games"][&id] = json!({"name": name, "achievements": []});
            let g = &mut self.prof_mut()["games"];
            if g.get(&id).is_none() { g[&id] = json!({"done": {}}); }
            self.save();
        } else {
            self.imported(id.clone(), name, all, vec![]);
        }
        self.new_game = NewGame { other: true, ..Default::default() };
        (self.adding, self.being, self.game) = (false, false, Some(id));
    }
}
