//! The phone's own picture, as the stock's About page shows it: the one the
//! package carries for the model the recovery was built for.

use crate::canvas::Canvas;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Where the package puts it.
pub const FILE: &str = "/gorp/device.png";

static PICTURE: OnceLock<Option<Canvas>> = OnceLock::new();
static WHERE: OnceLock<PathBuf> = OnceLock::new();

/// Where the picture is read from: the package's, or, for the previews drawn
/// on a computer, a file of the repository's.
pub fn open(path: impl Into<PathBuf>) {
    let _ = WHERE.set(path.into());
}

/// The phone's picture, read once, when there is one.
pub fn picture() -> Option<&'static Canvas> {
    PICTURE
        .get_or_init(|| {
            let path = WHERE.get().cloned().unwrap_or_else(|| PathBuf::from(FILE));
            read(&path).unwrap_or(None)
        })
        .as_ref()
}

fn read(path: &Path) -> anyhow::Result<Option<Canvas>> {
    let Ok(data) = std::fs::read(path) else { return Ok(None) };
    let decoder = png::Decoder::new(data.as_slice());
    let mut reader = decoder.read_info()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf)?;
    let (w, h) = (info.width, info.height);
    let samples = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Grayscale => 1,
        png::ColorType::Indexed => anyhow::bail!("an indexed picture"),
    };
    let mut canvas = Canvas::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) as usize) * samples;
            let px = match samples {
                4 => [buf[i], buf[i + 1], buf[i + 2], buf[i + 3]],
                3 => [buf[i], buf[i + 1], buf[i + 2], 255],
                2 => [buf[i], buf[i], buf[i], buf[i + 1]],
                _ => [buf[i], buf[i], buf[i], 255],
            };
            canvas.blend(x as i32, y as i32, crate::color::Rgba { r: px[0], g: px[1], b: px[2], a: px[3] }, 1.0);
        }
    }
    Ok(Some(canvas))
}

/// Draw `picture` into the box at (`x`, `y`) `w` by `h` across, each pixel
/// the average of the ones it covers and laid with its own see-through, so
/// what the picture leaves clear shows the card beneath it.
pub fn draw(c: &mut Canvas, picture: &Canvas, x: f32, y: f32, w: f32, h: f32) {
    let (tw, th) = (w.round().max(1.0) as u32, h.round().max(1.0) as u32);
    let (pw, ph) = (picture.w.max(1), picture.h.max(1));
    for ty in 0..th {
        let (sy0, sy1) = (ty * ph / th, ((ty + 1) * ph / th).max(ty * ph / th + 1).min(ph));
        for tx in 0..tw {
            let (sx0, sx1) = (tx * pw / tw, ((tx + 1) * pw / tw).max(tx * pw / tw + 1).min(pw));
            let (mut acc, mut n) = ([0u32; 4], 0u32);
            for sy in sy0..sy1 {
                for sx in sx0..sx1 {
                    let at = ((sy * pw + sx) * 4) as usize;
                    for k in 0..4 {
                        acc[k] += picture.data[at + k] as u32;
                    }
                    n += 1;
                }
            }
            if n == 0 {
                continue;
            }
            let a = |k: usize| (acc[k] / n) as u8;
            c.blend(x as i32 + tx as i32, y as i32 + ty as i32, crate::color::Rgba { r: a(0), g: a(1), b: a(2), a: a(3) }, 1.0);
        }
    }
}
