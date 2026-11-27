use crate::canvas::Canvas;
use crate::color::{mix, over, Rgba};
use crate::fmt;
use crate::font::{Face, Fonts};
use crate::geom::Rect;
use crate::icons::{self, Icon};
use crate::lang::Lang;
use crate::sprite::Sprite;
use crate::theme::{BatteryInk, Theme};
use crate::wlan_icon;

/// Text GORP sets itself, where no One UI 9 page is its measure: a toast,
/// the terminal's lines and the keyboard's captions.
const TOAST_PX_DP: f32 = 14.0;
const MONO_PX_DP: f32 = 14.0;
const KEY_PX_DP: f32 = 14.0;

/// Where a drawn card ends and where each of its rows lies, for hit testing.
pub struct Block {
    pub bottom: f32,
    pub rows: Vec<Rect>,
}

/// The WLAN's fan centred on `(cx, cy)`, its widest arc reaching `r` from
/// the dot the arcs open up from: the first `level` arcs in `lit`, the
/// rest in `unlit`.
pub fn wlan_fan(c: &mut Canvas, cx: f32, cy: f32, r: f32, level: u8, lit: Rgba, unlit: Rgba) {
    let w = 0.17 * r;
    let dot = 0.13 * r;
    // From the top of the widest arc to the foot of the dot.
    let apex = cy + (r - dot) / 2.0;
    for (k, reach) in [0.42f32, 0.71, 1.0].into_iter().enumerate() {
        let color = if (k as u8) < level { lit } else { unlit };
        c.stroke_arc(cx, apex, r * reach - w / 2.0, -135f32.to_radians(), 90f32.to_radians(), w, color);
    }
    c.fill_circle(cx, apex, dot, lit);
}

/// A padlock `h` tall centred on `(cx, cy)`: its body, and the shackle
/// over it.
pub fn padlock(c: &mut Canvas, cx: f32, cy: f32, h: f32, color: Rgba) {
    let (bw, bh) = (0.84 * h, 0.6 * h);
    let sw = 0.13 * h;
    let shackle = 0.25 * h;
    let top = cy - h / 2.0;
    let body = top + h - bh;
    c.stroke_arc(cx, top + shackle + sw / 2.0, shackle, -180f32.to_radians(), 180f32.to_radians(), sw, color);
    c.line(cx - shackle, top + shackle + sw / 2.0, cx - shackle, body, sw, color);
    c.line(cx + shackle, top + shackle + sw / 2.0, cx + shackle, body, sw, color);
    c.fill_round_rect(cx - bw / 2.0, body, bw, bh, 0.12 * h, color);
}

/// The colours a card is drawn in: the page's own, or light on dark over the
/// About backdrop.
#[derive(Clone, Copy)]
pub struct Tone {
    pub card: Rgba,
    pub text: Rgba,
    pub sub: Rgba,
    pub value: Rgba,
    pub chevron: Rgba,
    pub caption: Rgba,
    /// The arcs of a WLAN fan its signal does not light.
    pub faint: Rgba,
    /// The round button at the end of a WLAN network's row, and its arrow.
    pub round: Rgba,
    pub round_mark: Rgba,
    /// The arrows after the value of a row that opens a list of choices.
    pub updown: Rgba,
    /// The hairline between the rows of a card.
    pub rule: Rgba,
}

impl Tone {
    pub fn page(t: &Theme) -> Tone {
        let p = &t.pal;
        Tone {
            card: p.card,
            text: p.text,
            sub: p.subtitle,
            value: p.value,
            chevron: p.chevron,
            caption: p.spec_label,
            faint: p.chevron,
            round: p.round,
            round_mark: p.round_mark,
            updown: p.updown,
            rule: p.rule,
        }
    }

    pub fn hero(t: &Theme) -> Tone {
        let h = &t.hero;
        Tone {
            card: h.card,
            text: h.title,
            sub: h.value,
            value: h.value,
            chevron: h.chevron,
            caption: h.value,
            faint: h.chevron,
            round: t.pal.round,
            round_mark: t.pal.round_mark,
            updown: t.pal.updown,
            rule: t.pal.rule,
        }
    }

    /// White on the accent, as the network joined stands out on the WLAN
    /// page: what is not the title at 60%, the round button at 18%.
    pub fn lit(t: &Theme) -> Tone {
        let (accent, white) = (t.pal.accent, Rgba::rgb(255, 255, 255));
        let at = |k: f32| crate::color::mix(accent, white, k);
        Tone {
            card: accent,
            text: white,
            sub: at(0.6),
            value: at(0.6),
            chevron: white,
            caption: at(0.6),
            faint: at(0.35),
            round: at(0.18),
            round_mark: white,
            updown: at(0.6),
            rule: at(0.25),
        }
    }
}

/// Let what is drawn between `x0` and `x1` fade into `color` towards `x1`,
/// over the rows `top` to `bottom`: the tail of a line too long to show
/// whole.
fn fade_right(c: &mut Canvas, x0: f32, x1: f32, top: f32, bottom: f32, color: Rgba) {
    let span = (x1 - x0).max(1.0);
    let mut x = x0 as i32;
    while (x as f32) < x1 {
        let cov = ((x as f32 - x0) / span).clamp(0.0, 1.0);
        let mut y = top as i32;
        while (y as f32) < bottom {
            c.blend(x, y, color, cov);
            y += 1;
        }
        x += 1;
    }
}

/// Punctuation that never starts a line; at the end of a full line it hangs
/// past the edge instead.
const NO_LINE_START: &str = "，。、；：！？）」』》%,.;:!?)]>”";

/// Opening punctuation that never ends a line; it moves down with what it
/// opens.
const NO_LINE_END: &str = "（「『《([<“";

