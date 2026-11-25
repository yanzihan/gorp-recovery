//! GORP's own update page: asking GitHub for its newest release and
//! updating to it.

use super::*;

/// How far asking GitHub for GORP's newest release has come.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum GorpCheck {
    #[default]
    Idle,
    Asking,
    Failed(Unanswered),
    Answered(Newest),
}

/// Updating GORP, as its page shows it: downloading the newest release's
/// build for the phone, then writing it into the recovery partition, how
/// far that has come, and how it ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GorpJob {
    /// None until the download has begun.
    pub stage: Option<GorpStage>,
    /// Bytes a second, while it downloads.
    pub rate: u64,
    pub outcome: Option<GorpEnd>,
    /// Stopping the download was asked for and is under way.
    pub stopping: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GorpStage {
    Download(Progress),
    /// The build is written into the recovery partition and read back:
    /// bytes so far, of all.
    Write { done: u64, total: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GorpEnd {
    /// The build is in the recovery partition.
    Updated,
    /// The download was stopped; what it downloaded is kept to go on from.
    Stopped,
    /// The download did not end with the build whole.
    Download(Failure),
    /// The build could not go in, or where it goes could not be told: why.
    /// Nothing was written.
    NotWritten(String),
    /// Writing it into the recovery partition failed, after some of it was
    /// written: why.
    WriteFailed(String),
}

impl App {
    /// What GitHub answered of GORP's newest release.
    pub fn gorp_checked(&mut self, answer: Result<Newest, Unanswered>) {
        self.state.gorp_check = match answer {
            Ok(newest) => GorpCheck::Answered(newest),
            Err(why) => GorpCheck::Failed(why),
        };
        if matches!(self.screen(), Screen::Home | Screen::GorpUpdate) {
            self.refresh();
        }
    }

    /// How far updating GORP has come, and how fast the download goes,
    /// in bytes a second.
    pub fn gorp_progress(&mut self, stage: GorpStage, rate: u64) {
        let job = self.state.gorp_job.as_mut().expect("only an update under way moves on");
        job.stage = Some(stage);
        job.rate = rate;
        if self.screen() == Screen::GorpUpdate {
            self.refresh();
        }
    }

    /// Updating GORP has ended: its page says how, lit for the user to
    /// read.
    pub fn gorp_ended(&mut self, end: GorpEnd, now: u64) {
        let job = self.state.gorp_job.as_mut().expect("only an update under way ends");
        job.stopping = false;
        job.outcome = Some(end);
        self.wake(now);
        self.refresh();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::testing::*;

    fn gorp_newest(newer: bool) -> Newest {
        Newest {
            version: "0.1.4".into(),
            newer,
            build: Some(Build {
                name: "gorp-v0.1.4-p3q-G9980ZHSGHZB1.zip".into(),
                url: "https://api.github.com/repos/yanzihan/GORP-Galaxy/releases/assets/719751598".into(),
                link: "https://github.com/yanzihan/GORP-Galaxy/releases/download/v0.1.4/gorp-v0.1.4-p3q-G9980ZHSGHZB1.zip".into(),
                size: 42_739_608,
                sha256: "62b66f7d13a0eb6c9af3359b5ec6f9c223fd9a86b1f8abab3e9d2646cb2ce534".into(),
            }),
            notes: Default::default(),
            published: None,
        }
    }

    /// The home page scrolled to its foot, where the update and about rows
    /// stand.
    fn at_foot(app: &mut App, f: &Fonts, i: &DeviceInfo, now: u64) {
        let t = app.theme();
        let foot = (app.frame(f, i).height(&t) - H as f32).max(0.0);
        scroll_to(app, f, foot, now);
    }

    #[test]
    fn gorp_updates_from_its_newest_release_and_its_page_stays_until_the_build_is_in() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Home, W, H, PPD);
        app.refresh();
        let offered = |app: &mut App| app.frame(&f, &i).hits.iter().any(|h| h.action == Action::Open(Screen::GorpUpdate));
        assert!(!offered(&mut app), "a phone whose WLAN the recovery does not bring up");
        app.state.wlan = Some(Wlan::default());
        app.refresh();
        assert!(!offered(&mut app), "a phone that keeps no recovery partition");
        app.state.recovery_partitions = true;
        app.refresh();
        at_foot(&mut app, &f, &i, 0);
        assert!(tap(&mut app, &f, &i, Action::Open(Screen::GorpUpdate)).is_empty(), "nothing is asked without a network");
        assert!(tap(&mut app, &f, &i, Action::CheckGORP).is_empty());
        assert_eq!(app.screen(), Screen::Wlan, "asking takes a network, which the WLAN page joins");
        app.key(Key::Back, 0);
        app.set_wlan(connected("GORP"));
        assert_eq!(tap(&mut app, &f, &i, Action::CheckGORP), vec![Effect::CheckGORP]);
        assert_eq!(app.state.gorp_check, GorpCheck::Asking);
        app.gorp_checked(Ok(gorp_newest(true)));
        let build = gorp_newest(true).build.unwrap();
        app.state.install = Install::Waiting;
        assert!(tap(&mut app, &f, &i, Action::UpdateGORP).is_empty(), "an install under way goes first");
        app.state.install = Install::Idle;
        assert_eq!(tap(&mut app, &f, &i, Action::UpdateGORP), vec![Effect::UpdateGORP(build.clone())]);
        app.gorp_progress(GorpStage::Download(Progress::Downloading { done: 10_000_000, total: 42_739_608 }), 2_000_000);
        app.key(Key::Back, 0);
        assert_eq!(app.screen(), Screen::GorpUpdate, "the page stays while the build downloads");
        assert_eq!(tap(&mut app, &f, &i, Action::StopGorpUpdate), vec![Effect::StopGorpUpdate]);
        assert!(!app.frame(&f, &i).hits.iter().any(|h| h.action == Action::StopGorpUpdate), "stopping, it is not asked again");
        // An end lights the panel, and a touch just after only keeps it lit.
        app.gorp_ended(GorpEnd::Stopped, 0);
        assert_eq!(tap_at(&mut app, &f, &i, Action::UpdateGORP, 2000), vec![Effect::UpdateGORP(build.clone())], "a download stopped carries on");
        app.gorp_progress(GorpStage::Write { done: 1 << 20, total: 4 << 20 }, 0);
        assert!(!app.frame(&f, &i).hits.iter().any(|h| h.action == Action::StopGorpUpdate), "writing goes on to its end");
        app.key(Key::Back, 2100);
        assert_eq!(app.screen(), Screen::GorpUpdate, "nor is the page left while the build is written");
        app.gorp_ended(GorpEnd::Updated, 3000);
        assert_eq!(tap_at(&mut app, &f, &i, Action::RebootTo(Target::Recovery), 5000), vec![Effect::Reboot(Target::Recovery)]);
        app.key(Key::Back, 5100);
        assert_eq!(app.screen(), Screen::Home);
    }

    #[test]
    fn the_gorp_page_asks_github_as_it_opens_once_a_network_is_joined() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Home, W, H, PPD);
        app.state.wlan = Some(connected("GORP"));
        app.state.recovery_partitions = true;
        app.refresh();
        at_foot(&mut app, &f, &i, 0);
        assert_eq!(tap(&mut app, &f, &i, Action::Open(Screen::GorpUpdate)), vec![Effect::CheckGORP]);
        app.gorp_checked(Err(Unanswered::Failed("GitHub answered 403 Forbidden: API rate limit exceeded".into())));
        app.key(Key::Back, 0);
        at_foot(&mut app, &f, &i, 0);
        assert_eq!(tap(&mut app, &f, &i, Action::Open(Screen::GorpUpdate)), vec![Effect::CheckGORP], "a failed check is tried again");
        app.gorp_checked(Ok(gorp_newest(false)));
        assert!(!app.frame(&f, &i).hits.iter().any(|h| h.action == Action::UpdateGORP), "nothing newer to update to");
        assert_eq!(tap(&mut app, &f, &i, Action::CheckGORP), vec![Effect::CheckGORP], "and can be asked for again without leaving the page");
        app.gorp_checked(Ok(gorp_newest(false)));
        app.key(Key::Back, 0);
        at_foot(&mut app, &f, &i, 0);
        assert!(tap(&mut app, &f, &i, Action::Open(Screen::GorpUpdate)).is_empty(), "an answer heard is not asked again");
    }
}
