//! Drawing: the page rendered a band at a time, and what the panel shows
//! composed from it, with the bar, the titles and what slides or fades
//! over the page.

use super::*;
use crate::icons::{self, Icon};

/// The lock screen's ink over the picture it wears: white.
const LOCK_INK: Rgba = Rgba::rgb(255, 255, 255);
/// The circles its shortcuts stand in: black over the picture, halfway to
/// see-through, as the stock's circles are.
const LOCK_SHORTCUT_INK: Rgba = Rgba::rgb(0, 0, 0).with_alpha(96);
/// The circle of a shortcut that is on: white, half seen through, with what
/// it does drawn dark on it.
const LOCK_SHORTCUT_LIT: Rgba = Rgba::rgb(255, 255, 255);
const LOCK_SHORTCUT_ON_INK: Rgba = Rgba::rgb(0, 0, 0);

impl App {
    /// The lock screen's own measures: the day's and the time's middles,
    /// the words saying what sliding does, and the shortcuts' circles, all
    /// fractions of the panel's height and width, and sizes in dp — taken
    /// off the Flip4's own lock screen at three pixels to the dp.
    const LOCK_DATE_CY: f32 = 0.156;
    const LOCK_CLOCK_CY: f32 = 0.2220;
    const LOCK_SWIPE_CY: f32 = 0.877;
    const LOCK_SHORTCUT_CY: f32 = 0.9333;
    const LOCK_SHORTCUT_LEFT: f32 = 0.1213;
    const LOCK_SHORTCUT_RIGHT: f32 = 0.8778;
    const LOCK_DATE_PX_DP: f32 = 19.0;
    const LOCK_CLOCK_PX_DP: f32 = 97.0;
    const LOCK_SWIPE_PX_DP: f32 = 13.2;
    const LOCK_SHORTCUT_DP: f32 = 40.0;
    const LOCK_SHORTCUT_ICON_DP: f32 = 28.0;

    /// The circle `which` shortcut stands in, on the panel of `t`, lifted by
    /// a finger sliding the lock screen away.
    pub fn lock_shortcut_rect(&self, t: &Theme, which: LockShortcut) -> Rect {
        let (w, h) = (t.m.w as f32, t.m.h as f32);
        let across = match which {
            LockShortcut::Reboot => Self::LOCK_SHORTCUT_LEFT,
            LockShortcut::Torch => Self::LOCK_SHORTCUT_RIGHT,
        };
        let r = t.m.dp(Self::LOCK_SHORTCUT_DP);
        Rect::new(w * across - r / 2.0, h * Self::LOCK_SHORTCUT_CY - r / 2.0, r, r)
    }

