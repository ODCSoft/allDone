//! Favorite achievements of a profile, picked with a heart and shown on the Stats page.
use super::*;
use egui::{epaint::Mesh, pos2, Align2, Painter, Pos2, Rect, Shape, Stroke};

const TILE: f32 = 64.0;
/// A heart `size` points wide, full or only its outline.
fn heart(p: &Painter, c: Pos2, size: f32, full: bool, colour: Color32) {
    // without the points beside the notch and the tip, whose lines would meet in a spike
    let edge: Vec<Pos2> = (0..28).filter(|i| ![1, 13, 15, 27].contains(i)).map(|i| {
        let t = i as f32 / 28.0 * std::f32::consts::TAU;
        let y = if i == 0 { 6.5 } else { 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos() };
        c + vec2(16.0 * t.sin().powi(3), -y - 2.0) * (size / 32.0)
    }).collect();
    if full {
        let mut m = Mesh::default();
        m.colored_vertex(c, colour);
        for q in &edge { m.colored_vertex(*q, colour); }
        let n = edge.len() as u32;
        for i in 0..n { m.add_triangle(0, 1 + i, 1 + (i + 1) % n); }
        p.add(Shape::mesh(m));
    }
    p.add(Shape::closed_line(edge, Stroke::new(if full { 1.0 } else { 1.4 }, colour)));
}
/// A line of text cut with "…" at `width`.
fn cut(ui: &egui::Ui, at: Pos2, text: String, font: egui::FontId, colour: Color32, width: f32) {
    let mut job = egui::text::LayoutJob::simple_singleline(text, font, colour);
    job.wrap = egui::text::TextWrapping { max_width: width.max(10.0), max_rows: 1, break_anywhere: true, ..Default::default() };
    let g = ui.fonts(|f| f.layout_job(job));
    ui.painter().galley(at, g, colour);
}

