//! The Kosmos theme: violet panels edged in lavender over a starry night, with golden buttons. Everything is drawn here, no picture is used.
//! In the style of Kosmora, with the permission of its creator, Pomme.
use super::*;
use egui::{epaint::{Mesh, RectShape, Shadow}, pos2, Painter, Pos2, Rect, Rounding, Shape, Stroke};
use look::look;
use std::f32::consts::TAU;

const fn rgb(hex: u32) -> Color32 { Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8) }
const GOLD: look::Stops = &[(0.0, rgb(0xFFF3C4)), (0.45, rgb(0xF2C66D)), (1.0, rgb(0xC48E37))];
const PANEL: look::Stops = &[(0.0, rgb(0x2A1B66)), (0.55, rgb(0x1C124A)), (1.0, rgb(0x140D36))];
const AMBER: Color32 = rgb(0xF2C66D);
const CREAM: Color32 = rgb(0xFFF3C4);
/// Outline of the quiet buttons.
const BRASS: Color32 = rgb(0x8A7348);
/// The open line of the sidebar.
pub const EMBER: Color32 = rgb(0x2B2234);
const STARS: u32 = 120;

pub fn on() -> bool { look().key == "kosmos" }

/// Always the same number from 0 to 1 for the same `n`.
pub fn chance(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5BD1_E995;
    x = (x ^ (x >> 15)).wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 13)).wrapping_mul(0xC2B2_AE35);
    ((x ^ (x >> 16)) & 0xFFFF) as f32 / 65535.0
}
/// A soft light, brightest in its middle.
fn glow(m: &mut Mesh, c: Pos2, size: egui::Vec2, colour: Color32) {
    let sides = if size.x > 20.0 { 40 } else { 10 };
    let n = m.vertices.len() as u32;
    m.colored_vertex(c, colour);
    for i in 0..=sides {
        let (sin, cos) = (i as f32 / sides as f32 * TAU).sin_cos();
        m.colored_vertex(c + vec2(cos * size.x, sin * size.y), Color32::TRANSPARENT);
        if i > 0 { m.add_triangle(n, n + i, n + i + 1); }
    }
}
/// Stars that sink slowly and twinkle. `t` is in seconds.
fn stars(m: &mut Mesh, r: Rect, count: u32, seed: u32, t: f32) {
    for i in 0..count {
        let k = |what: u32| chance(seed + i * 5 + what);
        let near = k(2).powi(3);
        let y = (k(1) * r.height() + t * (1.5 + 5.0 * near)).rem_euclid(r.height());
        let c = pos2(r.left() + k(0) * r.width(), r.top() + y);
        let light = (0.35 + 0.5 * k(3)) * (0.8 + 0.2 * (t * (0.6 + k(4)) + k(3) * TAU).sin());
        if near > 0.35 {
            glow(m, c, egui::Vec2::splat(2.5 + 3.5 * near), Color32::WHITE.gamma_multiply(light * 0.55));
            fx::block(m, Rect::from_center_size(c, vec2(1.2, 1.2)), Color32::WHITE.gamma_multiply(light));
        } else { fx::block(m, Rect::from_center_size(c, vec2(1.0, 1.0) * (1.0 + near * 2.0)), rgb(0xE4DEFF).gamma_multiply(light)); }
    }
}
fn clock(ctx: &egui::Context) -> f32 {
    if !theme::moving(ctx) { return 0.0; }
    if ctx.input(|i| i.focused) { ctx.request_repaint_after(std::time::Duration::from_millis(66)); }
    ctx.input(|i| i.time % 36000.0) as f32
}
pub fn backdrop(p: &Painter, r: Rect) {
    p.rect_filled(r, 0.0, look().bg);
    let mut m = Mesh::default();
    glow(&mut m, pos2(r.left() + r.width() * 0.62, r.top()), vec2(r.width() * 0.6, r.height() * 0.75), rgb(0x1B1250));
    glow(&mut m, pos2(r.left() + r.width() * 0.3, r.bottom()), vec2(r.width() * 0.4, r.height() * 0.4), rgb(0x100B30));
    stars(&mut m, r, STARS, 7, clock(p.ctx()));
    p.with_clip_rect(r).add(Shape::mesh(m));
}
/// The share of the bar across the top of the window.
pub fn title_bar(p: &Painter, r: Rect) {
    p.rect_filled(r, 0.0, rgb(0x0A0820));
    p.hline(r.x_range(), r.bottom() - 0.5, Stroke::new(1.0, rgb(0x2B2352)));
}

