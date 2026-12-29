//! The themes: fonts, colours and shapes. Sizes and transitions are the same in all of them.
use super::*;
use egui::{epaint::{Mesh, RectShape, Shadow}, pos2, Rect, Rounding, Shape, Stroke, TextureHandle};
use std::cell::Cell;

pub type Stops = &'static [(f32, Color32)];
const fn rgb(hex: u32) -> Color32 { Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8) }
/// White or black glass.
const fn white(a: u8) -> Color32 { Color32::from_rgba_premultiplied(a, a, a, a) }
const fn black(a: u8) -> Color32 { Color32::from_rgba_premultiplied(0, 0, 0, a) }

pub struct Look {
    pub key: &'static str, pub label: &'static str,
    /// Flat and square, painted by egui alone.
    pub flat: bool,
    pub light: bool,
    /// Windows fonts, best first. They are read from this PC and never shipped with the app.
    pub body: &'static [&'static str], pub brand: &'static [&'static str],
    pub bg: Color32, pub surface: Color32, pub window: Color32, pub field: Color32, pub line: Color32,
    pub ink: Color32, pub muted: Color32, pub red: Color32,
    pub selected: Color32, pub on_selected: Color32, pub button: Color32, pub hot: Color32, pub edge_hot: Color32,
    pub primary: Color32, pub on_primary: Color32,
    /// Sidebar lines: at rest, under the pointer, open.
    pub row: [Color32; 3],
    /// Text on the title bars.
    pub bar_ink: Color32, pub bar_accent: Color32,
    /// Under way and finished: as text, then as a filled bar.
    pub tones: [Color32; 2], pub fills: [Color32; 2],
    pub hues: [Color32; 7],
    /// Where a cover is missing.
    pub blank: Color32,
    pub line_width: f32,
    /// Corners of buttons, cards, covers and windows.
    pub radius: f32, pub card: f32, pub tile: f32, pub frame: Rounding,
    gloss: Stops, bar: Stops, side: Stops, hero: Stops,
    /// Finished covers: the colour for each lightness of the negative. With a rainbow, the tint depends on the place instead.
    cover: Stops, rainbow: Stops,
    /// Moving pixels: under way, finished. The last colour is the first one, so they loop.
    pub shine: [[Color32; 5]; 2],
    /// Light around finished covers, cycling through these.
    pub glow: &'static [Color32],
}

const fn all(r: f32) -> Rounding { Rounding { nw: r, ne: r, sw: r, se: r } }
const fn top(r: f32) -> Rounding { Rounding { nw: r, ne: r, sw: 0.0, se: 0.0 } }
/// Franchise colours dark enough to read on a light background. Same order as `HUES`.
const DEEP: [Color32; 7] = [rgb(0x6B5200), rgb(0x1F4FB8), rgb(0xA32E12), rgb(0x005F85), rgb(0x7326B0), rgb(0x8A3D00), rgb(0x12612C)];

