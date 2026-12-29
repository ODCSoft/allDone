//! The completion card: a picture to share when every achievement of a game is unlocked, in the colours of the theme.
use super::*;
use egui::{epaint::{ImageData, Primitive, Vertex}, pos2, Align2, Painter, Pos2, Rect, Rounding, Stroke, TextureHandle};
use image::RgbaImage;
use std::{collections::HashMap, ffi::c_void, path::Path};

/// Of the card in points, and pixels in a point.
const SIZE: egui::Vec2 = vec2(600.0, 315.0);
const FINE: f32 = 2.0;
/// Behind the glass, since a picture has no desktop to show.
const NIGHT: look::Stops = &[(0.0, Color32::from_rgb(58, 54, 78)), (1.0, Color32::from_rgb(24, 23, 32))];

pub struct Card { id: String, art: RgbaImage, seen: TextureHandle, /** When it opened, if the game was just completed. */ party: Option<f64> }
#[cfg(test)]
impl Card { pub fn art(&self) -> &RgbaImage { &self.art } }
struct Facts { game: String, who: String, count: usize, when: f64, cover: PathBuf, rarest: Option<(String, usize, PathBuf)> }

// Drawing
fn photo(ctx: &egui::Context, file: &Path, size: egui::Vec2) -> Option<TextureHandle> {
    let img = image::load_from_memory(&fs::read(file).ok()?).ok()?;
    let img = img.resize_to_fill((size.x * FINE) as u32, (size.y * FINE) as u32, image::imageops::FilterType::Triangle).into_rgba8();
    let color = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
    Some(ctx.load_texture(file.display().to_string(), color, Default::default()))
}
/// A picture cropped to `r`, in pixels when the theme is.
fn picture(p: &Painter, file: &Path, r: Rect, round: f32, dot: f32) -> bool {
    let found = if pixel::on() { pixel::art(p.ctx(), file, r.size(), dot, false) } else { photo(p.ctx(), file, r.size()) };
    let Some(t) = found else { return false };
    p.add(look::picture(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), round.into()));
    true
}
/// One text, cut after `rows` lines. Gives its size.
fn write(p: &Painter, at: Pos2, text: &str, font: egui::FontId, colour: Color32, width: f32, rows: usize) -> egui::Vec2 {
    let mut job = egui::text::LayoutJob::simple(text.into(), font, colour, width);
    job.wrap.max_rows = rows;
    job.wrap.break_anywhere = rows == 1;
    let g = p.layout_job(job);
    let size = g.size();
    p.galley(at, g, colour);
    size
}
fn draw(ctx: &egui::Context, f: &Facts) {
    let (l, p) = (look::look(), ctx.layer_painter(egui::LayerId::background()));
    let whole = Rect::from_min_size(Pos2::ZERO, SIZE);
    let faint = Color32::from_white_alpha(205);
    if l.flat {
        p.rect_filled(whole, 0.0, l.bg);
        p.rect_filled(Rect::from_min_max(pos2(0.0, SIZE.y - 8.0), whole.max), 0.0, l.fills[1]);
    } else if l.key == "glass" {
        p.add(look::picture(look::texture(ctx, "card", NIGHT).id(), whole, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Rounding::ZERO));
        p.rect(whole.shrink(12.0), 22.0, Color32::from_white_alpha(14), Stroke::new(1.0, Color32::from_white_alpha(56)));
    } else {
        // the round corners of the banner stay outside, and the sunset moves away from the text
        let more = if l.card > 0.0 { vec2(24.0, 24.0) } else if vapor::on() { vec2(200.0, 6.0) } else { vec2(0.0, 6.0) };
        look::hero(&p, Rect::from_min_max(whole.min - vec2(l.card.min(24.0), l.card.min(24.0)), whole.max + more), true);
        // text stays readable over a landscape
        if l.card == 0.0 { p.rect_filled(whole, 0.0, Color32::from_black_alpha(90)); }
    }
    let cover = Rect::from_min_size(pos2(30.0, 37.0), vec2(160.0, 240.0));
    fx::glow(&p, cover, 0.6);
    if !picture(&p, &f.cover, cover, l.tile, pixel::COVER) {
        p.rect_filled(cover, l.tile, l.blank);
        p.text(cover.center(), Align2::CENTER_CENTER, f.game.chars().next().unwrap_or('?').to_uppercase().to_string(), theme::brand(84.0), Color32::WHITE);
    }
    let (left, right) = (cover.right() + 28.0, SIZE.x - 30.0);
    let width = right - left;
    // a label, and the name of the app facing it
    let g = p.layout_no_wrap("COMPLETED".into(), theme::brand(12.0), Color32::BLACK);
    let tag = Rect::from_min_size(pos2(left, 34.0), g.size() + vec2(16.0, 6.0));
    p.rect_filled(tag, l.radius.min(tag.height() / 2.0), l.fills[1]);
    p.galley(tag.min + vec2(8.0, 3.0), g, Color32::BLACK);
    let done = p.text(pos2(right, tag.center().y), Align2::RIGHT_CENTER, "D\u{2611}ne", theme::logo(20.0), if l.key == "chrome" { faint } else { l.bar_accent });
    p.text(done.left_center(), Align2::RIGHT_CENTER, "all", theme::logo(20.0), Color32::WHITE);

    // a short name leaves room, shared between the lines
    let font = theme::brand(27.0);
    let air = if p.layout(f.game.clone(), font.clone(), Color32::WHITE, width).rows.len() > 1 { 0.0 } else { 9.0 };
    let title = write(&p, pos2(left, 64.0 + air), &f.game, font, Color32::WHITE, width, 2);
    let y = 64.0 + title.y + 2.0 + 1.5 * air;
    let big = p.text(pos2(left, y), Align2::LEFT_TOP, "100%", theme::brand(50.0), Color32::WHITE);
    let beside = big.right() + 18.0;
    let middle = big.center().y - if kosmos::on() { 6.0 } else { 0.0 }; // its numbers sit high on their line
    let day = stats::day(f.when);
    let lines = [(format!("{} achievements", f.count), theme::brand(15.0), Color32::WHITE), (if day.is_empty() { f.who.clone() } else { format!("{}, {day}", f.who) }, theme::text(13.0), faint)];
    for (i, (text, font, colour)) in lines.into_iter().enumerate() { write(&p, pos2(beside, middle - 20.0 + 21.0 * i as f32), &text, font, colour, right - beside, 1); }
    theme::paint_bar(&p, Rect::from_min_size(pos2(left, big.bottom() + 4.0 + 0.7 * air), vec2(width, 10.0)), 1.0, l.fills[1]);

    let Some((name, share, icon)) = &f.rarest else { return };
    let row = Rect::from_min_size(pos2(left, cover.bottom() - 54.0), vec2(width, 54.0));
    let round = l.radius.min(14.0);
    p.rect_filled(row, round, Color32::from_black_alpha(if pixel::on() || vapor::on() { 170 } else { 90 }));
    let spot = Rect::from_min_size(row.min + vec2(8.0, 8.0), vec2(38.0, 38.0));
    let known = picture(&p, icon, spot, look::inside(round, 8.0, 0.0), pixel::ICON);
    let x = if known { spot.right() + 10.0 } else { row.left() + 12.0 };
    let share = rarity::paint(&p, pos2(row.right() - 12.0, row.center().y), *share, 16.0, rarity::pale(*share));
    write(&p, pos2(x, row.top() + 7.0), "Rarest achievement", theme::text(12.0), faint, share.left() - x - 10.0, 1);
    write(&p, pos2(x, row.top() + 26.0), name, theme::brand(14.0), Color32::WHITE, share.left() - x - 10.0, 1);
}

