//! What the app hides. Ten clicks on the "o" of the name unlock an achievement and the Chrome theme, a famous code another one and Pixel Art,
//! an address typed in the Windows XP theme a third and Vaporwave, and a certain game added to the library a last one and Kosmos.
use super::*;
use egui::{epaint::TextShape, pos2, Align2, Key, Painter, Pos2, Rect, Shape, Stroke};
use std::f32::consts::TAU;

const TAPS: u32 = 10;
/// The code, with the space bar as Start.
const CODE: [Key; 11] = [Key::ArrowUp, Key::ArrowUp, Key::ArrowDown, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::ArrowLeft, Key::ArrowRight, Key::B, Key::A, Key::Space];
/// Every secret: its name in the save, its title, its text and the theme it gives. Only the ones already found are ever shown.
struct Hidden { key: &'static str, name: &'static str, text: &'static str, look: &'static str, credit: &'static str }
const ALL: [Hidden; 4] = [
    Hidden { key: "o", name: "allDone", text: "Found what the name was hiding.", look: "chrome", credit: "odisee" },
    Hidden { key: "code", name: "Old school", text: "Remembered the most famous code in games.", look: "pixel", credit: "odisee and Ambry0n" },
    Hidden { key: "url", name: "Surfing the web", text: "Visited a page that does not exist.", look: "vapor", credit: "odisee" },
    Hidden { key: "kosmora", name: "Stargazer", text: "Added Kosmora to the library.", look: "kosmos",
        credit: "odisee and Pomme, creator of Kosmora, who gave permission to use the style of the game for this theme" },
];
/// The address to type.
const PLACE: &str = "https://www.unlock.me";
/// The game to add.
const GAME: [&str; 2] = ["kosmora", "kosmora.io"];
/// Stands for the secrets' own page where a game would be.
const PAGE: &str = "secret";
#[derive(Default)]
pub struct Secret { address: String, taps: u32, last: Option<f64>, waiting: bool, typed: Vec<Key>, /** The one its window is about. */ pub open: Option<usize> }

/// Up to 1.2.0 the theme and the secrets were shared by every profile. The secrets go to the profile in use, and so does a theme
/// they gave; a theme anyone can choose goes to everyone. True when something moved.
pub fn split_by_profile(d: &mut Value) -> bool {
    let who = s(&d["profile"]);
    let Some(shared) = d["settings"].as_object_mut() else { return false };
    let (look, found) = (shared.remove("look"), shared.remove("secrets"));
    let moved = look.is_some() || found.is_some();
    for p in keys(&d["profiles"]) {
        let to = &mut d["profiles"][&p];
        if let Some(f) = found.as_ref().filter(|_| p == who && to["secrets"].is_null()) { to["secrets"] = f.clone(); }
        if let Some(l) = look.as_ref().filter(|_| to["look"].is_null()) { if offers(to, &s(l)) { to["look"] = l.clone(); } }
    }
    moved
}
fn offers(profile: &Value, look: &str) -> bool { ALL.iter().find(|h| h.look == look).map_or(true, |h| profile["secrets"][h.key].is_number()) }
/// The theme a profile chose, never one it has not unlocked.
pub fn worn(profile: &Value) -> String { Some(s(&profile["look"])).filter(|l| offers(profile, l)).unwrap_or_default() }

fn turned(points: &[(f32, f32)], r: Rect, angle: f32) -> Vec<Pos2> {
    let (sin, cos) = angle.sin_cos();
    points.iter().map(|(x, y)| {
        let d = r.lerp_inside(vec2(x / 560.0, y / 560.0)) - r.center();
        r.center() + vec2(d.x * cos - d.y * sin, d.x * sin + d.y * cos)
    }).collect()
}
pub fn tick(p: &Painter, r: Rect, angle: f32, colour: Color32) {
    // its two arms, because egui only fills shapes without hollows
    let t = icon::TICK;
    for arm in [[t[0], t[1], t[2], t[3]], [t[0], t[3], t[4], t[5]]] { p.add(Shape::convex_polygon(turned(&arm, r, angle), colour, Stroke::NONE)); }
    // their soft edges would leave a seam where they meet
    let seam = turned(&[(230.0, 420.0), (230.0, 310.0)], r, angle);
    p.line_segment([seam[0], seam[1]], Stroke::new(2.0, colour));
}
/// The ticked "o" with its colours swapped: the box is empty and the tick is solid.
fn unlocked(p: &Painter, r: Rect, angle: f32, colour: Color32) {
    let wide = (r.width() / 9.0).max(1.5);
    p.add(Shape::closed_line(turned(&icon::TILE, r.shrink(wide / 2.0), angle), Stroke::new(wide, colour)));
    tick(p, r, angle, colour);
}
/// Line of the sidebar for the secret game: no dragging, and no percentage, which would tell how many are left.
fn line(ui: &mut egui::Ui, text: &str, open: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), theme::TARGET), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, text));
    let hot = theme::glide(ui.ctx(), resp.id.with("hot"), resp.hovered() || resp.has_focus());
    let on = theme::glide(ui.ctx(), resp.id.with("on"), open);
    let (l, p) = (look::look(), ui.painter());
    p.rect_filled(r, if matches!(l.key, "glass" | "chrome" | "kosmos") { theme::corner(ui).min(8.0) } else { 0.0 }, theme::mix(theme::mix(l.row[0], l.row[1], hot), l.row[2], on));

    if pixel::on() && hot.max(on) > 0.5 { pixel::cursor(p, r, 1.0); }
    else { p.rect_filled(Rect::from_min_size(r.left_top() + vec2(0.0, 4.0), vec2(5.0, r.height() - 8.0)), 0.0, l.muted); }
    p.text(r.left_center() + vec2(14.0, 0.0), Align2::LEFT_CENTER, text, theme::brand(14.0), theme::ink());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

