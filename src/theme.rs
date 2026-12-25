//! Square, flat look: hard edges, thick lines, two status colours.
use super::*;
use egui::{Align2, FontFamily, FontId, Rect, Stroke, TextStyle};

pub const BG: Color32 = Color32::from_rgb(12, 12, 13);
pub const SURFACE: Color32 = Color32::from_rgb(24, 24, 26);
pub const LINE: Color32 = Color32::from_rgb(70, 70, 74);
pub const MUTED: Color32 = Color32::from_rgb(172, 172, 178);
pub const INK: Color32 = Color32::from_rgb(241, 242, 245);
pub const RED: Color32 = Color32::from_rgb(255, 110, 100);
/// Dark enough for white text on top.
pub const SELECTED: Color32 = Color32::from_rgb(44, 88, 226);
/// Under the pointer, or open.
pub const HOT: Color32 = Color32::from_rgb(54, 54, 60);
/// Smallest height of anything clickable.
pub const TARGET: f32 = 36.0;

pub fn brand(size: f32) -> FontId { FontId::new(size, FontFamily::Name("brand".into())) }
pub fn edge(c: Color32) -> Stroke { Stroke::new(2.0, c) }

pub fn apply(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    f.font_data.insert("poppins".into(), egui::FontData::from_static(include_bytes!("../assets/Poppins-SemiBold.ttf")));
    // symbols missing from Poppins come from the built-in fonts
    let mut family = vec!["poppins".to_string()];
    let body = f.families.get_mut(&FontFamily::Proportional).expect("built-in family");
    body.push("Hack".into()); // arrows and dots
    family.extend(body.iter().cloned());
    f.families.insert(FontFamily::Name("brand".into()), family);
    ctx.set_fonts(f);

    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    v.extreme_bg_color = Color32::from_rgb(4, 4, 5);
    v.window_rounding = 0.0.into();
    v.menu_rounding = 0.0.into();
    v.window_stroke = edge(INK);
    // a hard block instead of a soft shadow
    v.window_shadow = egui::epaint::Shadow { offset: vec2(8.0, 8.0), blur: 0.0, spread: 0.0, color: SELECTED };
    v.popup_shadow = egui::epaint::Shadow { offset: vec2(4.0, 4.0), blur: 0.0, spread: 0.0, color: SELECTED };
    v.selection.bg_fill = SELECTED;
    v.selection.stroke = edge(Color32::WHITE);
    v.error_fg_color = RED;
    let w = &mut v.widgets;
    for (state, fill, line, text) in [(&mut w.noninteractive, SURFACE, LINE, INK), (&mut w.inactive, Color32::from_rgb(34, 34, 37), LINE, INK),
        (&mut w.hovered, Color32::from_rgb(54, 54, 60), INK, Color32::WHITE), (&mut w.active, SELECTED, Color32::WHITE, Color32::WHITE), (&mut w.open, Color32::from_rgb(54, 54, 60), INK, Color32::WHITE)] {
        state.rounding = 0.0.into();
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = edge(line);
        state.fg_stroke = Stroke::new(1.5, text);
        state.expansion = 0.0;
    }
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.text_styles.insert(TextStyle::Body, FontId::proportional(15.0));
        s.text_styles.insert(TextStyle::Button, brand(13.5));
        s.text_styles.insert(TextStyle::Heading, brand(20.0));
        s.spacing.button_padding = vec2(14.0, 6.0);
        s.spacing.interact_size.y = TARGET;
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.window_margin = egui::Margin::same(16.0);
        s.spacing.menu_margin = egui::Margin::same(8.0);
        (s.spacing.icon_width, s.spacing.icon_width_inner, s.spacing.icon_spacing) = (22.0, 12.0, 10.0);
    });
}