// From shapes to a picture, without a window
type Texture = (usize, usize, Vec<[f32; 4]>, bool);
fn render(f: &Facts) -> RgbaImage {
    let ctx = egui::Context::default();
    theme::apply(&ctx);
    let mut textures: HashMap<egui::TextureId, Texture> = HashMap::new();
    let mut shapes = vec![];
    // the second time, every texture is there
    for _ in 0..2 {
        let mut raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)), time: Some(0.0), ..Default::default() };
        if let Some(v) = raw.viewports.get_mut(&egui::ViewportId::ROOT) { v.native_pixels_per_point = Some(FINE); }
        let out = ctx.run(raw, |ctx| { draw(ctx, f); if pixel::on() { look::finish(ctx); } });
        for (id, d) in out.textures_delta.set {
            let ([w, h], new): ([usize; 2], Vec<[f32; 4]>) = match &d.image {
                ImageData::Color(c) => (c.size, c.pixels.iter().map(|p| p.to_array().map(f32::from)).collect()),
                ImageData::Font(f) => (f.size, f.srgba_pixels(None).map(|p| p.to_array().map(f32::from)).collect()),
            };
            match (d.pos, textures.get_mut(&id)) {
                (Some([x, y]), Some(t)) => for row in 0..h { t.2[(y + row) * t.0 + x..][..w].copy_from_slice(&new[row * w..][..w]); },
                _ => { textures.insert(id, (w, h, new, d.options.magnification == egui::TextureFilter::Nearest)); }
            }
        }
        shapes = out.shapes;
    }
    let (w, h) = ((SIZE.x * FINE) as usize, (SIZE.y * FINE) as usize);
    let mut to = vec![[0.0f32; 3]; w * h];
    for part in ctx.tessellate(shapes, FINE) {
        let Primitive::Mesh(m) = part.primitive else { continue };
        let Some(t) = textures.get(&m.texture_id) else { continue };
        let clip = Rect::from_min_max((part.clip_rect.min.to_vec2() * FINE).to_pos2().round(), (part.clip_rect.max.to_vec2() * FINE).to_pos2().round()).intersect(Rect::from_min_size(Pos2::ZERO, SIZE * FINE));
        if !clip.is_positive() { continue; }
        for i in m.indices.chunks_exact(3) { triangle(&mut to, w, clip, t, [0, 1, 2].map(|n| m.vertices[i[n] as usize])); }
    }
    RgbaImage::from_fn(w as u32, h as u32, |x, y| { let c = to[y as usize * w + x as usize].map(|v| v.round().clamp(0.0, 255.0) as u8); image::Rgba([c[0], c[1], c[2], 255]) })
}
fn sample(t: &Texture, u: f32, v: f32) -> [f32; 4] {
    let (w, h, px, near) = t;
    let (x, y) = ((u * *w as f32 - 0.5).clamp(0.0, *w as f32 - 1.0), (v * *h as f32 - 0.5).clamp(0.0, *h as f32 - 1.0));
    if *near { return px[y.round() as usize * w + x.round() as usize]; }
    let (ix, iy) = (x as usize, y as usize);
    let (jx, jy, a, b) = ((ix + 1).min(w - 1), (iy + 1).min(h - 1), x.fract(), y.fract());
    std::array::from_fn(|n| (px[iy * w + ix][n] * (1.0 - a) + px[iy * w + jx][n] * a) * (1.0 - b) + (px[jy * w + ix][n] * (1.0 - a) + px[jy * w + jx][n] * a) * b)
}
/// Blended over what is there, as on the screen. Pixels on an edge shared by two triangles are painted once.
fn triangle(to: &mut [[f32; 3]], wide: usize, clip: Rect, t: &Texture, mut v: [Vertex; 3]) {
    for q in &mut v { q.pos = (q.pos.to_vec2() * FINE).to_pos2(); }
    let cross = |a: Pos2, b: Pos2, x: f32, y: f32| (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x);
    if cross(v[0].pos, v[1].pos, v[2].pos.x, v[2].pos.y) < 0.0 { v.swap(1, 2); }
    let area = cross(v[0].pos, v[1].pos, v[2].pos.x, v[2].pos.y);
    if area <= 0.0 { return; }
    let edges = [(v[1].pos, v[2].pos), (v[2].pos, v[0].pos), (v[0].pos, v[1].pos)];
    let mine = edges.map(|(a, b)| b.y < a.y || (b.y == a.y && b.x > a.x));
    let colour = v.map(|q| q.color.to_array().map(f32::from));
    let same = v[0].uv == v[1].uv && v[1].uv == v[2].uv;
    let one = sample(t, v[0].uv.x, v[0].uv.y);
    let low = |a: f32, b: f32, c: f32, least: f32| a.min(b).min(c).max(least).floor() as usize;
    let high = |a: f32, b: f32, c: f32, most: f32| a.max(b).max(c).min(most).ceil().max(0.0) as usize;
    for y in low(v[0].pos.y, v[1].pos.y, v[2].pos.y, clip.min.y)..high(v[0].pos.y, v[1].pos.y, v[2].pos.y, clip.max.y) {
        for x in low(v[0].pos.x, v[1].pos.x, v[2].pos.x, clip.min.x)..high(v[0].pos.x, v[1].pos.x, v[2].pos.x, clip.max.x) {
            let k: [f32; 3] = std::array::from_fn(|n| cross(edges[n].0, edges[n].1, x as f32 + 0.5, y as f32 + 0.5));
            if (0..3).any(|n| k[n] < 0.0 || (k[n] == 0.0 && !mine[n])) { continue; }
            let k = k.map(|k| k / area);
            let mix = |a: f32, b: f32, c: f32| k[0] * a + k[1] * b + k[2] * c;
            let texel = if same { one } else { sample(t, mix(v[0].uv.x, v[1].uv.x, v[2].uv.x), mix(v[0].uv.y, v[1].uv.y, v[2].uv.y)) };
            let c: [f32; 4] = std::array::from_fn(|n| mix(colour[0][n], colour[1][n], colour[2][n]) * texel[n] / 255.0);
            let under = &mut to[y * wide + x];
            for n in 0..3 { under[n] = c[n] + under[n] * (1.0 - c[3] / 255.0); }
        }
    }
}

