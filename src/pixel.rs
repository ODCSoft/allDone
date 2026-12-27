//! The Pixel Art theme: turns what egui draws into squares, and paints the night it plays in.
use super::*;
use egui::{epaint::{Mesh, RectShape}, pos2, Painter, Pos2, Rect, Shape, Stroke, TextureHandle};
use look::look;

/// One pixel of the drawings, in points.
const DOT: f32 = 2.0;
/// The same for covers and the landscape.
const BIG: f32 = 4.0;
const NONE: Color32 = Color32::TRANSPARENT;
const fn rgb(hex: u32) -> Color32 { Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8) }
const OUTLINE: Color32 = rgb(0x05071A);

pub fn on() -> bool { look().key == "pixel" }

/// Four straight edges. Without its corner squares, a box looks round the way old games did it.
fn ring(m: &mut Mesh, r: Rect, colour: Color32, cut: bool) {
    let c = if cut { DOT } else { 0.0 };
    for y in [r.top(), r.bottom() - DOT] { fx::block(m, Rect::from_min_max(pos2(r.left() + c, y), pos2(r.right() - c, y + DOT)), colour); }
    for x in [r.left(), r.right() - DOT] { fx::block(m, Rect::from_min_max(pos2(x, r.top() + DOT), pos2(x + DOT, r.bottom() - DOT)), colour); }
}
fn boxed(b: &RectShape) -> Shape {
    let l = look();
    let r = Rect::from_min_max(b.rect.min.round(), b.rect.max.round()).expand(DOT / 2.0);
    let mut m = Mesh::default();
    // pages and windows fade in, and what is added here fades with them
    let seen = b.fill.a() as f32 / 255.0;
    let window = b.fill.a() > 0 && look::like(b.fill, l.window).is_some();
    if window { ring(&mut m, r.expand(DOT), OUTLINE.gamma_multiply(seen), true); }
    if b.fill.a() > 0 { fx::block(&mut m, r.shrink(DOT), b.fill); }
    ring(&mut m, r, b.stroke.color, b.fill.a() > 0);
    if window { ring(&mut m, r.shrink(DOT), OUTLINE.gamma_multiply(seen), false); }
    let matt = window || look::like(b.fill, l.surface).is_some() || look::like(b.fill, l.field).is_some();
    if b.fill.a() > 0 && !matt && (10.0..64.0).contains(&r.height()) {
        // light on top and shade below: a button
        let i = r.shrink(DOT);
        fx::block(&mut m, Rect::from_min_size(i.min, vec2(i.width(), DOT)), Color32::WHITE.gamma_multiply(0.28 * seen));
        fx::block(&mut m, Rect::from_min_max(pos2(i.left(), i.bottom() - DOT), i.max), Color32::BLACK.gamma_multiply(0.35 * seen));
    }
    Shape::mesh(m)
}
fn within(points: &[Pos2], c: Pos2) -> bool {
    let mut odd = false;
    let mut b = points[points.len() - 1];
    for &a in points {
        if (a.y > c.y) != (b.y > c.y) && c.x < (b.x - a.x) * (c.y - a.y) / (b.y - a.y) + a.x { odd = !odd; }
        b = a;
    }
    odd
}
/// The squares a line goes through, both ends included.
fn walk(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs());
    (0..=steps).map(|i| {
        let k = i as f32 / steps.max(1) as f32;
        ((a.0 as f32 + (b.0 - a.0) as f32 * k).round() as i32, (a.1 as f32 + (b.1 - a.1) as f32 * k).round() as i32)
    }).collect()
}
/// Any outline, filled or not, on a grid.
fn drawn(points: &[Pos2], closed: bool, fill: Color32, stroke: Stroke) -> Option<Shape> {
    let area = Rect::from_points(points).expand(stroke.width / 2.0 + DOT);
    if points.len() < 2 || !area.is_finite() || area.width() > 400.0 || area.height() > 400.0 { return None; }
    let cell = |p: Pos2| ((p.x / DOT).floor() as i32, (p.y / DOT).floor() as i32);
    let (from, to) = (cell(area.min), cell(area.max));
    let (w, h) = ((to.0 - from.0 + 1) as usize, (to.1 - from.1 + 1) as usize);
    let mut cells = vec![NONE; w * h];
    let centre = |i: usize| pos2(((i % w) as i32 + from.0) as f32 + 0.5, ((i / w) as i32 + from.1) as f32 + 0.5).to_vec2() * DOT;
    if fill.a() > 0 && points.len() > 2 {
        for (i, c) in cells.iter_mut().enumerate() { if within(points, centre(i).to_pos2()) { *c = fill; } }
    }
    if !stroke.is_empty() {
        let last = if closed { points.len() } else { points.len() - 1 };
        for (a, b) in (0..last).map(|i| (points[i], points[(i + 1) % points.len()])) {
            if stroke.width > 3.0 {
                let d = b - a;
                for (i, c) in cells.iter_mut().enumerate() {
                    let q = centre(i) - a.to_vec2();
                    let k = (q.dot(d) / d.length_sq().max(0.001)).clamp(0.0, 1.0);
                    if (q - d * k).length() <= stroke.width / 2.0 { *c = stroke.color; }
                }
            } else {
                for (x, y) in walk(cell(a), cell(b)) { cells[(y - from.1) as usize * w + (x - from.0) as usize] = stroke.color; }
            }
        }
    }
    let mut m = Mesh::default();
    for (i, c) in cells.iter().enumerate().filter(|c| c.1.a() > 0) {
        fx::block(&mut m, Rect::from_center_size(centre(i).to_pos2(), vec2(DOT, DOT)), *c);
    }
    Some(Shape::mesh(m))
}
/// The same shape in squares, or None when it can stay as it is.
pub fn pixelled(s: &Shape) -> Option<Shape> {
    let oval = |c: Pos2, r: egui::Vec2| -> Vec<Pos2> { (0..32).map(|i| { let (sin, cos) = (i as f32 / 32.0 * std::f32::consts::TAU).sin_cos(); c + vec2(cos * r.x, sin * r.y) }).collect() };
    match s {
        Shape::Rect(r) if r.uv == Rect::ZERO && !r.stroke.is_empty() && r.rect.is_positive() => Some(boxed(r)),
        // plain areas only need sharp edges
        Shape::Rect(r) if r.uv == Rect::ZERO && r.stroke.is_empty() && r.fill.a() > 0 && r.rect.is_positive() => {
            let mut m = Mesh::default();
            fx::block(&mut m, Rect::from_min_max(r.rect.min.round(), r.rect.max.round()), r.fill);
            Some(Shape::mesh(m))
        }
        Shape::LineSegment { points: [a, b], stroke } if !stroke.is_empty() => {
            if a.x != b.x && a.y != b.y { return drawn(&[*a, *b], false, NONE, *stroke); }
            let wide = stroke.width.round().max(1.0);
            let min = pos2(a.x.min(b.x), a.y.min(b.y)) - if a.y == b.y { vec2(0.0, wide / 2.0) } else { vec2(wide / 2.0, 0.0) };
            let long = (*b - *a).abs();
            let mut m = Mesh::default();
            fx::block(&mut m, Rect::from_min_size(min.round(), if a.y == b.y { vec2(long.x, wide) } else { vec2(wide, long.y) }), stroke.color);
            Some(Shape::mesh(m))
        }
        Shape::Path(p) => drawn(&p.points, p.closed, p.fill, p.stroke),
        Shape::Circle(c) => drawn(&oval(c.center, vec2(c.radius, c.radius)), true, c.fill, c.stroke),
        Shape::Ellipse(e) => drawn(&oval(e.center, e.radius), true, e.fill, e.stroke),
        _ => None,
    }
}

