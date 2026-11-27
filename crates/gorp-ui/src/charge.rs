//! The charging screen, shown as a cable goes in: the phone's own charging
//! bar at the foot of a black screen — a capsule whose colours drift, the
//! bolt in its white disc at the left and the level inside — and what the
//! charger does above it.
//!
//! The capsule's colours and their drift are the stock SystemUI's own: the
//! four drifting blobs, their colours, sizes and paths come from the
//! `nowbar_gradient_*.json` Lottie the phone plays while a charger is in,
//! drifting over a gradient sampled from the stock's own screen.

use crate::canvas::Canvas;
use crate::color::Rgba;
use crate::font::Fonts;
use crate::glow::Dither;
use crate::lang::Lang;
use crate::sprite::Sprite;
use crate::theme::Metrics;
use crate::widgets::{self, Bolt};
use gorp_info::{Battery, Charge};

/// The capsule's width as a share of the screen's, and how far its foot
/// stands above the screen's: the stock keeps its charging bar there.
const PILL_W: f32 = 0.55;
const PILL_FOOT: f32 = 0.145;
/// The stock's now-bar gradient is drawn in this much by this much, and the
/// capsule is that whole field.
const COMP: (f32, f32) = (848.0, 224.0);

/// The gradient the blobs drift over, sampled from the stock's screen: a
/// pale mint, the green of the middle, and the teal of the right end.
const BASE: [(f32, [f32; 3]); 3] = [
    (0.0, [0.796, 0.914, 0.804]),
    (0.5, [0.294, 0.839, 0.588]),
    (1.0, [0.278, 0.796, 0.725]),
];

/// How strongly the blobs colour the base, from 0 to 1.
const BLOB_INK: f32 = 0.55;

/// How long one turn of the animation takes, in frames at sixty a second;
/// the frames at which the blobs' ring turns, `(frame, degrees)`, about
/// `PIVOT`.
const TURN: [(f32, f32); 3] = [(0.0, 0.0), (120.0, 360.0), (420.0, 480.0)];
const LOOP: f32 = 301.0;
const PIVOT: (f32, f32) = (578.044, 506.233);

/// One drifting blob: its colour, the radius it fades out over, how solid
/// it stands, and the frames of its path, `(frame, x, y)` in the stock's
/// own field.
struct Blob {
    colour: [f32; 3],
    radius: f32,
    ink: f32,
    path: &'static [(f32, f32, f32)],
}

const RADIUS: f32 = 512.0;

/// The blobs in the order the stock lays them down: a pale green, the
/// vivid one, the blue and the periwinkle.
const BLOBS: [Blob; 4] = [
    Blob {
        colour: [0.788, 0.871, 0.565],
        radius: RADIUS,
        ink: 1.0,
        path: &[
            (0.0, 150.054, -278.084),
            (54.02, 206.574, -312.818),
            (76.303, 191.775, -334.125),
            (219.393, 2.752, -368.79),
            (267.795, -62.153, -374.197),
            (283.947, -83.845, -375.548),
            (288.902, -90.499, -375.972),
            (291.668, -94.193, -376.4),
            (295.49, -89.126, -376.768),
            (306.895, -73.8, -377.54),
            (356.527, -7.33, -384.038),
            (379.008, 22.832, -386.332),
            (397.305, 47.433, -387.26),
            (412.32, 67.635, -387.041),
            (489.545, 146.314, -338.841),
            (503.951, 142.275, -319.939),
            (537.0, 149.735, -278.319),
        ],
    },
    Blob {
        colour: [0.094, 0.859, 0.514],
        radius: RADIUS * 1.5,
        ink: 1.0,
        path: &[
            (0.0, 102.383, -42.059),
            (79.938, 226.021, 0.606),
            (90.398, 241.348, 8.385),
            (98.371, 252.979, 14.415),
            (134.936, 307.749, 14.747),
            (150.734, 311.069, -10.513),
            (184.504, 292.684, -62.58),
            (318.795, 153.121, -231.766),
            (424.396, 105.402, -218.538),
            (537.0, 101.433, -43.551),
        ],
    },
    Blob {
        colour: [0.204, 0.557, 0.773],
        radius: RADIUS * 1.8,
        ink: 1.0,
        path: &[
            (0.0, -286.338, 158.881),
            (108.873, -362.224, 37.864),
            (142.412, -403.623, 24.464),
            (177.975, -430.634, 59.934),
            (264.387, -467.092, 167.683),
            (299.1, -495.317, 203.0),
            (313.967, -513.462, 210.275),
            (321.018, -516.739, 217.794),
            (333.406, -504.363, 228.098),
            (361.309, -470.569, 242.472),
            (537.0, -285.227, 160.079),
        ],
    },
    Blob {
        colour: [0.413, 0.508, 0.806],
        radius: RADIUS * 1.1,
        ink: 1.0,
        path: &[
            (0.0, 32.795, 572.394),
            (115.34, 140.384, 563.391),
            (149.795, 151.082, 586.18),
            (155.484, 145.842, 587.514),
            (197.346, 106.716, 582.013),
            (280.893, 33.155, 551.87),
            (401.43, -72.349, 558.54),
            (537.0, 32.032, 572.548),
        ],
    },
];