// Sharing
#[link(name = "user32")]
extern "system" {
    fn OpenClipboard(window: isize) -> i32;
    fn EmptyClipboard() -> i32;
    fn CloseClipboard() -> i32;
    fn SetClipboardData(format: u32, data: *mut c_void) -> *mut c_void;
    fn RegisterClipboardFormatA(name: *const u8) -> u32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GlobalAlloc(flags: u32, size: usize) -> *mut c_void;
    fn GlobalLock(data: *mut c_void) -> *mut c_void;
    fn GlobalUnlock(data: *mut c_void) -> i32;
    fn GlobalFree(data: *mut c_void) -> *mut c_void;
}
/// The picture as Windows keeps them: a header, then its lines from the bottom up.
fn bitmap(img: &RgbaImage) -> Vec<u8> {
    let (w, h) = img.dimensions();
    let mut out = vec![];
    for n in [40, w, h, 1 | 32 << 16, 0, w * h * 4, 0, 0, 0, 0] { out.extend(n.to_le_bytes()); }
    for y in (0..h).rev() { for x in 0..w { let [r, g, b, a] = img.get_pixel(x, y).0; out.extend([b, g, r, a]); } }
    out
}
fn png(img: &RgbaImage) -> Vec<u8> {
    let mut out = std::io::Cursor::new(vec![]);
    let _ = img.write_to(&mut out, image::ImageOutputFormat::Png);
    out.into_inner()
}
/// Puts the picture on the clipboard, once as a PNG and once the older way, so any app can paste it.
pub fn copy(img: &RgbaImage, window: isize) -> bool {
    let (png, old) = (png(img), bitmap(img));
    // SAFETY: each block is as long as what is copied into it. Windows owns the ones it accepts, the others are freed.
    unsafe {
        if OpenClipboard(window) == 0 { return false; }
        EmptyClipboard();
        let mut kept = 0;
        for (format, bytes) in [(RegisterClipboardFormatA(b"PNG\0".as_ptr()), &png), (8, &old)] {
            let block = GlobalAlloc(2, bytes.len());
            if block.is_null() { continue; }
            let at = GlobalLock(block);
            if !at.is_null() {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), at.cast(), bytes.len());
                GlobalUnlock(block);
                if format != 0 && !SetClipboardData(format, block).is_null() { kept += 1; continue; }
            }
            GlobalFree(block);
        }
        CloseClipboard();
        kept > 0
    }
}

