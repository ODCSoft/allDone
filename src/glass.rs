//! The glass theme: Windows blurs the desktop behind the app, and this blurs the app behind its own windows.
use super::*;
use eframe::{egui_glow, glow::{self, HasContext}};
use egui::{epaint::RectShape, Rect, Shape};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{ffi::c_void, sync::{atomic::{AtomicBool, AtomicIsize, Ordering}, Arc, OnceLock}};

/// Smoked glass over the desktop, so white text stays readable over a bright one.
pub const VEIL: Color32 = Color32::from_rgba_premultiplied(13, 13, 17, 150);
/// Blur, in points.
const BLUR: f32 = 24.0;

#[link(name = "dwmapi")]
extern "system" { fn DwmSetWindowAttribute(window: isize, what: u32, value: *const c_void, size: u32) -> i32; }
#[link(name = "kernel32")]
extern "system" { fn GetModuleHandleA(name: *const u8) -> isize; fn GetProcAddress(module: isize, name: *const u8) -> *const c_void; }
#[repr(C)]
struct Accent { state: u32, flags: u32, tint: u32, animation: u32 }
#[repr(C)]
struct Composition { what: u32, data: *mut Accent, size: usize }

static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// The app's window, once it exists.
pub fn window() -> Option<isize> { Some(WINDOW.load(Ordering::Relaxed)).filter(|w| *w != 0) }
/// Turns the blurred desktop and the round window corners on or off. A `bare` window has no corners or border from Windows at all.
pub fn see_through(on: bool, bare: bool) {
    let Some(window) = window() else { return };
    unsafe {
        // not in the official headers, so it is looked up and may be missing
        let set = GetProcAddress(GetModuleHandleA(c"user32.dll".as_ptr().cast()), c"SetWindowCompositionAttribute".as_ptr().cast());
        if !set.is_null() {
            let set: extern "system" fn(isize, *mut Composition) -> i32 = std::mem::transmute(set);
            const ACRYLIC: u32 = 4;
            let mut accent = Accent { state: if on { ACRYLIC } else { 0 }, flags: 0, tint: 0x0100_0000, animation: 0 };
            set(window, &mut Composition { what: 19, data: &mut accent, size: std::mem::size_of::<Accent>() });
        }
        let corners: u32 = if on { 2 } else if bare { 1 } else { 0 };
        DwmSetWindowAttribute(window, 33, (&corners as *const u32).cast(), 4);
        let border: u32 = if bare { 0xFFFF_FFFE } else { 0xFFFF_FFFF };
        DwmSetWindowAttribute(window, 34, (&border as *const u32).cast(), 4);
    }
}
/// Whether windows can blur what is behind them. Without it they are plain dark panes.
pub static LIVE: AtomicBool = AtomicBool::new(false);
struct Lens { program: glow::Program, corners: glow::VertexArray, copy: glow::Texture }
static LENS: OnceLock<Lens> = OnceLock::new();

