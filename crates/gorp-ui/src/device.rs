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
    let mut decoder = png::Decoder::new(data.as_slice());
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
