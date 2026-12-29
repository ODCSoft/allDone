//! Profile page and the map / guide links.
use super::*;

fn enc(t: &str) -> String { t.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
fn open(ui: &egui::Ui, url: String) { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
pub fn open_map(ui: &egui::Ui, name: &str) { open(ui, format!("https://duckduckgo.com/?q={}", enc(&format!("site:mapgenie.io {name}")))); }
/// Steam's guides only help with Steam's own achievements; anything else is a web search.
fn guide(id: &str, name: &str, on_steam: bool) -> String {
    if on_steam && id.parse::<u64>().is_ok() { return format!("https://steamcommunity.com/app/{id}/guides/?searchText=achievement"); }
    let name: String = name.chars().filter(|c| !"\"™®©".contains(*c)).collect();
    format!("https://duckduckgo.com/?q={}", enc(&format!("\"{}\" achievements guide", name.trim())))
}
pub fn open_guide(ui: &egui::Ui, id: &str, name: &str, on_steam: bool) { open(ui, guide(id, name, on_steam)); }
pub fn open_true(ui: &egui::Ui, name: &str) { open(ui, if name.is_empty() { "https://www.truetrophies.com/".into() } else { format!("https://www.truetrophies.com/searchresults.aspx?search={}", enc(name)) }); }
/// Windows' SYSTEMTIME: year, month, day of the week, day, hour, minute, second, millisecond.
type Clock = [u16; 8];
/// Windows' TIME_ZONE_INFORMATION. The biases are minutes to add to get UTC.
#[repr(C)]
#[derive(Default)]
struct Zone { bias: i32, winter_name: [u16; 32], winter: Clock, winter_bias: i32, summer_name: [u16; 32], summer: Clock, summer_bias: i32 }
#[link(name = "kernel32")]
extern "system" {
    fn FileTimeToSystemTime(time: *const u64, utc: *mut Clock) -> i32;
    fn SystemTimeToTzSpecificLocalTime(zone: *const Zone, utc: *const Clock, local: *mut Clock) -> i32;
}
/// (year, month, day) of a Unix time in a time zone, with the summer time of that day. No zone: the PC's own.
fn date_in(zone: Option<&Zone>, ts: f64) -> (i64, i64, i64) {
    let ticks = ((ts + 11_644_473_600.0) * 1e7) as u64; // 100 ns since 1601
    let (mut utc, mut local) = ([0; 8], [0; 8]);
    let ok = unsafe {
        FileTimeToSystemTime(&ticks, &mut utc);
        SystemTimeToTzSpecificLocalTime(zone.map_or(std::ptr::null(), |z| z), &utc, &mut local) != 0
    };
    let c = if ok { local } else { utc };
    (c[0].into(), c[1].into(), c[3].into())
}
/// (year, month, day) of a Unix time, in local time.
fn date(ts: f64) -> (i64, i64, i64) { date_in(None, ts) }
/// Which list a number of the banner opens.
#[derive(Clone, Copy, PartialEq)]
pub enum Pile { Unlocked, ToGo }
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/// "25 Dec 2026", or nothing when the date is unknown.
pub fn day(ts: f64) -> String { let (y, m, d) = date(ts); if ts > 0.0 { format!("{d} {} {y}", MONTHS[m as usize - 1]) } else { String::new() } }
fn section(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(12.0);
    theme::card(ui, theme::CARD_GAP, |ui| {
        ui.set_width(ui.available_width());
        ui.label(theme::title(title, 17.0));
        ui.add_space(6.0);
        body(ui);
    });
}
/// Thumbnail, title, pill and a thin bar.
fn line(ui: &mut egui::Ui, art: &str, size: egui::Vec2, title: egui::text::LayoutJob, d: usize, t: usize, text: String) {
    ui.horizontal(|ui| {
        // cropped to fill the box, never stretched
        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
        view::fill_cover(ui, art, r, theme::corner(ui).into());
        ui.vertical(|ui| {
            ui.add(egui::Label::new(title).truncate(true));
            ui.horizontal(|ui| {
                theme::tag(ui, &text, fx::fill(d, t));
                theme::bar(ui, ui.available_width(), 10.0, d, t);
            });
        });
    });
}
impl App {
    /// Achievements unlocked in each month of a year, or of the last 12 months, and the years there are.
    fn months(&self, year: Option<i64>) -> ([usize; 12], Vec<i64>) {
        let (y, m, _) = date(now());
        let (mut per, mut years) = ([0; 12], std::collections::BTreeSet::from([y]));
        for id in self.mine() {
            let done = &self.prof()["games"][&id]["done"];
            for ts in self.d["games"][&id]["achievements"].as_array().into_iter().flatten().filter(|a| self.counted(a)).filter_map(|a| done[s(&a["id"])].as_f64()) {
                let (yy, mm, _) = date(ts);
                years.insert(yy);
                let place = match year { Some(want) => if yy == want { mm - 1 } else { -1 }, None => 11 - ((y - yy) * 12 + m - mm) };
                if (0..12).contains(&place) { per[place as usize] += 1; }
            }
        }
        (per, years.into_iter().rev().collect())
    }
    /// (game, place in its list, when) of the achievements in a list. Newest first, or game by game.
    fn pile(&self, pile: Pile, q: &str) -> Vec<(String, usize, f64)> {
        let mut all = vec![];
        for id in self.mine() {
            let done = &self.prof()["games"][&id]["done"];
            let game = self.name(&id).to_lowercase().contains(q);
            for (i, a) in self.d["games"][&id]["achievements"].as_array().into_iter().flatten().enumerate() {
                let when = done.get(s(&a["id"]));
                if self.counted(a) && when.is_some() == (pile == Pile::Unlocked) && (game || s(&a["name"]).to_lowercase().contains(q)) {
                    all.push((id.clone(), i, when.and_then(|w| w.as_f64()).unwrap_or(0.0)));
                }
            }
        }
        if pile == Pile::Unlocked { all.sort_by(|a, b| b.2.total_cmp(&a.2)); }
        all
    }
    pub fn pile_window(&mut self, ctx: &egui::Context) {
        let Some(pile) = self.pile else { return };
        let (mut open, mut visit) = (true, None);
        let screen = ctx.screen_rect().size();
        let (name, width) = (if pile == Pile::Unlocked { "Unlocked achievements" } else { "Achievements to go" }, (screen.x - 80.0).min(620.0));
        theme::window(ctx, name).id(egui::Id::new("pile")).open(&mut open).default_width(width).show(ctx, |ui| {
            ui.set_width(width);
            let list = self.pile(pile, &self.pile_find.to_lowercase());
            ui.horizontal(|ui| {
                ui.add(theme::field(&mut self.pile_find).hint_text("Search a game or an achievement").desired_width(300.0));
                ui.label(theme::muted(format!("{} achievements", list.len())));
            });
            if list.is_empty() {
                let empty = if !self.pile_find.is_empty() { "Nothing matches your search." } else if pile == Pile::Unlocked { "Tick an achievement to see it here." } else { "Nothing left: every achievement is unlocked." };
                ui.label(theme::muted(empty));
                return;
            }
            let height = (screen.y - 230.0).clamp(150.0, 520.0);
            egui::ScrollArea::vertical().id_source(("pile", name)).max_height(height).auto_shrink([false, true]).show_rows(ui, 48.0, list.len(), |ui, seen| for (id, i, when) in &list[seen] {
                let a = &self.d["games"][id]["achievements"][*i].clone();
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 8.0, 48.0), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, s(&a["name"])));
                let hot = theme::glide(ui.ctx(), egui::Id::new(("pile", id, i)), resp.hovered() || resp.has_focus());
                let l = look::look();
                if hot > 0.0 { ui.painter().rect_filled(r, theme::corner(ui), l.hot.gamma_multiply(0.85 * hot)); } // not quite l.hot, which marks title bars
                let art = egui::Rect::from_center_size(egui::pos2(r.left() + 24.0, r.center().y), vec2(36.0, 36.0));
                let icon = icon_file(&s(&a["icon"]));
                if icon.exists() { view::paint_icon(ui, &icon, art, 8.0, Color32::WHITE); } else { view::trophy(ui, art, pile == Pile::Unlocked); }
                let end = r.right_center() - vec2(if pile == Pile::Unlocked { 40.0 } else { 10.0 }, 0.0);
                let right = if pile == Pile::Unlocked { ui.painter().text(end, egui::Align2::RIGHT_CENTER, day(*when), theme::text(13.0), theme::muted_ink()).left() }
                    else { rarity::of(a).filter(|_| self.opt("rarity")).map_or(end.x, |n| rarity::paint(ui.painter(), end, n, 13.0, rarity::colour(n)).left()) };
                let left = art.right() + 12.0;
                for (y, text, font, colour) in [(6.0, s(&a["name"]), theme::brand(14.0), theme::ink()), (26.0, format!("{}   ·   {}", self.name(id), s(&a["desc"])), theme::text(13.0), theme::muted_ink())] {
                    let mut job = egui::text::LayoutJob::simple_singleline(text, font, colour);
                    job.wrap = egui::text::TextWrapping { max_width: right - left - 12.0, max_rows: 1, break_anywhere: true, ..Default::default() };
                    let line = ui.fonts(|f| f.layout_job(job));
                    ui.painter().galley(egui::pos2(left, r.top() + y), line, colour);
                }
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { visit = Some(id.clone()); }
                if pile == Pile::Unlocked { self.heart_in(ui, egui::Rect::from_center_size(r.right_center() - vec2(20.0, 0.0), vec2(28.0, 28.0)), id, &s(&a["id"])); }
            });
        });
        if !open { self.pile = None; }
        if let Some(id) = visit {
            self.find.clear();
            (self.pile, self.stats, self.being, self.filter, self.game) = (None, false, false, 0, Some(id));
        }
    }
    pub fn stats_page(&mut self, ui: &mut egui::Ui) {
        let mine = self.mine();
        let counts: Vec<(String, usize, usize)> = mine.iter().map(|i| { let (d, t) = self.count(std::slice::from_ref(i)); (i.clone(), d, t) }).collect();
        let (done, total) = self.count(&mine);
        let complete = counts.iter().filter(|c| c.2 > 0 && c.1 == c.2).count();
        egui::ScrollArea::vertical().id_source("stats").auto_shrink([false, false]).show(ui, |ui| {
            let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 220.0), Sense::hover());
            let current = self.grinding();
            look::hero(ui.painter(), area, current.is_some());
            self.banner(ui, area);
            let p = &ui.painter().clone();
            let share = done as f32 / total.max(1) as f32;
            theme::paint_bar(p, egui::Rect::from_min_size(area.left_bottom() - vec2(0.0, 12.0), vec2(area.width(), 12.0)), share * theme::grow(ui.ctx()), fx::fill(done, total));
            let text = |at, anchor, t: String, size| { p.text(at, anchor, t, theme::brand(size), Color32::WHITE); };
            let big = p.text(area.left_top() + vec2(20.0, 14.0), egui::Align2::LEFT_TOP, view::percent(done, total), theme::brand(76.0), Color32::WHITE);
            text(egui::pos2(big.right() + 28.0, area.top() + 22.0), egui::Align2::LEFT_TOP, self.who(), 40.0);
            for (i, (value, label)) in [(mine.len(), "games"), (complete, "completed"), (done, "unlocked"), (total - done, "to go")].into_iter().enumerate() {
                let at = area.left_bottom() + vec2(22.0 + 115.0 * i as f32, -66.0);
                let spot = egui::Rect::from_min_size(at - vec2(10.0, 18.0), vec2(105.0, 52.0));
                let hint = ["Open the library", "See the completed games", "See every unlocked achievement", "See what is left to unlock"][i];
                let resp = ui.interact(spot, ui.id().with(label), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(hint);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, format!("{value} {label}")));
                let hot = theme::glide(ui.ctx(), resp.id.with("hot"), resp.hovered() || resp.has_focus());
                p.rect_filled(spot, look::look().radius, Color32::WHITE.gamma_multiply(0.05 + 0.15 * hot));
                if resp.clicked() {
                    self.pile_find.clear();
                    match i {
                        2 => self.pile = Some(Pile::Unlocked),
                        3 => self.pile = Some(Pile::ToGo),
                        _ => { self.find.clear(); (self.stats, self.being, self.game, self.folder, self.tab) = (false, false, None, None, i * 2); }
                    }
                }
                text(at, egui::Align2::LEFT_CENTER, value.to_string(), 24.0);
                text(at + vec2(0.0, 22.0), egui::Align2::LEFT_CENTER, label.to_string(), 12.0);
            }
            section(ui, "Now playing", |ui| match current.clone() {
                Some(id) => {
                    let (d, t) = self.count(std::slice::from_ref(&id));
                    line(ui, &id, vec2(180.0, 110.0), self.title(&id, "", 18.0), d, t, format!("{d}/{t}"));
                    if theme::action(ui, "open", "Open", false, false).clicked() { self.being = true; self.stats = false; }
                }
                None => { ui.label(theme::muted("Pick a game and press Now playing on its page to follow it here.")); }
            });
            let (per, years) = self.months(self.year);
            // the first column is January, or the month after this one a year ago
            let first = if self.year.is_some() { 0 } else { date(now()).1 };
            section(ui, "Unlocked per month", |ui| {
                ui.horizontal(|ui| {
                    let label = self.year.map_or("Last 12 months".to_string(), |y| format!("Year: {y}"));
                    ui.menu_button(label, |ui| egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                        for choice in std::iter::once(None).chain(years.iter().copied().map(Some)) {
                            let text = choice.map_or("Last 12 months".to_string(), |y| y.to_string());
                            if ui.add(egui::SelectableLabel::new(self.year == choice, text)).clicked() { self.year = choice; ui.close_menu(); }
                        }
                    }));
                    ui.label(theme::muted(format!("{} unlocked", per.iter().sum::<usize>())));
                });
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::hover());
                let (w, top) = (r.width() / 12.0, per.iter().copied().max().unwrap_or(0).max(1) as f32 / theme::grow(ui.ctx()).max(0.001));
                let base = r.bottom() - 22.0;
                ui.painter().hline(r.x_range(), base, egui::Stroke::new(1.0, if look::look().flat { Color32::from_gray(60) } else { theme::line() }));
                for (i, n) in per.iter().enumerate() {
                    let x = r.left() + w * (i as f32 + 0.5);
                    let tall = theme::follow(ui.ctx(), ui.id().with(("month", i)), *n as f32 / top * 100.0);
                    let column = egui::Rect::from_min_max(egui::pos2(x - 24.0f32.min(w * 0.35), base - tall), egui::pos2(x + 24.0f32.min(w * 0.35), base));
                    ui.painter().rect_filled(column, 0.0, look::look().fills[1]);
                    if *n > 0 { look::shine(ui.painter(), column, 0.0); }
                    let font = theme::text(13.0);
                    ui.painter().text(egui::pos2(x, r.bottom()), egui::Align2::CENTER_BOTTOM, MONTHS[(first + i as i64).rem_euclid(12) as usize], font.clone(), theme::muted_ink());
                    ui.painter().text(egui::pos2(x, column.top() - 2.0), egui::Align2::CENTER_BOTTOM, n.to_string(), font, if look::look().light { theme::ink() } else { Color32::WHITE });
                }
            });
            section(ui, "Showcase", |ui| self.showcase(ui));
            section(ui, "Closest to 100%", |ui| {
                let mut close: Vec<_> = counts.iter().filter(|c| c.1 < c.2).collect();
                close.sort_by(|a, b| (b.1 * a.2).cmp(&(a.1 * b.2)));
                for (id, d, t) in close.into_iter().take(5) {
                    line(ui, id, vec2(46.0, 34.0), self.title(id, "", 14.0), *d, *t, format!("{}%  ({} left)", 100 * d / t, t - d));
                }
            });
            section(ui, "Franchises", |ui| for f in self.folders() {
                let ids = self.members(&f);
                let (d, t) = self.count(&ids);
                let art = s(&self.prof()["folder_art"][&f]);
                let art = if art.is_empty() { ids.first().cloned().unwrap_or_default() } else { art };
                line(ui, &art, vec2(46.0, 34.0), fx::title_job("", &f, "", Some(&f), self.hue(Some(&f)), 14.0), d, t, view::percent(d, t));
            });
            theme::list_end(ui);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn months_have_names() {
        let utc = |ts| date_in(Some(&Zone::default()), ts);
        let (y, m, d) = utc(1_798_200_000.0);
        assert_eq!((y, m, d), (2026, 12, 25));
        assert_eq!((MONTHS[(m + 11).rem_euclid(12) as usize], MONTHS[m.rem_euclid(12) as usize]), ("Dec", "Jan"));
        assert_eq!((utc(0.0), utc(1_709_164_800.0)), ((1970, 1, 1), (2024, 2, 29)));
    }
    #[test]
    fn days_start_at_local_midnight() {
        // Paris: the clocks change on the last Sunday of October and March
        let paris = Zone { bias: -60, winter: [0, 10, 0, 5, 3, 0, 0, 0], summer: [0, 3, 0, 5, 2, 0, 0, 0], summer_bias: -60, ..Default::default() };
        let days = [1_748_209_920.0, 1_748_213_520.0, 1_763_161_140.0, 1_763_161_260.0].map(|ts| date_in(Some(&paris), ts));
        // 25 May 23:52, 26 May 00:52, 14 November 23:59, 15 November 00:01
        assert_eq!(days, [(2025, 5, 25), (2025, 5, 26), (2025, 11, 14), (2025, 11, 15)]);
    }
    #[test]
    fn years_and_lists_count_the_right_achievements() {
        let (tx, rx) = mpsc::channel();
        let (old, older) = (1_709_208_000.0, 1_704_110_400.0); // noon on 29 February and 1 January 2024
        let d = json!({"profile": "p", "profiles": {"p": {"games": {"1": {"done": {"a": older, "b": old, "c": now(), "gone": 1.0}}}}},
            "games": {"1": {"name": "Game", "achievements": [{"id": "a", "name": "A"}, {"id": "b", "name": "B"}, {"id": "c", "name": "C"}, {"id": "d", "name": "D"}]}}});
        let app = App::blank(d, tx, rx);
        let (per, years) = app.months(Some(2024));
        assert_eq!((per[0], per[1], per.iter().sum::<usize>()), (1, 1, 2));
        assert_eq!(years, [date(now()).0, 2024]);
        let last = app.months(None).0;
        assert_eq!((last[11], last.iter().sum::<usize>()), (1, 1));
        let ids = |p, q| app.pile(p, q).iter().map(|x| x.1).collect::<Vec<_>>();
        assert_eq!((ids(Pile::Unlocked, ""), ids(Pile::ToGo, ""), ids(Pile::Unlocked, "b"), ids(Pile::ToGo, "game")), (vec![2, 1, 0], vec![3], vec![1], vec![3]));
    }
    #[test]
    fn guides_fall_back_to_a_web_search() {
        assert!(guide("620", "Portal 2", true).starts_with("https://steamcommunity.com/app/620/guides"));
        for (id, on_steam) in [("620", false), ("other-1", true)] { assert_eq!(guide(id, "Portal™ 2", on_steam), "https://duckduckgo.com/?q=%22Portal%202%22%20achievements%20guide"); }
    }
}