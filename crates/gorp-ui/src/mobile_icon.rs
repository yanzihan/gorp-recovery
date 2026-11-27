//! The mobile signal and its data mark, as the stock bar draws them: the
//! bars of SystemUI's `stat_sys_signal_5level_5` and the 5G of its
//! `datatype_5g`,
//! their paths taken from the drawables themselves as the WLAN mark's are.
//! They are only ever shown when the settings make them up: a recovery has
//! no radio to report.

use crate::canvas::Canvas;
use crate::color::Rgba;
use crate::icons;
use crate::theme::Theme;

/// The drawables' own field, as their files declare it: 13 dp across and 14
/// down.
pub const VIEWPORT: (f32, f32) = (13.0, 14.0);

/// The bars' height in the bar, as tall as the stock bar draws them.
const BARS_DP: f32 = 13.0;
/// How tall the 5G's figures stand in the bar. The drawable keeps its
/// glyphs small, at the top of its own field; they are drawn large here so
/// they read beside the bars, as the stock's 4G does.
const FIVE_G_GLYPH_DP: f32 = 8.0;
/// Where those glyphs stand in the drawable's field, from its own path data:
/// 0.81 to 6.23 across of 13, and 0.66 to 4.06 down of 14.
const FIVE_G_INK: (f32, f32, f32, f32) = (0.81, 6.23, 0.66, 4.06);
/// How far the marks stand above the bar's middle, as the WLAN mark does.
const LIFT_DP: f32 = 0.4;

const BARS: [&str; 5] = [
    "M1.6,9.8L1.6,9.8A0.7,0.7 0,0 1,2.3 10.5L2.3,12.3A0.7,0.7 0,0 1,1.6 13L1.6,13A0.7,0.7 0,0 1,0.9 12.3L0.9,10.5A0.7,0.7 0,0 1,1.6 9.8z",
    "M3.35,8.3C3.35,7.913 3.664,7.6 4.05,7.6C4.437,7.6 4.75,7.913 4.75,8.3V12.3C4.75,12.687 4.437,13 4.05,13C3.664,13 3.35,12.687 3.35,12.3V8.3Z",
    "M5.8,6.1C5.8,5.713 6.113,5.4 6.5,5.4C6.886,5.4 7.2,5.713 7.2,6.1V12.3C7.2,12.686 6.886,13 6.5,13C6.113,13 5.8,12.686 5.8,12.3V6.1Z",
    "M8.25,3.9C8.25,3.514 8.563,3.2 8.95,3.2C9.337,3.2 9.65,3.514 9.65,3.9V12.3C9.65,12.687 9.337,13 8.95,13C8.563,13 8.25,12.687 8.25,12.3V3.9Z",
    "M10.7,1.7C10.7,1.313 11.014,1 11.4,1C11.787,1 12.1,1.313 12.1,1.7V12.3C12.1,12.687 11.787,13 11.4,13C11.014,13 10.7,12.687 10.7,12.3V1.7Z",
];

const FIVE_G: [&str; 2] = [
    "M3.136,2.398C3.136,2.062 3.2,1.771 3.329,1.525C3.461,1.276 3.644,1.082 3.878,0.944C4.115,0.806 4.39,0.737 4.702,0.737C5.005,0.737 5.27,0.806 5.498,0.944C5.729,1.079 5.909,1.27 6.038,1.516L5.476,1.817C5.311,1.502 5.053,1.345 4.702,1.345C4.42,1.345 4.199,1.441 4.04,1.633C3.881,1.822 3.802,2.077 3.802,2.398C3.802,2.719 3.881,2.975 4.04,3.167C4.199,3.359 4.421,3.455 4.706,3.455C4.919,3.455 5.102,3.392 5.255,3.266C5.408,3.14 5.507,2.972 5.552,2.762H4.715V2.2H6.232V2.398C6.232,2.74 6.164,3.035 6.029,3.284C5.897,3.533 5.716,3.725 5.485,3.86C5.257,3.995 4.996,4.063 4.702,4.063C4.39,4.063 4.115,3.994 3.878,3.856C3.644,3.718 3.461,3.524 3.329,3.275C3.2,3.023 3.136,2.731 3.136,2.398Z",
    "M2.341,2.983C2.341,2.833 2.296,2.713 2.206,2.623C2.119,2.53 1.996,2.483 1.837,2.483C1.729,2.483 1.627,2.504 1.531,2.546C1.435,2.588 1.36,2.647 1.306,2.722L0.811,2.452L0.941,0.8H2.831V1.381H1.472L1.414,2.087C1.582,1.967 1.774,1.907 1.99,1.907C2.194,1.907 2.369,1.954 2.516,2.047C2.666,2.14 2.782,2.267 2.863,2.429C2.944,2.591 2.984,2.777 2.984,2.987C2.984,3.191 2.941,3.376 2.854,3.541C2.767,3.703 2.638,3.83 2.467,3.923C2.296,4.016 2.083,4.063 1.828,4.063C1.573,4.063 1.343,4.001 1.139,3.878C0.935,3.752 0.776,3.574 0.662,3.343L1.193,3.091C1.265,3.226 1.354,3.326 1.459,3.392C1.567,3.455 1.69,3.487 1.828,3.487C1.987,3.487 2.111,3.44 2.201,3.347C2.294,3.254 2.341,3.133 2.341,2.983Z",
];

/// The bars, their ink's right edge at `right`, on the bar's middle `cy`;
/// gives the ink's left edge.
pub fn bars(c: &mut Canvas, t: &Theme, right: f32, cy: f32, ink: Rgba) -> f32 {
    mark(c, t, &BARS, BARS_DP, right, cy, ink)
}

/// The 5G mark, its ink's right edge at `right`; gives the ink's left edge.
pub fn five_g(c: &mut Canvas, t: &Theme, right: f32, cy: f32, ink: Rgba) -> f32 {
    let m = &t.m;
    let (vw, vh) = VIEWPORT;
    let (ink_left, ink_right, top_y, bottom_y) = FIVE_G_INK;
    // The box that makes the glyphs stand FIVE_G_GLYPH_DP tall, their ink's
    // right edge at `right` and its middle on the bar's.
    let down = m.dp(FIVE_G_GLYPH_DP) * vh / (bottom_y - top_y);
    let across = down * vw / vh;
    let left = right - across * ink_right / vw;
    let top = cy - down * (top_y + bottom_y) / 2.0 / vh - m.dp(LIFT_DP);
    for path in FIVE_G {
        icons::fill_path(c, path, (vw, vh), left, top, across, down, ink, 1.0);
    }
    left + across * ink_left / vw
}

fn mark(c: &mut Canvas, t: &Theme, paths: &[&str], tall_dp: f32, right: f32, cy: f32, ink: Rgba) -> f32 {
    let m = &t.m;
    let (vw, vh) = VIEWPORT;
    let down = m.dp(tall_dp);
    let across = down * vw / vh;
    let left = right - across;
    let top = cy - down / 2.0 - m.dp(LIFT_DP);
    for path in paths {
        icons::fill_path(c, path, (vw, vh), left, top, across, down, ink, 1.0);
    }
    left
}
