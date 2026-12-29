//! The Vaporwave theme: pink boxes with the raised edges of old Windows, over a checkered floor, and a neon sunset behind the Stats.
//! Everything is drawn here, no picture is used.
use super::*;
use egui::{epaint::{Mesh, RectShape}, pos2, Align2, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke};
use look::look;

const fn rgb(hex: u32) -> Color32 { Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8) }
const DARK: Color32 = rgb(0x4A1658);
const SHADE: Color32 = rgb(0xC4749F);
const MINT: Color32 = rgb(0x7CFFD8);
/// The page from top to bottom, and the tiles of its floor. Text is written on all of them.
pub const PAGE: look::Stops = &[(0.0, rgb(0xFFCBDD)), (0.55, rgb(0xE9CDF6)), (1.0, rgb(0xCFD6FC))];
pub const TILES: [Color32; 2] = [rgb(0xFFE6EF), rgb(0xF7BAD3)];
/// Title bars, from left to right.
pub const TITLE: look::Stops = &[(0.0, rgb(0x1B1464)), (0.5, rgb(0x6A1B9A)), (1.0, rgb(0xAA1F88))];
const SUN: look::Stops = &[(0.0, rgb(0xFFF04A)), (0.45, rgb(0xFFA23F)), (1.0, rgb(0xFF3F9E))];

const GROUND: look::Stops = &[(0.0, rgb(0x5A1C8E)), (1.0, rgb(0x1E1470))];

pub fn on() -> bool { look().key == "vapor" }

/// Coloured quad: top left, top right, bottom right, bottom left.
fn quad(m: &mut Mesh, at: [Pos2; 4], c: [Color32; 4]) {
    let n = m.vertices.len() as u32;
    for (p, c) in at.into_iter().zip(c) { m.colored_vertex(p, c); }
    m.add_triangle(n, n + 1, n + 2);
    m.add_triangle(n, n + 2, n + 3);
}
fn fall(m: &mut Mesh, r: Rect, stops: look::Stops) {
    for w in stops.windows(2) {
        let y = |k: f32| r.top() + r.height() * k;
        quad(m, [pos2(r.left(), y(w[0].0)), pos2(r.right(), y(w[0].0)), pos2(r.right(), y(w[1].0)), pos2(r.left(), y(w[1].0))], [w[0].1, w[0].1, w[1].1, w[1].1]);
    }
}
/// The part `r` of a title bar that spans `whole`.
fn across(m: &mut Mesh, r: Rect, whole: Rect, seen: f32) {
    const STEPS: usize = 16;
    let x = |i: usize| r.left() + r.width() * i as f32 / STEPS as f32;
    let c = |i: usize| look::at(TITLE, ((x(i) - whole.left()) / whole.width().max(1.0)).clamp(0.0, 1.0)).gamma_multiply(seen);
    for i in 0..STEPS { quad(m, [pos2(x(i), r.top()), pos2(x(i + 1), r.top()), pos2(x(i + 1), r.bottom()), pos2(x(i), r.bottom())], [c(i), c(i + 1), c(i + 1), c(i)]); }
}

// Boxes
#[derive(Clone, Copy, PartialEq)]
pub enum Edge { Raised, Sunken }
/// A box lit from the top left. Pressed ones and text fields go in instead of out.
fn bevel(m: &mut Mesh, r: Rect, fill: Color32, edge: Edge, seen: f32) {
    let r = Rect::from_min_max(r.min.round(), r.max.round());
    fx::block(m, r, fill.gamma_multiply(seen));
    let mut frame = |r: Rect, light: Color32, dark: Color32| {
        let (light, dark) = (light.gamma_multiply(seen), dark.gamma_multiply(seen));
        fx::block(m, Rect::from_min_size(r.min, vec2(r.width(), 1.0)), light);
        fx::block(m, Rect::from_min_size(r.min, vec2(1.0, r.height())), light);
        fx::block(m, Rect::from_min_max(pos2(r.left(), r.bottom() - 1.0), r.max), dark);
        fx::block(m, Rect::from_min_max(pos2(r.right() - 1.0, r.top()), r.max), dark);
    };
    match edge {
        Edge::Raised => { frame(r, Color32::WHITE, DARK); frame(r.shrink(1.0), theme::mix(fill, Color32::WHITE, 0.55), theme::mix(fill, DARK, 0.35)); }
        Edge::Sunken => { frame(r, SHADE, Color32::WHITE); frame(r.shrink(1.0), DARK, theme::mix(fill, SHADE, 0.35)); }
    }
}
pub fn button(p: &Painter, r: Rect, fill: Color32, edge: Edge, seen: f32) {
    let mut m = Mesh::default();
    bevel(&mut m, r, fill, edge, seen);
    p.add(Shape::mesh(m));
}
/// egui's boxes with those edges, or None for what stays as it is.
pub fn dressed(b: &RectShape) -> Option<Vec<Shape>> {
    let l = look();
    if b.uv != Rect::ZERO || b.stroke.is_empty() || b.fill.a() == 0 || b.rect.width() < 8.0 || b.rect.height() < 8.0 { return None; }
    // pages and windows fade in
    let seen = b.fill.a() as f32 / 255.0;
    let is = |c: Color32| look::like(b.fill, c).is_some();
    let tick = b.rect.width() == b.rect.height() && b.rect.width() < 30.0;
    let [r, g, blue, a] = b.fill.to_array();
    let solid = if a == 255 { b.fill } else { let up = |v: u8| (v as f32 / seen).min(255.0) as u8; Color32::from_rgb(up(r), up(g), up(blue)) };
    let mut m = Mesh::default();
    bevel(&mut m, b.rect, if tick { l.field } else { solid }, if tick || is(l.field) || is(l.selected) { Edge::Sunken } else { Edge::Raised }, seen);
    let mut all = vec![Shape::mesh(m)];
    // the field being written in
    if is(l.field) && b.stroke.color != l.line.gamma_multiply(seen) { all.push(Shape::rect_stroke(b.rect.shrink(0.5), 0.0, Stroke::new(1.5, l.edge_hot.gamma_multiply(seen)))); }
    Some(all)
}
/// Title of a dialog.
pub fn caption(r: Rect) -> Shape {
    let mut m = Mesh::default();
    across(&mut m, r, r, 1.0);
    Shape::mesh(m)
}

