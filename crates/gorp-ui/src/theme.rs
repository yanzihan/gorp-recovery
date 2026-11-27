use crate::color::{over, Rgba};
use crate::glow::{self, Glow};

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Rgba,
    pub card: Rgba,
    pub text: Rgba,
    pub subtitle: Rgba,
    /// A row's value under its name, as One UI 9 tells it: the blue the
    /// chosen value stands in, measured off the Flip4's own language row.
    pub sub_value: Rgba,
    pub value: Rgba,
    pub section: Rgba,
    pub chevron: Rgba,
    pub accent: Rgba,
    pub track: Rgba,
    /// The pink the brightness slider's track ends in, where the extra
    /// brightness lies.
    pub brightness_hint: Rgba,
    pub switch_off: Rgba,
    pub search: Rgba,
    pub search_icon: Rgba,
    /// The home page's search pill, a step off the page it stands on.
    pub pill: Rgba,
    /// The hairline between the rows of a card, as One UI 9 rules them.
    pub rule: Rgba,
    /// What the search pill says it searches, as the stock bar sets it.
    pub search_hint: Rgba,
    pub placeholder: Rgba,
    pub badge: Rgba,
    pub avatar: Rgba,
    pub avatar_glyph: Rgba,
    pub status: Rgba,
    pub battery: BatteryInk,
    pub mono_icon: Rgba,
    pub danger: Rgba,
    pub danger_soft: Rgba,
    /// Titles and values on the parameters page and captions inside cards, a
    /// step softer than `text`.
    pub info: Rgba,
    /// Line icons on the parameters page.
    pub outline: Rgba,
    /// Captions under the About page's spec values.
    pub spec_label: Rgba,
    /// Laid over the card behind a row a finger holds down, under the
    /// row's words and icon.
    pub row_press: Rgba,
    /// Laid over the `<`, the search page's round button and the home
    /// page's search bar while a finger holds them down.
    pub button_press: Rgba,
    /// The round button at the end of a WLAN network's row, and the arrow
    /// in it.
    pub round: Rgba,
    pub round_mark: Rgba,
    /// The arrows up and down after the value of a row that opens a list of
    /// choices.
    pub updown: Rgba,
    /// A list of choices open over the page, and the shadow it casts where
    /// the shadow is whole.
    pub popup: Rgba,
    pub shadow: Rgba,
    /// The inks of the sheets a page raises over itself: the calendar that
    /// sets the date, and the wheels that set the date and the time, all
    /// sampled off the Flip4's own sheets.
    pub sheet_card: Rgba,
    /// The calendar's month and days, and the sheet's heading.
    pub sheet_text: Rgba,
    /// The weekdays' headings but Sunday's and Saturday's.
    pub sheet_label: Rgba,
    /// The days of the months on either side of the one shown.
    pub sheet_faded: Rgba,
    /// A wheel's rows that are not the one chosen.
    pub sheet_wheel_off: Rgba,
    /// The line between the sheet's two buttons.
    pub sheet_rule: Rgba,
    /// The Sunday column, its heading and its days.
    pub sheet_sunday: Rgba,
}

/// The battery over a dark picture, as the lock screen wears it: a light
/// pill, its figures dark, and a red fill for a level with no cable in.
pub const BATTERY_OVER_DARK: BatteryInk = BatteryInk {
    low: Rgba::rgb(0xe6, 0x4b, 0x3b),
    level: Rgba::rgb(255, 255, 255),
    empty: Rgba::rgb(255, 255, 255).with_alpha(117),
};

/// The same over a light picture: a dark pill and light figures.
pub const BATTERY_OVER_LIGHT: BatteryInk = BatteryInk {
    low: Rgba::rgb(0xd9, 0x3e, 0x36),
    level: Rgba::rgb(0x48, 0x48, 0x49),
    empty: Rgba::rgb(0x48, 0x48, 0x49).with_alpha(117),
};