pub(crate) fn wrap(c: &Canvas, face: &Face, text: &str, px: f32, max_w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for ch in text.chars() {
        let mut probe = line.clone();
        probe.push(ch);
        if !line.is_empty() && c.text_width(face, &probe, px) > max_w {
            if NO_LINE_START.contains(ch) {
                line.push(ch);
                continue;
            }
            // A Latin word, file names, links and English words with an
            // apostrophe among them, moves to the next line whole, unless it
            // fills the line alone: then a path breaks after the last of its
            // slashes on the line, and any other word where the line ends.
            // An opening bracket in front of what moves goes with it.
            let word = |r: char| r.is_ascii_alphanumeric() || matches!(r, '_' | '-' | '.' | '/' | ':' | '\'');
            let mut split = line.len();
            if word(ch) {
                let start = line.char_indices().rev().take_while(|&(_, r)| word(r)).last().map(|(at, _)| at);
                match start {
                    Some(at) if at > 0 => split = at,
                    Some(_) => {
                        if let Some(slash) = line.rfind('/').filter(|&s| s > 0) {
                            split = slash + 1;
                        }
                    }
                    None => {}
                }
            }
            if let Some((at, before)) = line[..split].char_indices().last()
                && at > 0
                && NO_LINE_END.contains(before)
            {
                split = at;
            }
            let rest = line.split_off(split);
            lines.push(line.trim_end().to_string());
            line = rest;
            if !(line.is_empty() && ch == ' ') {
                line.push(ch);
            }
        } else {
            line.push(ch);
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// Status-bar contents: the clock and, when a fuel gauge is present, the
/// battery level and, while the cable is in, charging or full, the bolt
/// past it.
pub struct Bar<'a> {
    pub clock: &'a str,
    /// The network's name where the bar names it rather than the clock: the
    /// lock screen stands on the phone's own carrier.
    pub carrier: Option<&'a str>,
    pub battery: Option<(u8, Option<Bolt>)>,
    /// The network joined, while it has an address.
    pub wlan: Option<WlanMark>,
    /// The data partition, open or not; nothing once it is wiped, when
    /// there is nothing in it to open.
    pub data: Option<bool>,
    /// The battery's temperature, in tenths of a degree Celsius, which the
    /// bar gives to the tenth.
    pub temp: Option<i32>,
    /// The bar shows how fast data goes over the network joined, left of its
    /// mark, when the settings ask it to.
    pub speed: bool,
    /// The bar shows the battery's temperature in Fahrenheit rather than
    /// Celsius.
    pub temp_f: bool,
    /// The bar makes up a mobile network, its bars and its 5G: a recovery
    /// has no radio, so they are only ever the settings' own.
    pub sim: bool,
    pub five_g: bool,
}

/// The bolt inside the battery while the cable is in, as the stock bar
/// draws it: one step, or two while a charger charges quickly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bolt {
    Charging,
    Quick,
}

/// What the status bar shows of the network joined: how many of the fan's
/// three arcs its signal lights, whether data came in and went out in the
/// last second, and how fast in all, in figures over their unit.
pub struct WlanMark {
    pub level: u8,
    pub receiving: bool,
    pub sending: bool,
    pub speed: String,
    pub unit: &'static str,
    /// Which generation of Wi-Fi the link is, where the supplicant says:
    /// the small figure One UI 9 puts over the mark's arrows.
    pub generation: Option<u8>,
}

/// Below this level the battery fills red while the cable is out.
pub const LOW_BATTERY: u8 = 20;

/// The size the bar's carrier name is set in, as the stock bar sets it.
const CARRIER_PX_DP: f32 = 13.5;

/// Clock on the left; on the right the battery as the stock status bar draws
/// it, and before it the network joined and how fast data goes over it, the
/// data partition's lock, and the battery's temperature in figures over
/// their unit as the stock bar gives a speed. `ink` colours the clock and
/// every mark but the battery.
pub fn status_bar(c: &mut Canvas, t: &Theme, f: &Fonts, bar: &Bar, ink: Rgba) {
    status_bar_in(c, t, f, bar, ink, t.pal.battery);
}

/// [`status_bar`] with the battery's inks given: the lock screen wears them
/// over the picture it shows, light over a dark one and dark over a light.
pub fn status_bar_in(c: &mut Canvas, t: &Theme, f: &Fonts, bar: &Bar, ink: Rgba, battery_ink: BatteryInk) {
    let m = &t.m;
    let cy = m.status_cy;
    // Digits carry no descender, so centre on half their height (≈0.72 em).
    match bar.carrier {
        Some(name) => {
            // The network's name stands where the clock does, at the size
            // the stock bar names its carrier.
            let px = m.dp(CARRIER_PX_DP);
            c.text(&f.label, name, m.status_x, cy + px * 0.36, px, ink, None);
        }
        None => {
            c.text(&f.status, bar.clock, m.status_x, cy + m.status_px * 0.36, m.status_px, ink, None);
        }
    }
    let mut right = m.w as f32 - m.status_right;
    if let Some((level, bolt_kind)) = bar.battery {
        let (art, ox, oy, bw) = battery(t, f, level, bolt_kind, right, cy - m.dp(BATTERY_LIFT_DP), battery_ink);
        c.lay(&art, ox, oy, 1.0);
        right -= bw;
    }
    // Left of the battery, as One UI 9 keeps it, the network's fan; left of
    // that the data partition's lock and the battery's temperature.
    let gap = m.dp(MARK_GAP_DP);
    // The lock is a solid block of ink, not thin strokes: the room One UI 9
    // leaves between its own thin marks reads as none beside it, so it is
    // given a wider gap on both sides.
    let lock_gap = m.dp(LOCK_GAP_DP);
    let mut left = right;
    // Nothing is drawn left of this: the panel's camera stands at the top
    // of the screen's middle, and the marks stop short of it however many
    // the settings turn on.
    let clear = m.w as f32 / 2.0 + m.dp(CAMERA_CLEAR_DP);
    // The marks stand right to left as the settings' pages name them: the
    // battery, the mobile network the settings make up (its bars, then its
    // 5G), the WLAN's mark, then how fast data goes over it.
    if bar.sim && left > clear {
        left = crate::mobile_icon::bars(c, t, left - gap, cy, ink);
    }
    if bar.five_g && left > clear {
        left = crate::mobile_icon::five_g(c, t, left - gap, cy, ink);
    }
    if let Some(w) = &bar.wlan
        && left > clear
    {
        left = wlan_mark(c, t, w, left - gap, cy, ink);
        if bar.speed && left > clear {
            left = speed(c, t, f, w, (left - gap, clear), cy, ink);
        }
    }
    if let Some(open) = bar.data
        && left > clear
    {
        let room = if bar.wlan.is_some() { lock_gap } else { gap };
        left = lock_mark(c, t, open, left - room, cy, ink);
    }
    if let Some(tenths) = bar.temp
        && left > clear
    {
        let room = if bar.data.is_some() { lock_gap } else { gap };
        temp_text(c, t, f, (tenths, bar.temp_f), (left - room, clear), cy, ink);
    }
}

// How fast data goes, as the stock status bar writes it, in dp: the size
// of its figures and of their unit, and their baselines from the bar's
// middle.
const SPEED_PX_DP: f32 = 6.9;
const SPEED_UNIT_PX_DP: f32 = 6.23;
const SPEED_BASES_DP: (f32, f32) = (-2.03, 5.97);

/// Figures over their unit, as the stock bar tells how fast data goes over
/// the network joined: the two lines centred on one another and ending at
/// `right`. Returns where they start.
fn speed(c: &mut Canvas, t: &Theme, f: &Fonts, w: &WlanMark, room: (f32, f32), cy: f32, ink: Rgba) -> f32 {
    let (right, clear) = room;
    let m = &t.m;
    let (figures, unit) = (w.speed.as_str(), w.unit);
    let (px, unit_px) = (m.dp(SPEED_PX_DP), m.dp(SPEED_UNIT_PX_DP));
    // Each line placed by its ink, the room between marks being the room
    // between their ink.
    let (a, b) = (f.speed.ink_span(figures, px), f.speed.ink_span(unit, unit_px));
    let wide = (a.1 - a.0).max(b.1 - b.0);
    if right - wide < clear {
        return right;
    }
    let mid = right - wide / 2.0;
    c.text(&f.speed, figures, mid - (a.0 + a.1) / 2.0, cy + m.dp(SPEED_BASES_DP.0), px, ink, None);
    c.text(&f.speed, unit, mid - (b.0 + b.1) / 2.0, cy + m.dp(SPEED_BASES_DP.1), unit_px, ink, None);
    right - wide
}

/// The size the battery's temperature is set in.
const TEMP_PX_DP: f32 = 10.5;

/// How far right of the screen's middle the top camera stands, with room
/// kept before it: nothing of the bar is drawn nearer the middle than its
/// right edge does.
const CAMERA_CLEAR_DP: f32 = 25.0;

/// The battery's temperature, its figures and unit on one line, left of
/// `right` and on the bar's middle `cy`: Celsius, or Fahrenheit when the
/// settings ask. Gives the ink's left edge.
fn temp_text(c: &mut Canvas, t: &Theme, f: &Fonts, temp: (i32, bool), room: (f32, f32), cy: f32, ink: Rgba) -> f32 {
    let m = &t.m;
    let (tenths, fahrenheit) = temp;
    let (right, clear) = room;
    let px = m.dp(TEMP_PX_DP);
    let text = if fahrenheit {
        format!("{:.1} °F", tenths as f64 * 0.18 + 32.0)
    } else {
        format!("{} °C", fmt::degrees(tenths))
    };
    let w = c.text_width(&f.value, &text, px);
    if right - w < clear {
        return right;
    }
    c.text_vc(&f.value, &text, right - w, cy, px, ink, None);
    right - w
}

// The network's mark in the status bar, as One UI 9 draws it: the mark's
// own box a dp across, the figure saying which generation of Wi-Fi over its
// arrows where and how big, and the room between the mark and the battery.
/// The drawables' own width, as their files declare it: 19 dp across and
/// 14 down, which is the size the stock bar draws them at.
const WLAN_ICON_DP: f32 = 19.0;

/// How far above the bar's middle the mark's ink stands, in dp: its fan and
/// dot read a little low beside the lock and the battery's pill.
const WLAN_LIFT_DP: f32 = 0.67;

/// The network joined, left of `right` and on the bar's middle `cy`: One UI
/// 9's own mark, its bands lit as far as the signal reaches and the arrows
/// out and in as data goes that way, with the link's generation over the
/// arrows where the supplicant tells it. Returns where it starts.
fn wlan_mark(c: &mut Canvas, t: &Theme, w: &WlanMark, right: f32, cy: f32, ink: Rgba) -> f32 {
    let m = &t.m;
    let (vw, vh) = wlan_icon::VIEWPORT;
    let across = m.dp(WLAN_ICON_DP);
    let down = across * vh / vw;
    // Placed by its ink, the way the battery's pill and the lock's body are:
    // the drawable's own margins do not count as room between marks.
    let bounds = wlan_icon::bounds(w.generation);
    let unit = across / vw;
    let left = right - bounds.right * unit;
    let top = cy - (bounds.top + bounds.bottom) / 2.0 * unit - m.dp(WLAN_LIFT_DP);
    for part in wlan_icon::parts(w.generation, w.level) {
        icons::fill_path(c, part.path, (vw, vh), left, top, across, down, ink, part.share);
    }
    left + bounds.left * unit
}


/// The battery pill One UI 9 draws in its status bar: as tall as the bar's
/// icons, and as wide whatever figures it holds, one or three, which stand
/// in its middle.
const BATTERY_H_DP: f32 = 12.33;
const BATTERY_W_DP: f32 = 21.0;
/// The size the figures are set at: their ink 21 px of the pill's 37 at
/// 480 dpi.
const BATTERY_DIGITS_DP: f32 = 9.6;
/// The bolt that widens the pill while the cable is in: how tall it stands,
/// and the room after it.
const BATTERY_BOLT_DP: f32 = 7.0;
const BATTERY_BOLT_GAP_DP: f32 = 1.33;
/// How far above the bar's middle the pill stands: One UI 9 keeps it a
/// little above the clock's, whose ink is shorter than the pill is tall.
const BATTERY_LIFT_DP: f32 = 0.5;

/// A piece of an outline from where the last one ended: a line to a point.
#[derive(Clone, Copy)]
enum Piece {
    Line(f32, f32),
}

/// A closed contour: where it starts, and its pieces round back to there.
type Contour = ((f32, f32), &'static [Piece]);

/// The bolt One UI 9 draws inside its battery while the cable is in, traced
/// from a capture: a unit a dp in its own box, its height the box's, so a
/// scale takes it to any size.
const BOLT: Contour = (
    (0.226, 0.0),
    &[
        Piece::Line(0.484, 0.0),
        Piece::Line(0.516, 0.032),
        Piece::Line(0.387, 0.29),
        Piece::Line(0.71, 0.323),
        Piece::Line(0.71, 0.387),
        Piece::Line(0.129, 0.968),
        Piece::Line(0.323, 0.516),
        Piece::Line(0.0, 0.484),
        Piece::Line(0.0, 0.419),
    ],
);

/// How wide the bolt's box stands against its height.
const BOLT_ASPECT: f32 = 0.71;

/// The stock bar's bolt of `kind`, `height` pixels tall, as its own canvas
/// in `ink`, and how wide it stands: its drawing, held tight.
pub(crate) fn bolt(_kind: Bolt, height: f32, ink: Rgba) -> (Canvas, f32) {
    let (start, pieces) = BOLT;
    let k = height;
    let (w, h) = ((BOLT_ASPECT * k).ceil() as u32, height.ceil() as u32);
    let at = |(u, v): (f32, f32)| ab_glyph_rasterizer::point(u * k, v * k);
    let mut fill = ab_glyph_rasterizer::Rasterizer::new(w as usize, h as usize);
    let mut from = at(start);
    for piece in pieces {
        let Piece::Line(u, v) = *piece;
        fill.draw_line(from, at((u, v)));
        from = at((u, v));
    }
    fill.draw_line(from, at(start));
    let mut art = Canvas::new(w, h);
    fill.for_each_pixel_2d(|px, py, cover| {
        let i = ((py * w + px) * 4) as usize;
        let a = (cover.clamp(0.0, 1.0) * ink.a as f32).round() as u8;
        art.data[i..i + 4].copy_from_slice(&[ink.r, ink.g, ink.b, a]);
    });
    (art, w as f32)
}

/// Room between the marks on the bar's right, as the stock bar leaves it
/// after its network speed and before its battery, in dp.
const MARK_GAP_DP: f32 = 4.33;

/// The hairline that sets a switch apart from the row it ends, as One UI
/// 9 rules it, in dp: how tall it stands, how wide, and the room before the
/// switch.
const SPLIT_LINE_H: f32 = 22.0;
const SPLIT_LINE_W: f32 = 0.7;
const SPLIT_LINE_GAP: f32 = 13.2;

/// Room around the data partition's lock, in dp: its block of ink needs
/// more air around it than the stock bar's thin strokes do.
const LOCK_GAP_DP: f32 = 8.0;


// The data partition's lock, in dp: how tall One UI 9's padlock stands in
// the bar.
const LOCK_MARK_DP: f32 = 15.0;

/// The lock's ink of its 28-unit box: its body and shackle fill these
/// columns, so the bar places it by them like the marks beside it.
const LOCK_INK: (f32, f32) = (7.192, 20.808);

/// The data partition's lock in `ink`, shut, or open with its shackle risen
/// off the body, its ink ending at `right` on the bar's middle `cy`: One UI
/// 9's own padlock. Returns where its ink starts.
fn lock_mark(c: &mut Canvas, t: &Theme, open: bool, right: f32, cy: f32, ink: Rgba) -> f32 {
    let size = t.m.dp(LOCK_MARK_DP);
    let corner = right - size * LOCK_INK.1 / 28.0;
    icons::glyph(c, if open { Icon::Unlock } else { Icon::Lock }, corner + size / 2.0, cy, size, ink);
    corner + size * LOCK_INK.0 / 28.0
}

/// The battery ending at `right`, centred on `cy`, as its own canvas, where
/// it goes, and how wide it stands: One UI 9's pill, which is the battery
/// itself. Its ink fills it from the left as far as the level reaches and
/// the rest is that ink thinned; the figures stand in the ink the pill's
/// background is not, and while the cable is in the bolt stands before them,
/// inside the pill.
fn battery(t: &Theme, f: &Fonts, level: u8, bolt_kind: Option<Bolt>, right: f32, cy: f32, ink: BatteryInk) -> (Canvas, i32, i32, f32) {
    let m = &t.m;
    let (bh, bw0) = (m.dp(BATTERY_H_DP), m.dp(BATTERY_W_DP));
    let px = m.dp(BATTERY_DIGITS_DP);
    let text = level.to_string();
    let tw = Canvas::new(1, 1).text_width(&f.strong, &text, px);
    // The figures are as light as the pill is dark, as One UI 9 draws them.
    let light_pill = u32::from(ink.level.r) + u32::from(ink.level.g) + u32::from(ink.level.b) > 3 * 128;
    let digits = if light_pill { Rgba::rgb(0x4d, 0x4d, 0x52) } else { Rgba::rgb(255, 255, 255) };
    let (mark, mark_w) = match bolt_kind {
        Some(kind) => {
            let (art, w) = bolt(kind, m.dp(BATTERY_BOLT_DP), digits);
            (Some((art, w)), w + m.dp(BATTERY_BOLT_GAP_DP))
        }
        None => (None, 0.0),
    };
    let bw = bw0 + mark_w;
    let left = right - bw;
    let (ox, oy) = ((left - 1.0).floor(), (cy - bh / 2.0 - 1.0).floor());
    let (w, h) = ((right - ox + 1.0).ceil() as u32, (cy + bh / 2.0 - oy + 1.0).ceil() as u32);
    let (x, top, mid) = (left - ox, cy - bh / 2.0 - oy, cy - oy);
    let low = bolt_kind.is_none() && level < LOW_BATTERY;
    let fill = if low { ink.low } else { ink.level };
    let mut art = Canvas::new(w, h);
    let filled = bw * (level.min(100) as f32 / 100.0);
    // The pill is the battery. Its ink fills it as far as the level reaches
    // and is thinned for the rest, and both are cut to the pill's own
    // outline, so the level's straight edge never shows past its round ends.
    let mut pill = Canvas::new(w, h);
    pill.fill_round_rect(x, top, bw, bh, bh / 2.0, Rgba::rgb(255, 255, 255));
    let edge = x + filled;
    for (i, at) in art.data.chunks_mut(4).enumerate() {
        let cover = pill.data[i * 4 + 3] as u32;
        if cover == 0 {
            continue;
        }
        let ink = if (i as u32 % w) as f32 + 0.5 <= edge { fill } else { ink.empty };
        let alpha = ((u32::from(ink.a) * cover + 127) / 255) as u8;
        at.copy_from_slice(&[ink.r, ink.g, ink.b, alpha]);
    }
    // The bolt and the figures stand together in the pill's middle.
    let tx = x + (bw - mark_w - tw).max(0.0) / 2.0;
    if let Some((mark, _)) = &mark {
        let mark_h = mark.h as f32;
        art.lay(mark, tx.round() as i32, (mid - mark_h / 2.0).round() as i32, 1.0);
    }
    art.text_center(&f.strong, &text, tx + mark_w + tw / 2.0, mid, px, digits);
    (art, ox as i32, oy as i32, bw)
}

/// The `<` back control.
pub fn back_arrow(c: &mut Canvas, t: &Theme, color: Rgba) {
    arrow_at(c, t, 0.0, 0.0, color);
}

/// The `<` back control, `down` pixels lower than it rests: where it goes
/// while the page is pulled down.
pub fn back_arrow_down(c: &mut Canvas, t: &Theme, color: Rgba, down: f32) {
    arrow_at(c, t, 0.0, down, color);
}

/// The `<` moved by (`dx`, `dy`).
fn arrow_at(c: &mut Canvas, t: &Theme, dx: f32, dy: f32, color: Rgba) {
    let m = &t.m;
    let (x, cy, w, h, sw) = (m.back_x + dx, m.back_cy + dy, m.back_w, m.back_h, m.back_stroke);
    let (tip, end) = (x + sw / 2.0, x + w - sw / 2.0);
    c.line(tip, cy, end, cy - h / 2.0 + sw / 2.0, sw, color);
    c.line(tip, cy, end, cy + h / 2.0 - sw / 2.0, sw, color);
}

/// The area that answers a tap on the `<` control.
pub fn back_rect(t: &Theme) -> Rect {
    let m = &t.m;
    Rect::new(0.0, m.back_cy - m.dp(28.0), m.back_x + m.back_w + m.dp(24.0), m.dp(56.0))
}

/// How deep the back cue bulges for a finger `travel` pixels in from the
/// edge: about 0.31 of the travel at first, flattening out at 42 dp.
pub fn back_cue_depth(t: &Theme, travel: f32) -> f32 {
    let d = (travel / t.m.px_per_dp).clamp(0.0, 272.6);
    t.m.dp(0.3096 * d - 5.679e-4 * d * d)
}

/// The chip the stock shows while a finger swipes back from a screen edge:
/// a disc of the page's own colour around (`cx`, `cy`, the finger's own),
/// holding a grey `<` — always the way back, whichever edge was swiped —
/// and swelling from nothing to `shown` of a full one as the finger comes
/// in, then going again as it goes back. Where it meets the screen's edge
/// it is cut by it.
pub fn edge_chip(c: &mut Canvas, t: &Theme, cx: f32, cy: f32, shown: f32) {
    const ARROW: Rgba = Rgba::rgb(134, 134, 134);
    let m = &t.m;
    let shown = shown.clamp(0.0, 1.0);
    if shown <= 0.0 {
        return;
    }
    let swell = 0.62 + 0.38 * shown;
    c.fill_circle(cx, cy, m.dp(24.0) * swell, t.pal.bg.with_alpha((227.0 * shown) as u8));
    // The `<`, `9 dp` across and `17 dp` tall, its arms `3 dp` thick.
    let (w, h, sw) = (m.dp(9.0) * swell, m.dp(16.7) * swell, m.dp(2.8) * swell);
    let ink = ARROW.with_alpha((255.0 * shown) as u8);
    c.line(cx - w / 2.0, cy, cx + w / 2.0, cy - h / 2.0, sw, ink);
    c.line(cx - w / 2.0, cy, cx + w / 2.0, cy + h / 2.0, sw, ink);
}

/// The back cue swelling from a screen edge while a finger swipes in from
/// it: a dark wave `depth` pixels deep at its crest around `cy`, edged in
/// light blue, holding a white `<` once lifting there would go back. The
/// `<` points back on either edge.
pub fn back_cue(c: &mut Canvas, t: &Theme, from_left: bool, cy: f32, depth: f32, arrow: bool) {
    const FILL: Rgba = Rgba::rgb(48, 48, 48);
    const RIM: Rgba = Rgba::rgb(117, 170, 246);
    let m = &t.m;
    if depth <= 0.0 {
        return;
    }
    // A Gaussian bell narrowed to nothing past 93 dp from its crest; the
    // rim hugs it and runs on along the edge as a thin line a little
    // further.
    let sigma = m.dp(60.7);
    let rim = m.dp(0.77);
    let taper = |dy: f32, from: f32| {
        let k = ((dy.abs() - from) / m.dp(24.0)).clamp(0.0, 1.0);
        1.0 - k * k * (3.0 - 2.0 * k)
    };
    let (fill_from, rim_from) = (m.dp(93.0), m.dp(111.0));
    let reach = rim_from + m.dp(24.0);
    let span = |c: &mut Canvas, y: i32, w: f32, color: Rgba| {
        let full = w.floor() as i32;
        for i in 0..=full {
            let cov = if i < full { 1.0 } else { w - full as f32 };
            let x = if from_left { i } else { m.w as i32 - 1 - i };
            c.blend(x, y, color, cov);
        }
    };
    for y in (cy - reach).floor() as i32..(cy + reach).ceil() as i32 {
        let dy = y as f32 + 0.5 - cy;
        let fill = depth * (-(dy / sigma).powi(2)).exp() * taper(dy, fill_from);
        span(c, y, fill + rim * taper(dy, rim_from), RIM);
        span(c, y, fill, FILL);
    }
    if arrow {
        let (w, h, sw) = (m.dp(6.0), m.dp(12.7), m.dp(2.1));
        let cx = if from_left { 0.53 * depth } else { m.w as f32 - 0.53 * depth };
        let (tip, end) = (cx - w / 2.0 + sw / 2.0, cx + w / 2.0 - sw / 2.0);
        let white = Rgba::rgb(255, 255, 255);
        c.line(tip, cy, end, cy - h / 2.0 + sw / 2.0, sw, white);
        c.line(tip, cy, end, cy + h / 2.0 - sw / 2.0, sw, white);
    }
}

/// Room left around title ink for it to blur into.
fn blur_room(t: &Theme) -> f32 {
    t.m.dp(14.0)
}

/// The large title a page opens with, as ink that fades and blurs away
/// while the page scrolls; it sits where the page starts and scrolls with
/// it.
pub fn big_title(t: &Theme, f: &Fonts, title: &str) -> Sprite {
    let m = &t.m;
    let pad = blur_room(t);
    let w = Canvas::new(0, 0).text_width(&f.title, title, m.title_px);
    let (x, y) = (m.title_x - pad, m.title_top - pad);
    let size = ((w + pad * 2.0).ceil() as u32, (m.title_px * 1.4 + pad * 2.0).ceil() as u32);
    Sprite::capture(x, y, size.0, size.1, |c, dx, dy| {
        c.text_top(&f.title, title, m.title_x + dx, m.title_top + dy, m.title_px, Rgba::rgb(0, 0, 0), None);
    })
}

/// The page's title as the bar shows it: at the `<`'s side, where the
/// stock display page sets it.
pub fn bar_title(t: &Theme, f: &Fonts, title: &str) -> Sprite {
    let m = &t.m;
    let (px, pad) = (m.head_title_px, blur_room(t));
    let w = Canvas::new(0, 0).text_width(&f.page, title, px);
    let h = px * 1.5;
    let (x, y) = (m.head_title_x - pad, m.back_cy - h / 2.0 - pad);
    Sprite::capture(x, y, (w + pad * 2.0).ceil() as u32, (h + pad * 2.0).ceil() as u32, |c, dx, dy| {
        c.text_vc(&f.page, title, m.head_title_x + dx, m.back_cy + m.dp(1.5) + dy, px, Rgba::rgb(0, 0, 0), None);
    })
}

/// The page's title as it shows while the page is pulled down: centred, in
/// the large type, over the space the pull opens.
pub fn pull_title(t: &Theme, f: &Fonts, title: &str) -> Sprite {
    let m = &t.m;
    let pad = blur_room(t);
    let w = Canvas::new(0, 0).text_width(&f.page, title, m.title_px);
    let h = m.title_px * 1.4;
    let (x, y) = ((m.w as f32 - w) / 2.0 - pad, m.title_top - h / 2.0 - pad);
    Sprite::capture(x, y, (w + pad * 2.0).ceil() as u32, (h + pad * 2.0).ceil() as u32, |c, dx, dy| {
        c.text_center(&f.page, title, m.w as f32 / 2.0 + dx, m.title_top + m.dp(1.5) + dy, m.title_px, Rgba::rgb(0, 0, 0));
    })
}

/// Where the bar over a scrolled page ends: the status bar and the 56 dp
/// title bar under it.
pub fn bar_bottom(t: &Theme) -> f32 {
    t.m.back_cy + t.m.dp(28.0)
}

/// Strength of the bar's mask from its top (0) to 20 dp below the bar (1).
pub const BAR_MASK: [(f32, f32); 17] = [
    (0.0, 0.98),
    (0.5, 0.98),
    (0.555, 0.97),
    (0.605, 0.94),
    (0.65, 0.91),
    (0.69, 0.86),
    (0.725, 0.8),
    (0.76, 0.74),
    (0.785, 0.67),
    (0.815, 0.59),
    (0.84, 0.51),
    (0.865, 0.42),
    (0.89, 0.34),
    (0.915, 0.25),
    (0.94, 0.16),
    (0.97, 0.08),
    (1.0, 0.0),
];

/// The About page's mask, solid at its top.
pub const ABOUT_BAR_MASK: [(f32, f32); 5] = [(0.0, 1.0), (0.52, 0.98), (0.74, 0.8), (0.85, 0.5), (1.0, 0.0)];

/// The mask over the top of a scrolled page: `color`, nearly solid behind
/// the status bar and title, thinning out by 20 dp below them, with an
/// ordered dither against banding. `level` brings it in and out.
pub fn bar_mask(c: &mut Canvas, t: &Theme, stops: &[(f32, f32)], color: Rgba, level: f32) {
    mask(c, bar_bottom(t) + t.m.dp(20.0), stops, color, level, 0..0);
}

/// How far below a pinned strip the list thins out from under the mask, as
/// the stock file manager's does.
const STRIP_FADE_DP: f32 = 40.0;

/// The mask over a scrolled page with an opaque strip from `top` to
/// `bottom` held under the bar: as solid as the bar's own down to the strip,
/// then thinning out below it the way the bar's mask does. The strip's own
/// rows are left to it.
pub fn strip_mask(c: &mut Canvas, t: &Theme, color: Rgba, level: f32, top: f32, bottom: f32) {
    let h = bottom + t.m.dp(STRIP_FADE_DP);
    let s = bottom / h;
    // The bar mask from where it starts to thin, stretched over the fade.
    let (solid, _) = BAR_MASK.iter().rev().find(|&&(_, a)| a == BAR_MASK[0].1).expect("the bar mask starts solid");
    let mut stops = vec![(0.0, BAR_MASK[0].1)];
    stops.extend(BAR_MASK.iter().filter(|&&(p, _)| p >= *solid).map(|&(p, a)| (s + (p - solid) / (1.0 - solid) * (1.0 - s), a)));
    mask(c, h, &stops, color, level, top.max(0.0) as u32..bottom.max(0.0) as u32);
}

/// `color` over the top `h` pixels at the strength `stops` give from top (0)
/// to bottom (1), with an ordered dither against banding; the rows in `skip`
/// are left as they are.
fn mask(c: &mut Canvas, h: f32, stops: &[(f32, f32)], color: Rgba, level: f32, skip: std::ops::Range<u32>) {
    assert!(c.whole(), "the mask lies over a whole screen");
    for y in (0..(h.ceil() as u32).min(c.h)).filter(|y| !skip.contains(y)) {
        let f = (y as f32 + 0.5) / h;
        veil(c, y as usize, ramp(stops, f) * level, color);
    }
}

/// How far above the search pill the page starts to thin out into its own
/// colour, in dp.
const FOOT_FADE_DP: f32 = 28.0;

/// The page fading into `color` under the search pill, whose strip `dock`
/// pixels tall stands at the screen's foot: it thins from [`FOOT_FADE_DP`]
/// above the pill and is solid from the pill's foot down, so the page fades
/// the whole way through the pill rather than ending above it.
pub fn foot_mask(c: &mut Canvas, t: &Theme, color: Rgba, level: f32, dock: f32) {
    assert!(c.whole(), "the mask lies over a whole screen");
    let m = &t.m;
    let foot = c.h as f32 - dock;
    let top = (foot - m.dp(FOOT_FADE_DP)).max(0.0);
    let solid = (foot + m.dp(PILL_ABOVE_DP) + m.dp(PILL_H_DP)).max(top + 1.0);
    let band = solid - top;
    for y in top as u32..c.h {
        let f = if (y as f32) < solid { ((y as f32 + 0.5 - top) / band).clamp(0.0, 1.0) } else { 1.0 };
        // Smooth in and out, so neither end of the fade shows its edge.
        veil(c, y as usize, f * f * (3.0 - 2.0 * f) * level, color);
    }
}

/// `color` laid over the row at `y` at the strength `strength`, from 0 to 1,
/// with an ordered dither against banding.
fn veil(c: &mut Canvas, y: usize, strength: f32, color: Rgba) {
    const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    let a = strength * 255.0;
    if a <= 0.0 {
        return;
    }
    let (ink, row_len) = ([color.r as u32, color.g as u32, color.b as u32], c.w as usize * 4);
    // The dither shifts the opacity by under half a step, in a 4×4 pattern.
    // Opacities run 0 to 256 so a shift divides by them.
    let k: [u32; 4] = std::array::from_fn(|i| {
        let k = (a + BAYER[y % 4][i] as f32 / 16.0 - 0.5).clamp(0.0, 255.0).round() as u32;
        k + (k >> 7)
    });
    // Each pixel as a word, its red and blue mixed towards the ink in one
    // multiply, then its green; its alpha kept.
    let lit: [(u32, u32, u32); 4] = k.map(|k| ((ink[0] | ink[2] << 16) * k + 0x0080_0080, ink[1] * k + 0x80, 256 - k));
    let start = y * row_len;
    if k[0] >= 256 {
        // A row laid over whole is the colour itself: no mixing to do.
        let whole = [color.r, color.g, color.b, color.a];
        for px in c.data[start..start + row_len].as_chunks_mut::<4>().0 {
            *px = whole;
        }
        return;
    }
    for quad in c.data[start..start + row_len].as_chunks_mut::<16>().0 {
        for (px, &(lit_rb, lit_g, keep)) in quad.as_chunks_mut::<4>().0.iter_mut().zip(&lit) {
            let v = u32::from_le_bytes(*px);
            let rb = ((lit_rb + (v & 0x00ff_00ff) * keep) >> 8) & 0x00ff_00ff;
            let g = ((lit_g + ((v >> 8) & 0xff) * keep) >> 8) & 0xff;
            *px = (rb | (g << 8) | (v & 0xff00_0000)).to_le_bytes();
        }
    }
}

/// The piecewise-linear value of `stops` at `f`.
fn ramp(stops: &[(f32, f32)], f: f32) -> f32 {
    let (first, last) = (stops[0], stops[stops.len() - 1]);
    if f <= first.0 {
        return first.1;
    }
    if f >= last.0 {
        return last.1;
    }
    let i = stops.iter().position(|s| s.0 > f).expect("f lies inside the stops");
    let ((p0, a0), (p1, a1)) = (stops[i - 1], stops[i]);
    a0 + (a1 - a0) * (f - p0) / (p1 - p0)
}

/// The centre and radius of the round chip behind `<`.
pub fn back_disc(t: &Theme) -> (f32, f32, f32) {
    let m = &t.m;
    (m.back_x + m.back_w / 2.0 + m.dp(1.55), m.back_cy, m.dp(21.7))
}

/// The round chip behind `<` while the bar shows: a pale disc with a
/// bright rim and a faint shadow. Drawn once per theme on its own canvas,
/// returned with where that canvas's top-left corner goes.
pub fn back_chip(t: &Theme) -> (Canvas, i32, i32) {
    chip(t, back_disc(t))
}

/// Such a chip about the disc centred at (`cx`, `cy`) of radius `r`.
fn chip(t: &Theme, (cx, cy, r): (f32, f32, f32)) -> (Canvas, i32, i32) {
    let m = &t.m;
    let (fill, rim) = if t.dark { (Rgba::rgb(38, 38, 38), Rgba::rgb(62, 62, 62)) } else { (Rgba::rgb(248, 248, 248), Rgba::rgb(255, 255, 255)) };
    let spread = m.dp(7.0);
    let reach = r + spread;
    let (x0, y0) = ((cx - reach).floor() as i32 - 1, (cy - reach).floor() as i32 - 1);
    let size = (reach * 2.0).ceil() as u32 + 3;
    let mut c = Canvas::new(size, size);
    let (cx, cy) = (cx - x0 as f32, cy - y0 as f32);
    for py in 0..size as i32 {
        for px in 0..size as i32 {
            let d = (px as f32 + 0.5 - cx).hypot(py as f32 + 0.5 - cy) - r;
            if d > 0.0 && d < spread {
                let k = 1.0 - d / spread;
                c.blend(px, py, Rgba::rgb(0, 0, 0), 0.04 * k * k);
            }
        }
    }
    c.fill_circle(cx, cy, r, fill);
    let rim_w = m.dp(0.8);
    c.stroke_circle(cx, cy, r - rim_w / 2.0, rim_w, rim);
    (c, x0, y0)
}

/// A short message in a dark capsule above the bottom edge.
pub fn toast(c: &mut Canvas, t: &Theme, f: &Fonts, text: &str) {
    toast_in(c, t, f, text, 235);
}

/// A toast the page shows through: black, but barely there.
pub fn toast_soft(c: &mut Canvas, t: &Theme, f: &Fonts, text: &str) {
    toast_in(c, t, f, text, 150);
}

fn toast_in(c: &mut Canvas, t: &Theme, f: &Fonts, text: &str, alpha: u8) {
    let m = &t.m;
    let px = m.dp(TOAST_PX_DP);
    let w = c.text_width(&f.heading, text, px) + m.dp(40.0);
    let h = m.dp(44.0);
    let (x, y) = ((m.w as f32 - w) / 2.0, m.h as f32 - m.dp(120.0));
    c.fill_round_rect(x, y, w, h, h / 2.0, Rgba::rgb(30, 30, 30).with_alpha(alpha));
    c.text_center(&f.heading, text, m.w as f32 / 2.0, y + h / 2.0, px, Rgba::rgb(255, 255, 255));
}

/// The home page's search bar in `r`, at `level` of its strength, without
/// its icon and words: those are laid over it from [`search_words`].
pub fn search_bar(c: &mut Canvas, t: &Theme, r: Rect, level: f32) {
    let ink = t.pal.search;
    c.fill_round_rect(r.x, r.y, r.w, r.h, r.h / 2.0, ink.with_alpha((ink.a as f32 * level).round() as u8));
}

/// The icon and words of the home page's search bar standing at `bar`, on
/// their own to lay over it, the layer's top-left corner at `bar`'s taken
/// down to whole pixels.
pub fn search_words(t: &Theme, f: &Fonts, bar: Rect, placeholder: &str) -> Canvas {
    let m = &t.m;
    let (left, top) = (bar.x.floor(), bar.y.floor());
    let mut c = Canvas::new((bar.x + bar.w - left).ceil() as u32, (bar.y + bar.h - top).ceil() as u32);
    let (x, cy) = (bar.x - left, bar.y - top + bar.h / 2.0);
    let (icx, icy, sw) = (x + m.dp(22.3), cy - m.dp(2.0), m.dp(1.45));
    let ring = m.dp(6.6);
    c.stroke_circle(icx, icy, ring, sw, t.pal.search_icon);
    let k = ring * std::f32::consts::FRAC_1_SQRT_2;
    c.line(icx + k, icy + k, icx + m.dp(9.9), icy + m.dp(10.0), sw, t.pal.search_icon);
    // The placeholder is set at the row-title size and weight, in grey.
    c.text_vc(&f.heading, placeholder, x + m.search_text_inset, cy, m.row_title_px, t.pal.placeholder, None);
    c
}

// The home page's search pill, as One UI 9 keeps it at the foot of its
// settings: how tall it stands, how far above and below the screen's foot
// it stands, and the share of the width it takes.
const PILL_H_DP: f32 = 52.0;
/// The stock search bar's magnifier, sec_ic_ab_search_mtrl: a ring and its
/// handle, cut out of one another, in a 72-unit box.
const SEARCH_MAGNIFIER: &str = "M14.3629,31.2345C14.3629,21.9285 21.9319,14.3625 31.2379,14.3625C40.5439,14.3625 48.1129,21.9285 48.1129,31.2345\
     C48.1129,40.5405 40.5439,48.1125 31.2379,48.1125C21.9319,48.1125 14.3629,40.5405 14.3629,31.2345\
     M61.4779,58.2975L47.8519,44.6685C50.8249,40.9935 52.6129,36.3195 52.6129,31.2345C52.6129,19.4475 43.0249,9.8625 31.2379,9.8625\
     C19.4509,9.8625 9.8629,19.4475 9.8629,31.2345C9.8629,43.0215 19.4509,52.6125 31.2379,52.6125C36.3199,52.6125 40.9969,50.8215 44.6689,47.8485\
     L58.2979,61.4775C58.7359,61.9185 59.3119,62.1375 59.8879,62.1375C60.4639,62.1375 61.0399,61.9185 61.4779,61.4775\
     C62.3569,60.5985 62.3569,59.1735 61.4779,58.2975";
const PILL_ABOVE_DP: f32 = 10.0;
const PILL_BELOW_DP: f32 = 26.0;
const PILL_SHARE: f32 = 0.674;

/// The largest size, from `px` down to `floor`, at which `text` in `face`
/// fits across `room`.
fn fit_px(face: &crate::font::Face, text: &str, px: f32, room: f32, floor: f32) -> f32 {
    let probe = Canvas::new(1, 1);
    let mut px = px;
    while px > floor && probe.text_width(face, text, px) > room {
        px = (px - 0.25).max(floor);
    }
    px
}

/// The home page's search pill as One UI 9 keeps it at the foot of its
/// settings: the strip the page draws at its foot, and the pill's place in
/// it, which answers a tap.
pub fn search_pill(t: &Theme, f: &Fonts, hint: &str) -> (Canvas, Rect) {
    let m = &t.m;
    let w = m.w as f32;
    let h = m.dp(PILL_H_DP) + m.dp(PILL_ABOVE_DP) + m.dp(PILL_BELOW_DP);
    let mut c = Canvas::new(m.w, h.ceil() as u32);
    c.clear(Rgba { r: 0, g: 0, b: 0, a: 0 });
    let r = Rect::new((w - w * PILL_SHARE) / 2.0, m.dp(PILL_ABOVE_DP), w * PILL_SHARE, m.dp(PILL_H_DP));
    // Lifted off the page by a shadow as One UI 9's is: a soft one below
    // it, fading out over fifteen dp — measured off the stock bar — and a
    // hairline of its own edge, nothing around the top or the sides.
    for (reach, alpha) in [(11.0, 2u8), (9.0, 2), (7.5, 2), (6.0, 2), (4.5, 3), (3.0, 3), (2.0, 4), (1.2, 4)] {
        let g = m.dp(reach);
        let h2 = r.h + g * 2.0;
        c.fill_round_rect(r.x - g, r.y - g + g * 1.2, r.w + g * 2.0, h2, h2 / 2.0, Rgba { r: 0, g: 0, b: 0, a: alpha });
    }
    c.fill_round_rect(r.x, r.y, r.w, r.h, r.h / 2.0, t.pal.pill);
    c.stroke_round_rect(r.x, r.y, r.w, r.h, r.h / 2.0, 1.0, Rgba { r: 0, g: 0, b: 0, a: 15 });
    let cy = r.y + r.h / 2.0;
    // The magnifier as the stock search bar draws it, sec_ic_ab_search_mtrl
    // in its own 24 dp box, 16 dp in from the pill's left.
    let icon = m.dp(24.0);
    icons::fill_path_even_odd(&mut c, SEARCH_MAGNIFIER, (72.0, 72.0), r.x + m.dp(16.0), cy - icon / 2.0, icon, icon, t.pal.search_icon, 1.0);
    // What it searches under, at the stock's 17 dp and weight, 46 dp in —
    // brought down when the language needs more room than the pill has,
    // so the whole line stays inside it.
    let px = fit_px(&f.page, hint, m.dp(17.0), r.w - m.dp(46.0) - m.dp(16.0), m.dp(11.0));
    c.text_vc(&f.page, hint, r.x + m.dp(46.0), cy, px, t.pal.search_hint, None);
    (c, r)
}

/// What a search field shows and where its parts landed.
pub struct SearchField {
    pub field: Rect,
    /// The clear button, while there is text to clear.
    pub clear: Option<Rect>,
    pub caret: Caret,
}

/// A text field's cursor: the stretch of the field it stands in, drawn
/// again with it, and where that stretch goes. The field itself is drawn
/// without it, so the cursor blinks as this is laid over the field or not.
pub struct Caret {
    pub art: Canvas,
    pub x: i32,
    pub y: i32,
}

/// How wide a text cursor is and how round its ends are, in dp.
const CARET_W_DP: f32 = 2.0;
/// How many em tall the stock search field's cursor stands, from its
/// ascent to its descent (69 px at 16.9 dp on the S20+).
const CURSOR_EM: f32 = 1.36;
const CARET_RADIUS_DP: f32 = 0.35;

/// The search page, as the stock one lays it out: how far down its field
/// stands, and the round button beside it that leaves the search, its
/// distance from the screen's edge and from the field, and its cross.
const SEARCH_TOP_DP: f32 = 51.7;
const CANCEL_RIGHT_DP: f32 = 14.0;
const CANCEL_GAP_DP: f32 = 10.0;
const CANCEL_ARM_DP: f32 = 8.0;
const CANCEL_STROKE_DP: f32 = 1.8;

/// Where the search page puts its field and the button that leaves the
/// search.
pub fn search_layout(t: &Theme) -> (Rect, Rect) {
    let m = &t.m;
    let (top, d) = (m.dp(SEARCH_TOP_DP), m.search_h);
    let cancel = Rect::new(m.w as f32 - m.dp(CANCEL_RIGHT_DP) - d, top, d, d);
    (Rect::new(m.margin, top, cancel.x - m.dp(CANCEL_GAP_DP) - m.margin, d), cancel)
}

/// The round button that leaves the search, in `r`.
pub fn cancel_button(c: &mut Canvas, t: &Theme, r: Rect) {
    draw_disc(c, r, t.pal.search);
    draw_cross(c, t, r, t.pal.text);
}

/// How strongly `<` and the cross of the search page's round button show
/// while held down, sampled from the stock settings: black at 61% and at
/// 66% in the light theme.
const BACK_HELD_ALPHA: u8 = 156;
const CANCEL_HELD_ALPHA: u8 = 168;

/// The `<` held down: a disc darkening what is behind it, and the `<`
/// lighter on it. The see-through `<` is inked once where its strokes
/// meet, as one shape.
pub fn back_held(c: &mut Canvas, t: &Theme) {
    let (cx, cy, r) = back_disc(t);
    c.fill_circle(cx, cy, r, t.pal.button_press);
    let side = (r * 2.0).ceil() as u32 + 2;
    let arrow = Sprite::capture(cx - r - 1.0, cy - r - 1.0, side, side, |c, dx, dy| arrow_at(c, t, dx, dy, Rgba::rgb(0, 0, 0)));
    arrow.draw(c, 0.0, 0.0, t.pal.text, BACK_HELD_ALPHA as f32 / 255.0);
}

/// What the round button at the right end of the bar shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    /// A prompt and a cursor: a terminal.
    Terminal,
    /// A tick: keep what was done.
    Done,
}

/// The centre and radius of the round button at the right end of the bar,
/// the `<` chip mirrored.
pub fn button_disc(t: &Theme) -> (f32, f32, f32) {
    let (cx, cy, r) = back_disc(t);
    (t.m.w as f32 - cx, cy, r)
}

/// The area that answers a tap on that button, the `<` control's mirrored.
pub fn button_rect(t: &Theme) -> Rect {
    let b = back_rect(t);
    Rect::new(t.m.w as f32 - b.x - b.w, b.y, b.w, b.h)
}

/// The chip behind that button, as the one behind `<`.
pub fn button_chip(t: &Theme) -> (Canvas, i32, i32) {
    chip(t, button_disc(t))
}

/// The button's glyph, in strokes as heavy as the `<`'s.
pub fn button_glyph(c: &mut Canvas, t: &Theme, glyph: Glyph, color: Rgba) {
    glyph_at(c, t, glyph, 0.0, 0.0, color);
}

/// The glyph moved by (`dx`, `dy`), its strokes spanning the same box about
/// the disc's centre either way.
fn glyph_at(c: &mut Canvas, t: &Theme, glyph: Glyph, dx: f32, dy: f32, color: Rgba) {
    let m = &t.m;
    let (cx, cy, _) = button_disc(t);
    let (cx, cy, sw) = (cx + dx, cy + dy, m.back_stroke);
    let at = |x: f32, y: f32| (cx + m.dp(x), cy + m.dp(y));
    let mut stroke = |(x0, y0): (f32, f32), (x1, y1): (f32, f32)| c.line(x0, y0, x1, y1, sw, color);
    match glyph {
        Glyph::Terminal => {
            stroke(at(-8.0, -6.0), at(-2.0, 0.0));
            stroke(at(-2.0, 0.0), at(-8.0, 6.0));
            stroke(at(1.0, 6.0), at(8.0, 6.0));
        }
        Glyph::Done => {
            stroke(at(-8.0, 0.0), at(-2.5, 5.5));
            stroke(at(-2.5, 5.5), at(8.0, -5.5));
        }
    }
}

/// That button held down, as `<` is: its disc darkening what is behind it,
/// and its glyph lighter on it, inked once where its strokes meet.
pub fn button_held(c: &mut Canvas, t: &Theme, glyph: Glyph) {
    let (cx, cy, r) = button_disc(t);
    c.fill_circle(cx, cy, r, t.pal.button_press);
    let side = (r * 2.0).ceil() as u32 + 2;
    let art = Sprite::capture(cx - r - 1.0, cy - r - 1.0, side, side, |c, dx, dy| glyph_at(c, t, glyph, dx, dy, Rgba::rgb(0, 0, 0)));
    art.draw(c, 0.0, 0.0, t.pal.text, BACK_HELD_ALPHA as f32 / 255.0);
}

/// The round button that leaves the search held down, in `r`: its disc
/// darker and its cross lighter, inked once where its strokes cross.
pub fn cancel_held(c: &mut Canvas, t: &Theme, r: Rect) {
    draw_disc(c, r, over(t.pal.button_press, t.pal.search));
    let cross = Sprite::capture(r.x, r.y, r.w.ceil() as u32 + 1, r.h.ceil() as u32 + 1, |c, dx, dy| {
        draw_cross(c, t, Rect::new(r.x + dx, r.y + dy, r.w, r.h), Rgba::rgb(0, 0, 0))
    });
    cross.draw(c, 0.0, 0.0, t.pal.text, CANCEL_HELD_ALPHA as f32 / 255.0);
}

/// The home page's search bar held down, in `r`: darker, its words and
/// icon with it.
pub fn search_bar_held(c: &mut Canvas, t: &Theme, r: Rect) {
    c.fill_round_rect(r.x, r.y, r.w, r.h, r.h / 2.0, t.pal.button_press);
}

fn draw_disc(c: &mut Canvas, r: Rect, color: Rgba) {
    let (cx, cy) = r.centre();
    c.fill_circle(cx, cy, r.w / 2.0, color);
}

fn draw_cross(c: &mut Canvas, t: &Theme, r: Rect, color: Rgba) {
    let m = &t.m;
    let ((cx, cy), arm, stroke) = (r.centre(), m.dp(CANCEL_ARM_DP), m.dp(CANCEL_STROKE_DP));
    c.line(cx - arm, cy - arm, cx + arm, cy + arm, stroke, color);
    c.line(cx - arm, cy + arm, cx + arm, cy - arm, stroke, color);
}

/// The button that leaves the search, where the search page puts it, as
/// ink that fades and blurs in and out: its disc and its cross, to lay in
/// their colours.
pub fn cancel_art(t: &Theme) -> (Sprite, Sprite) {
    let (_, r) = search_layout(t);
    let pad = blur_room(t);
    let (x, y, side) = (r.x - pad, r.y - pad, (r.w + pad * 2.0).ceil() as u32);
    let ink = Rgba::rgb(0, 0, 0);
    let disc = Sprite::capture(x, y, side, side, |c, dx, dy| draw_disc(c, Rect::new(r.x + dx, r.y + dy, r.w, r.h), ink));
    let cross = Sprite::capture(x, y, side, side, |c, dx, dy| draw_cross(c, t, Rect::new(r.x + dx, r.y + dy, r.w, r.h), ink));
    (disc, cross)
}

/// The search field with nothing typed in it, filling `r`: the home page's
/// bar as it moves to where the search page has its field.
pub fn search_capsule(c: &mut Canvas, t: &Theme, f: &Fonts, r: Rect, placeholder: &str) {
    draw_search_field(c, t, f, r.x, r.w, r.y + r.h / 2.0, "", placeholder, false);
}

/// The search bar opened for typing, from `x` across `w` and centred on
/// `cy`: the text typed so far, or the placeholder, a button that clears
/// the text, and the cursor where the typing goes.
#[allow(clippy::too_many_arguments)]
pub fn search_field(c: &mut Canvas, t: &Theme, f: &Fonts, x: f32, w: f32, cy: f32, text: &str, placeholder: &str) -> SearchField {
    let (field, clear, at) = draw_search_field(c, t, f, x, w, cy, text, placeholder, false);
    let caret = caret_over(at, |art, dx, dy| {
        draw_search_field(art, t, f, x - dx, w, cy - dy, text, placeholder, true);
    });
    SearchField { field, clear, caret }
}

/// Draw the search field, with its cursor if `caret`; returns where the
/// field, its clear button and the cursor are.
#[allow(clippy::too_many_arguments)]
fn draw_search_field(
    c: &mut Canvas,
    t: &Theme,
    f: &Fonts,
    x: f32,
    w: f32,
    cy: f32,
    text: &str,
    placeholder: &str,
    caret: bool,
) -> (Rect, Option<Rect>, Rect) {
    let m = &t.m;
    let h = m.search_h;
    let y = cy - h / 2.0;
    c.fill_round_rect(x, y, w, h, h / 2.0, t.pal.search);
    let (icx, icy, sw) = (x + m.dp(22.3), cy - m.dp(2.0), m.dp(1.45));
    let ring = m.dp(6.6);
    c.stroke_circle(icx, icy, ring, sw, t.pal.search_icon);
    let k = ring * std::f32::consts::FRAC_1_SQRT_2;
    c.line(icx + k, icy + k, icx + m.dp(9.9), icy + m.dp(10.0), sw, t.pal.search_icon);
    let tx = x + m.search_text_inset;
    let clear_d = m.dp(18.0);
    let room = w - m.search_text_inset - clear_d - m.dp(24.0);
    let px = m.row_title_px;
    // A long query shows its end, where the typing is.
    let mut shown = text;
    while c.text_width(&f.heading, shown, px) > room {
        let mut chars = shown.chars();
        chars.next();
        shown = chars.as_str();
    }
    // The text goes over the cursor, as the stock field draws them.
    let at = cursor(t, f, tx + c.text_width(&f.heading, shown, px), cy, px);
    if caret {
        c.fill_round_rect(at.x, at.y, at.w, at.h, m.dp(CARET_RADIUS_DP), t.pal.accent);
    }
    if text.is_empty() {
        let pp = fit_px(&f.heading, placeholder, px, room, m.dp(11.0));
        c.text_vc(&f.heading, placeholder, tx, cy, pp, t.pal.placeholder, None);
    } else {
        c.text_vc(&f.heading, shown, tx, cy, px, t.pal.text, None);
    }
    let clear = (!text.is_empty()).then(|| {
        let (ccx, r) = (x + w - m.dp(12.0) - clear_d / 2.0, clear_d / 2.0);
        c.fill_circle(ccx, cy, r, t.pal.search_icon);
        let s = r * 0.42;
        c.line(ccx - s, cy - s, ccx + s, cy + s, m.dp(1.6), t.pal.search);
        c.line(ccx - s, cy + s, ccx + s, cy - s, m.dp(1.6), t.pal.search);
        Rect::new(ccx - h / 2.0, y, h, h)
    });
    (Rect::new(x, y, w, h), clear, at)
}

/// Where a cursor stands, with its left edge on `x`, in text of `px`
/// whose ink is centred on `cy`: as tall as the face's line, from its
/// ascent to its descent, as the stock text fields draw it.
fn cursor(t: &Theme, f: &Fonts, x: f32, cy: f32, px: f32) -> Rect {
    let (ink_top, ink_bottom) = f.heading.ink(px);
    let base = cy - (ink_top + ink_bottom) / 2.0;
    // The stock field's cursor stands 1.36 em tall, from the face's ascent
    // to its descent; a face whose line box is taller is set to that
    // height, so the cursor stays the stock's whatever the face.
    let (top, bottom) = f.heading.line(px);
    let k = px * CURSOR_EM / (bottom - top);
    let (top, bottom) = (top * k, bottom * k);
    Rect::new(x, base + top, t.m.dp(CARET_W_DP), bottom - top)
}

/// A text cursor with its left edge on `x`, from `top` to `bottom`.
pub fn caret_rect(t: &Theme, x: f32, top: f32, bottom: f32) -> Rect {
    Rect::new(x, top, t.m.dp(CARET_W_DP), bottom - top)
}

/// Draw a text cursor in `at`.
pub fn draw_caret(c: &mut Canvas, t: &Theme, at: Rect) {
    c.fill_round_rect(at.x, at.y, at.w, at.h, t.m.dp(CARET_RADIUS_DP), t.pal.accent);
}

/// The stretch of a field round the cursor at `at`, drawn by `draw` into a
/// canvas of its own; `draw` gets how far that canvas's corner is from
/// the field's.
pub fn caret_over(at: Rect, draw: impl FnOnce(&mut Canvas, f32, f32)) -> Caret {
    let (x, y) = (at.x.floor() as i32 - 1, at.y.floor() as i32 - 1);
    let mut art = Canvas::new(at.w.ceil() as u32 + 3, at.h.ceil() as u32 + 3);
    draw(&mut art, x as f32, y as f32);
    Caret { art, x, y }
}

/// Section caption between two cards. `prev_bottom` is the bottom of the card
/// above (or the content top for the first section). Returns the next card top.
pub fn section(c: &mut Canvas, t: &Theme, f: &Fonts, prev_bottom: f32, label: &str) -> f32 {
    let m = &t.m;
    let _ = (c, f, label);
    // One UI 9 keeps no caption over its cards: one card follows another
    // with the room between cards, and nothing over it.
    prev_bottom + m.card_gap
}

/// First section on a page, directly under the content top.
pub fn section_first(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, label: &str) -> f32 {
    section(c, t, f, top, label)
}

/// Grey explanatory text below a card, wrapped to the content width.
pub fn footnote(c: &mut Canvas, t: &Theme, f: &Fonts, y: f32, text: &str) -> f32 {
    footnote_in(c, t, f, y, text, t.pal.value)
}

/// [`footnote`] in `ink`.
pub fn footnote_in(c: &mut Canvas, t: &Theme, f: &Fonts, y: f32, text: &str, ink: Rgba) -> f32 {
    let m = &t.m;
    let x = m.title_x + m.dp(0.9);
    let max_w = m.w as f32 - x - m.title_x;
    let lines = wrap(c, &f.body, text, m.note_px, max_w);
    let mut top = y + m.dp(10.0);
    for line in &lines {
        c.text_top(&f.body, line, x, top, m.note_px, ink, None);
        top += m.sub_pitch;
    }
    top
}

/// Body text set on the page itself, as a licence or notice reads,
/// wrapped to the content width; a blank line starts a new paragraph.
/// Returns where the text ends.
pub fn paragraph(c: &mut Canvas, t: &Theme, f: &Fonts, y: f32, text: &str) -> f32 {
    let m = &t.m;
    let x = m.title_x + m.dp(0.9);
    let max_w = m.w as f32 - x - m.title_x;
    let mut top = y + m.dp(12.0);
    for (k, para) in text.split("\n\n").enumerate() {
        if k > 0 {
            top += m.dp(12.0);
        }
        let lines: Vec<String> = para.lines().flat_map(|l| wrap(c, &f.body, l, m.note_px, max_w)).collect();
        for line in &lines {
            c.text_top(&f.body, line, x, top, m.note_px, t.pal.info, None);
            top += m.sub_pitch;
        }
    }
    top
}

/// A bar held at the bottom of the screen on the page colour `bg`, with
/// buttons side by side, the last in the accent colour, and room under
/// them for the gesture area. Returns the bar and where each button is on
/// it.
pub fn dock_bar(t: &Theme, f: &Fonts, bg: Rgba, labels: &[&str]) -> (Canvas, Vec<Rect>) {
    let m = &t.m;
    let (h, pad, gap) = (m.dp(48.0), m.dp(12.0), m.dp(12.0));
    let mut c = Canvas::new(m.w, (pad + h + m.dp(KEYBOARD_BOTTOM_DP)).ceil() as u32);
    c.clear(bg);
    let n = labels.len() as f32;
    let w = (m.w as f32 - m.margin * 2.0 - gap * (n - 1.0)) / n;
    let mut rects = Vec::new();
    for (k, label) in labels.iter().enumerate() {
        let x = m.margin + k as f32 * (w + gap);
        let (fill, ink) = if k + 1 == labels.len() { (t.pal.accent, Rgba::rgb(255, 255, 255)) } else { (t.pal.search, t.pal.text) };
        c.fill_round_rect(x, pad, w, h, h / 2.0, fill);
        c.text_center(&f.heading, label, x + w / 2.0, pad + h / 2.0, m.row_title_px, ink);
        rects.push(Rect::new(x, pad, w, h));
    }
    (c, rects)
}

/// A card holding text being typed, with the cursor after it; text too long
/// for the card shows its end, where the cursor is. Returns where the card
/// ends, and the cursor.
pub fn text_field(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, text: &str) -> (f32, Caret) {
    let at = draw_text_field(c, t, f, t.m.margin, top, text, false);
    let caret = caret_over(at, |art, dx, dy| {
        draw_text_field(art, t, f, t.m.margin - dx, top - dy, text, true);
    });
    (top + t.m.dp(56.0), caret)
}

/// Draw the text field's card from `x0`, `top`, with its cursor if
/// `caret`; returns where the cursor is.
fn draw_text_field(c: &mut Canvas, t: &Theme, f: &Fonts, x0: f32, top: f32, text: &str, caret: bool) -> Rect {
    let m = &t.m;
    let (w, h) = (m.w as f32 - m.margin * 2.0, m.dp(56.0));
    c.fill_round_rect(x0, top, w, h, m.card_radius, t.pal.card);
    let (x, room) = (x0 + m.inner, w - m.inner * 2.0 - m.dp(4.0));
    let px = m.row_title_px;
    let mut shown = text;
    while c.text_width(&f.heading, shown, px) > room {
        let mut rest = shown.chars();
        rest.next();
        shown = rest.as_str();
    }
    let at = cursor(t, f, x + c.text_width(&f.heading, shown, px), top + h / 2.0, px);
    if caret {
        c.fill_round_rect(at.x, at.y, at.w, at.h, m.dp(CARET_RADIUS_DP), t.pal.accent);
    }
    c.text_vc(&f.heading, shown, x, top + h / 2.0, px, t.pal.text, None);
    at
}

/// A full-width button in the accent colour, for a page's one action that
/// destroys nothing. Returns its rect.
pub fn button(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, label: &str) -> Rect {
    let m = &t.m;
    let (x, w, h) = (m.margin, m.w as f32 - m.margin * 2.0, m.dp(48.0));
    c.fill_round_rect(x, top, w, h, h / 2.0, t.pal.accent);
    c.text_center(&f.heading, label, x + w / 2.0, top + h / 2.0, m.row_title_px, Rgba::rgb(255, 255, 255));
    Rect::new(x, top, w, h)
}

#[derive(Clone, Copy)]
pub enum Trail<'a> {
    None,
    Value(&'a str),
    /// Right-aligned grey text (read-only information).
    Text(&'a str),
    Switch(bool),
    /// A switch the row does not share its tap with: the row opens what it
    /// names and the switch alone sets it, with a hairline between them as
    /// One UI 9's WLAN row has.
    Split(bool),
    Badge(&'a str),
    Check(bool),
    /// A WLAN network's padlock, where joining it takes a password, and the
    /// round button that opens its details.
    Network { locked: bool },
    /// The value chosen, and the arrows up and down that say the row opens
    /// a list of choices.
    Choice(&'a str),
}

#[derive(Clone, Copy)]
pub struct Row<'a> {
    pub icon: Option<(Rgba, Icon)>,
    /// A WLAN fan before the title in place of an icon, lit to this many
    /// arcs of three.
    pub fan: Option<u8>,
    pub title: &'a str,
    /// A word in an outline after the title, such as a network's bands.
    pub tag: Option<&'a str>,
    pub sub: Option<&'a str>,
    /// The size the words under the title are set in, where the row is not
    /// told by the page's own: what the row says of itself in passing is
    /// set smaller than what the page puts under every row.
    pub sub_px: Option<f32>,
    /// The colour the words under the title stand in, where the row is
    /// not told by the page's own.
    pub sub_tint: Option<Rgba>,
    pub trail: Trail<'a>,
    pub tint: Option<Rgba>,
    /// The row cannot be worked just now: its words stand faint and its
    /// switch grey.
    pub off: bool,
}

impl<'a> Row<'a> {
    pub fn new(title: &'a str) -> Self {
        Row { icon: None, fan: None, title, tag: None, sub: None, sub_px: None, sub_tint: None, trail: Trail::None, tint: None, off: false }
    }
    pub fn icon(mut self, color: Rgba, icon: Icon) -> Self {
        self.icon = Some((color, icon));
        self
    }
    pub fn fan(mut self, level: u8) -> Self {
        self.fan = Some(level);
        self
    }
    pub fn tag(mut self, tag: &'a str) -> Self {
        self.tag = Some(tag);
        self
    }
    pub fn subtitle(mut self, sub: &'a str) -> Self {
        self.sub = Some(sub);
        self
    }
    /// The words under the title set in `px`, smaller than the page's own.
    pub fn sub_small(mut self, px: f32) -> Self {
        self.sub_px = Some(px);
        self
    }
    /// The words under the title in `color`, as One UI 9 tells a chosen
    /// value in blue.
    pub fn sub_tint(mut self, color: Rgba) -> Self {
        self.sub_tint = Some(color);
        self
    }
    pub fn trail(mut self, trail: Trail<'a>) -> Self {
        self.trail = trail;
        self
    }
    /// A row that cannot be worked just now: faint words, a grey switch.
    pub fn off(mut self) -> Self {
        self.off = true;
        self
    }
    pub fn tint(mut self, color: Rgba) -> Self {
        self.tint = Some(color);
        self
    }
}

struct Layout {
    text_x: f32,
    text_max: f32,
    sub_lines: Vec<String>,
    h: f32,
}

fn layout(c: &Canvas, t: &Theme, f: &Fonts, r: &Row) -> Layout {
    let m = &t.m;
    let card_w = m.w as f32 - m.margin * 2.0;
    let text_x = match (r.fan, r.icon) {
        (Some(_), _) => m.dp(FAN_TEXT_X),
        (None, Some(_)) => m.icon_inset + m.icon + m.icon_gap,
        (None, None) => m.inner,
    };
    let trail_w = match r.trail {
        Trail::None => m.inner,
        Trail::Value(s) => m.inner + c.text_width(&f.value, s, m.sub_px),
        Trail::Text(s) => m.inner + m.value_gap + c.text_width(&f.value, s, m.sub_px),
        Trail::Switch(_) => m.inner + m.switch_w + m.value_gap,
        Trail::Split(_) => m.inner + m.switch_w + m.value_gap + m.dp(SPLIT_LINE_GAP) + m.dp(SPLIT_LINE_W),
        Trail::Badge(_) => m.inner + m.badge_w + m.value_gap,
        Trail::Check(_) => m.inner + m.dp(24.0) + m.value_gap,
        Trail::Network { locked } => {
            m.inner + m.dp(ROUND_D) + m.value_gap + if locked { m.dp(LOCK_GAP + LOCK_W) } else { 0.0 }
        }
        Trail::Choice(s) => m.dp(UPDOWN_RIGHT + UPDOWN_W + UPDOWN_VALUE_GAP) + m.value_gap + c.text_width(&f.value, s, m.sub_px),
    };
    let text_max = card_w - text_x - trail_w;
    let sub_px = r.sub_px.unwrap_or(m.sub_px);
    let sub_lines = r.sub.map(|s| wrap(c, &f.sub, s, sub_px, text_max)).unwrap_or_default();
    let h = if sub_lines.is_empty() {
        if r.fan.is_some() {
            m.dp(FAN_ROW_H)
        } else {
            m.row_h
        }
    } else {
        let (tt, tb) = f.heading.ink(m.row_title_px);
        let (st, sb) = f.sub.ink(sub_px);
        let block = (tb - tt) + m.sub_gap + (sub_lines.len() as f32 - 1.0) * m.sub_pitch + (sb - st);
        (block + m.row_pad_v * 2.0).max(m.row_h)
    };
    Layout { text_x, text_max, sub_lines, h }
}

fn draw_row(c: &mut Canvas, t: &Theme, f: &Fonts, r: &Row, lay: &Layout, top: f32, tone: &Tone) {
    let m = &t.m;
    let card_x = m.margin;
    let right = m.w as f32 - m.margin;
    let cy = top + lay.h / 2.0;
    if let Some((color, icon)) = r.icon {
        icons::tile(c, t, card_x + m.icon_inset, cy - m.icon / 2.0, color, icon);
    }
    if let Some(level) = r.fan {
        wlan_fan(c, card_x + m.dp(FAN_CX), cy, m.dp(FAN_R), level, tone.text, tone.faint);
    }
    let tx = card_x + lay.text_x;
    let color = if r.off { tone.faint } else { r.tint.unwrap_or(tone.text) };
    // A tag takes its room from the title's.
    let tag_w = r.tag.map_or(0.0, |tag| c.text_width(&f.body, tag, m.dp(TAG_PX)) + m.dp(TAG_PAD * 2.0 + TAG_GAP));
    let title_room = (lay.text_max - tag_w).max(0.0);
    let title_max = Some(title_room);
    let (tt, tb) = f.heading.ink(m.row_title_px);
    let title_cy = if lay.sub_lines.is_empty() {
        c.text_vc(&f.heading, r.title, tx, cy, m.row_title_px, color, title_max);
        cy
    } else {
        let sub_px = r.sub_px.unwrap_or(m.sub_px);
        let (st, sb) = f.sub.ink(sub_px);
        let block = (tb - tt) + m.sub_gap + (lay.sub_lines.len() as f32 - 1.0) * m.sub_pitch + (sb - st);
        let ink_top = cy - block / 2.0;
        c.text_top(&f.heading, r.title, tx, ink_top, m.row_title_px, color, title_max);
        let mut st_top = ink_top + (tb - tt) + m.sub_gap;
        for line in &lay.sub_lines {
            c.text_top(&f.sub, line, tx, st_top, sub_px, r.sub_tint.unwrap_or(tone.sub), None);
            st_top += m.sub_pitch;
        }
        ink_top + (tb - tt) / 2.0
    };
    if let Some(tag) = r.tag {
        let title_w = c.text_width(&f.heading, r.title, m.row_title_px).min(title_room);
        let x = tx + title_w + m.dp(TAG_GAP);
        let w = c.text_width(&f.body, tag, m.dp(TAG_PX)) + m.dp(TAG_PAD * 2.0);
        let h = m.dp(TAG_H);
        let (stroke, radius) = (m.dp(TAG_STROKE), m.dp(TAG_RADIUS));
        c.fill_round_rect(x, title_cy - h / 2.0, w, h, radius, tone.value);
        c.fill_round_rect(x + stroke, title_cy - h / 2.0 + stroke, w - stroke * 2.0, h - stroke * 2.0, radius - stroke, tone.card);
        c.text_center(&f.body, tag, x + w / 2.0, title_cy, m.dp(TAG_PX), tone.value);
    }
    match r.trail {
        Trail::None => {}
        Trail::Value(s) => {
            let w = c.text_width(&f.value, s, m.sub_px);
            c.text_vc(&f.value, s, right - m.inner - w, cy, m.sub_px, tone.value, None);
        }
        Trail::Text(s) => {
            let w = c.text_width(&f.value, s, m.sub_px);
            c.text_vc(&f.value, s, right - m.inner - w, cy, m.sub_px, tone.value, None);
        }
        Trail::Switch(on) => match r.off {
            true => switch_dim(c, t, right - m.inner, cy, on),
            false => switch(c, t, right - m.inner, cy, on),
        },
        Trail::Split(on) => {
            switch(c, t, right - m.inner, cy, on);
            let x = right - m.inner - m.switch_w - m.dp(SPLIT_LINE_GAP);
            c.fill_rect(x, cy - m.dp(SPLIT_LINE_H / 2.0), m.dp(SPLIT_LINE_W).round().max(1.0), m.dp(SPLIT_LINE_H), tone.rule);
        }
        Trail::Badge(s) => {
            let (bw, bh) = (m.badge_w, m.badge_h);
            let bx = right - m.inner - bw;
            c.fill_round_rect(bx, cy - bh / 2.0, bw, bh, bh / 2.0, t.pal.badge);
            c.text_center(&f.badge, s, bx + bw / 2.0, cy, m.badge_px, t.pal.accent);
        }
        Trail::Check(on) => check_circle(c, t, right - m.inner - m.dp(12.0), cy, on),
        Trail::Network { locked } => {
            let round = round_button(t, Rect::new(card_x, top, right - card_x, lay.h));
            let (rcx, rcy, rr) = (round.x + round.w / 2.0, round.y + round.h / 2.0, round.w / 2.0);
            c.fill_circle(rcx, rcy, rr, tone.round);
            let (w, h, sw) = (m.dp(ROUND_MARK_W), m.dp(ROUND_MARK_H), m.dp(ROUND_MARK_STROKE));
            let x0 = rcx - w / 2.0 + sw / 2.0;
            let x1 = rcx + w / 2.0 - sw / 2.0;
            c.line(x0, rcy - h / 2.0 + sw / 2.0, x1, rcy, sw, tone.round_mark);
            c.line(x1, rcy, x0, rcy + h / 2.0 - sw / 2.0, sw, tone.round_mark);
            if locked {
                padlock(c, round.x - m.dp(LOCK_GAP + LOCK_W / 2.0), cy, m.dp(LOCK_H), tone.value);
            }
        }
        Trail::Choice(s) => {
            let arrows = right - m.dp(UPDOWN_RIGHT);
            updown(c, t, arrows, cy, tone.updown);
            let w = c.text_width(&f.value, s, m.sub_px);
            c.text_vc(&f.value, s, arrows - m.dp(UPDOWN_W + UPDOWN_VALUE_GAP) - w, cy, m.sub_px, tone.value, None);
        }
    }
}

// The arrows after the value of a row that opens a list of choices, as the
// stock rows draw them, in dp: their right end from the card's, how wide
// and tall each is, how far apart, their stroke, and the room before them.
const UPDOWN_RIGHT: f32 = 16.0;
const UPDOWN_W: f32 = 10.0;
const UPDOWN_H: f32 = 5.67;
const UPDOWN_GAP: f32 = 4.0;
const UPDOWN_STROKE: f32 = 1.6;
const UPDOWN_VALUE_GAP: f32 = 9.0;

/// The arrow up over the arrow down, their right end at `right`, the pair
/// centred on `cy`.
fn updown(c: &mut Canvas, t: &Theme, right: f32, cy: f32, color: Rgba) {
    let m = &t.m;
    let (w, h, gap, sw) = (m.dp(UPDOWN_W), m.dp(UPDOWN_H), m.dp(UPDOWN_GAP), m.dp(UPDOWN_STROKE));
    let (x0, mid, x1) = (right - w + sw / 2.0, right - w / 2.0, right - sw / 2.0);
    let (up, down) = (cy - gap / 2.0 - h, cy + gap / 2.0);
    let (top, foot) = (sw / 2.0, h - sw / 2.0);
    c.line(x0, up + foot, mid, up + top, sw, color);
    c.line(mid, up + top, x1, up + foot, sw, color);
    c.line(x0, down + top, mid, down + foot, sw, color);
    c.line(mid, down + foot, x1, down + top, sw, color);
}

// The stock list of choices opened from a row, in dp: how wide it is, how
// far in from the row's right end and down from its top it opens, its
// corners, the room above and below its choices, each choice's height,
// where the words start and how big they are, the tick's centre from the
// right edge and its stroke, and the deviation of the blur that makes its
// shadow.
const CHOICES_W: f32 = 286.0;
const CHOICES_RIGHT: f32 = 16.7;
const CHOICES_DROP: f32 = 15.0;
const CHOICES_RADIUS: f32 = 24.0;
const CHOICES_PAD: f32 = 8.0;
const CHOICE_H: f32 = 43.67;
const CHOICE_TEXT_X: f32 = 20.3;
const CHOICE_PX: f32 = 16.0;
const TICK_RIGHT: f32 = 31.0;
const TICK_STROKE: f32 = 2.0;
const CHOICES_SHADOW: f32 = 10.7;

/// A list of choices open over the page from `row`, as the stock one
/// opens: a card lifted off the page, its choices one under another, the
/// one `chosen` in the accent with a tick, and the one `held` darkened
/// while a finger holds it. Returns each choice's rect.
#[allow(clippy::too_many_arguments)]
pub fn choices(c: &mut Canvas, t: &Theme, f: &Fonts, row: Rect, names: &[&str], chosen: Option<usize>, held: Option<usize>) -> Vec<Rect> {
    let m = &t.m;
    let (w, item, pad, r) = (m.dp(CHOICES_W), m.dp(CHOICE_H), m.dp(CHOICES_PAD), m.dp(CHOICES_RADIUS));
    let (x, y) = (row.x + row.w - m.dp(CHOICES_RIGHT) - w, row.y + m.dp(CHOICES_DROP));
    let h = pad * 2.0 + item * names.len() as f32;
    let rects: Vec<Rect> = (0..names.len()).map(|i| Rect::new(x, y + pad + item * i as f32, w, item)).collect();
    c.shadow_round_rect(x, y, w, h, r, m.dp(CHOICES_SHADOW), t.pal.shadow);
    let (popup, darker) = (t.pal.popup, over(t.pal.row_press, t.pal.popup));
    let held = held.map(|i| rects[i]);
    c.fill_round_rect_graded(x, y, w, h, r, &|fy| match held {
        Some(b) if fy >= b.y && fy < b.y + b.h => darker,
        _ => popup,
    });
    for (i, (name, at)) in names.iter().zip(&rects).enumerate() {
        let cy = at.y + at.h / 2.0;
        let ink = if chosen == Some(i) { t.pal.accent } else { t.pal.text };
        c.text_vc(&f.heading, name, x + m.dp(CHOICE_TEXT_X), cy, m.dp(CHOICE_PX), ink, None);
        if chosen == Some(i) {
            tick(c, t, x + w - m.dp(TICK_RIGHT), cy, t.pal.accent);
        }
    }
    rects
}

/// The tick beside the choice taken, its ink centred on (`cx`, `cy`).
fn tick(c: &mut Canvas, t: &Theme, cx: f32, cy: f32, color: Rgba) {
    let m = &t.m;
    let at = |dx: f32, dy: f32| (cx + m.dp(dx), cy + m.dp(dy));
    let (a, b, z) = (at(-5.0, 0.0), at(-1.17, 4.1), at(5.27, -3.83));
    let sw = m.dp(TICK_STROKE);
    c.line(a.0, a.1, b.0, b.1, sw, color);
    c.line(b.0, b.1, z.0, z.1, sw, color);
}

/// The round button at the end of a WLAN network's row `row`, which opens
/// the network's details apart from the row.
pub fn round_button(t: &Theme, row: Rect) -> Rect {
    let d = t.m.dp(ROUND_D);
    Rect::new(row.x + row.w - t.m.inner - d, row.y + row.h / 2.0 - d / 2.0, d, d)
}

// What a WLAN network's row holds, as the stock WLAN page lays it out, in
// dp: the fan's centre from the card's edge and its reach, where the name
// starts, the tag after the name, the padlock and the round button.
const FAN_CX: f32 = 27.3;
const FAN_R: f32 = 13.5;
const FAN_TEXT_X: f32 = 54.7;
const FAN_ROW_H: f32 = 52.2;
const TAG_PX: f32 = 11.0;
const TAG_H: f32 = 13.6;
const TAG_PAD: f32 = 4.0;
const TAG_GAP: f32 = 5.0;
const TAG_STROKE: f32 = 0.7;
const TAG_RADIUS: f32 = 3.5;
const LOCK_W: f32 = 10.0;
const LOCK_H: f32 = 11.5;
const LOCK_GAP: f32 = 16.0;
const ROUND_D: f32 = 25.3;
const ROUND_MARK_W: f32 = 4.0;
const ROUND_MARK_H: f32 = 7.5;
const ROUND_MARK_STROKE: f32 = 1.7;

// The hairline between the rows of a card, as One UI 9 rules them, in dp:
// how tall it stands, and how far its ends sit in from the card's edges.
const RULE_H: f32 = 1.0;
const RULE_INSET: f32 = 15.67;

/// The hairline between two of a card's rows, across `y`.
fn rule(c: &mut Canvas, t: &Theme, y: f32, tone: &Tone) {
    let m = &t.m;
    let (l, r) = (m.margin + m.dp(RULE_INSET), m.w as f32 - m.margin - m.dp(RULE_INSET));
    let h = m.dp(RULE_H).round().max(1.0);
    c.fill_rect(l, (y - h / 2.0).round(), r - l, h, tone.rule);
}

/// A flat settings card holding `rows`.
pub fn list(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, rows: &[Row]) -> Block {
    list_toned(c, t, f, top, rows, &Tone::page(t))
}

/// [`list`] in the given colours.
pub fn list_toned(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, rows: &[Row], tone: &Tone) -> Block {
    let m = &t.m;
    let lays: Vec<Layout> = rows.iter().map(|r| layout(c, t, f, r)).collect();
    let h: f32 = lays.iter().map(|l| l.h).sum();
    let w = m.w as f32 - m.margin * 2.0;
    c.fill_round_rect(m.margin, top, w, h, m.card_radius, tone.card);
    let mut y = top;
    let mut rects = Vec::new();
    let last = rows.len().saturating_sub(1);
    for (i, (r, l)) in rows.iter().zip(&lays).enumerate() {
        draw_row(c, t, f, r, l, y, tone);
        rects.push(Rect::new(m.margin, y, w, l.h));
        y += l.h;
        if i < last {
            rule(c, t, y, tone);
        }
    }
    Block { bottom: top + h, rows: rects }
}

/// [`list`] with room under its rows for what the page draws there: the
/// card stands `room` taller than the rows it holds.
pub fn list_with_room(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, room: f32, rows: &[Row]) -> Block {
    let m = &t.m;
    let tone = Tone::page(t);
    let lays: Vec<Layout> = rows.iter().map(|r| layout(c, t, f, r)).collect();
    let h: f32 = lays.iter().map(|l| l.h).sum::<f32>() + room;
    let w = m.w as f32 - m.margin * 2.0;
    c.fill_round_rect(m.margin, top, w, h, m.card_radius, tone.card);
    let mut y = top;
    let mut rects = Vec::new();
    let last = rows.len().saturating_sub(1);
    for (i, (r, l)) in rows.iter().zip(&lays).enumerate() {
        draw_row(c, t, f, r, l, y, &tone);
        rects.push(Rect::new(m.margin, y, w, l.h));
        y += l.h;
        if i < last {
            rule(c, t, y, &tone);
        }
    }
    Block { bottom: top + h, rows: rects }
}

/// Account-style card: avatar, name and detail, then optional rows. The
/// first rect returned covers the name row.
pub fn device_card(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, title: &str, sub: &str, rows: &[Row]) -> Block {
    let m = &t.m;
    let lays: Vec<Layout> = rows.iter().map(|r| layout(c, t, f, r)).collect();
    let h = m.account_row_h + lays.iter().map(|l| l.h).sum::<f32>();
    let (card_x, right) = (m.margin, m.w as f32 - m.margin);
    c.fill_round_rect(card_x, top, right - card_x, h, m.card_radius, t.pal.card);

    let cy = top + m.account_row_h / 2.0;
    // The stock's account card is two lines of words and nothing else, its
    // left inset its own: no badge in front and no picture behind.
    let tx = card_x + m.dp(21.7);
    let (tt, tb) = f.page.ink(m.account_title_px);
    let (st, sb) = f.body.ink(m.sub_px);
    let block = (tb - tt) + m.sub_gap + (sb - st);
    let ink_top = cy - block / 2.0;
    c.text_top(&f.page, title, tx, ink_top, m.account_title_px, t.pal.text, None);
    // A subtitle longer than the card holds fades into the card before the
    // card's own edge, as One UI 9 keeps its account card's: a row says
    // what it opens by opening, with no arrow to say it.
    let sub_top = ink_top + (tb - tt) + m.sub_gap;
    c.text_top(&f.body, sub, tx, sub_top, m.sub_px, t.pal.accent, Some(right - tx));
    let width = c.text_width(&f.body, sub, m.sub_px);
    if tx + width > right - m.inner - m.icon_gap {
        let solid = right - m.inner - m.icon_gap - 8.0;
        let from = (solid - 160.0).max(tx);
        fade_right(c, from, solid, sub_top, sub_top + (sb - st), t.pal.card);
        c.fill_rect(solid, sub_top, right - solid, sb - st, t.pal.card);
    }

    let tone = Tone::page(t);
    let mut rects = vec![Rect::new(card_x, top, right - card_x, m.account_row_h)];
    let mut y = top + m.account_row_h;
    let last = rows.len().saturating_sub(1);
    for (i, (r, l)) in rows.iter().zip(&lays).enumerate() {
        draw_row(c, t, f, r, l, y, &tone);
        rects.push(Rect::new(card_x, y, right - card_x, l.h));
        y += l.h;
        if i < last {
            rule(c, t, y, &tone);
        }
    }
    Block { bottom: top + h, rows: rects }
}

pub fn switch(c: &mut Canvas, t: &Theme, right: f32, cy: f32, on: bool) {
    let m = &t.m;
    let (w, h, k) = (m.switch_w, m.switch_h, m.knob);
    let x = right - w;
    c.fill_round_rect(x, cy - h / 2.0, w, h, h / 2.0, if on { t.pal.accent } else { t.pal.switch_off });
    let kx = if on { right - h / 2.0 } else { x + h / 2.0 };
    c.fill_circle(kx, cy, k / 2.0, Rgba::rgb(255, 255, 255));
}

/// The switch of a row that cannot be worked: its track the pages' own
/// grey, wherever its knob stands.
fn switch_dim(c: &mut Canvas, t: &Theme, right: f32, cy: f32, on: bool) {
    let m = &t.m;
    let (w, h, k) = (m.switch_w, m.switch_h, m.knob);
    let x = right - w;
    c.fill_round_rect(x, cy - h / 2.0, w, h, h / 2.0, t.pal.track);
    let kx = if on { right - h / 2.0 } else { x + h / 2.0 };
    c.fill_circle(kx, cy, k / 2.0, Rgba::rgb(255, 255, 255));
}

/// The stock slider: a thin capsule track, the fill along it, and a white
/// knob ringed in the accent where the fill ends. The brightness slider's
/// track ends in the pink the extra brightness lies in.
pub fn slider(c: &mut Canvas, t: &Theme, x: f32, top: f32, w: f32, value: f32, brightness: bool) {
    let m = &t.m;
    let (h, th) = (m.slider_h, m.slider_track);
    let track_top = top + (h - th) / 2.0;
    c.fill_round_rect(x, track_top, w, th, th / 2.0, t.pal.track);
    if brightness {
        let hint = m.slider_hint.min(w);
        let hint_x = x + w - hint;
        // The pink meets the grey straight across: a round capsule reaches
        // half its cap left of the mark, and the grey squares that cap off.
        c.fill_round_rect(hint_x - th / 2.0, track_top, hint + th / 2.0, th, th / 2.0, t.pal.brightness_hint);
        c.fill_rect(hint_x - th / 2.0, track_top, th / 2.0, th, t.pal.track);
    }
    let k = m.slider_knob;
    let cx = (x + w * value.clamp(0.0, 1.0)).clamp(x + k / 2.0, x + w - k / 2.0);
    // The fill runs under the knob to its middle, so no grey shows through
    // the ring.
    c.fill_round_rect(x, track_top, cx - x, th, th / 2.0, t.pal.accent);
    let cy = top + h / 2.0;
    let white = Rgba::rgb(255, 255, 255);
    c.fill_circle(cx, cy, (k - m.slider_ring * 2.0) / 2.0, white);
    c.stroke_circle(cx, cy, k / 2.0 - m.slider_ring / 2.0, m.slider_ring, t.pal.accent);
}

/// Where a slider card ends, its track, and the row under the slider.
pub struct SliderBlock {
    pub bottom: f32,
    pub track: Rect,
    pub below: Option<Rect>,
}

/// The monochrome icon a slider card puts before its track.
#[derive(Clone, Copy)]
pub enum Caption {
    Sun,
    /// The stock sound mode's vibration sign: a speaker struck through,
    /// its buzzing beside it.
    Vibrate,
}

/// Card with a title, a slider with its icon before the track, and an
/// optional row below. The track starts past the icon's 32 dp box and ends
/// short of the card's edge, as the stock display page rules its own.
#[allow(clippy::too_many_arguments)]
pub fn slider_card(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, caption: Caption, label: &str, value: f32, below: Option<Row>) -> SliderBlock {
    let m = &t.m;
    let (card_x, right) = (m.margin, m.w as f32 - m.margin);
    let below_lay = below.as_ref().map(|r| layout(c, t, f, r));
    let slider_top = top + m.dp(55.0);
    let slider_bottom = slider_top + m.slider_h;
    let below_gap = m.dp(16.3);
    let h = match &below_lay {
        Some(l) => slider_bottom - top + below_gap + l.h,
        None => slider_bottom - top + m.dp(18.0),
    };
    c.fill_round_rect(card_x, top, right - card_x, h, m.card_radius, t.pal.card);

    // The title stands at the stock display page's own place: 18 dp in, its
    // ink's middle 25.5 dp down the card, set at the stock 16 dp.
    c.text_vc(&f.heading, label, card_x + m.dp(18.0), top + m.dp(25.5), m.dp(16.0), t.pal.text, None);
    let row_cy = slider_top + m.slider_h / 2.0;
    match caption {
        Caption::Sun => icons::sun(c, card_x + m.dp(34.0), row_cy, m.dp(21.0), t.pal.mono_icon),
        Caption::Vibrate => icons::vibration(c, card_x + m.dp(34.0), row_cy, m.dp(21.0), t.pal.mono_icon),
    }
    let track = Rect::new(card_x + m.dp(62.0), slider_top, right - m.dp(40.0) - (card_x + m.dp(62.0)), m.slider_h);
    slider(c, t, track.x, track.y, track.w, value, matches!(caption, Caption::Sun));
    let mut below_rect = None;
    if let (Some(r), Some(l)) = (below, below_lay) {
        let y = slider_bottom + below_gap;
        rule(c, t, y, &Tone::page(t));
        draw_row(c, t, f, &r, &l, y, &Tone::page(t));
        below_rect = Some(Rect::new(card_x, y, right - card_x, l.h));
    }
    SliderBlock { bottom: top + h, track, below: below_rect }
}

/// Swipe-to-confirm control in the thick-slider style; `progress` (0 to 1)
/// is how far the knob has been dragged. Returns the track.
pub fn confirm(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, label: &str, danger: bool, progress: f32) -> Rect {
    let m = &t.m;
    let accent = if danger { t.pal.danger } else { t.pal.accent };
    let (x, w, h) = (m.margin, m.w as f32 - m.margin * 2.0, m.dp(56.0));
    c.fill_round_rect(x, top, w, h, h / 2.0, if danger { t.pal.danger_soft } else { t.pal.badge });
    c.text_center(&f.heading, label, x + w / 2.0 + h / 4.0, top + h / 2.0, m.row_title_px, accent);
    let k = h - m.dp(8.0);
    let kcx = x + h / 2.0 + (w - h) * progress.clamp(0.0, 1.0);
    let kcy = top + h / 2.0;
    if progress > 0.0 {
        c.fill_round_rect(x, top, kcx + h / 2.0 - x, h, h / 2.0, accent.with_alpha(60));
    }
    c.fill_circle(kcx, kcy, k / 2.0, accent);
    let s = k * 0.3;
    c.line(kcx - s * 0.5, kcy, kcx + s * 0.5, kcy, m.stroke, Rgba::rgb(255, 255, 255));
    c.line(kcx + s * 0.5, kcy, kcx + s * 0.05, kcy - s * 0.45, m.stroke, Rgba::rgb(255, 255, 255));
    c.line(kcx + s * 0.5, kcy, kcx + s * 0.05, kcy + s * 0.45, m.stroke, Rgba::rgb(255, 255, 255));
    Rect::new(x, top, w, h)
}

pub fn progress_bar(c: &mut Canvas, t: &Theme, x: f32, y: f32, w: f32, value: f32) {
    let m = &t.m;
    let h = m.dp(6.0);
    c.fill_round_rect(x, y, w, h, h / 2.0, t.pal.track);
    c.fill_round_rect(x, y, (w * value.clamp(0.0, 1.0)).max(h), h, h / 2.0, t.pal.accent);
}

/// A card for a long job: what is under way, a line on where it stands,
/// and a bar when the share done is known. Returns the card's bottom.
pub fn progress_card(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, title: &str, detail: &str, done: Option<f32>) -> f32 {
    let m = &t.m;
    let (card_x, right) = (m.margin, m.w as f32 - m.margin);
    let x = card_x + m.inner;
    let width = right - m.inner - x;
    let (ink_top, _) = f.heading.ink(m.row_title_px);
    let title_base = top + m.dp(23.5) - ink_top;
    let detail_base = title_base + m.dp(20.2);
    let bar_top = detail_base + m.dp(18.0);
    let bottom = match done {
        Some(_) => bar_top + m.dp(6.0) + m.dp(22.0),
        None => detail_base + m.dp(24.0),
    };
    c.fill_round_rect(card_x, top, right - card_x, bottom - top, m.card_radius, t.pal.card);
    c.text(&f.heading, title, x, title_base, m.row_title_px, t.pal.text, Some(width));
    c.text(&f.body, detail, x, detail_base, m.sub_px, t.pal.subtitle, Some(width));
    if let Some(v) = done {
        progress_bar(c, t, x, bar_top, width, v);
    }
    bottom
}

/// How near a finger comes to a pattern dot to join it, in dp.
pub const PATTERN_REACH_DP: f32 = 32.0;

/// Centres of the nine pattern dots, row by row.
pub fn pattern_dots(cx: f32, cy: f32, span: f32) -> [(f32, f32); 9] {
    let step = span / 2.0;
    std::array::from_fn(|i| (cx - step + (i % 3) as f32 * step, cy - step + (i / 3) as f32 * step))
}

pub fn pattern_lock(c: &mut Canvas, t: &Theme, cx: f32, cy: f32, span: f32, path: &[usize]) {
    let m = &t.m;
    let dots = pattern_dots(cx, cy, span);
    let pos = |idx: usize| dots[idx];
    for w in path.windows(2) {
        let (ax, ay) = pos(w[0]);
        let (bx, by) = pos(w[1]);
        c.line(ax, ay, bx, by, m.dp(3.0), t.pal.accent.with_alpha(200));
    }
    for i in 0..9 {
        let (px, py) = pos(i);
        if path.contains(&i) {
            c.fill_circle(px, py, m.dp(14.0), t.pal.accent.with_alpha(60));
            c.fill_circle(px, py, m.dp(6.0), t.pal.accent);
        } else {
            c.fill_circle(px, py, m.dp(5.0), t.pal.value);
        }
    }
}

/// The round keys a screen lock's code is typed on.
const PAD_KEY_DP: f32 = 76.0;
const PAD_GAP_X_DP: f32 = 30.0;
const PAD_GAP_Y_DP: f32 = 18.0;
const PAD_TOP_DP: f32 = 10.0;
/// Room under the last row for the gesture area of the screen's edge.
const PAD_BOTTOM_DP: f32 = 26.0;

/// What each key of the keypad types, read as rows of three.
const PAD_KEYS: [Cap; 12] = [
    Cap::Char('1'),
    Cap::Char('2'),
    Cap::Char('3'),
    Cap::Char('4'),
    Cap::Char('5'),
    Cap::Char('6'),
    Cap::Char('7'),
    Cap::Char('8'),
    Cap::Char('9'),
    Cap::Backspace,
    Cap::Char('0'),
    Cap::Enter,
];

/// How tall the keypad is on this theme's screen.
pub fn keypad_height(t: &Theme) -> f32 {
    t.m.dp(PAD_TOP_DP + 4.0 * PAD_KEY_DP + 3.0 * PAD_GAP_Y_DP + PAD_BOTTOM_DP)
}

/// The keypad a screen lock's code is typed on, its top at `top`: four rows
/// of three round keys, `pressed` drawn held down, and the last row erasing
/// and confirming, in `l`. Returns where each key answers a touch.
pub fn keypad(c: &mut Canvas, t: &Theme, f: &Fonts, l: Lang, top: f32, pressed: Option<Cap>) -> Vec<(Rect, Cap)> {
    let m = &t.m;
    let (size, gx, gy) = (m.dp(PAD_KEY_DP), m.dp(PAD_GAP_X_DP), m.dp(PAD_GAP_Y_DP));
    let left = (m.w as f32 - (3.0 * size + 2.0 * gx)) / 2.0;
    let mut keys = Vec::with_capacity(PAD_KEYS.len());
    for (i, &cap) in PAD_KEYS.iter().enumerate() {
        let (row, col) = (i / 3, i % 3);
        let r = Rect::new(left + col as f32 * (size + gx), top + m.dp(PAD_TOP_DP) + row as f32 * (size + gy), size, size);
        keys.push((r, cap));
    }
    for &(r, cap) in &keys {
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        // Erasing and confirming carry their own words, and sit on the
        // page rather than on a key of their own.
        let bare = matches!(cap, Cap::Backspace | Cap::Enter);
        let base = match cap {
            Cap::Enter => t.pal.accent,
            _ if bare => t.pal.bg,
            _ => t.pal.card,
        };
        let fill = if pressed == Some(cap) { mix(base, t.pal.text, 0.16) } else { base };
        if !bare || cap == Cap::Enter {
            c.fill_circle(cx, cy, r.w / 2.0, fill);
        }
        match cap {
            Cap::Char(ch) => c.text_center(&f.heading, &ch.to_string(), cx, cy, m.dp(34.0), t.pal.text),
            Cap::Backspace => c.text_center(&f.body, l.pick(["删除", "刪除", "Delete"]), cx, cy, m.row_title_px, t.pal.accent),
            _ => c.text_center(&f.heading, l.pick(["解密", "解密", "Decrypt"]), cx, cy, m.row_title_px, Rgba::rgb(255, 255, 255)),
        }
    }
    keys
}

/// The code typed so far, as a dot for each character. Nothing is drawn
/// for a code not started.
pub fn code_dots(c: &mut Canvas, t: &Theme, cx: f32, cy: f32, typed: usize) {
    let m = &t.m;
    let pitch = m.dp(26.0);
    let left = cx - (typed.saturating_sub(1) as f32) * pitch / 2.0;
    for i in 0..typed {
        c.fill_circle(left + i as f32 * pitch, cy, m.dp(7.0), t.pal.accent);
    }
}

/// Grey line icons of the parameters page, drawn on a 24 dp grid.
#[derive(Clone, Copy, Debug)]
pub enum Outline {
    Phone,
    Battery,
    Chip,
    Memory,
    Resolution,
    Screen,
    Storage,
    Tag,
    /// An i in a ring: how a network stands.
    Info,
    /// A WLAN fan in lines: which generation of Wi-Fi.
    Wifi,
    /// A dial: how fast a link is.
    Speed,
    /// Bars rising: how strong a signal is.
    Signal,
    /// A shield with a keyhole: how a network is protected.
    Shield,
    /// A pin: an address.
    Address,
    /// A box over two: a network's mask.
    Mask,
    /// A router with its antennas.
    Router,
}

pub fn outline(c: &mut Canvas, t: &Theme, icon: Outline, cx: f32, cy: f32) {
    outline_in(c, t, icon, cx, cy, t.pal.outline);
}

/// [`outline`] in `col`.
pub fn outline_in(c: &mut Canvas, t: &Theme, icon: Outline, cx: f32, cy: f32, col: Rgba) {
    let m = &t.m;
    let d = |v: f32| m.dp(v);
    let sw = d(1.7);
    // Rounded box whose outer edge spans (x, y, w, h) in dp from the centre.
    let boxed = |c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, r: f32| {
        c.stroke_round_rect(cx + d(x) + sw / 2.0, cy + d(y) + sw / 2.0, d(w) - sw, d(h) - sw, d(r) - sw / 2.0, sw, col);
    };
    let seg = |c: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32| c.line(cx + d(x0), cy + d(y0), cx + d(x1), cy + d(y1), sw, col);
    let ring = |c: &mut Canvas, pts: &[(f32, f32)]| {
        for (i, &(x0, y0)) in pts.iter().enumerate() {
            let (x1, y1) = pts[(i + 1) % pts.len()];
            seg(c, x0, y0, x1, y1);
        }
    };
    match icon {
        Outline::Phone => {
            boxed(c, -7.7, -10.0, 15.4, 20.0, 3.4);
            seg(c, -3.1, 5.9, 3.1, 5.9);
        }
        Outline::Battery => {
            boxed(c, -10.9, -7.15, 19.0, 14.3, 3.4);
            c.fill_round_rect(cx + d(9.2), cy - d(2.85), d(1.7), d(5.7), d(0.85), col);
        }
        Outline::Chip => {
            boxed(c, -7.0, -7.0, 14.0, 14.0, 3.0);
            for k in [-2.6f32, 2.6] {
                seg(c, k, -9.6, k, -7.4);
                seg(c, k, 7.4, k, 9.6);
                seg(c, -9.6, k, -7.4, k);
                seg(c, 7.4, k, 9.6, k);
            }
        }
        Outline::Memory => {
            boxed(c, -8.0, -8.0, 16.0, 16.0, 4.0);
            for k in [-3.4f32, 0.0, 3.4] {
                seg(c, k, -10.3, k, -8.2);
                seg(c, k, 8.2, k, 10.3);
            }
        }
        Outline::Resolution => {
            boxed(c, -9.5, -9.5, 19.0, 19.0, 4.5);
            for k in 0..4 {
                let s = -4.4 + k as f32 * 2.95;
                seg(c, s, s, s + 0.9, s + 0.9);
            }
        }
        Outline::Screen => {
            boxed(c, -9.5, -9.5, 19.0, 19.0, 4.5);
            seg(c, -4.6, -1.4, -4.6, -4.6);
            seg(c, -4.6, -4.6, -1.4, -4.6);
            seg(c, 4.6, 1.4, 4.6, 4.6);
            seg(c, 4.6, 4.6, 1.4, 4.6);
        }
        Outline::Storage => {
            ring(c, &[(-2.6, -8.65), (5.95, -8.65), (5.95, 8.65), (-5.95, 8.65), (-5.95, -5.3)]);
            for x in [-0.6f32, 1.6, 3.8] {
                seg(c, x, -5.6, x, -3.4);
            }
        }
        Outline::Tag => {
            ring(c, &[(-8.6, 0.0), (-4.3, -5.95), (8.65, -5.95), (8.65, 5.95), (-4.3, 5.95)]);
            c.fill_circle(cx - d(3.3), cy, d(1.6), col);
        }
        Outline::Info => {
            c.stroke_circle(cx, cy, d(8.6), sw, col);
            c.fill_circle(cx, cy - d(3.7), d(1.15), col);
            seg(c, 0.0, -0.7, 0.0, 4.3);
        }
        Outline::Wifi => {
            let apex = cy + d(5.6);
            for r in [3.6f32, 6.8, 10.0] {
                c.stroke_arc(cx, apex, d(r), -135f32.to_radians(), 90f32.to_radians(), sw, col);
            }
            c.fill_circle(cx, apex, d(1.25), col);
        }
        Outline::Speed => {
            c.stroke_circle(cx, cy, d(8.6), sw, col);
            seg(c, 0.0, 1.2, 3.8, -3.4);
            c.fill_circle(cx, cy + d(1.2), d(1.5), col);
        }
        Outline::Signal => {
            for (k, h) in [3.0f32, 6.4, 9.8, 13.2].into_iter().enumerate() {
                let x = -6.3 + k as f32 * 4.2;
                seg(c, x, 6.6, x, 6.6 - h);
            }
        }
        Outline::Shield => {
            ring(c, &[(0.0, -9.2), (7.6, -6.1), (7.4, 0.6), (5.1, 5.4), (0.0, 9.2), (-5.1, 5.4), (-7.4, 0.6), (-7.6, -6.1)]);
            c.fill_circle(cx, cy - d(1.3), d(1.5), col);
            seg(c, 0.0, -1.3, 0.0, 3.0);
        }
        Outline::Address => {
            let (ccy, r) = (cy - d(2.4), d(7.0));
            let (left, right) = (150f32.to_radians(), 30f32.to_radians());
            c.stroke_arc(cx, ccy, r, left, 240f32.to_radians(), sw, col);
            c.line(cx + r * left.cos(), ccy + r * left.sin(), cx, cy + d(9.4), sw, col);
            c.line(cx + r * right.cos(), ccy + r * right.sin(), cx, cy + d(9.4), sw, col);
            c.stroke_circle(cx, ccy, d(2.4), sw, col);
        }
        Outline::Mask => {
            boxed(c, -3.6, -9.3, 7.2, 6.2, 1.6);
            boxed(c, -9.3, 3.1, 7.2, 6.2, 1.6);
            boxed(c, 2.1, 3.1, 7.2, 6.2, 1.6);
            seg(c, 0.0, -3.1, 0.0, 0.0);
            seg(c, -5.7, 0.0, 5.7, 0.0);
            seg(c, -5.7, 0.0, -5.7, 3.1);
            seg(c, 5.7, 0.0, 5.7, 3.1);
        }
        Outline::Router => {
            boxed(c, -9.6, -0.6, 19.2, 9.6, 2.6);
            for x in [-4.2f32, 0.0, 4.2] {
                seg(c, x, -0.6, x, -8.2);
            }
            for x in [-5.0f32, -1.8] {
                c.fill_circle(cx + d(x), cy + d(4.2), d(1.0), col);
            }
        }
    }
}

/// A box of [`detail_grid`].
pub struct Detail<'a> {
    pub icon: Outline,
    pub title: &'a str,
    pub value: String,
}

/// Two-column grid of icon, title and the value under it, as the stock
/// network details lay them out; values keep their own line breaks and
/// wrap to their column.
pub fn detail_grid(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, items: &[Detail]) -> f32 {
    let m = &t.m;
    let (card_x, right) = (m.margin, m.w as f32 - m.margin);
    let cols = [card_x + m.inner, card_x + (right - card_x) * 0.5];
    let widths = [cols[1] - cols[0] - m.inner, right - m.inner - cols[1]];
    let (to_title, to_value, after, pitch) = (m.dp(30.0), m.dp(23.3), m.dp(44.0), m.dp(18.7));
    let cells: Vec<Vec<String>> = items
        .iter()
        .enumerate()
        .map(|(i, d)| d.value.split('\n').flat_map(|l| wrap(c, &f.body, l, m.sub_px, widths[i % 2])).collect())
        .collect();
    let mut centres = Vec::new();
    let mut icy = top + m.dp(28.0);
    let mut last = icy;
    for pair in cells.chunks(2) {
        centres.push(icy);
        let lines = pair.iter().map(Vec::len).max().unwrap_or(1).max(1);
        last = icy + to_title + to_value + pitch * (lines - 1) as f32;
        icy = last + after;
    }
    let bottom = last + to_value;
    c.fill_round_rect(card_x, top, right - card_x, bottom - top, m.card_radius, t.pal.card);
    for (i, (d, lines)) in items.iter().zip(&cells).enumerate() {
        let (x, icy) = (cols[i % 2], centres[i / 2]);
        outline_in(c, t, d.icon, x + m.dp(10.0), icy, t.pal.spec_label);
        let title_cy = icy + to_title;
        c.text_vc(&f.heading, d.title, x, title_cy, m.row_title_px, t.pal.text, Some(widths[i % 2]));
        for (k, l) in lines.iter().enumerate() {
            c.text_vc(&f.body, l, x, title_cy + to_value + pitch * k as f32, m.sub_px, t.pal.spec_label, None);
        }
    }
    bottom
}

/// A card of things to know: its heading, then each point after a dot,
/// its lines kept clear of the dot, as the stock system update page ends.
pub fn notes(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, heading: &str, points: &[&str]) -> f32 {
    let m = &t.m;
    let (card_x, right) = (m.margin, m.w as f32 - m.margin);
    let x = card_x + m.inner;
    let px = m.dp(NOTES_PX);
    let indent = m.dp(NOTES_INDENT);
    let width = right - m.inner - x - indent;
    let lines: Vec<Vec<String>> = points.iter().map(|p| wrap(c, &f.body, p, px, width)).collect();
    // Centre to centre: the heading to the first point and one point to the
    // next, and a point's lines.
    let (pad, step, pitch) = (m.dp(NOTES_PAD), m.dp(NOTES_STEP), m.dp(NOTES_PITCH));
    let mut cy = top + pad;
    let mut centres = Vec::new();
    for point in &lines {
        cy += step;
        let first = cy;
        cy += pitch * (point.len().max(1) - 1) as f32;
        centres.push(first);
    }
    let bottom = cy + pad;
    c.fill_round_rect(card_x, top, right - card_x, bottom - top, m.card_radius, t.pal.card);
    c.text_vc(&f.body, heading, x, top + pad, px, t.pal.text, None);
    for (point, first) in lines.iter().zip(centres) {
        c.text_vc(&f.body, "·", x, first, px, t.pal.text, None);
        for (k, l) in point.iter().enumerate() {
            c.text_vc(&f.body, l, x + indent, first + pitch * k as f32, px, t.pal.text, None);
        }
    }
    bottom
}

// The stock system update page's notes, in dp: their text, the room above
// the heading and below the last line, and the steps between.
const NOTES_PX: f32 = 15.0;
const NOTES_INDENT: f32 = 6.7;
const NOTES_PAD: f32 = 25.0;
const NOTES_STEP: f32 = 38.0;
const NOTES_PITCH: f32 = 18.0;

/// [`section`] with a word at its right end that does something, such as
/// the WLAN page's「刷新」: where the word can be touched.
pub fn section_action(c: &mut Canvas, t: &Theme, f: &Fonts, prev_bottom: f32, label: &str, action: &str) -> (f32, Rect) {
    let m = &t.m;
    // A list's own header, not a card's caption: the name of what is listed
    // on the left and what refreshes it on the right, on a row of their own
    // above the list so a touch on one never lands in the other.
    let top = prev_bottom + m.card_gap / 2.0;
    let h = m.label_px + m.dp(26.0);
    let ink_top = top + (h - m.label_px) / 2.0;
    c.text_top(&f.label, label, m.margin + m.inner, ink_top, m.label_px, t.pal.section, None);
    let w = c.text_width(&f.label, action, m.label_px);
    let x = m.w as f32 - m.margin - m.inner - w;
    c.text_top(&f.label, action, x, ink_top, m.label_px, t.pal.accent, None);
    let reach = m.dp(12.0);
    (top + h + m.dp(6.0), Rect::new(x - reach, top, w + reach + m.margin + m.inner, h))
}

/// Centred lettering with its cap line at `cap_top`, as ink whose colour
/// comes from the field under it.
pub fn wordmark(t: &Theme, f: &Fonts, text: &str, cap_top: f32, px: f32) -> Sprite {
    // A whole-pixel em, as the typeface is drawn wrong at some fractional
    // ones, where a letter can come out cut.
    let px = px.round();
    let face = &f.display;
    let w = Canvas::new(0, 0).text_width(face, text, px);
    let x = (t.m.w as f32 - w) / 2.0;
    let pad = t.m.dp(4.0);
    let (left, top) = (x - pad, cap_top - px * 0.4);
    Sprite::capture(left, top, (w + pad * 2.0).ceil() as u32, (px * 1.6).ceil() as u32, |c, dx, dy| {
        c.text(face, text, x + dx, cap_top + face.cap(px) + dy, px, Rgba::rgb(0, 0, 0), None);
    })
}

/// The version line centred under the About wordmark.
pub fn version_line(t: &Theme, f: &Fonts, text: &str) -> Sprite {
    hero_line(t, f, text, 0.0)
}

/// How far below the version, in dp, the author's line stands.
const AUTHOR_BELOW_DP: f32 = 19.0;

/// Who made the recovery, a line under the version in its type.
pub fn author_line(t: &Theme, f: &Fonts, text: &str) -> Sprite {
    hero_line(t, f, text, t.m.dp(AUTHOR_BELOW_DP))
}

/// A line centred under the About wordmark in the version's type, `below`
/// the version's place.
fn hero_line(t: &Theme, f: &Fonts, text: &str, below: f32) -> Sprite {
    let m = &t.m;
    let px = m.dp(14.2);
    // The type the lock screen's time is in: at this size the body's own
    // comes out thinner than the wordmark above it.
    let face = &f.display;
    let w = Canvas::new(0, 0).text_width(face, text, px);
    let base = m.dp(296.3) + face.cap(px) + below;
    let (left, top) = ((m.w as f32 - w) / 2.0 - m.dp(2.0), base - px * 1.2);
    Sprite::capture(left, top, (w + m.dp(4.0)).ceil() as u32, (px * 1.6).ceil() as u32, |c, dx, dy| {
        c.text(&f.body, text, (m.w as f32 - w) / 2.0 + dx, base + dy, px, Rgba::rgb(0, 0, 0), None);
    })
}

/// A row of the About summary card: title on the left, value on the right,
/// as One UI 9 leaves them: a value where the row says one, a switch or a
/// tick where it is set, and nothing where it opens a page.
pub struct Fact<'a> {
    pub title: &'a str,
    pub value: String,
}

/// The About summary card: rows a little shorter than settings rows.
pub fn facts(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, rows: &[Fact], tone: &Tone) -> Block {
    let m = &t.m;
    let row_h = m.dp(51.0);
    let (card_x, right) = (m.margin, m.w as f32 - m.margin);
    let h = row_h * rows.len() as f32;
    c.fill_round_rect(card_x, top, right - card_x, h, m.card_radius, tone.card);
    let mut rects = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        rects.push(Rect::new(card_x, top + row_h * i as f32, right - card_x, row_h));
        let cy = top + row_h * (i as f32 + 0.5);
        let tx = card_x + m.inner;
        let tw = c.text_vc(&f.heading, r.title, tx, cy, m.row_title_px, tone.text, None);
        let value_right = right - m.inner;
        let room = value_right - (tx + tw + m.dp(16.0));
        let w = c.text_width(&f.value, &r.value, m.sub_px).min(room);
        c.text_vc(&f.value, &r.value, value_right - w, cy, m.sub_px, tone.value, Some(room));
    }
    Block { bottom: top + h, rows: rects }
}

