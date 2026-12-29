//! Pictures of the SECRET game: one medal for each secret, all cut in the box of the ticked "o", and its cover.
use super::*;
use egui::{epaint::{Mesh, Vertex}, pos2, Align2, Painter, Pos2, Rect, Rounding, Shape, Stroke};

const fn rgb(hex: u32) -> Color32 { Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8) }
/// How much of its corners the box loses.
const CUT: f32 = 90.0 / 560.0;
/// Light on the upper half of every medal.
const LIGHT: look::Stops = &[(0.0, Color32::from_rgba_premultiplied(46, 46, 46, 46)), (0.5, Color32::from_rgba_premultiplied(14, 14, 14, 14)), (0.501, Color32::TRANSPARENT), (1.0, Color32::from_rgba_premultiplied(0, 0, 0, 40))];
const DUSK: look::Stops = &[(0.0, rgb(0x3A1C9E)), (0.64, rgb(0xE85AB4)), (0.641, rgb(0x5A1C8E)), (1.0, rgb(0x1E1470))];
const NIGHT: look::Stops = &[(0.0, rgb(0x3D2A96)), (1.0, rgb(0x120B32))];
const QUEST: look::Stops = &[(0.0, rgb(0x2B3A8C)), (1.0, rgb(0x141B58))];

fn corners(r: Rect) -> Vec<Pos2> { icon::TILE.iter().map(|(x, y)| r.lerp_inside(vec2(x / 560.0, y / 560.0))).collect() }
/// The box, coloured from top to bottom.
fn face(p: &Painter, r: Rect, stops: look::Stops) {
    let mut ys: Vec<f32> = stops.iter().map(|s| s.0).chain([CUT, 1.0 - CUT]).collect();
    ys.sort_by(f32::total_cmp);
    let mut m = Mesh::default();
    for (i, y) in ys.into_iter().enumerate() {
        let inset = (CUT - y).max(y - 1.0 + CUT).max(0.0);
        for x in [inset, 1.0 - inset] { m.colored_vertex(r.lerp_inside(vec2(x, y)), look::at(stops, y)); }
        let n = 2 * i as u32;
        if i > 0 { m.add_triangle(n - 2, n - 1, n); m.add_triangle(n - 1, n, n + 1); }
    }
    p.add(Shape::mesh(m));
}
/// The box cast in chrome.
fn chrome(p: &Painter, r: Rect) {
    let mut m = Mesh::with_texture(look::chrome_texture(p.ctx()));
    for (i, q) in corners(r).into_iter().enumerate() {
        m.vertices.push(Vertex { pos: q, uv: ((q - r.min) / r.size()).to_pos2(), color: Color32::WHITE });
        if i > 1 { m.add_triangle(0, i as u32 - 1, i as u32); }
    }
    p.add(Shape::mesh(m));
}
/// `which` is the name of the secret in the save.
pub fn paint(p: &Painter, r: Rect, which: &str) {
    let side = r.width().min(r.height());
    let r = Rect::from_center_size(r.center(), vec2(side, side));
    let rim = (side / 13.0).max(1.5);
    let inner = r.shrink(rim * 0.5);
    let sign = |part: f32| Rect::from_center_size(r.center(), vec2(side, side) * part);
    let edge = match which {
        "code" => {
            face(p, inner, QUEST);
            face(p, inner, LIGHT);
            pixel::heart(p, sign(0.6));
            rgb(0xFF5468)
        }
        "url" => {
            face(p, inner, DUSK);
            let horizon = r.top() + side * 0.64;
            let mut m = Mesh::default();
            vapor::sun(&mut m, pos2(r.center().x, horizon - side * 0.09), side * 0.25, horizon);
            p.add(Shape::mesh(m));
            let line = |a: f32| Stroke::new((side / 92.0).max(0.7), rgb(0xFF7AD0).gamma_multiply(a));
            for (y, a) in [(0.64, 1.0), (0.71, 0.5), (0.81, 0.7)] { p.hline((r.left() + rim)..=(r.right() - rim), r.top() + side * y, line(a)); }
            for x in [-3.0f32, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0] { p.line_segment([pos2(r.center().x + x * side * 0.07, horizon), pos2(r.center().x + x * side * 0.125, r.bottom() - rim)], line(0.6)); }
            face(p, inner, LIGHT);
            rgb(0x7CFFD8)
        }
        "kosmora" => {
            face(p, inner, NIGHT);
            for (x, y, big) in [(0.22, 0.3, 1.0), (0.77, 0.24, 0.7), (0.82, 0.7, 1.0), (0.27, 0.78, 0.7)] { p.circle_filled(r.lerp_inside(vec2(x, y)), side * 0.012 * big, Color32::WHITE); }
            face(p, inner, LIGHT);
            kosmos::star(p, r.center(), side * 0.34, rgb(0xFFE7A6));
            rgb(0xF2C66D)
        }
        _ => {
            chrome(p, inner);
            secret::tick(p, sign(0.86), 0.0, rgb(0x0B0B10));
            rgb(0x5E5F66)
        }
    };
    p.add(Shape::closed_line(corners(r.shrink(rim / 2.0)), Stroke::new(rim, edge)));
}
/// Cover of the game: the box of the logo coming out of a wall of others, in the colours of the app's icon.
pub fn cover(p: &Painter, r: Rect, round: Rounding) {
    let [tile, dark] = icon::colours(look::look());
    p.rect_filled(r, round, dark);
    let p = p.with_clip_rect(r.intersect(p.clip_rect()));
    let step = r.width() / 5.0;
    let rows = (r.height() / step).round().max(1.0);
    let wall = |x: f32, y: f32| Rect::from_center_size(r.left_top() + vec2((x + 0.5) * step, (y + 0.5) * r.height() / rows), vec2(step, step) * 0.72);
    for y in 0..rows as i32 { for x in 0..5 {
        let box_ = wall(x as f32, y as f32);
        let near = 1.0 - ((box_.center() - r.center()).length() / (r.height() * 0.62)).min(1.0);
        p.add(Shape::closed_line(corners(box_), Stroke::new((step / 26.0).max(0.8), theme::mix(dark, tile, 0.10 + 0.3 * near))));
    } }
    let side = r.width() * 0.56;
    let big = Rect::from_center_size(r.center() - vec2(0.0, r.height() * 0.05), vec2(side, side));
    // a step of its own colour behind it, and none of the wall through it
    p.add(Shape::convex_polygon(corners(big.expand(side * 0.09)), dark, Stroke::NONE));
    p.add(Shape::convex_polygon(corners(big.translate(vec2(side, side) * 0.06)), theme::mix(dark, tile, 0.4), Stroke::NONE));
    p.add(Shape::convex_polygon(corners(big), tile, Stroke::NONE));
    secret::tick(&p, big, 0.0, dark);
    let words = p.layout_no_wrap("SECRET".into(), theme::logo(r.width() * 0.155), tile);
    let at = Align2::CENTER_CENTER.anchor_rect(Rect::from_min_size(pos2(r.center().x, r.bottom() - r.height() * 0.11), words.size()));
    p.rect_filled(at.expand2(vec2(r.width() * 0.05, 0.0)), 0.0, dark);
    p.galley(at.min, words, tile);
}