pub static LOOKS: [Look; 7] = [
    Look {
        key: "brutalist", label: "Brutalist", flat: true, light: false, body: &[], brand: &[],
        bg: rgb(0x0C0C0D), surface: rgb(0x18181A), window: rgb(0x18181A), field: rgb(0x040405), line: rgb(0x46464A),
        ink: rgb(0xF1F2F5), muted: rgb(0xACACB2), red: rgb(0xFF6E64),
        selected: rgb(0x2C58E2), on_selected: Color32::WHITE, button: rgb(0x222225), hot: rgb(0x36363C), edge_hot: rgb(0xF1F2F5),
        primary: rgb(0xF1F2F5), on_primary: Color32::BLACK,
        row: [Color32::TRANSPARENT, rgb(0x18181A), rgb(0x36363C)],
        bar_ink: rgb(0xF1F2F5), bar_accent: fx::BLUE,
        tones: [fx::ORANGE, fx::BLUE], fills: [fx::ORANGE, fx::BLUE],
        hues: [rgb(0xE3C30F), rgb(0x5B8CFF), rgb(0xFF7A5C), rgb(0x38BDF8), rgb(0xC084FC), rgb(0xFB923C), rgb(0x4ADE80)],
        blank: rgb(0x26262A), line_width: 2.0,
        radius: 0.0, card: 0.0, tile: 0.0, frame: all(0.0), gloss: &[], bar: &[], side: &[], hero: &[],
        cover: &[(0.0, rgb(0x061678)), (0.5, rgb(0x3273FF)), (1.0, rgb(0xFFFFFF))], rainbow: &[],
        shine: [[rgb(0xFF5A00), rgb(0xFFB400), rgb(0xFFF05A), rgb(0xFF8200), rgb(0xFF5A00)], [rgb(0x1432D2), rgb(0x468CFF), rgb(0xFAFCFF), rgb(0x78B4FF), rgb(0x1432D2)]],
        glow: &[fx::BLUE, rgb(0xBEE1FF)],
    },
    // Luna Blue: beige dialogs, blue title bars, a green Start button
    Look {
        key: "xp", label: "Windows XP", flat: false, light: true, body: &["tahoma.ttf"], brand: &["tahomabd.ttf", "trebucbd.ttf"],
        bg: rgb(0xECE9D8), surface: rgb(0xFFFFFF), window: rgb(0xECE9D8), field: rgb(0xFFFFFE), line: rgb(0xACA899),
        ink: rgb(0x101820), muted: rgb(0x55534A), red: rgb(0xB3200E),
        selected: rgb(0x316AC5), on_selected: Color32::WHITE, button: rgb(0xF6F5EF), hot: rgb(0xFFF1CF), edge_hot: rgb(0xE59700),
        primary: rgb(0x2A7A2A), on_primary: Color32::WHITE,
        row: [rgb(0xD6DFF7), rgb(0xEAF0FD), rgb(0xFFFFFF)],
        bar_ink: Color32::WHITE, bar_accent: rgb(0xFFE27A),
        tones: [rgb(0x8F3D00), rgb(0x1A4FB0)], fills: [rgb(0xF59A00), rgb(0x3F8CF3)],
        hues: DEEP, blank: rgb(0xC9D6F0), line_width: 1.0,
        radius: 3.0, card: 5.0, tile: 4.0, frame: top(8.0),
        gloss: &[(0.0, white(150)), (0.35, white(40)), (0.6, Color32::TRANSPARENT), (1.0, black(34))],
        bar: &[(0.0, rgb(0x0A54D8)), (0.06, rgb(0x3F8FFA)), (0.14, rgb(0x0F62E8)), (0.45, rgb(0x0353DB)), (0.86, rgb(0x0660F0)), (0.94, rgb(0x0450CE)), (1.0, rgb(0x0138A4))],
        side: &[(0.0, rgb(0x7BA2E7)), (1.0, rgb(0x6375D6))],
        hero: &[(0.0, rgb(0x2A50B4)), (0.5, rgb(0x3D66C6)), (1.0, rgb(0x2A50B4))],
        // the red of the close button, then the blue of the others
        cover: &[(0.0, rgb(0x01287C)), (0.45, rgb(0x0A5BE0)), (0.75, rgb(0x7DB0FF)), (1.0, rgb(0xFFFFFF))], rainbow: &[],
        shine: [[rgb(0xC8300F), rgb(0xE8603A), rgb(0xFFC2AE), rgb(0xD8431F), rgb(0xC8300F)], [rgb(0x0353DB), rgb(0x3F8FFA), rgb(0xFFFFFF), rgb(0x7DB0FF), rgb(0x0353DB)]],
        glow: &[rgb(0x2F6BE4), rgb(0x7DB0FF)],
    },
    // The app is a sheet of frosted glass, see glass.rs
    Look {
        key: "glass", label: "Glass", flat: false, light: false, body: &["segoeui.ttf"], brand: &["seguisb.ttf", "segoeuib.ttf"],
        bg: rgb(0x1A1A20), surface: white(16), window: rgb(0x26262E), field: black(70), line: white(56),
        ink: rgb(0xFFFFFF), muted: rgb(0xE4E4EA), red: rgb(0xFFD2D2),
        selected: rgb(0xFFFFFF), on_selected: rgb(0x1C1C24), button: white(18), hot: white(24), edge_hot: white(200),
        primary: rgb(0xFFFFFF), on_primary: rgb(0x1C1C24),
        row: [Color32::TRANSPARENT, white(9), white(18)],
        bar_ink: Color32::WHITE, bar_accent: rgb(0xD6E9FF),
        tones: [rgb(0xFFDDB0), rgb(0xD0E6FF)], fills: [rgb(0xFFB45C), rgb(0x8CC6FF)],
        hues: [rgb(0xFBE67E), rgb(0xD0E0FF), rgb(0xFFD6CB), rgb(0xB4E9FF), rgb(0xEDDBFF), rgb(0xFFDAB5), rgb(0xB8F6CF)],
        blank: white(26), line_width: 1.0,
        radius: 12.0, card: 22.0, tile: 16.0, frame: all(12.0 + theme::WINDOW_GAP),
        gloss: &[(0.0, white(20)), (1.0, Color32::TRANSPARENT)],
        bar: &[(0.0, white(22)), (1.0, white(6))], side: &[], hero: &[],
        cover: &[(0.0, rgb(0x463C78)), (1.0, rgb(0xFFFFFF))],
        rainbow: &[(0.0, rgb(0xFFB8D9)), (0.22, rgb(0xFFD3AE)), (0.4, rgb(0xFFF3AE)), (0.58, rgb(0xB9F3CB)), (0.78, rgb(0xAEDCFF)), (1.0, rgb(0xD3BEFF))],
        shine: [[Color32::WHITE; 5], [rgb(0xFFB8D9), rgb(0xFFF3AE), rgb(0xB9F3CB), rgb(0xAEDCFF), rgb(0xFFB8D9)]],
        glow: &[rgb(0xFFC4E2), rgb(0xFFE9B8), rgb(0xC2F7D6), rgb(0xBCDFFF), rgb(0xDCC8FF)],
    },
    // The secret one, see secret.rs
    Look {
        key: "chrome", label: "Chrome", flat: false, light: true, body: &["bahnschrift.ttf", "segoeui.ttf"], brand: &["bahnschrift.ttf", "seguisb.ttf"],
        bg: rgb(0xC6C5C7), surface: rgb(0xD5D5D8), window: rgb(0xCDCDD0), field: rgb(0xECEDEF), line: rgb(0xA3A4A9),
        ink: rgb(0x121215), muted: rgb(0x424349), red: rgb(0x8E1530),
        // buttons are drawn by silver.rs from these
        selected: rgb(0x9A9BA0), on_selected: rgb(0x0B0B10), button: rgb(0xC8CACD), hot: rgb(0xE6E8EB), edge_hot: rgb(0x55565C),
        primary: rgb(0x26262C), on_primary: Color32::WHITE,
        row: [Color32::TRANSPARENT, rgb(0xD5D5D8), rgb(0xE2E2E5)],
        bar_ink: rgb(0x121215), bar_accent: rgb(0x4A4B51),
        tones: [rgb(0x7A3300), rgb(0x1F3F9C)], fills: [rgb(0xF59A3A), rgb(0x6A9CF5)],
        hues: [rgb(0x5C4700), rgb(0x1B45A3), rgb(0x8F2810), rgb(0x00506F), rgb(0x6620A0), rgb(0x7A3600), rgb(0x0F5526)],
        blank: rgb(0xB4B5B9), line_width: 1.0,
        radius: 18.0, card: 26.0, tile: 8.0, frame: all(18.0 + theme::WINDOW_GAP),
        gloss: &[(0.0, white(110)), (0.5, white(20)), (1.0, black(30))],
        bar: &[(0.0, rgb(0xE6E7E9)), (0.5, rgb(0xD2D3D6)), (1.0, rgb(0xB9BABD))], side: &[(0.0, rgb(0xC6C5C7)), (1.0, rgb(0xC6C5C7))],
        hero: &[(0.0, rgb(0x5E5F66)), (0.48, rgb(0x34353B)), (0.5, rgb(0x232328)), (1.0, rgb(0x3E3F46))],
        // it darkens again half way, like folds of polished metal; the rainbow is the light caught between them
        cover: &[(0.0, rgb(0x050507)), (0.24, rgb(0x4A4A50)), (0.42, rgb(0xF4F5F7)), (0.56, rgb(0x55555B)), (0.76, rgb(0xC6C8CC)), (1.0, rgb(0xFFFFFF))],
        rainbow: &[(0.0, rgb(0xE8EAEE)), (0.35, rgb(0xC08A74)), (0.6, rgb(0xD9DCE2)), (0.8, rgb(0xB8B27C)), (1.0, rgb(0xE8EAEE))],
        shine: [[Color32::WHITE; 5], [rgb(0x5E5F66), rgb(0xFFFFFF), rgb(0x9A9CA3), rgb(0xC08A74), rgb(0x5E5F66)]],
        glow: &[rgb(0xFFFFFF), rgb(0x6E7077), rgb(0xF4F5F7), rgb(0x9A9CA3)],
    },
    // Another secret one, drawn by pixel.rs: blue boxes with white frames, as in old role-playing games
    Look {
        key: "pixel", label: "Pixel Art", flat: false, light: false, body: &[], brand: &[],
        bg: rgb(0x0E1230), surface: rgb(0x1A2358), window: rgb(0x18226A), field: rgb(0x070A1E), line: rgb(0x6070C8),
        ink: rgb(0xF8F8F8), muted: rgb(0xBCC8F4), red: rgb(0xFF9A90),
        selected: rgb(0xB8336A), on_selected: Color32::WHITE, button: rgb(0x2B3A8C), hot: rgb(0x3D50B4), edge_hot: rgb(0xF8F8F8),
        primary: rgb(0xFFD94A), on_primary: rgb(0x1A1440),
        row: [Color32::TRANSPARENT, rgb(0x1A2358), rgb(0x2B3A8C)],
        bar_ink: Color32::WHITE, bar_accent: rgb(0xFFD94A),
        tones: [rgb(0xFFD94A), rgb(0x86F08E)], fills: [rgb(0xFFC22E), rgb(0x58D868)],
        hues: [rgb(0xFBE67E), rgb(0xB9CDFF), rgb(0xFFB3A1), rgb(0x8FDCFF), rgb(0xDDBBFF), rgb(0xFFC48C), rgb(0x9DEDB9)],
        blank: rgb(0x232E72), line_width: 2.0,
        radius: 0.0, card: 0.0, tile: 0.0, frame: all(0.0),
        gloss: &[(0.0, Color32::TRANSPARENT), (1.0, Color32::TRANSPARENT)],
        bar: &[(0.0, rgb(0x2B3A8C)), (0.5, rgb(0x2B3A8C)), (1.0, rgb(0x2B3A8C))], side: &[(0.0, rgb(0x121740)), (1.0, rgb(0x121740))],
        hero: &[(0.0, rgb(0x0B1033)), (0.33, rgb(0x151B50)), (0.66, rgb(0x262A6E)), (1.0, rgb(0x40387E))],
        // coins under way, and the four greens of a pocket console when finished
        cover: &[(0.0, rgb(0x0F380F)), (0.34, rgb(0x306230)), (0.67, rgb(0x8BAC0F)), (1.0, rgb(0xD8F07A))], rainbow: &[],
        shine: [[rgb(0xE08A00), rgb(0xFFC22E), rgb(0xFFF6B0), rgb(0xFFD94A), rgb(0xE08A00)], [rgb(0x1E8A3C), rgb(0x58D868), rgb(0xE8FFD0), rgb(0x86F08E), rgb(0x1E8A3C)]],
        glow: &[rgb(0x58D868), rgb(0xE8FFD0)],
    },
    // Another secret one, drawn by vapor.rs
    Look {
        key: "vapor", label: "Vaporwave", flat: false, light: true, body: &["msgothic.ttc", "YuGothR.ttc", "micross.ttf"], brand: &["msgothic.ttc", "YuGothB.ttc", "arialbd.ttf"],
        bg: rgb(0xFFCBDD), surface: rgb(0xFFE3EE), window: rgb(0xFBD3E3), field: rgb(0xFFFAFD), line: rgb(0xC4749F),
        ink: rgb(0x240A40), muted: rgb(0x4E2368), red: rgb(0x8A0C30),
        selected: rgb(0x2A1A8C), on_selected: Color32::WHITE, button: rgb(0xF9C4DA), hot: rgb(0xC9F7E9), edge_hot: rgb(0x0F9C90),
        primary: rgb(0x0A756C), on_primary: Color32::WHITE,
        row: [Color32::TRANSPARENT, rgb(0xFFE3EE), rgb(0xFFF6FA)],
        bar_ink: Color32::WHITE, bar_accent: rgb(0x7CFFD8),
        tones: [rgb(0x8E0B5C), rgb(0x00505A)], fills: [rgb(0xFF6FB5), rgb(0x3FE0D0)],
        hues: [rgb(0x5C4700), rgb(0x1B45A3), rgb(0x8F2810), rgb(0x00506F), rgb(0x6620A0), rgb(0x7A3600), rgb(0x0F5526)],
        blank: rgb(0xE3B6E8), line_width: 1.0,
        radius: 0.0, card: 0.0, tile: 0.0, frame: all(0.0),
        gloss: &[(0.0, white(90)), (0.5, white(20)), (1.0, Color32::TRANSPARENT)],
        bar: vapor::TITLE, side: &[(0.0, rgb(0xFBC8DE)), (0.6, rgb(0xDDCBF7)), (1.0, rgb(0xC4E4F8))],
        hero: &[(0.0, rgb(0x2A0F5E)), (0.6, rgb(0x7A1E9E)), (1.0, rgb(0xB8288F))],
        // hot pink under way, the cyan of the sea when finished
        cover: &[(0.0, rgb(0x1B0F6B)), (0.45, rgb(0x0FA3C8)), (0.75, rgb(0x7FF0E0)), (1.0, rgb(0xFFFFFF))], rainbow: &[],
        shine: [[rgb(0xFF2E9A), rgb(0xFF7AC4), rgb(0xFFE0F2), rgb(0xFF58B0), rgb(0xFF2E9A)], [rgb(0x0FA3C8), rgb(0x3FE0D0), rgb(0xF2FFFC), rgb(0x7CFFD8), rgb(0x0FA3C8)]],
        glow: &[rgb(0x18C4C8), rgb(0xB8FFF0)],
    },
    // The last secret one, drawn by kosmos.rs
    Look {
        key: "kosmos", label: "Kosmos", flat: false, light: false, body: &["segoeui.ttf"], brand: &["seguisb.ttf", "segoeuib.ttf"],
        // boxes are drawn from the surface down to a darker violet
        bg: rgb(0x07061A), surface: rgb(0x2A1B66), window: rgb(0x2A1C67), field: rgb(0x0C0828), line: rgb(0x54489A),
        ink: rgb(0xF4F1FF), muted: rgb(0xC9C3E6), red: rgb(0xFFA3B4),
        selected: rgb(0xF2C66D), on_selected: rgb(0x1E1403), button: rgb(0x150E38), hot: rgb(0x35285F), edge_hot: rgb(0xF2C66E),
        primary: rgb(0xF2C66C), on_primary: rgb(0x1E1403),
        row: [Color32::TRANSPARENT, rgb(0x191338), kosmos::EMBER],
        bar_ink: rgb(0xFFF3C4), bar_accent: rgb(0xF2C66D),
        tones: [rgb(0xF2C66D), rgb(0x6FE8BC)], fills: [rgb(0xF2C66D), rgb(0x4FD8A6)],
        hues: [rgb(0xFBE67E), rgb(0xB9CDFF), rgb(0xFFB3A1), rgb(0x8FDCFF), rgb(0xDDBBFF), rgb(0xFFC48C), rgb(0x9DEDB9)],
        blank: rgb(0x20164F), line_width: 1.0,
        radius: 12.0, card: 20.0, tile: 12.0, frame: all(12.0 + theme::WINDOW_GAP),
        gloss: &[(0.0, white(40)), (0.5, white(8)), (1.0, Color32::TRANSPARENT)],
        bar: &[(0.0, rgb(0x3A2888)), (1.0, rgb(0x24185A))], side: &[(0.0, rgb(0x0B0824)), (1.0, rgb(0x080619))],
        hero: &[(0.0, rgb(0x35228A)), (0.6, rgb(0x1D1250)), (1.0, rgb(0x120B32))],
        // gold under way, the emerald nebula of its packs when finished
        cover: &[(0.0, rgb(0x06202E)), (0.45, rgb(0x148A6A)), (0.75, rgb(0x86EFC6)), (1.0, rgb(0xFFFFFF))], rainbow: &[],
        shine: [[rgb(0xB9822B), rgb(0xF2C66D), rgb(0xFFF3C4), rgb(0xE0A948), rgb(0xB9822B)], [rgb(0x0F7A5C), rgb(0x4FD8A6), rgb(0xEFFFF8), rgb(0x86EFC6), rgb(0x0F7A5C)]],
        glow: &[rgb(0x4FD8A6), rgb(0xD0FFEC)],
    }];