/// The About page hardware card: the model in large type (`title` may hold
/// several lines separated by `\n`), then values with small captions.
pub fn spec_card(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, title: &str, items: &[(&str, String)], tone: &Tone) -> f32 {
    let m = &t.m;
    let (card_x, right) = (m.margin, m.w as f32 - m.margin);
    let x = card_x + m.inner;
    let room = right - m.inner - x;
    let title_px = m.dp(24.0);
    let lines: Vec<String> = title.split('\n').flat_map(|l| wrap(c, &f.heading, l, title_px, room)).collect();
    let first_title = top + m.dp(23.0) + f.heading.cap(title_px);
    let title_pitch = m.dp(33.0);
    let first = first_title + title_pitch * lines.len().saturating_sub(1) as f32 + m.dp(39.4);
    let (pitch, drop) = (m.dp(45.7), m.dp(15.5));
    let last_caption = first + pitch * items.len().saturating_sub(1) as f32 + drop;
    let bottom = last_caption + m.dp(19.7);
    c.fill_round_rect(card_x, top, right - card_x, bottom - top, m.card_radius, tone.card);
    for (k, line) in lines.iter().enumerate() {
        c.text(&f.heading, line, x, first_title + title_pitch * k as f32, title_px, tone.text, Some(room));
    }
    for (i, (caption, value)) in items.iter().enumerate() {
        let base = first + pitch * i as f32;
        c.text(&f.heading, value, x, base, m.dp(14.1), tone.text, Some(room));
        c.text(&f.body, caption, x, base + drop, m.dp(11.0), tone.caption, None);
    }
    bottom
}

