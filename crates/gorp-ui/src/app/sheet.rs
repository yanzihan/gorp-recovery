//! The sheets the pages raise over themselves, as the phone's own settings
//! raise them: the calendar that sets the date, the three wheels its
//! heading turns it into, and the two wheels that set the time. Every
//! measurement here is off the Flip4's own sheets, at 3 px to the dp.

use super::*;

/// How many days a month of `y` has.
fn days_in(y: i32, mo: i8) -> i8 {
    let next = if mo == 12 {
        jiff::civil::Date::new(y as i16 + 1, 1, 1)
    } else {
        jiff::civil::Date::new(y as i16, mo + 1, 1)
    };
    let next = next.expect("the calendar has the first of the next month");
    next.yesterday().expect("the day before a month's first is in the calendar").day()
}

/// The weekday a month's first day stands on, 0 for Sunday.
fn first_weekday(y: i32, mo: i8) -> i8 {
    let first = jiff::civil::Date::new(y as i16, mo, 1).expect("the calendar has the first of every month");
    first.weekday().to_sunday_zero_offset()
}

/// The date in the grid's `cell`: the month shown fills the middle of it,
/// and the months on either side take the cells it does not reach.
fn cell_date(y: i32, mo: i8, cell: i32) -> (i32, i8, i8) {
    let first = jiff::civil::Date::new(y as i16, mo, 1).expect("the calendar has the first of every month");
    let away = cell - first_weekday(y, mo) as i32;
    let day = first.checked_add(jiff::Span::new().days(away as i64)).expect("the grid's days are dates");
    (day.year() as i32, day.month(), day.day())
}

/// The years the year wheel turns through.
const YEAR_FROM: i32 = 1900;
const YEAR_TO: i32 = 2100;

/// A sheet open over the page: the calendar, with the day it shows chosen;
/// the three wheels the calendar's heading raises; or the two wheels that
/// set the time. Each wheel stands as a float index into its rows, and
/// holds the wheel a finger turns: which, where it took hold and where it
/// stood.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Sheet {
    Date { y: i32, mo: i8, d: i8 },
    DateWheels { y: i32, mo: i8, d: i8, pos: [f32; 3], drag: Option<(usize, f32, f32)> },
    Time { h: i8, mi: i8, pos: [f32; 2], drag: Option<(usize, f32, f32)> },
}

/// How tall each sheet stands, in dp, how far its card stands in from the
/// panel's sides and foot, and how round its corners are.
const DATE_SHEET_DP: f32 = 370.0;
const TIME_SHEET_DP: f32 = 303.0;
const SHEET_SIDE_DP: f32 = 10.0;
const SHEET_FOOT_DP: f32 = 23.0;
const SHEET_RADIUS_DP: f32 = 26.0;
/// The month's row, and the time sheet's title, their middles from the
/// card's top.
const HEAD_DP: f32 = 37.8;
/// The arrows' middles, from the card's sides, and how they are drawn.
const CHEVRON_X_DP: f32 = 32.8;
const CHEVRON_RIGHT_X_DP: f32 = 33.2;
const CHEVRON_W_DP: f32 = 6.67;
const CHEVRON_H_DP: f32 = 12.0;
const CHEVRON_STROKE_DP: f32 = 3.33;
/// The arrow after the month, and the room it keeps from it.
const TRI_W_DP: f32 = 8.67;
const TRI_H_DP: f32 = 6.0;
const TRI_GAP_DP: f32 = 6.6;
/// The calendar's parts, from the card's top: the week's heading and the
/// first week; then the pitch of the rows and of the days' columns, the
/// first column's stand, and a day's disc.
const WEEK_DP: f32 = 83.2;
const WEEK_ONE_DP: f32 = 121.8;
const ROW_PITCH_DP: f32 = 32.0;
const COL_PITCH_DP: f32 = 44.0;
const COL_ONE_DP: f32 = 36.7;
const DISC_DP: f32 = 27.0;
/// The buttons: their middles from the card's foot, how far either stands
/// from the card's middle, and the band a finger answers in.
const BUTTONS_MID_DP: f32 = 36.8;
const BUTTON_X_DP: f32 = 73.3;
const BUTTON_BAND_DP: f32 = 22.0;
const DIVIDER_H_DP: f32 = 16.0;
/// The wheels: a row's pitch, and the chosen row's middle from the card's
/// top — lower in the date's taller card than in the time's.
const ROW_DP: f32 = 54.7;
const WHEEL_MID_DP: f32 = 148.5;
const DATE_WHEEL_MID_DP: f32 = 182.5;
/// The wheels' columns' middles, from the card's left.
const HOUR_X_DP: f32 = 96.3;
const MINUTE_X_DP: f32 = 243.5;
const YEAR_X_DP: f32 = 84.9;
const MONTH_X_DP: f32 = 180.0;
const DAY_X_DP: f32 = 270.1;
/// The sizes the sheets' words are set in, fitted on the Flip4's own ink.
const MONTH_PX_DP: f32 = 16.5;
/// The month's name sits a shade lower than the arrows beside it, as the
/// stock's does.
const MONTH_DY_DP: f32 = 1.2;
const WEEKDAY_PX_DP: f32 = 10.4;
const DAY_PX_DP: f32 = 14.5;
const BUTTON_PX_DP: f32 = 16.3;
const TITLE_PX_DP: f32 = 16.3;
const WHEEL_PX_DP: f32 = 27.4;
const DATE_WHEEL_PX_DP: f32 = 23.6;
const YEAR_PX_DP: f32 = 27.0;
const COLON_PX_DP: f32 = 32.1;
/// Where the colon's dots fall about a row's middle.
const COLON_DY_DP: f32 = -2.8;