impl Look { pub fn hero(&self) -> Stops { self.hero } }


/// What the metal reflects, from the shaded side of a fold to its light: the silver of the buttons.
const ROOM: Stops = &[(0.0, rgb(0x77787E)), (0.28, rgb(0xA5A6AB)), (0.5, rgb(0xD6D7DA)), (0.64, rgb(0xFFFFFF)), (0.74, rgb(0xF1F2F4)), (0.88, rgb(0x96979D)), (1.0, rgb(0xC2C3C7))];
/// Liquid chrome at a point; 1 is the width of the window.
fn liquid(x: f32, y: f32) -> Color32 {
    let (mut u, mut v) = (x * 4.4 + y * 1.9, y * 4.6 - x * 1.7);
    for i in 0..3 {
        let n = i as f32;
        u += 0.62 * (v * 1.35 + n * 1.7 + 0.4).sin();
        v += 0.55 * (u * 1.15 + n * 2.3).sin();
    }
    at(ROOM, 0.5 + 0.5 * (v * 2.3 + 0.6 * u.sin()).sin())
}
/// The same metal in full light, for the medal and the icon.
pub fn chrome(x: f32, y: f32) -> Color32 { theme::mix(liquid(x * 0.55 + 0.2, y * 0.55 + 0.1), rgb(0xE8E9EC), 0.15) }
pub fn chrome_texture(ctx: &egui::Context) -> egui::TextureId {
    let id = egui::Id::new("liquid");
    if let Some(t) = ctx.data(|m| m.get_temp::<TextureHandle>(id)) { return t.id(); }
    const N: usize = 128;
    let pixels = (0..N * N).map(|i| chrome((i % N) as f32 / N as f32, (i / N) as f32 / N as f32)).collect();
    let t = ctx.load_texture("liquid", egui::ColorImage { size: [N, N], pixels }, Default::default());
    ctx.data_mut(|m| m.insert_temp(id, t.clone()));
    t.id()
}
/// Room left around the app for its liquid outline.
const EDGE: f32 = 34.0;
/// Corner of the app inside that outline.
const BODY: f32 = 12.0;
fn melted(ctx: &egui::Context) -> bool { look().key == "chrome" && !ctx.input(|i| i.viewport().maximized.unwrap_or(false)) }
/// Where the app is inside its window. Only Chrome leaves some of the window empty.
pub fn frame(ctx: &egui::Context) -> Rect { if melted(ctx) { ctx.screen_rect().shrink(EDGE) } else { ctx.screen_rect() } }
/// How close to the edge of the window a drag resizes it.
pub fn grip(ctx: &egui::Context) -> f32 { if melted(ctx) { EDGE } else { 5.0 } }
/// Keeps the panels out of the outline. Call it before them.
pub fn leave_room(ctx: &egui::Context) {
    if !melted(ctx) { return; }
    let none = egui::Frame::none();
    egui::TopBottomPanel::top("rim-top").frame(none).exact_height(EDGE).show_separator_line(false).show(ctx, |_| {});
    egui::TopBottomPanel::bottom("rim-bottom").frame(none).exact_height(EDGE).show_separator_line(false).show(ctx, |_| {});
    egui::SidePanel::left("rim-left").frame(none).exact_width(EDGE).resizable(false).show_separator_line(false).show(ctx, |_| {});
    egui::SidePanel::right("rim-right").frame(none).exact_width(EDGE).resizable(false).show_separator_line(false).show(ctx, |_| {});
}
/// Seconds, standing still when transitions are off.
fn flow(ctx: &egui::Context) -> f32 { if theme::moving(ctx) { ctx.input(|i| i.time % 3600.0) as f32 } else { 0.0 } }
/// Points around a round box, clockwise, with the way out and the distance walked.
pub fn around(r: Rect, round: f32) -> Vec<(egui::Pos2, egui::Vec2, f32)> {
    use std::f32::consts::FRAC_PI_2;
    let c = r.shrink(round);
    let mut all: Vec<(egui::Pos2, egui::Vec2, f32)> = vec![];
    let mut push = |q: egui::Pos2, n: egui::Vec2| { let s = all.last().map_or(0.0, |(p, _, s)| s + p.distance(q)); all.push((q, n, s)); };
    for (side, (a, b)) in [(c.left_top(), c.right_top()), (c.right_top(), c.right_bottom()), (c.right_bottom(), c.left_bottom()), (c.left_bottom(), c.left_top())].into_iter().enumerate() {
        let turn = (side as f32 - 1.0) * FRAC_PI_2;
        let out = egui::Vec2::angled(turn);
        let steps = (a.distance(b) / 7.0).ceil().max(1.0) as u32;
        for i in 0..=steps { push(a.lerp(b, i as f32 / steps as f32) + out * round, out); }
        for i in 1..8 { let n = egui::Vec2::angled(turn + FRAC_PI_2 * i as f32 / 8.0); push(b + n * round, n); }
    }
    let first = all[0];
    let s = all[all.len() - 1].2 + all[all.len() - 1].0.distance(first.0);
    all.push((first.0, first.1, s));
    all
}
/// How far the metal reaches out at each point: slow waves, and a swell where the pointer is.
fn reach(a: f32, waves: [f32; 3], t: f32, near: f32) -> f32 {
    let wave = 0.5 * (a * waves[0] + t * 0.45).sin() + 0.3 * (a * waves[1] - t * 0.33 + 1.3).sin() + 0.2 * (a * waves[2] + t * 0.7 + 4.0).sin();
    (7.0 + 11.5 * (1.0 + wave) + 9.0 * near).min(EDGE - 1.5)
}
/// The liquid outline of the app. Call it last, so it covers the square corners of the page.
pub fn rim(ctx: &egui::Context) {
    if look().key != "chrome" { return; }
    if theme::moving(ctx) && ctx.input(|i| i.focused) { ctx.request_repaint_after(std::time::Duration::from_millis(40)); }
    if !melted(ctx) { return; }
    let (t, pointer) = (flow(ctx), ctx.pointer_hover_pos());
    let path = around(frame(ctx), BODY);
    let long = path[path.len() - 1].2;
    let page = frame(ctx);
    // whole numbers of waves, so the outline closes
    let waves = [310.0, 187.0, 104.0].map(|w: f32| (long / w).round().max(1.0));
    const RINGS: u32 = 12;
    let mut m = Mesh::default();
    for (i, (q, out, s)) in path.iter().enumerate() {
        let a = s / long * std::f32::consts::TAU;
        let near = pointer.map_or(0.0, |p| (-(p.distance(*q) / 60.0).powi(2)).exp());
        let far = reach(a, waves, t, near);
        let light = out.dot(vec2(-0.5, -0.86));
        // the colour of the page right here, so the metal grows out of it without a seam
        let down = (q.y - page.top()) / BAR;
        let base = if down < 1.0 { at(look().bar, down.max(0.0)) } else { look().bg };
        let run = (a * waves[0] * 0.5).sin() * 0.9 + (a * waves[2] - t * 0.6).sin() * 0.35;
        for ring in 0..=RINGS + 1 {
            let k = (ring as f32 / RINGS as f32).min(1.0);
            // the band is round like a tube: its slope goes from inwards to outwards
            let slope = (k - 0.5) * 2.0;
            let e = 0.5 + 0.5 * (slope * 2.3 + light * 0.8 + run).sin();
            // light around the outside, or it would vanish on a dark desktop
            let colour = theme::mix(at(ROOM, e), Color32::WHITE, k.powi(6) * 0.6);
            let rise = ((k - 0.04) / 0.6).clamp(0.0, 1.0);
            let colour = theme::mix(base, colour, rise * rise * (3.0 - 2.0 * rise));
            let feather = ring > RINGS;
            m.colored_vertex(*q + *out * (far * k - 1.0 + if feather { 1.2 } else { 0.0 }), if feather { Color32::TRANSPARENT } else { colour });
            if i > 0 && ring > 0 { let (n, w) = (i as u32 * (RINGS + 2) + ring, RINGS + 2); m.add_triangle(n - w - 1, n - w, n - 1); m.add_triangle(n - w, n - 1, n); }
        }
    }
    ctx.layer_painter(egui::LayerId::background()).add(Shape::mesh(m));
}
/// Corner of something `gap` points inside a rounder box: both arcs share one centre, so the space between them stays even.
/// When the gap is wider than the box's corner no such arc exists; the thing keeps its `own` corner, always smaller than the box's.
pub fn inside(outer: f32, gap: f32, own: f32) -> f32 {
    if outer <= 0.0 { own } else if gap < outer { outer - gap } else { own.min((outer - 1.0).max(0.0)) }
}
/// Corner Windows gives the glass window, and the space around its sidebar.
const APP: f32 = 8.0;
const SIDE_GAP: f32 = 3.0;
/// Corner of the things in the sidebar.
pub fn in_sidebar() -> f32 { if look().key == "glass" { inside(inside(APP, SIDE_GAP, 0.0), 8.0 - SIDE_GAP, look().radius) } else { look().radius } }