/// The status bar battery's inks, partly see-through as the stock status
/// bar's are, so they sit on whatever page is under them.
#[derive(Clone, Copy)]
pub struct BatteryInk {
    /// What a low level fills with the cable out.
    pub low: Rgba,
    /// What any other level fills the pill with, from its left end.
    pub level: Rgba,
    /// The part the level does not reach, as One UI 9 thins the bar's own
    /// ink for it.
    pub empty: Rgba,
}

/// The About page in a theme: the moving field behind it, the version
/// line under the wordmark, and the cards that scroll over the field.
#[derive(Clone, Copy)]
pub struct Hero {
    pub glow: &'static Glow,
    /// The version line: black or white, partly see-through.
    pub version: Rgba,
    pub card: Rgba,
    pub title: Rgba,
    pub value: Rgba,
    pub chevron: Rgba,
}

/// Layout metrics measured on One UI 9's settings on a Galaxy Z Flip4,
/// in dp, converted at 480 dpi where the figures come out whole: a row
/// 156 px tall, an icon 78 px across, a divider 3 px on a card inset 47 px
/// from its edges.
#[derive(Clone, Copy)]
pub struct Metrics {
    pub w: u32,
    pub h: u32,
    pub px_per_dp: f32,
    pub margin: f32,
    pub card_radius: f32,
    pub card_gap: f32,
    pub section_block: f32,
    pub section_label_top: f32,
    pub row_h: f32,
    pub row_pad_v: f32,
    pub inner: f32,
    /// Where a row's icon starts, in from the card's edge.
    pub icon_inset: f32,
    pub icon: f32,
    pub icon_gap: f32,
    pub title_px: f32,
    pub title_x: f32,
    pub title_top: f32,
    /// Where the large title's ink stands, centred, when a pull over the
    /// top has brought it in: the stock's holds at this height however far
    /// the pull goes, measured off it.
    pub pull_title_cy: f32,
    /// The page's title in the bar at the top, beside the `<`: where its
    /// ink starts, and the type it is set at.
    pub head_title_x: f32,
    pub head_title_px: f32,
    /// Back chevron: tip x, centre y, width, height and stroke.
    pub back_x: f32,
    pub back_cy: f32,
    pub back_w: f32,
    pub back_h: f32,
    pub back_stroke: f32,
    pub stroke: f32,
    pub content_top: f32,
    pub search_h: f32,
    pub search_text_inset: f32,
    pub after_search: f32,
    pub row_title_px: f32,
    pub sub_px: f32,
    /// Explanatory text set below a card, a step larger than a row's
    /// subtitle, as One UI 9 sets it.
    pub note_px: f32,
    pub sub_gap: f32,
    pub sub_pitch: f32,
    pub label_px: f32,
    pub account_title_px: f32,
    pub account_row_h: f32,
    pub avatar: f32,
    pub avatar_inset: f32,
    pub badge_px: f32,
    pub badge_w: f32,
    pub badge_h: f32,
    pub chevron_w: f32,
    pub chevron_h: f32,
    pub chevron_inset: f32,
    pub chevron_stroke: f32,
    pub value_gap: f32,
    pub switch_w: f32,
    pub switch_h: f32,
    pub knob: f32,
    /// The slider's row: as tall as its knob, so the knob is drawn whole
    /// inside the track's hit box.
    pub slider_h: f32,
    /// The track itself, thinner than the knob and centred in the row.
    pub slider_track: f32,
    pub slider_knob: f32,
    /// The ring round the knob's white middle.
    pub slider_ring: f32,
    /// How much of the brightness slider's track its pink end takes.
    pub slider_hint: f32,
    pub status_x: f32,
    /// Where the battery ends, from the right edge.
    pub status_right: f32,
    pub status_cy: f32,
    pub status_px: f32,
    /// The foot of the status bar's band, where a pulled-down page's large
    /// title is centred from.
    pub status_bottom: f32,
}

impl Metrics {
    pub fn dp(&self, v: f32) -> f32 {
        v * self.px_per_dp
    }
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub pal: Palette,
    pub hero: Hero,
    pub m: Metrics,
    pub dark: bool,
}