/// How many hours the hour wheel holds: the day's whole 24, or the 12 the
/// twelve-hour clock shows.
fn hour_count(hour24: bool) -> i32 {
    if hour24 { 24 } else { 12 }
}

/// The hour the wheel index `at` stands for. On the twelve-hour clock the
/// half of the day `h` is in is kept, so the wheel turns the hands without
/// moving the day.
fn hour_at(at: i32, hour24: bool, h: i8) -> i8 {
    if hour24 {
        at.rem_euclid(24) as i8
    } else {
        let shown = at.rem_euclid(12) + 1;
        (shown % 12 + if h >= 12 { 12 } else { 0 }) as i8
    }
}

/// The index the hour wheel stands at to show `h`.
fn hour_index(h: i8, hour24: bool) -> f32 {
    if hour24 {
        h as f32
    } else {
        (if h % 12 == 0 { 12 } else { h % 12 }) as f32 - 1.0
    }
}

/// A wheel's three rows: each one's value, and how many rows it stands
/// from the chosen one. Values run round, as a wheel's do.
fn rows_round(at: f32, count: i32) -> [(i32, i32); 3] {
    let base = at.round() as i32;
    let mut rows = [(0, 0); 3];
    for (slot, k) in (-1..=1).enumerate() {
        rows[slot] = ((base + k).rem_euclid(count), k);
    }
    rows
}

impl App {
    /// Raise the calendar over the page shown, for the preview's sake.
    pub fn show_date_sheet(&mut self) {
        let (y, mo, d, _, _) = self.state.clock_parts;
        self.open_sheet(Sheet::Date { y, mo, d });
    }

    /// Raise the date's three wheels over the page shown, for the preview's sake.
    pub fn show_date_wheels(&mut self) {
        let (y, mo, d, _, _) = self.state.clock_parts;
        self.open_sheet(self.date_wheels(y, mo, d));
    }

    /// Raise the wheels over the page shown, for the preview's sake.
    pub fn show_time_sheet(&mut self) {
        let (_, _, _, h, mi) = self.state.clock_parts;
        self.open_sheet(self.time_sheet(h, mi));
    }

    /// The two wheels, standing at the time given, the hours where the
    /// clock in use shows them.
    pub(super) fn time_sheet(&self, h: i8, mi: i8) -> Sheet {
        Sheet::Time { h, mi, pos: [hour_index(h, self.state.hour24), mi as f32], drag: None }
    }

    /// The three wheels, standing at the date given.
    fn date_wheels(&self, y: i32, mo: i8, d: i8) -> Sheet {
        let y = y.clamp(YEAR_FROM, YEAR_TO);
        Sheet::DateWheels {
            y,
            mo,
            d,
            pos: [(y - YEAR_FROM) as f32, (mo - 1) as f32, (d - 1) as f32],
            drag: None,
        }
    }

    /// Raise a sheet over the page shown.
    pub(super) fn open_sheet(&mut self, sheet: Sheet) {
        self.sheet = Some(sheet);
        self.dirty = true;
    }

    /// The card the sheet stands in: as wide as the page less its sides,
    /// and its foot a little above the panel's.
    fn card(&self, t: &Theme) -> Rect {
        let m = &t.m;
        let tall = match self.sheet {
            Some(Sheet::Time { .. }) => m.dp(TIME_SHEET_DP),
            _ => m.dp(DATE_SHEET_DP),
        };
        let side = m.dp(SHEET_SIDE_DP);
        let bottom = m.h as f32 - m.dp(SHEET_FOOT_DP);
        Rect::new(side, bottom - tall, m.w as f32 - side * 2.0, tall)
    }

    /// Where the sheet's card starts, on the panel.
    fn sheet_top(&self, t: &Theme) -> f32 {
        self.card(t).y
    }

    /// The buttons' middles and the line between them: 取消 at the card's
    /// left of the middle, 完成 at its right.
    fn sheet_buttons(&self, t: &Theme) -> (f32, f32, Rect) {
        let m = &t.m;
        let card = self.card(t);
        let y = card.y + card.h - m.dp(BUTTONS_MID_DP);
        let (cancel, done) = (card.x + card.w / 2.0 - m.dp(BUTTON_X_DP), card.x + card.w / 2.0 + m.dp(BUTTON_X_DP));
        let rule = Rect::new(card.x + card.w / 2.0 - m.dp(0.5), y - m.dp(DIVIDER_H_DP) / 2.0, m.dp(1.0), m.dp(DIVIDER_H_DP));
        (cancel, done, rule)
    }

    /// The month's row: its middle, and the arrows' middles either side.
    fn month_row(&self, t: &Theme) -> (f32, f32, f32) {
        let m = &t.m;
        let card = self.card(t);
        let cy = card.y + m.dp(HEAD_DP);
        (cy, card.x + m.dp(CHEVRON_X_DP), card.x + card.w - m.dp(CHEVRON_RIGHT_X_DP))
    }

