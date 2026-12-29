//! Styles, transitions and shared widgets. The colours and shapes come from the theme in look.rs.
use super::*;
use egui::{Align2, FontFamily, FontId, Rect, Stroke, TextStyle};
use look::look;

pub fn line() -> Color32 { look().line }
pub fn muted_ink() -> Color32 { look().muted }
pub fn ink() -> Color32 { look().ink }
pub fn red() -> Color32 { look().red }
/// Selected text and tabs of the glass theme, before look.rs makes the tabs white.
pub const MARKED: Color32 = Color32::from_rgb(138, 116, 255);
/// Lists end a little above the status bar, clear of its shadow.
pub fn list_end(ui: &mut egui::Ui) { if !look().flat { ui.add_space(12.0); } }
/// Smallest height of anything clickable.
pub const TARGET: f32 = 36.0;
/// Space between the edge of a box and what is in it. Corners inside depend on it, see look::inside.
pub const WINDOW_GAP: f32 = 16.0;
pub const MENU_GAP: f32 = 8.0;
pub const CARD_GAP: f32 = 14.0;
pub const ROW_GAP: f32 = 10.0;
/// Menus are square where windows are.
pub fn menu_corner(l: &look::Look) -> f32 { if l.frame.se > 0.0 { l.radius + MENU_GAP } else { 0.0 } }
/// Corner of the buttons, fields and pictures at this place.
pub fn corner(ui: &egui::Ui) -> f32 { ui.visuals().widgets.inactive.rounding.nw }
pub fn set_corner(ui: &mut egui::Ui, round: f32) {
    let w = &mut ui.visuals_mut().widgets;
    for state in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] { state.rounding = round.into(); }
}
/// The same for achievement icons, which stay square in the themes with small corners.
pub fn icon_corner(ui: &egui::Ui) -> f32 { if look().key == "glass" { corner(ui) } else { 0.0 } }

/// Buttons and names use the font of the theme. Big titles use the typeface of allDone, except in the secret themes that have their own.
pub fn brand(big: f32) -> FontId {
    let family = if big < 17.0 || pixel::on() || vapor::on() { "brand" } else if kosmos::on() { "engraved" } else { "alldone" };
    FontId::new(size(big), FontFamily::Name(family.into()))
}
/// The name of the app, whose letters never change.
pub fn logo(size: f32) -> FontId { FontId::new(size, FontFamily::Name("alldone".into())) }
pub fn text(small: f32) -> FontId { FontId::proportional(size(small)) }
/// Sizes are the same in every theme, except that pixel letters only come in whole pixels.
pub fn size(wanted: f32) -> f32 { if pixel::on() { pixel_size(wanted, look::density()) } else { wanted } }
/// A pixel of the font is a tenth of its size.
pub fn pixel_size(wanted: f32, density: f32) -> f32 {
    let times = if wanted < 22.0 { 1.0 } else if wanted < 36.0 { 1.5 } else if wanted < 60.0 { 2.0 } else { 4.0 };
    ((2.0 * density).floor().max(1.0) * times).round() * 10.0 / density
}
pub fn edge(c: Color32) -> Stroke { Stroke::new(look().line_width, c) }