impl Theme {
    /// `px_per_dp` is the panel density over 160, e.g. 3.0 at 480 dpi.
    pub fn light(w: u32, h: u32, px_per_dp: f32) -> Self {
        Theme { pal: LIGHT, hero: LIGHT_HERO, m: metrics(w, h, px_per_dp), dark: false }
    }

    pub fn dark(w: u32, h: u32, px_per_dp: f32) -> Self {
        Theme { pal: DARK, hero: DARK_HERO, m: metrics(w, h, px_per_dp), dark: true }
    }

    /// This theme with every card as it shows behind a row held down.
    pub fn pressed(&self) -> Theme {
        let mut t = *self;
        t.pal.card = over(self.pal.row_press, self.pal.card);
        t.hero.card = over(self.pal.row_press, self.hero.card);
        t
    }
}

fn metrics(w: u32, h: u32, px_per_dp: f32) -> Metrics {
    let dp = |v: f32| v * px_per_dp;
    Metrics {
        w,
        h,
        px_per_dp,
        margin: dp(10.33),
        card_radius: dp(25.67),
        card_gap: dp(20.0),
        section_block: dp(45.67),
        section_label_top: dp(23.0),
        row_h: dp(52.0),
        row_pad_v: dp(16.2),
        inner: dp(16.0),
        icon_inset: dp(17.67),
        icon: dp(26.0),
        icon_gap: dp(15.33),
        title_px: dp(32.0),
        title_x: dp(19.0),
        title_top: dp(117.7),
        pull_title_cy: dp(151.2),
        // The stock display page's own title row: the `<` ink 30.3..39.3 dp
        // across and 17.7 dp tall about 65.2 dp down, its name 61 dp in, set
        // at the size of its 16.7 dp ink.
        back_x: dp(30.3),
        back_cy: dp(65.2),
        back_w: dp(9.0),
        back_h: dp(17.7),
        back_stroke: dp(2.0),
        head_title_x: dp(61.0),
        head_title_px: dp(18.0),
        stroke: dp(2.0),
        // The page's content starts just under the bar that names it, as
        // the stock display page keeps its cards.
        content_top: dp(95.2),
        search_h: dp(43.7),
        search_text_inset: dp(43.7),
        after_search: dp(12.7),
        row_title_px: dp(16.9),
        // Fitted on the Flip4's own pages: a row's grey subtitle stands at
        // 11.1 to 11.7 dp, and the note below a card at 13.1.
        sub_px: dp(11.7),
        note_px: dp(13.1),
        sub_gap: dp(9.3),
        sub_pitch: dp(24.7),
        label_px: dp(13.2),
        account_title_px: dp(20.8),
        account_row_h: dp(85.0),
        avatar: dp(34.0),
        avatar_inset: dp(12.8),
        badge_px: dp(14.5),
        badge_w: dp(72.9),
        badge_h: dp(28.9),
        chevron_w: dp(7.7),
        chevron_h: dp(13.3),
        chevron_inset: dp(17.3),
        chevron_stroke: dp(1.15),
        value_gap: dp(11.3),
        switch_w: dp(35.0),
        switch_h: dp(20.0),
        knob: dp(15.6),
        // One UI 9's slider, measured on the Flip4's display page: a 14dp
        // track, a 20dp knob on it, and a pink end 36dp wide.
        slider_h: dp(20.0),
        slider_track: dp(14.0),
        slider_knob: dp(20.0),
        slider_ring: dp(2.0),
        slider_hint: dp(36.0),
        status_x: dp(37.0),
        status_right: dp(20.33),
        // The stock status bar's clock and marks stand about 19.5 dp down.
        status_cy: dp(19.5),
        status_px: dp(14.1),
        status_bottom: dp(33.0),
    }
}