/// One cell of the parameters grid. `value` may hold several lines separated
/// by `\n`; each is wrapped to the column.
pub struct Spec<'a> {
    pub icon: Outline,
    pub label: &'a str,
    pub value: String,
}

/// Two-column grid of icon, caption and value, as on the stock「全部参数」.
pub fn spec_grid(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, items: &[Spec]) -> f32 {
    let m = &t.m;
    let (card_x, right) = (m.margin, m.w as f32 - m.margin);
    let cols = [card_x + m.inner, card_x + (right - card_x) * 0.507];
    let widths = [cols[1] - cols[0] - m.inner, right - m.inner - cols[1]];
    let (value_px, pitch) = (m.dp(14.5), m.dp(19.5));
    let (to_label, to_value) = (m.dp(28.0), m.dp(19.0));
    let cells: Vec<Vec<String>> = items
        .iter()
        .enumerate()
        .map(|(i, s)| s.value.split('\n').flat_map(|l| wrap(c, &f.heading, l, value_px, widths[i % 2])).collect())
        .collect();
    let mut centres = Vec::new();
    let mut cy = top + m.dp(33.0);
    let mut last = cy;
    for pair in cells.chunks(2) {
        centres.push(cy);
        let lines = pair.iter().map(Vec::len).max().unwrap_or(1).max(1);
        last = cy + to_label + to_value + pitch * (lines - 1) as f32;
        cy = last + m.dp(24.0);
    }
    let bottom = last + m.dp(17.0);
    c.fill_round_rect(card_x, top, right - card_x, bottom - top, m.card_radius, t.pal.card);
    for (i, (s, lines)) in items.iter().zip(&cells).enumerate() {
        let (x, icy) = (cols[i % 2], centres[i / 2]);
        outline(c, t, s.icon, x + m.dp(11.5), icy);
        let label_base = icy + to_label;
        c.text(&f.body, s.label, x, label_base, m.sub_px, t.pal.subtitle, Some(widths[i % 2]));
        for (k, l) in lines.iter().enumerate() {
            c.text(&f.heading, l, x, label_base + to_value + pitch * k as f32, value_px, t.pal.info, None);
        }
    }
    bottom
}