    /// The grid's first column and first week, and the pitch of its columns
    /// and rows.
    fn grid(&self, t: &Theme) -> (f32, f32, f32, f32) {
        let m = &t.m;
        let card = self.card(t);
        (card.x + m.dp(COL_ONE_DP), card.y + m.dp(WEEK_ONE_DP), m.dp(COL_PITCH_DP), m.dp(ROW_PITCH_DP))
    }

    /// The middle of a wheel's chosen row.
    fn wheel_mid(&self, t: &Theme, dated: bool) -> f32 {
        let m = &t.m;
        self.card(t).y + m.dp(if dated { DATE_WHEEL_MID_DP } else { WHEEL_MID_DP })
    }

    /// The wheels' places, as the sheet stands.
    fn wheel_pos(&self) -> [f32; 3] {
        match self.sheet {
            Some(Sheet::DateWheels { pos, .. }) => pos,
            Some(Sheet::Time { pos, .. }) => [pos[0], pos[1], 0.0],
            _ => [0.0; 3],
        }
    }

    /// Draw the sheet, if one stands, over the page it was raised from.
    pub(super) fn compose_sheet(&mut self, out: &mut Canvas, t: &Theme, f: &Fonts) {
        let Some(sheet) = self.sheet else { return };
        let m = &t.m;
        let l = self.state.lang;
        // The page under it goes a shade grey, as the stock's does.
        out.dim(0.82);
        let card = self.card(t);
        out.fill_round_rect(card.x, card.y, card.w, card.h, m.dp(SHEET_RADIUS_DP), t.pal.sheet_card);
        let (cancel, done, rule) = self.sheet_buttons(t);
        for (cx, said) in [(cancel, l.pick(["取消", "取消", "Cancel"])), (done, l.pick(["完成", "完成", "Done"]))] {
            out.text_center(&f.page, said, cx, rule.y + rule.h / 2.0, m.dp(BUTTON_PX_DP), t.pal.text);
        }
        out.fill_rect(rule.x, rule.y, rule.w, rule.h, t.pal.sheet_rule);
        match sheet {
            Sheet::Date { y, mo, d } => self.compose_calendar(out, t, f, y, mo, d),
            Sheet::DateWheels { y, mo, pos, .. } => {
                self.compose_month_head(out, t, f, y, mo, true);
                let mid = self.wheel_mid(t, true);
                let px = m.dp(DATE_WHEEL_PX_DP);
                let days = days_in(y, mo) as i32;
                let wheels = [(YEAR_X_DP, pos[0], YEAR_TO - YEAR_FROM + 1, 0), (MONTH_X_DP, pos[1], 12, 1), (DAY_X_DP, pos[2], days, 2)];
                for (x, at, count, which) in wheels {
                    let words = rows_round(at, count).map(|(value, k)| {
                        let said = match which {
                            0 => format!("{}年", YEAR_FROM + value),
                            1 => format!("{:02}月", value + 1),
                            _ => format!("{:02}日", value + 1),
                        };
                        (Some(said), k)
                    });
                    let px = if which == 0 { m.dp(YEAR_PX_DP) } else { px };
                    wheel(out, t, f, card.x + m.dp(x), mid, px, words);
                }
            }
            Sheet::Time { pos, .. } => {
                let (cy, left) = (card.y + m.dp(HEAD_DP), card.x + m.dp(24.0));
                out.text_vc(&f.page, l.pick(["设置时间", "設定時間", "Set time"]), left, cy, m.dp(TITLE_PX_DP), t.pal.text, None);
                let mid = self.wheel_mid(t, false);
                let px = m.dp(WHEEL_PX_DP);
                // The hours run as far as the clock in use shows them: the
                // day's 24, or the 12 of the twelve-hour clock.
                let hours = hour_count(self.state.hour24);
                for (x, at, count, first) in [(HOUR_X_DP, pos[0], hours, if hours == 12 { 1 } else { 0 }), (MINUTE_X_DP, pos[1], 60, 0)] {
                    let words = rows_round(at, count).map(|(value, k)| (Some(format!("{:02}", value + first)), k));
                    wheel(out, t, f, card.x + m.dp(x), mid, px, words);
                }
                out.text_center(&f.label, ":", card.x + card.w / 2.0, mid + m.dp(COLON_DY_DP), m.dp(COLON_PX_DP), t.pal.text);
            }
        }
    }

