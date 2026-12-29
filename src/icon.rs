//! The app's icon: the ticked "o" of its typeface, in the colours of the theme.
use super::*;
use look::Look;
use std::ffi::c_void;

/// The box and its tick on a square of 560, y going down. The same shapes as U+2611 in assets/make-font.ps1.
pub const TILE: [(f32, f32); 8] = [(90.0, 0.0), (470.0, 0.0), (560.0, 90.0), (560.0, 470.0), (470.0, 560.0), (90.0, 560.0), (0.0, 470.0), (0.0, 90.0)];
pub const TICK: [(f32, f32); 6] = [(230.0, 435.0), (470.0, 195.0), (400.0, 125.0), (230.0, 295.0), (160.0, 225.0), (90.0, 295.0)];

fn inside(shape: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut odd = false;
    let mut b = shape[shape.len() - 1];
    for &a in shape {
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 { odd = !odd; }
        b = a;
    }
    odd
}
/// The box has the colour of "Done" in the title, the tick the colour behind it.
pub fn colours(l: &Look) -> [Color32; 2] {
    [l.bar_accent, match l.key { "xp" => Color32::from_rgb(3, 83, 219), "glass" => Color32::from_rgb(38, 38, 46), "vapor" => Color32::from_rgb(74, 22, 120), _ => l.bg }]
}
/// Drawn at the exact size wanted, so it stays sharp on the taskbar.
fn png(l: &Look, size: u32) -> Option<Vec<u8>> {
    const FINE: u32 = 6;
    let [tile, tick] = colours(l);
    let scale = 560.0 / (size * FINE) as f32;
    let img = image::RgbaImage::from_fn(size, size, |x, y| {
        let (mut sum, mut hits) = ([0u32; 3], 0);
        for n in 0..FINE * FINE {
            let at = |v: u32, k: u32| ((v * FINE + k) as f32 + 0.5) * scale;
            let (mut u, mut v) = (at(x, n % FINE), at(y, n / FINE));
            // 14 squares across
            if l.key == "pixel" { (u, v) = ((u / 40.0).floor() * 40.0 + 20.0, (v / 40.0).floor() * 40.0 + 20.0); }
            if !inside(&TILE, u, v) { continue; }
            let c = if inside(&TICK, u, v) { tick } else if l.key == "chrome" { look::chrome(u / 560.0, v / 560.0) } else { tile };
            for (s, c) in sum.iter_mut().zip([c.r(), c.g(), c.b()]) { *s += c as u32; }
            hits += 1;
        }
        let part = |s: u32| (s / hits.max(1)) as u8;
        image::Rgba([part(sum[0]), part(sum[1]), part(sum[2]), (hits * 255 / (FINE * FINE)) as u8])
    });
    let mut out = std::io::Cursor::new(vec![]);
    img.write_to(&mut out, image::ImageOutputFormat::Png).ok()?;
    Some(out.into_inner())
}

#[link(name = "user32")]
extern "system" {
    fn GetSystemMetrics(what: i32) -> i32;
    fn CreateIconFromResourceEx(bits: *const u8, size: u32, icon: i32, version: u32, w: i32, h: i32, flags: u32) -> *mut c_void;
    fn SendMessageW(window: isize, message: u32, what: usize, value: isize) -> isize;
    fn DestroyIcon(icon: *mut c_void) -> i32;
}
/// Gives the window and its taskbar button the icon of a theme.
pub fn wear(window: isize, l: &Look) {
    const SET_ICON: u32 = 0x80;
    // small is used in window lists, large on the taskbar: (which one, how Windows names its size)
    for (which, metric) in [(1, 11), (0, 49)] {
        let size = unsafe { GetSystemMetrics(metric) }.clamp(16, 256);
        let Some(bytes) = png(l, size as u32) else { return };
        unsafe {
            let icon = CreateIconFromResourceEx(bytes.as_ptr(), bytes.len() as u32, 1, 0x0003_0000, size, size, 0);
            if icon.is_null() { return; }
            // Windows hands back the icon it replaces, which this app made too
            let old = SendMessageW(window, SET_ICON, which, icon as isize);
            if old != 0 { DestroyIcon(old as *mut c_void); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The icon of the .exe is a file. Set ALLDONE_ICON to write it again after changing the shapes or colours above.
    #[test]
    fn exe_icon_is_the_same_drawing() {
        let l = &look::LOOKS[0];
        let sizes = [16u32, 20, 24, 32, 40, 48, 64, 128, 256];
        let images: Vec<Vec<u8>> = sizes.iter().map(|s| png(l, *s).unwrap()).collect();
        let mut ico = vec![0, 0, 1, 0, sizes.len() as u8, 0];
        let mut at = 6 + 16 * sizes.len() as u32;
        for (s, i) in sizes.iter().zip(&images) {
            ico.extend([*s as u8, *s as u8, 0, 0, 1, 0, 32, 0]);
            ico.extend((i.len() as u32).to_le_bytes());
            ico.extend(at.to_le_bytes());
            at += i.len() as u32;
        }
        for i in &images { ico.extend(i); }
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        if std::env::var_os("ALLDONE_ICON").is_some() {
            fs::write(folder.join("icon.ico"), &ico).unwrap();
            fs::write(folder.join("icon.png"), &images[8]).unwrap();
        }
        assert!(fs::read(folder.join("icon.ico")).unwrap() == ico, "assets/icon.ico is out of date");
    }
    #[test]
    fn every_theme_has_its_own_icon() {
        let all: Vec<_> = look::LOOKS.iter().map(|l| png(l, 32).unwrap()).collect();
        for (i, a) in all.iter().enumerate() { assert!(!all[..i].contains(a)); }
    }
}