/// Parameters-page card of title-over-value entries; values keep their own
/// line breaks and wrap to the card.
pub fn info_card(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, items: &[(&str, String)]) -> f32 {
    let m = &t.m;
    let (card_x, right) = (m.margin, m.w as f32 - m.margin);
    let x = card_x + m.inner;
    let width = right - m.inner - x;
    let (ink_top, _) = f.heading.ink(m.row_title_px);
    let (to_value, pitch) = (m.dp(20.2), m.dp(19.0));
    let blocks: Vec<Vec<String>> =
        items.iter().map(|(_, v)| v.lines().flat_map(|l| wrap(c, &f.body, l, m.sub_px, width)).collect()).collect();
    let mut bases = Vec::new();
    let mut title_top = top + m.dp(23.5);
    let mut last = title_top;
    for lines in &blocks {
        let base = title_top - ink_top;
        bases.push(base);
        last = base + to_value + pitch * lines.len().saturating_sub(1) as f32;
        title_top = last + m.dp(33.0);
    }
    let bottom = last + m.dp(24.0);
    c.fill_round_rect(card_x, top, right - card_x, bottom - top, m.card_radius, t.pal.card);
    for ((title, _), (lines, base)) in items.iter().zip(blocks.iter().zip(&bases)) {
        c.text(&f.heading, title, x, *base, m.row_title_px, t.pal.info, Some(width));
        for (k, l) in lines.iter().enumerate() {
            c.text(&f.body, l, x, base + to_value + pitch * k as f32, m.sub_px, t.pal.subtitle, None);
        }
    }
    bottom
}