    /// The calendar: its month's row, the week's headings and its days.
    fn compose_calendar(&mut self, out: &mut Canvas, t: &Theme, f: &Fonts, y: i32, mo: i8, d: i8) {
        let m = &t.m;
        let card = self.card(t);
        let (cy, left, right) = self.month_row(t);
        // The arrows that step the month: two strokes from the outer ends
        // to the point, as thick as the stock's.
        let (w, h, stroke) = (m.dp(CHEVRON_W_DP), m.dp(CHEVRON_H_DP), m.dp(CHEVRON_STROKE_DP));
        for (cx, way) in [(left, 1.0), (right, -1.0)] {
            let (near, far) = (cx + way * (w / 2.0 - stroke / 2.0), cx - way * (w / 2.0 - stroke / 2.0));
            let reach = h / 2.0 - stroke / 2.0;
            out.line(near, cy - reach, far, cy, stroke, t.pal.sheet_text);
            out.line(far, cy, near, cy + reach, stroke, t.pal.sheet_text);
        }
        self.compose_month_head(out, t, f, y, mo, false);
        let labels: [&str; 7] = match self.state.lang {
            Lang::En => ["S", "M", "T", "W", "T", "F", "S"],
            _ => ["日", "一", "二", "三", "四", "五", "六"],
        };
        let (first, week, pitch, row) = self.grid(t);
        for (k, said) in labels.iter().enumerate() {
            let colour = match k {
                0 => t.pal.sheet_sunday,
                6 => t.pal.sub_value,
                _ => t.pal.sheet_label,
            };
            out.text_center(&f.label, said, first + pitch * k as f32, card.y + m.dp(WEEK_DP), m.dp(WEEKDAY_PX_DP), colour);
        }
        let disc = m.dp(DISC_DP) / 2.0;
        for cell in 0..42i32 {
            let (yy, mm, dd) = cell_date(y, mo, cell);
            let (col, line) = ((cell % 7) as f32, (cell / 7) as f32);
            let (cx, cy) = (first + pitch * col, week + row * line);
            let here = yy == y && mm == mo;
            let chosen = here && dd == d;
            if chosen {
                out.fill_circle(cx, cy, disc, t.pal.accent);
            }
            let colour = match (chosen, here, col as i32) {
                (true, _, _) => Rgba::rgb(255, 255, 255),
                (_, false, _) => t.pal.sheet_faded,
                (_, _, 0) => t.pal.sheet_sunday,
                (_, _, 6) => t.pal.sub_value,
                _ => t.pal.sheet_text,
            };
            out.text_center(&f.label, &dd.to_string(), cx, cy, m.dp(DAY_PX_DP), colour);
        }
    }

    /// The month's name and the arrow after it, which the calendar's
    /// heading taps: it points down over the calendar, up over the wheels.
    fn compose_month_head(&self, out: &mut Canvas, t: &Theme, f: &Fonts, y: i32, mo: i8, up: bool) {
        let m = &t.m;
        let card = self.card(t);
        let (cy, centre) = (card.y + m.dp(HEAD_DP), card.x + card.w / 2.0);
        let title = match self.state.lang {
            Lang::En => format!("{} {}", month_name(mo), y),
            _ => format!("{y}年{mo}月"),
        };
        let px = m.dp(MONTH_PX_DP);
        let (w, tri) = (out.text_width(&f.label, &title, px), m.dp(TRI_W_DP));
        let start = centre - (w + m.dp(TRI_GAP_DP) + tri) / 2.0;
        out.text_vc(&f.label, &title, start, cy + m.dp(MONTH_DY_DP), px, t.pal.sheet_text, None);
        triangle(out, start + w + m.dp(TRI_GAP_DP) + tri / 2.0, cy, tri, m.dp(TRI_H_DP), up, t.pal.sheet_text);
    }

    /// A touch on the glass while a sheet stands: what it does, or nothing
    /// where the sheet does not answer there.
    pub(super) fn sheet_touch(&mut self, ev: Touch, t: &Theme) -> Vec<Effect> {
        let Some(sheet) = self.sheet else { return Vec::new() };
        let m = &t.m;
        let card = self.card(t);
        match ev {
            Touch::Down(x, y) => {
                if y < self.sheet_top(t) {
                    // A finger on the grey page puts the sheet away.
                    self.sheet = None;
                    self.dirty = true;
                    return Vec::new();
                }
                // The buttons stand at the card's foot: 完成 sets the clock,
                // 取消 only puts the sheet away, and both tap the motor as
                // the stock's do.
                let (_, _, rule) = self.sheet_buttons(t);
                let band = Rect::new(card.x, rule.y + rule.h / 2.0 - m.dp(BUTTON_BAND_DP), card.w, m.dp(BUTTON_BAND_DP) * 2.0);
                if band.contains(x, y) {
                    let mut fx = Vec::new();
                    if self.state.vibrate {
                        fx.push(Effect::Haptic);
                    }
                    if x > card.x + card.w / 2.0 {
                        fx.extend(self.sheet_done());
                    } else {
                        self.sheet = None;
                        self.dirty = true;
                    }
                    return fx;
                }
                match sheet {
                    Sheet::Date { y: year, mo, d } => {
                        let changed = self.touch_calendar(t, x, y, year, mo, d);
                        self.motor(changed)
                    }
                    Sheet::DateWheels { y: year, mo, d, .. } => {
                        if self.heading_hit(t, x, y) {
                            // The arrow points up over the wheels: tapping
                            // it brings the calendar back.
                            self.sheet = Some(Sheet::Date { y: year, mo, d });
                            self.dirty = true;
                            Vec::new()
                        } else {
                            self.grab_wheel(t, x, y, true, 3)
                        }
                    }
                    Sheet::Time { .. } => self.grab_wheel(t, x, y, false, 2),
                }
            }
            Touch::Move(_, y) => {
                if let Some((which, from, start)) = self.drag() {
                    let row = m.dp(ROW_DP);
                    // Each row the wheel comes to taps the motor, so a
                    // finger knows where it has got to.
                    let moved = self.turn_wheel(which, start - (y - from) / row);
                    self.motor(moved)
                } else {
                    Vec::new()
                }
            }
            Touch::Up => {
                if let Some((which, ..)) = self.drag() {
                    // Let go, a wheel comes to rest on the row nearest.
                    let moved = self.turn_wheel(which, self.wheel_pos()[which].round());
                    self.release_wheel();
                    self.motor(moved)
                } else {
                    Vec::new()
                }
            }
        }
    }