// Transitions. All short, so nothing ever waits for them.
/// Turns every transition on or off.
pub fn set_motion(ctx: &egui::Context, on: bool) {
    let id = egui::Id::new("motion");
    if ctx.data(|m| m.get_temp(id)) == Some(on) { return; }
    ctx.data_mut(|m| m.insert_temp(id, on));
    ctx.style_mut(|s| s.animation_time = if on { 0.15 } else { 0.0 });
}
fn span(ctx: &egui::Context, seconds: f32) -> f32 {
    if ctx.data(|m| m.get_temp(egui::Id::new("motion")).unwrap_or(true)) { seconds } else { 0.001 }
}
fn ease(t: f32) -> f32 { t * t * (3.0 - 2.0 * t) }
/// 0 to 1 and back, smoothly, as `on` changes.
pub fn glide(ctx: &egui::Context, id: egui::Id, on: bool) -> f32 { ease(ctx.animate_bool_with_time(id, on, span(ctx, 0.18))) }
pub fn mix(a: Color32, b: Color32, k: f32) -> Color32 {
    let (a, b) = (a.to_array(), b.to_array());
    let c: [u8; 4] = std::array::from_fn(|n| (a[n] as f32 + (b[n] as f32 - a[n] as f32) * k).round() as u8);
    Color32::from_rgba_premultiplied(c[0], c[1], c[2], c[3])
}
fn progress(ctx: &egui::Context, start: f64, seconds: f32) -> f32 {
    let k = ((ctx.input(|i| i.time) - start) as f32 / span(ctx, seconds)).clamp(0.0, 1.0);
    if k < 1.0 { ctx.request_repaint(); }
    k
}
/// Fades in and settles whatever comes next in `ui` each time `key` changes. "page" is the outer slot.
pub fn appear(ui: &mut egui::Ui, slot: &str, key: &str) {
    let (id, now) = (egui::Id::new(slot), ui.input(|i| i.time));
    let start = ui.data_mut(|m| match m.get_temp::<(String, f64)>(id) {
        Some((k, t)) if k == key => t,
        _ => { m.insert_temp(id, (key.to_string(), now)); now }
    });
    let k = ease(progress(ui.ctx(), start, 0.2));
    let shown = egui::Id::new("page-opacity");
    let outer = if slot == "page" { ui.data_mut(|m| m.insert_temp(shown, k)); 1.0 } else { ui.data(|m| m.get_temp(shown).unwrap_or(1.0f32)) };
    ui.set_opacity(k * outer);
    ui.add_space(14.0 * (1.0 - k));
}
/// Bars and columns fill up from zero when a page opens.
pub fn grow(ctx: &egui::Context) -> f32 {
    let Some((_, start)) = ctx.data(|m| m.get_temp::<(String, f64)>(egui::Id::new("page"))) else { return 1.0 };
    1.0 - (1.0 - progress(ctx, start, 0.55)).powi(3)
}
/// Windows and menus rise into place when they open. Call it once they are all drawn.
pub fn raise_windows(ctx: &egui::Context) {
    let (id, now) = (egui::Id::new("raised"), ctx.input(|i| i.time));
    let old: Vec<(egui::LayerId, f64)> = ctx.data(|m| m.get_temp(id)).unwrap_or_default();
    let open: Vec<_> = ctx.memory(|m| m.areas().visible_layer_ids()).into_iter()
        .filter(|l| matches!(l.order, egui::Order::Middle | egui::Order::Foreground))
        .map(|l| (l, old.iter().find(|o| o.0 == l).map_or(now, |o| o.1))).collect();
    for (layer, start) in &open {
        let k = 1.0 - (1.0 - progress(ctx, *start, 0.2)).powi(3);
        ctx.set_transform_layer(*layer, egui::emath::TSTransform::from_translation(vec2(0.0, 24.0 * (1.0 - k))));
    }
    ctx.data_mut(|m| m.insert_temp(id, open));
}

