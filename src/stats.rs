//! Profile page and the map / guide links.
use super::*;

fn enc(t: &str) -> String { t.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
fn open(ui: &egui::Ui, url: String) { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
pub fn open_map(ui: &egui::Ui, name: &str) { open(ui, format!("https://duckduckgo.com/?q={}", enc(&format!("site:mapgenie.io {name}")))); }
pub fn open_guide(ui: &egui::Ui, id: &str, name: &str) {
    open(ui, if id.parse::<u64>().is_ok() { format!("https://steamcommunity.com/app/{id}/guides/?searchText=achievement") }
        else { format!("https://duckduckgo.com/?q={}", enc(&format!("{name} achievement guide"))) });
}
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
fn bar(ui: &mut egui::Ui, label: egui::text::LayoutJob, part: usize, whole: usize, text: String) {
    ui.add(egui::Label::new(label).truncate(true));
    ui.add(egui::ProgressBar::new(part as f32 / whole.max(1) as f32).text(text).fill(Color32::from_rgb(79, 107, 255)));
}
impl App {
    pub fn stats_page(&mut self, ui: &mut egui::Ui) {
        let blue = Color32::from_rgb(91, 140, 255);
        let mine = self.mine();
        let counts: Vec<(String, usize, usize)> = mine.iter().map(|i| { let (d, t) = self.count(std::slice::from_ref(i)); (i.clone(), d, t) }).collect();
        let (done, total) = self.count(&mine);
        let complete = counts.iter().filter(|c| c.2 > 0 && c.1 == c.2).count();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let slot = ui.painter().add(egui::Shape::Noop);
            let banner = egui::Frame::none().inner_margin(14.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(120.0, 120.0), Sense::hover());
                    let share = done as f32 / total.max(1) as f32;
                    let arc = |to: f32| (0..=(to * 90.0) as usize).map(|i| r.center() + 52.0 * egui::Vec2::angled(i as f32 / 90.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2)).collect::<Vec<_>>();
                    ui.painter().add(egui::Shape::line(arc(1.0), egui::Stroke::new(9.0, Color32::from_gray(40))));
                    ui.painter().add(egui::Shape::line(arc(share), egui::Stroke::new(9.0, blue)));
                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, format!("{:.0}%", share * 100.0), egui::FontId::proportional(24.0), Color32::WHITE);
                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        ui.add_space(18.0);
                        ui.label(RichText::new(self.who()).font(egui::FontId::new(32.0, egui::FontFamily::Name("brand".into()))).color(Color32::WHITE));
                        ui.label(RichText::new("Achievement hunter").weak());
                        ui.horizontal(|ui| for (value, label) in [(mine.len(), "games"), (complete, "completed"), (done, "unlocked"), (total - done, "to go")] {
                            ui.label(RichText::new(value.to_string()).size(20.0).strong());
                            ui.label(RichText::new(label).weak());
                            ui.add_space(14.0);
                        });
                    });
                });
            });
            let area = banner.response.rect;
            let mut layers = vec![egui::Shape::rect_filled(area, 0.0, Color32::from_rgb(21, 23, 29))];
            let art = self.grinding().and_then(|id| view::banner_art(ui.ctx(), &id, area));
            let picture = art.as_ref().map_or(egui::Rect::from_min_max(egui::pos2(area.center().x, area.top()), area.max), |a| a.1);
            layers.extend(art.map(|a| a.0));
            if self.opt("shine") {
                layers.push(fx::iridescent(area, ui.input(|i| i.time) as f32));
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
            }
            // the fade sits above the shader so the text stays readable
            layers.push(view::fade_from_left(area, picture));
            ui.painter().set(slot, egui::Shape::Vec(layers));
            ui.add_space(14.0);
            ui.heading("Currently doing");
            match self.grinding() {
                Some(id) => {
                    let (d, t) = self.count(std::slice::from_ref(&id));
                    bar(ui, self.title(&id, "", 16.0), d, t, format!("{d}/{t}"));
                    if ui.button("Open currentGame").clicked() { self.being = true; self.stats = false; }
                }
                None => { ui.label("No currentGame chosen."); }
            }
            ui.add_space(14.0);
            ui.heading("Unlocked per month (last 12)");
            let (y, m) = month(now());
            let mut per = [0usize; 12];
            for id in &mine {
                for ts in self.prof()["games"][id]["done"].as_object().into_iter().flat_map(|o| o.values()).filter_map(Value::as_f64) {
                    let (yy, mm) = month(ts);
                    let ago = (y - yy) * 12 + m - mm;
                    if (0..12).contains(&ago) { per[11 - ago as usize] += 1; }
                }
            }
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 160.0), Sense::hover());
            let (w, top) = (r.width() / 12.0, per.iter().copied().max().unwrap_or(0).max(1) as f32);
            for (i, n) in per.iter().enumerate() {
                let x = r.left() + w * i as f32;
                let h = *n as f32 / top * 115.0;
                let column = egui::Rect::from_min_max(egui::pos2(x + 6.0, r.bottom() - 20.0 - h), egui::pos2(x + w - 6.0, r.bottom() - 20.0));
                ui.painter().rect_filled(column, 3.0, blue);
                let font = egui::FontId::proportional(11.0);
                let name = ((m - 12 + i as i64).rem_euclid(12) + 1).to_string();
                ui.painter().text(egui::pos2(x + w / 2.0, r.bottom()), egui::Align2::CENTER_BOTTOM, name, font.clone(), Color32::GRAY);
                ui.painter().text(egui::pos2(x + w / 2.0, column.top() - 2.0), egui::Align2::CENTER_BOTTOM, n.to_string(), font, Color32::WHITE);
            }
            ui.add_space(14.0);
            ui.heading("Closest to 100%");
            let mut close: Vec<_> = counts.iter().filter(|c| c.1 < c.2).collect();
            close.sort_by(|a, b| (b.1 * a.2).cmp(&(a.1 * b.2)));
            for (id, d, t) in close.into_iter().take(5) { bar(ui, self.title(id, "", 14.0), *d, *t, format!("{}%  ({} left)", 100 * d / t, t - d)); }
            ui.add_space(14.0);
            ui.heading("Franchises");
            for f in self.folders() {
                let (d, t) = self.count(&self.members(&f));
                bar(ui, fx::title_job("", &f, "", Some(&f), self.hue(Some(&f)), 14.0), d, t, format!("{}%", 100 * d / t.max(1)));
            }
        });
    }
}