thread_local! { static NOW: Cell<usize> = const { Cell::new(0) }; static DENSITY: Cell<f32> = const { Cell::new(1.0) }; }
/// Physical pixels in a point. The pixel letters depend on it.
pub fn density() -> f32 { DENSITY.get() }
/// Draws something meant for a screen with this many pixels in a point.
pub fn at_density<R>(density: f32, body: impl FnOnce() -> R) -> R {
    let old = DENSITY.replace(density);
    let r = body();
    DENSITY.set(old);
    r
}
pub fn look() -> &'static Look { &LOOKS[NOW.get()] }
/// Switches theme when the setting changed, and says so. An unknown name means the first one.
pub fn choose(ctx: &egui::Context, key: &str) -> bool {
    let i = LOOKS.iter().position(|l| l.key == key).unwrap_or(0);
    let id = egui::Id::new("look");
    let density = ctx.pixels_per_point();
    if i == NOW.get() && ctx.data(|m| m.get_temp(id)) == Some(i) && (density == DENSITY.get() || !pixel::on()) { return false; }
    NOW.set(i);
    DENSITY.set(density);
    ctx.data_mut(|m| m.insert_temp(id, i));
    glass::see_through(look().key == "glass", look().key == "chrome");
    // the outline must not take room from the pages
    let extra = if look().key == "chrome" { 2.0 * EDGE } else { 0.0 };
    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(vec2(760.0 + extra, 480.0 + extra)));
    if let Some(window) = glass::window() { icon::wear(window, look()); }
    theme::apply(ctx);
    true
}
/// Colour of a finished cover where its negative is this light. `place` goes from the top left to the bottom right.
pub fn cover_colour(light: f32, place: f32) -> Color32 {
    let l = look();
    if l.key == "pixel" { return l.cover[((light * 4.0) as usize).min(3)].1; }
    if l.rainbow.is_empty() { return at(l.cover, light); }
    let hue = at(l.rainbow, place);
    if l.key == "chrome" {
        // white stays white and black stays black; the greys between them catch the colours
        let metal = at(l.cover, light);
        let grey = metal.g() as f32 / 255.0;
        return theme::mix(metal, theme::mix(Color32::BLACK, hue, (grey * 1.5).min(1.0)), (4.0 * grey * (1.0 - grey)).min(1.0) * 0.42);
    }
    if light < 0.65 { theme::mix(l.cover[0].1, hue, light / 0.65) } else { theme::mix(hue, Color32::WHITE, (light - 0.65) * 2.2) }
}
/// Walks around a list of colours and back to its start.
pub fn cycle(colours: &[Color32], k: f32) -> Color32 {
    let k = k.rem_euclid(1.0) * colours.len() as f32;
    let i = k as usize % colours.len();
    theme::mix(colours[i], colours[(i + 1) % colours.len()], k.fract())
}
pub fn window_font(names: &[&str]) -> Option<Vec<u8>> {
    let folder = PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| "C:/Windows".into())).join("Fonts");
    names.iter().find_map(|n| fs::read(folder.join(n)).ok())
}