/// The arrow that shows where you are in a menu.
pub fn cursor(p: &Painter, r: Rect, seen: f32) {
    if seen <= 0.0 { return; }
    let mut m = Mesh::default();
    let at = pos2(r.left() + 1.0, r.center().y).round();
    for i in 0..4 {
        let half = 8.0 - DOT * i as f32;
        fx::block(&mut m, Rect::from_min_max(at + vec2(DOT * i as f32, -half), at + vec2(DOT * (i + 1) as f32, half)), look().bar_accent.gamma_multiply(seen));
    }
    p.add(Shape::mesh(m));
}
pub fn caption_button(p: &Painter, r: Rect, fill: Color32) {
    p.add(boxed(&RectShape::new(r.shrink(1.0), 0.0, fill, Stroke::new(DOT, Color32::WHITE))));
}
/// A life bar.
pub fn progress(p: &Painter, r: Rect, part: f32, colour: Color32) {
    let r = Rect::from_min_max(r.min.round(), r.max.round());
    let framed = r.height() >= 8.0;
    let room = if framed { r.shrink(DOT) } else { r };
    let mut m = Mesh::default();
    fx::block(&mut m, room, OUTLINE);
    // it fills up square by square
    let long = (room.width() * part.clamp(0.0, 1.0) / BIG).ceil() * BIG;
    if part > 0.0 {
        let full = Rect::from_min_size(room.min, vec2(long.min(room.width()), room.height()));
        fx::block(&mut m, full, colour);
        fx::block(&mut m, Rect::from_min_size(full.min, vec2(full.width(), DOT)), Color32::WHITE.gamma_multiply(0.45));
    }
    if framed { ring(&mut m, r, Color32::WHITE, true); }
    p.add(Shape::mesh(m));
}
/// The page ends in a shade made of fewer and fewer squares.
pub fn page_end(p: &Painter, r: Rect) {
    let mut m = Mesh::default();
    for row in 0..4 {
        let y = r.bottom() - DOT * (row + 1) as f32;
        let gap = [1, 2, 2, 4][row];
        for i in 0..(r.width() / DOT / gap as f32) as usize {
            let x = r.left() + DOT * (i * gap + row % 2) as f32;
            fx::block(&mut m, Rect::from_min_size(pos2(x, y), vec2(DOT, DOT)), OUTLINE);
        }
    }
    p.add(Shape::mesh(m));
}

