//! Profile page and the map / guide links.
use super::*;

fn enc(t: &str) -> String { t.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
fn open(ui: &egui::Ui, url: String) { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
pub fn open_map(ui: &egui::Ui, name: &str) { open(ui, format!("https://duckduckgo.com/?q={}", enc(&format!("site:mapgenie.io {name}")))); }
pub fn open_guide(ui: &egui::Ui, id: &str, name: &str) {
    open(ui, if id.parse::<u64>().is_ok() { format!("https://steamcommunity.com/app/{id}/guides/?searchText=achievement") }
        else { format!("https://duckduckgo.com/?q={}", enc(&format!("{name} achievement guide"))) });
}
pub fn open_true(ui: &egui::Ui, name: &str) { open(ui, format!("https://www.trueachievements.com/searchresults.aspx?search={}", enc(name))); }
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
fn section(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(12.0);
    view::panel().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(title).size(17.0).strong());
        ui.add_space(6.0);
        body(ui);
    });
}
/// Thumbnail, title, pill and a thin bar.
fn line(ui: &mut egui::Ui, art: &str, size: egui::Vec2, title: egui::text::LayoutJob, d: usize, t: usize, text: String) {
    ui.horizontal(|ui| {
        // cropped to fill the box, never stretched
        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
        view::fill_cover(ui, art, r);
        ui.vertical(|ui| {
            ui.add(egui::Label::new(title).truncate(true));
            ui.horizontal(|ui| {
                let ink = if d == t && t > 0 { Color32::WHITE } else { Color32::BLACK };
                egui::Frame::none().fill(fx::tone(d, t)).rounding(8.0).inner_margin(egui::Margin::symmetric(8.0, 2.0))
                    .show(ui, |ui| ui.label(RichText::new(text).color(ink).strong()));
                ui.add(egui::ProgressBar::new(d as f32 / t.max(1) as f32).desired_height(8.0).fill(fx::tone(d, t)));
            });
        });
    });
}
impl App {
    pub fn stats_page(&mut self, ui: &mut egui::Ui) {
        let mine = self.mine();
        let counts: Vec<(String, usize, usize)> = mine.iter().map(|i| { let (d, t) = self.count(std::slice::from_ref(i)); (i.clone(), d, t) }).collect();
        let (done, total) = self.count(&mine);
        let complete = counts.iter().filter(|c| c.2 > 0 && c.1 == c.2).count();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 220.0), Sense::hover());
            let current = self.grinding();
            self.play_banner(ui, area);
            let p = ui.painter();
            let centre = area.left_center() + vec2(100.0, 0.0);
            let share = done as f32 / total.max(1) as f32;
            let arc = |to: f32| (0..=(to * 90.0) as usize).map(|i| centre + 66.0 * egui::Vec2::angled(i as f32 / 90.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2)).collect::<Vec<_>>();
            p.add(egui::Shape::line(arc(1.0), egui::Stroke::new(12.0, Color32::from_gray(50))));
            p.add(egui::Shape::line(arc(share), egui::Stroke::new(12.0, fx::BLUE)));
            let text = |at, anchor, t: String, size| { p.text(at, anchor, t, egui::FontId::proportional(size), Color32::WHITE); };
            text(centre, egui::Align2::CENTER_CENTER, format!("{:.0}%", share * 100.0), 30.0);
            p.text(area.left_top() + vec2(200.0, 40.0), egui::Align2::LEFT_TOP, self.who(), egui::FontId::new(48.0, egui::FontFamily::Name("brand".into())), Color32::WHITE);
            for (i, (value, label)) in [(mine.len(), "games"), (complete, "completed"), (done, "unlocked"), (total - done, "to go")].into_iter().enumerate() {
                let at = area.left_bottom() + vec2(200.0 + 105.0 * i as f32, -55.0);
                text(at, egui::Align2::LEFT_CENTER, value.to_string(), 22.0);
                text(at + vec2(0.0, 22.0), egui::Align2::LEFT_CENTER, label.to_string(), 13.0);
            }
            section(ui, "▶  Currently doing", |ui| match current.clone() {
                Some(id) => {
                    let (d, t) = self.count(std::slice::from_ref(&id));
                    line(ui, &id, vec2(180.0, 110.0), self.title(&id, "", 18.0), d, t, format!("{d}/{t}"));
                    if ui.button("Open current game").clicked() { self.being = true; self.stats = false; }
                }
                None => { ui.label("No currentGame chosen."); }
            });
            let (y, m) = month(now());
            let mut per = [0usize; 12];
            for id in &mine {
                for ts in self.prof()["games"][id]["done"].as_object().into_iter().flat_map(|o| o.values()).filter_map(Value::as_f64) {
                    let (yy, mm) = month(ts);
                    let ago = (y - yy) * 12 + m - mm;
                    if (0..12).contains(&ago) { per[11 - ago as usize] += 1; }
                }
            }
            section(ui, "Unlocked per month (last 12)", |ui| {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::hover());
                let (w, top) = (r.width() / 12.0, per.iter().copied().max().unwrap_or(0).max(1) as f32);
                let base = r.bottom() - 22.0;
                ui.painter().hline(r.x_range(), base, egui::Stroke::new(1.0, Color32::from_gray(60)));
                for (i, n) in per.iter().enumerate() {
                    let x = r.left() + w * (i as f32 + 0.5);
                    let column = egui::Rect::from_min_max(egui::pos2(x - 24.0f32.min(w * 0.35), base - *n as f32 / top * 100.0), egui::pos2(x + 24.0f32.min(w * 0.35), base));
                    ui.painter().rect_filled(column, 3.0, fx::BLUE);
                    let font = egui::FontId::proportional(13.0);
                    ui.painter().text(egui::pos2(x, r.bottom()), egui::Align2::CENTER_BOTTOM, ((m - 12 + i as i64).rem_euclid(12) + 1).to_string(), font.clone(), Color32::GRAY);
                    ui.painter().text(egui::pos2(x, column.top() - 2.0), egui::Align2::CENTER_BOTTOM, n.to_string(), font, Color32::WHITE);
                }
            });
            section(ui, "◎  Closest to 100%", |ui| {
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
        });
    }
}