const POINTS: &str = "void main() { vec2 p = vec2(float(gl_VertexID & 1), float(gl_VertexID >> 1)); gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0); }";
const PIXELS: &str = "
uniform sampler2D behind;
uniform vec4 pane;   // left, bottom, width, height, in pixels
uniform vec4 copied; // the same for the copy of the screen
uniform float blur;
uniform float corner;
uniform float opacity;
out vec4 colour;
void main() {
    vec2 at = gl_FragCoord.xy;
    vec2 q = abs(at - pane.xy - pane.zw * 0.5) - pane.zw * 0.5 + corner;
    float inside = clamp(0.5 - (length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - corner), 0.0, 1.0);
    vec4 sum = vec4(0.0);
    float total = 0.0;
    float pace = blur * 0.5;
    for (int y = -5; y <= 5; y++) for (int x = -5; x <= 5; x++) {
        vec2 d = vec2(float(x), float(y));
        float weight = exp(-dot(d, d) * 0.125);
        vec2 uv = clamp((at + d * pace - copied.xy) / copied.zw, 0.0, 1.0);
        sum += textureLod(behind, uv, log2(max(pace, 1.0))) * weight;
        total += weight;
    }
    vec4 c = sum / total;
    c = c * 0.62 + vec4(0.085, 0.085, 0.105, 1.0) * 0.38; // smoke
    c = c * 0.93 + 0.07;                                 // milk
    float light = dot(pow(c.rgb, vec3(2.2)), vec3(0.2126, 0.7152, 0.0722));
    if (light > 0.12) c.rgb *= pow(0.12 / light, 1.0 / 2.2);
    // the desktop stays visible through it, but not the sharp page
    colour = mix(textureLod(behind, (at - copied.xy) / copied.zw, 0.0), c, inside * opacity);
}";
/// Prepares the blur. When the graphics card refuses, the theme works without it.
pub fn prepare(cc: &eframe::CreationContext) {
    if let Ok(RawWindowHandle::Win32(w)) = cc.window_handle().map(|h| h.as_raw()) { WINDOW.store(w.hwnd.get(), Ordering::Relaxed); }
    let Some(gl) = &cc.gl else { return };
    let version = egui_glow::ShaderVersion::get(gl);
    if !version.is_new_shader_interface() { return; }
    unsafe {
        let Ok(program) = gl.create_program() else { return };
        for (kind, code) in [(glow::VERTEX_SHADER, POINTS), (glow::FRAGMENT_SHADER, PIXELS)] {
            let Ok(shader) = gl.create_shader(kind) else { return };
            let precision = if version.is_embedded() { "precision highp float;" } else { "" };
            gl.shader_source(shader, &format!("{}\n{precision}\n{code}", version.version_declaration()));
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) { return; }
            gl.attach_shader(program, shader);
            gl.delete_shader(shader);
        }
        gl.link_program(program);
        if !gl.get_program_link_status(program) { return; }
        let (Ok(corners), Ok(copy)) = (gl.create_vertex_array(), gl.create_texture()) else { return };
        LIVE.store(LENS.set(Lens { program, corners, copy }).is_ok(), Ordering::Relaxed);
    }
}
fn look_through(info: egui::PaintCallbackInfo, gl: &glow::Context, corner: f32, opacity: f32) {
    let Some(lens) = LENS.get() else { return };
    let (v, scale) = (info.viewport_in_pixels(), info.pixels_per_point);
    if v.width_px <= 0 || v.height_px <= 0 { return; }
    let blur = BLUR * scale;
    // copy the pane and what the blur can reach around it, inside the window
    let reach = (blur * 2.5) as i32;
    let [sw, sh] = info.screen_size_px.map(|n| n as i32);
    let (x0, y0) = ((v.left_px - reach).max(0), (v.from_bottom_px - reach).max(0));
    let (x1, y1) = ((v.left_px + v.width_px + reach).min(sw), (v.from_bottom_px + v.height_px + reach).min(sh));
    if x1 <= x0 || y1 <= y0 { return; }
    unsafe {
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(lens.copy));
        gl.copy_tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA, x0, y0, x1 - x0, y1 - y0, 0);
        gl.generate_mipmap(glow::TEXTURE_2D);
        for (what, how) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, what, how as i32);
        }
        gl.use_program(Some(lens.program));
        let place = |name: &str| gl.get_uniform_location(lens.program, name);
        gl.uniform_1_i32(place("behind").as_ref(), 0);
        gl.uniform_4_f32(place("pane").as_ref(), v.left_px as f32, v.from_bottom_px as f32, v.width_px as f32, v.height_px as f32);
        gl.uniform_4_f32(place("copied").as_ref(), x0 as f32, y0 as f32, (x1 - x0) as f32, (y1 - y0) as f32);
        for (name, value) in [("blur", blur), ("corner", corner * scale), ("opacity", opacity)] { gl.uniform_1_f32(place(name).as_ref(), value); }
        gl.disable(glow::BLEND); // egui turns it back on
        gl.bind_vertex_array(Some(lens.corners));
        gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
    }
}
/// A pane in front of the page: windows, menus and hints.
pub fn pane(r: Rect, corner: f32, opacity: f32) -> Shape {
    if !LIVE.load(Ordering::Relaxed) { return RectShape::filled(r, corner, Color32::from_rgb(38, 38, 46).gamma_multiply(opacity)).into(); }
    let draw = egui_glow::CallbackFn::new(move |info, painter| look_through(info, painter.gl(), corner, opacity));
    Shape::Callback(egui::PaintCallback { rect: r, callback: Arc::new(draw) })
}