// Boxes
fn painted(ctx: &egui::Context, name: &str, stops: look::Stops, r: Rect, round: Rounding, seen: f32) -> RectShape {
    let mut s = RectShape::filled(r, round, Color32::WHITE.gamma_multiply(seen));
    (s.fill_texture_id, s.uv) = (look::texture(ctx, name, stops).id(), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)));
    s
}
pub fn panel(ctx: &egui::Context, r: Rect, round: Rounding) -> Shape { painted(ctx, "panel", PANEL, r, round, 1.0).into() }
/// A golden button. `hot` is how much the pointer lights it.
pub fn gold(ctx: &egui::Context, r: Rect, round: f32, hot: f32, seen: f32) -> Vec<Shape> {
    let round = round.min(r.height() / 2.0);
    let light = Shadow { offset: vec2(0.0, 1.0), blur: 12.0, spread: 0.0, color: AMBER.gamma_multiply((0.2 + 0.25 * hot) * seen) };
    vec![Shape::mesh(light.tessellate(r, Rounding::same(round))), painted(ctx, "gold", GOLD, r, Rounding::same(round), seen).into(),
        Shape::rect_stroke(r.shrink(0.5), (round - 0.5).max(0.0), Stroke::new(1.0, theme::mix(rgb(0x6E4710), CREAM, hot).gamma_multiply(seen))),
        Shape::hline((r.left() + round)..=(r.right() - round).max(r.left() + round), r.top() + 1.5, Stroke::new(1.0, Color32::WHITE.gamma_multiply(0.6 * seen)))]
}
/// A quiet button: dark, with a thin line of brass.
pub fn quiet(r: Rect, round: f32, hot: f32, seen: f32) -> Shape {
    let l = look();
    RectShape::new(r.shrink(0.5), (round - 0.5).max(0.0), theme::mix(l.button, l.hot, hot).gamma_multiply(seen), Stroke::new(1.0, theme::mix(BRASS, AMBER, hot).gamma_multiply(seen))).into()
}
/// egui's flat boxes in those colours, or None for the ones that stay as they are.
pub fn dressed(ctx: &egui::Context, r: &RectShape, front: bool) -> Option<Vec<Shape>> {
    let l = look();
    if r.uv != Rect::ZERO || r.stroke.is_empty() || r.fill.a() == 0 { return None; }
    for (colour, wanted) in [(l.window, front && r.rounding.nw >= l.radius), (l.surface, true)] {
        if let (true, Some(k)) = (wanted, look::like(r.fill, colour)) {
            return Some(vec![painted(ctx, "panel", PANEL, r.rect, r.rounding, k).into(), RectShape::stroke(r.rect, r.rounding, r.stroke).into()]);
        }
    }
    // tick boxes keep their shape
    if !(10.0..64.0).contains(&r.rect.height()) || r.rect.width() < 10.0 || (r.rect.width() == r.rect.height() && r.rect.width() < 30.0) { return None; }
    let hot = if look::like(r.stroke.color, l.edge_hot).is_some() { 1.0 } else { 0.0 };
    for c in [l.primary, l.selected] { if let Some(k) = look::like(r.fill, c) { return Some(gold(ctx, r.rect, r.rounding.nw, hot, k)); } }
    let k = look::like(r.fill, l.button).or_else(|| look::like(r.fill, l.hot))?;
    Some(vec![quiet(r.rect, r.rounding.nw, hot, k)])
}
/// Progress in small golden stones, dark where there is none yet.
pub fn progress(p: &Painter, r: Rect, part: f32, colour: Color32) {
    let gap = 3.0;
    let count = ((r.width() + gap) / 15.0).floor().max(1.0);
    let wide = (r.width() + gap) / count - gap;
    let round = (r.height() / 2.0).min(3.0);
    let end = r.left() + r.width() * part.clamp(0.0, 1.0);
    for i in 0..count as usize {
        let b = Rect::from_min_size(pos2(r.left() + i as f32 * (wide + gap), r.top()), vec2(wide, r.height()));
        p.rect_filled(b, round, rgb(0x3A2E70));
        if end > b.left() + 0.5 {
            let b = Rect::from_min_max(b.min, pos2(b.right().min(end), b.bottom()));
            p.rect_filled(b, round, colour);
            p.hline((b.left() + 1.0)..=(b.right() - 1.0).max(b.left() + 1.0), b.top() + 1.0, Stroke::new(1.0, Color32::WHITE.gamma_multiply(0.45)));
        }
    }
}