impl App {
    fn found(&self, key: &str) -> bool { self.prof()["secrets"][key].is_number() }
    pub fn any_secret(&self) -> bool { !self.secrets().is_empty() }
    /// Themes in the settings: a hidden one only shows up once it is unlocked.
    pub fn offered(&self, look: &str) -> bool { offers(self.prof(), look) }
    /// The ones this profile found, and when.
    fn secrets(&self) -> Vec<(usize, f64)> {
        ALL.iter().enumerate().filter_map(|(i, h)| Some((i, self.prof()["secrets"][h.key].as_f64()?))).collect()
    }
    fn unlock(&mut self, key: &str) {
        self.prof_mut()["secrets"][key] = json!(now());
        self.save();
    }
    /// One key of the code. True for the one that completes it.
    fn press(&mut self, key: Key) -> bool {
        let typed = &mut self.secret.typed;
        typed.push(key);
        if typed.len() > CODE.len() { typed.remove(0); }
        if *typed != CODE { return false; }
        typed.clear();
        if !self.found("code") { self.unlock("code"); }
        self.secret.open = Some(1);
        true
    }
    /// Call it with every game added to the profile, however it came.
    pub fn welcome(&mut self, id: &str) {
        if !GAME.contains(&self.name(id).trim().to_lowercase().as_str()) || self.found("kosmora") { return; }
        self.unlock("kosmora");
        self.secret.open = Some(3);
    }
    /// Only in the Windows XP theme, once its box in Settings is ticked.
    pub fn address_shown(&self) -> bool { look::look().key == "xp" && self.d["settings"]["address_bar"] == true }
    /// Goes to the address in the bar.
    fn browse(&mut self) {
        let page = self.secret.address.trim().trim_end_matches('/').to_lowercase();
        if page.is_empty() { return; }
        if page != PLACE { self.status = "The page cannot be displayed.".into(); return; }
        if !self.found("url") { self.unlock("url"); }
        self.secret.address.clear();
        self.status.clear();
        self.secret.open = Some(2);
    }
    /// Bottom of the Windows XP theme: the status, and an address bar as in its browser.
    pub fn address_bar(&mut self, ui: &mut egui::Ui) {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let go = ui.button("Go").clicked();
            let wide = (ui.available_width() * 0.5).clamp(180.0, 440.0);
            let r = ui.add(theme::field(&mut self.secret.address).hint_text("https://").desired_width(wide));
            if go || (r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))) { self.browse(); }
            ui.label("Address");
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                if let Some((name, part)) = &self.loading { theme::loading(ui, name, *part); }
                ui.add(egui::Label::new(&self.status).truncate(true));
            });
        });
    }
    /// Listens for the code. Call it before anything is drawn.
    pub fn listen(&mut self, ctx: &egui::Context) {
        // keys typed in a text field are not for the app
        if ctx.memory(|m| m.focused()).is_some_and(|id| egui::TextEdit::load_state(ctx, id).is_some()) { return self.secret.typed.clear(); }
        let keys: Vec<Key> = ctx.input(|i| i.events.iter().filter_map(|e| match e {
            egui::Event::Key { key, pressed: true, repeat: false, .. } => Some(*key),
            _ => None,
        }).collect());
        for key in keys {
            // the last key would also press the button that has the focus
            if self.press(key) { ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Key { key: Key::Space, .. }))); }
        }
    }
    pub fn secrets_open(&self) -> bool { self.game.as_deref() == Some(PAGE) && !self.secrets().is_empty() }
    fn open_secrets(&mut self) { (self.game, self.being, self.stats) = (Some(PAGE.into()), false, false); }
    /// SECRET is a game of its own, whose achievements are the secrets found. It says nothing about what is still hidden.
    pub fn secret_row(&mut self, ui: &mut egui::Ui) {
        if !self.any_secret() { return; }
        let open = self.secrets_open() && !self.being && !self.stats;
        if line(ui, "SECRET", open) { self.open_secrets(); }
    }
    fn secrets_found(&self) -> String { format!("{} unlocked", self.secrets().len()) }
    /// The same game in the library.
    pub fn secret_tile(&mut self, ui: &mut egui::Ui) {
        let (whole, resp) = ui.allocate_exact_size(vec2(160.0, 312.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, "SECRET"));
        let lift = theme::glide(ui.ctx(), egui::Id::new("secret-tile"), resp.hovered() || resp.has_focus());
        let whole = whole.translate(vec2(0.0, -5.0 * lift));
        let (l, p) = (look::look(), ui.painter());
        look::cover_shadow(p, whole, lift);
        look::cover_body(p, whole);
        let art = Rect::from_min_size(whole.min, vec2(whole.width(), 236.0));
        medal::cover(p, art, egui::Rounding { nw: l.tile, ne: l.tile, sw: 0.0, se: 0.0 });
        p.text(pos2(whole.left() + 10.0, art.bottom() + 6.0), Align2::LEFT_TOP, "SECRET", theme::brand(13.0), theme::ink());
        p.text(whole.left_bottom() + vec2(10.0, -12.0), Align2::LEFT_BOTTOM, self.secrets_found(), theme::text(13.0), theme::muted_ink());
        p.rect_stroke(whole, l.tile, theme::edge(theme::mix(l.line, l.edge_hot, lift)));
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { self.open_secrets(); }
    }
    pub fn secret_page(&mut self, ui: &mut egui::Ui) {
        if ui.button("← Library").clicked() { self.game = None; }
        theme::card(ui, theme::CARD_GAP, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(96.0, 144.0), Sense::hover());
                medal::cover(ui.painter(), r, theme::corner(ui).into());
                ui.vertical(|ui| {
                    ui.label(theme::title("SECRET", 26.0));
                    ui.label(theme::muted(self.secrets_found()));
                });
            });
        });
        ui.add_space(8.0);
        egui::ScrollArea::vertical().id_source("secrets").auto_shrink([false, false]).show(ui, |ui| {
            for (which, when) in self.secrets() {
                theme::card(ui, theme::ROW_GAP, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                        medal::paint(ui.painter(), r, ALL[which].key);
                        ui.vertical(|ui| {
                            // leaves room for the date
                            ui.set_max_width((ui.available_width() - 120.0).max(100.0));
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(theme::title(ALL[which].name, 14.0));
                            ui.label(theme::muted(ALL[which].text));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(theme::muted(stats::day(when))));
                    });
                });
            }
            theme::list_end(ui);
        });
    }
    /// One click on the "o". True for the one that unlocks it.
    fn tap(&mut self, time: f64) -> bool {
        self.secret.last = Some(time);
        if self.found("o") { self.secret.open = Some(0); return false; }
        self.secret.taps += 1;
        if self.secret.taps < TAPS { return false; }
        self.secret.waiting = true;
        self.unlock("o");
        true
    }
    /// The name, with the ticked "o" its typeface keeps for it, level with the window buttons. Themes only change its colours.
    pub fn logo(&mut self, ui: &mut egui::Ui) {
        let (font, l) = (theme::logo(27.0), look::look());
        let p = ui.painter().with_clip_rect(look::frame(ui.ctx()));
        let y = look::frame(ui.ctx()).top() + 28.0;
        let left = pos2(ui.max_rect().left(), y);
        let write = |text: &str| p.layout_no_wrap(text.into(), font.clone(), l.bar_accent);
        // in Vaporwave the name is in kanji, and the "o" closes it like a Japanese full stop
        let (start, before, end) = match if vapor::on() { vapor::name(&p, left) } else { None } {
            Some(right) => (right, "", ""),
            None => (p.text(left, Align2::LEFT_CENTER, "all", font.clone(), if l.flat { Color32::WHITE } else { l.bar_ink }).right(), "D", "ne"),
        };
        let word = write(&format!("{before}\u{2611}{end}"));
        let at = pos2(start, y - word.size().y / 2.0);
        let glyphs = &word.rows[0].glyphs;
        let (o, after) = (glyphs[before.len()], glyphs.get(before.len() + 1).map_or(0.0, |g| g.pos.x));
        let r = Rect::from_min_size(at + o.pos.to_vec2() + o.uv_rect.offset, o.uv_rect.size);
        if ui.interact(r.expand(4.0), ui.id().with("o"), Sense::click()).clicked() { self.tap(ui.input(|i| i.time)); }

        let (open, opening) = (self.found("o"), self.secret.waiting);
        let k = self.secret.last.map_or(1.0, |t| theme::progress(ui.ctx(), t, if opening { 0.9 } else { 0.45 }));
        if k >= 1.0 && opening { (self.secret.waiting, self.secret.open) = (false, Some(0)); }
        if k >= 1.0 && !open { p.galley(at, word, l.bar_accent); return; }
        p.galley(at, write(before), l.bar_accent);
        p.galley(pos2(at.x + after, at.y), write(end), l.bar_accent);
        // it shakes harder with every click, and spins when it opens
        let force = if open { TAPS } else { self.secret.taps } as f32;
        let angle = if opening { (1.0 - (1.0 - k).powi(3)) * TAU } else { (k * TAU * 2.0).sin() * (1.0 - k) * (0.12 + 0.05 * force) };
        let r = r.translate(vec2(0.0, -5.0 * (k * TAU / 2.0).sin()));
        if open { unlocked(&p, r, angle, l.bar_accent); } else {
            let letter = write("\u{2611}");
            let g = letter.rows[0].glyphs[0];
            let d = (g.pos.to_vec2() + g.uv_rect.offset + g.uv_rect.size / 2.0) * -1.0;
            let (sin, cos) = angle.sin_cos();
            let mut shape = TextShape::new(r.center() + vec2(d.x * cos - d.y * sin, d.x * sin + d.y * cos), letter, l.bar_accent);
            shape.angle = angle;
            p.add(shape);
        }
        if k >= 1.0 { return; }
        // square sparks, a few more each time
        let sparks = if opening { 28 } else { 3 + force as u32 };
        let far = (1.0 - (1.0 - k).powi(3)) * if opening { 46.0 } else { 14.0 + force };
        for i in 0..sparks {
            let (sin, cos) = (i as f32 / sparks as f32 * TAU + force).sin_cos();
            let reach = 9.0 + far * (0.7 + 0.3 * ((i * 7 % 5) as f32 / 4.0));
            let colour = if i % 2 == 0 { l.bar_accent } else { l.bar_ink };
            p.rect_filled(Rect::from_center_size(r.center() + vec2(cos, sin) * reach, vec2(3.0, 3.0)), 0.0, colour.gamma_multiply(1.0 - k));
        }
    }
    pub fn secret_window(&mut self, ctx: &egui::Context) {
        let Some(which) = self.secret.open else { return };
        let Hidden { name, look: theme_key, credit, .. } = ALL[which];
        let label = look::LOOKS.iter().find(|l| l.key == theme_key).map_or("", |l| l.label);
        let (mut open, mut wear, mut close) = (true, false, false);
        theme::window(ctx, "Secret unlocked").id(egui::Id::new("secret")).open(&mut open).default_width(400.0).show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                let (r, _) = ui.allocate_exact_size(vec2(92.0, 92.0), Sense::hover());
                medal::paint(ui.painter(), r, ALL[which].key);
                ui.add_space(8.0);
                ui.label(theme::title(name, 32.0));
                ui.label("You found a secret achievement.");
                ui.label(format!("It comes with a new theme: {label}."));
                ui.add_space(8.0);
                ui.label(theme::title("Thank you for installing allDone!", 17.0));
                ui.label(theme::muted(format!("Credit: {credit}")));
                ui.add_space(8.0);
                if look::look().key == theme_key { close = ui.add(theme::primary("Close")).clicked(); }
                else {
                    wear = ui.add(theme::primary(&format!("Use the {label} theme"))).clicked();
                    close = ui.button("Keep my theme").clicked();
                }
            });
        });
        if wear { self.prof_mut()["look"] = json!(theme_key); self.save(); }
        if !open || close || wear { self.secret.open = None; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app() -> App {
        std::env::set_var("APPDATA", std::env::temp_dir().join("alldone-test"));
        fs::create_dir_all(dir()).unwrap();
        let (tx, rx) = mpsc::channel();
        App::blank(json!({"games": {}, "settings": {}, "profiles": {}}), tx, rx)
    }
    #[test]
    fn ten_clicks_unlock_it_once() {
        let mut app = app();
        app.open_secrets();
        for n in 1..TAPS { assert!(!app.tap(n as f64) && !app.found("o") && !app.secrets_open(), "click {n}"); }
        assert!(app.tap(10.0) && app.found("o") && app.secrets_open() && app.secret.open.is_none());
        // later clicks show the window again
        assert!(!app.tap(20.0) && app.secret.open == Some(0));
        assert!(app.offered("chrome") && !app.offered("pixel") && app.offered("glass"));
    }
    #[test]
    fn the_code_unlocks_its_own_secret() {
        let mut app = app();
        // a wrong start, one arrow too many, then the code
        for key in [Key::ArrowUp, Key::ArrowDown, Key::B, Key::ArrowUp] { assert!(!app.press(key)); }
        for key in &CODE[..10] { assert!(!app.press(*key) && !app.any_secret()); }
        assert!(app.press(Key::Space) && app.secret.open == Some(1));
        assert_eq!(app.secrets().iter().map(|s| s.0).collect::<Vec<_>>(), [1]);
        assert!(app.offered("pixel") && !app.offered("chrome"));
        // the space bar alone does nothing more
        app.secret.open = None;
        assert!(!app.press(Key::Space) && app.secret.open.is_none());
    }
    #[test]
    fn only_the_right_address_unlocks_it() {
        let mut app = app();
        for wrong in ["", "https://", "https://www.unlock.com", "https://www.unlock.me/page"] {
            app.secret.address = wrong.into();
            app.browse();
            assert!(!app.any_secret() && app.secret.open.is_none(), "{wrong}");
        }
        assert_eq!(app.status, "The page cannot be displayed.");
        app.secret.address = " https://www.Unlock.me/ ".into();
        app.browse();
        assert!(app.secret.open == Some(2) && app.offered("vapor") && !app.offered("chrome") && !app.offered("pixel"));
        assert!(app.secret.address.is_empty() && app.status.is_empty());
    }
    #[test]
    fn adding_kosmora_unlocks_it_once() {
        for name in ["Kosmora", " kosmora.IO "] {
            let mut app = app();
            for wrong in ["Kosmo", "Kosmora 2", ""] { app.add("1".into(), wrong.into(), vec![]); }
            assert!(!app.any_secret() && app.secret.open.is_none());
            app.add("2".into(), name.into(), vec![]);
            assert!(app.secret.open == Some(3) && app.offered("kosmos") && !app.offered("vapor"), "{name}");
            // updating the game later says nothing more
            app.secret.open = None;
            app.add("2".into(), name.into(), vec![]);
            assert!(app.secret.open.is_none() && app.secrets().len() == 1);
        }
    }
    #[test]
    fn each_profile_has_its_own_theme_and_secrets() {
        let mut app = app();
        app.d = json!({"games": {}, "settings": {}, "profile": "a", "profiles": {"a": {"games": {}}, "b": {"games": {}}}});
        for n in 1..=TAPS { app.tap(n as f64); }
        app.prof_mut()["look"] = json!("chrome");
        for n in 0..3 { app.press(CODE[n]); }
        app.switch("b".into());
        assert!(!app.any_secret() && !app.offered("chrome") && worn(app.prof()).is_empty());
        // clicks, keys and an unlocking animation do not follow to the other profile
        assert!(app.secret.taps == 0 && app.secret.typed.is_empty() && !app.secret.waiting);
        app.prof_mut()["look"] = json!("xp");
        app.switch("a".into());
        assert!(app.found("o") && worn(app.prof()) == "chrome");
        assert_eq!(worn(&json!({"look": "chrome"})), "");
    }
    #[test]
    fn an_older_save_is_split_by_profile() {
        let old = |look: &str| json!({"settings": {"look": look, "opt": {"glow": true}, "secrets": {"o": 5.0}}, "profile": "a", "profiles": {"a": {"games": {"1": {}}}, "b": {"games": {}}}});
        let mut d = old("chrome");
        assert!(split_by_profile(&mut d));
        assert_eq!(d, json!({"settings": {"opt": {"glow": true}}, "profile": "a", "profiles": {"a": {"games": {"1": {}}, "look": "chrome", "secrets": {"o": 5.0}}, "b": {"games": {}}}}));
        assert!(!split_by_profile(&mut d));
        let mut d = old("xp");
        split_by_profile(&mut d);
        assert_eq!((worn(&d["profiles"]["a"]), worn(&d["profiles"]["b"])), ("xp".into(), "xp".into()));
    }
    /// A theme is put on in the middle of a frame, before egui has its new fonts.
    #[test]
    fn themes_can_change_on_any_page() {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut app = app();
        for h in &ALL { app.unlock(h.key); }
        theme::apply(&ctx);
        let mut frame = |app: &mut App| { let _ = ctx.run(Default::default(), |c| app.draw(c)); };
        for page in 0..4 {
            (app.stats, app.being, app.settings_open) = (page == 1, page == 2, page == 3);
            for from in &look::LOOKS {
                for to in &look::LOOKS {
                    for l in [from, to] {
                        app.prof_mut()["look"] = json!(l.key);
                        for _ in 0..2 { frame(&mut app); }
                    }
                }
            }
        }
    }
    #[test]
    fn the_code_is_not_read_from_text_fields() {
        for (writing, found) in [(true, false), (false, true)] {
            let (ctx, mut app, mut text) = (egui::Context::default(), app(), String::new());
            let mut frame = |events: Vec<egui::Event>| { let _ = ctx.run(egui::RawInput { events, ..Default::default() }, |ctx| {
                app.listen(ctx);
                egui::CentralPanel::default().show(ctx, |ui| { let r = ui.text_edit_singleline(&mut text); if writing { r.request_focus(); } });
            }); };
            frame(vec![]);
            for key in CODE { for pressed in [true, false] { frame(vec![egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() }]); } }
            assert_eq!(app.any_secret(), found);
        }
    }
}