/// The height of each line on a card of what a program showed.
const OUTPUT_PITCH_DP: f32 = 19.0;
/// From the card's top to the ink of its first line.
const OUTPUT_TOP_DP: f32 = 18.0;
/// From the baseline of the card's last line to its foot.
const OUTPUT_FOOT_DP: f32 = 20.0;

/// One line a program showed, as its card lays it out: in the monospaced
/// face where it has every character of the line, so that what is laid out
/// in columns stays so, and in the body face otherwise; wrapped to the
/// card, on one line at least.
fn output_line<'f>(c: &Canvas, t: &Theme, f: &'f Fonts, line: &str) -> (&'f Face, Vec<String>) {
    let m = &t.m;
    let face = if line.chars().all(|ch| f.mono.has(ch)) { &f.mono } else { &f.body };
    let parts = wrap(c, face, line, m.dp(MONO_PX_DP), m.w as f32 - 2.0 * (m.margin + m.inner));
    (face, if parts.is_empty() { vec![String::new()] } else { parts })
}

/// Where a line's baseline sits in a band as tall as the line, the ink of
/// 「中」 centred in it; then the padding the card's first row has above its
/// bands, and its last row below them.
fn output_layout(t: &Theme, f: &Fonts) -> (f32, f32, f32) {
    let m = &t.m;
    let pitch = m.dp(OUTPUT_PITCH_DP);
    let (ink_top, ink_bottom) = f.body.ink(m.dp(MONO_PX_DP));
    let base = (pitch - ink_top - ink_bottom) / 2.0;
    (base, m.dp(OUTPUT_TOP_DP) - (base + ink_top), m.dp(OUTPUT_FOOT_DP) - (pitch - base))
}