fn chance(i: i32, j: i32) -> f32 { ((i as f32 * 127.1 + j as f32 * 311.7).sin() * 43_758.547).rem_euclid(1.0) }
/// Stars that twinkle a few times per second, never smoothly.
fn stars(m: &mut Mesh, ctx: &egui::Context, r: Rect, size: f32) {
    let moving = theme::moving(ctx);
    let beat = if moving { ctx.input(|i| (i.time * 2.5).floor() % 3600.0) as f32 } else { 0.0 };
    if moving && ctx.input(|i| i.focused) { ctx.request_repaint_after(std::time::Duration::from_millis(400)); }
    let step = 8.0 * size;
    for j in (r.top() / step) as i32..=(r.bottom() / step) as i32 {
        for i in (r.left() / step) as i32..=(r.right() / step) as i32 {
            let luck = chance(i, j);
            if luck < 0.8 { continue; }
            let at = pos2(i as f32, j as f32) * step + vec2(chance(j, i), chance(i + 7, j)) * (step - size);
            let star = Rect::from_min_size((at / size).round() * size, vec2(size, size));
            let shine = [0.25, 0.5, 0.85][((luck * 1000.0 + beat * 0.4) as usize) % 3];
            if r.contains_rect(star) { fx::block(m, star, Color32::WHITE.gamma_multiply(shine)); }
        }
    }
}
pub fn sky(p: &Painter, r: Rect) {
    let mut m = Mesh::default();
    stars(&mut m, p.ctx(), r, DOT);
    p.add(Shape::mesh(m));
}
/// Night over the hills, behind the numbers of the Stats page.
pub fn landscape(p: &Painter, r: Rect) {
    let mut m = Mesh::default();
    let bands = look().hero();
    for (i, (_, c)) in bands.iter().enumerate() {
        let at = |i: usize| r.top() + (r.height() * 0.8 * i as f32 / bands.len() as f32 / BIG).round() * BIG;
        fx::block(&mut m, Rect::from_min_max(pos2(r.left(), at(i)), pos2(r.right(), if i + 1 == bands.len() { r.bottom() } else { at(i + 1) })), *c);
    }
    stars(&mut m, p.ctx(), Rect::from_min_max(r.min, pos2(r.right(), r.top() + r.height() * 0.45)), DOT);
    let columns = (r.width() / BIG).ceil() as i32;
    let mut part = |x: f32, y: f32, w: f32, h: f32, c: Color32| fx::block(&mut m, Rect::from_min_size(r.min + vec2(x, y) * BIG, vec2(w, h) * BIG).intersect(r), c);
    let tall = (r.height() / BIG).floor();
    // the moon, then the castle, clear of the text on the left
    let castle = ((r.width() * 0.62).max(500.0) / BIG).floor();
    for y in -5..5 { for x in -5..5 {
        let (u, v) = (x as f32 + 0.5, y as f32 + 0.5);
        if u * u + v * v < 25.0 { part(castle - 16.0 + x as f32, 11.0 + y as f32, 1.0, 1.0, if chance(x, y) > 0.8 { rgb(0xD8C890) } else { rgb(0xFFF3C4) }); }
    } }
    let hill = |i: i32, wave: f32, low: f32, high: f32| tall - (low + high * (0.5 + 0.3 * (i as f32 / wave).sin() + 0.2 * (i as f32 / wave * 2.7 + 1.0).sin())).round();
    for i in 0..columns { let y = hill(i, 17.0, 14.0, 12.0); part(i as f32, y, 1.0, tall - y + 1.0, rgb(0x1A1C52)); }
    let foot = tall - 9.0;
    for (x, w, h) in [(0.0, 5.0, 20.0), (5.0, 10.0, 13.0), (15.0, 5.0, 24.0)] {
        part(castle + x, foot - h, w, h, rgb(0x0C0E30));
        let mut tooth = 0.0;
        while tooth < w { part(castle + x + tooth, foot - h - 1.0, 1.0, 1.0, rgb(0x0C0E30)); tooth += 2.0; }
    }
    for (x, y) in [(2.0, 15.0), (8.0, 9.0), (11.0, 9.0), (17.0, 19.0), (17.0, 12.0)] { part(castle + x, foot - y, 1.0, 2.0, rgb(0xFFD94A)); }
    for i in 0..columns {
        let y = hill(i, 11.0, 7.0, 5.0);
        part(i as f32, y, 1.0, tall - y + 1.0, rgb(0x0B2A2E));
        part(i as f32, y, 1.0, 1.0, rgb(0x1C5A48));
    }
    p.add(Shape::mesh(m));
}