impl App {
    pub fn is_favorite(&self, id: &str, aid: &str) -> bool {
        self.prof()["favorites"].as_array().is_some_and(|l| l.iter().any(|f| f[0].as_str() == Some(id) && f[1].as_str() == Some(aid)))
    }
    fn picked(&self) -> Vec<Value> { self.prof()["favorites"].as_array().cloned().unwrap_or_default() }
    fn set_favorite(&mut self, id: &str, aid: &str, on: bool) {
        let mut all = self.picked();
        all.retain(|f| f[0].as_str() != Some(id) || f[1].as_str() != Some(aid));
        if on { all.push(json!([id, aid])); }
        self.prof_mut()["favorites"] = json!(all);
        self.save();
    }
    fn move_first(&mut self, id: &str, aid: &str) {
        let mut all = self.picked();
        all.sort_by_key(|f| f[0].as_str() != Some(id) || f[1].as_str() != Some(aid));
        self.prof_mut()["favorites"] = json!(all);
        self.save();
    }
    /// (game, place in its list) of the favorites, in the order chosen. One that is not unlocked any more waits out of sight.
    fn favorites(&self) -> Vec<(String, usize)> {
        let mine = self.mine();
        self.picked().iter().filter_map(|f| {
            let (id, aid) = (f[0].as_str()?, f[1].as_str()?);
            if !mine.iter().any(|m| m == id) { return None; }
            self.prof()["games"][id]["done"].get(aid)?;
            Some((id.to_string(), self.d["games"][id]["achievements"].as_array()?.iter().position(|a| s(&a["id"]) == aid)?))
        }).collect()
    }
    /// The heart of an achievement, in a box that is already on the page.
    pub fn heart_in(&mut self, ui: &mut egui::Ui, r: Rect, id: &str, aid: &str) {
        let on = self.is_favorite(id, aid);
        let resp = ui.interact(r, egui::Id::new(("heart", ui.id(), id, aid)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, on, "Favorite"));
        let hot = theme::glide(ui.ctx(), resp.id, resp.hovered() || resp.has_focus());
        let red = look::look().hues[2];
        heart(ui.painter(), r.center(), 16.0 + 2.0 * hot, on, if on { red } else { theme::mix(theme::muted_ink(), red, hot) });
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(if on { "Remove from your showcase" } else { "Add to your showcase" });
        if resp.clicked() { self.set_favorite(id, aid, !on); }
    }
    /// What the showcase holds, on the Stats page.
    pub fn showcase(&mut self, ui: &mut egui::Ui) {
        let all = self.favorites();
        if all.is_empty() { ui.label(theme::muted("Show off the achievements you are proud of: click the heart of an unlocked one to put it here.")); }
        let gap = 8.0;
        let across = if ui.available_width() >= 560.0 { 2 } else { 1 };
        let width = ((ui.available_width() - gap * (across - 1) as f32) / across as f32).floor();
        let mut visit = None;
        for (n, row) in all.chunks(across).enumerate() {
            if n > 0 { ui.add_space(gap); }
            let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), TILE), Sense::hover());
            for (i, (id, place)) in row.iter().enumerate() {
                let r = Rect::from_min_size(line.min + vec2((width + gap) * i as f32, 0.0), vec2(width, TILE));
                if self.favorite_tile(ui, r, id, *place) { visit = Some(id.clone()); }
            }
        }
        ui.add_space(if all.is_empty() { 4.0 } else { 10.0 });
        if ui.button("Choose achievements...").clicked() { (self.pile, self.pile_find) = (Some(stats::Pile::Unlocked), String::new()); }
        if let Some(id) = visit {
            self.find.clear();
            (self.stats, self.being, self.filter, self.game) = (false, false, 0, Some(id));
        }
    }
    /// One favorite. True when it is clicked.
    fn favorite_tile(&mut self, ui: &mut egui::Ui, r: Rect, id: &str, place: usize) -> bool {
        let a = self.d["games"][id]["achievements"][place].clone();
        let aid = s(&a["id"]);
        let resp = ui.interact(r, egui::Id::new(("favorite", id, &aid)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, s(&a["name"])));
        let hot = theme::glide(ui.ctx(), resp.id, resp.hovered() || resp.has_focus());
        let (l, round) = (look::look(), theme::corner(ui));
        let edge = rarity::of(&a).filter(|_| self.opt("rarity")).map_or(l.line, rarity::colour);
        if hot > 0.0 { ui.painter().rect_filled(r, round, l.hot.gamma_multiply(0.85 * hot)); }
        ui.painter().rect_stroke(r.shrink(0.5), round, Stroke::new(1.0, edge.gamma_multiply(0.75 + 0.25 * hot)));
        let art = Rect::from_min_size(r.min + vec2(10.0, 10.0), vec2(44.0, 44.0));
        let icon = icon_file(&s(&a["icon"]));
        if icon.exists() { view::paint_icon(ui, &icon, art, 8.0, Color32::WHITE); } else { view::trophy(ui, art, true); }
        let left = art.right() + 12.0;
        let menu = Rect::from_center_size(pos2(r.right() - 22.0, r.center().y), vec2(28.0, 28.0));
        let mut end = menu.left() - 8.0;
        cut(ui, pos2(left, r.top() + 13.0), s(&a["name"]), theme::brand(14.0), theme::ink(), end - left);
        if let Some(n) = rarity::of(&a).filter(|_| self.opt("rarity")) { end = rarity::paint(ui.painter(), pos2(end, r.top() + 42.0), n, 12.0, rarity::colour(n)).left() - 10.0; }
        cut(ui, pos2(left, r.top() + 34.0), self.name(id), theme::text(13.0), theme::muted_ink(), end - left);
        let more = ui.interact(menu, resp.id.with("more"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        more.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, "Arrange"));
        ui.painter().text(menu.center(), Align2::CENTER_CENTER, "⋯", theme::brand(16.0), if more.hovered() { theme::ink() } else { theme::muted_ink() });
        let popup = more.id.with("menu");
        if more.clicked() { ui.memory_mut(|m| m.toggle_popup(popup)); }
        egui::popup::popup_below_widget(ui, popup, &more, |ui| {
            ui.set_min_width(170.0);
            if ui.button("Move first").clicked() { self.move_first(id, &aid); }
            if ui.button("Remove").clicked() { self.set_favorite(id, &aid, false); }
        });
        let desc = s(&a["desc"]);
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let resp = if desc.is_empty() { resp } else { resp.on_hover_text(desc) };
        resp.clicked()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn favorites_belong_to_a_profile_and_stay_unlocked() {
        std::env::set_var("APPDATA", std::env::temp_dir().join("alldone-test"));
        fs::create_dir_all(dir()).unwrap();
        let (tx, rx) = mpsc::channel();
        let mine = json!({"games": {"1": {"done": {"a": 1.0, "b": 1.0}}}});
        let mut app = App::blank(json!({"profile": "p", "profiles": {"p": mine.clone(), "q": mine}, "settings": {},
            "games": {"1": {"name": "G", "achievements": [{"id": "a", "name": "A"}, {"id": "b", "name": "B"}]}}}), tx, rx);
        let places = |app: &App| app.favorites().iter().map(|f| f.1).collect::<Vec<_>>();
        for aid in ["a", "b", "b"] { app.set_favorite("1", aid, true); }
        assert_eq!(places(&app), [0, 1]);
        app.move_first("1", "b");
        assert_eq!(places(&app), [1, 0]);
        // locked again: hidden, not forgotten
        app.prof_mut()["games"]["1"]["done"] = json!({"a": 1.0});
        assert_eq!(places(&app), [0]);
        assert!(app.is_favorite("1", "b"));
        app.set_favorite("1", "a", false);
        assert!(places(&app).is_empty());
        app.d["games"].as_object_mut().unwrap().clear();
        assert!(places(&app).is_empty());
        app.d["profile"] = json!("q");
        assert!(!app.is_favorite("1", "b"));
    }
}