/// The rows of a card of the lines a program showed, one to each line and
/// as tall as it wraps to, the first starting at `top` and the first and
/// the last holding the card's padding; whole pixels, so the rows meet
/// without seams. Each is drawn as it comes into view, by [`output_row`].
pub fn output_edges(c: &Canvas, t: &Theme, f: &Fonts, top: f32, lines: &[String]) -> Vec<f32> {
    let pitch = t.m.dp(OUTPUT_PITCH_DP);
    let (_, above, below) = output_layout(t, f);
    let mut y = top.round();
    let mut edges = Vec::with_capacity(lines.len() + 1);
    edges.push(y);
    for (k, line) in lines.iter().enumerate() {
        let (_, parts) = output_line(c, t, f, line);
        let pad = if k == 0 { above } else { 0.0 } + if k + 1 == lines.len() { below } else { 0.0 };
        y += (pitch * parts.len() as f32 + pad).round();
        edges.push(y);
    }
    edges
}

/// Line `i` of `lines` over the whole of `c`, as its row of the card
/// [`output_edges`] lays out. The card runs on past each end of the row
/// that it goes on from, so only its first and last rows round it.
pub fn output_row(c: &mut Canvas, t: &Theme, f: &Fonts, lines: &[String], i: usize) {
    let m = &t.m;
    let pitch = m.dp(OUTPUT_PITCH_DP);
    let (base, above, _) = output_layout(t, f);
    let y0 = if i == 0 { 0.0 } else { -m.card_radius };
    let y1 = c.h as f32 + if i + 1 == lines.len() { 0.0 } else { m.card_radius };
    c.clear(t.pal.bg);
    c.fill_round_rect(m.margin, y0, m.w as f32 - 2.0 * m.margin, y1 - y0, m.card_radius, t.pal.card);
    let (face, parts) = output_line(c, t, f, &lines[i]);
    let first = base + if i == 0 { above } else { 0.0 };
    for (k, part) in parts.iter().enumerate() {
        c.text(face, part, m.margin + m.inner, first + pitch * k as f32, m.dp(MONO_PX_DP), t.pal.info, None);
    }
}

/// Light and dark previews side by side; the active one carries an accent
/// ring and an accent caption. The rows are the light and the dark choice.
pub fn theme_picker(c: &mut Canvas, t: &Theme, f: &Fonts, l: Lang, top: f32) -> Block {
    let m = &t.m;
    // One card holds both previews, their names and the dot that says which
    // is taken, as the stock Display page keeps them.
    let (card_x, card_w) = (m.margin, m.w as f32 - m.margin * 2.0);
    let half = card_w / 2.0;
    let (tile_w, tile_h) = (m.dp(PREVIEW_W), m.dp(PREVIEW_H));
    let pad_top = m.dp(24.0);
    let label_px = m.dp(15.0);
    let (ink_top, ink_bottom) = f.heading.ink(label_px);
    let label_top = top + pad_top + tile_h + m.dp(15.67);
    let radio_d = m.dp(20.0);
    let radio_cy = label_top + (ink_bottom - ink_top) + m.dp(13.7) + radio_d / 2.0;
    let bottom = radio_cy + radio_d / 2.0 + m.dp(20.0);
    c.fill_round_rect(card_x, top, card_w, bottom - top, m.card_radius, t.pal.card);
    let modes = [(["浅色", "淺色", "Light"], false), (["黑暗", "黑暗", "Dark"], true)];
    let mut rects = Vec::new();
    for (i, (label, dark)) in modes.map(|(label, dark)| (l.pick(label), dark)).into_iter().enumerate() {
        // The stock page keeps the two previews 166dp apart, a little closer
        // together than the card's halves.
        let cx = card_x + card_w / 2.0 + (i as f32 - 0.5) * m.dp(166.0);
        let on = t.dark == dark;
        theme_preview(c, t, cx - tile_w / 2.0, top + pad_top, dark);
        let w = c.text_width(&f.heading, label, label_px);
        // The one taken is named in the accent, as the stock page names it.
        let ink = if on { t.pal.accent } else { t.pal.text };
        c.text(&f.heading, label, cx - w / 2.0, label_top - ink_top, label_px, ink, None);
        radio(c, t, cx, radio_cy, on);
        rects.push(Rect::new(card_x + half * i as f32, top, half, bottom - top));
    }
    Block { bottom, rows: rects }
}

/// One UI's preview of the `dark` theme, its own 85 by 165.3 box at (`x`,
/// `y`): the page, an account bar with its picture, and three cards of the
/// dots the stock preview shows, the first of the third card's in two
/// colours.
const PREVIEW_W: f32 = 85.0;
const PREVIEW_H: f32 = 165.33;

fn theme_preview(c: &mut Canvas, t: &Theme, x: f32, y: f32, dark: bool) {
    let m = &t.m;
    let dp = |v: f32| m.dp(v);
    let panel = if dark { Rgba::rgb(51, 57, 64) } else { Rgba::rgb(231, 233, 237) };
    let card = if dark { Rgba::rgb(91, 96, 106) } else { Rgba::rgb(254, 254, 255) };
    let avatar = if dark { Rgba::rgb(134, 139, 149) } else { Rgba::rgb(203, 206, 212) };
    let white = Rgba::rgb(255, 255, 255);
    c.fill_round_rect(x, y, dp(PREVIEW_W), dp(PREVIEW_H), dp(8.7), panel);
    // The account bar, its picture at the bar's right end.
    c.fill_round_rect(x + dp(7.0), y + dp(10.33), dp(70.67), dp(15.67), dp(7.83), card);
    let (ax, ay) = (x + dp(69.33), y + dp(18.0));
    c.fill_circle(ax, ay, dp(5.83), avatar);
    c.fill_circle(ax, ay - dp(2.0), dp(1.25), white);
    c.fill_round_rect(ax - dp(2.17), ay + dp(0.33), dp(4.33), dp(3.0), dp(1.5), white);
    let radius = dp(5.7);
    let dots = dp(8.33);
    for (top, h) in [(32.33, 29.0), (67.67, 55.33), (129.0, 29.33)] {
        c.fill_round_rect(x + dp(7.0), y + dp(top), dp(70.67), dp(h), radius, card);
    }
    let blue = Rgba::rgb(56, 122, 255);
    let purple = Rgba::rgb(113, 91, 255);
    let dot = |c: &mut Canvas, cy: f32, color: Rgba| {
        let (cx, cy) = (x + dp(16.0), y + dp(cy));
        c.fill_circle(cx, cy, dots / 2.0, color);
    };
    dot(c, 40.17, blue);
    dot(c, 53.33, blue);
    // The stock theme dot runs from blue at its top to teal at its foot.
    let (cx, cy) = (x + dp(16.0), y + dp(75.5));
    let (top, bottom) = (Rgba::rgb(77, 107, 245), Rgba::rgb(85, 188, 185));
    c.fill_round_rect_graded(cx - dots / 2.0, cy - dots / 2.0, dots, dots, dots / 2.0, &|py| {
        mix(top, bottom, (py - (cy - dots / 2.0)) / dots)
    });
    dot(c, 88.67, purple);
    dot(c, 101.83, purple);
    dot(c, 114.83, Rgba::rgb(233, 91, 25));
    dot(c, 137.0, Rgba::rgb(166, 218, 36));
    dot(c, 150.0, Rgba::rgb(125, 201, 89));
}

/// The dot that says which of two is taken, as the stock page draws it: a
/// ring with a filled centre when taken, a plain ring when not.
fn radio(c: &mut Canvas, t: &Theme, cx: f32, cy: f32, on: bool) {
    let m = &t.m;
    let d = m.dp(20.0);
    let stroke = m.dp(2.0);
    if on {
        c.stroke_circle(cx, cy, d / 2.0 - stroke / 2.0, stroke, t.pal.accent);
        c.fill_circle(cx, cy, m.dp(5.0), t.pal.accent);
    } else {
        c.stroke_circle(cx, cy, d / 2.0 - stroke / 2.0, stroke, t.pal.switch_off);
    }
}

/// The check of a choice centred on (`cx`, `cy`): an accent disc with a
/// white tick on the one chosen, an empty ring on the others.
pub fn check_circle(c: &mut Canvas, t: &Theme, cx: f32, cy: f32, on: bool) {
    let m = &t.m;
    let d = m.dp(24.0);
    if on {
        c.fill_circle(cx, cy, d / 2.0, t.pal.accent);
        let s = d * 0.5;
        c.line(cx - s * 0.42, cy + s * 0.02, cx - s * 0.1, cy + s * 0.32, m.stroke, Rgba::rgb(255, 255, 255));
        c.line(cx - s * 0.1, cy + s * 0.32, cx + s * 0.44, cy - s * 0.3, m.stroke, Rgba::rgb(255, 255, 255));
    } else {
        c.stroke_circle(cx, cy, d / 2.0 - m.dp(1.0), m.dp(2.0), t.pal.switch_off);
    }
}

/// Which keys the on-screen keyboard shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Letters,
    /// Capitals, for the next letter typed.
    Shifted,
    /// Digits and the common symbols.
    Digits,
    /// The rest of the ASCII symbols.
    Symbols,
}

/// A key of the on-screen keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    Char(char),
    Shift,
    Backspace,
    Space,
    Enter,
    /// Show another layer.
    Show(Layer),
}

/// The keys between the side keys of each row, per layer. Together the
/// digit and symbol layers hold every printable ASCII character.
fn rows(layer: Layer) -> [&'static str; 3] {
    match layer {
        Layer::Letters | Layer::Shifted => ["qwertyuiop", "asdfghjkl", "zxcvbnm"],
        Layer::Digits => ["1234567890", "-/:;()$&@\"", ".,?!'"],
        Layer::Symbols => ["[]{}#%^*+=", "_\\|~<>`", ".,?!'"],
    }
}

const KEY_H_DP: f32 = 44.0;
/// How round a key's corners are.
pub const KEY_RADIUS_DP: f32 = 6.0;
const KEY_GAP_X_DP: f32 = 5.5;
const KEY_GAP_Y_DP: f32 = 11.0;
const KEYBOARD_PAD_X_DP: f32 = 3.5;
const KEYBOARD_TOP_DP: f32 = 9.0;
/// Room under the last row for the gesture area of the screen's edge.
const KEYBOARD_BOTTOM_DP: f32 = 26.0;

/// How tall the keyboard is on this theme's screen.
pub fn keyboard_height(t: &Theme) -> f32 {
    let m = &t.m;
    m.dp(KEYBOARD_TOP_DP + 4.0 * KEY_H_DP + 3.0 * KEY_GAP_Y_DP + KEYBOARD_BOTTOM_DP)
}