/// The level: the digits' weight and size, the percent sign's, and the
/// line above the bar: its size, and how far its middle stands above the
/// bar's top.
const LEVEL_WEIGHT: f32 = 600.0;
const LEVEL_DP: f32 = 30.0;
const PERCENT_DP: f32 = 20.0;
const PERCENT_GAP_DP: f32 = 0.5;
const LINE_DP: f32 = 13.0;
const LINE_GAP_DP: f32 = 16.0;
/// The white disc the bolt stands in, the bolt's share of it, and how far
/// the disc's centre stands from the capsule's left end as a share of the
/// capsule's width — the stock's own guide line. The line's inset, in dp.
const ICON_DP: f32 = 32.0;
const BOLT_SHARE: f32 = 0.52;
const ICON_AT: f32 = 0.057;

/// The colours are worked out every this many pixels and carried over the
/// pixels between.
const CELL: usize = 4;

const BLACK: Rgba = Rgba::rgb(0, 0, 0);
const INK: Rgba = Rgba::rgb(255, 255, 255);
const LINE_INK: Rgba = Rgba::rgb(190, 190, 195);
/// The capsule under the fill.
const TRACK: [f32; 3] = [0.13, 0.13, 0.14];
const DISC: Rgba = Rgba::rgb(255, 255, 255);
const BOLT_INK: Rgba = Rgba::rgb(0, 190, 130);

/// What the charger does to the battery, as the stock's charging screen
/// says it above the bar.
fn doing(l: Lang, b: &Battery) -> &'static str {
    match b.charge {
        Charge::Charging => match b.milli_watts {
            // Fifteen watts is where the stock calls a charger a fast one,
            // and under four where it calls it a slow one.
            Some(w) if w >= 15_000 => l.pick(["正在快速充电", "正在快速充電", "Charging quickly"]),
            Some(w) if w < 4_000 => l.pick(["正在缓慢充电", "正在緩慢充電", "Charging slowly"]),
            _ if b.quick => l.pick(["正在快速充电", "正在快速充電", "Charging quickly"]),
            _ => l.pick(["正在充电", "正在充電", "Charging"]),
        },
        Charge::Full => l.pick(["已充满", "已充滿", "Fully charged"]),
        other => crate::fmt::charge(l, other),
    }
}

fn doing_line(l: Lang, b: &Battery) -> String {
    format!("{}：{}%", doing(l, b), b.level)
}

/// The level and what the charger does, drawn once for as long as they
/// hold; and the capsule's art, worked out again as it drifts.
pub struct Art {
    shows: (u8, String),
    level: Sprite,
    line: Sprite,
    /// The capsule and the coverage of each of its pixels, made for the
    /// size the screen gives it.
    pill: Option<(u32, u32, Canvas, Vec<u8>)>,
}

