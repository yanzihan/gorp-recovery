//! The sheets the pages raise over themselves, as the phone's own settings
//! raise them: the calendar that sets the date, and the two wheels that set
//! the time.

use super::*;

/// The days of a month of `y`, and the weekday its first day stands on
/// (0 for Sunday, as the calendar heads its columns).
fn month_days(y: i32, mo: i8) -> (i8, i8) {
    let first = jiff::civil::Date::new(y as i16, mo, 1).expect("the calendar has the first of every month");
    let week = first.weekday().to_sunday_zero_offset();
    let next = if mo == 12 { jiff::civil::Date::new(y as i16 + 1, 1, 1) } else { jiff::civil::Date::new(y as i16, mo + 1, 1) };
    let days = next.expect("the calendar has the first of the next month");
    let days = days.yesterday().expect("the day before a month's first is in the calendar").day();
    (days, week)
}

/// A sheet open over the page: the calendar, with the day it shows chosen;
/// or the two wheels, each standing between two of its rows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Sheet {
    Date { y: i32, mo: i8, d: i8 },
    /// The hours and the minutes chosen, where each wheel stands as a
    /// float index into its rows, and the wheel a finger turns: which,
    /// where it took hold and where it stood.
    Time { h: i8, mi: i8, pos: [f32; 2], drag: Option<(usize, f32, f32)> },
}

/// How tall each sheet stands, in dp, how far its card stands in from the
/// panel's sides and foot, and how round its corners are — all measured off
/// the Flip4's own sheets.
const DATE_SHEET_DP: f32 = 370.0;
const TIME_SHEET_DP: f32 = 303.0;
const SHEET_SIDE_DP: f32 = 10.0;
const SHEET_FOOT_DP: f32 = 23.0;
const SHEET_RADIUS_DP: f32 = 26.0;
/// The room the buttons stand in, at the sheet's foot, in dp.
const BUTTONS_DP: f32 = 44.0;
/// Where the calendar's parts stand from the card's top, in dp: the month,
/// the week's heading and the first week, the pitch of the rows and of the
/// days' columns, the first column's stand, and a day's disc.
const MONTH_DP: f32 = 39.0;
const WEEK_DP: f32 = 83.0;
const WEEK_ONE_DP: f32 = 122.0;
const ROW_PITCH_DP: f32 = 32.0;
const COL_PITCH_DP: f32 = 44.0;
const COL_ONE_DP: f32 = 36.5;
const DISC_DP: f32 = 27.3;
/// The buttons' middles, from the card's foot, in dp.
const BUTTONS_MID_DP: f32 = 37.0;
/// The wheels, in dp: a row's pitch, where the chosen row stands from the
/// card's top, and where the hours' and the minutes' columns do.
const ROW_DP: f32 = 54.7;
const WHEEL_MID_DP: f32 = 148.5;
const HOUR_X_DP: f32 = 96.3;
const MINUTE_X_DP: f32 = 243.5;
/// The sheet's title, its middle from the card's top.
const TITLE_DP: f32 = 37.7;

impl App {
    /// Raise the calendar over the page shown, for the preview's sake.
    pub fn show_date_sheet(&mut self) {
        let (y, mo, d, _, _) = self.state.clock_parts;
        self.open_sheet(Sheet::Date { y, mo, d });
    }

