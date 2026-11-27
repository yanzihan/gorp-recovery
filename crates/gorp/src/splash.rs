//! The picture the panel shows while the recovery gets ready, set as the
//! phone's own boot screen sets its name: black, the name above, and the
//! line under it saying what the phone is doing. It runs on a thread of its
//! own while the partitions are mounted and the phone's programs started,
//! and gives the panel back before the pages are opened.

use anyhow::{Context, Result};
use gorp_config::DeviceConfig;
use gorp_ui::font::Fonts;
use gorp_ui::surface::kms::KmsSurface;
use gorp_ui::theme::Theme;
use gorp_ui::{widgets, Canvas, Lang, Rgba, Surface};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How long the wordmark takes to come out of the field.
const WORD_MARK: f32 = 900.0;

/// The wordmark's size, as the About page draws it, and where its capitals
/// stand, as a share of the panel's height, for the sprite's own checks.
const WORDMARK_DP: f32 = 42.0;
const WORDMARK_AT: f32 = 0.47;

/// The picture's two lines, in dp, and the room between them: the stock
/// boot screen's own proportions, its second line a tenth taller than its
/// first, both starting at one left edge.
const LINE_ONE_DP: f32 = 32.0;
const LINE_TWO_DP: f32 = 36.0;
const LINE_GAP_DP: f32 = 14.0;
/// How far down the panel the block's middle stands, as the stock boot
/// screen holds it.
const BLOCK_AT: f32 = 0.452;
/// The line saying what the phone is doing, as the pages set it.
const NOTE_DP: f32 = 11.5;

/// The slowest the picture moves, so that the boot it covers is not made
/// slower still.
const FRAME: Duration = Duration::from_millis(33);

/// How long the picture is shown at the least, however quickly the recovery
/// gets ready: on a phone that mounts its partitions in a tenth of a second
/// the picture would otherwise be gone before it is seen.
const MIN_SHOW: Duration = Duration::from_millis(1200);

/// A picture being shown, ended by [`Splash::stop`] or with this value.
pub struct Splash {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<Option<KmsSurface>>>,
    /// When the picture went on the panel.
    started: Instant,
}

impl Splash {
    /// Show the picture while the recovery gets ready. Where the panel or
    /// the typeface cannot be had, none is shown and the pages come up as
    /// they would have.
    pub fn start(cfg: &DeviceConfig, font: &Path, mono: &Path) -> Option<Splash> {
        let stop = Arc::new(AtomicBool::new(false));
        let taken = stop.clone();
        let lang = cfg.device.lang.as_deref().and_then(|tag| Lang::for_locale(tag).ok()).unwrap_or(Lang::En);
        let brightness = cfg.display.brightness.unwrap_or(0.5);
        let density = cfg.display.density;
        // The pages' own theme decides the field the wordmark is inked
        // from: the light one their default has, or the dark one chosen
        // since, read before the picture starts.
        let dark = crate::settings::read().ok().and_then(|kept| kept.settings().map(|s| s.dark)).unwrap_or(false);
        let (font, mono) = (font.to_path_buf(), mono.to_path_buf());
        let started = Instant::now();
        let thread = std::thread::Builder::new()
            .name("splash".into())
            .spawn(move || match show(lang, brightness, density, dark, &font, &mono, &taken) {
                Ok(panel) => panel,
                Err(e) => {
                    let _ = gorp_sys::kmsg(&format!("the opening picture did not show: {e:#}"));
                    None
                }
            })
            .ok()?;
        Some(Splash { stop, thread: Some(thread), started })
    }

    /// Give the panel back, and wait until the picture has let go of it. The
    /// picture is left up for [`MIN_SHOW`] however little there was to wait
    /// for, so that it is seen. The panel comes back as the picture left
    /// it, showing its last frame, for the pages to take over without the
    /// panel going dark in between.
    pub fn stop(mut self) -> Option<KmsSurface> {
        let left = MIN_SHOW.saturating_sub(self.started.elapsed());
        if !left.is_zero() {
            std::thread::sleep(left);
        }
        self.stop.store(true, Ordering::Relaxed);
        self.thread.take().and_then(|thread| thread.join().ok()).flatten()
    }