impl Art {
    pub fn new(f: &Fonts, m: &Metrics, l: Lang, b: &Battery) -> anyhow::Result<Art> {
        let face = f.face(LEVEL_WEIGHT)?;
        let (w, h) = (m.w as f32, m.h as f32);
        let (pw, ph) = pill_size(w);
        let (px, py) = ((w - pw) / 2.0, h * (1.0 - PILL_FOOT) - ph);
        let (dpx, ppx) = (m.dp(LEVEL_DP), m.dp(PERCENT_DP));
        let digits = b.level.to_string();
        let probe = Canvas::new(1, 1);
        let (dw, ptext_w, gap) = (probe.text_width(&face, &digits, dpx), probe.text_width(&face, "%", ppx), m.dp(PERCENT_GAP_DP));
        let baseline = py + ph / 2.0 + face.cap(dpx) / 2.0;
        let x = px + (pw - dw - gap - ptext_w) / 2.0;
        let pad = m.dp(8.0);
        let top = baseline - dpx * 1.2;
        let level = Sprite::capture(x - pad, top, (dw + gap + ptext_w + 2.0 * pad) as u32, (dpx * 1.6) as u32, |c, ox, oy| {
            c.text(&face, &digits, x + ox, baseline + oy, dpx, INK, None);
            c.text(&face, "%", x + dw + gap + ox, baseline + oy, ppx, INK, None);
        });
        let line = doing_line(l, b);
        let lpx = m.dp(LINE_DP);
        let lw = probe.text_width(&f.body, &line, lpx);
        // Centred over the capsule, which stands at the middle of the
        // screen.
        let lx = px + (pw - lw) / 2.0;
        let ly = py - m.dp(LINE_GAP_DP) - lpx / 2.0;
        let line = Sprite::capture(lx - pad, ly - lpx, (lw + 2.0 * pad) as u32, (lpx * 2.0) as u32, |c, ox, oy| {
            c.text_vc(&f.body, &line, lx + ox, ly + oy, lpx, LINE_INK, None);
        });
        Ok(Art { shows: (b.level, doing_line(l, b)), level, line, pill: None })
    }

    /// Whether the art shows `b` as it stands, in `l`.
    pub fn shows(&self, l: Lang, b: &Battery) -> bool {
        self.shows == (b.level, doing_line(l, b))
    }
}

/// The capsule's width and height on a screen `w` wide, in the stock's own
/// proportions.
fn pill_size(w: f32) -> (f32, f32) {
    let pw = (w * PILL_W).round();
    (pw, (pw * COMP.1 / COMP.0).round())
}

/// Draw the charging screen over the whole of `out`, `ms` after the cable
/// went in, the battery `level` full.
pub fn draw(out: &mut Canvas, art: &mut Art, m: &Metrics, level: u8, ms: u64, _dither: &Dither) {
    let (w, h) = (out.w as f32, out.h as f32);
    out.fill_rect(0.0, 0.0, w, h, BLACK);
    let (pw, ph) = pill_size(w);
    let (px, py) = ((w - pw) / 2.0, h * (1.0 - PILL_FOOT) - ph);
    let (pw, ph) = (pw as u32, ph as u32);
    let made = art.pill.as_ref().is_some_and(|(a, b, _, _)| (*a, *b) == (pw, ph));
    if !made {
        art.pill = Some((pw, ph, Canvas::new(pw, ph), mask(pw, ph)));
    }
    if let Some((_, _, c, mask)) = art.pill.as_mut() {
        paint(c, mask, level, ms);
        out.lay(c, px.round() as i32, py.round() as i32, 1.0);
    }
    // The disc with its bolt, and the level.
    let icon = m.dp(ICON_DP);
    let (cx, cy) = (px + pw as f32 * ICON_AT + icon / 2.0, py + ph as f32 / 2.0);
    out.fill_circle(cx, cy, icon / 2.0, DISC);
    let (bolt, bolt_w) = widgets::bolt(Bolt::Quick, icon * BOLT_SHARE, BOLT_INK);
    out.lay(&bolt, (cx - bolt_w / 2.0) as i32, (cy - icon * BOLT_SHARE / 2.0) as i32, 1.0);
    art.level.draw(out, 0.0, 0.0, INK, 1.0);
    art.line.draw(out, 0.0, 0.0, LINE_INK, 1.0);
}

/// The coverage of every pixel of a `w`×`h` capsule, 0 outside it and 255
/// within.
fn mask(w: u32, h: u32) -> Vec<u8> {
    let (fw, fh) = (w as f32, h as f32);
    let r = fh / 2.0;
    (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5);
            let dx = (x - fw / 2.0).abs() - (fw / 2.0 - r);
            let dy = (y - fh / 2.0).abs();
            let d = (dx.max(0.0).powi(2) + dy * dy).sqrt() - r;
            ((0.5 - d).clamp(0.0, 1.0) * 255.0).round() as u8
        })
        .collect()
}