    /// The motor's tap for a sheet's answer that changed something, when
    /// touch vibration is on: its wheels answer row by row, and its calendar
    /// day by day, as the stock's do.
    fn motor(&self, changed: bool) -> Vec<Effect> {
        if changed && self.state.vibrate {
            vec![Effect::Haptic]
        } else {
            Vec::new()
        }
    }

    /// A tap while the calendar stands: the arrows step the month, the
    /// heading turns it into the wheels, and a cell chooses its day. Gives
    /// whether it changed the day shown, for the motor to tap.
    fn touch_calendar(&mut self, t: &Theme, x: f32, y: f32, year: i32, mo: i8, d: i8) -> bool {
        let m = &t.m;
        let (cy, left, right) = self.month_row(t);
        let reach = m.dp(24.0);
        let step = if (x - left).abs() < reach && (y - cy).abs() < reach {
            -1
        } else if (x - right).abs() < reach && (y - cy).abs() < reach {
            1
        } else {
            0
        };
        if step != 0 {
            let (mut year, mut mo) = (year, mo + step);
            if mo < 1 {
                mo = 12;
                year -= 1;
            } else if mo > 12 {
                mo = 1;
                year += 1;
            }
            let d = d.min(days_in(year, mo));
            self.sheet = Some(Sheet::Date { y: year, mo, d });
            self.dirty = true;
            return true;
        }
        // A finger on the month, or on the arrow after it, turns the
        // calendar into the three wheels.
        if self.heading_hit(t, x, y) {
            self.sheet = Some(self.date_wheels(year, mo, d));
            self.dirty = true;
            return false;
        }
        let (first, week, pitch, row) = self.grid(t);
        let (col, line) = (((x - first) / pitch).round(), ((y - week) / row).round());
        if (0.0..7.0).contains(&col) && (0.0..6.0).contains(&line) {
            let (yy, mm, dd) = cell_date(year, mo, line as i32 * 7 + col as i32);
            self.sheet = Some(Sheet::Date { y: yy, mo: mm, d: dd });
            self.dirty = true;
            return (yy, mm, dd) != (year, mo, d);
        }
        false
    }

    /// Whether a finger stands on the sheet's heading, which turns the
    /// calendar into the wheels and back.
    fn heading_hit(&self, t: &Theme, x: f32, y: f32) -> bool {
        let m = &t.m;
        let card = self.card(t);
        let (cy, ..) = self.month_row(t);
        (x - (card.x + card.w / 2.0)).abs() < m.dp(62.0) && (y - cy).abs() < m.dp(24.0)
    }

    /// A finger held on a wheel: turn it to the row the finger points at,
    /// and hold it from there.
    fn grab_wheel(&mut self, t: &Theme, x: f32, y: f32, dated: bool, count: usize) -> Vec<Effect> {
        let m = &t.m;
        let card = self.card(t);
        let mid = self.wheel_mid(t, dated);
        if (y - mid).abs() > m.dp(ROW_DP) * 1.6 {
            return Vec::new();
        }
        let centres: &[f32] = if dated { &[YEAR_X_DP, MONTH_X_DP, DAY_X_DP] } else { &[HOUR_X_DP, MINUTE_X_DP] };
        let mut pick: Option<(usize, f32)> = None;
        for (which, at) in centres.iter().enumerate().take(count) {
            let away = (x - (card.x + m.dp(*at))).abs();
            if away < m.dp(46.0) && pick.is_none_or(|(_, near)| away < near) {
                pick = Some((which, away));
            }
        }
        let Some((which, _)) = pick else { return Vec::new() };
        let row = m.dp(ROW_DP);
        let at = self.wheel_pos()[which].round() + ((y - mid) / row).round();
        let moved = self.turn_wheel(which, at);
        self.hold_wheel(which, y, at);
        self.motor(moved)
    }

    /// Keep hold of wheel `which` from `y` on, standing where it was turned.
    fn hold_wheel(&mut self, which: usize, from: f32, at: f32) {
        self.sheet = match self.sheet {
            Some(Sheet::DateWheels { y, mo, d, pos, .. }) => Some(Sheet::DateWheels { y, mo, d, pos, drag: Some((which, from, at)) }),
            Some(Sheet::Time { h, mi, pos, .. }) => Some(Sheet::Time { h, mi, pos, drag: Some((which, from, at)) }),
            other => other,
        };
    }

    /// Let go of the wheel a finger held.
    fn release_wheel(&mut self) {
        self.sheet = match self.sheet {
            Some(Sheet::DateWheels { y, mo, d, pos, .. }) => Some(Sheet::DateWheels { y, mo, d, pos, drag: None }),
            Some(Sheet::Time { h, mi, pos, .. }) => Some(Sheet::Time { h, mi, pos, drag: None }),
            other => other,
        };
    }