    /// Raise the wheels over the page shown, for the preview's sake.
    pub fn show_time_sheet(&mut self) {
        let (_, _, _, h, mi) = self.state.clock_parts;
        self.open_sheet(Sheet::Time { h, mi, pos: [h as f32, mi as f32], drag: None });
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
            Some(Sheet::Date { .. }) => m.dp(DATE_SHEET_DP),
            _ => m.dp(TIME_SHEET_DP),
        };
        let side = m.dp(SHEET_SIDE_DP);
        let bottom = m.h as f32 - m.dp(SHEET_FOOT_DP);
        Rect::new(side, bottom - tall, m.w as f32 - side * 2.0, tall)
    }

    /// Where the sheet's card starts, on the panel.
    fn sheet_top(&self, t: &Theme) -> f32 {
        self.card(t).y
    }

    /// Where the two buttons stand: 取消 and 完成, side by side at the foot.
    fn sheet_buttons(&self, t: &Theme) -> (Rect, Rect) {
        let m = &t.m;
        let card = self.card(t);
        let y = card.y + card.h - m.dp(BUTTONS_MID_DP) - m.dp(BUTTONS_DP) / 2.0;
        let half = card.w / 2.0;
        (Rect::new(card.x, y, half, m.dp(BUTTONS_DP)), Rect::new(card.x + half, y, half, m.dp(BUTTONS_DP)))
    }

    /// The calendar as the sheet holds it: the arrows' places, the grid's
    /// corner and a day's cell, and each day's place where it is drawn.
    fn calendar(&self, t: &Theme) -> (Rect, Rect, f32, f32, i8, i8) {
        let m = &t.m;
        let card = self.card(t);
        let arrow = m.dp(44.0);
        let mid = card.y + m.dp(MONTH_DP);
        let left = Rect::new(card.x + m.dp(33.0) - arrow / 2.0, mid - arrow / 2.0, arrow, arrow);
        let right = Rect::new(card.x + card.w - m.dp(34.0) - arrow / 2.0, mid - arrow / 2.0, arrow, arrow);
        let (days, week) = match self.sheet {
            Some(Sheet::Date { y, mo, .. }) => month_days(y, mo),
            _ => (30, 0),
        };
        (left, right, card.y + m.dp(WEEK_ONE_DP), m.dp(ROW_PITCH_DP), days, week)
    }

    /// The two wheels as the sheet holds them, and a row's height.
    fn wheels(&self, t: &Theme) -> (Rect, Rect, f32) {
        let m = &t.m;
        let card = self.card(t);
        let mid = card.y + m.dp(WHEEL_MID_DP);
        let row = m.dp(ROW_DP);
        let h = row * 4.0;
        let y = mid - h / 2.0;
        let col = m.dp(150.0);
        let (x1, x2) = (card.x + m.dp(HOUR_X_DP), card.x + m.dp(MINUTE_X_DP));
        (Rect::new(x1 - col / 2.0, y, col, h), Rect::new(x2 - col / 2.0, y, col, h), row)
    }

    /// Draw the sheet, if one stands, over the page it was raised from.
    pub(super) fn compose_sheet(&mut self, out: &mut Canvas, t: &Theme, f: &Fonts) {
        let Some(sheet) = self.sheet else { return };
        let m = &t.m;
        // The page under it goes grey, and the sheet stands on the foot.
        out.dim(0.67);
        let card = self.card(t);
        out.fill_round_rect(card.x, card.y, card.w, card.h, m.dp(SHEET_RADIUS_DP), t.pal.card);
        let (cancel, done) = self.sheet_buttons(t);
        for (r, said) in [(cancel, "取消"), (done, "完成")] {
            out.text_center(&f.heading, said, r.x + r.w / 2.0, r.y + r.h / 2.0, m.dp(20.0), t.pal.text);
        }
        // The line between the buttons, from the sheet's foot up.
        out.fill_rect(card.x + card.w / 2.0 - m.dp(0.5), cancel.y + m.dp(10.0), m.dp(1.0), cancel.h - m.dp(20.0), t.pal.rule);
        match sheet {
            Sheet::Date { y, mo, d } => {
                let (left, right, grid_top, cell, days, week) = self.calendar(t);
                let cy = left.y + left.h / 2.0;
                for (r, glyph) in [(left, "‹"), (right, "›")] {
                    out.text_center(&f.heading, glyph, r.x + r.w / 2.0, cy, m.dp(22.0), t.pal.text);
                }
                let title = match self.state.lang {
                    Lang::Hans => format!("{y}年{mo}月"),
                    Lang::Hant => format!("{y}年{mo}月"),
                    Lang::En => format!("{} {}", month_name(mo), y),
                };
                out.text_center(&f.heading, &title, card.x + card.w / 2.0, cy, m.dp(19.0), t.pal.text);
                // The columns' heading: 日 to 六.
                let labels: [&str; 7] = match self.state.lang {
                    Lang::En => ["S", "M", "T", "W", "T", "F", "S"],
                    _ => ["日", "一", "二", "三", "四", "五", "六"],
                };
                let week_y = card.y + m.dp(WEEK_DP);
                for (k, said) in labels.iter().enumerate() {
                    let colour = match k {
                        0 => Rgba::rgb(0xd9, 0x3e, 0x36),
                        6 => t.pal.accent,
                        _ => t.pal.subtitle,
                    };
                    out.text_center(&f.body, said, card.x + m.dp(COL_ONE_DP) + m.dp(COL_PITCH_DP) * k as f32, week_y, m.dp(11.5), colour);
                }
                for day in 1..=days {
                    let at = week + day - 1;
                    let (col, row) = ((at % 7) as f32, (at / 7) as f32);
                    let (cx, cy) = (card.x + m.dp(COL_ONE_DP) + m.dp(COL_PITCH_DP) * col, grid_top + cell * row);
                    let chosen = day == d;
                    if chosen {
                        out.fill_circle(cx, cy, m.dp(DISC_DP) / 2.0, t.pal.accent);
                    }
                    let colour = match (chosen, col as i32) {
                        (true, _) => Rgba::rgb(255, 255, 255),
                        (_, 0) => Rgba::rgb(0xd9, 0x3e, 0x36),
                        (_, 6) => t.pal.accent,
                        _ => t.pal.text,
                    };
                    out.text_center(&f.body, &day.to_string(), cx, cy, m.dp(14.3), colour);
                }
            }
            Sheet::Time { h, mi, pos, .. } => {
                out.text(&f.heading, "设置时间", card.x + m.dp(24.0), card.y + m.dp(TITLE_DP), m.dp(20.0), t.pal.text, None);
                let (hours, minutes, _row) = self.wheels(t);
                let but_y = cancel.y;
                // The room the wheels turn in, its edges fading out.
                for (col, rect, count, at, lead) in [(0usize, hours, 24i8, pos[0], h), (1, minutes, 60, pos[1], mi)] {
                    let _ = lead;
                    let _ = col;
                    let cx = rect.x + rect.w / 2.0;
                    let mid = card.y + m.dp(WHEEL_MID_DP);
                    for k in -2..=2i32 {
                        let index = at + k as f32;
                        let base = index.round();
                        let mut value = base as i32 % count as i32;
                        if value < 0 {
                            value += count as i32;
                        }
                        let off = index - base;
                        // The rows turn on a drum: the further from the
                        // chosen one, the closer they stand and the smaller
                        // and fainter they are, as the stock wheel has them.
                        let angle = (k as f32 - off) * std::f32::consts::FRAC_PI_6;
                        let y = mid + m.dp(80.0) * angle.sin();
                        if y < card.y || y > but_y - m.dp(6.0) {
                            continue;
                        }
                        let (px, alpha) = match k.unsigned_abs() {
                            0 => (m.dp(28.0), 1.0),
                            1 => (m.dp(20.8), 0.45),
                            _ => (m.dp(15.0), 0.22),
                        };
                        let colour = if k == 0 { t.pal.sub_value } else { t.pal.text };
                        out.text_center(&f.heading, &format!("{value:02}"), cx, y, px, colour.with_alpha((alpha * 255.0) as u8));
                    }
                }
                out.text_center(&f.heading, ":", (hours.x + hours.w + minutes.x) / 2.0, hours.y + hours.h / 2.0, m.dp(28.0), t.pal.text);
            }
        }
    }

    /// A touch on the glass while a sheet stands: what it does, or nothing
    /// where the sheet does not answer there.
    pub(super) fn sheet_touch(&mut self, ev: Touch, t: &Theme) -> Vec<Effect> {
        let Some(sheet) = self.sheet else { return Vec::new() };
        let m = &t.m;
        let top = self.sheet_top(t);
        let (cancel, done) = self.sheet_buttons(t);
        match ev {
            Touch::Down(x, y) => {
                if y < top {
                    // A finger on the grey page puts the sheet away.
                    self.sheet = None;
                    self.dirty = true;
                    return Vec::new();
                }
                if cancel.contains(x, y) || done.contains(x, y) {
                    return Vec::new();
                }
                match sheet {
                    Sheet::Date { y: year, mo, d } => {
                        let (left, right, grid_top, cell, days, week) = self.calendar(t);
                        if left.contains(x, y) || right.contains(x, y) {
                            let step = if left.contains(x, y) { -1 } else { 1 };
                            let (mut year, mut mo) = (year, mo + step);
                            if mo < 1 {
                                mo = 12;
                                year -= 1;
                            } else if mo > 12 {
                                mo = 1;
                                year += 1;
                            }
                            let (days, _) = month_days(year, mo);
                            self.sheet = Some(Sheet::Date { y: year, mo, d: d.min(days) });
                            self.dirty = true;
                            return Vec::new();
                        }
                        let card = self.card(t);
                        let col = ((x - (card.x + m.dp(COL_ONE_DP))) / m.dp(COL_PITCH_DP)).round() as i32;
                        let row = ((y - grid_top) / cell).round() as i32;
                        if (0..7).contains(&col) && (0..6).contains(&row) {
                            let at = row * 7 + col - week as i32 + 1;
                            if (1..=days as i32).contains(&at) {
                                self.sheet = Some(Sheet::Date { y: year, mo, d: at as i8 });
                                self.dirty = true;
                            }
                        }
                    }
                    Sheet::Time { h, mi, pos, drag } => {
                        let _ = drag;
                        let (hours, minutes, row) = self.wheels(t);
                        for (which, rect) in [(0usize, hours), (1usize, minutes)] {
                            if rect.contains(x, y) {
                                // A finger on a row turns the wheel to it.
                                let k = ((y - (rect.y + rect.h / 2.0)) / row).round();
                                let base = pos[which].round();
                                let value = ((base as i32 + k as i32) % 24).rem_euclid(24);
                                let _ = (h, mi);
                                let mut pos = pos;
                                pos[which] = base + k;
                                let (h, mi) = (if which == 0 { value as i8 } else { h }, if which == 1 { value as i8 } else { mi });
                                self.sheet = Some(Sheet::Time { h, mi, pos, drag: Some((which, y, pos[which])) });
                                self.dirty = true;
                                return Vec::new();
                            }
                        }
                    }
                }
            }
            Touch::Move(_, y) => {
                if let Some(Sheet::Time { h, mi, pos, drag: Some((which, from, start)) }) = self.sheet {
                    let (_, _, row) = self.wheels(t);
                    let mut pos = pos;
                    pos[which] = start - (y - from) / row;
                    self.sheet = Some(Sheet::Time { h, mi, pos, drag: Some((which, from, start)) });
                    self.dirty = true;
                }
            }
            Touch::Up => {
                if let Some(Sheet::Time { h, mi, mut pos, drag: Some((which, ..)) }) = self.sheet {
                    // Let go, a wheel comes to rest on the row nearest.
                    pos[which] = pos[which].round();
                    let count = if which == 0 { 24 } else { 60 };
                    let value = (pos[which] as i32).rem_euclid(count) as i8;
                    let (h, mi) = (if which == 0 { value } else { h }, if which == 1 { value } else { mi });
                    self.sheet = Some(Sheet::Time { h, mi, pos, drag: None });
                    self.dirty = true;
                }
            }
        }
        // A tap on a button: 完成 sets the clock, 取消 only puts it away.
        if let Touch::Down(x, y) = ev {
            if done.contains(x, y) {
                return self.sheet_done();
            }
            if cancel.contains(x, y) {
                self.sheet = None;
                self.dirty = true;
            }
        }
        Vec::new()
    }

    /// Set the clock to what the sheet was left at, and put it away.
    fn sheet_done(&mut self) -> Vec<Effect> {
        let Some(sheet) = self.sheet else { return Vec::new() };
        let (y, mo, d, h, mi) = self.state.clock_parts;
        let (y, mo, d, h, mi) = match sheet {
            Sheet::Date { y, mo, d } => (y, mo, d, h, mi),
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

/// A month's name in English.
fn month_name(mo: i8) -> &'static str {
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]
        .get((mo - 1) as usize)
        .copied()
        .unwrap_or("")
}