/// The on-screen keyboard across the bottom of the screen, its top at
/// `top`: four rows of keys in `layer`, `pressed` drawn held down, and the
/// return key saying what it does; its words in `l`. Returns where each
/// key answers a touch, the gaps between keys shared out among their
/// neighbours.
#[allow(clippy::too_many_arguments)]
pub fn keyboard(c: &mut Canvas, t: &Theme, f: &Fonts, l: Lang, top: f32, layer: Layer, pressed: Option<Cap>, enter: &str) -> Vec<(Rect, Cap)> {
    let m = &t.m;
    let w = m.w as f32;
    let (panel, key, side, ink, shadow) = if t.dark {
        (Rgba::rgb(18, 18, 18), Rgba::rgb(58, 58, 58), Rgba::rgb(38, 38, 38), Rgba::rgb(237, 237, 237), Rgba::rgb(0, 0, 0))
    } else {
        (Rgba::rgb(224, 226, 231), Rgba::rgb(255, 255, 255), Rgba::rgb(193, 198, 207), Rgba::rgb(0, 0, 0), Rgba::rgb(138, 141, 147))
    };
    c.fill_rect(0.0, top, w, keyboard_height(t), panel);
    let (pad, gx, gy, kh) = (m.dp(KEYBOARD_PAD_X_DP), m.dp(KEY_GAP_X_DP), m.dp(KEY_GAP_Y_DP), m.dp(KEY_H_DP));
    let kw = (w - pad * 2.0 - gx * 9.0) / 10.0;
    let side_w = kw * 1.35;
    let row_top = |r: usize| top + m.dp(KEYBOARD_TOP_DP) + r as f32 * (kh + gy);
    let mut keys: Vec<(Rect, Cap)> = Vec::new();
    let [first, second, third] = rows(layer);
    // Rows of plain keys are centred: the letters' second row sits half a
    // key in, as on any phone keyboard.
    let centred = |n: usize, width: f32| (w - (n as f32 * width + (n as f32 - 1.0) * gx)) / 2.0;
    for (r, row) in [first, second].iter().enumerate() {
        let n = row.chars().count();
        let x0 = centred(n, kw);
        for (k, ch) in row.chars().enumerate() {
            keys.push((Rect::new(x0 + k as f32 * (kw + gx), row_top(r), kw, kh), Cap::Char(ch)));
        }
    }
    let (left, right) = (pad, w - pad - side_w);
    let shift = match layer {
        Layer::Letters | Layer::Shifted => Cap::Shift,
        Layer::Digits => Cap::Show(Layer::Symbols),
        Layer::Symbols => Cap::Show(Layer::Digits),
    };
    keys.push((Rect::new(left, row_top(2), side_w, kh), shift));
    let n = third.chars().count();
    let room = right - gx * 2.0 - (left + side_w + gx * 2.0);
    let mid_w = ((room - (n as f32 - 1.0) * gx) / n as f32).min(kw * 1.4);
    let x0 = centred(n, mid_w);
    for (k, ch) in third.chars().enumerate() {
        keys.push((Rect::new(x0 + k as f32 * (mid_w + gx), row_top(2), mid_w, kh), Cap::Char(ch)));
    }
    keys.push((Rect::new(right, row_top(2), side_w, kh), Cap::Backspace));
    let switch = match layer {
        Layer::Letters | Layer::Shifted => Cap::Show(Layer::Digits),
        Layer::Digits | Layer::Symbols => Cap::Show(Layer::Letters),
    };
    let enter_w = kw * 2.2;
    let space_x = left + side_w + gx + kw + gx;
    let space_w = w - pad - enter_w - gx - kw - gx - space_x;
    keys.push((Rect::new(left, row_top(3), side_w, kh), switch));
    keys.push((Rect::new(left + side_w + gx, row_top(3), kw, kh), Cap::Char(',')));
    keys.push((Rect::new(space_x, row_top(3), space_w, kh), Cap::Space));
    keys.push((Rect::new(space_x + space_w + gx, row_top(3), kw, kh), Cap::Char('.')));
    keys.push((Rect::new(w - pad - enter_w, row_top(3), enter_w, kh), Cap::Enter));

    let radius = m.dp(KEY_RADIUS_DP);
    let glyph_px = m.dp(21.0);
    for &(r, cap) in &keys {
        let plain = matches!(cap, Cap::Char(_) | Cap::Space);
        let base = match cap {
            Cap::Enter => t.pal.accent,
            Cap::Shift if layer == Layer::Shifted => key,
            _ if plain => key,
            _ => side,
        };
        let fill = if pressed == Some(cap) { mix(base, ink, 0.16) } else { base };
        if !t.dark {
            c.fill_round_rect(r.x, r.y + m.dp(1.0), r.w, r.h, radius, shadow.with_alpha(110));
        }
        c.fill_round_rect(r.x, r.y, r.w, r.h, radius, fill);
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        match cap {
            Cap::Char(ch) => {
                let label = if layer == Layer::Shifted { ch.to_ascii_uppercase() } else { ch };
                c.text_center(&f.heading, &label.to_string(), cx, cy, glyph_px, ink);
            }
            Cap::Space => c.text_center(&f.body, l.pick(["空格", "空格", "Space"]), cx, cy, m.dp(KEY_PX_DP), ink),
            Cap::Enter => c.text_center(&f.heading, enter, cx, cy, m.dp(KEY_PX_DP), Rgba::rgb(255, 255, 255)),
            Cap::Show(Layer::Digits) => c.text_center(&f.heading, "123", cx, cy, m.dp(KEY_PX_DP), ink),
            Cap::Show(Layer::Symbols) => c.text_center(&f.heading, "#+=", cx, cy, m.dp(KEY_PX_DP), ink),
            Cap::Show(_) => c.text_center(&f.heading, "abc", cx, cy, m.dp(KEY_PX_DP), ink),
            Cap::Shift => {
                // An upward arrow, solid while the next letter is a capital.
                let s = m.dp(9.0);
                let pts = [
                    (cx, cy - s),
                    (cx + s, cy),
                    (cx + s * 0.45, cy),
                    (cx + s * 0.45, cy + s * 0.9),
                    (cx - s * 0.45, cy + s * 0.9),
                    (cx - s * 0.45, cy),
                    (cx - s, cy),
                ];
                if layer == Layer::Shifted {
                    c.fill_convex(&pts[..3], ink);
                    c.fill_convex(&[pts[0], pts[6], pts[5]], ink);
                    c.fill_rect(cx - s * 0.45, cy - m.dp(0.5), s * 0.9, s * 0.9 + m.dp(0.5), ink);
                } else {
                    for k in 0..pts.len() {
                        let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
                        c.line(a.0, a.1, b.0, b.1, m.dp(1.6), ink);
                    }
                }
            }
            Cap::Backspace => {
                // A key cap pointing left, with a cross in it.
                let (hw, hh) = (m.dp(11.0), m.dp(8.0));
                let pts = [(cx - hw, cy), (cx - hw * 0.45, cy - hh), (cx + hw, cy - hh), (cx + hw, cy + hh), (cx - hw * 0.45, cy + hh)];
                for k in 0..pts.len() {
                    let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
                    c.line(a.0, a.1, b.0, b.1, m.dp(1.6), ink);
                }
                let (xc, s) = (cx + hw * 0.22, m.dp(3.6));
                c.line(xc - s, cy - s, xc + s, cy + s, m.dp(1.6), ink);
                c.line(xc - s, cy + s, xc + s, cy - s, m.dp(1.6), ink);
            }
        }
    }
    // A touch between keys belongs to the nearest one.
    keys.into_iter().map(|(r, cap)| (Rect::new(r.x - gx / 2.0, r.y - gy / 2.0, r.w + gx, r.h + gy), cap)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The battery's pixel at (`x`, `y`) on screen.
    fn pixel(art: &(Canvas, i32, i32, f32), x: f32, y: f32) -> [u8; 4] {
        let (c, ox, oy, _) = art;
        let i = ((y as i32 - oy) as usize * c.w as usize + (x as i32 - ox) as usize) * 4;
        c.data[i..i + 4].try_into().unwrap()
    }

    /// The box round the pixels of `c` in `area` that `keep` picks: its
    /// left, top, right and bottom edges.
    fn ink_box(c: &Canvas, area: Rect, keep: impl Fn(&[u8]) -> bool) -> (f32, f32, f32, f32) {
        let mut b = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for y in area.y as u32..(area.y + area.h) as u32 {
            for x in area.x as u32..(area.x + area.w) as u32 {
                let i = ((y * c.w + x) * 4) as usize;
                if keep(&c.data[i..i + 4]) {
                    b = (b.0.min(x as f32), b.1.min(y as f32), b.2.max(x as f32 + 1.0), b.3.max(y as f32 + 1.0));
                }
            }
        }
        b
    }

    #[test]
    fn the_wlan_fan_lights_as_many_arcs_as_the_signal_and_the_padlock_stands_as_asked() {
        let (black, white, grey) = (Rgba::rgb(0, 0, 0), Rgba::rgb(255, 255, 255), Rgba::rgb(0, 0, 255));
        let mut c = Canvas::new(400, 400);
        c.clear(black);
        wlan_fan(&mut c, 200.0, 200.0, 150.0, 1, white, grey);
        let lit = ink_box(&c, Rect::new(0.0, 0.0, 400.0, 400.0), |p| p[0] > 0);
        let unlit = ink_box(&c, Rect::new(0.0, 0.0, 400.0, 400.0), |p| p[2] > 0 && p[0] == 0);
        assert!(lit.1 > unlit.1 + 60.0, "only the inner arc is lit: lit from {}, unlit from {}", lit.1, unlit.1);
        let mut c = Canvas::new(400, 400);
        c.clear(black);
        padlock(&mut c, 200.0, 200.0, 300.0, white);
        let (l, top, right, bottom) = ink_box(&c, Rect::new(0.0, 0.0, 400.0, 400.0), |p| p[0] > 0);
        assert!(((l + right) / 2.0 - 200.0).abs() <= 2.0 && ((top + bottom) / 2.0 - 200.0).abs() <= 2.0, "the padlock is centred");
        assert!((bottom - top - 300.0).abs() <= 3.0, "and as tall as asked: {}", bottom - top);
    }

    #[test]
    fn the_network_details_icons_stand_in_the_middle_of_their_place() {
        let t = Theme::light(1200, 2608, 3.0);
        for icon in [Outline::Info, Outline::Wifi, Outline::Speed, Outline::Signal, Outline::Shield, Outline::Address, Outline::Mask, Outline::Router] {
            let mut c = Canvas::new(200, 200);
            c.clear(Rgba::rgb(255, 255, 255));
            outline_in(&mut c, &t, icon, 100.0, 100.0, Rgba::rgb(0, 0, 0));
            let (l, top, right, bottom) = ink_box(&c, Rect::new(0.0, 0.0, 200.0, 200.0), |p| p[0] < 200);
            let (x, y) = ((l + right) / 2.0, (top + bottom) / 2.0);
            // Within a dp of the place's centre, three pixels a dp.
            assert!((x - 100.0).abs() <= 3.0 && (y - 100.0).abs() <= 3.0, "{icon:?} centred: ({x}, {y})");
            assert!(right - l <= 66.0 && bottom - top <= 66.0, "{icon:?} within 22 dp: {}x{}", right - l, bottom - top);
        }
    }

    #[test]
    fn the_bolt_stands_inside_the_pill_at_its_left_end() {
        let f = crate::font::bundled();
        let t = Theme::dark(1200, 2608, 3.0);
        let (right, cy) = (1000.0, 77.0);
        // In the bar's own canvas the pill is anything laid at all, and the
        // figures and bolt are the ink laid whole on it.
        let pill = |p: &[u8]| p[3] > 0;
        let ink = |p: &[u8]| p[3] == 255 && p[0] < 100;
        let boxed = |art: &Canvas| {
            let all = Rect::new(0.0, 0.0, art.w as f32, art.h as f32);
            let body = ink_box(art, all, pill);
            let marks = ink_box(art, Rect::new(body.0, body.1, body.2 - body.0 + 1.0, body.3 - body.1 + 1.0), ink);
            (body, marks)
        };
        let (body, figures) = boxed(&battery(&t, &f, 64, None, right, cy, t.pal.battery).0);
        // How far the figures stand from the pill's right end, and how tall
        // they are.
        let (figures_in, tall) = (body.2 - figures.0, figures.3 - figures.1);
        for (kind, name) in [(Bolt::Charging, "charging"), (Bolt::Quick, "quick")] {
            let (lit, marks) = boxed(&battery(&t, &f, 64, Some(kind), right, cy, t.pal.battery).0);
            // The pill keeps its width but for the room the bolt takes.
            let grown = (lit.2 - lit.0) - (body.2 - body.0);
            assert!((10.0..24.0).contains(&grown), "{name}: the pill grew for the bolt: {grown} in {lit:?} vs {body:?}");
            let inside = marks.0 >= lit.0 && marks.2 <= lit.2 && marks.1 >= lit.1 && marks.3 <= lit.3;
            assert!(inside, "{name}: the bolt and figures stand inside the pill: {marks:?} in {lit:?}");
            assert!(lit.2 - marks.0 > figures_in + 10.0, "{name}: the bolt stands before the figures: {} vs {figures_in}", lit.2 - marks.0);
            assert!((marks.3 - marks.1 - 21.0).abs() <= 2.0 && (marks.3 - marks.1 - tall).abs() <= 2.0, "{name}: as tall as the figures: {marks:?}");
        }
    }

    #[test]
    fn a_list_of_choices_opens_where_the_stock_one_does_and_ticks_the_one_taken() {
        // Three pixels a dp: the arrows after the value end 16 dp in from
        // the card's edge to the screen's, and the tick where One UI 9
        // keeps it in the list that opens.
        let t = Theme::light(1200, 2608, 3.0);
        let f = crate::font::bundled();
        let mut c = Canvas::filled(1200, 2608, t.pal.bg);
        let rows = list(&mut c, &t, &f, 621.0, &[Row::new("安全性").trail(Trail::Choice("无"))]);
        let row = rows.rows[0];
        let arrows = ink_box(&c, Rect::new(1070.0, row.y + 55.0, 55.0, row.h - 110.0), |p| p[0] < 252);
        let (cy, w, h) = ((arrows.1 + arrows.3) / 2.0, arrows.2 - arrows.0, arrows.3 - arrows.1);
        let card_right = 1200.0 - t.m.margin;
        assert!((arrows.2 - (card_right - t.m.dp(UPDOWN_RIGHT))).abs() <= 1.0 && (w - 30.0).abs() <= 1.5 && (h - 46.0).abs() <= 1.5, "arrows {arrows:?}");
        assert!((cy - (row.y + row.h / 2.0)).abs() <= 1.0, "the arrows centred on the row: {cy}");
        let stock = Rect::new(36.0, 621.0, 1128.0, 176.0);
        let picks = choices(&mut c, &t, &f, stock, &["无", "WPA/WPA2-Personal", "WPA3-Personal"], Some(0), None);
        let (first, last) = (picks[0], picks[2]);
        assert!((first.x - 256.0).abs() <= 0.5 && (first.x + first.w - 1114.0).abs() <= 0.5, "across {}..{}", first.x, first.x + first.w);
        assert!((first.y - 690.0).abs() <= 0.5 && (last.y + last.h - 1083.0).abs() <= 0.5, "down {}..{}", first.y, last.y + last.h);
        let tick = ink_box(&c, Rect::new(990.0, first.y, 60.0, first.h), |p| p[2] > 200 && p[0] < 150);
        let centre = ((tick.0 + tick.2) / 2.0, (tick.1 + tick.3) / 2.0);
        assert!((centre.0 - 1021.4).abs() <= 1.5 && (centre.1 - 755.9).abs() <= 1.5, "the tick centred where the stock one is: {centre:?}");
        assert!((tick.2 - tick.0 - 37.0).abs() <= 2.0 && (tick.3 - tick.1 - 30.0).abs() <= 2.0, "and as big: {tick:?}");
    }

    #[test]
    fn the_bars_round_button_mirrors_the_back_control_and_centres_its_glyph() {
        let t = Theme::light(1440, 3200, 3.5);
        let (back, button) = (back_rect(&t), button_rect(&t));
        assert_eq!((button.x + button.w, button.y, button.w, button.h), (1440.0 - back.x, back.y, back.w, back.h));
        let (cx, cy, r) = button_disc(&t);
        let disc = Rect::new(cx - r, cy - r, r * 2.0, r * 2.0);
        for glyph in [Glyph::Terminal, Glyph::Done] {
            let mut c = Canvas::new(1440, 400);
            button_glyph(&mut c, &t, glyph, Rgba::rgb(0, 0, 0));
            let (l, top, right, bottom) = ink_box(&c, disc, |p| p[3] > 0);
            let ((x, y), size) = (((l + right) / 2.0, (top + bottom) / 2.0), (right - l, bottom - top));
            assert!((x - cx).abs() <= 1.0 && (y - cy).abs() <= 1.0, "{glyph:?} centred on the disc: ({x}, {y}) for ({cx}, {cy})");
            assert!(size.0 < r * 1.2 && size.1 < r, "{glyph:?} well inside it: {size:?}");
        }
    }

    #[test]
    fn the_search_cursor_stands_where_the_stock_field_puts_it() {
        let f = crate::font::bundled();
        // A Galaxy S21 Ultra 5G panel.
        let t = Theme::light(1440, 3200, 3.5);
        let (x, w, cy) = (t.m.dp(48.0), t.m.dp(340.0), t.m.dp(60.0));
        let px = t.m.row_title_px;
        let (ink_top, ink_bottom) = f.heading.ink(px);
        let base = cy - (ink_top + ink_bottom) / 2.0;
        // The stock's cursor stands 1.36 em tall whatever the face.
        let (line_top, line_bottom) = f.heading.line(px);
        let k = px * CURSOR_EM / (line_bottom - line_top);
        let (line_top, line_bottom) = (line_top * k, line_bottom * k);
        // The cursor's pixels are blue, darker where the placeholder crosses
        // it; the field, its text and the placeholder are grey.
        let blue = |p: &[u8]| p[2] as i32 - p[0] as i32 > 60;
        for text in ["", "bf"] {
            let mut c = Canvas::new(t.m.w, t.m.dp(120.0) as u32);
            let field = search_field(&mut c, &t, &f, x, w, cy, text, "搜索功能与分区");
            assert_eq!(ink_box(&c, field.field, blue).0, f32::MAX, "{text:?}: the field is drawn without its cursor");
            // The cursor laid over the field, as the page does while it shows.
            c.lay(&field.caret.art, field.caret.x, field.caret.y, 1.0);
            let (cl, ct, cr, cb) = ink_box(&c, field.field, blue);
            let left = x + t.m.search_text_inset + c.text_width(&f.heading, text, px);
            let across = format!("{cl}..{cr} × {ct}..{cb}");
            assert!((cl - left).abs() <= 1.0 && (cr - left - t.m.dp(2.0)).abs() <= 1.0, "{text:?}: 2 dp wide from where the next character goes: {across}");
            assert!((ct - (base + line_top)).abs() <= 1.0 && (cb - (base + line_bottom)).abs() <= 1.0, "{text:?}: as tall as the line: {across}");
        }
    }

    #[test]
    fn the_battery_is_one_ui_9s_pill_filled_as_far_as_its_level_reaches() {
        let f = crate::font::bundled();
        let t = Theme::light(1200, 2608, 3.0);
        let ink = t.pal.battery;
        let (right, cy) = (1000.0, 77.0);
        let alpha = |art: &(Canvas, i32, i32, f32), x: f32| pixel(art, x, cy)[3];
        // Half full: the ink fills the pill's left end and thins beyond it.
        let half = battery(&t, &f, 50, None, right, cy, t.pal.battery);
        let left = right - half.3;
        let filled = alpha(&half, left + 3.0);
        assert!(filled > ink.empty.a + 30, "the level fills from the left: {filled}");
        assert_eq!(alpha(&half, right - 4.0), ink.empty.a, "and the rest is the ink thinned");
        // Full: the level reaches the pill's end.
        let full = battery(&t, &f, 100, None, right, cy, t.pal.battery);
        assert_eq!(alpha(&full, right - 4.0), filled, "a full battery fills the pill whole");
        // The bolt stands inside the pill, which grows for it.
        let charging = battery(&t, &f, 50, Some(Bolt::Charging), right, cy, t.pal.battery);
        assert!(charging.3 > half.3 + 10.0, "the bolt widens the pill: {}..{}", half.3, charging.3);
        // Low and unplugged, the fill reddens.
        let low = battery(&t, &f, 15, None, right, cy, t.pal.battery);
        let p = pixel(&low, right - low.3 + 3.0, cy);
        assert!(p[0] > 150 && p[1] < 100 && p[2] < 100, "low and unplugged fills red: {p:?}");
        // The level is written white in the pill.
        let mut white = 0;
        for y in (cy - 18.0) as i32..(cy + 18.0) as i32 {
            for x in (right - half.3) as i32..right as i32 {
                let p = pixel(&half, x as f32, y as f32);
                white += usize::from(p[0] == 255 && p[1] == 255 && p[2] == 255 && p[3] == 255);
            }
        }
        assert!(white > 40, "the level is white in it: {white}");
    }

    #[test]
    fn wrapping_keeps_brackets_punctuation_and_words_with_their_text() {
        let f = crate::font::bundled();
        let c = Canvas::new(1, 1);
        let px = 40.0;
        let texts = [
            "GORP 是自由软件：你可以按照自由软件基金会发布的 GNU 通用公共许可证第 3 版，或者（由你选择）任何更新的版本，重新发布和修改它。",
            "You should have received a copy of the GNU General Public License along with this program. If not, see <https://www.gnu.org/licenses/>.",
            "GORP 的界面文字使用 Noto Sans SC 字体，按 SIL 开源字体许可证 1.1 版免费使用。",
            "boot、init_boot、vendor_boot、dtbo、vbmeta 和 recovery",
            "Copyright 2026 The Kirk Mono Project Authors (https://github.com/kirklin/kirk-mono)",
            "This phone's system doesn't make an emptied data partition anew when it starts, so it can't be wiped.",
            "This zip isn't signed. Turn off “Verify zip signatures”, then try again.",
            "這個刷機包未簽署，請關閉「驗證刷機包簽章」後重試。",
        ];
        let latin = |ch: char| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.' | '/' | ':' | '\'');
        for text in texts {
            for ems in 6..30 {
                let max_w = ems as f32 * px;
                let lines = wrap(&c, &f.body, text, px, max_w);
                for l in &lines {
                    assert!(!(l.chars().count() > 1 && l.ends_with(|ch| NO_LINE_END.contains(ch))), "{l:?} ends on an opening bracket: {lines:?}");
                    assert!(!l.starts_with(|ch| NO_LINE_START.contains(ch)), "{l:?} starts with closing punctuation: {lines:?}");
                }
                let squeezed = |s: &str| s.chars().filter(|ch| *ch != ' ').collect::<String>();
                assert_eq!(squeezed(&lines.concat()), squeezed(text), "nothing lost at {ems} em");
                for word in text.split(|ch: char| !latin(ch)).filter(|w| !w.is_empty()) {
                    if c.text_width(&f.body, word, px) <= max_w {
                        assert!(lines.iter().any(|l| l.contains(word)), "{word:?} broken at {ems} em: {lines:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_path_too_long_for_a_line_breaks_after_a_slash() {
        let f = crate::font::bundled();
        let c = Canvas::new(1, 1);
        let px = 40.0;
        let text = "/data/dalvik-cache、/data/misc/apexdata/com.android.art/dalvik-cache、/data/ota 里预编译的代码";
        let path = "/data/misc/apexdata/com.android.art/dalvik-cache";
        let max_w = c.text_width(&f.body, path, px) * 0.8;
        let lines = wrap(&c, &f.body, text, px, max_w);
        assert_eq!(lines.concat(), text, "nothing lost: {lines:?}");
        let broken = lines.iter().position(|l| l.ends_with("com.android.art/")).expect("the long path breaks after a slash");
        assert!(lines[broken].starts_with("/data/misc/"), "the path starts its own line: {lines:?}");
        assert!(lines[broken + 1].starts_with("dalvik-cache"), "and goes on with what follows the slash: {lines:?}");
    }
}