// Sampled from the stock Settings on the Flip4's One UI 9, the cards and
// the page they stand on taken from a capture of it.
const LIGHT: Palette = Palette {
    bg: Rgba::rgb(243, 243, 245),
    // One UI 9's settings cards, a hair off white.
    card: Rgba::rgb(252, 252, 255),
    text: Rgba::rgb(0, 0, 0),
    subtitle: Rgba::rgb(0x84, 0x84, 0x87),
    sub_value: Rgba::rgb(0x2e, 0x65, 0xd4),
    value: Rgba::rgb(153, 153, 153),
    section: Rgba::rgb(143, 156, 174),
    chevron: Rgba::rgb(178, 178, 178),
    accent: Rgba::rgb(56, 122, 255),
    // The stock slider's track, sampled from One UI 9's display page.
    track: Rgba::rgb(228, 228, 232),
    // The pink the stock slider ends brightness in, sampled there.
    brightness_hint: Rgba::rgb(247, 192, 189),
    switch_off: Rgba::rgb(153, 153, 158),
    search: Rgba::rgb(229, 229, 229),
    // Sampled from the stock search pill's magnifier.
    search_icon: Rgba::rgb(153, 153, 155),
    // Sampled from One UI 9's settings page: the pill a step lighter than
    // the page, and the hairline between rows a step lighter still.
    pill: Rgba::rgb(249, 249, 249),
    rule: Rgba::rgb(228, 228, 231),
    search_hint: Rgba::rgb(132, 132, 135),
    // Black at 30%: 160 over the search field, and darker blue where it
    // crosses the cursor.
    placeholder: Rgba::rgb(0, 0, 0).with_alpha(77),
    badge: Rgba::rgb(235, 242, 254),
    avatar: Rgba::rgb(221, 223, 226),
    avatar_glyph: Rgba::rgb(255, 255, 255),
    status: Rgba::rgb(61, 61, 61),
    // The stock status bar's dark icons, sampled over light pages.
    battery: BatteryInk {
        // The red One UI 9 fills a low battery with, sampled.
        low: Rgba::rgb(217, 62, 54),
        level: Rgba::rgb(72, 72, 73),
        // The ink at 46%, as One UI 9 leaves the part the level misses.
        empty: Rgba::rgb(72, 72, 73).with_alpha(117),
    },
    // The stock caption icons' grey, sampled from One UI 9's display page.
    mono_icon: Rgba::rgb(151, 151, 151),
    danger: Rgba::rgb(230, 66, 60),
    danger_soft: Rgba::rgb(253, 236, 235),
    info: Rgba::rgb(51, 51, 51),
    outline: Rgba::rgb(102, 102, 102),
    spec_label: Rgba::rgb(127, 127, 127),
    // A white card held down goes to 225; the page under `<` goes from 243
    // to 219, the search field and its round button from 229 to 206.
    row_press: Rgba::rgb(0, 0, 0).with_alpha(30),
    button_press: Rgba::rgb(0, 0, 0).with_alpha(26),
    // Sampled from the stock WLAN page.
    round: Rgba::rgb(242, 242, 242),
    round_mark: Rgba::rgb(169, 169, 169),
    // Sampled from the stock page that adds a network; the shadow as the
    // grey it leaves on the page beside the list is fitted.
    updown: Rgba::rgb(214, 214, 214),
    popup: Rgba::rgb(255, 255, 255),
    shadow: Rgba::rgb(0, 0, 0).with_alpha(27),
    // The Flip4's own date and time sheets, sampled: the card a step off
    // the page's cards, the calendar's ink a step off black, the days of
    // the months on either side, and the line between the buttons.
    sheet_card: Rgba::rgb(237, 237, 238),
    sheet_text: Rgba::rgb(77, 77, 82),
    sheet_label: Rgba::rgb(109, 109, 113),
    sheet_faded: Rgba::rgb(174, 174, 176),
    sheet_wheel_off: Rgba::rgb(190, 190, 190),
    sheet_rule: Rgba::rgb(213, 213, 214),
    sheet_sunday: Rgba::rgb(217, 62, 54),
};

