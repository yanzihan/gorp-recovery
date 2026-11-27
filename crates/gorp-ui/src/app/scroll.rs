//! Where the page stands as it scrolls: dragged by a finger, gliding on,
//! springing back from past its end, or eased along for the keys.

use super::*;

impl App {
    /// Where the page comes to rest: where the keys are scrolling it to, or
    /// where it is.
    pub(super) fn resting(&self) -> f32 {
        self.seek.map_or(self.top().1, |(target, _)| target)
    }

    /// A page come to rest with its search bar part folded eases on from
    /// there to fold the bar away or unfold it whole, whichever is nearer.
    pub(super) fn settle_fold(&mut self, now: u64) {
        let Some(fr) = self.frame.as_ref() else { return };
        let at = self.top().1;
        let rest = fr.settle(at).min(self.max_scroll());
        if rest != at {
            self.seek = Some((rest, Spring::new(now, at - rest, 0.0, FOLD_PERIOD)));
            self.dirty = true;
        }
    }

    /// A page let go in the range its large title opens in is drawn home as
    /// if by a magnet, as the stock's is. `dir` is the way the page was last
    /// moved: up takes it all the way back to the bar, its title landing in
    /// its place however small the push; down opens the rest of the way and
    /// stays, however small the pull; neither — a finger that stopped before
    /// lifting — goes by how far the room was opened, half of it opening it
    /// whole.
    pub(super) fn settle_head(&mut self, now: u64, dir: f32) {
        let at = self.top().1;
        let head = self.head_max();
        let bar = dir > 0.0 || (dir == 0.0 && -at < head / 2.0);
        let target = if bar { 0.0 } else { -head };
        if target != at {
            self.seek = Some((target, Spring::new(now, at - target, 0.0, HEAD_SNAP_PERIOD)));
            self.dirty = true;
        }
    }

    /// Scroll the page to `target` for the keys, easing there.
    pub(super) fn seek_to(&mut self, target: f32, now: u64) {
        let at = self.top().1;
        self.fling = None;
        self.seek = (target != at).then(|| (target, Spring::new(now, at - target, 0.0, SEEK_PERIOD)));
        self.dirty = true;
    }

    /// Whether the page is gliding, springing back, or easing on of its own
    /// accord at `now`.
    pub(super) fn in_motion(&self, now: u64) -> bool {
        self.fling.is_some_and(|fl| !fl.at(now).1) || self.bounce.is_some_and(|b| !b.at(now).1) || self.seek.is_some_and(|(_, s)| !s.at(now).1)
    }

    /// Stop a page gliding, springing back or easing on of its own accord,
    /// where it has got to, for a finger to hold: one past its end stays
    /// out there as the finger's pull. Whether there was one.
    pub(super) fn catch(&mut self, now: u64) -> bool {
        let glide = self.fling.take().is_some_and(|fl| !fl.at(now).1);
        let seeking = self.seek.take().is_some_and(|(_, s)| !s.at(now).1);
        let spring = self.bounce.take().map(|b| b.at(now)).filter(|&(_, done)| !done);
        if let Some((offset, _)) = spring {
            self.pull = motion::unrubber(offset, self.h as f32);
        }
        glide || seeking || spring.is_some()
    }

    /// Move the page `d` pixels under a dragging finger (positive moves it
    /// up). Past an end the finger's travel goes into the pull, which the
    /// page follows with growing resistance; coming back undoes the pull
    /// before the page scrolls again.
    /// Move the page `d` pixels under a dragging finger (positive moves it
    /// up). Above its top the page opens the space its large title stands
    /// in, as the stock page does, down to where that title's room ends;
    /// past either end the finger's travel goes into the pull, which the
    /// page follows with growing resistance; coming back undoes the pull
    /// before the page scrolls again.
    pub(super) fn drag_by(&mut self, d: f32) {
        self.dirty = true;
        let mut d = d;
        if self.pull != 0.0 {
            let pull = self.pull + d;
            if pull * self.pull > 0.0 {
                self.pull = pull;
                return;
            }
            self.pull = 0.0;
            d = pull;
        }
        let max = self.max_scroll();
        let head = self.head_max();
        let top = self.top_mut();
        let next = top.1 + d;
        top.1 = next.clamp(-head, max);
        self.pull = next - top.1;
    }