    /// The wheel a finger holds, and where it took hold.
    fn drag(&self) -> Option<(usize, f32, f32)> {
        match self.sheet {
            Some(Sheet::DateWheels { drag, .. }) | Some(Sheet::Time { drag, .. }) => drag,
            _ => None,
        }
    }

    /// Turn wheel `which` to stand at `at`, keeping the date or the time
    /// the other wheels hold: a day the month it turns to does not reach
    /// falls back to the month's last. Gives whether the row it stands on
    /// changed.
    fn turn_wheel(&mut self, which: usize, at: f32) -> bool {
        let was = self.wheel_pos()[which].round();
        self.sheet = match self.sheet {
            Some(Sheet::DateWheels { mut pos, drag, .. }) => {
                pos[which] = at;
                let year = (YEAR_FROM + pos[0].round() as i32).clamp(YEAR_FROM, YEAR_TO);
                pos[0] = (year - YEAR_FROM) as f32;
                let mo = (pos[1].round() as i32).rem_euclid(12) as i8 + 1;
                pos[1] = pos[1].round().rem_euclid(12.0);
                // The day wheel runs round its month's days, as the stock's
                // does; a day the month it turns to does not hold falls back
                // to that month's last.
                let last = days_in(year, mo) as f32;
                pos[2] = if which == 2 { pos[2].rem_euclid(last) } else { pos[2].clamp(0.0, last - 1.0) };
                let d = pos[2].round() as i8 + 1;
                Some(Sheet::DateWheels { y: year, mo, d, pos, drag })
            }
            Some(Sheet::Time { h: was, mi: _, mut pos, drag }) => {
                pos[which] = at;
                let h = hour_at(pos[0].round() as i32, self.state.hour24, was);
                let mi = (pos[1].round() as i32).rem_euclid(60) as i8;
                Some(Sheet::Time { h, mi, pos, drag })
            }
            other => other,
        };
        self.dirty = true;
        self.wheel_pos()[which].round() != was
    }

    /// Set the clock to what the sheet was left at, and put it away.
    fn sheet_done(&mut self) -> Vec<Effect> {
        let Some(sheet) = self.sheet else { return Vec::new() };
        let (y, mo, d, h, mi) = self.state.clock_parts;
        let (y, mo, d, h, mi) = match sheet {
            Sheet::Date { y, mo, d } => (y, mo, d, h, mi),
            Sheet::DateWheels { y, mo, d, .. } => (y, mo, d, h, mi),
            Sheet::Time { h, mi, .. } => (y, mo, d, h, mi),
        };
        self.sheet = None;
        self.dirty = true;
        let zone = self.state.time_zone;
        let mut day = d;
        let at = loop {
            if let Some(at) = fmt::unix_at(y, mo, day, h, mi, zone) {
                break Some(at);
            }
            if day <= 1 {
                break None;
            }
            day -= 1;
        };
        at.map(Effect::SetClock).into_iter().collect()
    }
}

/// A wheel's rows about its chosen one: the chosen row in black and the
/// face the stock sets it in, the others grey and lighter.
fn wheel(out: &mut Canvas, t: &Theme, f: &Fonts, cx: f32, mid: f32, px: f32, rows: [(Option<String>, i32); 3]) {
    for (said, k) in rows {
        let Some(said) = said else { continue };
        let y = mid + t.m.dp(ROW_DP) * k as f32;
        let (face, colour) = if k == 0 { (&f.page, t.pal.text) } else { (&f.label, t.pal.sheet_wheel_off) };
        out.text_center(face, &said, cx, y, px, colour);
    }
}

/// A filled triangle easing its edges: the arrow after the month, pointing
/// down unless `up` is asked.
fn triangle(out: &mut Canvas, cx: f32, cy: f32, w: f32, h: f32, up: bool, color: Rgba) {
    let (top, bottom) = (cy - h / 2.0, cy + h / 2.0);
    let reach = |y: f32| {
        let t = if up { (y - top) / h } else { (bottom - y) / h };
        w / 2.0 * t.clamp(0.0, 1.0)
    };
    for py in top.floor() as i32..bottom.ceil() as i32 {
        let y = py as f32 + 0.5;
        let half = reach(y);
        if half <= 0.0 {
            continue;
        }
        let (x0, x1) = (cx - half, cx + half);
        for px in x0.floor() as i32..x1.ceil() as i32 {
            let cover = (x1.min(px as f32 + 1.0) - x0.max(px as f32)).clamp(0.0, 1.0);
            if cover > 0.0 {
                out.blend(px, py, color, cover);
            }
        }
    }
}