/// Paint `c`, a capsule `w`×`h`, with the fill the battery `level` gives
/// and the colours the animation has at `ms`, its `mask` keeping its ends
/// round.
fn paint(c: &mut Canvas, mask: &[u8], level: u8, ms: u64) {
    let (w, h) = (c.w as usize, c.h as usize);
    let frame = (ms as f32 / 1000.0 * 60.0) % LOOP;
    let turn = turn_at(frame).to_radians();
    let (ca, sa) = (turn.cos(), turn.sin());
    let fill = w as f32 * level.min(100) as f32 / 100.0;
    // The colours at every CELL-th pixel across and down.
    let (gw, gh) = (w.div_ceil(CELL) + 1, h.div_ceil(CELL) + 1);
    let mut grid = vec![[0f32; 3]; gw * gh];
    for j in 0..gh {
        for i in 0..gw {
            let (x, y) = ((i * CELL) as f32, (j * CELL) as f32);
            grid[j * gw + i] = if x <= fill { colour_at(x, y, w as f32, h as f32, ca, sa, frame) } else { TRACK };
        }
    }
    // Carried over every pixel, the mask keeping the capsule round.
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let a = mask[i];
            let o = i * 4;
            if a == 0 {
                c.data[o..o + 4].fill(0);
                continue;
            }
            let rgb = grid[(y / CELL) * gw + x / CELL];
            c.data[o] = (rgb[0] * 255.0).clamp(0.0, 255.0) as u8;
            c.data[o + 1] = (rgb[1] * 255.0).clamp(0.0, 255.0) as u8;
            c.data[o + 2] = (rgb[2] * 255.0).clamp(0.0, 255.0) as u8;
            c.data[o + 3] = a;
        }
    }
}

/// The degrees the stock's ring stands turned at `frame`.
fn turn_at(frame: f32) -> f32 {
    if frame <= TURN[0].0 {
        return TURN[0].1;
    }
    for pair in TURN.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if (a.0..=b.0).contains(&frame) {
            let u = (frame - a.0) / (b.0 - a.0);
            return a.1 + (b.1 - a.1) * u;
        }
    }
    TURN[TURN.len() - 1].1
}

/// One blob's place at `frame`, in the stock's own field.
fn blob_at(path: &[(f32, f32, f32)], frame: f32) -> (f32, f32) {
    if frame <= path[0].0 {
        return (path[0].1, path[0].2);
    }
    for pair in path.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if (a.0..=b.0).contains(&frame) {
            let u = (frame - a.0) / (b.0 - a.0);
            return (a.1 + (b.1 - a.1) * u, a.2 + (b.2 - a.2) * u);
        }
    }
    let last = path[path.len() - 1];
    (last.1, last.2)
}

/// The colour at a pixel of the capsule, in the stock's own field.
fn colour_at(x: f32, y: f32, w: f32, h: f32, ca: f32, sa: f32, frame: f32) -> [f32; 3] {
    let (u, v) = (x / w, y / h);
    let mut rgb = base_at(u);
    let (cx, cy) = (u * COMP.0, v * COMP.1);
    for blob in &BLOBS {
        let (bx, by) = blob_at(blob.path, frame);
        let (rx, ry) = (bx - PIVOT.0, by - PIVOT.1);
        let (px, py) = (rx * ca - ry * sa + PIVOT.0, rx * sa + ry * ca + PIVOT.1);
        let d = ((cx - px).powi(2) + (cy - py).powi(2)).sqrt();
        let a = (1.0 - d / blob.radius).clamp(0.0, 1.0) * blob.ink * BLOB_INK;
        if a > 0.0 {
            rgb = std::array::from_fn(|k| rgb[k] * (1.0 - a) + blob.colour[k] * a);
        }
    }
    rgb
}

/// The base gradient at `t` along the capsule.
fn base_at(t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    for pair in BASE.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if (a.0..=b.0).contains(&t) {
            let u = (t - a.0) / (b.0 - a.0);
            return std::array::from_fn(|k| a.1[k] + (b.1[k] - a.1[k]) * u);
        }
    }
    BASE[BASE.len() - 1].1
}