/// The name of the app in kanji, "all" then "done", from its left middle. Gives where it ends, or None when this PC lacks the letters.
pub fn name(p: &Painter, left: Pos2) -> Option<f32> {
    let font = FontId::new(26.0, FontFamily::Name("brand".into()));
    if !p.ctx().fonts(|f| f.has_glyphs(&font, "全完了")) { return None; }
    let mut x = left.x;
    for (text, colour) in [("全", Color32::WHITE), ("完了", MINT)] {
        let word = p.layout_no_wrap(text.into(), font.clone(), Color32::PLACEHOLDER);
        let at = pos2(x, left.y - word.size().y / 2.0);
        // a neon shadow, then strokes thickened by hand: the font has no bold
        for (shift, c) in [(vec2(2.0, 2.0), rgb(0xFF4FC3)), (vec2(0.0, 0.0), colour), (vec2(0.5, 0.0), colour), (vec2(1.0, 0.0), colour)] { p.galley(at + shift, word.clone(), c); }
        x += word.size().x + 1.0;
    }
    Some(x + 4.0)
}

// The page
pub fn backdrop(p: &Painter, r: Rect) {
    let ctx = p.ctx();
    let moving = theme::moving(ctx);
    if moving && ctx.input(|i| i.focused) { ctx.request_repaint_after(std::time::Duration::from_millis(33)); }
    // in rows of tiles
    let t = if moving { ctx.input(|i| i.time) * 0.45 } else { 0.0 };
    let (gone, part) = (t.floor() as i64, t.fract() as f32);
    let mut m = Mesh::default();
    fall(&mut m, r, PAGE);
    let floor = Rect::from_min_max(pos2(r.left(), r.top() + r.height() * 0.62), r.max);
    // lines of the floor meet above it, so it is never seen edge on
    let (centre, far) = (r.left() + r.width() * 0.6, 0.16);
    let unit = 170.0;
    const ROWS: i32 = 9;
    let depth = |i: i32| ((i as f32 + part) / ROWS as f32).clamp(0.0, 1.0).powf(1.9);
    let half = (r.width() / (unit * far)).ceil() as i32;
    // one more row, coming out of the haze
    for i in -1..ROWS {
        let (a, b) = (depth(i), depth(i + 1));
        let (ya, yb) = (floor.top() + floor.height() * a, floor.top() + floor.height() * b);
        let x = |j: i32, k: f32| (centre + j as f32 * unit * (far + (1.0 - far) * k)).clamp(r.left(), r.right());
        // it comes out of the haze
        let seen = |k: f32| (k * 3.5).min(0.9);
        for j in -half..half {
            let at = [pos2(x(j, a), ya), pos2(x(j + 1, a), ya), pos2(x(j + 1, b), yb), pos2(x(j, b), yb)];
            if at[1].x <= at[0].x && at[2].x <= at[3].x { continue; }
            let c = TILES[((i + j) as i64 - gone).rem_euclid(2) as usize]; // each tile keeps its colour
            quad(&mut m, at, [c.gamma_multiply(seen(a)), c.gamma_multiply(seen(a)), c.gamma_multiply(seen(b)), c.gamma_multiply(seen(b))]);
        }
    }
    p.add(Shape::mesh(m));
}
/// The share `r` of the bar across the top of the window, with the sun rising in its middle.
pub fn title_bar(p: &Painter, r: Rect, whole: Rect) {
    let p = p.with_clip_rect(r);
    let mut m = Mesh::default();
    across(&mut m, r, whole, 1.0);
    sun(&mut m, pos2(whole.center().x, r.bottom() - 6.0), 38.0, r.bottom());
    p.add(Shape::mesh(m));
    p.hline(r.x_range(), r.bottom() - 0.5, Stroke::new(1.0, MINT));
}
/// The strip under the page.
pub fn status_bar(p: &Painter, r: Rect) {
    let mut m = Mesh::default();
    fx::block(&mut m, r, look().button);
    fx::block(&mut m, Rect::from_min_size(r.min, vec2(r.width(), 1.0)), SHADE);
    fx::block(&mut m, Rect::from_min_size(r.min + vec2(0.0, 1.0), vec2(r.width(), 1.0)), Color32::WHITE);
    p.add(Shape::mesh(m));
}