/// Squares in the colours of a finished game, thrown up from behind the card.
fn confetti(ctx: &egui::Context, r: Rect, k: f32) {
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("confetti")));
    let l = look::look();
    for i in 0..90u32 {
        let chance = |n: u32| kosmos::chance(i * 5 + n);
        let from = pos2(r.left() + r.width() * chance(1), r.top() + 20.0);
        let up = 90.0 + 190.0 * chance(2);
        let at = from + vec2((chance(3) - 0.5) * 260.0 * k, -up * k * 2.2 + 620.0 * k * k);
        p.rect_filled(Rect::from_center_size(at, egui::Vec2::splat(4.0 + 4.0 * chance(4))), 0.0, l.shine[1][i as usize % 4].gamma_multiply((1.0 - k).min(0.3) / 0.3));
    }
}

impl App {
    pub fn finished(&self, id: &str) -> bool { let (d, t) = self.count(&[id.to_string()]); t > 0 && d == t }
    fn facts(&self, id: &str) -> Facts {
        let done = &self.prof()["games"][id]["done"];
        let all: Vec<&Value> = self.d["games"][id]["achievements"].as_array().into_iter().flatten().filter(|a| self.counted(a) && done.get(s(&a["id"])).is_some()).collect();
        let rarest = all.iter().filter(|a| a["percent"].as_f64().is_some()).min_by(|a, b| a["percent"].as_f64().unwrap_or(0.0).total_cmp(&b["percent"].as_f64().unwrap_or(0.0)));
        Facts {
            game: self.name(id), who: self.who(), count: all.len(), cover: cover_file(id),
            when: all.iter().filter_map(|a| done[s(&a["id"])].as_f64()).fold(0.0, f64::max),
            rarest: rarest.filter(|_| self.opt("rarity")).and_then(|a| Some((s(&a["name"]), rarity::of(a)?, icon_file(&s(&a["icon"]))))),
        }
    }
    /// `party`: the game was completed just now.
    pub fn open_card(&mut self, ctx: &egui::Context, id: &str, party: bool) {
        let art = look::at_density(FINE, || render(&self.facts(id)));
        let seen = ctx.load_texture("completion card", egui::ColorImage::from_rgba_unmultiplied([art.width() as usize, art.height() as usize], art.as_raw()), Default::default());
        self.card = Some(Card { id: id.into(), art, seen, party: party.then(|| ctx.input(|i| i.time)) });
    }
    pub fn card_window(&mut self, ctx: &egui::Context) {
        let Some(card) = &self.card else { return };
        let (mut open, mut save, mut copied, mut place) = (true, false, false, Rect::NOTHING);
        let screen = ctx.screen_rect().size();
        let width = (screen.x - 80.0).min((screen.y - 190.0) * SIZE.x / SIZE.y).clamp(200.0, 560.0);
        theme::window(ctx, if card.party.is_some() { "Game completed!" } else { "Completion card" }).id(egui::Id::new("card")).open(&mut open).show(ctx, |ui| {
            ui.set_width(width);
            let look = look::look();
            let round = if look.flat { 0.0 } else { theme::corner(ui) };
            place = ui.add(egui::Image::new((card.seen.id(), vec2(width, width * SIZE.y / SIZE.x))).rounding(round)).rect;
            ui.painter().rect_stroke(place, round, theme::edge(look.line));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                save = ui.add(theme::primary("Save picture...")).clicked();
                copied = ui.button("Copy picture").on_hover_text("Then paste it in Discord or anywhere else").clicked();
            });
        });
        if let Some(start) = card.party.filter(|_| theme::moving(ctx)) {
            let k = theme::progress(ctx, start, 1.8);
            if k < 1.0 { confetti(ctx, place, k); }
        }
        if copied { self.status = if copy(&card.art, glass::window().unwrap_or(0)) { "Picture copied" } else { "Could not copy the picture" }.into(); }
        if save {
            let file = format!("{} - 100%.png", self.file_name(&card.id));
            if let Some(to) = rfd::FileDialog::new().add_filter("Picture", &["png"]).set_file_name(file).save_file() {
                self.status = match fs::write(&to, png(&card.art)) { Ok(()) => format!("Saved to {}", to.display()), Err(e) => format!("Could not save the picture: {e}") };
            }
        }
        if !open { self.card = None; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app() -> App {
        std::env::set_var("APPDATA", std::env::temp_dir().join("alldone-test"));
        fs::create_dir_all(dir()).unwrap();
        let (tx, rx) = mpsc::channel();
        App::blank(json!({"games": {"1": {"name": "A game with quite a long name, long enough for more than two lines of the card", "achievements": [
            {"id": "a", "name": "A", "percent": 40.0}, {"id": "b", "name": "B", "percent": 2.5}, {"id": "c", "name": "C", "percent": 0.1, "tags": ["impossible"]}]}},
            "settings": {}, "profile": "p", "profiles": {"p": {"games": {"1": {"done": {"a": 1798000000.0, "b": 1797000000.0}}}}}}), tx, rx)
    }
    #[test]
    fn the_card_tells_the_truth() {
        let mut app = app();
        assert!(app.finished("1"));
        let f = app.facts("1");
        assert_eq!((f.count, f.when, f.rarest.map(|r| r.1)), (2, 1798000000.0, Some(4)));
        // for true completion, the impossible one counts too
        app.d["settings"]["opt"]["impossible"] = json!(false);
        assert!(!app.finished("1") && app.count(&["1".into()]) == (2, 3));
    }
    #[test]
    fn it_is_drawn_in_every_theme() {
        let (ctx, mut app) = (egui::Context::default(), app());
        for l in &look::LOOKS {
            look::choose(&ctx, l.key);
            app.open_card(&ctx, "1", true);
            let art = &app.card.as_ref().unwrap().art;
            assert_eq!(art.dimensions(), (1200, 630));
            let different = art.pixels().collect::<std::collections::HashSet<_>>().len();
            assert!(different > 50, "{}: {different} colours", l.key);
        }
    }
    #[test]
    fn windows_gets_the_lines_from_the_bottom_up() {
        let img = RgbaImage::from_raw(1, 2, vec![1, 2, 3, 255, 4, 5, 6, 255]).unwrap();
        let b = bitmap(&img);
        assert_eq!((b.len(), &b[..4], &b[12..16], &b[40..]), (48, &[40u8, 0, 0, 0][..], &[1u8, 0, 32, 0][..], &[6u8, 5, 4, 255, 3, 2, 1, 255][..]));
    }
}