use ab_glyph::{Font, FontRef, GlyphId, PxScale, ScaleFont, VariableFont};
use anyhow::{anyhow, Result};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

/// One weight instance of a typeface: two fonts at one `wght` coordinate,
/// the one that draws Latin letters and digits, and the one the rest of
/// the text falls back to (the ideographs of Chinese). The UI face ships
/// as variable fonts, so every weight is the same files at another
/// coordinate.
pub struct Face {
    /// `[latin, fallback]`.
    fonts: [FontRef<'static>; 2],
    /// Each font's units per em and ascent-minus-descent, unscaled.
    metrics: [(f32, f32); 2],
    /// What drawing text in the face has worked out, kept: outlining a
    /// glyph of a variable font, its points moved for the weight, and
    /// rasterizing it cost more than all else a page draws.
    known: RefCell<Known>,
}

/// A glyph of one of the face's fonts, at the scale of an em size.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Picked {
    /// Which of the face's fonts draws it.
    font: u8,
    pub(crate) id: GlyphId,
    scale: PxScale,
}

/// A glyph's ink: coverage from 0 to 255 for each pixel of a `w` × `h`
/// box whose top-left corner lies (`x`, `y`) from the whole pixel holding
/// the pen position.
pub(crate) struct Ink {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub cov: Vec<u8>,
}

/// Glyphs are drawn this many positions to a pixel each way, and their
/// ink kept for each.
pub(crate) const SUBPIXELS: f32 = 4.0;

/// So many glyph inks at the most are kept; past that, they are drawn
/// anew.
const GLYPHS_KEPT: usize = 16_384;

/// What one glyph's ink is kept under: which font, the glyph, the size it
/// was scaled to, and where it stood within a pixel.
type GlyphKey = (u8, u16, u32, u8, u8);

#[derive(Default)]
struct Known {
    /// Each character's font, glyph and advance, unscaled, and which of the
    /// face's fonts draws it.
    chars: HashMap<char, (u8, GlyphId, f32)>,
    /// The reference ideograph's ink extent at each em size.
    inks: HashMap<u32, (f32, f32)>,
    /// Each glyph's ink at each size and position within a pixel; nothing
    /// for a glyph without an outline.
    glyphs: HashMap<GlyphKey, Option<Rc<Ink>>>,
}

impl Face {
    /// The face of two fonts at `weight`, the first drawing Latin letters,
    /// digits and marks, the second the ideographs the first has none of.
    fn new(latin: (&'static [u8], u32), fallback: (&'static [u8], u32), weight: f32) -> Result<Self> {
        let mut faces = [
            FontRef::try_from_slice_and_index(latin.0, latin.1).map_err(|e| anyhow!("parse font: {e}"))?,
            FontRef::try_from_slice_and_index(fallback.0, fallback.1).map_err(|e| anyhow!("parse font: {e}"))?,
        ];
        let mut metrics = [(0.0, 0.0); 2];
        for (i, font) in faces.iter_mut().enumerate() {
            font.set_variation(b"wght", weight);
            let upem = font.units_per_em().ok_or_else(|| anyhow!("font has no units-per-em"))?;
            metrics[i] = (upem, font.height_unscaled());
        }
        Ok(Face { fonts: faces, metrics, known: RefCell::new(Known::default()) })
    }

