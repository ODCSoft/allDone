//! Profile page and the map / guide links.
use super::*;

fn enc(t: &str) -> String { t.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
fn open(ui: &egui::Ui, url: String) { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
pub fn open_map(ui: &egui::Ui, name: &str) { open(ui, format!("https://duckduckgo.com/?q={}", enc(&format!("site:mapgenie.io {name}")))); }
pub fn open_guide(ui: &egui::Ui, id: &str, name: &str) {
    open(ui, if id.parse::<u64>().is_ok() { format!("https://steamcommunity.com/app/{id}/guides/?searchText=achievement") }
        else { format!("https://duckduckgo.com/?q={}", enc(&format!("{name} achievement guide"))) });
}
pub fn open_true(ui: &egui::Ui, name: &str) { open(ui, if name.is_empty() { "https://www.truetrophies.com/".into() } else { format!("https://www.truetrophies.com/searchresults.aspx?search={}", enc(name)) }); }
/// (year, month) of a Unix time, in UTC.
fn month(ts: f64) -> (i64, i64) {
    let z = (ts / 86400.0) as i64 + 719468;
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + z.div_euclid(146097) * 400 + i64::from(m <= 2), m)
}
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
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
    /// Unlocked achievements of this profile, rarest first: (share of players, game, achievement).
    fn rarest(&self) -> Vec<(f64, String, &Value)> {
        let mut all: Vec<_> = self.mine().into_iter().flat_map(|id| {
            let done = &self.prof()["games"][&id]["done"];
            self.d["games"][&id]["achievements"].as_array().into_iter().flatten()
                .filter(|a| done.get(s(&a["id"])).is_some())
                .filter_map(|a| Some((a["percent"].as_f64()?, id.clone(), a))).collect::<Vec<_>>()
        }).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all
    }
    pub fn stats_page(&mut self, ui: &mut egui::Ui) {
        let mine = self.mine();
        let counts: Vec<(String, usize, usize)> = mine.iter().map(|i| { let (d, t) = self.count(std::slice::from_ref(i)); (i.clone(), d, t) }).collect();
        let (done, total) = self.count(&mine);
        let complete = counts.iter().filter(|c| c.2 > 0 && c.1 == c.2).count();
        egui::ScrollArea::vertical().id_source("stats").auto_shrink([false, false]).show(ui, |ui| {
            let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 220.0), Sense::hover());
            let current = self.grinding();
            look::hero(ui.painter(), area);
            self.banner(ui, area);
            let p = ui.painter();
            let share = done as f32 / total.max(1) as f32;
            theme::paint_bar(p, egui::Rect::from_min_size(area.left_bottom() - vec2(0.0, 12.0), vec2(area.width(), 12.0)), share * theme::grow(ui.ctx()), fx::fill(done, total));
            let text = |at, anchor, t: String, size| { p.text(at, anchor, t, theme::brand(size), Color32::WHITE); };
            let big = p.text(area.left_top() + vec2(20.0, 14.0), egui::Align2::LEFT_TOP, view::percent(done, total), theme::brand(76.0), Color32::WHITE);
            text(egui::pos2(big.right() + 28.0, area.top() + 22.0), egui::Align2::LEFT_TOP, self.who(), 40.0);
            for (i, (value, label)) in [(mine.len(), "games"), (complete, "completed"), (done, "unlocked"), (total - done, "to go")].into_iter().enumerate() {
                let at = area.left_bottom() + vec2(22.0 + 115.0 * i as f32, -66.0);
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
            let (y, m) = month(now());
            let mut per = [0usize; 12];
            for id in &mine {
                let done = &self.prof()["games"][id]["done"];
                for ts in self.d["games"][id]["achievements"].as_array().into_iter().flatten().filter_map(|a| done[s(&a["id"])].as_f64()) {
                    let (yy, mm) = month(ts);
                    let ago = (y - yy) * 12 + m - mm;
                    if (0..12).contains(&ago) { per[11 - ago as usize] += 1; }
                }
            }
            section(ui, "Unlocked per month (last 12)", |ui| {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::hover());
                let (w, top) = (r.width() / 12.0, per.iter().copied().max().unwrap_or(0).max(1) as f32 / theme::grow(ui.ctx()).max(0.001));
                let base = r.bottom() - 22.0;
                ui.painter().hline(r.x_range(), base, egui::Stroke::new(1.0, if look::look().flat { Color32::from_gray(60) } else { theme::line() }));
                for (i, n) in per.iter().enumerate() {
                    let x = r.left() + w * (i as f32 + 0.5);
                    let column = egui::Rect::from_min_max(egui::pos2(x - 24.0f32.min(w * 0.35), base - *n as f32 / top * 100.0), egui::pos2(x + 24.0f32.min(w * 0.35), base));
                    ui.painter().rect_filled(column, 0.0, look::look().fills[1]);
                    if *n > 0 { look::shine(ui.painter(), column, 0.0); }
                    let font = egui::FontId::proportional(13.0);
                    ui.painter().text(egui::pos2(x, r.bottom()), egui::Align2::CENTER_BOTTOM, MONTHS[(m + i as i64).rem_euclid(12) as usize], font.clone(), theme::muted_ink());
                    ui.painter().text(egui::pos2(x, column.top() - 2.0), egui::Align2::CENTER_BOTTOM, n.to_string(), font, if look::look().light { theme::ink() } else { Color32::WHITE });
                }
            });
            section(ui, "Rarest achievements", |ui| {
                let rare = self.rarest();
                if rare.is_empty() { ui.label(theme::muted("Unlock achievements to see your rarest ones. Lists that do not say how rare they are cannot appear here.")); }
                for (n, (_, id, a)) in rare.into_iter().take(10).enumerate() {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(28.0, 44.0), Sense::hover());
                        ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, n + 1, theme::brand(16.0), theme::muted_ink());
                        let icon = icon_file(&s(&a["icon"]));
                        if icon.exists() { ui.add(egui::Image::new(format!("file://{}", icon.display())).fit_to_exact_size(vec2(44.0, 44.0)).rounding(theme::icon_corner(ui))); } else { view::placeholder(ui, true); }
                        let (share, whose) = view::rarity(a).unwrap_or_default();
                        let (tag, hover) = ui.allocate_exact_size(vec2(64.0, 44.0), Sense::hover());
                        hover.on_hover_text(whose);
                        ui.painter().text(tag.center(), egui::Align2::CENTER_CENTER, share, theme::brand(16.0), look::look().tones[1]);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.add(egui::Label::new(theme::title(s(&a["name"]), 14.0)).truncate(true));
                            ui.add(egui::Label::new(theme::muted(format!("{}   ·   {}", self.name(&id), s(&a["desc"])))).truncate(true));
                        });
                    });
                }
            });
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
    fn rarest_lists_only_unlocked_ones_in_order() {
        let (tx, rx) = mpsc::channel();
        let d = json!({"profile": "p", "profiles": {"p": {"games": {"1": {"done": {"a": 1.0, "b": 1.0, "d": 1.0}}}}},
            "games": {"1": {"name": "G", "achievements": [{"id": "a", "percent": 40.0}, {"id": "b", "percent": 0.5}, {"id": "c", "percent": 0.1}, {"id": "d"}]}}});
        let app = App::blank(d, tx, rx);
        assert_eq!(app.rarest().iter().map(|r| s(&r.2["id"])).collect::<Vec<_>>(), ["b", "a"]);
    }
    #[test]
    fn months_have_names() {
        let (_, m) = month(1_798_200_000.0); // 25 December 2026
        assert_eq!((MONTHS[(m + 11).rem_euclid(12) as usize], MONTHS[m.rem_euclid(12) as usize]), ("Dec", "Jan"));
    }
}