// The star of the game
pub fn star(p: &Painter, c: Pos2, reach: f32, colour: Color32) {
    let at: Vec<Pos2> = (0..8).map(|i| { let (sin, cos) = (i as f32 / 8.0 * TAU).sin_cos(); c + vec2(cos, sin) * reach * if i % 2 == 0 { 1.0 } else { 0.308 } }).collect();
    let mut m = Mesh::default();
    m.colored_vertex(c, colour);
    for (i, q) in at.iter().enumerate() { m.colored_vertex(*q, colour); m.add_triangle(0, i as u32 + 1, (i as u32 + 1) % 8 + 1); }
    p.add(Shape::mesh(m));
    p.add(Shape::closed_line(at, Stroke::new(0.7, colour)));
}
/// Behind the numbers of the Stats page, whose text is white: a sun on the right, and a ringed planet. They leave their place to a cover.
pub fn hero(p: &Painter, whole: Rect, covered: bool) {
    // it stops behind the bar at its bottom
    let r = Rect::from_min_max(whole.min, whole.max - vec2(0.0, 6.0));
    let round = Rounding { nw: look().card, ne: look().card, sw: 0.0, se: 0.0 };
    p.add(painted(p.ctx(), "hero", look().hero(), r, round, 1.0));
    let p = p.with_clip_rect(r.shrink(1.0).intersect(p.clip_rect()));
    let t = clock(p.ctx());
    let mut m = Mesh::default();
    stars(&mut m, r.shrink(8.0), 70, 900, t);
    if covered { p.add(Shape::mesh(m)); return; }
    let sun = pos2(r.right() - 112.0, r.center().y);
    let size = (r.height() * 0.32).min(58.0);
    glow(&mut m, sun, egui::Vec2::splat(size * 1.85), rgb(0xE8742A).gamma_multiply(0.75));
    // its rim is darker than its heart
    for i in 0..48 {
        let n = m.vertices.len() as u32;
        let edge = |i: i32| { let (sin, cos) = (i as f32 / 48.0 * TAU).sin_cos(); sun + vec2(cos, sin) * size };
        m.colored_vertex(sun - vec2(size, size) * 0.2, rgb(0xFFE9A8));
        for q in [edge(i), edge(i + 1)] { m.colored_vertex(q, rgb(0xE07A24)); }
        m.add_triangle(n, n + 1, n + 2);
    }
    p.add(Shape::mesh(m));
    p.circle_stroke(sun, size, Stroke::new(1.5, rgb(0xFFC070)));
    let planet = pos2(sun.x - size * 1.75, r.center().y - r.height() * 0.26);
    let small = size * 0.27;
    let (sin, cos) = (-0.35f32).sin_cos();
    let ring = |from: f32| -> Vec<Pos2> { (0..=24).map(|i| {
        let (y, x) = ((from + i as f32 / 48.0) * TAU).sin_cos();
        let d = vec2(x * small * 2.0, y * small * 0.55);
        planet + vec2(d.x * cos - d.y * sin, d.x * sin + d.y * cos)
    }).collect() };
    let line = Stroke::new(2.0, rgb(0xBDEEE8));
    p.add(Shape::line(ring(0.5), line));
    p.circle_filled(planet, small, rgb(0x2D7F92));
    // the side that faces the sun
    p.circle_filled(planet + vec2(small * 0.22, -small * 0.12), small * 0.72, rgb(0x5FC4C4));
    p.add(Shape::line(ring(0.0), line));
}