pub fn at(stops: Stops, y: f32) -> Color32 {
    let next = stops.iter().position(|s| s.0 >= y).unwrap_or(stops.len() - 1);
    let (a, b) = (stops[next.saturating_sub(1)], stops[next]);
    if b.0 <= a.0 { b.1 } else { theme::mix(a.1, b.1, (y - a.0) / (b.0 - a.0)) }
}
/// A vertical gradient kept as a texture, so rounded shapes can wear it.
pub fn texture(ctx: &egui::Context, name: &str, stops: Stops) -> TextureHandle {
    let id = egui::Id::new(("gradient", look().key, name));
    if let Some(t) = ctx.data(|m| m.get_temp::<TextureHandle>(id)) { return t; }
    const N: usize = 64;
    let pixels = (0..N).map(|y| at(stops, y as f32 / (N - 1) as f32)).collect();
    let t = ctx.load_texture(name, egui::ColorImage { size: [1, N], pixels }, Default::default());
    ctx.data_mut(|m| m.insert_temp(id, t.clone()));
    t
}
fn worn(ctx: &egui::Context, name: &str, stops: Stops, r: Rect, round: Rounding) -> Shape {
    picture(texture(ctx, name, stops).id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), round)
}
/// An image with the corners of the theme.
pub fn picture(id: egui::TextureId, r: Rect, uv: Rect, round: Rounding) -> Shape {
    if round == Rounding::ZERO { return Shape::image(id, r, uv, Color32::WHITE); }
    let mut s = RectShape::filled(r, round, Color32::WHITE);
    (s.fill_texture_id, s.uv) = (id, uv);
    s.into()
}
pub fn shine(p: &egui::Painter, r: Rect, round: f32) {
    if !look().flat { p.add(worn(p.ctx(), "gloss", look().gloss, r, all(round))); }
}
fn fall(p: &egui::Painter, r: Rect, stops: Stops) {
    let mut m = Mesh::default();
    for (i, (y, c)) in stops.iter().enumerate() {
        for x in [r.left(), r.right()] { m.colored_vertex(pos2(x, r.top() + r.height() * y), *c); }
        let n = 2 * i as u32;
        if i > 0 { m.add_triangle(n - 2, n - 1, n); m.add_triangle(n - 1, n, n + 1); }
    }
    p.add(Shape::mesh(m));
}