/// A month's name in English.
fn month_name(mo: i8) -> &'static str {
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]
        .get((mo - 1) as usize)
        .copied()
        .unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::testing::{fonts, info, PPD, H, W};

    /// The date page with the calendar raised over it, as the page raises
    /// it when its date row is tapped.
    fn calendar(f: &Fonts, i: &DeviceInfo) -> App {
        let mut app = App::new(Screen::DateTime, W, H, PPD);
        app.frame(f, i);
        app.state.clock_parts = (2026, 11, 27, 6, 28);
        app.show_date_sheet();
        app
    }

    #[test]
    fn the_grid_shows_the_months_about_the_one_it_sets() {
        // November 2026 starts on a Sunday, so it fills the first five
        // weeks and December takes the last.
        assert_eq!(cell_date(2026, 11, 0), (2026, 11, 1));
        assert_eq!(cell_date(2026, 11, 29), (2026, 11, 30));
        assert_eq!(cell_date(2026, 11, 30), (2026, 12, 1));
        assert_eq!(cell_date(2026, 11, 41), (2026, 12, 12));
        // September 2026 starts on a Tuesday, so August takes the first two.
        assert_eq!(cell_date(2026, 9, 0), (2026, 8, 30));
        assert_eq!(cell_date(2026, 9, 2), (2026, 9, 1));
    }

    #[test]
    fn a_day_of_a_month_beside_the_one_shown_turns_the_calendar_to_it() {
        let (f, i) = (fonts(), info());
        let mut app = calendar(&f, &i);
        let t = app.theme();
        let (first, week, pitch, row) = app.grid(&t);
        // The third cell of the fifth week: December the 1st.
        let (x, y) = (first + pitch * 2.0, week + row * 4.0);
        app.touch(Touch::Down(x, y), &f, 0);
        assert_eq!(app.sheet, Some(Sheet::Date { y: 2026, mo: 12, d: 1 }), "the calendar turns to December");
        let done = app.sheet_buttons(&t).1;
        let fx = app.touch(Touch::Down(done, t.m.h as f32 - t.m.dp(SHEET_FOOT_DP) - t.m.dp(BUTTONS_MID_DP)), &f, 0);
        assert_eq!(fx.len(), 2, "the motor taps, and the clock is set");
        assert_eq!(app.sheet, None, "the sheet goes away");
    }

    #[test]
    fn the_heading_turns_the_calendar_into_the_three_wheels_and_back() {
        let (f, i) = (fonts(), info());
        let mut app = calendar(&f, &i);
        let t = app.theme();
        let (cy, ..) = app.month_row(&t);
        let centre = app.card(&t).x + app.card(&t).w / 2.0;
        app.touch(Touch::Down(centre, cy), &f, 0);
        assert_eq!(app.sheet, Some(Sheet::DateWheels { y: 2026, mo: 11, d: 27, pos: [126.0, 10.0, 26.0], drag: None }));
        app.touch(Touch::Down(centre, cy), &f, 0);
        assert_eq!(app.sheet, Some(Sheet::Date { y: 2026, mo: 11, d: 27 }), "tapping it again brings the calendar back");
    }

    #[test]
    fn a_day_the_month_turns_away_from_falls_back_to_its_last() {
        let (f, i) = (fonts(), info());
        let mut app = calendar(&f, &i);
        let t = app.theme();
        let (cy, ..) = app.month_row(&t);
        let centre = app.card(&t).x + app.card(&t).w / 2.0;
        app.touch(Touch::Down(centre, cy), &f, 0);
        // The day wheel turned to November's last, then the month's to February.
        app.turn_wheel(2, 29.0);
        assert_eq!(app.sheet, Some(Sheet::DateWheels { y: 2026, mo: 11, d: 30, pos: [126.0, 10.0, 29.0], drag: None }));
        app.turn_wheel(1, 1.0);
        assert_eq!(app.sheet, Some(Sheet::DateWheels { y: 2026, mo: 2, d: 28, pos: [126.0, 1.0, 27.0], drag: None }));
    }

    #[test]
    fn the_day_wheel_runs_round_its_month() {
        let (f, i) = (fonts(), info());
        let mut app = calendar(&f, &i);
        let t = app.theme();
        let (cy, ..) = app.month_row(&t);
        app.touch(Touch::Down(app.card(&t).x + app.card(&t).w / 2.0, cy), &f, 0);
        // November holds 30 days: the row after the 30th is the 1st again.
        app.turn_wheel(2, 29.0);
        assert!(matches!(app.sheet, Some(Sheet::DateWheels { d: 30, .. })));
        app.turn_wheel(2, 30.0);
        assert_eq!(app.sheet, Some(Sheet::DateWheels { y: 2026, mo: 11, d: 1, pos: [126.0, 10.0, 0.0], drag: None }));
        app.turn_wheel(2, -1.0);
        assert_eq!(app.sheet, Some(Sheet::DateWheels { y: 2026, mo: 11, d: 30, pos: [126.0, 10.0, 29.0], drag: None }), "and the row before the 1st is the last");
    }

    #[test]
    fn both_buttons_tap_the_motor_and_only_完成_sets_the_clock() {
        let (f, i) = (fonts(), info());
        let mut app = calendar(&f, &i);
        let t = app.theme();
        let (cancel, done, rule) = app.sheet_buttons(&t);
        let y = rule.y + rule.h / 2.0;
        let fx = app.touch(Touch::Down(done, y), &f, 0);
        assert_eq!(fx.len(), 2, "the motor taps, and the clock is set");
        assert!(matches!(fx[1], Effect::SetClock(_)));
        let mut app = calendar(&f, &i);
        let fx = app.touch(Touch::Down(cancel, y), &f, 0);
        assert_eq!(fx, vec![Effect::Haptic], "the motor taps, and nothing else");
        assert_eq!(app.sheet, None, "the sheet goes away without setting the clock");
        let mut app = calendar(&f, &i);
        app.state.vibrate = false;
        assert!(app.touch(Touch::Down(cancel, y), &f, 0).is_empty(), "with touch vibration off, the motor stays still");
    }


    #[test]
    fn a_wheel_taps_the_motor_as_it_passes_each_row() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::DateTime, W, H, PPD);
        app.frame(&f, &i);
        app.state.clock_parts = (2026, 11, 27, 6, 28);
        app.show_time_sheet();
        let t = app.theme();
        let card = app.card(&t);
        let mid = app.wheel_mid(&t, false);
        let x = card.x + t.m.dp(HOUR_X_DP);
        let row = t.m.dp(ROW_DP);
        // Taking hold of the wheel on the row below turns it there.
        assert_eq!(app.touch(Touch::Down(x, mid + row), &f, 0), vec![Effect::Haptic], "the row it comes to taps the motor");
        // A finger moving within the row it already stands on taps nothing.
        assert!(app.touch(Touch::Move(x, mid + row * 1.3), &f, 0).is_empty(), "no row is passed");
        // A finger moving a whole row on taps once.
        assert_eq!(app.touch(Touch::Move(x, mid + row * 1.9), &f, 0), vec![Effect::Haptic], "one row on, one tap");
        app.state.vibrate = false;
        assert!(app.touch(Touch::Move(x, mid + row * 2.6), &f, 8).is_empty(), "with touch vibration off, the motor stays still");
    }


    #[test]
    fn the_hour_wheel_shows_the_hours_the_clock_in_use_shows() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::DateTime, W, H, PPD);
        app.frame(&f, &i);
        app.state.clock_parts = (2026, 11, 27, 15, 28);
        app.state.hour24 = false;
        app.show_time_sheet();
        // Half past three in the afternoon is on the twelve-hour wheel's
        // fourth row, and turning it to the fifth keeps the afternoon.
        assert_eq!(app.sheet, Some(Sheet::Time { h: 15, mi: 28, pos: [2.0, 28.0], drag: None }));
        // Its third row is four in the afternoon, the same half of the day.
        app.turn_wheel(0, 3.0);
        assert_eq!(app.sheet, Some(Sheet::Time { h: 16, mi: 28, pos: [3.0, 28.0], drag: None }));
        // The last row of the twelve is the twelfth hour, which is noon's.
        app.turn_wheel(0, 11.0);
        assert_eq!(app.sheet, Some(Sheet::Time { h: 12, mi: 28, pos: [11.0, 28.0], drag: None }));
        // With the day's whole 24 shown, the wheel stands on the hour itself.
        app.state.hour24 = true;
        app.state.clock_parts = (2026, 11, 27, 15, 28);
        app.show_time_sheet();
        assert_eq!(app.sheet, Some(Sheet::Time { h: 15, mi: 28, pos: [15.0, 28.0], drag: None }));
        app.turn_wheel(0, 23.0);
        assert_eq!(app.sheet, Some(Sheet::Time { h: 23, mi: 28, pos: [23.0, 28.0], drag: None }));
    }

    #[test]
    fn the_calendar_ticks_the_motor_for_the_day_and_the_month_it_turns() {
        let (f, i) = (fonts(), info());
        let mut app = calendar(&f, &i);
        let t = app.theme();
        let (cy, left, _) = app.month_row(&t);
        assert_eq!(app.touch(Touch::Down(left, cy), &f, 0), vec![Effect::Haptic], "the arrow taps");
        assert!(matches!(app.sheet, Some(Sheet::Date { mo: 10, .. })));
        let (first, week, pitch, row) = app.grid(&t);
        assert_eq!(app.touch(Touch::Down(first + pitch, week + row * 3.0), &f, 0), vec![Effect::Haptic], "a day taps");
        app.state.vibrate = false;
        let (cy, ..) = app.month_row(&t);
        let centre = app.card(&t).x + app.card(&t).w / 2.0;
        assert!(app.touch(Touch::Down(centre, cy), &f, 0).is_empty(), "the heading says nothing to the motor");
        assert!(matches!(app.sheet, Some(Sheet::DateWheels { .. })));
    }

    #[test]
    fn a_tap_on_a_wheel_turns_it_to_the_row_the_finger_points_at() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::DateTime, W, H, PPD);
        app.frame(&f, &i);
        app.state.clock_parts = (2026, 11, 27, 6, 28);
        app.show_time_sheet();
        let t = app.theme();
        let card = app.card(&t);
        let mid = app.wheel_mid(&t, false);
        let x = card.x + t.m.dp(HOUR_X_DP);
        app.touch(Touch::Down(x, mid + t.m.dp(ROW_DP)), &f, 0);
        assert!(matches!(app.sheet, Some(Sheet::Time { h: 7, mi: 28, .. })), "the hours turn to seven");
        app.touch(Touch::Up, &f, 0);
        assert_eq!(app.sheet, Some(Sheet::Time { h: 7, mi: 28, pos: [7.0, 28.0], drag: None }), "and rest on the row");
    }
}