/// Few colours, mixed by alternating squares, as on old consoles.
fn retro(c: [u8; 3], x: u32, y: u32) -> Color32 {
    const MIX: [[f32; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];
    const STEPS: f32 = 7.0;
    let lift = (MIX[y as usize % 4][x as usize % 4] + 0.5) / 16.0;
    let grey = c.iter().map(|v| *v as f32).sum::<f32>() / 3.0;
    let [r, g, b] = c.map(|v| {
        let v = (grey + (v as f32 - grey) * 1.25).clamp(0.0, 255.0);
        ((v / 255.0 * STEPS + lift).floor().min(STEPS) / STEPS * 255.0) as u8
    });
    Color32::from_rgb(r, g, b)
}
/// A picture redrawn in squares of `dot` points, cropped to fill `size`. Kept until its file changes.
pub fn art(ctx: &egui::Context, file: &std::path::Path, size: egui::Vec2, dot: f32, finished: bool) -> Option<TextureHandle> {
    let when = fs::metadata(file).ok()?.modified().ok()?;
    let (w, h) = ((size.x / dot).round().max(1.0) as u32, (size.y / dot).round().max(1.0) as u32);
    let id = egui::Id::new(("pixels", file, w, h, finished));
    if let Some((t, kept)) = ctx.data(|m| m.get_temp::<(std::time::SystemTime, TextureHandle)>(id)) { if t == when { return Some(kept); } }
    let img = image::load_from_memory(&fs::read(file).ok()?).ok()?;
    let small = img.resize_to_fill(w, h, image::imageops::FilterType::Triangle).into_rgb8();
    let pixels = small.enumerate_pixels().map(|(x, y, c)| if finished { fx::negative(c.0, 0.0) } else { retro(c.0, x, y) }).collect();
    let t = ctx.load_texture("pixels", egui::ColorImage { size: [w as usize, h as usize], pixels }, egui::TextureOptions::NEAREST);
    ctx.data_mut(|m| m.insert_temp(id, (when, t.clone())));
    Some(t)
}
pub const COVER: f32 = 2.5;
pub const ICON: f32 = 2.0;
/// The cover of the game being played, before it drifts across the banner.
pub fn banner(img: &image::DynamicImage) -> egui::ColorImage {
    let small = img.thumbnail(110, 165).into_rgb8();
    let pixels = small.enumerate_pixels().map(|(x, y, c)| retro(c.0, x, y)).collect();
    egui::ColorImage { size: [small.width() as usize, small.height() as usize], pixels }
}

/// The medal of the code: a full heart.
pub fn heart(p: &Painter, r: Rect) {
    const ROWS: [&str; 12] = ["__###___###__", "_#rrr#_#rrr#_", "#rwwrr#rrrrr#", "#rwrrrrrrrrd#", "#rrrrrrrrrrd#", "#rrrrrrrrrdd#",
        "_#rrrrrrrdd#_", "__#rrrrrdd#__", "___#rrrdd#___", "____#rdd#____", "_____#d#_____", "______#______"];
    let dot = (r.width() / 13.0).floor().max(1.0);
    let from = (r.center() - vec2(13.0, 12.0) * dot / 2.0).round();
    let mut m = Mesh::default();
    for (y, row) in ROWS.iter().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            let colour = match c { b'#' => rgb(0x3A0A1E), b'r' => rgb(0xE8344E), b'd' => rgb(0xA81C48), b'w' => Color32::WHITE, _ => continue };
            fx::block(&mut m, Rect::from_min_size(from + vec2(x as f32, y as f32) * dot, vec2(dot, dot)), colour);
        }
    }
    p.add(Shape::mesh(m));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn letters_fall_on_whole_pixels() {
        for ppp in [1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] {
            for size in [12.0, 15.0, 17.0, 26.0, 30.0, 40.0, 76.0] {
                let dot = theme::pixel_size(size, ppp) * ppp / 10.0;
                assert!((dot - dot.round()).abs() < 0.001 && dot >= 1.0, "{size} at {ppp}: {dot}");
            }
        }
    }
    #[test]
    fn lines_reach_both_ends() {
        assert_eq!(walk((0, 0), (3, 1)), [(0, 0), (1, 0), (2, 1), (3, 1)]);
        assert_eq!(walk((2, 2), (2, 2)), [(2, 2)]);
        assert!(drawn(&[pos2(-3.0, -3.0), pos2(4.0, 4.0)], false, NONE, Stroke::new(1.8, Color32::WHITE)).is_some());
    }
}