const DARK: Palette = Palette {
    bg: Rgba::rgb(0, 0, 0),
    card: Rgba::rgb(23, 23, 26),
    text: Rgba::rgb(237, 237, 237),
    subtitle: Rgba::rgb(0xa3, 0xa3, 0xa7),
    sub_value: Rgba::rgb(0x7e, 0xa6, 0xf0),
    value: Rgba::rgb(128, 128, 128),
    section: Rgba::rgb(107, 113, 134),
    chevron: Rgba::rgb(77, 77, 77),
    accent: Rgba::rgb(84, 136, 248),
    track: Rgba::rgb(46, 46, 46),
    // The light theme's pink at 47%: the track shows through it, as the
    // stock dark page keeps it dim.
    brightness_hint: Rgba::rgb(247, 192, 189).with_alpha(120),
    switch_off: Rgba::rgb(58, 58, 58),
    search: Rgba::rgb(28, 28, 28),
    search_icon: Rgba::rgb(163, 163, 167),
    // One UI 9's dark pill and the hairline between rows, sampled.
    pill: Rgba::rgb(32, 32, 33),
    rule: Rgba::rgb(58, 58, 61),
    search_hint: Rgba::rgb(163, 163, 167),
    // White at 36%: 110 over the search field.
    placeholder: Rgba::rgb(255, 255, 255).with_alpha(92),
    badge: Rgba::rgb(29, 40, 64),
    avatar: Rgba::rgb(51, 51, 51),
    avatar_glyph: Rgba::rgb(140, 140, 140),
    status: Rgba::rgb(224, 224, 224),
    // The stock status bar's light icons, sampled over black and over the
    // lock screen's wallpaper.
    battery: BatteryInk {
        low: Rgba::rgb(230, 75, 59),
        level: Rgba::rgb(255, 255, 255),
        // As the light theme's, white at 46%.
        empty: Rgba::rgb(255, 255, 255).with_alpha(117),
    },
    mono_icon: Rgba::rgb(110, 110, 110),
    danger: Rgba::rgb(255, 92, 84),
    danger_soft: Rgba::rgb(52, 24, 24),
    info: Rgba::rgb(214, 214, 214),
    outline: Rgba::rgb(140, 140, 140),
    spec_label: Rgba::rgb(128, 128, 128),
    // White as strong as the black in the light theme.
    row_press: Rgba::rgb(255, 255, 255).with_alpha(30),
    button_press: Rgba::rgb(255, 255, 255).with_alpha(26),
    // As far from the card as the light theme's are from its own.
    round: Rgba::rgb(41, 41, 41),
    round_mark: Rgba::rgb(118, 118, 118),
    // The arrows as much softer than the chevron as in the light theme; the
    // list a step lighter than the cards it opens over, and its shadow
    // darker, for it to show on them.
    updown: Rgba::rgb(54, 54, 54),
    popup: Rgba::rgb(41, 41, 41),
    shadow: Rgba::rgb(0, 0, 0).with_alpha(77),
    // The dark sheets the stock's turn into: the card a step off black, its
    // inks as far from it as the light theme's are from its own.
    sheet_card: Rgba::rgb(31, 31, 33),
    sheet_text: Rgba::rgb(228, 228, 232),
    sheet_label: Rgba::rgb(158, 158, 163),
    sheet_faded: Rgba::rgb(92, 92, 96),
    sheet_wheel_off: Rgba::rgb(110, 110, 114),
    sheet_rule: Rgba::rgb(56, 56, 59),
    sheet_sunday: Rgba::rgb(230, 96, 88),
};

// Sampled from the stock「我的设备」page: in light mode the cards are
// the ordinary settings cards; in dark mode they are white at low opacity
// over the field.
const LIGHT_HERO: Hero = Hero {
    glow: &glow::LIGHT,
    version: Rgba::rgb(0, 0, 0).with_alpha(153),
    card: LIGHT.card,
    title: LIGHT.text,
    value: LIGHT.value,
    chevron: LIGHT.chevron,
};

const DARK_HERO: Hero = Hero {
    glow: &glow::DARK,
    version: Rgba::rgb(255, 255, 255).with_alpha(153),
    card: Rgba::rgb(255, 255, 255).with_alpha(36),
    title: Rgba::rgb(244, 245, 248),
    value: Rgba::rgb(157, 161, 188),
    chevron: Rgba::rgb(118, 122, 160),
};