pub fn apply(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    f.font_data.insert("poppins".into(), egui::FontData::from_static(include_bytes!("../assets/Poppins-SemiBold.ttf")));
    // symbols missing from Poppins come from the built-in fonts
    let mut family = vec!["poppins".to_string()];
    let body = f.families.get_mut(&FontFamily::Proportional).expect("built-in family");
    body.push("Hack".into()); // arrows and dots
    family.extend(body.iter().cloned());
    let l = look();
    if pixel::on() {
        f.font_data.insert("pixel".into(), egui::FontData::from_static(include_bytes!("../assets/pixel.ttf")));
        for to in [&mut family, &mut *body] { to.insert(0, "pixel".into()); }
    }
    for (names, key, to) in [(l.brand, "theme-brand", &mut family), (l.body, "theme-body", body)] {
        if let Some(font) = look::window_font(names) {
            f.font_data.insert(key.into(), egui::FontData::from_owned(font));
            to.insert(0, key.into());
        }
    }
    // the typeface of allDone; the characters it lacks come from the others
    f.font_data.insert("alldone".into(), egui::FontData::from_static(include_bytes!("../assets/allDone.ttf")));
    f.families.insert(FontFamily::Name("alldone".into()), std::iter::once("alldone".to_string()).chain(family.iter().cloned()).collect());
    // the titles of Kosmos, with serifs
    let mut engraved = family.clone();
    if let Some(font) = kosmos::on().then(|| look::window_font(&["palab.ttf", "constanb.ttf", "georgiab.ttf"])).flatten() {
        f.font_data.insert("engraved".into(), egui::FontData::from_owned(font));
        engraved.insert(0, "engraved".into());
    }
    f.families.insert(FontFamily::Name("engraved".into()), engraved);
    // Every theme must have the same names: fonts arrive a frame after the theme, and egui panics on a name it lacks.
    f.families.insert(FontFamily::Name("brand".into()), family);
    ctx.set_fonts(f);

    let mut v = if l.light { egui::Visuals::light() } else { egui::Visuals::dark() };
    // other themes paint their own background behind the panels
    v.panel_fill = if l.flat { l.bg } else { Color32::TRANSPARENT };
    v.window_fill = l.window;
    v.extreme_bg_color = l.field;
    v.window_rounding = l.frame;
    v.menu_rounding = menu_corner(l).into();
    v.window_stroke = edge(match l.key { "xp" => Color32::from_rgb(8, 49, 180), "glass" => Color32::from_rgba_premultiplied(120, 120, 120, 120), "chrome" => Color32::from_rgb(138, 139, 145), "kosmos" => Color32::from_rgb(112, 96, 190), _ => l.ink });
    // a hard block instead of a soft shadow in the square theme
    let shadow = |far: f32| if l.flat || pixel::on() || vapor::on() { egui::epaint::Shadow { offset: vec2(far, far), blur: 0.0, spread: 0.0, color: if l.flat { l.selected } else if vapor::on() { l.selected.gamma_multiply(0.6) } else { Color32::from_black_alpha(130) } } }
        else { egui::epaint::Shadow { offset: vec2(0.0, far * 0.75), blur: far * 2.5, spread: 0.0, color: Color32::from_black_alpha(if l.key == "glass" { 40 } else { 80 }) } };
    v.window_shadow = shadow(8.0);
    v.popup_shadow = shadow(4.0);
    v.selection.bg_fill = if l.key == "glass" { MARKED } else { l.selected };
    v.selection.stroke = edge(l.on_selected);
    v.error_fg_color = l.red;
    let over = if l.light { l.ink } else { Color32::WHITE };
    let w = &mut v.widgets;
    for (state, fill, line, text) in [(&mut w.noninteractive, l.surface, l.line, l.ink), (&mut w.inactive, l.button, l.line, l.ink),
        (&mut w.hovered, l.hot, l.edge_hot, over), (&mut w.active, l.selected, Color32::WHITE, l.on_selected), (&mut w.open, l.hot, l.edge_hot, over)] {
        state.rounding = l.radius.into();
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = edge(line);
        state.fg_stroke = Stroke::new(1.5, text);
        state.expansion = 0.0;
    }
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.text_styles.insert(TextStyle::Body, text(15.0));
        s.text_styles.insert(TextStyle::Button, brand(13.5));
        s.text_styles.insert(TextStyle::Heading, brand(20.0));
        s.spacing.button_padding = vec2(14.0, 6.0);
        s.spacing.interact_size.y = TARGET;
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.window_margin = egui::Margin::same(WINDOW_GAP);
        s.spacing.menu_margin = egui::Margin::same(MENU_GAP);
        (s.spacing.icon_width, s.spacing.icon_width_inner, s.spacing.icon_spacing) = (22.0, 12.0, 10.0);
    });
}

// Transitions. All short, so nothing ever waits for them.
/// Turns every transition on or off.
pub fn moving(ctx: &egui::Context) -> bool { ctx.data(|m| m.get_temp(egui::Id::new("motion")).unwrap_or(true)) }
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
pub fn progress(ctx: &egui::Context, start: f64, seconds: f32) -> f32 {
    let k = ((ctx.input(|i| i.time) - start) as f32 / span(ctx, seconds)).clamp(0.0, 1.0);
    if k < 1.0 { ctx.request_repaint(); }
    k
}
/// Follows a value that jumps, smoothly.
pub fn follow(ctx: &egui::Context, id: egui::Id, value: f32) -> f32 { ctx.animate_value_with_time(id, value, span(ctx, 0.3)) }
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