pub fn title(text: impl Into<String>, size: f32) -> RichText { RichText::new(text).font(brand(size)).color(INK) }
pub fn muted(text: impl Into<String>) -> RichText { RichText::new(text).color(MUTED) }
pub fn card() -> egui::Frame { egui::Frame::none().fill(SURFACE).stroke(edge(LINE)).inner_margin(14.0) }
/// Dialog that opens in the middle of the app.
pub fn window(ctx: &egui::Context, name: impl Into<egui::WidgetText>) -> egui::Window<'static> {
    egui::Window::new(name).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center())
}
/// The one main action of a screen.
pub fn primary(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).font(brand(13.5)).color(Color32::BLACK)).fill(INK).min_size(vec2(0.0, TARGET))
}
/// An action that cannot be undone.
pub fn danger(text: &str) -> egui::Button<'static> { primary(text).fill(RED) }
/// Text field tall enough to click easily, its text centred.
pub fn field(text: &mut String) -> egui::TextEdit<'_> { egui::TextEdit::singleline(text).margin(vec2(10.0, 9.0)) }
/// Progress bar: orange under way, blue when finished.
pub fn bar(ui: &mut egui::Ui, width: f32, height: f32, done: usize, total: usize) {
    let (r, resp) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let part = ui.ctx().animate_value_with_time(resp.id, done as f32 / total.max(1) as f32, span(ui.ctx(), 0.3));
    paint_bar(ui.painter(), r, part * grow(ui.ctx()), fx::tone(done, total));
}
pub fn paint_bar(p: &egui::Painter, r: Rect, part: f32, colour: Color32) {
    p.rect_filled(r, 0.0, Color32::from_rgb(52, 52, 56));
    p.rect_filled(Rect::from_min_size(r.min, vec2(r.width() * part.clamp(0.0, 1.0), r.height())), 0.0, colour);
}
pub fn loading(ui: &mut egui::Ui, name: &str, part: f32) {
    ui.add(egui::ProgressBar::new(part).rounding(0.0).desired_width(ui.available_width().min(300.0)).fill(SELECTED).text(format!("{:.0}%  {name}", part * 100.0)));
}
/// Drawn icon with its name. Used full width in the sidebar and as a button on game pages.
pub fn action(ui: &mut egui::Ui, icon: &str, label: &str, on: bool, full: bool) -> egui::Response {
    let text = ui.painter().layout_no_wrap(label.into(), brand(13.5), INK);
    let width = if full { ui.available_width() } else { text.size().x + 52.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(width, TARGET), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, on, label));
    let hot = glide(ui.ctx(), resp.id.with("hot"), resp.hovered() || resp.has_focus());
    let on = glide(ui.ctx(), resp.id.with("on"), on);
    let rest = if full { Color32::TRANSPARENT } else { Color32::from_rgb(34, 34, 37) };
    ui.painter().rect_filled(r, 0.0, mix(mix(rest, HOT, hot), SELECTED, on));
    ui.painter().rect_stroke(r.shrink(1.0), 0.0, edge(mix(if full { Color32::TRANSPARENT } else { LINE }, INK, hot)));
    view::glyph(ui.painter(), icon, r.left_center() + vec2(22.0, 0.0), INK);
    ui.painter().galley(egui::pos2(r.left() + 40.0, r.center().y - text.size().y / 2.0), text, INK);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
/// What to show when a list has nothing in it.
pub fn empty(ui: &mut egui::Ui, head: &str, hint: &str) {
    ui.add_space(28.0);
    ui.label(title(head, 24.0));
    ui.label(muted(hint));
    ui.add_space(8.0);
}
/// Short text in a filled square label.
pub fn tag(ui: &mut egui::Ui, text: &str, fill: Color32) {
    let g = ui.painter().layout_no_wrap(text.into(), brand(12.0), Color32::BLACK);
    let (r, _) = ui.allocate_exact_size(g.size() + vec2(14.0, 6.0), Sense::hover());
    ui.painter().rect_filled(r, 0.0, fill);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, text, brand(12.0), Color32::BLACK);
}