// The sunset
/// Striped sun, cut at the horizon.
pub fn sun(m: &mut Mesh, c: Pos2, round: f32, horizon: f32) {
    let half = |y: f32| (round * round - (y - c.y).powi(2)).max(0.0).sqrt();
    let end = horizon.min(c.y + round);
    let mut y = c.y - round;
    while y < end {
        let next = (y + 1.0).min(end);
        // the gaps grow on the way down
        let down = (y - c.y + round * 0.15) / round;
        let open = down > 0.0 && (down * 6.5).fract() < 0.18 + 0.4 * down;
        if !open {
            let (a, b) = (half(y), half(next));
            let k = |y: f32| look::at(SUN, ((y - c.y + round) / (2.0 * round)).clamp(0.0, 1.0));
            let (ca, cb, none) = (k(y), k(next), Color32::TRANSPARENT);
            quad(m, [pos2(c.x - a, y), pos2(c.x + a, y), pos2(c.x + b, next), pos2(c.x - b, next)], [ca, ca, cb, cb]);
            // soft sides
            quad(m, [pos2(c.x - a - 1.0, y), pos2(c.x - a, y), pos2(c.x - b, next), pos2(c.x - b - 1.0, next)], [none, ca, cb, none]);
            quad(m, [pos2(c.x + a, y), pos2(c.x + a + 1.0, y), pos2(c.x + b + 1.0, next), pos2(c.x + b, next)], [ca, none, none, cb]);
        }
        y = next;
    }
}
/// Neon lines running towards you. `t` is in lines.
fn grid(p: &Painter, r: Rect, centre: f32, t: f32, wide: f32) {
    let pink = rgb(0xFF4FC3);
    let near = r.width().max(r.height() * 3.0);
    for i in -16..=16 {
        let i = i as f32;
        p.line_segment([pos2(centre + i * near * 0.022, r.top()), pos2(centre + i * near * 0.16, r.bottom())], Stroke::new(wide, pink.gamma_multiply(0.45)));
    }
    const LINES: usize = 9;
    for i in 0..LINES {
        let k = ((i as f32 + t.fract()) / LINES as f32).powf(2.1);
        p.hline(r.x_range(), r.top() + r.height() * k, Stroke::new(wide, pink.gamma_multiply(0.2 + 0.45 * k)));
    }
    p.hline(r.x_range(), r.top(), Stroke::new(wide * 1.4, rgb(0xFFB0EC)));
}
fn palm(p: &Painter, foot: Pos2, tall: f32, lean: f32, colour: Color32) {
    let trunk = |k: f32| foot + vec2(lean * k * k, -tall * k);
    for i in 0..10 {
        let k = i as f32 / 10.0;
        p.line_segment([trunk(k), trunk(k + 0.105)], Stroke::new(tall * (0.05 - 0.022 * k), colour));
    }
    let crown = trunk(1.0);
    for i in 0..9 {
        let angle = -std::f32::consts::PI * (i as f32 + 0.0) / 8.0;
        let long = tall * (0.40 + 0.05 * ((i * 5 % 3) as f32));
        let at = |k: f32| crown + vec2(angle.cos() * long * k, angle.sin() * long * 0.62 * k + long * 0.62 * k * k);
        for n in 0..9 {
            let k = n as f32 / 9.0;
            let q = at(k);
            p.line_segment([q, at(k + 0.12)], Stroke::new(1.4, colour));
            // leaflets hang from the frond, shorter towards its tip
            let hang = tall * 0.15 * (0.35 + k) * (1.15 - k);
            for side in [-0.45, 0.45] { p.line_segment([q, q + vec2(hang * side + angle.cos() * hang * 0.5, hang)], Stroke::new(1.1, colour)); }
        }
    }
}
/// A Greek column, in the wrong colour.
fn column(p: &Painter, foot: Pos2, tall: f32) {
    let (light, mid, dark) = (rgb(0x8FF5E6), rgb(0x1FB5B8), rgb(0x0B5F86));
    let w = tall * 0.26;
    let mut m = Mesh::default();
    let slab = |m: &mut Mesh, y: f32, h: f32, wide: f32| {
        let r = Rect::from_min_size(pos2(foot.x - wide / 2.0, foot.y - y - h), vec2(wide, h));
        let c = r.center().x;
        quad(m, [r.left_top(), pos2(c, r.top()), pos2(c, r.bottom()), r.left_bottom()], [light, mid, mid, light]);
        quad(m, [pos2(c, r.top()), r.right_top(), r.right_bottom(), pos2(c, r.bottom())], [mid, dark, dark, mid]);
        fx::block(m, Rect::from_min_size(r.min, vec2(wide, 1.0)), light);
    };
    slab(&mut m, 0.0, tall * 0.06, w * 1.5);
    slab(&mut m, tall * 0.06, tall * 0.05, w * 1.25);
    slab(&mut m, tall * 0.11, tall * 0.71, w);
    slab(&mut m, tall * 0.82, tall * 0.08, w * 1.45);
    slab(&mut m, tall * 0.9, tall * 0.06, w * 1.75);
    for i in 1..6 { fx::block(&mut m, Rect::from_min_size(pos2(foot.x - w / 2.0 + w * i as f32 / 6.0, foot.y - tall * 0.81), vec2(1.0, tall * 0.69)), dark.gamma_multiply(0.6)); }
    p.add(Shape::mesh(m));
    for side in [-1.0, 1.0] {
        let c = foot + vec2(side * w * 0.72, -tall * 0.83);
        p.circle(c, tall * 0.075, if side < 0.0 { light } else { mid }, Stroke::new(1.0, dark));
        p.circle_stroke(c, tall * 0.035, Stroke::new(1.0, dark));
    }
}
/// Behind the numbers of the Stats page, whose text is white.
pub fn sunset(p: &Painter, r: Rect) {
    let p = p.with_clip_rect(r.intersect(p.clip_rect()));
    let ctx = p.ctx().clone();
    let moving = theme::moving(&ctx);
    if moving && ctx.input(|i| i.focused) { ctx.request_repaint_after(std::time::Duration::from_millis(50)); }
    let t = if moving { ctx.input(|i| i.time % 3600.0) as f32 * 0.35 } else { 0.0 };
    let horizon = r.top() + (r.height() * 0.6).round();
    let (sky, ground) = (Rect::from_min_max(r.min, pos2(r.right(), horizon)), Rect::from_min_max(pos2(r.left(), horizon), r.max));
    // clear of the text on the left
    let centre = r.left() + (r.width() * 0.68).max(470.0);
    let mut m = Mesh::default();
    fall(&mut m, sky, look().hero());
    fall(&mut m, ground, GROUND);
    sun(&mut m, pos2(centre, horizon - 30.0), 66.0, horizon);
    p.add(Shape::mesh(m));
    grid(&p, ground, centre, t, 1.0);
    // a pyramid of glass
    let (top, foot) = (pos2(centre + 150.0, r.top() + 34.0), horizon);
    let line = Stroke::new(1.0, MINT.gamma_multiply(0.5));
    for x in [-90.0, 24.0, 90.0] { p.line_segment([top, pos2(top.x + x, foot)], line); }
    for k in [0.3, 0.55, 0.78] { let y = top.y + (foot - top.y) * k; p.line_segment([pos2(top.x - 90.0 * k, y), pos2(top.x + 24.0 * k, y + 5.0 * k)], line); p.line_segment([pos2(top.x + 24.0 * k, y + 5.0 * k), pos2(top.x + 90.0 * k, y)], line); }
    palm(&p, pos2(centre - 92.0, horizon + 14.0), 92.0, 12.0, rgb(0x1C0B4A));
    palm(&p, pos2(centre + 88.0, horizon + 20.0), 108.0, -12.0, rgb(0x1C0B4A));
    column(&p, pos2(centre, horizon + 42.0), 96.0);
    // "achievement unlocked", when this PC has the letters
    let font = FontId::new(20.0, FontFamily::Name("brand".into()));
    let words = "実績解除";
    if ctx.fonts(|f| f.has_glyphs(&font, words)) {
        for (shift, c) in [(2.0, rgb(0x14083A)), (0.0, MINT)] { p.text(r.right_top() + vec2(-14.0 + shift, 12.0 + shift), Align2::RIGHT_TOP, words, font.clone(), c); }
    }
}
