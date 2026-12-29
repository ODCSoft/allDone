//! Achievement import: Xbox search, web link (TrueAchievements, TrueTrophies, Steam) or JSON file.
use super::*;
use std::{io::Read, time::Duration};

/// What a source gave: `note` is shown to the user, `cover` is used when the game has none.
#[derive(Debug, Default)]
pub struct Found { pub name: String, pub all: Vec<Value>, pub note: String, pub cover: Option<Vec<u8>> }
const HELP: &str = "Use a game page from TrueTrophies or Steam.";

/// Tabs of the import windows; `Link::source` is the chosen one.
const PLATFORMS: [&str; 4] = ["Steam", "Xbox", "PlayStation", "Other"];

#[derive(Default)]
pub struct Link { url: String, xbox: String, pub source: usize, busy: bool, error: String, game: Option<String> }

#[derive(Debug, PartialEq)]
enum Site { Steam(String), True { site: &'static str, page: String } }

fn site(link: &str) -> Option<Site> {
    let link = link.trim();
    let link = link.strip_prefix("https://").or_else(|| link.strip_prefix("http://")).unwrap_or(link);
    let mut parts = link.split(['?', '#']).next()?.split('/').filter(|p| !p.is_empty());
    let host = parts.next()?.to_lowercase();
    let (kind, name) = (parts.next()?, parts.next()?);
    let (site, list) = match host.strip_prefix("www.").unwrap_or(&host) {
        "steamcommunity.com" | "store.steampowered.com" => {
            return (["app", "stats"].contains(&kind) && name.parse::<u64>().is_ok()).then(|| Site::Steam(name.into()));
        }
        "trueachievements.com" => ("TrueAchievements", "achievements"),
        "truetrophies.com" => ("TrueTrophies", "trophies"),
        _ => return None,
    };
    // any tab of the game (news, forum...) leads to its list
    (kind == "game").then(|| Site::True { site, page: format!("https://www.{}.com/game/{name}/{list}", site.to_lowercase()) })
}
pub fn get(url: &str, site: &str) -> Result<ureq::Response, String> {
    ureq::get(url).timeout(Duration::from_secs(30)).call().map_err(|e| match e {
        ureq::Error::Status(404, _) => format!("{site} has no page at that link."),
        ureq::Error::Status(403 | 429 | 503, _) => format!("{site} is blocking apps from reading this page. Try the Xbox search, or the game's TrueTrophies or Steam page."),
        ureq::Error::Status(code, _) => format!("{site} answered with error {code}."),
        ureq::Error::Transport(_) => format!("Could not reach {site}. Check your connection."),
    })
}
fn between<'a>(t: &'a str, from: &str, to: &str) -> Option<&'a str> { t.split_once(from)?.1.split_once(to).map(|x| x.0) }
/// Readable text of a piece of HTML: no tags, entities decoded, spaces tidied.
fn text(html: &str) -> String {
    let mut out = String::new();
    for (i, part) in html.split('<').enumerate() {
        out.push_str(if i == 0 { part } else { part.split_once('>').map_or("", |x| x.1) });
    }
    decode(&out)
}
/// Replaces codes like &amp; and tidies spaces.
pub fn decode(t: &str) -> String {
    let mut parts = t.split('&');
    let mut clean = parts.next().unwrap_or("").to_string();
    for p in parts {
        let known = p.split_once(';').and_then(|(name, rest)| {
            let c = match name {
                "amp" => '&', "quot" => '"', "apos" => '\'', "lt" => '<', "gt" => '>', "nbsp" => ' ',
                _ => {
                    let n = name.strip_prefix('#')?;
                    let code = match n.strip_prefix(['x', 'X']) { Some(h) => u32::from_str_radix(h, 16), None => n.parse() };
                    char::from_u32(code.ok()?)?
                }
            };
            Some((c, rest))
        });
        match known { Some((c, rest)) => { clean.push(c); clean.push_str(rest); } None => { clean.push('&'); clean.push_str(p); } }
    }
    clean.split_whitespace().collect::<Vec<_>>().join(" ")
}

struct Item { title: String, desc: String, sheet: String, row: u32, percent: Option<f64> }

/// Game name and achievements of a TrueAchievements / TrueTrophies list page.
fn read_page(html: &str) -> (String, Vec<Item>) {
    let heading = html.split("<h1").skip(1).find(|h| h.split('>').next().is_some_and(|t| t.contains("pagetitle")));
    let name = heading.and_then(|h| between(h, ">", "</h1>")).map(text).unwrap_or_default();
    let name = name.strip_suffix(" Achievements").or_else(|| name.strip_suffix(" Trophies")).unwrap_or(&name).to_string();
    let items = html.split("<li").skip(1).filter_map(|li| {
        let li = li.split("</li>").next()?;
        let row = between(li.split('>').next()?, "--t:", ";")?.trim().parse().ok()?;
        let title = text(between(li.split_once("class=\"title\"")?.1, ">", "</a>")?);
        let desc = li.split_once("<p").and_then(|p| between(p.1, ">", "</p>")).map(text).unwrap_or_default();
        let sheet = li.split_once("class=\"sms").map(|x| x.1.chars().take_while(char::is_ascii_digit).collect()).unwrap_or_default();
        // "9,253 tracked gamers (30% - ..."
        let percent = li.split_once("progress-bar").and_then(|x| between(x.1, "(", "%")?.trim().parse().ok());
        (!title.is_empty()).then_some(Item { title, desc, sheet, row, percent })
    }).collect();
    (name, items)
}
/// The site puts a page's icons in tall strips of square pictures, one strip per `.smsN` rule.
fn strip(html: &str, sheet: &str, site: &str) -> Option<image::DynamicImage> {
    let rule = html.split(&format!(".sms{sheet}")).skip(1).find_map(|r| r.trim_start().strip_prefix('{')?.split('}').next())?;
    let url = between(rule, "url(", ")")?.trim_matches(['"', '\'']);
    if !url.starts_with(&format!("https://www.{}.com/", site.to_lowercase())) { return None; }
    let mut b = Vec::new();
    get(url, site).ok()?.into_reader().take(20_000_000).read_to_end(&mut b).ok()?;
    image::load_from_memory(&b).ok()
}
/// Saves one picture of a strip in the app's folder and returns its key.
fn cut(strip: &image::DynamicImage, row: u32) -> Option<String> {
    let side = strip.width();
    let top = row.checked_mul(side)?;
    if side == 0 || top.checked_add(side)? > strip.height() { return None; }
    let mut b = std::io::Cursor::new(Vec::new());
    strip.crop_imm(0, top, side, side).write_to(&mut b, image::ImageOutputFormat::Png).ok()?;
    let key = format!("local:{:x}.png", md5::compute(b.get_ref()));
    fs::write(icon_file(&key), b.into_inner()).ok().map(|_| key)
}
/// Achievements of a list page, with their icons saved in the app's folder.
fn from_html(html: &str, site: &str) -> Found {
    let (name, items) = read_page(html);
    let mut strips = std::collections::HashMap::new();
    let all = items.into_iter().map(|i| {
        let strip = strips.entry(i.sheet.clone()).or_insert_with(|| strip(html, &i.sheet, site));
        let icon = strip.as_ref().and_then(|p| cut(p, i.row)).unwrap_or_default();
        let mut a = json!({"name": i.title, "desc": i.desc, "icon": icon});
        if let Some(p) = i.percent { (a["percent"], a["percent_from"]) = (json!(p), json!(site)); }
        a
    }).collect();
    Found { name, all, ..Default::default() }
}
pub fn finish(mut f: Found) -> Result<Found, String> {
    if f.all.is_empty() { return Err("No achievements found there.".into()); }
    for a in &mut f.all { a["id"] = json!(format!("custom-{}", s(&a["name"]))); }
    Ok(f)
}
/// Blocking: call it from a thread.
fn load(link: &str) -> Result<Found, String> {
    finish(match site(link).ok_or(HELP)? {
        Site::Steam(id) => {
            let all = fetch(&id, &|_| ()).ok_or("Could not read this game's achievements from Steam.")?;
            let info: Value = ureq::get("https://store.steampowered.com/api/appdetails").query("appids", &id).query("filters", "basic")
                .timeout(Duration::from_secs(30)).call().ok().and_then(|r| r.into_json().ok()).unwrap_or_default();
            Found { name: s(&info[&id]["data"]["name"]), all, ..Default::default() }
        }
        Site::True { site, page } => {
            let html = get(&page, site)?.into_string().map_err(|_| format!("The page from {site} could not be read."))?;
            from_html(&html, site)
        }
    })
}

/// Letters and digits only, so "Ori™ & co" and "Ori & Co." are the same.
fn plain(t: &str) -> String { t.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect() }
/// Rarity of a list, borrowed from the same game on Steam: percentages by plain name.
/// At least half of the names must match, so another game is never used. Blocking.
fn steam_rarity(id: &str, name: &str, names: &[String]) -> std::collections::HashMap<String, f64> {
    let (title, names): (_, Vec<_>) = (plain(name), names.iter().map(|n| plain(n)).collect());
    let own = id.parse::<u64>().is_ok().then(|| id.to_string());
    let alike = search(name).into_iter().filter(|g| { let k = plain(&g.1); !k.is_empty() && (k.starts_with(&title) || title.starts_with(&k)) });
    let mut best = std::collections::HashMap::new();
    for app in own.into_iter().chain(alike.map(|g| g.0)).take(5) {
        let mut found = std::collections::HashMap::new();
        for a in steam_list(&app).unwrap_or_default() {
            let key = plain(&s(&a["localized_name"]));
            if let Some(p) = steam_percent(&a).filter(|_| names.contains(&key)) { found.entry(key).or_insert(p); }
        }
        if found.len() > best.len() { best = found; }
        if best.len() == names.len() { break; }
    }
    if best.len() * 2 < names.len() { best.clear(); }
    best
}

/// Reads a JSON list. Its icons are copied or downloaded into the app's folder.
pub fn read_file(path: &std::path::Path, ctx: &egui::Context) -> Result<Found, String> {
    let stem = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let (name, mut all, note) = fs::read_to_string(path).ok().and_then(|t| extra::parse(&t, &stem))
        .ok_or("That file has no achievements I can read (see example.json).")?;
    extra::load_icons(&mut all, path, ctx);
    finish(Found { name, all, note, ..Default::default() })
}

impl Link {
    /// Closes the import window; false when it was not open.
    pub fn close(&mut self) -> bool { self.game.take().is_some() }
    pub fn game(&self) -> Option<String> { self.game.clone() }
}

impl App {
    pub fn link_busy(&self) -> bool { self.link.busy }
    pub fn open_link(&mut self, id: &str) {
        // stays on the last platform used, except Steam, whose games are rarely missing a list
        if !self.link.busy { self.link = Link { game: Some(id.into()), xbox: self.name(id), source: self.link.source.max(1), ..Default::default() }; }
    }
    fn start_import(&mut self, ctx: &egui::Context, game: Option<String>, job: impl FnOnce() -> Result<Found, String> + Send + 'static) {
        self.link.busy = true;
        self.link.error.clear();
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        thread::spawn(move || { let _ = tx.send(Msg::Link(game, job())); ctx.request_repaint(); });
    }
    pub fn platform_tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (i, name) in PLATFORMS.into_iter().enumerate() {
                if ui.add(egui::SelectableLabel::new(self.link.source == i, name)).clicked() {
                    self.link.source = i;
                    self.link.error.clear();
                }
            }
            if self.link.busy { ui.spinner(); }
        });
        ui.add_space(4.0);
    }
    fn link_field(&mut self, ui: &mut egui::Ui, game: &Option<String>, help: &str, hint: &str) {
        let idle = !self.link.busy;
        ui.add(egui::Label::new(theme::muted(help)).wrap(true));
        ui.horizontal(|ui| {
            let r = ui.add_enabled(idle, theme::field(&mut self.link.url).hint_text(hint).desired_width(300.0));
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let ready = idle && !self.link.url.trim().is_empty();
            if (ui.add_enabled(ready, egui::Button::new("Import link")).clicked() || enter) && ready {
                let url = self.link.url.clone();
                self.start_import(ui.ctx(), game.clone(), move || load(&url));
            }
        });
    }
    fn file_button(&mut self, ui: &mut egui::Ui, game: &Option<String>) {
        let pick = ui.add_enabled(!self.link.busy, egui::Button::new("Choose a JSON file...")).on_hover_text("Each achievement has a name and, if you like, a description, an icon and a rarity:\n{ \"name\": \"Collector\", \"description\": \"Find all coins\", \"icon\": \"coin.png\", \"rarity\": \"epic\" }");
        if pick.clicked() {
            if let Some(p) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() { self.linked(game.clone(), read_file(&p, ui.ctx())); }
        }
    }
    /// How to import from the chosen platform, with its error underneath. `game` is None for the "Add games" form.
    pub fn link_row(&mut self, ui: &mut egui::Ui, game: Option<String>) {
        match self.link.source {
            0 => self.link_field(ui, &game, "Paste the link of the game's Steam page.", "https://store.steampowered.com/app/..."),
            1 => {
                let idle = !self.link.busy;
                ui.add_enabled(idle, theme::field(&mut self.link.xbox).hint_text("Type an Xbox 360 or Xbox One game").desired_width(420.0));
                let found = xbox::search(&self.link.xbox);
                if found.is_empty() {
                    let typed = !self.link.xbox.trim().is_empty();
                    ui.label(theme::muted(if typed { "No match. Try fewer words. Games after March 2019 are not listed." } else { "Xbox 360 and Xbox One games released up to March 2019." }));
                }
                egui::ScrollArea::vertical().id_source("xbox-results").max_height((ui.ctx().screen_rect().height() * 0.23).clamp(100.0, 170.0)).show(ui, |ui| for g in found.into_iter().take(40) {
                    let label = format!("{}   ·   {}", xbox::title(g), xbox::console(g));
                    if ui.add_enabled(idle, egui::Button::new(label).min_size(vec2(412.0, theme::TARGET))).clicked() {
                        self.start_import(ui.ctx(), game.clone(), move || xbox::load(g));
                    }
                });
            }
            2 => {
                self.link_field(ui, &game, "Find the game on TrueTrophies, then paste its link here.", "https://www.truetrophies.com/game/...");
                if ui.button("Find it on TrueTrophies").clicked() {
                    let name = game.as_ref().map_or(self.new_game.name.clone(), |id| self.name(id));
                    stats::open_true(ui, name.trim());
                }
            }
            _ => {
                self.link_field(ui, &game, HELP, "https://...");
                self.file_button(ui, &game);
            }
        }
        if !self.link.error.is_empty() {
            ui.add(egui::Label::new(RichText::new(&self.link.error).color(theme::red())).wrap(true));
        }
    }
    /// True when some achievements do not say how rare they are.
    pub fn lacks_rarity(&self, id: &str) -> bool {
        self.d["games"][id]["achievements"].as_array().is_some_and(|l| l.iter().any(|a| a["percent"].as_f64().is_none()))
    }
    /// Looks the game up on Steam; `asked` is false when it runs by itself after an import.
    pub fn find_rarity(&mut self, ctx: &egui::Context, id: &str, asked: bool) {
        if !self.lacks_rarity(id) { return; }
        if asked { self.status = "Looking for rarity on Steam...".into(); }
        let names = self.d["games"][id]["achievements"].as_array().into_iter().flatten().map(|a| s(&a["name"])).collect::<Vec<_>>();
        let (id, name, tx, ctx) = (id.to_string(), self.name(id), self.tx.clone(), ctx.clone());
        thread::spawn(move || { let found = steam_rarity(&id, &name, &names); let _ = tx.send(Msg::Rarity(id, found, asked)); ctx.request_repaint(); });
    }
    pub fn rarity_found(&mut self, id: &str, found: &std::collections::HashMap<String, f64>, asked: bool) {
        let mut n = 0;
        // the game may have been removed in the meantime
        let list = self.d["games"].get_mut(id).and_then(|g| g.get_mut("achievements")).and_then(Value::as_array_mut);
        for a in list.into_iter().flatten().filter(|a| a["percent"].as_f64().is_none()) {
            let Some(p) = found.get(&plain(&s(&a["name"]))) else { continue };
            (a["percent"], a["percent_from"]) = (json!(p), json!("Steam"));
            n += 1;
        }
        if n > 0 {
            self.save();
            self.status = format!("Rarity found on Steam for {n} achievements");
        } else if asked {
            self.status = "No rarity found: Steam has no matching achievements for this game, or could not be reached.".into();
        }
    }
    pub fn link_window(&mut self, ctx: &egui::Context) {
        let Some(id) = self.link.game.clone() else { return };
        let mut open = true;
        theme::window(ctx, "Import achievements").open(&mut open).default_width(440.0).show(ctx, |ui| {
            ui.label(theme::muted(format!("They will be added to {}", self.name(&id))));
            self.platform_tabs(ui);
            self.link_row(ui, Some(id.clone()));
        });
        if !open { self.link.game = None; }
    }
    pub fn linked(&mut self, game: Option<String>, found: Result<Found, String>) {
        self.link.busy = false;
        self.link.error.clear();
        let f = match found {
            Ok(f) => f,
            Err(e) => { self.status = e.clone(); self.link.error = e; return; }
        };
        self.status = format!("Imported {} achievements. {}", f.all.len(), f.note);
        match game {
            Some(id) => {
                if let Some(all) = self.d["games"][&id]["achievements"].as_array_mut() { extra::merge(all, f.all); }
                if let Some(c) = f.cover.filter(|_| !cover_file(&id).exists()) { let _ = fs::write(cover_file(&id), c); }
                self.save();
                self.link = Link { source: self.link.source, ..Default::default() };
                let _ = self.tx.send(Msg::FindRarity(id));
            }
            None => {
                self.new_game.loaded(f);
                (self.link.url, self.link.xbox) = Default::default();
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const PAGE: &str = r#"<style>.sms1 {background-image: url(https://www.truetrophies.com/smaps/a.jpg)}</style>
        <h1 class="gh pagetitle topmargin2">Tom &amp; Co Trophies</h1><ul><li>menu</li></ul>
        <ul class="ach-panels"><li style="--t:0;--y:0;--w:0" id="0_0_0"  ><a class="title" data-af="5" href="/t1">It&#39;s &#x41; &lt;start&gt;</a><p class="t p">Line one,
        line two</p><span class="sms1  tile"> </span><div class="progress-bar" data-af="9,253 tracked gamers (30% - TT Ratio = 1.83)"><span style="width: 30%;"></span></div></li><li style="--t:7;--y:57;--w:0" class="show" data-secret="trophy"><a class="title" href="/t2">Two</a><p data-af=" (Secret)">B &c; d</p><span class="sms2 l tile"> </span></li></ul>"#;
    #[test]
    fn reads_a_list_page() {
        let (name, items) = read_page(PAGE);
        assert_eq!(name, "Tom & Co");
        let got: Vec<_> = items.iter().map(|i| (i.title.as_str(), i.desc.as_str(), i.sheet.as_str(), i.row)).collect();
        assert_eq!(got, [("It's A <start>", "Line one, line two", "1", 0), ("Two", "B &c; d", "2", 7)]);
        assert_eq!(items.iter().map(|i| i.percent).collect::<Vec<_>>(), [Some(30.0), None]);
        assert!(read_page("<html>Just a moment...</html>").1.is_empty());
    }
    #[test]
    fn recognises_links() {
        let page = |p: &str| match site(p) { Some(Site::True { page, .. }) => page, _ => String::new() };
        assert_eq!(page("https://www.trueachievements.com/game/Hades/achievements?x=1"), "https://www.trueachievements.com/game/Hades/achievements");
        assert_eq!(page(" truetrophies.com/game/Hades "), "https://www.truetrophies.com/game/Hades/trophies");
        assert_eq!(site("https://store.steampowered.com/app/1145360/Hades/"), Some(Site::Steam("1145360".into())));
        assert_eq!(site("https://steamcommunity.com/stats/1145360/achievements"), Some(Site::Steam("1145360".into())));
        for bad in ["", "hello", "https://example.com/game/Hades", "https://truetrophies.com.evil.com/game/Hades", "https://steamcommunity.com/id/someone"] {
            assert_eq!(site(bad), None, "{bad}");
        }
    }
    #[test]
    fn error_keeps_the_game_and_success_fills_it() {
        std::env::set_var("APPDATA", std::env::temp_dir().join("alldone-test"));
        fs::create_dir_all(dir()).unwrap();
        let (tx, rx) = mpsc::channel();
        let d = json!({"profile": "p", "profiles": {"p": {"games": {"1": {"done": {"a": 1.0}}}}},
                       "games": {"1": {"name": "G", "achievements": [{"id": "a", "name": "A"}]}}});
        let mut app = App::blank(d.clone(), tx, rx);
        app.linked(Some("1".into()), Err("nope".into()));
        assert_eq!((app.link.error.as_str(), &app.d), ("nope", &d));
        app.linked(Some("1".into()), Ok(Found { all: vec![json!({"id": "custom-a", "name": "a", "icon": "i"}), json!({"id": "custom-B", "name": "B", "icon": ""})], ..Default::default() }));
        assert_eq!(app.count(&["1".to_string()]), (1, 2));
    }
    #[test]
    fn a_json_file_goes_through_the_same_import() {
        let file = std::env::temp_dir().join("alldone-list.json");
        fs::write(&file, r#"{"name": "G", "achievements": [{"id": "own", "name": "A", "description": "d"}, "B"]}"#).unwrap();
        let f = read_file(&file, &egui::Context::default()).unwrap();
        assert_eq!((f.name.as_str(), s(&f.all[0]["id"]), s(&f.all[1]["id"])), ("G", "custom-A".into(), "custom-B".into()));
        fs::write(&file, "nope").unwrap();
        assert!(read_file(&file, &egui::Context::default()).unwrap_err().contains("example.json"));
    }
    #[test]
    fn deleting_imported_achievements_keeps_the_steam_ones() {
        std::env::set_var("APPDATA", std::env::temp_dir().join("alldone-test"));
        fs::create_dir_all(dir()).unwrap();
        let (tx, rx) = mpsc::channel();
        let list = json!([{"id": "ACH_1", "name": "Steam"}, {"id": "custom-X", "name": "X"}, {"id": "j-Y", "name": "Y"}]);
        let d = json!({"profile": "p", "profiles": {"p": {"games": {"10": {"done": {"ACH_1": 1.0, "custom-X": 1.0}}, "other-1": {"done": {}}}}},
                       "games": {"10": {"name": "S", "achievements": list}, "other-1": {"name": "O", "achievements": list}}});
        let mut app = App::blank(d, tx, rx);
        assert_eq!((app.imported_count("10"), app.imported_count("other-1")), (2, 3));
        app.delete_imported("10");
        app.delete_imported("other-1");
        assert_eq!(app.count(&["10".to_string()]), (1, 1));
        assert_eq!(app.count(&["other-1".to_string()]), (0, 0));
        assert_eq!(app.mine().len(), 2);
    }
    #[test]
    fn rarity_only_fills_what_is_missing() {
        std::env::set_var("APPDATA", std::env::temp_dir().join("alldone-test"));
        fs::create_dir_all(dir()).unwrap();
        let (tx, rx) = mpsc::channel();
        let d = json!({"profile": "p", "profiles": {"p": {"games": {}}}, "games": {"x": {"name": "G", "achievements": [
            {"id": "1", "name": "It's Here!"}, {"id": "2", "name": "Known", "percent": 5.0}, {"id": "3", "name": "Other"}]}}});
        let mut app = App::blank(d, tx, rx);
        let found = [("itshere".to_string(), 1.5), ("known".to_string(), 9.0)].into();
        app.rarity_found("x", &found, true);
        app.rarity_found("removed", &found, false);
        let got: Vec<_> = app.d["games"]["x"]["achievements"].as_array().unwrap().iter().map(|a| a["percent"].as_f64()).collect();
        assert_eq!(got, [Some(1.5), Some(5.0), None]);
        assert!(app.lacks_rarity("x") && app.d["games"].get("removed").is_none());
    }
    /// Uses the real Steam: the right game is found, another one is refused.
    #[test]
    #[ignore]
    fn live_rarity() {
        std::env::set_var("APPDATA", std::env::temp_dir().join("alldone-test"));
        fs::create_dir_all(dir().join("icons")).unwrap();
        let jobs = [("360/portal-2", 50), ("360/batman-arkham-asylum", 47), ("One/the-witcher-3-wild-hunt", 52), ("360/crackdown", 0)].map(|(game, n)| thread::spawn(move || {
            let f = xbox::load(game).unwrap();
            let names: Vec<_> = f.all.iter().map(|a| s(&a["name"])).collect();
            let got = steam_rarity("other-1", &f.name, &names);
            println!("{}: {} of {}", f.name, got.len(), names.len());
            assert!(if n == 0 { got.is_empty() } else { got.len() >= n }, "{game}: {}", got.len());
        }));
        for j in jobs { j.join().unwrap(); }
        assert!(steam_rarity("other-1", "Portal", &["Made up".into(), "Not real".into()]).is_empty());
    }
    /// Draws the real windows off-screen and returns every text with its place.
    fn draw(ctx: &egui::Context, app: &mut App, events: Vec<egui::Event>) -> Vec<(String, egui::Rect)> {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1120.0, 740.0));
        let out = ctx.run(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ctx| {
            app.link_window(ctx);
            app.windows(ctx);
        });
        out.shapes.into_iter().filter_map(|c| match c.shape {
            egui::Shape::Text(t) => Some((t.galley.text().to_string(), t.visual_bounding_rect())),
            _ => None,
        }).collect()
    }
    #[test]
    fn bad_link_shows_its_error_in_both_places() {
        for on_game in [true, false] {
            let (tx, rx) = mpsc::channel();
            let d = json!({"profile": "p", "profiles": {"p": {"games": {"1": {"done": {}}}}}, "games": {"1": {"name": "G", "achievements": []}}});
            let (ctx, mut app) = (egui::Context::default(), App::blank(d, tx, rx));
            theme::apply(&ctx);
            if on_game { app.open_link("1"); } else { app.adding = true; }
            (app.link.url, app.link.source) = ("https://example.com/a".into(), 3);
            for _ in 0..3 { draw(&ctx, &mut app, vec![]); }
            let at = draw(&ctx, &mut app, vec![]).iter().find(|t| t.0 == "Import link").expect("button").1.center();
            let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
            draw(&ctx, &mut app, vec![egui::Event::PointerMoved(at), press(true)]);
            draw(&ctx, &mut app, vec![press(false)]);
            assert!(app.link.busy);
            let Ok(Msg::Link(game, found)) = app.rx.recv_timeout(Duration::from_secs(5)) else { panic!("no answer") };
            app.linked(game, found);
            draw(&ctx, &mut app, vec![]);
            let error = draw(&ctx, &mut app, vec![]).into_iter().find(|t| t.0 == HELP && t.1.top() > at.y).expect("error under the field").1;
            assert!(error.left() >= 0.0 && error.right() <= 1120.0 && error.bottom() <= 740.0);
            assert!(!app.link.busy);
        }
    }
    /// Uses the real sites: cargo test live -- --ignored --nocapture
    #[test]
    #[ignore]
    fn live_links() {
        std::env::set_var("APPDATA", std::env::temp_dir().join("alldone-test"));
        fs::create_dir_all(dir().join("icons")).unwrap();
        let jobs = [("https://www.truetrophies.com/game/The-Witcher-3-Wild-Hunt/trophies", "The Witcher 3: Wild Hunt", 79),
            ("https://www.truetrophies.com/game/Hades", "Hades", 50), ("https://store.steampowered.com/app/1145360/Hades/", "Hades", 49)]
            .map(|(url, name, n)| thread::spawn(move || {
                let Found { name: got, all, .. } = load(url).unwrap();
                assert_eq!((got.as_str(), all.len()), (name, n), "{url}");
                assert!(all.iter().all(|a| a["percent"].as_f64().is_some_and(|p| (0.0..=100.0).contains(&p))), "{url}");
                for a in &all {
                    let file = icon_file(&s(&a["icon"]));
                    assert!(image::load_from_memory(&fs::read(&file).unwrap()).is_ok(), "{a}");
                }
                println!("{url}\n  {}\n  {}\n  {}", all[0], all[n - 1], icon_file(&s(&all[n - 1]["icon"])).display());
            }));
        for j in jobs { j.join().unwrap(); }
        for bad in ["https://www.truetrophies.com/game/Nope-Not-A-Game-123", "https://www.trueachievements.com/game/Hades/achievements", "https://example.com/a/b"] {
            println!("{bad}\n  {:?}", load(bad).map(|f| f.all.len()));
        }
        assert!(load("https://www.truetrophies.com/game/Nope-Not-A-Game-123").is_err());
    }
}