/// Height of the title bar across the sidebar and the top panel.
const BAR: f32 = 56.0;
/// Behind everything. Call it before the panels.
pub fn backdrop(ctx: &egui::Context) {
    let l = look();
    if l.flat { return; }
    let (p, r) = (ctx.layer_painter(egui::LayerId::background()), frame(ctx));
    if l.key == "glass" { p.rect(r, 0.0, glass::VEIL, Stroke::NONE); 
        let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        p.rect_stroke(r.shrink(0.5), if max { 0.0 } else { inside(APP, 0.5, 0.0) }, theme::edge(l.line));
        return;
    }
    if vapor::on() { return vapor::backdrop(&p, r); }
    if kosmos::on() { return kosmos::backdrop(&p, r); }
    p.rect_filled(r, 0.0, l.bg);
}
/// Body of a cover in the library.
pub fn cover_body(p: &egui::Painter, r: Rect) {
    let l = look();
    if kosmos::on() { p.add(kosmos::panel(p.ctx(), r, all(l.tile))); return; }
    p.rect_filled(r, l.tile, l.surface);
}
/// The sidebar's own background, with its share of the title bar.
pub fn sidebar(ui: &egui::Ui) {
    let l = look();
    if l.flat { return; }
    let (p, screen) = (ui.ctx().layer_painter(egui::LayerId::background()), frame(ui.ctx()));
    let r = Rect::from_min_max(screen.min, pos2(ui.max_rect().right() + 8.0, ui.max_rect().bottom() + 2.0));
    if l.key == "glass" {
        let r = Rect::from_min_max(r.min + vec2(SIDE_GAP, SIDE_GAP), r.max - vec2(SIDE_GAP, 2.0 + SIDE_GAP));
        p.rect(r, inside(APP, SIDE_GAP, 0.0), white(10), theme::edge(white(34)));
        return;
    }
    fall(&p, Rect::from_min_max(pos2(r.left(), r.top() + BAR), r.max), l.side);
    p.vline(r.right(), (r.top() + BAR)..=r.bottom(), Stroke::new(1.0, l.line));
    if pixel::on() { p.hline(r.x_range(), r.top() + BAR, theme::edge(l.line)); return; }
    if vapor::on() { return vapor::title_bar(&p, Rect::from_min_size(r.min, vec2(r.width(), BAR)), screen); }
    if kosmos::on() { return kosmos::title_bar(&p, Rect::from_min_size(r.min, vec2(r.width(), BAR))); }
    fall(&p, Rect::from_min_size(r.min, vec2(r.width(), BAR)), l.bar);
}
/// The status bar's own strip, so the page visibly ends above it.
pub fn status_bar(ui: &egui::Ui) {
    let l = look();
    if l.flat { return; }
    let (p, screen) = (ui.ctx().layer_painter(egui::LayerId::background()), frame(ui.ctx()));
    let r = Rect::from_min_max(pos2(screen.left(), ui.max_rect().top() - 2.0), screen.max);
    if l.key == "glass" {
        let round = if ui.input(|i| i.viewport().maximized.unwrap_or(false)) { 0.0 } else { APP };
        p.rect_filled(r, Rounding { nw: 0.0, ne: 0.0, sw: round, se: round }, black(64));
    }
    if vapor::on() { return vapor::status_bar(&p, r); }
    // in silver it stops before the liquid edge
    p.hline(if silver::on() { r.shrink(14.0).x_range() } else { r.x_range() }, r.top(), theme::edge(l.line));
    if l.key == "xp" { p.hline(r.x_range(), r.top() + 1.0, theme::edge(Color32::WHITE)); }
}
/// Shadow the status bar casts on the page that scrolls under it.
pub fn page_end(ui: &egui::Ui) {
    let l = look();
    if l.flat { return; }
    let r = ui.max_rect();
    let shade = Rect::from_min_max(pos2(r.left() - 8.0, r.bottom() - 16.0), pos2(frame(ui.ctx()).right(), r.bottom()));
    if pixel::on() { return pixel::page_end(&ui.ctx().layer_painter(egui::LayerId::background()), shade); }
    let dark = if l.light { 46 } else { 120 };
    // in silver it fades out before the liquid edge
    let fade = if silver::on() { 30.0 } else { 0.0 };
    let mut m = Mesh::default();
    for (y, a) in [(0.0, 0), (0.5, dark / 4), (1.0, dark)] {
        for (x, a) in [(shade.left(), a), (shade.right() - fade, a), (shade.right(), if fade > 0.0 { 0 } else { a })] { m.colored_vertex(pos2(x, shade.top() + shade.height() * y), black(a)); }
    }
    for n in [0, 1, 3, 4] { m.add_triangle(n, n + 1, n + 3); m.add_triangle(n + 1, n + 3, n + 4); }
    ui.ctx().layer_painter(egui::LayerId::background()).add(Shape::mesh(m));
}
pub fn title_bar(ui: &egui::Ui) {
    let l = look();
    if l.flat || l.key == "glass" { return; }
    let (p, screen) = (ui.ctx().layer_painter(egui::LayerId::background()), frame(ui.ctx()));
    let r = Rect::from_min_max(pos2(ui.max_rect().left() - 8.0, screen.top()), pos2(screen.right(), screen.top() + BAR));
    if pixel::on() {
        pixel::sky(&p, r);
        p.hline(r.x_range(), r.bottom(), theme::edge(l.line));
        return;
    }
    if vapor::on() { return vapor::title_bar(&p, r, screen); }
    if kosmos::on() { return kosmos::title_bar(&p, r); }
    fall(&p, r, l.bar);
}
/// Background of the Stats banner. Its text is white in every theme. `covered`: a game's cover comes on top.
pub fn hero(p: &egui::Painter, r: Rect, covered: bool) {
    if pixel::on() { return pixel::landscape(p, r); }
    if vapor::on() { return vapor::sunset(p, r); }
    if kosmos::on() { return kosmos::hero(p, r, covered); }
    // it stops behind the bar at its bottom, whose ends are round
    if look().key == "glass" { p.rect_filled(Rect::from_min_max(r.min, r.max - vec2(0.0, 6.0)), top(look().card), look().surface); return; }
    if !look().flat { p.add(worn(p.ctx(), "hero", look().hero, Rect::from_min_max(r.min, r.max - vec2(0.0, 6.0)), top(look().card))); }
}
/// Minimise, maximise and close, on the window itself and on dialogs. `outer` and `gap` are the corner of that window and the distance to it.
pub fn caption_button(p: &egui::Painter, r: Rect, (outer, gap): (f32, f32), close: bool, hot: bool) -> Color32 {
    let l = look();
    let base = match (l.key, close) { ("xp", true) => rgb(0xD8431F), ("xp", _) => rgb(0x2F6BE4), (_, true) => rgb(0xB8365E), _ => white(34) };
    let fill = if hot { theme::mix(base, Color32::WHITE, 0.22) } else { base };
    if pixel::on() {
        let fill = if close { rgb(0xC8304A) } else { l.button };
        pixel::caption_button(p, r, if hot { theme::mix(fill, Color32::WHITE, 0.22) } else { fill });
        return Color32::WHITE;
    }
    if vapor::on() {
        let fill = if hot { if close { rgb(0xFF6FA8) } else { l.hot } } else { l.button };
        vapor::button(p, r, fill, vapor::Edge::Raised, 1.0);
        return l.ink;
    }
    if silver::on() {
        let side = r.width().min(r.height());
        let fill = if hot { if close { rgb(0xA81C38) } else { l.hot } } else { l.button };
        p.extend(silver::button(p.ctx(), Rect::from_center_size(r.center(), vec2(side, side)), side / 2.0, fill, 1.0, false));
        return if hot && close { Color32::WHITE } else { l.ink };
    }
    let round = inside(outer, gap, if l.key == "xp" { 4.0 } else { 6.0 }).min(r.height() / 2.0);
    p.rect(r, round, fill, Stroke::new(1.0, if l.key == "xp" { Color32::WHITE } else { white(80) }));
    shine(p, r.shrink(1.0), round - 1.0);
    Color32::WHITE
}