pub fn title(text: impl Into<String>, size: f32) -> RichText { RichText::new(text).font(brand(size)).color(ink()) }
pub fn muted(text: impl Into<String>) -> RichText { RichText::new(text).color(muted_ink()) }
/// A box on a page. What is in it gets corners that fit its own.
pub fn card<R>(ui: &mut egui::Ui, gap: f32, body: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> { rounded(ui, look().card, gap, body) }
/// The same box inside a window.
pub fn window_card<R>(ui: &mut egui::Ui, gap: f32, body: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> { rounded(ui, look::inside(look().frame.nw, WINDOW_GAP, look().card), gap, body) }
fn rounded<R>(ui: &mut egui::Ui, round: f32, gap: f32, body: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> {
    egui::Frame::none().fill(look().surface).stroke(edge(line())).rounding(round).inner_margin(gap).show(ui, |ui| {
        set_corner(ui, look::inside(round, gap, look().radius));
        body(ui)
    })
}
/// Title of a dialog.
pub fn caption(name: impl Into<egui::WidgetText>) -> egui::WidgetText { name.into().color(look().bar_ink) }
/// Dialog that opens in the middle of the app.
pub fn window(ctx: &egui::Context, name: impl Into<egui::WidgetText>) -> egui::Window<'static> {
    egui::Window::new(caption(name)).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center())
}
/// The one main action of a screen.
pub fn primary(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).font(brand(13.5)).color(look().on_primary)).fill(look().primary).min_size(vec2(0.0, TARGET))
}
/// An action that cannot be undone.
pub fn danger(text: &str) -> egui::Button<'static> { primary(text).fill(red()) }
/// Text field tall enough to click easily, its text centred.
pub fn field(text: &mut String) -> egui::TextEdit<'_> { egui::TextEdit::singleline(text).margin(vec2(10.0, 9.0)) }
/// Progress bar: orange under way, blue when finished.
pub fn bar(ui: &mut egui::Ui, width: f32, height: f32, done: usize, total: usize) {
    let (r, resp) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let part = ui.ctx().animate_value_with_time(resp.id, done as f32 / total.max(1) as f32, span(ui.ctx(), 0.3));
    paint_bar(ui.painter(), r, part * grow(ui.ctx()), fx::fill(done, total));
}
pub fn paint_bar(p: &egui::Painter, r: Rect, part: f32, colour: Color32) { look::progress(p, r, part, colour); }
pub fn loading(ui: &mut egui::Ui, name: &str, part: f32) {
    ui.add(egui::ProgressBar::new(part).rounding(corner(ui)).desired_width(ui.available_width().min(300.0)).fill(if look().flat { look().selected } else { look().fills[1] }).text(format!("{:.0}%  {name}", part * 100.0)));
}
/// Drawn icon with its name. Used full width in the sidebar and as a button on game pages.
pub fn action(ui: &mut egui::Ui, icon: &str, label: &str, on: bool, full: bool) -> egui::Response {
    let text = ui.painter().layout_no_wrap(label.into(), brand(13.5), Color32::PLACEHOLDER);
    let width = if full { ui.available_width() } else { text.size().x + 52.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(width, TARGET), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, on, label));
    let hot = glide(ui.ctx(), resp.id.with("hot"), resp.hovered() || resp.has_focus());
    let on = glide(ui.ctx(), resp.id.with("on"), on);
    let l = look();
    let (rest, over) = if full { (l.row[0], if l.flat { l.hot } else { l.row[1] }) } else { (l.button, l.hot) };
    // sidebar lines only look like a button once selected
    let round = if full && on == 0.0 && l.key == "xp" { 0.0 } else { corner(ui) };
    let (fill, side) = (mix(mix(rest, over, hot), l.selected, on), edge(mix(if full { Color32::TRANSPARENT } else { l.line }, l.edge_hot, hot)));
    if pixel::on() {
        ui.painter().rect(r.shrink(1.0), 0.0, fill, if full { Stroke::NONE } else { side });
        if full { pixel::cursor(ui.painter(), r, hot.max(on)); }
    } else if silver::on() {
        // sidebar lines only become a button under the pointer or once open
        let seen = if full { hot.max(on) } else { 1.0 };
        if seen > 0.0 { ui.painter().extend(silver::button(ui.ctx(), r.shrink(1.0), round, mix(mix(l.button, l.hot, hot), l.selected, on), seen, on > 0.5)); }
    } else if vapor::on() {
        let seen = if full { hot.max(on) } else { 1.0 };
        if seen > 0.0 { vapor::button(ui.painter(), r, mix(mix(l.button, l.hot, hot), l.selected, on), if on > 0.5 { vapor::Edge::Sunken } else { vapor::Edge::Raised }, seen); }
    } else if kosmos::on() {
        let p = ui.painter();
        if full {
            // lines of the sidebar warm up like embers
            let seen = hot.max(on);
            p.rect(r.shrink(0.5), round - 0.5, kosmos::EMBER.gamma_multiply(seen), Stroke::new(1.0, l.selected.gamma_multiply(0.15 * seen + 0.35 * on)));
        } else {
            p.add(kosmos::quiet(r, round, hot, 1.0));
            if on > 0.0 { p.extend(kosmos::gold(ui.ctx(), r, round, hot, on)); }
        }
    } else {
        ui.painter().rect_filled(r, round, fill);
        ui.painter().rect_stroke(r.shrink(l.line_width / 2.0), (round - l.line_width / 2.0).max(0.0), side);
    }
    let colour = if l.flat || (full && kosmos::on()) { l.ink } else { mix(l.ink, l.on_selected, on) };
    view::glyph(ui.painter(), icon, r.left_center() + vec2(22.0, 0.0), colour);
    ui.painter().galley(egui::pos2(r.left() + 40.0, r.center().y - text.size().y / 2.0), text, colour);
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
    ui.painter().rect_filled(r, corner(ui).min(r.height() / 2.0), fill);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, text, brand(12.0), Color32::BLACK);
}