    /// How far above its top the page opens for its large title, in pixels:
    /// as tall as the stock display page's own room for it, on the pages
    /// that carry a title.
    pub(super) fn head_max(&self) -> f32 {
        let m = &self.theme().m;
        match self.frame.as_ref() {
            Some(fr) if fr.header => m.dp(HEAD_DP),
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::testing::*;
    use gorp_info::Charge;

    #[test]
    fn pulling_past_the_top_resists_and_springs_back() {
        let f = fonts();
        let mut app = App::new(Screen::Reboot, W, H, PPD);
        app.touch(Touch::Down(700.0, 1000.0), &f, 0);
        app.touch(Touch::Move(700.0, 1300.0), &f, 100);
        app.touch(Touch::Move(700.0, 1800.0), &f, 600);
        let shown = app.overscroll(600);
        let max = app.theme().m.dp(OVERSCROLL_DP);
        assert!((shown + max).abs() < 0.5, "the page stops at the stock list's stretch: {shown}");
        assert_eq!(app.top().1, 0.0);
        // Dragging back first undoes the pull itself; the page stands at
        // the same hair's give until the finger is back over it.
        let pull = app.pull;
        app.touch(Touch::Move(700.0, 1150.0), &f, 1000);
        assert!(app.pull.abs() < pull.abs(), "the pull eases off: {} then {}", pull, app.pull);
        assert!((app.overscroll(1000) + max).abs() < 0.5, "and the page holds its hair's give");
        app.touch(Touch::Up, &f, 1400);
        assert!(app.overscroll(1400) < 0.0);
        assert_eq!(app.deadline(1400), Some(0));
        app.tick(1500);
        assert!(app.overscroll(1500) > app.overscroll(1400), "on its way back");
        app.tick(3000);
        assert_eq!(app.overscroll(3000), 0.0);
        assert_eq!(app.deadline(3000), app.idle_due());
    }

    #[test]
    fn a_page_pulled_past_its_end_can_be_caught() {
        let f = fonts();
        let mut app = App::new(Screen::Reboot, W, H, PPD);
        app.touch(Touch::Down(700.0, 1000.0), &f, 0);
        app.touch(Touch::Move(700.0, 1500.0), &f, 500);
        app.touch(Touch::Up, &f, 1000);
        app.tick(1050);
        let held = app.overscroll(1050);
        app.touch(Touch::Down(700.0, 1200.0), &f, 1050);
        app.tick(1500);
        assert!((app.overscroll(1500) - held).abs() < 1.0, "the finger holds it where it was");
        app.touch(Touch::Up, &f, 1600);
        app.tick(4000);
        assert_eq!(app.overscroll(4000), 0.0);
    }

    #[test]
    fn a_page_let_go_in_its_large_title_comes_home_or_opens_whole() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        app.frame(&f, &i);
        let head = app.head_max();
        assert!(head > 0.0, "a page with a title has room for it");
        // Down the page's margin, clear of what it holds.
        let x = app.theme().m.margin / 2.0;
        // The page follows the finger, and let go inside the range its
        // title opens in it is drawn home as the stock draws it: let go
        // pulling down, however short the pull, it opens the title whole
        // and stays; let go pushing up, however short the push, it goes
        // back to the bar.
        let let_go = |app: &mut App, d: f32, now: u64| {
            app.touch(Touch::Down(x, 2000.0), &f, now);
            app.touch(Touch::Move(x, 2000.0 + d), &f, now + 100);
            let at = app.top().1;
            app.touch(Touch::Up, &f, now + 110);
            app.tick(now + 3000);
            at
        };
        assert_eq!(let_go(&mut app, head / 4.0, 0), -head / 4.0, "a small pull follows the finger");
        assert_eq!(app.top().1, -head, "let go pulling down, the title opens whole and stays");
        assert_eq!(let_go(&mut app, -30.0, 4000), -head + 30.0, "a push up moves the page the little it is pushed");
        assert_eq!(app.top().1, 0.0, "let go pushing up, it goes back to the bar");
        assert_eq!(let_go(&mut app, head, 6000), -head, "as far down as the room goes");
        assert_eq!(app.top().1, -head, "pulled whole, it stays open");
        // Half way open, a push up takes it all the way home.
        app.touch(Touch::Down(x, 2000.0), &f, 8000);
        for k in 1..=5u64 {
            app.touch(Touch::Move(x, 2000.0 - head / 20.0 * k as f32), &f, 8000 + 16 * k);
        }
        assert!(app.top().1 < -head / 2.0, "the page closes under the finger");
        app.touch(Touch::Up, &f, 8088);
        assert!(app.seek.is_some(), "let go on its way up, it is on its way home");
        app.tick(11000);
        assert_eq!(app.top().1, 0.0, "and lands with its title in the bar");
        // The pull past the room still resists and comes back to it whole.
        app.touch(Touch::Down(x, 2000.0), &f, 12000);
        app.touch(Touch::Move(x, 2000.0 + head), &f, 12100);
        app.touch(Touch::Move(x, 2000.0 + head + 400.0), &f, 12200);
        assert!(app.overscroll(12200) < 0.0, "past that the pull resists");
        app.touch(Touch::Up, &f, 12300);
        app.tick(15000);
        assert_eq!(app.top().1, -head, "let go, it comes back to the title whole");
        assert_eq!(app.overscroll(15000), 0.0);
        // Dragged up again, the title goes away.
        app.touch(Touch::Down(x, 2000.0), &f, 16000);
        app.touch(Touch::Move(x, 2000.0 - head), &f, 16100);
        assert_eq!(app.top().1, 0.0, "the page closes over its title again");
    }

    #[test]
    fn a_page_let_go_pulling_down_rides_into_the_title_without_dropping_to_the_top() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        app.frame(&f, &i);
        let head = app.head_max();
        let x = app.theme().m.margin / 2.0;
        // A small pull let go: the page rides on into the title's room as
        // one movement — it must not drop back to the top on the way and
        // only jump into the room at the end.
        app.touch(Touch::Down(x, 2000.0), &f, 0);
        app.touch(Touch::Move(x, 2000.0 + head / 4.0), &f, 100);
        assert_eq!(app.top().1, -head / 4.0);
        app.touch(Touch::Up, &f, 110);
        app.tick(200);
        let part = app.top().1;
        assert!(part < -head / 4.0 - 20.0, "it goes on into the room: {part}");
        assert!(part >= -head, "and not past its end: {part}");
        app.tick(3000);
        assert_eq!(app.top().1, -head, "it comes to rest with the title whole");
        // Pushing up from there rides back out the same way.
        app.touch(Touch::Down(x, 2000.0), &f, 4000);
        app.touch(Touch::Move(x, 2000.0 - head / 3.0), &f, 4100);
        app.touch(Touch::Up, &f, 4110);
        app.tick(4200);
        let part = app.top().1;
        assert!(part > -head * 2.0 / 3.0 + 20.0, "it goes on out of the room: {part}");
        assert!(part <= 0.0, "and not past the top: {part}");
        app.tick(6000);
        assert_eq!(app.top().1, 0.0, "it comes to rest with the title in the bar");
    }