/// The corner of the app's own window, for its buttons. They sit 10 points from its edge.
pub fn app_corner() -> (f32, f32) { (match look().key { "glass" => APP, "chrome" => BODY, _ => 0.0 }, 10.0) }
/// Shadow under covers. It grows as they lift.
pub fn cover_shadow(p: &egui::Painter, r: Rect, lift: f32) {
    let l = look();
    if l.flat || pixel::on() || vapor::on() {
        if lift > 0.0 { p.rect_filled(r.translate(vec2(7.0, 7.0) * lift), 0.0, l.selected); }
        return;
    }
    // it would show through the glass
    if l.key == "glass" { return; }
    let s = Shadow { offset: vec2(0.0, 2.0 + 6.0 * lift), blur: 8.0 + 12.0 * lift, spread: 0.0, color: black((50.0 + 40.0 * lift) as u8) };
    p.add(Shape::mesh(s.tessellate(r, all(l.tile))));
}
/// Light around a finished cover, for themes with round corners.
pub fn halo(p: &egui::Painter, r: Rect, t: f32) {
    let pulse = 0.65 + 0.35 * (t * 2.2).sin();
    for i in 0..9 {
        let k = 1.0 - i as f32 / 9.0;
        p.rect_stroke(r.expand(i as f32 + 0.5), look().tile + i as f32 + 0.5, Stroke::new(1.4, cycle(look().glow, t * 0.08 - i as f32 * 0.05).gamma_multiply(k * k * pulse)));
    }
}
/// Progress bar: flat, in blocks (XP) or round (glass).
pub fn progress(p: &egui::Painter, r: Rect, part: f32, colour: Color32) {
    let l = look();
    let filled = Rect::from_min_size(r.min, vec2(r.width() * part.clamp(0.0, 1.0), r.height()));
    match l.key {
        "xp" | "vapor" => {
            if vapor::on() { p.rect(r, 0.0, l.field, Stroke::new(1.0, l.line)); } else { p.rect(r, 2.0, Color32::WHITE, Stroke::new(1.0, rgb(0x8A887C))); }
            let (room, end) = (r.shrink(2.0), filled.right().min(r.right() - 2.0));
            let mut x = room.left();
            while x < end {
                let block = Rect::from_min_max(pos2(x, room.top()), pos2((x + 7.0).min(end), room.bottom()));
                p.rect_filled(block, 0.0, colour);
                shine(p, block, 0.0);
                x += 9.0;
            }
        }
        "glass" | "chrome" => {
            let round = r.height() / 2.0;
            p.rect_filled(r, round, if l.key == "glass" { white(46) } else { rgb(0x3A3B41) });
            if part > 0.0 {
                let f = Rect::from_min_size(r.min, vec2(filled.width().max(r.height()), r.height()));
                p.rect_filled(f, round, colour);
                shine(p, f, round);
            }
        }
        "pixel" => pixel::progress(p, r, part, colour),
        "kosmos" => kosmos::progress(p, r, part, colour),
        _ => {
            p.rect_filled(r, 0.0, rgb(0x343438));
            p.rect_filled(filled, 0.0, colour);
        }
    }
}