    /// Ends the picture where the recovery ends before the pages open.
    fn end(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Splash {
    fn drop(&mut self) {
        self.end();
    }
}

/// Open the panel and the typeface, light the panel, and draw until told to
/// stop, giving the panel back as it stands, its last frame on it.
fn show(lang: Lang, brightness: f32, density: u32, dark: bool, font: &PathBuf, mono: &PathBuf, stop: &AtomicBool) -> Result<Option<KmsSurface>> {
    let mut surface = KmsSurface::open("/dev/dri/card0").context("open the panel")?;
    let (w, h) = surface.size();
    let fonts = Fonts::load(font, 0, mono).context("load the typeface")?;
    // The bootloader leaves the panel lit; a panel it left dark is lit
    // here, at the level the first start of the pages uses. Why it could
    // not be lit goes to the kernel log: a picture on a dark panel is none.
    match crate::ui::Backlight::open() {
        Ok(mut light) => {
            if let Err(e) = light.show(Some(brightness)) {
                let _ = gorp_sys::kmsg(&format!("the panel was not lit for the opening picture: {e:#}"));
            }
        }
        Err(e) => {
            let _ = gorp_sys::kmsg(&format!("no backlight was found for the opening picture: {e:#}"));
        }
    }
    let mut picture = Picture::new(w, h, density, dark, lang, &fonts);
    let _ = gorp_sys::kmsg(&format!("the opening picture is on the panel, {w}x{h}"));
    let mut canvas = Canvas::new(w, h);
    let start = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        let began = Instant::now();
        picture.draw(&mut canvas, &fonts, start.elapsed().as_millis() as u64);
        surface.present(&canvas).context("show the opening picture")?;
        let spent = began.elapsed();
        if spent < FRAME {
            std::thread::sleep(FRAME - spent);
        }
    }
    // The last frame's flip is waited for, so the pages take a panel at rest
    // with its last picture on it.
    surface.settle().context("show the opening picture")?;
    Ok(Some(surface))
}

/// Draw one frame of the picture into `out` as a PNG, at `at` milliseconds
/// after it began, for looking at it away from a panel.
#[allow(clippy::too_many_arguments)]
pub fn frame(out: &Path, lang: Lang, density: u32, dark: bool, w: u32, h: u32, at: u64, font: &Path, mono: &Path) -> Result<()> {
    let fonts = Fonts::load(font, 0, mono).context("load the typeface")?;
    let mut picture = Picture::new(w, h, density, dark, lang, &fonts);
    let mut canvas = Canvas::new(w, h);
    picture.draw(&mut canvas, &fonts, at);
    let mut png = Vec::new();
    canvas.write_png(&mut png).context("make the picture a PNG")?;
    std::fs::write(out, png).with_context(|| format!("write {}", out.display()))
}

/// Draw the wordmark's coverage alone on white, for seeing whether the
/// typeface or its capture cuts any of it.
pub fn sprite_frame(out: &Path, density: u32, dark: bool, w: u32, h: u32, font: &Path, mono: &Path) -> Result<()> {
    let fonts = Fonts::load(font, 0, mono).context("load the typeface")?;
    let px_per_dp = (density.max(1) as f32) / 160.0;
    let theme = match dark {
        true => Theme::dark(w, h, px_per_dp),
        false => Theme::light(w, h, px_per_dp),
    };
    let px = theme.m.dp(WORDMARK_DP);
    let cap = fonts.display.cap(px);
    let sprite = widgets::wordmark(&theme, &fonts, "GORP", h as f32 * WORDMARK_AT - cap / 2.0, px);
    println!("sprite {}x{} at ({}, {}) px {px}", sprite.w, sprite.h, sprite.x, sprite.y);
    let mut canvas = Canvas::filled(w, h, Rgba::rgb(255, 255, 255));
    sprite.draw(&mut canvas, 0.0, 0.0, Rgba::rgb(0, 0, 0), 1.0);
    let mut png = Vec::new();
    canvas.write_png(&mut png).context("make the picture a PNG")?;
    std::fs::write(out, png).with_context(|| format!("write {}", out.display()))
}

/// Draw the wordmark at several sizes down one picture, for seeing which
/// of them the typeface draws whole.
pub fn sprite_strip(out: &Path, w: u32, sizes: &[f32], font: &Path, mono: &Path) -> Result<()> {
    let fonts = Fonts::load(font, 0, mono).context("load the typeface")?;
    let gap = 20.0;
    let rows: Vec<f32> = sizes.iter().map(|px| (px * 1.9).ceil()).collect();
    let h: u32 = rows.iter().sum::<f32>() as u32 + (gap * (sizes.len() + 1) as f32) as u32;
    let mut canvas = Canvas::filled(w, h, Rgba::rgb(255, 255, 255));
    let face = &fonts.display;
    let mut y = gap;
    for (px, row) in sizes.iter().zip(&rows) {
        let width = canvas.text_width(face, "GORP", *px);
        canvas.text(face, "GORP", (w as f32 - width) / 2.0, y + px * 1.2, *px, Rgba::rgb(0, 0, 0), None);
        y += row + gap;
    }
    let mut png = Vec::new();
    canvas.write_png(&mut png).context("make the picture a PNG")?;
    std::fs::write(out, png).with_context(|| format!("write {}", out.display()))
}

/// What the picture is drawn from, once the panel and the typeface are
/// known: where the two lines' block starts and where their capitals stand.
struct Picture {
    block_x: f32,
    baseline_one: f32,
    baseline_two: f32,
    px_one: f32,
    px_two: f32,
    note_px: f32,
    lang: Lang,
}

impl Picture {
    fn new(w: u32, h: u32, density: u32, _dark: bool, lang: Lang, fonts: &Fonts) -> Picture {
        let px_per_dp = (density.max(1) as f32) / 160.0;
        let dp = |d: f32| (d * px_per_dp).round();
        let (px_one, px_two, gap, note_px) = (dp(LINE_ONE_DP), dp(LINE_TWO_DP), dp(LINE_GAP_DP), dp(NOTE_DP));
        let face = &fonts.brand;
        let width = |text: &str, px: f32| Canvas::new(0, 0).text_width(face, text, px);
        let widest = width("Galaxy Oneui", px_one).max(width("Recovery", px_two));
        let cap_one = face.cap(px_one);
        let cap_two = face.cap(px_two);
        let block = cap_one + gap + cap_two;
        let top = h as f32 * BLOCK_AT - block / 2.0;
        Picture {
            block_x: ((w as f32 - widest) / 2.0).round(),
            baseline_one: top + cap_one,
            baseline_two: top + cap_one + gap + cap_two,
            px_one,
            px_two,
            note_px,
            lang,
        }
    }

    /// Draw the picture at `now` milliseconds after it began.
    fn draw(&mut self, canvas: &mut Canvas, fonts: &Fonts, now: u64) {
        let (w, h) = (canvas.w as f32, canvas.h as f32);
        // The phone's own boot screen: black, and the name in white.
        canvas.clear(Rgba::rgb(0, 0, 0));
        let alpha = ease(now as f32 / WORD_MARK);
        let ink = Rgba::rgb(255, 255, 255).with_alpha((255.0 * alpha) as u8);
        canvas.text(&fonts.brand, "Galaxy Oneui", self.block_x, self.baseline_one, self.px_one, ink, None);
        canvas.text(&fonts.brand, "Recovery", self.block_x, self.baseline_two, self.px_two, ink, None);
        // What it is doing, in the language the pages will speak.
        let said = self.lang.pick(["正在启动…", "正在啟動…", "Starting…"]);
        let note = (200.0 * ease(((now as f32) - 500.0).max(0.0) / 900.0)) as u8;
        canvas.text_center(&fonts.body, said, w / 2.0, h * 0.90, self.note_px, Rgba::rgb(255, 255, 255).with_alpha(note));
    }
}

fn ease(p: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}
