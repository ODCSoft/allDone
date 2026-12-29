//! What to know before going for an achievement. Tags belong to the game, so every profile sees them, and they travel in exported lists.
use super::*;

/// Saved name, label, and what it means.
const ALL: [(&str, &str, &str); 3] = [
    ("missable", "Missable", "Can be missed for good in a playthrough"),
    ("online", "Online", "Needs an internet connection or other players"),
    ("impossible", "Impossible", "Cannot be unlocked any more"),
];

pub fn has(a: &Value, tag: &str) -> bool { a["tags"].as_array().is_some_and(|t| t.iter().any(|t| t.as_str() == Some(tag))) }
pub fn any(a: &Value) -> bool { ALL.iter().any(|t| has(a, t.0)) }
/// The tags of a JSON file, one or a list, and how many are unknown.
pub fn read(v: &Value) -> (Vec<&'static str>, usize) {
    let given: Vec<String> = v.as_str().map(|t| vec![t.to_string()]).unwrap_or_else(|| list(v)).iter().map(|t| t.trim().to_lowercase()).collect();
    let known: Vec<_> = ALL.iter().map(|t| t.0).filter(|t| given.iter().any(|g| g == t)).collect();
    (known, given.iter().filter(|g| !ALL.iter().any(|t| t.0 == g.as_str())).count())
}
/// Small outlined labels, next to the name of an achievement.
pub fn chips(ui: &mut egui::Ui, a: &Value) {
    let l = look::look();
    for (tag, label, hint) in ALL.iter().filter(|t| has(a, t.0)) {
        let colour = match *tag { "missable" => l.hues[0], "online" => l.hues[3], _ => l.muted };
        let g = ui.painter().layout_no_wrap(label.to_string(), theme::brand(11.0), colour);
        // as tall as the line it is on, so they share their middle
        let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 12.0, ui.spacing().interact_size.y), Sense::hover());
        let r = r.shrink2(vec2(0.0, ((r.height() - g.size().y) / 2.0 - 1.0).max(0.0)));
        ui.painter().rect_stroke(r.shrink(0.5), theme::corner(ui).min(r.height() / 2.0), egui::Stroke::new(1.0, colour));
        ui.painter().galley(r.center() - g.size() / 2.0, g, colour);
        resp.on_hover_text(*hint);
    }
}

impl App {
    pub fn tag_boxes(&mut self, ui: &mut egui::Ui, id: &str, a: &Value) {
        for (tag, label, hint) in ALL {
            let mut on = has(a, tag);
            if ui.checkbox(&mut on, label).on_hover_text(hint).changed() { self.set_tag(id, &s(&a["id"]), tag, on); }
        }
    }
    fn set_tag(&mut self, id: &str, achievement: &str, tag: &str, on: bool) {
        let Some(a) = self.d["games"][id]["achievements"].as_array_mut().and_then(|l| l.iter_mut().find(|a| s(&a["id"]) == achievement)) else { return };
        let now: Vec<_> = ALL.iter().map(|t| t.0).filter(|t| if *t == tag { on } else { has(a, t) }).collect();
        a["tags"] = json!(now);
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn impossible_ones_do_not_count() {
        std::env::set_var("APPDATA", std::env::temp_dir().join("alldone-test"));
        fs::create_dir_all(dir()).unwrap();
        let (tx, rx) = mpsc::channel();
        let list = || ["a", "b", "c"].map(|i| json!({"id": i, "name": i, "percent": 5.0})).to_vec();
        let mut app = App::blank(json!({"games": {}, "settings": {}, "profile": "p", "profiles": {"p": {"games": {}}}}), tx, rx);
        app.add("1".into(), "G".into(), list());
        app.prof_mut()["games"]["1"]["done"] = json!({"a": 1.0, "b": 1.0});
        let ids = ["1".to_string()];
        app.set_tag("1", "c", "impossible", true);
        app.set_tag("1", "c", "online", true);
        assert_eq!((app.count(&ids), app.finished("1")), ((2, 2), true));
        // one that was unlocked leaves both numbers, and comes back with its tick
        app.set_tag("1", "a", "impossible", true);
        assert_eq!(app.count(&ids), (1, 1));
        // a new list from Steam keeps the tags
        app.add("1".into(), "G".into(), list());
        assert_eq!(app.count(&ids), (1, 1));
        app.set_tag("1", "a", "impossible", false);
        assert_eq!(app.count(&ids), (2, 2));
        app.d["settings"]["opt"]["impossible"] = json!(false);
        assert_eq!((app.count(&ids), app.finished("1")), ((2, 3), false));
    }
}