    /// A face of one font alone, drawn for every character.
    fn single(data: (&'static [u8], u32), weight: f32) -> Result<Self> {
        Face::new(data, data, weight)
    }

    /// Which of the face's fonts draws `ch`: the first that has it, the
    /// fallback when the first has none.
    fn pick(&self, ch: char) -> u8 {
        if self.fonts[0].glyph_id(ch).0 != 0 || self.fonts[1].glyph_id(ch).0 == 0 { 0 } else { 1 }
    }

    /// The glyph for `ch`, and how far it advances the pen at `em_px`.
    pub(crate) fn glyph(&self, ch: char, em_px: f32) -> (Picked, f32) {
        let (font, id, advance) = *self.known.borrow_mut().chars.entry(ch).or_insert_with(|| {
            let font = self.pick(ch);
            let id = self.fonts[font as usize].glyph_id(ch);
            (font, id, self.fonts[font as usize].h_advance_unscaled(id))
        });
        let (upem, height) = self.metrics[font as usize];
        let scale = PxScale::from(em_px * height / upem);
        (Picked { font, id, scale }, advance * em_px / upem)
    }

    /// How far kerning brings `next` towards `prev`, in pixels: nothing
    /// between the face's two fonts.
    pub(crate) fn kern(&self, prev: Picked, next: Picked) -> f32 {
        if prev.font != next.font {
            return 0.0;
        }
        self.fonts[prev.font as usize].as_scaled(prev.scale).kern(prev.id, next.id)
    }

    /// The ink of `glyph`, drawn `qx` and `qy` quarters of a pixel right
    /// of and below a whole pixel.
    pub(crate) fn ink_of(&self, glyph: Picked, qx: u8, qy: u8) -> Option<Rc<Ink>> {
        let key = (glyph.font, glyph.id.0, glyph.scale.x.to_bits(), qx, qy);
        if let Some(ink) = self.known.borrow().glyphs.get(&key) {
            return ink.clone();
        }
        let at = ab_glyph::point(qx as f32 / SUBPIXELS, qy as f32 / SUBPIXELS);
        let font = &self.fonts[glyph.font as usize];
        let ink = font.outline_glyph(glyph.id.with_scale_and_position(glyph.scale, at)).map(|og| {
            let b = og.px_bounds();
            let (w, h) = (b.width() as u32, b.height() as u32);
            let mut cov = vec![0u8; (w * h) as usize];
            og.draw(|gx, gy, c| cov[(gy * w + gx) as usize] = (c.clamp(0.0, 1.0) * 255.0).round() as u8);
            Rc::new(Ink { x: b.min.x as i32, y: b.min.y as i32, w, h, cov })
        });
        let mut known = self.known.borrow_mut();
        if known.glyphs.len() >= GLYPHS_KEPT {
            known.glyphs.clear();
        }
        known.glyphs.insert(key, ink.clone());
        ink
    }

    /// Whether the face draws `ch` at all.
    pub fn has(&self, ch: char) -> bool {
        self.fonts[0].glyph_id(ch).0 != 0 || self.fonts[1].glyph_id(ch).0 != 0
    }

    /// Vertical ink extent of the reference ideograph 「中」 relative to the
    /// baseline (negative is above). Rows centre text on this, as the stock
    /// settings do.
    pub fn ink(&self, em_px: f32) -> (f32, f32) {
        if let Some(&ink) = self.known.borrow().inks.get(&em_px.to_bits()) {
            return ink;
        }
        let ink = self.bounds('中', em_px);
        self.known.borrow_mut().inks.insert(em_px.to_bits(), ink);
        ink
    }

    /// The line text is set on, above and below the baseline (negative is
    /// above): the fallback font's ascent and descent, whose ideographs set
    /// the line's height.
    pub fn line(&self, em_px: f32) -> (f32, f32) {
        let (upem, _) = self.metrics[1];
        let k = em_px / upem;
        (-self.fonts[1].ascent_unscaled() * k, -self.fonts[1].descent_unscaled() * k)
    }

    /// Height of a capital letter above the baseline, for Latin lettering
    /// placed by its cap line.
    pub fn cap(&self, em_px: f32) -> f32 {
        -self.bounds('H', em_px).0
    }

    /// Where the ink of `text` set at `em_px` starts and ends along the
    /// line, from where the pen starts: its glyphs' leftmost ink and their
    /// rightmost, from their outlines, unrounded. The pen moves as a run of
    /// text is drawn, kerning and all.
    pub fn ink_span(&self, text: &str, em_px: f32) -> (f32, f32) {
        let (mut pen, mut prev, mut span) = (0.0f32, None, (f32::MAX, f32::MIN));
        for ch in text.chars() {
            let (glyph, advance) = self.glyph(ch, em_px);
            if let Some(p) = prev {
                pen += self.kern(p, glyph);
            }
            let (upem, _) = self.metrics[glyph.font as usize];
            if let Some(o) = self.fonts[glyph.font as usize].outline(glyph.id) {
                let k = em_px / upem;
                span = (span.0.min(pen + o.bounds.min.x * k), span.1.max(pen + o.bounds.max.x * k));
            }
            pen += advance;
            prev = Some(glyph);
        }
        span
    }

    fn bounds(&self, ch: char, em_px: f32) -> (f32, f32) {
        let glyph = self.glyph(ch, em_px).0;
        let font = &self.fonts[glyph.font as usize];
        let placed = glyph.id.with_scale_and_position(glyph.scale, ab_glyph::point(0.0, 0.0));
        let og = font.outline_glyph(placed).unwrap_or_else(|| panic!("font has no outline for {ch:?}"));
        let b = og.px_bounds();
        (b.min.y, b.max.y)
    }
}

/// `wght` per text role, fitted on Galaxy S20+ 5G screenshots:
/// for each string, the size and weight whose rendering matches the ink
/// width, height and colour-normalised coverage (`gorp-preview --match`).
pub struct Weights {
    pub title: f32,
    pub heading: f32,
    pub label: f32,
    pub body: f32,
    /// A row's grey subtitle, set a touch heavier than running text so it
    /// stays crisp at its smaller size, as the Flip4's pages have it.
    pub sub: f32,
    pub value: f32,
    pub badge: f32,
    pub status: f32,
    pub strong: f32,
    pub speed: f32,
    pub display: f32,
    /// The page's name in the bar and raised over a pulled page.
    pub page: f32,
    /// The boot picture's name, as heavy as the stock boot screen's.
    pub brand: f32,
}

pub const STOCK_WEIGHTS: Weights = Weights {
    title: 322.0,
    heading: 365.0,
    label: 370.0,
    // Fitted on the Flip4's One UI 9 pages: body text 360, a row's
    // subtitle 380, values 390.
    body: 360.0,
    sub: 380.0,
    value: 390.0,
    badge: 505.0,
    status: 485.0,
    strong: 545.0,
    speed: 680.0,
    display: 480.0,
    page: 600.0,
    brand: 700.0,
};

pub struct Fonts {
    /// Large page title.
    pub title: Face,
    /// The page's name in the bar, and the large one a pull raises.
    pub page: Face,
    /// Row, card and grid-value titles.
    pub heading: Face,
    /// Section captions.
    pub label: Face,
    /// Subtitles, placeholders and explanatory text.
    pub body: Face,
    /// A row's grey subtitle.
    pub sub: Face,
    /// Trailing values.
    pub value: Face,
    pub badge: Face,
    pub status: Face,
    /// Digits inside the battery pill.
    pub strong: Face,
    /// How fast data goes, in the status bar.
    pub speed: Face,
    /// The About page wordmark.
    pub display: Face,
    /// The boot picture's two lines, set as the phone's own boot screen
    /// sets its name.
    pub brand: Face,
    /// The terminal's monospaced face, for the characters it has.
    pub mono: Face,
    /// What the UI typeface says about itself.
    pub info: FontInfo,
    /// What the face for the ideographs says about itself.
    pub cjk_info: FontInfo,
    /// What the monospaced typeface says about itself.
    pub mono_info: FontInfo,
    data: (&'static [u8], u32),
    /// The face the ideographs are drawn from, at the same weights.
    fallback: (&'static [u8], u32),
}

/// A typeface's own name, version and copyright, from its name table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontInfo {
    pub family: String,
    pub version: String,
    /// The copyright notice, when the font carries one; some leave it to the
    /// licence file that comes with them.
    pub copyright: Option<String>,
}

impl FontInfo {
    fn read(data: &[u8], index: u32) -> Result<FontInfo> {
        let face = ttf_parser::Face::parse(data, index).map_err(|e| anyhow!("parse font: {e}"))?;
        let name = |id: u16| -> Option<String> {
            face.names().into_iter().filter(|n| n.name_id == id && n.is_unicode()).find_map(|n| n.to_string())
        };
        let needed = |id: u16| name(id).ok_or_else(|| anyhow!("the font names no entry {id}"));
        let version = needed(ttf_parser::name_id::VERSION)?;
        // A variable font's family names its default instance ("… Thin"); the
        // typographic family, when it gives one, names the family itself.
        let family = name(ttf_parser::name_id::TYPOGRAPHIC_FAMILY).unwrap_or(needed(ttf_parser::name_id::FAMILY)?);
        Ok(FontInfo {
            family,
            // "Version 4.009" names the version twice in a row labelled 版本;
            // a converted face may go on to name the tools that made it.
            version: version.strip_prefix("Version ").unwrap_or(&version).split(';').next().unwrap_or("").trim().to_string(),
            copyright: name(ttf_parser::name_id::COPYRIGHT_NOTICE),
        })
    }
}

/// The file name the face for the ideographs travels under, beside the
/// Latin face: in the ramdisk and in the resources alike.
pub const FALLBACK_NAME: &str = "NotoSansSCVF.ttf";

/// Read a font file for the life of the process: the faces borrow its bytes.
fn leak(path: &Path) -> Result<&'static [u8]> {
    let bytes = std::fs::read(path).map_err(|e| anyhow!("read font {}: {e}", path.display()))?;
    Ok(Box::leak(bytes.into_boxed_slice()))
}

impl Fonts {
    /// The UI typeface from `path` (face `index` of a collection) and the
    /// terminal's monospaced one from `mono`. The ideographs come from the
    /// face that travels beside the Latin one, under the name
    /// [`FALLBACK_NAME`].
    pub fn load(path: impl AsRef<Path>, index: u32, mono: impl AsRef<Path>) -> Result<Self> {
        let fallback = path.as_ref().with_file_name(FALLBACK_NAME);
        Self::load_with(path, fallback, index, mono, &STOCK_WEIGHTS)
    }

