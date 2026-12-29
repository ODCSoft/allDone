//! How rare an achievement is, in six categories. The share of players stays in the save, to sort the lists precisely.
use super::*;
use egui::{pos2, Align2, Painter, Pos2, Rect, Shape, Stroke};

/// Name, the share of players it starts under, how to say that, and a share in its middle.
const ALL: [(&str, f64, &str, f64); 6] = [
    ("Common", 101.0, "at least half", 70.0),
    ("Uncommon", 50.0, "fewer than half", 35.0),
    ("Rare", 25.0, "fewer than 1 in 4", 16.0),
    ("Epic", 10.0, "fewer than 1 in 10", 7.0),
    ("Legendary", 5.0, "fewer than 1 in 20", 2.5),
    ("Mythic", 1.0, "fewer than 1 in 100", 0.5),
];
fn grade(share: f64) -> usize { ALL.iter().rposition(|c| share < c.1).unwrap_or(0) }

/// The category of an achievement, when its share is known.
pub fn of(a: &Value) -> Option<usize> { a["percent"].as_f64().map(grade) }
pub fn name(n: usize) -> &'static str { ALL[n].0 }
/// What the category means, and whose players it counts.
pub fn hint(a: &Value) -> String {
    let who = match a["percent_from"].as_str() {
        Some(extra::FILE) => "players, from your JSON file".into(),
        Some("Steam") | None => "players on Steam".into(),
        Some(site) => format!("{site} members who track this game"),
    };
    of(a).map(|n| format!("Unlocked by {} of the {who}", ALL[n].2)).unwrap_or_default()
}
/// From a JSON file: a category, or a percentage written 4.5, "4.5%" or "4,5 %".
pub fn read(v: &Value) -> Option<f64> {
    let text = v.as_str().map(str::trim);
    if let Some(c) = text.and_then(|t| ALL.iter().find(|c| c.0.eq_ignore_ascii_case(t))) { return Some(c.3); }
    v.as_f64().or_else(|| text?.trim_end_matches('%').trim_end().replace(',', ".").parse().ok()).filter(|p| (0.0..=100.0).contains(p))
}
pub fn pick(n: usize, l: &look::Look) -> Color32 { [l.muted, l.hues[6], l.hues[1], l.hues[4], l.hues[0], l.hues[2]][n] }
pub fn colour(n: usize) -> Color32 { pick(n, look::look()) }
/// For dark pictures, whatever the theme.
pub fn pale(n: usize) -> Color32 { look::LOOKS.iter().find(|l| l.key == "glass").map_or(Color32::WHITE, |l| pick(n, l)) }
/// A small gem and the name of the category, ending at `right`. Gives the room taken.
pub fn paint(p: &Painter, right: Pos2, n: usize, size: f32, colour: Color32) -> Rect {
    let text = p.text(right, Align2::RIGHT_CENTER, name(n), theme::brand(size), colour);
    let half = size * 0.36;
    let c = pos2(text.left() - 6.0 - half, right.y);
    let gem = |k: f32| vec![c - vec2(0.0, half * k), c + vec2(half * k, 0.0), c + vec2(0.0, half * k), c - vec2(half * k, 0.0)];
    // too small for a diamond made of big pixels
    if pixel::on() { p.rect_filled(Rect::from_center_size(c, vec2(half, half) * 1.4), 0.0, colour); } else { p.add(Shape::convex_polygon(gem(1.0), colour, Stroke::NONE)); }
    text.union(Rect::from_center_size(c, vec2(half, half) * 2.0))
}
/// The same, as part of a page.
pub fn badge(ui: &mut egui::Ui, a: &Value, size: f32, colour: impl Fn(Color32) -> Color32) {
    let Some(n) = of(a) else { return };
    let width = ui.painter().layout_no_wrap(name(n).into(), theme::brand(size), Color32::WHITE).size().x + 6.0 + size * 0.72;
    let (r, resp) = ui.allocate_exact_size(vec2(width, size + 8.0), Sense::hover());
    paint(ui.painter(), r.right_center(), n, size, colour(self::colour(n)));
    resp.on_hover_text(hint(a));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_share_has_its_category() {
        for (share, want) in [(100.0, "Common"), (50.0, "Common"), (49.9, "Uncommon"), (25.0, "Uncommon"), (24.9, "Rare"), (10.0, "Rare"), (9.9, "Epic"), (5.0, "Epic"), (4.9, "Legendary"), (1.0, "Legendary"), (0.9, "Mythic"), (0.0, "Mythic")] {
            assert_eq!(name(grade(share)), want, "{share}");
        }
        // a category written in a file is read back as itself
        for (n, c) in ALL.iter().enumerate() { assert_eq!(read(&json!(c.0.to_uppercase())).map(grade), Some(n)); }
        assert_eq!(hint(&json!({"percent": 7, "percent_from": "TrueTrophies"})), "Unlocked by fewer than 1 in 10 of the TrueTrophies members who track this game");
        assert_eq!((of(&json!({})), hint(&json!({}))), (None, String::new()));
    }
}