/// Gives buttons their shine and dialogs their title bar. Call it once everything is drawn.
pub fn finish(ctx: &egui::Context) {
    let l = look();
    if l.flat { return; }
    let gloss = texture(ctx, "gloss", l.gloss).id();
    let bar = texture(ctx, "bar", l.bar).id();
    let pointer = ctx.pointer_hover_pos();
    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let mut layers = ctx.memory(|m| m.areas().visible_layer_ids());
    layers.insert(egui::LayerId::background());
    for layer in layers {
        let Some(old) = ctx.graphics_mut(|g| g.get_mut(layer).map(std::mem::take)) else { continue };
        let dialog = layer.order == egui::Order::Middle;
        // a dialog's title ends at the first line drawn across it
        let frame = dialog.then(|| old.all_entries().find_map(|c| outer(&c.shape, l.window))).flatten();
        let under = frame.and_then(|f| old.all_entries().find_map(|c| match &c.shape {
            Shape::LineSegment { points: [a, b], .. } if a.y == b.y && b.x - a.x > f.width() * 0.9 => Some(a.y), _ => None }));
        let mut new = egui::layers::PaintList::default();
        let (mut titled, mut boxed) = (false, false);
        let mut cross_ink = Color32::WHITE;
        for c in old.all_entries() {
            // the rings of a silver window reach a little outside it
            let seen = if silver::on() && layer.order != egui::Order::Background && outer(&c.shape, l.window).is_some() { c.clip_rect.expand(8.0) } else { c.clip_rect };
            match &c.shape {
                // egui's own title background, replaced below
                Shape::Rect(r) if dialog && r.fill == l.hot && r.stroke.is_empty() && frame.is_some_and(|f| r.rect.width() > f.width() * 0.9) => continue,
                Shape::LineSegment { points: [a, b], .. } if dialog && a.x != b.x && a.y != b.y => {
                    let cross = Rect::from_two_pos(*a, *b);
                    if !boxed {
                        let p = egui::Painter::new(ctx.clone(), layer, c.clip_rect);
                        boxed = true;
                        ctx.graphics_mut(|g| *g.entry(layer) = std::mem::take(&mut new));
                        let b = cross.expand(2.0);
                        let place = frame.map_or((0.0, 0.0), |f| (l.frame.ne, (f.right() - b.right()).max(b.top() - f.top())));
                        cross_ink = caption_button(&p, b, place, true, pointer.is_some_and(|p| cross.expand(2.0).contains(p)));
                        new = ctx.graphics_mut(|g| std::mem::take(g.entry(layer)));
                    }
                    let inset = |q: &egui::Pos2| cross.center() + (*q - cross.center()) * 0.55;
                    let stroke = Shape::line_segment([inset(a), inset(b)], Stroke::new(2.0, cross_ink));
                    new.add(c.clip_rect, if pixel::on() { pixel::pixelled(&stroke).unwrap_or(stroke) } else { stroke });
                    continue;
                }
                s => glossy(s, &|r| glazed(ctx, r, layer.order != egui::Order::Background), &|r| new_gloss(r, l, gloss, whole)).into_iter().for_each(|s| { new.add(seen, s); }),
            }
            if let (false, Some(f), Some(y)) = (titled, frame, under) {
                if outer(&c.shape, l.window).is_some() {
                    let edge = if pixel::on() || vapor::on() { 3.0 } else { 0.5 }; // inside its double frame
                    let place = Rect::from_min_max(f.min + vec2(edge, edge), pos2(f.right() - edge, y));
                    new.add(c.clip_rect, if vapor::on() { vapor::caption(place) } else { picture(bar, place, whole, top((l.frame.nw - edge).max(0.0))) });
                    titled = true;
                }
            }
        }
        ctx.graphics_mut(|g| *g.entry(layer) = new);
    }
}
fn outer(s: &Shape, fill: Color32) -> Option<Rect> {
    match s {
        Shape::Rect(r) if like(r.fill, fill).is_some() && r.rect.width() > 150.0 => Some(r.rect),
        Shape::Vec(v) => v.iter().find_map(|s| outer(s, fill)),
        _ => None,
    }
}
/// How visible `c` is if it is a faded `want`. Pages and windows fade in.
pub fn like(c: Color32, want: Color32) -> Option<f32> {
    if c == want { return Some(1.0); }
    let k = c.a() as f32 / want.a().max(1) as f32;
    let near = c.to_array().iter().zip(want.to_array()).all(|(a, b)| (*a as f32 - b as f32 * k).abs() <= 1.5);
    (c.a() > 0 && k < 1.0 && near).then_some(k)
}
/// Turns the flat shapes of egui into glass.
fn glazed(ctx: &egui::Context, r: &RectShape, front: bool) -> Option<Vec<Shape>> {
    let l = look();
    if silver::on() { return silver::dressed(ctx, r, front); }
    if vapor::on() { return vapor::dressed(r); }
    if kosmos::on() { return kosmos::dressed(ctx, r, front); }
    if l.key != "glass" || r.uv != Rect::ZERO { return None; }
    let rim = Shape::Rect(RectShape::stroke(r.rect, r.rounding, r.stroke));
    if let (true, Some(k)) = (front && r.rounding.nw >= l.radius, like(r.fill, l.window)) { return Some(vec![glass::pane(r.rect, r.rounding.nw, k), rim]); }
    // chosen tabs are white; selected text keeps its own colour, or it would vanish
    if let (true, Some(k)) = (r.rounding != Rounding::ZERO, like(r.fill, theme::MARKED)) { return Some(vec![RectShape { fill: l.selected.gamma_multiply(k), ..*r }.into()]); }
    if r.fill == l.field && r.stroke.color == l.on_selected { return Some(vec![RectShape { stroke: Stroke::new(1.5, Color32::WHITE), ..*r }.into()]); }
    None
}/// Only things shaped like a button shine; text fields and cards stay matt.
fn new_gloss(r: &RectShape, l: &Look, gloss: egui::TextureId, uv: Rect) -> Option<Shape> {
    if silver::on() || vapor::on() || kosmos::on() { return None; }
    let button = r.rounding == all(l.radius) && r.uv == Rect::ZERO && r.fill.a() > 60 && r.fill != l.field && (10.0..64.0).contains(&r.rect.height()) && r.rect.width() > 10.0;
    button.then(|| picture(gloss, r.rect.shrink(l.line_width / 2.0), uv, r.rounding))
}
fn glossy(s: &Shape, glaze: &dyn Fn(&RectShape) -> Option<Vec<Shape>>, shine: &dyn Fn(&RectShape) -> Option<Shape>) -> Vec<Shape> {
    if let Shape::Rect(r) = s { if let Some(new) = glaze(r) { return new; } }
    if pixel::on() && !matches!(s, Shape::Vec(_)) { return vec![pixel::pixelled(s).unwrap_or_else(|| s.clone())]; }
    match s {
        // round boxes would look like radio buttons
        Shape::Rect(r) if r.rect.width() == r.rect.height() && r.rect.width() < 30.0 && r.rounding.nw > 6.0 && !r.stroke.is_empty() => {
            let b = RectShape { rounding: all(5.0), ..*r };
            let mut both = vec![Shape::Rect(b)];
            both.extend(shine(r).map(|g| match g { Shape::Rect(g) => Shape::Rect(RectShape { rounding: all(5.0), ..g }), g => g }));
            both
        }
        Shape::Rect(r) => match shine(r) { Some(g) => vec![s.clone(), g], None => vec![s.clone()] },
        Shape::Vec(v) => vec![Shape::Vec(v.iter().flat_map(|s| glossy(s, glaze, shine)).collect())],
        _ => vec![s.clone()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn light(c: Color32) -> f32 {
        let f = |v: u8| { let v = v as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    }
    fn contrast(a: Color32, b: Color32) -> f32 {
        let (a, b) = (light(a), light(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    /// 4.5 is the usual minimum for small text. The original theme has one pair below it: a finished game that is open in the sidebar.
    #[test]
    fn text_is_readable_in_every_theme() {
        for l in &LOOKS {
            // glass is judged on what shows through it
            let solid = |c: Color32, under: Color32| { let k = 1.0 - c.a() as f32 / 255.0; Color32::from_rgb((c.r() as f32 + under.r() as f32 * k) as u8, (c.g() as f32 + under.g() as f32 * k) as u8, (c.b() as f32 + under.b() as f32 * k) as u8) };
            // glass is judged over a black, a mid-grey and a white desktop
            let backs: Vec<Color32> = if l.key == "glass" { [0, 128, 255].map(|v| solid(glass::VEIL, Color32::from_gray(v))).to_vec() }
                else if l.key == "vapor" { vapor::PAGE.iter().chain(l.side).map(|s| s.1).chain(vapor::TILES).collect() } else { vec![l.bg] };
            for bg in backs {
            let check = |what: &str, text: Color32, back: Color32| { let k = contrast(text, back); let least = if l.flat { 3.7 } else if l.key == "glass" && bg.r() > 90 { 3.0 } else { 4.5 }; assert!(k >= least, "{}: {what} is only {k:.2}", l.key); };
            let card = solid(l.surface, bg);
            let window = l.window;
            for (name, back) in [("background", bg), ("card", card), ("window", window)] {
                for (what, c) in [("text", l.ink), ("muted text", l.muted), ("error", l.red), ("under way", l.tones[0]), ("finished", l.tones[1])] { check(&format!("{what} on {name}"), c, back); }
                for n in 0..6 { check(&format!("{} on {name}", rarity::name(n)), rarity::pick(n, l), back); }
            }
            for (i, row) in l.row.iter().enumerate() {
                let back = solid(*row, bg);
                check(&format!("name in sidebar {i}"), l.ink, back);
                for c in l.tones { check(&format!("percentage in sidebar {i}"), c, back); }
                for (n, c) in l.hues.iter().enumerate() { check(&format!("franchise {n} in sidebar {i}"), *c, back); }
            }
            for (what, text, back) in [("button", l.ink, solid(l.button, card)), ("hovered button", l.ink, solid(l.hot, card)), ("text field", l.ink, solid(l.field, card)), ("main button", l.on_primary, l.primary), ("selected", l.on_selected, l.selected)] { check(what, text, back); }
            for c in l.fills { check("tag", Color32::BLACK, c); }
            for (_, c) in l.bar.iter().filter(|s| (0.2..0.8).contains(&s.0)) { check("title", l.bar_ink, solid(*c, bg)); check("name in title", l.bar_accent, solid(*c, bg)); }
            for (_, c) in l.hero { check("banner", Color32::WHITE, solid(*c, bg)); }
            }
        }
    }
    #[test]
    fn nested_corners_share_a_centre() {
        assert_eq!((inside(20.0, 8.0, 5.0), inside(5.0, 14.0, 3.0), inside(5.0, 5.0, 12.0), inside(0.0, 8.0, 3.0)), (12.0, 3.0, 4.0, 3.0));
        for l in &LOOKS {
            // buttons keep one corner everywhere, so windows are drawn around it
            assert_eq!(inside(l.frame.nw, theme::WINDOW_GAP, l.radius), l.radius, "{} window", l.key);
            assert_eq!(inside(theme::menu_corner(l), theme::MENU_GAP, l.radius), l.radius, "{} menu", l.key);
            for gap in [theme::CARD_GAP, theme::ROW_GAP] { assert!(l.card == 0.0 || inside(l.card, gap, l.radius) < l.card, "{} card", l.key); }
        }
    }
    #[test]
    fn themes_switch_and_unknown_ones_fall_back() {
        let ctx = egui::Context::default();
        for (key, want) in [("xp", "xp"), ("glass", "glass"), ("nope", "brutalist"), ("", "brutalist")] {
            choose(&ctx, key);
            assert_eq!(look().key, want);
            assert_eq!(ctx.style().visuals.widgets.inactive.rounding, all(look().radius));
        }
    }
}