    #[test]
    fn dragging_scrolls_and_does_not_tap() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        let (x, y) = spot(&mut app, &f, &i, Action::Toggle(Switch::Vibrate));
        assert!(y < H as f32, "the switch is on the first screen");
        let end = app.max_scroll();
        app.touch(Touch::Down(x, y), &f, 0);
        app.touch(Touch::Move(x, y - 100.0), &f, 0);
        app.touch(Touch::Move(x, y - 100.0 - end), &f, 0);
        app.touch(Touch::Up, &f, 0);
        assert!(app.state.vibrate, "the switch was not flipped");
        assert_eq!(app.top().1, app.max_scroll());
    }

    #[test]
    fn a_flick_glides_on_and_comes_to_rest() {
        let f = fonts();
        // Every reading there is, for a page long enough to glide on.
        let battery = gorp_info::Battery {
            level: 80,
            charge: Charge::Discharging,
            temp: Some(300),
            health: Some("Good".into()),
            cycles: Some(169),
            design: Some(5_500_000),
            full: Some(5_095_000),
            voltage: Some(4_200_000),
            quick: false,
            plugged: false,
            sources: Vec::new(),
        };
        let i = DeviceInfo {
            os_version: Some("G9980ZHSGHZB1".into()),
            android: Some("16".into()),
            battery: Some(battery),
            ..info()
        };
        let mut app = App::new(Screen::Specs, W, H, PPD);
        app.frame(&f, &i);
        let lift = flick(&mut app, &f, 1000, 20.0);
        let lifted = app.top().1;
        assert_eq!(lifted, 100.0);
        assert_eq!(app.deadline(lift), Some(0), "the page moves on after the lift");
        app.tick(lift + 50);
        assert!(app.top().1 > lifted);
        for ms in (100..5000).step_by(8) {
            app.tick(lift + ms);
        }
        assert_eq!(app.deadline(lift + 5000), app.idle_due(), "the glide comes to rest");
        let rest = app.top().1;
        assert!(rest > lifted + 300.0 && rest < app.max_scroll(), "{rest}");
    }

    #[test]
    fn a_page_drawn_again_as_work_goes_on_keeps_its_scroll() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Home, W, H, PPD);
        app.backup_started(false, Place::Storage, true);
        app.backup_plan((0..20).map(|k| (format!("part{k}"), 1_000_000)).collect());
        let at = |done| BackupAt { item: 0, done, of: 1_000_000, checking: false };
        app.backup_at(at(0));
        app.frame(&f, &i);
        // A finger drags the page up while the work tells how far it has
        // come, each time drawing the page again.
        app.touch(Touch::Down(700.0, 2400.0), &f, 0);
        for k in 1..=4u64 {
            app.touch(Touch::Move(700.0, 2400.0 - 200.0 * k as f32), &f, 8 * k);
        }
        let dragged = app.top().1;
        assert!(dragged > 0.0);
        app.backup_at(at(500_000));
        app.touch(Touch::Move(700.0, 1400.0), &f, 40);
        assert_eq!((app.top().1, app.pull), (dragged + 200.0, 0.0), "the page goes on from where it was");
        app.touch(Touch::Up, &f, 48);
        let lifted = app.top().1;
        app.backup_at(at(600_000));
        app.tick(98);
        assert!(app.top().1 > lifted, "a glide goes on through the page being drawn again");
        assert_eq!(app.overscroll(98), 0.0, "and does not spring back from the top");
    }

    #[test]
    fn a_glide_into_the_end_comes_to_rest_on_it_without_a_bounce() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        app.frame(&f, &i);
        // A flick short enough that the page does not reach its end under
        // the finger: the glide runs into it, as a fling does.
        let lift = flick(&mut app, &f, 1000, 26.0);
        let m = app.theme().m;
        let (mut furthest, mut back) = (0.0f32, None);
        for ms in (8..2000).step_by(8) {
            app.tick(lift + ms);
            let far = app.overscroll(lift + ms);
            furthest = furthest.max(far);
            assert!(far <= m.dp(OVERSCROLL_DP) + 0.5, "{ms}: {far} past the end");
            if far == 0.0 && back.is_none() && furthest > 0.0 {
                back = Some(ms);
            }
        }
        assert_eq!(app.top().1, app.max_scroll(), "it comes to rest on the end");
        // It eases in and stops there: the page never goes past the end at
        // all — the stock's own fling, frame by frame, does not overshoot.
        assert_eq!(furthest, 0.0, "no overshoot: {furthest}");
        assert!(back.is_none());
        assert_eq!(app.deadline(lift + 2000), app.idle_due());
    }

    #[test]
    fn a_finger_that_stops_before_lifting_leaves_the_page_still() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        app.frame(&f, &i);
        let end = app.max_scroll();
        app.touch(Touch::Down(700.0, 2000.0), &f, 1000);
        app.touch(Touch::Move(700.0, 2000.0 - end / 2.0), &f, 1008);
        app.touch(Touch::Move(700.0, 2000.0 - end), &f, 1016);
        app.touch(Touch::Up, &f, 1100);
        assert!(app.fling.is_none());
        assert_eq!(app.top().1, app.max_scroll(), "the page went as far as it goes");
    }

    #[test]
    fn touching_a_gliding_page_stops_it_without_pressing() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        app.frame(&f, &i);
        let lift = flick(&mut app, &f, 1000, 20.0);
        app.tick(lift + 30);
        assert!(app.fling.is_some(), "the page is gliding");
        let held = app.top().1;
        let (x, y) = spot(&mut app, &f, &i, Action::Toggle(Switch::Vibrate));
        assert!(y > 0.0 && y < H as f32, "the switch is on screen");
        app.touch(Touch::Down(x, y), &f, lift + 40);
        app.tick(lift + 500);
        assert_eq!(app.top().1, held, "the page stopped under the finger");
        app.touch(Touch::Up, &f, lift + 520);
        assert!(app.state.vibrate, "the switch was not flipped");
        assert!(app.fling.is_none());
    }

    #[test]
    fn an_edge_swipe_goes_back_over_a_gliding_page() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Settings, &f, &i);
        app.frame(&f, &i);
        let lift = flick(&mut app, &f, 1000, 10.0);
        app.tick(lift + 30);
        app.touch(Touch::Down(10.0, 1600.0), &f, lift + 40);
        app.touch(Touch::Move(90.0, 1605.0), &f, lift + 48);
        let under = app.top().1;
        app.tick(lift + 64);
        assert!(app.top().1 > under, "the page glides on under the swipe");
        app.touch(Touch::Move(400.0, 1610.0), &f, lift + 72);
        app.touch(Touch::Up, &f, lift + 80);
        assert_eq!(app.screen(), Screen::Home);
    }

    #[test]
    fn a_finger_dragging_from_the_edge_catches_a_gliding_page() {
        let (f, i) = (fonts(), info());
        let mut app = opened(Screen::Settings, &f, &i);
        app.frame(&f, &i);
        let lift = flick(&mut app, &f, 1000, 10.0);
        app.tick(lift + 30);
        app.touch(Touch::Down(10.0, 1600.0), &f, lift + 40);
        app.tick(lift + 48);
        assert!(app.fling.is_some(), "landing at the edge leaves the glide going");
        app.touch(Touch::Move(12.0, 1500.0), &f, lift + 56);
        assert!(app.fling.is_none(), "dragging the page catches it");
        let held = app.top().1;
        app.touch(Touch::Move(12.0, 1450.0), &f, lift + 64);
        assert_eq!(app.top().1, held + 50.0, "and it follows the finger from there");
    }

    #[test]
    fn a_button_stops_a_gliding_page() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        app.frame(&f, &i);
        let lift = flick(&mut app, &f, 1000, 20.0);
        assert!(app.fling.is_some(), "the page is gliding");
        app.key(Key::Back, lift + 20);
        assert!(app.fling.is_none());
    }

    #[test]
    fn the_title_stands_in_the_bar_from_the_start_and_the_bar_comes_once_content_slides_under() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        app.frame(&f, &i);
        assert!(!app.bar.on, "no bar over any content yet");
        scroll_to(&mut app, &f, 10.0, 0);
        assert!(app.bar.on, "the content slides under the bar");
        assert_eq!(app.bar.level(900), 1.0, "the bar comes in 100 ms");
        scroll_to(&mut app, &f, 0.0, 1000);
        assert!(!app.bar.on);
    }

    #[test]
    fn pulling_the_page_down_over_its_top_brings_the_large_title_in() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Settings, W, H, PPD);
        let m = app.theme().m;
        // Ink standing in the middle of the space above the content: none
        // at rest, the page naming itself at the left of the bar.
        // Ink standing where the stock holds the large title's middle,
        // however far the pull goes.
        let middle = |app: &mut App, now: u64, d: f32| {
            let mut c = Canvas::new(W, H);
            app.compose(&mut c, &f, &i, "09:22", now);
            let (x0, x1) = (W * 2 / 5, W * 3 / 5);
            let cy = m.pull_title_cy as u32;
            let _ = d;
            ((cy - 40)..(cy + 40)).flat_map(|y| (x0..x1).map(move |x| (x, y))).filter(|&(x, y)| c.pixel(x, y).r < 100).count()
        };
        app.frame(&f, &i);
        let x = m.margin / 2.0;
        let rest = middle(&mut app, 0, 0.0);
        app.touch(Touch::Down(x, 600.0), &f, 16);
        app.touch(Touch::Move(x, 1100.0), &f, 32);
        assert!(app.top().1 < 0.0, "the page is pulled down over its top");
        let pulled = -app.top().1;
        let shown = middle(&mut app, 32, pulled);
        assert!(shown > rest + 150, "the pull has brought the large title in, centred: {rest} then {shown}");
        app.touch(Touch::Up, &f, 48);
        app.tick(2000);
        assert!(app.top().1 < 0.0, "let go, the page stays open");
        assert_eq!(app.overscroll(2000), 0.0, "let go, the page comes back");
    }

    #[test]
    fn the_about_page_brings_the_bar_once_its_content_slides_under_it() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::About, W, H, PPD);
        app.frame(&f, &i);
        let t = app.theme();
        assert!(!app.bar.on, "the large title stands over the page");
        // The page has no field of colour under it any more: its bar comes
        // up as any page's does.
        let under = (app.frame(&f, &i).content_top - widgets::bar_bottom(&t) - t.m.dp(20.0)).max(0.0);
        scroll_to(&mut app, &f, under + 6.0, 0);
        assert!(app.bar.on, "scrolled under the bar, it is up");
    }

    #[test]
    fn a_scrolled_page_gone_back_to_has_its_bar_from_its_first_frame() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Home, W, H, PPD);
        tap(&mut app, &f, &i, Action::Open(Screen::Settings));
        app.frame(&f, &i);
        let end = app.max_scroll();
        scroll_to(&mut app, &f, end, 0);
        app.tick(2000);
        assert_eq!(app.bar.level(2000), 1.0, "scrolled down, the bar is up");
        tap_at(&mut app, &f, &i, Action::Open(Screen::Language), 3000);
        assert_eq!(app.screen(), Screen::Language);
        tap_back(&mut app, &f, &i, 4000);
        assert_eq!(app.screen(), Screen::Settings);
        let mut c = Canvas::new(W, H);
        app.tick(4008);
        app.compose(&mut c, &f, &i, "12:00", 4008);
        assert_eq!(app.top().1, end, "the page is where it was left");
        assert_eq!(app.bar.level(4008), 1.0, "its bar is up from the first frame");
    }
}