    pub fn load_with(path: impl AsRef<Path>, fallback: impl AsRef<Path>, index: u32, mono: impl AsRef<Path>, w: &Weights) -> Result<Self> {
        // One copy of the bytes backs every weight instance.
        let data = leak(path.as_ref())?;
        let fallback = leak(fallback.as_ref())?;
        let mono_data = leak(mono.as_ref())?;
        let face = |wght: f32| Face::new((data, index), (fallback, 0), wght);
        Ok(Fonts {
            title: face(w.title)?,
            page: face(w.page)?,
            heading: face(w.heading)?,
            label: face(w.label)?,
            body: face(w.body)?,
            sub: face(w.sub)?,
            value: face(w.value)?,
            badge: face(w.badge)?,
            status: face(w.status)?,
            strong: face(w.strong)?,
            speed: face(w.speed)?,
            display: face(w.display)?,
            brand: face(w.brand)?,
            // A single-weight file: the coordinate asks for the weight it is.
            mono: Face::single((mono_data, 0), 400.0)?,
            info: FontInfo::read(data, index)?,
            cjk_info: FontInfo::read(fallback, 0)?,
            mono_info: FontInfo::read(mono_data, 0)?,
            data: (data, index),
            fallback: (fallback, 0),
        })
    }

    /// An extra instance at an arbitrary `wght` coordinate.
    pub fn face(&self, weight: f32) -> Result<Face> {
        Face::new(self.data, self.fallback, weight)
    }

    /// `(tag, min, default, max)` for every variation axis.
    pub fn axes(&self) -> Vec<(String, f32, f32, f32)> {
        self.title
            .fonts[0]
            .variations()
            .into_iter()
            .map(|a| (String::from_utf8_lossy(&a.tag).into_owned(), a.min_value, a.default_value, a.max_value))
            .collect()
    }
}

/// The typefaces the recovery image carries, from the repository.
#[cfg(test)]
pub(crate) fn bundled() -> Fonts {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources/fonts");
    Fonts::load(format!("{dir}/NotoSansSCVF.ttf"), 0, format!("{dir}/KirkMono-Regular.ttf")).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ui_face_draws_the_stock_search_fields_ink() {
        // Galaxy S20+ 5G, 3 px a dp, the search field's 16.9 dp text: its
        // placeholder's ink 47 px tall, measured on screen. The field's
        // cursor stands 69 px whatever the face (see `widgets`).
        let f = bundled();
        let em = 16.9 * 3.0;
        let (ink_top, ink_bottom) = f.heading.ink(em);
        assert!((ink_bottom - ink_top - 47.0).abs() <= 2.0, "ink {ink_top}..{ink_bottom}");
    }
}
