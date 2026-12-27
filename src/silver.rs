//! Buttons and windows of the Chrome theme: brushed silver, held by a white, a black and a mirror ring.
use super::*;
use egui::{epaint::{Mesh, RectShape, Shadow}, pos2, Rect, Rounding, Shape, Stroke};
use look::look;

const fn rgb(hex: u32) -> Color32 { Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8) }
const fn white(a: u8) -> Color32 { Color32::from_rgba_premultiplied(a, a, a, a) }
const fn black(a: u8) -> Color32 { Color32::from_rgba_premultiplied(0, 0, 0, a) }

/// What the mirror ring reflects all the way around, clockwise from the right: a bright room, dark corners, a hint of brown and olive.
const RING: look::Stops = &[(0.0, rgb(0x1A1A1C)), (0.05, rgb(0xF5F5F6)), (0.15, rgb(0xC9CACC)), (0.21, rgb(0x8A8658)), (0.27, rgb(0xFFFFFF)), (0.4, rgb(0xE2E3E5)), (0.46, rgb(0x55565A)),
    (0.51, rgb(0x8A5A48)), (0.56, rgb(0xA9AAAD)), (0.63, rgb(0x3A3B3F)), (0.7, rgb(0xFFFFFF)), (0.84, rgb(0xFFFFFF)), (0.93, rgb(0x9A9BA0)), (0.97, rgb(0x1A1A1C)), (1.0, rgb(0x1A1A1C))];
/// Light over a silver face, and over a dark one.
const SILVER: look::Stops = &[(0.0, white(170)), (0.35, white(90)), (0.6, Color32::TRANSPARENT), (1.0, black(56))];
const DARK: look::Stops = &[(0.0, white(70)), (0.5, white(14)), (0.52, Color32::TRANSPARENT), (1.0, black(90))];

pub fn on() -> bool { look().key == "chrome" }

fn mirror(r: Rect, round: f32, wide: f32, turned: bool, seen: f32) -> Shape {
    let mut m = Mesh::default();
    let half = r.size() / 2.0;
    for (i, (q, out, _)) in look::around(r, round).into_iter().enumerate() {
        let d = q - r.center();
        let turn = (d.y / half.y).atan2(d.x / half.x) / std::f32::consts::TAU + if turned { 0.5 } else { 0.0 };
        let c = look::at(RING, turn.rem_euclid(1.0));
        // the ring is round, so it darkens towards the face
        m.colored_vertex(q, c.gamma_multiply(seen));
        m.colored_vertex(q - out * wide, theme::mix(c, rgb(0x4A4B50), 0.35).gamma_multiply(seen));
        let n = 2 * i as u32;
        if i > 0 { m.add_triangle(n - 2, n - 1, n); m.add_triangle(n - 1, n, n + 1); }
    }
    Shape::mesh(m)
}
fn plain(r: Rect, round: f32, c: Color32) -> Shape { RectShape::filled(r, round.max(0.0), c).into() }
/// A button. `seen` fades it, `pressed` turns its reflections upside down.
pub fn button(ctx: &egui::Context, r: Rect, round: f32, fill: Color32, seen: f32, pressed: bool) -> Vec<Shape> {
    let round = round.min(r.height() / 2.0).min(r.width() / 2.0);
    let small = r.height() < 26.0;
    let (ring, far) = if small { (1.5, 4.0) } else { (2.5, 8.0) };
    let around = |y: f32, c: Color32| Shape::mesh(Shadow { offset: vec2(0.0, y), blur: far, spread: 0.0, color: c.gamma_multiply(seen) }.tessellate(r, (round - 1.0).max(0.0)));
    let dark = fill.g() < 90;
    let face = r.shrink(2.0 + ring);
    let corner = (round - 2.0 - ring).max(0.0);
    let mut light = RectShape::filled(face, corner, Color32::WHITE.gamma_multiply(seen));
    let (name, stops) = if dark { ("dark face", DARK) } else { ("silver face", SILVER) };
    (light.fill_texture_id, light.uv) = (look::texture(ctx, name, stops).id(), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)));
    vec![around(-1.5, white(130)), around(2.5, black(70)),
        plain(r, round, Color32::WHITE.gamma_multiply(seen)),
        plain(r.shrink(1.0), round - 1.0, rgb(0x141416).gamma_multiply(seen)),
        mirror(r.shrink(2.0), (round - 2.0).max(1.0), ring + 0.5, pressed, seen),
        plain(face, corner, fill.gamma_multiply(seen)), light.into()]
}
/// The rings of a window, around it.
fn frame(r: Rect, round: Rounding, seen: f32) -> Vec<Shape> {
    let round = round.nw;
    vec![plain(r.expand(6.0), round + 6.0, Color32::WHITE.gamma_multiply(seen)), plain(r.expand(5.0), round + 5.0, rgb(0x141416).gamma_multiply(seen)),
        mirror(r.expand(4.0), round + 4.0, 4.5, false, seen)]
}
/// egui's flat shapes in silver, or None for the ones that stay as they are.
pub fn dressed(ctx: &egui::Context, r: &RectShape, front: bool) -> Option<Vec<Shape>> {
    let l = look();
    if r.uv != Rect::ZERO || r.stroke.is_empty() || r.fill.a() == 0 { return None; }
    if let (true, Some(k)) = (front && r.rounding.nw >= l.radius, look::like(r.fill, l.window)) {
        let mut all = frame(r.rect, r.rounding, k);
        all.push(RectShape { stroke: Stroke::NONE, ..*r }.into());
        return Some(all);
    }
    if !(10.0..64.0).contains(&r.rect.height()) || r.rect.width() < 10.0 { return None; }
    let (fill, seen) = [l.button, l.hot, l.selected, l.primary, l.red].into_iter().find_map(|c| Some((c, look::like(r.fill, c)?)))?;
    // a tick box stays a box
    let round = if r.rect.width() == r.rect.height() && r.rect.width() < 30.0 { 6.0 } else { r.rounding.nw };
    Some(button(ctx, r.rect, round, fill, seen, fill == l.selected))
}
