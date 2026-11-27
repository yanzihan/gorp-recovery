//! The pictures the lock screen wears: the five the package carries, read
//! from the JPEGs they travel as, and the one the settings chose.

use crate::canvas::Canvas;
use crate::geom::Rect;
use anyhow::{anyhow, ensure, Context, Result};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// How many pictures the package carries.
pub const COUNT: usize = 5;
/// Where in the ramdisk they lie, and how each is named.
pub const FOLDER: &str = "/gorp/wallpapers";

/// The name the picture at `index` travels under, counting from nothing.
pub fn name(index: usize) -> String {
    format!("GORP_IMG_{:02}.JPG", index + 1)
}

/// One picture, its pixels three to a pixel, red first.
struct Picture {
    w: u32,
    h: u32,
    rgb: Vec<u8>,
}

impl Picture {
    fn read(path: &Path) -> Result<Picture> {
        let data = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
        let mut jpeg = zune_jpeg::JpegDecoder::new(std::io::Cursor::new(&data));
        let rgb = jpeg.decode().map_err(|e| anyhow!("decode {}: {e}", path.display()))?;
        let (w, h) = jpeg.dimensions().ok_or_else(|| anyhow!("{} says no size", path.display()))?;
        let (w, h) = (w as u32, h as u32);
        ensure!(rgb.len() == (w as usize * h as usize * 3), "{} is not three bytes a pixel", path.display());
        Ok(Picture { w, h, rgb })
    }

    /// The picture cut to fill `w` by `h` pixels, its middle kept, eased
    /// into the corners of `radius`: a layer to lay over a page.
    fn layer(&self, w: u32, h: u32, radius: f32) -> Canvas {
        let mut layer = Canvas::new(w, h);
        let scale = (w as f32 / self.w as f32).max(h as f32 / self.h as f32);
        let (left, top) = ((self.w as f32 - w as f32 / scale) / 2.0, (self.h as f32 - h as f32 / scale) / 2.0);
        let sample = |x: u32, y: u32| {
            let (fx, fy) = (left + (x as f32 + 0.5) / scale - 0.5, top + (y as f32 + 0.5) / scale - 0.5);
            let (x0, y0) = (fx.floor(), fy.floor());
            let (tx, ty) = (fx - x0, fy - y0);
            let at = |x: i32, y: i32| {
                let (x, y) = (x.clamp(0, self.w as i32 - 1) as u32, y.clamp(0, self.h as i32 - 1) as u32);
                let i = (y as usize * self.w as usize + x as usize) * 3;
                [self.rgb[i] as f32, self.rgb[i + 1] as f32, self.rgb[i + 2] as f32]
            };
            let (x0, y0) = (x0 as i32, y0 as i32);
            let (a, b, c, d) = (at(x0, y0), at(x0 + 1, y0), at(x0, y0 + 1), at(x0 + 1, y0 + 1));
            let mut rgb = [0u8; 4];
            for k in 0..3 {
                let top = a[k] + (b[k] - a[k]) * tx;
                let bottom = c[k] + (d[k] - c[k]) * tx;
                rgb[k] = (top + (bottom - top) * ty).round().clamp(0.0, 255.0) as u8;
            }
            rgb
        };
        // The corners are eased off, as a card's are, so the picture sits in
        // the page as the page's own cards do.
        let (x0, y0, x1, y1) = (0.0, 0.0, w as f32, h as f32);
        for y in 0..h {
            for x in 0..w {
                let rgb = sample(x, y);
                let (fx, fy) = ((x as f32 + 0.5).min(w as f32 - 0.5), (y as f32 + 0.5).min(h as f32 - 0.5));
                let corner = |v: f32, lo: f32, hi: f32| (lo + radius - v).max(v - (hi - radius)).max(0.0);
                let (dx, dy) = (corner(fx, x0, x1), corner(fy, y0, y1));
                // Wholly there inside, and eased off across the corners; a
                // picture asked for square is wholly there everywhere.
                let out = match radius > 0.0 {
                    true => (0.5 + radius - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0),
                    false => 1.0,
                };
                layer.blend(x as i32, y as i32, crate::color::Rgba::rgb(rgb[0], rgb[1], rgb[2]), out);
            }
        }
        layer
    }
}

/// The pictures read so far, and the layers made of them at the size the
/// pages asked for.
struct Store {
    folder: PathBuf,
    layers: Vec<Option<(u32, u32, u32, Canvas)>>,
    /// How light each picture is, from 0 for black to 1 for white.
    light: Vec<Option<f32>>,
}