    /// What the status bar shows, its clock reading `clock`: the battery,
    /// the network joined, the data partition's lock, and the battery's
    /// temperature.
    pub fn bar<'a>(&self, clock: &'a str, info: &DeviceInfo) -> Bar<'a> {
        let battery = info.battery.as_ref();
        let wlan = self.wlan_mark();
        let joined = wlan.is_some();
        Bar {
            clock,
            carrier: None,
            // The bolt stands inside the pill while the charger charges, and
            // goes once the battery is full, as One UI 9 keeps it.
            battery: battery.map(|b| (b.level, (b.charge == gorp_info::Charge::Charging).then_some(if b.quick { Bolt::Quick } else { Bolt::Charging }))),
            wlan,
            data: match self.state.data {
                _ if !self.state.status_lock => None,
                Data::Erased => None,
                Data::Open => Some(true),
                Data::Closed | Data::Opening | Data::Failed(_) | Data::Locked { .. } => Some(false),
            },
            temp: if self.state.status_temp { battery.and_then(|b| b.temp) } else { None },
            speed: self.state.status_speed,
            temp_f: self.state.temp_fahrenheit,
            sim: self.state.sim_mobile,
            // With the WLAN joined the bar makes up no mobile data: its 5G
            // goes, as its switch greys.
            five_g: self.state.sim_5g && !joined,
        }
    }

    /// Render the current page if what it shows has changed: the rows of
    /// it on screen, the rest as they come into view; or, where only some
    /// rows changed, those rows.
    pub fn frame(&mut self, f: &Fonts, info: &DeviceInfo) -> &Frame {
        self.render(f, info, self.w)
    }

    /// [`App::frame`], drawing of a page rendered anew only its columns
    /// from the left edge to `wide`.
    fn render(&mut self, f: &Fonts, info: &DeviceInfo, wide: u32) -> &Frame {
        if self.frame.is_some() && !self.stale.is_empty() {
            let t = self.theme();
            let screen = self.screen();
            for rows in std::mem::take(&mut self.stale) {
                let band = Band { rows, cols: (0, self.cols) };
                let cx = Ctx { t: &t, f, info, state: &self.state, term: self.term.as_ref(), band: Some(band) };
                let fresh = pages::render(screen, &cx);
                let mut canvas = self.frame.take().expect("checked above").canvas;
                assert_eq!(canvas.h, fresh.canvas.h, "a page drawn again in part is as tall as it was");
                canvas.replace(&fresh.canvas);
                self.frame = Some(Frame { canvas, ..fresh });
            }
        }
        if self.frame.is_none() {
            let t = self.theme();
            let screen = self.screen();
            let first = self.top().1.max(0.0) as u32;
            let band = Band { rows: (first, first + self.h), cols: (0, wide.min(self.w)) };
            let cx = Ctx { t: &t, f, info, state: &self.state, term: self.term.as_ref(), band: Some(band) };
            let mut frame = pages::render(screen, &cx);
            // A page drawn in part across holds its rows whole, the columns
            // of them drawn on as they are needed.
            self.cols = frame.canvas.cols().end;
            if self.cols < self.w {
                let mut whole = Canvas::unfilled(self.w, frame.canvas.h, frame.canvas.held());
                whole.replace(&frame.canvas);
                frame.canvas = whole;
            }
            self.height = frame.height(&t);
            self.frame = Some(frame);
            self.clamp_scroll();
            if std::mem::take(&mut self.snap) {
                let bar = self.bar_wanted().expect("rendered above");
                self.bar.jump(bar);
            }
        }
        self.frame.as_ref().expect("rendered above")
    }

    /// The current page rendered, all of it drawn.
    pub fn whole_frame(&mut self, f: &Fonts, info: &DeviceInfo) -> &Frame {
        let h = self.frame(f, info).canvas.h;
        self.draw_cols(f, info, self.w);
        self.draw_rows(f, info, 0.0, h as f32);
        self.frame.as_ref().expect("rendered above")
    }

    /// Draw a part of the current page not drawn yet: the rest of the
    /// columns of its rows drawn, then a band of rows below those or else
    /// above them, for a page at rest to have all of it drawn by the time
    /// it scrolls into view; that done, make the About page field's dither,
    /// for that page to open without making it. Whether any is left to do.
    pub fn draw_ahead(&mut self, f: &Fonts, info: &DeviceInfo) -> bool {
        let Some(frame) = &self.frame else { return false };
        let (held, h) = (frame.canvas.held(), frame.canvas.h);
        if self.cols < self.w {
            self.draw_cols(f, info, self.w);
        } else if held.end < h {
            self.draw_rows(f, info, held.end as f32, (held.end + 1) as f32);
        } else if held.start > 0 {
            self.draw_rows(f, info, (held.start - 1) as f32, held.start as f32);
        } else if self.dither.is_none() {
            self.dither = Some(glow::Dither::new(self.w as usize, self.h as usize));
        }
        self.cols < self.w || self.frame.as_ref().is_some_and(|fr| !fr.canvas.whole()) || self.dither.is_none()
    }

    /// Draw the columns of the current page's rows drawn from where they
    /// were drawn to, on to `wide`.
    fn draw_cols(&mut self, f: &Fonts, info: &DeviceInfo, wide: u32) {
        let wide = wide.min(self.w);
        let Some(frame) = &self.frame else { return };
        if self.cols >= wide {
            return;
        }
        let held = frame.canvas.held();
        let t = self.theme();
        let band = Band { rows: (held.start, held.end), cols: (self.cols, wide) };
        let cx = Ctx { t: &t, f, info, state: &self.state, term: self.term.as_ref(), band: Some(band) };
        let part = pages::render(self.screen(), &cx).canvas;
        self.frame.as_mut().expect("drawn above").canvas.replace(&part);
        self.cols = wide;
        self.layer = None;
    }

    /// Draw the rows `from..to` of the current page it has not drawn yet,
    /// a band at least a quarter of a screen tall at a time; the rows drawn
    /// are drawn across first.
    fn draw_rows(&mut self, f: &Fonts, info: &DeviceInfo, from: f32, to: f32) {
        let Some(frame) = &self.frame else { return };
        let h = frame.canvas.h;
        let (from, to) = ((from.max(0.0) as u32).min(h), (to.max(0.0).ceil() as u32).min(h));
        let held = frame.canvas.held();
        let least = self.h / 4;
        let mut bands = Vec::new();
        if from < held.start {
            bands.push((from.min(held.start.saturating_sub(least)), held.start));
        }
        if to > held.end {
            bands.push((held.end, to.max(held.end + least).min(h)));
        }
        if bands.is_empty() {
            return;
        }
        self.draw_cols(f, info, self.w);
        let t = self.theme();
        let screen = self.screen();
        for rows in bands {
            let band = Band { rows, cols: (0, self.w) };
            let cx = Ctx { t: &t, f, info, state: &self.state, term: self.term.as_ref(), band: Some(band) };
            let part = pages::render(screen, &cx).canvas;
            self.frame.as_mut().expect("drawn above").canvas.join(&part);
        }
        self.layer = None;
    }

    pub(super) fn max_scroll(&self) -> f32 {
        (self.height - self.h as f32).max(0.0)
    }

    fn clamp_scroll(&mut self) {
        let max = self.max_scroll();
        let head = self.head_max();
        let top = self.top_mut();
        top.1 = top.1.clamp(-head, max);
    }

    /// Draw what the panel shows now: the page, the charging screen over it
    /// while a cable has just gone in, both as dark as the content stands
    /// as the panel goes off or comes up.
    pub fn compose(&mut self, out: &mut Canvas, f: &Fonts, info: &DeviceInfo, clock: &str, now: u64) {
        let charge = self.charging.as_ref().map_or(0.0, |c| c.shown.level(now));
        if charge < 1.0 {
            self.compose_page(out, f, info, clock, now);
        }
        // A panel lit by a key or a tap shows the lock screen: its own
        // picture, crisp, with nothing of the page kept behind it.
        if self.locked {
            self.draw_lock(out, f, info, clock);
        }
        // The charging screen goes over both: a cable going in on a dark
        // panel lights it over the lock screen, which stays once it is gone.
        if charge > 0.0 {
            self.compose_charging(out, f, info, charge, now);
        }
        out.dim(self.curtain.level(now));
    }

    /// The lock screen: the picture the settings chose, the bar with
    /// GORP's own name where the stock names the phone's carrier, the day
    /// and the time as the stock lock screen sets them, what sliding opens
    /// it, and the two shortcuts either side of the foot.
    pub fn draw_lock(&mut self, out: &mut Canvas, f: &Fonts, info: &DeviceInfo, clock: &str) {
        let (t, lang) = (self.theme(), self.state.lang);
        let (w, h) = (out.w as f32, out.h as f32);
        // The picture the lock screen wears fills the panel, as the stock's
        // wallpaper does.
        crate::wallpaper::draw(self.state.wallpaper as usize, out, Rect::new(0.0, 0.0, w, h), 0.0);
        // A finger dragging the lock screen spreads what stands on it from
        // the panel's middle, as the stock's does, while it fades: the
        // picture stays where it is.
        let slide = self.lock_slide.clamp(0.0, 1.0);
        let grow = 1.0 + slide * 0.22;
        let ink = LOCK_INK.with_alpha(((1.0 - slide) * 255.0).round() as u8);
        let about = |x: f32, y: f32| (w / 2.0 + (x - w / 2.0) * grow, h / 2.0 + (y - h / 2.0) * grow);
        // The bar over it: GORP's name on the left, its marks on the right,
        // and the battery in the ink that reads over the picture as light
        // or as dark as the picture is.
        let mut bar = self.bar(clock, info);
        bar.carrier = Some(lang.pick(["GORP恢复模式", "GORP恢復模式", "GORP Recovery"]));
        let battery = match crate::wallpaper::lightness(self.state.wallpaper as usize) > 0.55 {
            true => crate::theme::BATTERY_OVER_LIGHT,
            false => crate::theme::BATTERY_OVER_DARK,
        };
        widgets::status_bar_in(out, &t, f, &bar, ink, battery);
        // The day and the time, the stock's own sizes at the stock's own
        // heights, and what sliding does under them.
        let dp = move |v: f32| t.m.dp(v) * grow;
        let (date_x, date_y) = about(w / 2.0, h * Self::LOCK_DATE_CY);
        out.text_center(&f.page, &self.state.lock_date, date_x, date_y, dp(Self::LOCK_DATE_PX_DP), ink);
        let (clock_x, clock_y) = about(w / 2.0, h * Self::LOCK_CLOCK_CY);
        out.text_center(&f.page, clock, clock_x, clock_y, dp(Self::LOCK_CLOCK_PX_DP), ink);
        let (swipe_x, swipe_y) = about(w / 2.0, h * Self::LOCK_SWIPE_CY);
        let swipe = lang.pick(["滑动来打开", "滑動來開啟", "Swipe to open"]);
        out.text_center(&f.label, swipe, swipe_x, swipe_y, dp(Self::LOCK_SWIPE_PX_DP), ink);
        // The two shortcuts, as frosted circles either side of the foot,
        // spreading with the rest: the page that reboots the phone on the
        // left, the torch on the right.
        for (icon, which) in [(Icon::Power, LockShortcut::Reboot), (Icon::Torch, LockShortcut::Torch)] {
            let rect = self.lock_shortcut_rect(&t, which);
            let (cx, cy) = about(rect.centre().0, rect.centre().1);
            let fade = 1.0 - slide;
            let round = t.m.dp(Self::LOCK_SHORTCUT_ICON_DP) * grow;
            // The torch lit says so: its circle whitens, and its glyph turns
            // dark on it.
            match matches!(which, LockShortcut::Torch) && self.state.torch {
                true => {
                    out.fill_circle(cx, cy, rect.w / 2.0 * grow, LOCK_SHORTCUT_LIT.with_alpha((fade * 235.0).round() as u8));
                    icons::glyph(out, icon, cx, cy, round, LOCK_SHORTCUT_ON_INK.with_alpha((fade * 255.0).round() as u8));
                }
                false => {
                    out.fill_circle(cx, cy, rect.w / 2.0 * grow, LOCK_SHORTCUT_INK.with_alpha((fade * 96.0).round() as u8));
                    icons::glyph(out, icon, cx, cy, round, ink);
                }
            }
        }
    }

    /// The charging screen, `level` of the way over the page drawn on `out`.
    fn compose_charging(&mut self, out: &mut Canvas, f: &Fonts, info: &DeviceInfo, level: f32, now: u64) {
        let battery = info.battery.as_ref().expect("a cable went in on a phone whose battery is read");
        let (t, lang) = (self.theme(), self.state.lang);
        if !self.charge_art.as_ref().is_some_and(|a| a.shows(lang, battery)) {
            self.charge_art = Some(charge::Art::new(f, &t.m, lang, battery).expect("the screens' face takes the charging screen's weight"));
        }
        let since = self.charging.as_ref().map_or(now, |c| c.since);
        let dither = self.dither.get_or_insert_with(|| glow::Dither::new(out.w as usize, out.h as usize));
        let art = self.charge_art.as_mut().expect("drawn above");
        if level >= 1.0 {
            charge::draw(out, art, &t.m, battery.level, now.saturating_sub(since), dither);
        } else {
            let screen = self.charge_canvas.get_or_insert_with(|| Canvas::new(out.w, out.h));
            charge::draw(screen, art, &t.m, battery.level, now.saturating_sub(since), dither);
            out.lay(screen, 0, 0, level);
        }
    }

    /// The visible part of the page, pulled past an end if it is, its large
    /// title fading as it scrolls, the bar and its title over a scrolled
    /// page, the `<`, the page sliding in or out over or under the page
    /// left, the status bar, any message, and the back cue while a swipe
    /// from an edge is under way.
    fn compose_page(&mut self, out: &mut Canvas, f: &Fonts, info: &DeviceInfo, clock: &str, now: u64) {
        // A page opened is drawn from its left edge as it slides in.
        let opening = self.turn.as_ref().is_some_and(|t| !t.back);
        self.render(f, info, if opening { 0 } else { self.w });
        let screen = self.screen();
        let scroll = self.top().1;
        let offset = scroll.round();
        // Past an end the page itself stands where it stops: the give is
        // taken by stretching it from its pinned end, as the stock does.
        self.stretch = self.overscroll(now).round() as i32;
        let caret_on = match self.frame.as_ref().is_some_and(|fr| fr.caret.is_some()) {
            true => self.caret_up(screen, now),
            false => {
                self.blink = None;
                self.caret_shown = false;
                false
            }
        };
        if let Some(m) = &self.morph {
            if !m.at(now).1 {
                return self.compose_morph(out, f, info, clock, now, caret_on);
            }
            self.morph = None;
        }
        let t = self.theme();
        if let Some((which, track)) = self.knob.take() {
            self.paint_knob(&t, f, which, track);
        }
        if self.toast.as_ref().is_some_and(|m| now >= m.1) {
            self.toast = None;
        }
        let title = self.frame.as_ref().expect("rendered above").title;
        let key = (title, self.state.dark);
        if self.titles.as_ref().is_none_or(|(k, _, _)| *k != key) {
            self.titles = Some((
                key,
                Blurs::new(widgets::bar_title(&t, f, title)),
                Blurs::new(widgets::pull_title(&t, f, title)),
            ));
        }
        if let Some(fold) = self.frame.as_ref().and_then(|fr| fr.fold) {
            let key = (fold.hint, self.state.dark);
            if self.search_words.as_ref().is_none_or(|(k, _)| *k != key) {
                self.search_words = Some((key, widgets::search_words(&t, f, fold.bar, fold.hint)));
            }
        }
        if self.chip.as_ref().is_none_or(|c| c.0 != t.dark) {
            let (art, x, y) = widgets::back_chip(&t);
            self.chip = Some((t.dark, art, x, y));
        }
        let button = self.frame.as_ref().is_some_and(|fr| fr.button.is_some());
        if button && self.button_chip.as_ref().is_none_or(|c| c.0 != t.dark) {
            let (art, x, y) = widgets::button_chip(&t);
            self.button_chip = Some((t.dark, art, x, y));
        }
        let slide = self.slid(now);
        if self.frame.as_ref().is_some_and(|fr| fr.hero.is_none()) {
            // What of the page is on screen, drawn if it has not been yet.
            // While it slides in, that is its columns come in, and a
            // quarter of the screen more each frame, so it is drawn across
            // early in the slide; all of it once a row of it is held.
            let wide = match (slide, &self.turn) {
                (Some((at, _, _)), Some(turn)) if !turn.back && self.row_press.is_none() => {
                    (self.w - at.clamp(0, self.w as i32) as u32).max(self.cols + self.w / 4)
                }
                _ => self.w,
            };
            self.draw_cols(f, info, wide);
            self.draw_rows(f, info, offset, offset + self.h as f32);
        }
        // The row a finger holds, drawn once more as held down when it
        // starts darkening, and only that row: a finger that moves on
        // before then never waits for it.
        if let (Some(press), None) = (self.row_press.filter(|p| now >= p.rise), &self.row_art) {
            let page = &self.frame.as_ref().expect("rendered above").canvas;
            // A row laid out below the page has no pixels to draw again.
            if let Some((x, y, w, h)) = row_part(press.rect, page) {
                let pressed = t.pressed();
                let band = Band { rows: (y, y + h), cols: (x, x + w) };
                let cx = Ctx { t: &pressed, f, info, state: &self.state, term: self.term.as_ref(), band: Some(band) };
                let down = pages::render(screen, &cx).canvas;
                assert_eq!((down.w, down.h), (page.w, page.h), "a page held down is laid out as it was");
                self.row_art = Some((page.crop(x, y, w, h), down.crop(x, y, w, h)));
            }
        }
        let view = View {
            scroll,
            offset,
            bar: self.bar.level(now),
            light: self.light(offset),
            caret: caret_on,
            row: self.row_press.map_or(0.0, |p| p.level(now)),
            pressing: self.pressing(),
        };
        let edge = self.edge_going(now);
        match (slide, edge) {
            (Some((at, shift, dim)), _) => {
                // The page shown is drawn on its own canvas, once for as
                // long as it shows the same, and slid from there with the
                // page left.
                // A page opened shows nothing of itself until its edge comes
                // in from the right: the page left alone shows.
                let back = self.turn.as_ref().expect("sliding").back;
                if !back && at >= self.w as i32 {
                    let left = &self.turn.as_ref().expect("sliding").left;
                    out.slide(left, left, at, shift, dim, self.corners);
                } else {
                    let still = self.frame.as_ref().is_some_and(|fr| fr.hero.is_none());
                    let page = match self.layer.take() {
                        Some((shown, c)) if still && shown == view => c,
                        kept => {
                            let mut c = kept.map(|(_, c)| c).unwrap_or_else(|| Canvas::new(out.w, out.h));
                            self.paint_page(&mut c, &t, Some((f, info)), &view);
                            c
                        }
                    };
                    let turn = self.turn.as_ref().expect("sliding");
                    let (front, behind) = if back { (&turn.left, &page) } else { (&page, &turn.left) };
                    out.slide(front, behind, at, shift, dim, self.corners);
                    self.layer = Some((view, page));
                }
            }
            (None, Some(at)) => {
                // A finger in from an edge drags the page shown off to the
                // right, the page it goes back to under it: softened and
                // dimmed as the stock leaves it, and shifted a little.
                let still = self.frame.as_ref().is_some_and(|fr| fr.hero.is_none());
                let page = match self.layer.take() {
                    Some((shown, c)) if still && shown == view => c,
                    _ => {
                        let mut c = Canvas::new(out.w, out.h);
                        self.paint_page(&mut c, &t, Some((f, info)), &view);
                        c
                    }
                };
                let w = self.w as f32;
                let p = (at / w).clamp(0.0, 1.0);
                let shift = (BEHIND_SHIFT * w * (1.0 - p)).round() as i32;
                let under = &self.backdrop.as_ref().expect("the page below is known").1;
                // The page holds its own corners square as it goes, only
                // the screen's glass rounding them.
                out.slide(&page, under, at.round() as i32, shift, BEHIND_DIM, 0.0);
                self.layer = Some((view, page));
            }
            (None, None) => {
                self.layer = None;
                self.paint_page(out, &t, Some((f, info)), &view);
            }
        }
        self.shown = Some(view);

        if self.stretch != 0 {
            // The page's end stays pinned to the screen and the whole of it
            // gives, as far as the stock's own does.
            out.stretch(self.stretch, out.h);
        }
        self.put_pull_title(out, &t, (-offset).max(0.0));
        self.compose_sheet(out, &t, f);
        if self.stretch != 0 {
            self.put_dock(out, &t, &view);
        }

        widgets::status_bar(out, &t, f, &self.bar(clock, info), t.pal.status);
        if let Some((text, _, soft)) = &self.toast {
            match soft {
                true => widgets::toast_soft(out, &t, f, text),
                false => widgets::toast(out, &t, f, text),
            }
        }
        if let Drag::Edge { start, from_left, x, cy, .. } = self.drag {
            // The chip swells with the finger and goes again as it comes
            // back, keeping its height; its place is set in from the edge
            // it was swiped from, and stays there however far the finger
            // comes.
            let travel = if from_left { x - start } else { start - x };
            let shown = (travel / t.m.dp(BACK_SWIPE_DP)).clamp(0.0, 1.0);
            // Its middle stands a radius and a little in from the edge,
            // so the whole disc shows: the stock's sits eight dp clear of
            // the glass.
            let cx = if from_left { t.m.dp(32.0) } else { t.m.w as f32 - t.m.dp(32.0) };
            widgets::edge_chip(out, &t, cx, cy, shown);
        }
    }

    /// Draw the page shown as `view` has it: all of it but the status bar,
    /// any message and the back cue, which lie over every page. Rows of its
    /// long list come into view are drawn with `fresh`; a page drawn again
    /// as it last showed has them drawn already.
    pub(super) fn paint_page(&mut self, out: &mut Canvas, t: &Theme, fresh: Option<(&Fonts, &DeviceInfo)>, view: &View) {
        let m = t.m;
        let screen = self.screen();
        let (scroll, offset, pressing) = (view.scroll, view.offset, view.pressing);
        // The light goes over its control, in the part of the screen the
        // control is drawn in, under whatever is laid over that part.
        let shine = |out: &mut Canvas, part: Group| {
            if let Some((g, r, radius, tint)) = view.light
                && g == part
            {
                out.fill_round_rect(r.x, r.y, r.w, r.h, radius, tint);
            }
        };
        let frame = self.frame.as_ref().expect("a page is drawn from its frame");
        // How far the page is pulled down over its top, and how much of the
        // large title that has brought in.
        let pulled = (-offset).max(0.0);
        // How much of the way from the name standing in the bar to the
        // large name come in: over the last part of the pull, as the stock
        // has it.
        let risen = if frame.header {
            let x = ((pulled - m.dp(PULL_TITLE_FROM_DP)) / (m.dp(PULL_TITLE_DP) - m.dp(PULL_TITLE_FROM_DP))).clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        } else {
            0.0
        };
        // The row a finger holds darkens as part of the page, under what is
        // laid over the page.
        let press_row = |out: &mut Canvas| {
            if let (Some(press), Some((was, is))) = (self.row_press, &self.row_art) {
                let Some((x, y, _, _)) = row_part(press.rect, &frame.canvas) else { return };
                out.relay(was, is, x as i32, y as i32 - offset as i32, view.row);
            }
        };

        if let Some(art) = &frame.hero {
            // The field fills the screen and fades as the page scrolls; the
            // cards scroll over it. The version and the author's line fade
            // and shrink away first, then the wordmark.
            let glow = self.glow.as_ref().expect("the About page keeps its field");
            let fade = (1.0 - scroll / m.dp(ABOUT_FIELD_DP)).clamp(0.0, 1.0);
            let top = (widgets::bar_bottom(t) + m.dp(ABOUT_FIELD_DP)) / m.h as f32;
            let field = glow::sample(glow, out.w as usize, out.h as usize, FIELD_CELL, top, t.pal.bg, fade);
            let dither = self.dither.get_or_insert_with(|| glow::Dither::new(out.w as usize, out.h as usize));
            glow::paint(out, &field, fade, &glow::Layer { canvas: &frame.canvas, runs: &art.runs, offset: offset as isize }, dither);
            press_row(out);
            let range = m.dp(ABOUT_LOGO_DP) - widgets::bar_bottom(t);
            let v = (scroll / range).clamp(0.0, 1.0);
            art.version.draw_scaled(out, 0.0, 0.0, 1.0 - 0.1 * v, t.hero.version, 1.0 - v);
            art.author.draw_scaled(out, 0.0, 0.0, 1.0 - 0.1 * v, t.hero.version, 1.0 - v);
            let l = ((scroll - range) / m.dp(ABOUT_LOGO_FADE_DP)).clamp(0.0, 1.0);
            glow::ink_wordmark(out, &field, &glow.look().ink, &art.wordmark, 1.0 - 0.1 * l, 1.0 - l, fade, dither);
        } else {
            // The page rows on screen above a long list's rows, those rows,
            // and the page colour past the ends; every pixel is written
            // once.
            let h = out.h as f32;
            let span = frame.rows.as_ref().map(|r| ((r.edges[0] - offset).clamp(0.0, h), (r.bottom() - offset).clamp(0.0, h)));
            let (list_top, list_end) = span.unwrap_or((h, h));
            let first = (-offset).clamp(0.0, h) as usize;
            let last = (frame.canvas.h as f32 - offset).clamp(first as f32, list_top) as usize;
            if first < last {
                let from = offset as i32 + first as i32;
                out.put_rows(&frame.canvas, from, from + (last - first) as i32, first as i32);
            }
            out.fill_rect(0.0, 0.0, out.w as f32, first as f32, frame.bg);
            out.fill_rect(0.0, last as f32, out.w as f32, list_top - last as f32, frame.bg);
            let below = list_end.max(last as f32);
            out.fill_rect(0.0, below, out.w as f32, h - below, frame.bg);
            if let Some(rows) = &frame.rows {
                // A long list's rows on screen, each drawn when it first
                // shows. Those more than half a screen away are let go, and
                // their canvases drawn over again for the rows coming in, as
                // a list view recycles its rows.
                let near = rows.within(offset - h * NEAR_SCREENS, offset + h * (1.0 + NEAR_SCREENS));
                self.spare.extend(self.drawn.extract_if(.., |(i, _)| !near.contains(i)).map(|(_, c)| c));
                for i in rows.within(offset, offset + h) {
                    let k = match self.drawn.iter().position(|(j, _)| *j == i) {
                        Some(k) => k,
                        None => {
                            let (f, info) = fresh.expect("a page drawn again as it last showed has its rows in view drawn");
                            let mut c = self.spare.pop().unwrap_or_else(|| Canvas::new(out.w, 0));
                            c.resize((rows.edges[i + 1] - rows.edges[i]) as u32);
                            let cx = Ctx { t, f, info, state: &self.state, term: self.term.as_ref(), band: None };
                            pages::row(screen, &cx, i, &mut c);
                            self.drawn.push((i, c));
                            self.drawn.len() - 1
                        }
                    };
                    out.put(&self.drawn[k].1, (rows.edges[i] - offset) as i32);
                }
            } else {
                // Off a long list, its rows' canvases are not kept.
                self.spare.clear();
            }
            press_row(out);
            if let Some(fold) = &frame.fold {
                let (_, words) = self.search_words.as_ref().expect("a folding search bar's words are made with its page");
                fold.draw(out, t, words, offset);
            }
        }
        // The search page's round button and the home page's search bar
        // darken at once under a finger.
        if let Some(a) = pressing.filter(|a| matches!(a, Action::CloseSearch | Action::Open(Screen::Search))) {
            // The home page's pill answers from its dock, which keeps its
            // own hits; it darkens not.
            if let Some(r) = frame.hits.iter().find(|h| h.action == a).map(|h| h.rect)
                && let Some(r) = frame.shown(r, offset)
            {
                match a {
                    Action::CloseSearch => widgets::cancel_held(out, t, r),
                    _ => widgets::search_bar_held(out, t, r),
                }
            }
        }
        if let Some(caret) = frame.caret.as_ref().filter(|_| view.caret) {
            out.lay(&caret.art, caret.x, caret.y - offset as i32, 1.0);
        }
        let bar = view.bar;
        let strip = frame.pinned.as_ref().map(|p| (p, pinned_top(t, p, offset)));
        shine(out, Group::Page);
        if bar > 0.0 {
            match strip {
                // The strip under the bar is veiled with it, and the list
                // thins out below the strip.
                Some((p, top)) => widgets::strip_mask(out, t, frame.bg, bar, top.round(), top.round() + p.canvas.h as f32),
                None => {
                    let stops = if frame.hero.is_some() { &widgets::ABOUT_BAR_MASK[..] } else { &widgets::BAR_MASK[..] };
                    widgets::bar_mask(out, t, stops, frame.bg, bar);
                }
            }
        }
        if let Some((p, top)) = strip {
            out.put(&p.canvas, top.round() as i32);
            shine(out, Group::Strip);
        }
        // The page thins into its colour under the pill, as it does under
        // the bar at the top; then the dock, see-through but for what it
        // holds, is laid over it — putting it would black out the page
        // showing through. A page stretched at its end has it laid on after
        // the stretch, it being the screen's own.
        // The page thins into its colour under the pill, as it does under
        // the bar at the top; then the dock, see-through but for what it
        // holds, is laid over it — putting it would black out the page
        // showing through. A page stretched at its end is given the dock
        // again once the stretch is on, it being the screen's own.
        if let Some(d) = &frame.dock {
            let top = out.h - d.canvas.h;
            widgets::foot_mask(out, t, frame.bg, 1.0, d.canvas.h as f32);
            out.lay(&d.canvas, 0, top as i32, 1.0);
            shine(out, Group::Dock);
        }
        if frame.back {
            let (_, chip, x, y) = self.chip.as_ref().expect("a page's `<` is drawn with it");
            out.lay(chip, *x, *y, bar);
            if pressing == Some(Action::Back) {
                widgets::back_held(out, t);
            } else {
                widgets::back_arrow_down(out, t, t.pal.text, pulled);
            }
        }
        if let Some((glyph, action)) = frame.button {
            let (_, chip, x, y) = self.button_chip.as_ref().expect("a page's round button is drawn with its chip");
            out.lay(chip, *x, *y, bar);
            if pressing == Some(action) {
                widgets::button_held(out, t, glyph);
            } else {
                widgets::button_glyph(out, t, glyph, t.pal.text);
            }
        }
        if frame.back || frame.button.is_some() {
            shine(out, Group::Fixed);
        }
        self.put_bar_title(out, t, risen);
    }

    /// start, as the stock display page does. It is drawn with the page, so
    /// a page shrunk or stretched carries its name with it.
    fn put_bar_title(&mut self, out: &mut Canvas, t: &Theme, risen: f32) {
        let Some(frame) = self.frame.as_ref() else { return };
        if !(frame.header || frame.hero.is_some()) {
            return;
        }
        let m = &t.m;
        let dx = if self.screen() == Screen::Home { m.title_x - m.head_title_x } else { 0.0 };
        let (_, named, _) = self.titles.as_mut().expect("a page's titles are drawn with it");
        draw_faded(out, named, dx, 0.0, t.pal.text, 1.0 - risen, 0.0);
    }

    /// The large name a pull over the top brings in, held where the stock
    /// holds it — the same place however far the pull goes, and never
    /// stretched out of shape with the page.
    fn put_pull_title(&mut self, out: &mut Canvas, t: &Theme, pulled: f32) {
        let Some(frame) = self.frame.as_ref() else { return };
        if !frame.header {
            return;
        }
        let m = &t.m;
        // It comes in over the last part of the pull, and goes again at the
        // very top of it: there the chip alone is left, as the stock has it.
        let x = ((pulled - m.dp(PULL_TITLE_FROM_DP)) / (m.dp(PULL_TITLE_DP) - m.dp(PULL_TITLE_FROM_DP))).clamp(0.0, 1.0);
        let risen = x * x * (3.0 - 2.0 * x);
        if risen <= 0.0 {
            return;
        }
        let (_, _, pull_title) = self.titles.as_mut().expect("a page's titles are drawn with it");
        draw_faded(out, pull_title, 0.0, m.pull_title_cy - m.title_top, t.pal.text, risen, 0.0);
    }

    /// Lay the page's dock — the home page's pill, say — at the foot of
    /// `out`: the page thins into its colour under it, as it does under the
    /// bar at the top, and the dock, see-through but for what it holds, goes
    /// over — putting it would black out the page showing through.
    fn put_dock(&mut self, out: &mut Canvas, t: &Theme, view: &View) {
        let Some(frame) = self.frame.as_ref() else { return };
        let Some(d) = &frame.dock else { return };
        let top = out.h - d.canvas.h;
        widgets::foot_mask(out, t, frame.bg, 1.0, d.canvas.h as f32);
        out.lay(&d.canvas, 0, top as i32, 1.0);
        if let Some((g, r, radius, tint)) = view.light
            && g == Group::Dock
        {
            out.fill_round_rect(r.x, r.y, r.w, r.h, radius, tint);
        }
    }

    /// Where a page sliding in over the page left, or the page left
    /// sliding off, stands at `now`: how many pixels from the left edge the
    /// page in front stands, how many left of where it rests the page
    /// behind, and how dark that is; nothing once the slide is over. See
    /// [`Turn`].
    fn slid(&mut self, now: u64) -> Option<(i32, i32, f32)> {
        let turn = self.turn.as_mut()?;
        let (slide, back) = if turn.back { (BACK_SLIDE, true) } else { (OPEN_SLIDE, false) };
        let start = *turn.start.get_or_insert(now);
        let (p, done) = if back { slide.at_from(turn.from, start, now) } else { slide.at(start, now) };
        if done {
            self.backdrop = self.turn.take().map(|t| (t.left_screen, t.left));
            return None;
        }
        // Where the page in front stands, in screen widths from the left
        // edge: an opened page from off the right to its rest, a page
        // going back from its rest to off the right.
        let along = if back { p } else { 1.0 - p };
        let w = self.w as f32;
        // The page behind shifts with the page in front, and darkens on
        // its own quicker ramp, as the stock's does.
        let scrim = motion::smooth(now - start, BEHIND_DIM_MS);
        let dim = BEHIND_DIM * if back { 1.0 - scrim } else { scrim };
        Some(((along * w).round() as i32, (BEHIND_SHIFT * w * (1.0 - along)).round() as i32, dim))
    }

    /// Where the page shown stands as a finger swipes back from an edge at
    /// `now`: how far from the left edge it stands, in pixels — with the
    /// finger, or easing home after a lift short of going back. Nothing
    /// under a finger when the page below has not shown, or is not the one
    /// below it.
    fn edge_going(&mut self, now: u64) -> Option<f32> {
        if let Drag::Edge { start, from_left, x, .. } = self.drag {
            let travel = if from_left { x - start } else { start - x };
            if travel <= 0.0 {
                return None;
            }
            let parent = self.stack.len().checked_sub(2).map(|i| self.stack[i].0)?;
            let (screen, _) = self.backdrop.as_ref()?;
            if *screen != parent {
                return None;
            }
            return Some(travel);
        }
        let (at, done) = self.edge_back?.at(now);
        if done {
            self.edge_back = None;
            return None;
        }
        (at > 0.0).then_some(at)
    }

    /// Whether the cursor of the text field on `screen` shows at `now`: it
    /// comes up whole on each page it shows on and at each edit, then
    /// blinks.
    fn caret_up(&mut self, screen: Screen, now: u64) -> bool {
        let key = (screen, self.edits);
        if self.blink.is_none_or(|(s, e, _)| (s, e) != key) {
            self.blink = Some((screen, self.edits, now));
        }
        self.caret_shown = self.blink_at(now).is_some_and(|(on, _)| on);
        self.caret_shown
    }

    /// Draw the search bar on its way between the home page and the search
    /// page; see [`Morph`].
    fn compose_morph(&mut self, out: &mut Canvas, f: &Fonts, info: &DeviceInfo, clock: &str, now: u64, caret_on: bool) {
        let t = self.theme();
        let m = t.m;
        let mut morph = self.morph.take().expect("composing it");
        let (q, _) = morph.at(now);
        let (field, _) = widgets::search_layout(&t);
        let home = Rect::new(m.margin, m.content_top - morph.scroll, m.w as f32 - m.margin * 2.0, m.search_h);
        let along = |a: f32, b: f32| a + (b - a) * q;
        let bar = Rect::new(m.margin, along(home.y, field.y), along(home.w, field.w), m.search_h);
        let rise = bar.y - home.y;
        if !morph.into {
            // The home page's rows coming down with its bar.
            self.draw_rows(f, info, morph.scroll - rise, morph.scroll - rise + m.h as f32);
        }
        let frame = self.frame.as_ref().expect("rendered above");
        out.fill_rect(0.0, 0.0, out.w as f32, out.h as f32, frame.bg);
        if morph.into {
            // The search page's keyboard and what it shows under its
            // field, from its frame; that comes in once the bar is nearly
            // there.
            let (_, keys_top) = *morph.keyboard.get_or_insert_with(|| keyboard_strip(&t, frame));
            let (body, top) = morph.body.get_or_insert_with(|| {
                let top = (field.y + field.h).ceil() as i32;
                let mut body = Canvas::new(frame.canvas.w, (keys_top - top).max(0) as u32);
                body.put_rows(&frame.canvas, top, keys_top, 0);
                (body, top)
            });
            let (delay, span) = MORPH_BODY_MS;
            out.lay(body, 0, *top, (now.saturating_sub(morph.start + delay) as f32 / span as f32).min(1.0));
        } else {
            // The home page under its bar comes down with it.
            let below = m.content_top + m.search_h;
            out.put_rows(&frame.canvas, below.floor() as i32, frame.canvas.h as i32, (below - morph.scroll + rise).floor() as i32);
        }
        // The home page's title, in the bar at its left, rises with the page
        // it names and fades away over the search page.
        let title = morph.title.get_or_insert_with(|| Blurs::new(widgets::bar_title(&t, f, self.state.lang.pick(pages::HOME_TITLE))));
        let level = (1.0 - q / MORPH_TITLE_GONE).clamp(0.0, 1.0);
        draw_faded(out, title, m.title_x - m.head_title_x, rise - morph.scroll, t.pal.text, level, (1.0 - level) * m.dp(TITLE_BLUR_DP));
        if let Some((keys, top)) = &morph.keyboard {
            out.put(keys, (*top as f32 + (1.0 - q) * keys.h as f32).round() as i32);
        }
        widgets::search_capsule(out, &t, f, bar, self.state.lang.pick(pages::SEARCH_HINT));
        // The cursor shows from the start, going up with the field.
        if let Some(caret) = frame.caret.as_ref().filter(|_| morph.into && caret_on) {
            out.lay(&caret.art, caret.x, caret.y + (bar.y - field.y).round() as i32, 1.0);
        }
        let (disc, cross) = morph.cancel.get_or_insert_with(|| {
            let (disc, cross) = widgets::cancel_art(&t);
            (Blurs::new(disc), Blurs::new(cross))
        });
        let shown = ((q - MORPH_CANCEL.0) / (MORPH_CANCEL.1 - MORPH_CANCEL.0)).clamp(0.0, 1.0);
        let blur = (1.0 - shown) * m.dp(MORPH_CANCEL_BLUR_DP);
        draw_faded(out, disc, 0.0, 0.0, t.pal.search, shown, blur);
        draw_faded(out, cross, 0.0, 0.0, t.pal.text, shown, blur);
        self.morph = Some(morph);
        widgets::status_bar(out, &t, f, &self.bar(clock, info), t.pal.status);
        if let Some((text, _, soft)) = &self.toast {
            match soft {
                true => widgets::toast_soft(out, &t, f, text),
                false => widgets::toast(out, &t, f, text),
            }
        }
    }

    /// Put the page back where it rests, for a page just opened or returned
    /// to; its first frame shows the bar as its scroll has it.
    pub(super) fn settle_page(&mut self) {
        self.height = 0.0;
        self.fling = None;
        self.glide = None;
        self.pull = 0.0;
        self.bounce = None;
        self.seek = None;
        self.adjusting = false;
        self.titles = None;
        self.glow = None;
        self.row_press = None;
        self.row_art = None;
        let hero = self.screen() == Screen::About;
        self.bar = bar_fade(hero);
        self.snap = true;
    }

    /// Show the user what the runtime has to say about work it was asked
    /// to do.
    pub fn report(&mut self, text: &str, now: u64) {
        self.say(text, now);
    }

    /// The screenshot [`Effect::Screenshot`] asked for went where `saved`
    /// says, or did not, as the system says why.
    pub fn screenshot_saved(&mut self, saved: Result<Shot, String>, now: u64) {
        let l = self.state.lang;
        let text = match saved {
            Ok(Shot::Album) => l.pick(fmt::SCREENSHOT_SAVED).to_string(),
            Ok(Shot::Held) => l.pick(fmt::SCREENSHOT_HELD).to_string(),
            Err(why) => fmt::screenshot_failed(l, &why),
        };
        self.say(&text, now);
    }

    /// The screenshots held while the owner's storage was closed did not go
    /// into the gallery's once it opened, as the system says why.
    pub fn screenshots_not_kept(&mut self, why: &str, now: u64) {
        self.say(&fmt::screenshots_not_kept(self.state.lang, why), now);
    }

    /// File transfer could not be turned on or off as the switch says: it
    /// shows how it stands, and why.
    pub fn file_transfer_failed(&mut self, on: bool, why: &str, now: u64) {
        self.state.file_transfer = on;
        self.refresh();
        self.say(why, now);
    }

    pub(super) fn say(&mut self, text: &str, now: u64) {
        self.toast = Some((text.to_string(), now + TOAST_MS, false));
        self.dirty = true;
    }

    /// Show the user a message the page shows through, as the build
    /// number's answer is.
    pub fn report_soft(&mut self, text: &str, now: u64) {
        self.say_soft(text, now);
    }

    /// [`App::say`] with the page showing through the message.
    pub(super) fn say_soft(&mut self, text: &str, now: u64) {
        self.toast = Some((text.to_string(), now + TOAST_MS, true));
        self.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::testing::*;
    use gorp_info::Charge;

    #[test]
    fn a_page_composed_into_a_canvas_is_not_blank() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Home, W, H, PPD);
        let mut c = Canvas::new(W, H);
        app.compose(&mut c, &f, &i, "09:22", 0);
        assert!(c.sharpness() > 1000, "the page leaves ink: {}", c.sharpness());
    }

    #[test]
    fn the_lock_screen_frosts_what_the_page_showed() {
        fn sharpness(c: &Canvas) -> u64 {
            let (w, h) = (c.w, c.h);
            let mut sum = 0u64;
            for y in (h * 55 / 100..h * 75 / 100).step_by(3) {
                for x in (w / 10..w * 9 / 10).step_by(3) {
                    sum += u64::from(c.pixel(x, y).r.abs_diff(c.pixel(x + 3, y).r));
                }
            }
            sum
        }
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Home, W, H, PPD);
        let mut plain = Canvas::new(W, H);
        app.compose(&mut plain, &f, &i, "09:22", 0);
        app.wake_locked(1000);
        let mut glass = Canvas::new(W, H);
        app.compose(&mut glass, &f, &i, "09:22", 1000);
        assert!(sharpness(&glass) > sharpness(&plain) / 2, "the lock screen is its own picture, not the page softened");
    }

    #[test]
    fn a_page_drawn_a_band_at_a_time_is_the_page_drawn_whole() {
        let (f, i) = (fonts(), info());
        let state = State::default();
        // The About page lies over its field and is drawn whole.
        let screens = [
            Screen::Decrypt,
            Screen::Home,
            Screen::Settings,
            Screen::Reboot,
            Screen::Wipe,
            Screen::Mount,
            Screen::Install,
            Screen::Choose(Place::Storage),
            Screen::Specs,
            Screen::ScreenOff,
            Screen::Search,
            Screen::Backup,
            Screen::Restore,
            Screen::Advanced,
            Screen::Files,
            Screen::Terminal,
            Screen::Language,
            Screen::TimeZone,
            Screen::Logs,
            Screen::GorpUpdate,
            Screen::License,
            Screen::FontLicense,
            Screen::AboutGorp,
            Screen::Status,
            Screen::StatusBar,
            Screen::TempUnit,
            Screen::Egg,
            Screen::Fastboot,
            Screen::Erase,
            Screen::CantStart,
            Screen::Unhandled,
        ];
        for t in [Theme::light(W, H, PPD), Theme::dark(W, H, PPD).pressed()] {
            for screen in screens {
                let cx = |band| Ctx { t: &t, f: &f, info: &i, state: &state, term: None, band };
                let whole = pages::render(screen, &cx(None)).canvas;
                let row = whole.w as usize * 4;
                let differs = |c: &Canvas| c.data.chunks(row).zip(whole.data.chunks(row)).position(|(a, b)| a != b);
                // Cuts through cards, text and icons, and a band one row
                // tall, the bands joined one under another.
                let mut cuts: Vec<u32> = [0, 1, 377, 1201, 3000, 3001, 4444, u32::MAX].map(|k| k.min(whole.h)).to_vec();
                cuts.dedup();
                let mut joined: Option<Canvas> = None;
                for rows in cuts.windows(2) {
                    let part = pages::render(screen, &cx(Some(Band { rows: (rows[0], rows[1]), cols: (0, W) }))).canvas;
                    assert_eq!((part.h, part.held()), (whole.h, rows[0]..rows[1]), "{screen:?}: a band is laid out as the whole");
                    match &mut joined {
                        Some(c) => c.join(&part),
                        None => joined = Some(part),
                    }
                }
                let joined = joined.expect("a page has rows");
                assert!(joined.whole(), "{screen:?}: the bands make the whole");
                assert_eq!(differs(&joined), None, "{screen:?}: the first row drawn otherwise in bands");
                // The page drawn across a part at a time, as one sliding
                // in, into a canvas holding all of it: cuts through cards
                // and text, and a part one column wide.
                let mut across = Canvas::unfilled(W, whole.h, 0..whole.h);
                for cols in [0, 1, 333, 720, W - 1, W].windows(2) {
                    let part = pages::render(screen, &cx(Some(Band { rows: (0, whole.h), cols: (cols[0], cols[1]) }))).canvas;
                    assert_eq!(part.cols(), cols[0]..cols[1], "{screen:?}: a part across holds its columns");
                    across.replace(&part);
                }
                assert_eq!(differs(&across), None, "{screen:?}: the first row drawn otherwise across");
            }
        }
    }

    #[test]
    fn a_page_at_rest_draws_the_rows_below_the_screen_a_band_at_a_time() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        app.compose(&mut Canvas::new(W, H), &f, &i, "12:00", 0);
        assert_eq!(app.frame.as_ref().unwrap().canvas.held(), 0..H, "the page shown has the rows on screen drawn");
        let mut bands = 1;
        while app.draw_ahead(&f, &i) {
            bands += 1;
        }
        let t = app.theme();
        let whole = pages::render(Screen::Settings, &Ctx { t: &t, f: &f, info: &i, state: &app.state, term: None, band: None }).canvas;
        let page = &app.frame.as_ref().unwrap().canvas;
        assert!(whole.h > H + 1, "a page well over a screen long, drawn in {bands} more bands");
        assert!(page.whole() && page.data == whole.data, "the page drawn a band at a time is the page drawn whole");
    }

    #[test]
    fn a_page_typed_on_draws_again_only_what_changed_and_shows_what_it_would_drawn_anew() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Search, W, H, PPD);
        let mut out = Canvas::new(W, H);
        app.compose(&mut out, &f, &i, "12:00", 0);
        let anew = |app: &App| {
            let t = app.theme();
            pages::render(Screen::Search, &Ctx { t: &t, f: &f, info: &i, state: &app.state, term: None, band: None })
        };
        for cap in [Cap::Char('b'), Cap::Char('f'), Cap::Space, Cap::Backspace, Cap::Shift, Cap::Char('q')] {
            let (x, y) = spot(&mut app, &f, &i, Action::Type(cap));
            app.touch(Touch::Down(x, y), &f, 0);
            assert!(app.frame.is_some() && !app.stale.is_empty() || cap == Cap::Shift, "{cap:?}: the key held is drawn again on its own");
            app.compose(&mut out, &f, &i, "12:00", 0);
            assert!(app.frame.as_ref().unwrap().canvas.data == anew(&app).canvas.data, "{cap:?} held down");
            app.touch(Touch::Up, &f, 0);
            app.compose(&mut out, &f, &i, "12:00", 0);
            let (drawn, fresh) = (app.frame.as_ref().unwrap(), anew(&app));
            assert!(drawn.canvas.data == fresh.canvas.data, "{cap:?} typed");
            assert_eq!(drawn.hits.iter().map(|h| h.action).collect::<Vec<_>>(), fresh.hits.iter().map(|h| h.action).collect::<Vec<_>>(), "{cap:?} typed");
        }
        assert_eq!(app.state.search, "bfQ");
    }

    #[test]
    fn the_home_card_tells_of_a_battery_too_low_to_install_on() {
        let f = fonts();
        // Where the first row under the card starts: the card is that much
        // taller with a notice in it.
        let under = |i: &DeviceInfo| {
            let mut app = App::new(Screen::Home, W, H, PPD);
            app.frame(&f, i).hits.iter().find(|h| h.action == Action::Open(Screen::Install)).expect("an install row").rect.y
        };
        let plain = under(&info());
        assert!(under(&DeviceInfo { battery: Some(battery_at(19, Charge::Discharging)), ..info() }) > plain, "short of 20% unplugged");
        assert_eq!(under(&DeviceInfo { battery: Some(battery_at(20, Charge::Discharging)), ..info() }), plain);
        assert!(under(&DeviceInfo { battery: Some(battery_at(14, Charge::Charging)), ..info() }) > plain, "short of 15% charging");
        assert_eq!(under(&DeviceInfo { battery: Some(battery_at(16, Charge::Charging)), ..info() }), plain);
        let (title, note) = fmt::battery_low(Lang::Hans, 14, true);
        assert_eq!((title.as_str(), note.as_str()), ("电量仅剩 14%", "充电至 15% 以上才能安装"));
    }

    #[test]
    fn the_status_bar_carries_the_data_partitions_lock_and_the_temperature() {
        let i = DeviceInfo { battery: Some(battery_at(64, Charge::Charging)), ..info() };
        let mut app = App::new(Screen::Home, W, H, PPD);
        let bar = app.bar("12:00", &i);
        assert_eq!((bar.temp, bar.battery), (Some(352), Some((64, Some(Bolt::Charging)))), "the temperature to the tenth");
        let quick = DeviceInfo { battery: Some(gorp_info::Battery { quick: true, ..battery_at(64, Charge::Charging) }), ..info() };
        assert_eq!(app.bar("12:00", &quick).battery, Some((64, Some(Bolt::Quick))), "a quick charger draws the stock bar's quick bolt");
        let out = DeviceInfo { battery: Some(battery_at(64, Charge::Discharging)), ..info() };
        assert_eq!(app.bar("12:00", &out).battery, Some((64, None)), "no bolt with the cable out");
        let lock = |app: &mut App, data: Data| {
            app.state.data = data;
            app.bar("12:00", &i).data
        };
        assert_eq!(lock(&mut app, Data::Locked { user: 0, keys: Keys::Digits, checking: false }), Some(false), "shut while its files are out of reach");
        assert_eq!(lock(&mut app, Data::Open), Some(true));
        assert_eq!(lock(&mut app, Data::Erased), None, "nothing to open once wiped");
        let none = app.bar("12:00", &info());
        assert_eq!(none.temp, None, "a phone without a fuel gauge");
    }

    #[test]
    fn the_cursor_blinks_and_comes_up_whole_at_each_edit() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Search, &f, &i);
        let mut screen = Canvas::new(W, H);
        let mut shows = |app: &mut App, now: u64| {
            app.compose(&mut screen, &f, &i, "12:00", now);
            app.caret_shown
        };
        assert!(shows(&mut app, 1000), "it comes up whole on the page");
        assert_eq!(app.deadline(1200), Some(1500), "the loop wakes when it turns");
        assert!(!shows(&mut app, 1500), "half a second on it hides");
        assert!(shows(&mut app, 2000));
        assert!(!shows(&mut app, 2600));
        tap(&mut app, &f, &i, Action::Type(Cap::Char('b')));
        assert!(shows(&mut app, 2700), "an edit brings it back whole at once");
        assert!(!shows(&mut app, 3200));
        tap(&mut app, &f, &i, Action::CloseSearch);
        assert_eq!(app.screen(), Screen::Home, "the round button leaves the search");
        assert!(!shows(&mut app, 3300), "no cursor off the page");
        assert!(app.deadline(3300).is_none_or(|d| d > 10_000), "nor a wake for it, only for the screen going off");
    }


}