impl Picture {
    /// How light the picture is, from 0 for black to 1 for white, its
    /// pixels read every twelfth of each way.
    fn lightness(&self) -> f32 {
        let (mut sum, mut count) = (0.0f64, 0u32);
        let mut y = 0;
        while y < self.h {
            let mut x = 0;
            while x < self.w {
                let i = ((y as usize * self.w as usize) + x as usize) * 3;
                let (r, g, b) = (self.rgb[i] as f64, self.rgb[i + 1] as f64, self.rgb[i + 2] as f64);
                sum += (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;
                count += 1;
                x += 12;
            }
            y += 12;
        }
        (sum / count.max(1) as f64) as f32
    }
}

static STORE: OnceLock<Mutex<Store>> = OnceLock::new();

/// Where the pictures are kept: the package's own folder, or, for the
/// previews drawn on a computer, the folder they are built into.
pub fn open(folder: impl Into<PathBuf>) {
    let folder = folder.into();
    let mut store = STORE.get_or_init(|| Mutex::new(Store { folder: folder.clone(), layers: Vec::new(), light: Vec::new() })).lock().expect("no thread panics while it holds the pictures");
    if store.folder != folder {
        store.folder = folder;
        store.layers.clear();
        store.light.clear();
    }
}

/// How light the picture at `index` is, from 0 for black to 1 for white:
/// the ink over it is chosen by it.
pub fn lightness(index: usize) -> f32 {
    let mut store = STORE.get_or_init(|| Mutex::new(Store { folder: PathBuf::from(FOLDER), layers: Vec::new(), light: Vec::new() })).lock().expect("no thread panics while it holds the pictures");
    if store.light.len() < COUNT {
        store.light.resize_with(COUNT, || None);
    }
    let slot = index.min(COUNT - 1);
    if let Some(light) = store.light[slot] {
        return light;
    }
    let path = store.folder.join(name(slot));
    match Picture::read(&path) {
        Ok(picture) => {
            let light = picture.lightness();
            store.light[slot] = Some(light);
            light
        }
        // A picture that cannot be read is taken as a dark one, which the
        // light ink reads over.
        Err(_) => 0.0,
    }
}

/// Draw picture `index` over `rect`, cut to fill it, its corners as round
/// as `radius`. Where the picture cannot be read, nothing is drawn.
pub fn draw(index: usize, c: &mut Canvas, rect: Rect, radius: f32) {
    let (w, h) = (rect.w.round().max(1.0) as u32, rect.h.round().max(1.0) as u32);
    let mut store = STORE.get_or_init(|| Mutex::new(Store { folder: PathBuf::from(FOLDER), layers: Vec::new(), light: Vec::new() })).lock().expect("no thread panics while it holds the pictures");
    if store.layers.len() < COUNT {
        store.layers.resize_with(COUNT, || None);
        store.light.resize_with(COUNT, || None);
    }
    let slot = index.min(COUNT - 1);
    let radius_bits = radius.to_bits();
    let made = match &store.layers[slot] {
        Some((lw, lh, lr, _)) => (*lw, *lh, *lr) == (w, h, radius_bits),
        None => false,
    };
    if !made {
        let path = store.folder.join(name(slot));
        match Picture::read(&path) {
            Ok(picture) => {
                store.light[slot] = Some(picture.lightness());
                store.layers[slot] = Some((w, h, radius_bits, picture.layer(w, h, radius)));
            }
            Err(e) => {
                eprintln!("wallpaper {} not drawn: {e:#}", path.display());
                return;
            }
        }
    }
    if let Some((_, _, _, layer)) = &store.layers[slot] {
        c.lay(layer, rect.x.round() as i32, rect.y.round() as i32, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture laid over a page leaves none of the page showing: its own
    /// colours stand whole, and every pixel is still opaque.
    #[test]
    fn a_picture_asked_for_square_covers_the_page_beneath_it() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/wallpapers");
        open(folder);
        let paper = crate::color::Rgba::rgb(1, 2, 3);
        let mut c = Canvas::filled(8, 8, paper);
        draw(0, &mut c, Rect::new(0.0, 0.0, 8.0, 8.0), 0.0);
        for y in 0..8 {
            for x in 0..8 {
                let p = c.pixel(x, y);
                assert_eq!(p.a, 255, "the picture is opaque at {x},{y}");
                assert_ne!((p.r, p.g, p.b), (paper.r, paper.g, paper.b), "and none of the page shows through at {x},{y}");
            }
        }
    }
}
