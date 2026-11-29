use crate::app::{
    Action, BackupAt, BackupEnd, BackupJob, ClashChoice, Confirm, Damage, Data, Dock, EraseStop, Field, FileKind, FileOp, FileTask,
    Folder, Frame, FsAction, FsChoice, FsRow, Hit, Install, JobEnd, Keys, Place, Rows, Screen, GorpCheck, GorpEnd,
    Drive, GorpJob, GorpStage, Slider, Source, State, Switch, Target, UsbLink, Wipe, ADDABLE, BACKUP_PARTS,
    DATA_ERASED, DATA_PARTITION, FASTBOOT_CHOICES, SCREEN_OFF, SD_CARD_UNREADABLE, SD_CARD_WANTED, TARGETS, TIME_ZONES, USB_DRIVE_UNREADABLE,
    USB_DRIVE_WANTED, WIPES, installs,
};
use crate::canvas::Canvas;
use crate::color::Rgba;
use crate::editor;
use crate::files;
use crate::fmt::{self, Verb};
use crate::font::Fonts;
use crate::geom::Rect;
use crate::lang::{Lang, Text};
use crate::search;
use crate::term::{self, Term};
use crate::theme::Theme;
use crate::tr;
use crate::icons::{self, Icon};
use crate::widgets::{self, Caption, Detail, Outline, Row, Spec, Tone, Trail};
use gorp_info::{DeviceInfo, VERSION};
use gorp_install::{Outcome, Reflash, Refusal, Stage};
use gorp_net::download::Progress;
use gorp_net::supplicant::Security;
use gorp_net::wlan::{Bands, Network, Power, Stage as Joining};
use std::path::Path;

// The colours the stock Settings fills its icons' tiles with, the same in
// light and dark mode.
const BLUE: Rgba = Rgba::rgb(0x38, 0x7a, 0xff);
const GREEN: Rgba = Rgba::rgb(0x65, 0xc2, 0x3b);
const PURPLE: Rgba = Rgba::rgb(0x68, 0x68, 0xa3);
const SLATE: Rgba = Rgba::rgb(0x8c, 0x9d, 0xb0);
const ORANGE: Rgba = Rgba::rgb(0xfd, 0xbe, 0x4e);
const RED: Rgba = Rgba::rgb(0xe5, 0x48, 0x4d);
/// The stock Settings' own colour for its security and privacy tile.
const VIOLET: Rgba = Rgba::rgb(0x71, 0x5a, 0xff);

/// What every page draws from: style, typefaces, the device readings, and
/// what the pages hold, from the choices made on them to where the data
/// partition stands.
pub struct Ctx<'a> {
    pub t: &'a Theme,
    pub f: &'a Fonts,
    pub info: &'a DeviceInfo,
    pub state: &'a State,
    /// The shell the terminal page shows, once one has started.
    pub term: Option<&'a Term>,
    /// The part of the page to draw; all of it if none is given. The page
    /// is laid out whole either way.
    pub band: Option<Band>,
}

/// Rows `rows` of a page, and of them the columns `cols`, each from the
/// first to one past the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Band {
    pub rows: (u32, u32),
    pub cols: (u32, u32),
}

pub fn render(screen: Screen, cx: &Ctx) -> Frame {
    match screen {
        Screen::Decrypt => decrypt(cx),
        Screen::Home => home(cx),
        Screen::Settings => settings(cx),
        Screen::Reboot => reboot(cx),
        Screen::Wipe => wipe(cx),
        Screen::Mount => mount(cx),
        Screen::Install => install(cx),
        Screen::Choose(place) => choose(cx, place),
        Screen::Installing => installing(cx),
        Screen::About => about(cx),
        Screen::Specs => specs(cx),
        Screen::ScreenOff => screen_off(cx),
        Screen::Search => search(cx),
        Screen::Backup => backup(cx),
        Screen::Restore => restore(cx),
        Screen::RestoreBackup => restore_backup(cx),
        Screen::BackupJob => backup_job(cx),
        Screen::Advanced => advanced(cx),
        Screen::Files => files(cx),
        Screen::FileInfo => file_info(cx),
        Screen::Permissions => permissions(cx),
        Screen::Editor => editor(cx),
        Screen::Terminal => terminal(cx),
        Screen::Relabel => relabel(cx),
        Screen::Filesystems => filesystems(cx),
        Screen::Filesystem => filesystem(cx),
        Screen::PartWork => part_work(cx),
        Screen::Battery => battery(cx),
        Screen::LicenseText => license_text(cx),
        Screen::Wallpaper => wallpaper(cx),
        Screen::WallpaperPick => wallpaper_pick(cx),
        Screen::Language => language(cx),
        Screen::TimeZone => time_zone(cx),
        Screen::DateTime => date_time(cx),
        Screen::SetDate => set_date(cx),
        Screen::SetTime => set_time(cx),
        Screen::Logs => logs(cx),
        Screen::GorpUpdate => gorp_update(cx),
        Screen::License => license(cx),
        Screen::FontLicense => font_license(cx),
        Screen::AboutGorp => about_gorp(cx),
        Screen::Status => status(cx),
        Screen::StatusBar => status_bar(cx),
        Screen::TempUnit => temp_unit(cx),
        Screen::Egg => egg(cx),
        Screen::Fastboot => fastboot(cx),
        Screen::Erase => erase(cx),
        Screen::CantStart => cant_start(cx),
        Screen::Unhandled => unhandled(cx),
        Screen::Rename => rename(cx),
        Screen::Clash => clash(cx),
        Screen::FileJob => file_job(cx),
        Screen::Wlan => wlan(cx),
        Screen::WlanPassword => wlan_password(cx),
        Screen::WlanNetwork => wlan_network(cx),
        Screen::WlanAdd => wlan_add(cx),
    }
}

/// Label and colour of each swipe-to-confirm control: the filesystem
/// page's as `s` says what it is to do.
pub fn confirm_label(which: Confirm, s: &State) -> (&'static str, bool) {
    const INSTALL: Text = ["滑动以安装", "滑動以安裝", "Slide to install"];
    let (label, danger) = match which {
        Confirm::Filesystem => match s.fs_action {
            FsAction::Repair => (["滑动以修复", "滑動以修復", "Slide to repair"], true),
            FsAction::Remake(_) => (["滑动以更换", "滑動以更換", "Slide to change"], true),
        },
        // The ways out of the recovery swipe red, as the pages that lose
        // what the phone holds do; coming back to the system, or resting,
        // does not.
        Confirm::Reboot => (["滑动以重启", "滑動以重新啟動", "Slide to reboot"], matches!(TARGETS[s.reboot], Target::Recovery | Target::Bootloader)),
        Confirm::Wipe => (["滑动以清除", "滑動以清除", "Slide to wipe"], true),
        Confirm::Flash => (["滑动以刷入", "滑動以刷入", "Slide to flash"], true),
        Confirm::Backup => (["滑动以备份", "滑動以備份", "Slide to back up"], false),
        Confirm::Restore => (["滑动以恢复", "滑動以還原", "Slide to restore"], true),
        Confirm::FactoryReset => (["滑动以恢复出厂设置", "滑動以恢復原廠設定", "Slide to factory reset"], true),
        Confirm::DeleteEntry | Confirm::DeleteBackup => (["滑动以删除", "滑動以刪除", "Slide to delete"], true),
        Confirm::RunScript => (INSTALL, true),
        Confirm::Relabel => (["滑动以修复", "滑動以修復", "Slide to fix"], true),
    };
    (s.lang.pick(label), danger)
}

/// The home page's large title, and what its search bar and the search
/// page's field say while nothing is typed.
pub const HOME_TITLE: Text = ["GORP恢复模式", "GORP恢復模式", "GORP-Recovery"];
pub const SEARCH_HINT: Text = ["搜索功能", "搜尋功能", "Search features"];

/// The ways out the page lists, each with what it is where its name alone
/// may not say it.
const REBOOT_TARGETS: [(Text, Option<Text>); 4] = [
    (["系统", "系統", "System"], None),
    (["恢复模式", "復原模式", "Recovery"], None),
    (["下载模式（Odin）", "下載模式（Odin）", "Download mode (Odin)"], None),
    (["关机", "關機", "Power off"], None),
];

/// What to know about the cable once Odin's mode is up.
const ODIN_NOTE: Text = [
    "进入下载模式后，如果电脑认不到设备，把 USB 线拔掉重插一次即可。",
    "進入下載模式後，如果電腦認不到裝置，把 USB 線拔掉重插一次即可。",
    "Once in download mode, unplug the USB cable and plug it back in if the computer does not see the phone.",
];

/// What pages are called both on the rows that open them and in their own
/// titles.
const WLAN: Text = ["WLAN", "Wi-Fi", "Wi-Fi"];
const DECRYPT: Text = ["解密", "解密", "Decrypt"];
const ADVANCED: Text = ["高级功能", "進階功能", "Advanced features"];
const SETTINGS: Text = ["设置", "設定", "Settings"];
const REBOOT: Text = ["重启", "重新啟動", "Reboot"];
const ABOUT: Text = ["关于手机", "關於手機", "About phone"];
const LOGS: Text = ["导出日志", "匯出記錄", "Export logs"];
const SCREEN_TIMEOUT: Text = ["息屏时间", "螢幕自動關閉", "Screen timeout"];
const GORP_UPDATE: Text = ["GORP 更新", "GORP 更新", "GORP update"];
const FILES: Text = ["文件管理", "檔案管理", "File manager"];
const TERMINAL: Text = ["终端", "終端機", "Terminal"];
const LANGUAGE: Text = ["语言", "語言", "Language"];
const TIME_ZONE: Text = ["时区", "時區", "Time zone"];
const DATE_TIME: Text = ["日期和时间", "日期與時間", "Date and time"];
const AUTO_DATE_TIME: Text = ["自动日期和时间", "自動日期與時間", "Automatic date and time"];
const SET_DATE: Text = ["设置日期", "設定日期", "Set date"];
const SET_TIME: Text = ["设置时间", "設定時間", "Set time"];
/// The years the date page offers, the first and the last.
const YEARS: std::ops::RangeInclusive<i32> = 2024..=2035;
const SET_TIME_ZONE: Text = ["选择时区", "選擇時區", "Select time zone"];
const HOUR24: Text = ["使用 24 小时制", "使用 24 小時制", "Use 24-hour format"];
const LICENSE: Text = ["开源许可", "開放原始碼授權", "Open source licenses"];
const FONTS: Text = ["界面字体", "介面字型", "UI fonts"];
/// The faces the pages are set in, as the row says them.
const FACES: &str = "Inter + Noto Sans SC";
/// The row the terms are opened from, under the page's own name.
const LICENSE_ROW: Text = ["许可证", "授權條款", "Licence"];

/// A canvas for a page `h` tall in the colour `bg`, holding the rows `cx`
/// asks to be drawn.
fn sheet(cx: &Ctx, h: u32, bg: Rgba) -> Canvas {
    let w = cx.t.m.w;
    let Band { rows, cols } = cx.band.unwrap_or(Band { rows: (0, h), cols: (0, w) });
    Canvas::band(w, h, rows.0..rows.1, cols.0..cols.1, bg)
}

fn page(cx: &Ctx) -> Canvas {
    sheet(cx, cx.t.m.h, cx.t.pal.bg)
}

/// A canvas tall enough for a scrolling page; [`fit`] trims it to the content.
fn long_page(cx: &Ctx) -> Canvas {
    sheet(cx, cx.t.m.h * 3, cx.t.pal.bg)
}

/// How tall a long page whose content ends at `bottom` is: to the bottom
/// margin after it, and never shorter than one screen.
fn fitted(t: &Theme, bottom: f32) -> u32 {
    ((bottom + t.m.margin * 2.0).ceil() as u32).max(t.m.h)
}

/// Trim a long page to its content plus the bottom margin, and never shorter
/// than one screen.
fn fit(c: Canvas, t: &Theme, bottom: f32) -> Canvas {
    c.crop_height(fitted(t, bottom))
}

fn hits(rects: &[Rect], actions: &[Action]) -> Vec<Hit> {
    rects.iter().zip(actions).map(|(&rect, &action)| Hit { rect, action }).collect()
}

/// Recovery home, laid out like the Settings root: title, search, a device
/// card, then grouped entries. The status bar carries the readings: the
/// data partition's lock and the battery's temperature.
pub fn home(cx: &Ctx) -> Frame {
    let (t, f, i, l) = (cx.t, cx.f, cx.info, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    // The search pill floats at the foot of the page, as One UI 9 keeps
    // its own.
    let (canvas, pill) = widgets::search_pill(t, f, l.pick(SEARCH_HINT));
    let dock = Dock { canvas, hits: vec![Hit { rect: pill, action: Action::Open(Screen::Search) }], over: true };
    let mut y = t.m.content_top + t.m.after_search;
    let cards_top = y;

    let sub = match &i.os_version {
        Some(v) => format!("{} · {v}", i.codename),
        None => i.codename.clone(),
    };
    // Under the phone's name the card holds only what asks for something to
    // be done: a battery too low to install on.
    let low = match i.battery.as_ref().and_then(gorp_install::battery_refusal) {
        Some(Refusal::Battery { level, charging }) => Some(fmt::battery_low(l, level, charging)),
        _ => None,
    };
    let card = widgets::device_card(&mut c, t, f, y, &i.model, &sub, &[]);
    out.push(Hit { rect: card.rows[0], action: Action::Open(Screen::About) });
    y = card.bottom;
    // A battery too low to install on is said under the phone's card, not
    // among the rows of one: every row in a card opens something.
    if let Some((title, note)) = &low {
        y = widgets::footnote_in(&mut c, t, f, y, &format!("{title}，{note}"), t.pal.danger);
    }
    y += t.m.card_gap;
    // On a phone whose WLAN the recovery brings up, the WLAN comes first
    // under the device, as on the stock settings home.
    let mut rows = Vec::new();
    let mut opens = Vec::new();
    if let Some(w) = &cx.state.wlan {
        let on = !matches!(w.power, Power::Off | Power::Failed(_));
        rows.push(Row::new(l.pick(WLAN)).icon(BLUE, Icon::Wlan).trail(Trail::Split(on)));
        opens.push(Action::Open(Screen::Wlan));
    }
    if !rows.is_empty() {
        let first = widgets::list(&mut c, t, f, y, &rows);
        out.extend(hits(&first.rows, &opens));
        // The switch at the row's end turns the WLAN on or off on its own;
        // the rest of the row opens the page, as One UI 9 splits its own.
        let m = &t.m;
        let right = m.w as f32 - m.margin;
        let row = first.rows[0];
        let reach = m.dp(6.0);
        let zone = Rect::new(right - m.inner - m.switch_w - reach, row.y, m.switch_w + reach, row.h);
        out.push(Hit { rect: zone, action: Action::Toggle(Switch::Wlan) });
        y = first.bottom + t.m.card_gap;
    }
    let tools = widgets::list(&mut c, t, f, y, &[
        Row::new(l.pick(["安装", "安裝", "Install"])).icon(GREEN, Icon::Install),
        Row::new(l.pick(["备份", "備份", "Backup"])).icon(BLUE, Icon::Backup),
        Row::new(l.pick(["恢复", "還原", "Restore"])).icon(PURPLE, Icon::Restore),
        Row::new(l.pick(["挂载", "掛載", "Mount"])).icon(SLATE, Icon::Mount),
        Row::new(l.pick(DECRYPT)).icon(VIOLET, Icon::Security).trail(Trail::Value(fmt::data(l, &cx.state.data))),
    ]);
    out.extend(hits(&tools.rows, &[
        Action::Open(Screen::Install),
        Action::Open(Screen::Backup),
        Action::Open(Screen::Restore),
        Action::Open(Screen::Mount),
        Action::Open(Screen::Decrypt),
    ]));
    y = tools.bottom + t.m.card_gap;
    let system = widgets::list(&mut c, t, f, y, &[
        Row::new(l.pick(["清除数据", "清除資料", "Wipe data"])).icon(RED, Icon::Wipe),
        Row::new(l.pick(LOCK_SCREEN)).icon(BLUE, Icon::ScreenLock),
        Row::new(l.pick(ADVANCED)).icon(ORANGE, Icon::Advanced),
        Row::new(l.pick(SETTINGS)).icon(PURPLE, Icon::General),
        Row::new(l.pick(REBOOT)).icon(PURPLE, Icon::Power),
    ]);
    out.extend(hits(&system.rows, &[
        Action::Open(Screen::Wipe),
        Action::LockPanel,
        Action::Open(Screen::Advanced),
        Action::Open(Screen::Settings),
        Action::Open(Screen::Reboot),
    ]));
    // What the recovery is and what it updates to, by themselves at the
    // foot of the page.
    y = system.bottom + t.m.card_gap;
    let mut rows = Vec::new();
    let mut opens = Vec::new();
    if cx.state.offers(Screen::GorpUpdate) {
        let row = Row::new(l.pick(GORP_UPDATE)).icon(BLUE, Icon::Google);
        rows.push(match gorp_value(cx) {
            Some(value) => row.trail(Trail::Value(value)),
            None => row,
        });
        opens.push(Action::Open(Screen::GorpUpdate));
    }
    rows.push(Row::new(l.pick(ABOUT)).icon(PURPLE, Icon::AboutPhone));
    opens.push(Action::Open(Screen::About));
    let about = widgets::list(&mut c, t, f, y, &rows);
    out.extend(hits(&about.rows, &opens));
    // The page keeps the pill's strip clear under its end.
    let height = fitted(t, about.bottom + dock.canvas.h as f32);
    Frame { back: false, dock: Some(dock), ..Frame::new(t, c.crop_height(height), out, l.pick(HOME_TITLE), cards_top) }
}

/// Preferences, opening with the stock「显示与亮度」theme previews.
pub fn settings(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let themes = widgets::theme_picker(&mut c, t, f, l, top + t.m.dp(8.9));
    out.extend(hits(&themes.rows, &[Action::Theme { dark: false }, Action::Theme { dark: true }]));
    let mut y = widgets::section(&mut c, t, f, themes.bottom, l.pick(["亮度", "亮度", "Brightness"]));
    let off = fmt::screen_off(l, SCREEN_OFF[s.screen_off]);
    let below = Row::new(l.pick(SCREEN_TIMEOUT)).trail(Trail::Value(&off));
    let slider = widgets::slider_card(&mut c, t, f, y, Caption::Sun, l.pick(["亮度", "亮度", "Brightness"]), s.brightness, Some(below));
    out.push(Hit { rect: slider.track, action: Action::Slider(Slider::Brightness) });
    if let Some(r) = slider.below {
        out.push(Hit { rect: r, action: Action::Open(Screen::ScreenOff) });
    }
    y = widgets::section(&mut c, t, f, slider.bottom, l.pick(["振动", "震動", "Vibration"]));
    let below = Row::new(l.pick(["触摸振动", "觸控震動", "Touch vibration"])).trail(Trail::Switch(s.vibrate));
    let vibration = widgets::slider_card(&mut c, t, f, y, Caption::Vibrate, l.pick(["振动", "震動", "Vibration"]), s.vibration, Some(below));
    out.push(Hit { rect: vibration.track, action: Action::Slider(Slider::Vibration) });
    if let Some(r) = vibration.below {
        out.push(Hit { rect: r, action: Action::Toggle(Switch::Vibrate) });
    }
    y = widgets::section(&mut c, t, f, vibration.bottom, l.pick(["锁屏", "鎖屏", "Lock screen"]));
    let lock = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(["锁屏壁纸", "鎖屏桌布", "Lock screen wallpaper"]))]);
    out.extend(hits(&lock.rows, &[Action::Open(Screen::Wallpaper)]));
    y = widgets::section(&mut c, t, f, lock.bottom, l.pick(STATUS_BAR));
    let status = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(STATUS_BAR))]);
    out.extend(hits(&status.rows, &[Action::Open(Screen::StatusBar)]));
    y = widgets::section(&mut c, t, f, status.bottom, l.pick(["通用", "一般", "General"]));
    let general = widgets::list(&mut c, t, f, y, &[
        Row::new(l.pick(LANGUAGE)).subtitle(l.named()).sub_tint(t.pal.sub_value),
        Row::new(l.pick(DATE_TIME)),
    ]);
    out.extend(hits(&general.rows, &[Action::Open(Screen::Language), Action::Open(Screen::DateTime)]));
    y = widgets::section(&mut c, t, f, general.bottom, "USB");
    let usb = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(["文件传输", "檔案傳輸", "File transfer"])).trail(Trail::Switch(s.file_transfer))]);
    out.extend(hits(&usb.rows, &[Action::Toggle(Switch::FileTransfer)]));
    let note = l.pick([
        "开启后，可在电脑上管理内部存储中的文件，需先完成「解密」。",
        "開啟後，可在電腦上管理內部儲存空間中的檔案，需先完成「解密」。",
        "When on, a computer can manage the files in internal storage, once it is decrypted.",
    ]);
    y = widgets::footnote(&mut c, t, f, usb.bottom, note);
    Frame::new(t, fit(c, t, y), out, l.pick(SETTINGS), top)
}

/// The status bar's own settings: what it shows, and what it makes up.
pub fn status_bar(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let m = &t.m;
    let rows = widgets::list(&mut c, t, f, top, &[
        Row::new(l.pick(SHOW_SPEED)).trail(Trail::Switch(s.status_speed)),
        Row::new(l.pick(SHOW_TEMP)).trail(Trail::Split(s.status_temp)),
    ]);
    // The temperature's switch at the row's end turns it on or off on its
    // own; the rest of the row opens the unit, as the home page splits its
    // WLAN's row.
    out.extend(hits(&rows.rows, &[Action::Toggle(Switch::Speed), Action::Open(Screen::TempUnit)]));
    let row = rows.rows[1];
    let right = m.w as f32 - m.margin;
    let reach = m.dp(6.0);
    let zone = Rect::new(right - m.inner - m.switch_w - reach, row.y, m.switch_w + reach, row.h);
    out.push(Hit { rect: zone, action: Action::Toggle(Switch::Temp) });
    // The data partition's lock, on a card of its own.
    let lock = widgets::list(&mut c, t, f, rows.bottom + m.card_gap, &[Row::new(l.pick(SHOW_LOCK)).trail(Trail::Switch(s.status_lock))]);
    out.extend(hits(&lock.rows, &[Action::Toggle(Switch::Lock)]));
    // The mobile network the bar makes up, last of all: on a card of its
    // own, with what it says of itself under it. With the WLAN joined there
    // is no mobile network to make up, so its 5G cannot be turned on.
    let wifi = s.wlan.as_ref().and_then(|w| w.joined.as_ref()).is_some_and(|j| matches!(j.stage, Joining::Connected(_)));
    let mut five_g = Row::new(l.pick(SIM_5G)).trail(Trail::Switch(s.sim_5g));
    if wifi {
        five_g = five_g.off();
    }
    let sim = widgets::list(&mut c, t, f, lock.bottom + m.card_gap, &[Row::new(l.pick(SIM_MOBILE)).trail(Trail::Switch(s.sim_mobile)), five_g]);
    out.extend(hits(&sim.rows[..1], &[Action::Toggle(Switch::Mobile)]));
    if !wifi {
        out.push(Hit { rect: sim.rows[1], action: Action::Toggle(Switch::FiveG) });
    }
    let bottom = widgets::footnote(&mut c, t, f, sim.bottom, l.pick(SIM_NOTE));
    Frame::new(t, fit(c, t, bottom), out, l.pick(STATUS_BAR), top)
}

/// The temperature's unit, chosen as the stock chooses a list's value.
pub fn temp_unit(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let rows = widgets::list(&mut c, t, f, top, &[
        Row::new(l.pick(CELSIUS)).trail(Trail::Check(!s.temp_fahrenheit)),
        Row::new(l.pick(FAHRENHEIT)).trail(Trail::Check(s.temp_fahrenheit)),
    ]);
    out.extend(hits(&rows.rows, &[Action::TempUnit(false), Action::TempUnit(true)]));
    Frame::new(t, fit(c, t, rows.bottom), out, l.pick(TEMP_UNIT), top)
}

const STATUS_BAR: Text = ["状态栏", "狀態列", "Status bar"];
const SHOW_SPEED: Text = ["显示实时网速", "顯示即時網速", "Show real-time network speed"];
const SHOW_TEMP: Text = ["显示电池温度", "顯示電池溫度", "Show battery temperature"];
const SIM_MOBILE: Text = ["模拟移动网络", "模擬行動網路", "Simulate mobile network"];
const SIM_5G: Text = ["模拟5G数据", "模擬5G數據", "Simulate 5G data"];
const SIM_NOTE: Text = [
    "只是模拟移动网络数据，没有实际功能和效果",
    "只是模擬行動網路資料，沒有實際功能和效果",
    "Only a made-up mobile network: it does nothing real.",
];
const SHOW_LOCK: Text = ["显示解密图标", "顯示解密圖示", "Show the decryption mark"];
const TEMP_UNIT: Text = ["温度单位", "溫度單位", "Temperature unit"];
const CELSIUS: Text = ["摄氏度（°C）", "攝氏度（°C）", "Celsius (°C)"];
const FAHRENHEIT: Text = ["华氏度（°F）", "華氏度（°F）", "Fahrenheit (°F)"];

/// What the settings page says beside its GORP update entry: an update
/// under way, or a newer release found.
fn gorp_value(cx: &Ctx) -> Option<&'static str> {
    let (s, l) = (cx.state, cx.state.lang);
    if s.updating_gorp() {
        return Some(l.pick(["正在更新", "正在更新", "Updating"]));
    }
    match (s.gorp_newest(), &s.gorp_job) {
        (_, Some(GorpJob { outcome: Some(GorpEnd::Updated), .. })) => Some(l.pick(["已更新", "已更新", "Updated"])),
        (Some(n), _) if n.newer && n.build.is_some() => Some(l.pick(["有新版本", "有新版本", "New version"])),
        _ => None,
    }
}

/// How long the screen stays on with nothing touched, opened from the
/// settings.
pub fn screen_off(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let top = t.m.content_top;
    let labels = SCREEN_OFF.map(|ms| fmt::screen_off(l, ms));
    let rows: Vec<Row> = labels.iter().enumerate().map(|(k, label)| Row::new(label).trail(Trail::Check(s.screen_off == k))).collect();
    let times = widgets::list(&mut c, t, f, top, &rows);
    let picks: Vec<Action> = (0..SCREEN_OFF.len()).map(Action::ScreenOff).collect();
    let note = l.pick([
        "超过所选时间未操作，屏幕将变暗并熄灭，按电源键即可点亮。",
        "超過所選時間未操作，螢幕將變暗並關閉，按電源鍵即可喚醒。",
        "After the time chosen with nothing touched, the screen dims and turns off. Press the power key to light it again.",
    ]);
    let y = widgets::footnote(&mut c, t, f, times.bottom, note);
    if SCREEN_OFF[s.screen_off].is_none() {
        let note = l.pick([
            "屏幕将保持常亮，长时间显示同一画面可能留下残影。",
            "螢幕將保持恆亮，長時間顯示同一畫面可能留下殘影。",
            "The screen stays on. Showing the same image for long may leave it burnt in.",
        ]);
        widgets::footnote(&mut c, t, f, y, note);
    }
    Frame::new(t, c, hits(&times.rows, &picks), l.pick(SCREEN_TIMEOUT), top)
}

/// Mount manager: the logical partitions super holds, each with a switch to
/// mount it read-only or unmount it; one that programs are using says
/// which, and stays.
pub fn mount(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;

    let y = widgets::section_first(&mut c, t, f, top, l.pick(["分区", "分割區", "Partitions"]));
    let bottom = match &s.mounts {
        Err(why) => {
            let y = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(["无法读取分区", "無法讀取分割區", "Couldn't read the partitions"])).trail(Trail::None)]).bottom;
            widgets::footnote(&mut c, t, f, y, why)
        }
        Ok(mounts) if mounts.is_empty() => {
            widgets::list(&mut c, t, f, y, &[Row::new(l.pick(["暂无可挂载的分区", "沒有可掛載的分割區", "No partitions to mount"])).trail(Trail::None)]).bottom
        }
        Ok(mounts) => {
            let subs: Vec<String> = mounts
                .iter()
                .map(|m| {
                    let (point, holders) = (&m.point, m.holders.join(l.pick(["、", "、", ", "])));
                    match m.holders.is_empty() {
                        true => point.clone(),
                        false => tr!(l, "{point} · {holders} 正在使用", "{point} · {holders} 正在使用", "{point} · in use by {holders}"),
                    }
                })
                .collect();
            let rows: Vec<Row> = mounts
                .iter()
                .zip(&subs)
                .map(|(m, sub)| {
                    let trail = if m.holders.is_empty() { Trail::Switch(m.mounted) } else { Trail::Text(l.pick(["使用中", "使用中", "In use"])) };
                    Row::new(&m.base).subtitle(sub).trail(trail)
                })
                .collect();
            let list = widgets::list(&mut c, t, f, y, &rows);
            out.extend(list.rows.iter().zip(mounts).enumerate().map(|(i, (&rect, m))| {
                let action = match m.holders.is_empty() {
                    true => Action::MountToggle(i),
                    false => Action::Unavailable(l.pick(["无法卸载正在使用的分区", "無法卸載正在使用的分割區", "A partition in use can't be unmounted"])),
                };
                Hit { rect, action }
            }));
            let y = match &s.mount_failure {
                Some(failure) => widgets::footnote(&mut c, t, f, list.bottom, &fmt::mount_failure(l, failure)),
                None => list.bottom,
            };
            let about = l.pick([
                "仅显示 super 中的分区，挂载后均为只读。",
                "僅顯示 super 中的分割區，掛載後均為唯讀。",
                "Only partitions in super show here, all mounted read-only.",
            ]);
            widgets::footnote(&mut c, t, f, y, about)
        }
    };

    Frame::new(t, fit(c, t, bottom), out, l.pick(["挂载", "掛載", "Mount"]), top)
}

pub fn about(cx: &Ctx) -> Frame {
    let (t, f, i, l) = (cx.t, cx.f, cx.info, cx.state.lang);
    let m = &t.m;
    // The page is its own: no field of colour turns under it, so it is laid
    // out and drawn as the settings pages are.
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let tone = Tone::page(t);
    let top = m.content_top + m.dp(6.0);
    let mut y = top;
    // The phone's own names and serial, where the stock's page opens.
    y = about_device(&mut c, t, f, y, i, l);

    let pages = widgets::list_toned(
        &mut c,
        t,
        f,
        y + m.card_gap,
        &[
            Row::new(l.pick(STATUS_INFO)),
            Row::new(l.pick(LICENSE)),
            Row::new(l.pick(SOFTWARE_INFO)),
            Row::new(l.pick(BATTERY_INFO)),
        ],
        &tone,
    );
    out.extend(hits(
        &pages.rows,
        &[Action::Open(Screen::Status), Action::Open(Screen::License), Action::Open(Screen::Specs), Action::Open(Screen::Battery)],
    ));
    Frame::new(t, fit(c, t, pages.bottom), out, l.pick(ABOUT), top)
}

const BATTERY_INFO: Text = ["电池信息", "電池資訊", "Battery"];
const STATUS_INFO: Text = ["状态信息", "狀態資訊", "Status information"];
const SOFTWARE_INFO: Text = ["软件信息", "軟體資訊", "Software information"];

/// The card the stock's own page opens with: the name the phone is sold by,
/// then what its settings call it — the product and the model's own name —
/// and the serial its bootloader keeps; then, where the stock names the
/// phone's carrier, what the recovery is. Gives where it ends.
fn about_device(c: &mut Canvas, t: &Theme, f: &Fonts, top: f32, i: &DeviceInfo, l: Lang) -> f32 {
    let m = &t.m;
    let (x, right) = (m.margin, m.w as f32 - m.margin);
    let wide = right - x;
    let (edge, title_px, px) = (m.dp(24.0), m.dp(22.0), m.dp(13.0));
    // The phone's picture stands at the card's left where the package
    // carries one, the words beside it, as the stock's page has them.
    let picture = crate::device::picture();
    let label_x = x + if picture.is_some() { m.dp(116.0) } else { edge };
    let value_x = label_x + m.dp(94.0);
    // The name under the picture leaves out the mark every model carries:
    // what the settings call the phone is its own name, as the stock's page
    // gives it.
    let mut rows = vec![(l.pick(PRODUCT), i.model.strip_prefix("Galaxy ").unwrap_or(&i.model).to_string())];
    if let Some(v) = &i.product_model {
        rows.push((l.pick(MODEL_NAME), v.clone()));
    }
    if let Some(v) = &i.serial {
        rows.push((l.pick(SERIAL), v.clone()));
    }
    // The recovery's own, in the section the stock gives the phone's SIM.
    let mut about = vec![(l.pick(GORP_VERSION), VERSION.to_string()), (l.pick(MAINTAINER), MAINTAINER_NAME.to_string())];
    if let Some(v) = &i.built {
        about.push((l.pick(BUILT_ON), v.clone()));
    }
    let row_h = m.dp(21.7);
    let section_h = m.dp(24.7) * about.len() as f32;
    let (title_top, title_h) = (top + m.dp(20.0), m.dp(29.0));
    let head_top = title_top + title_h + m.dp(12.0) + row_h * rows.len() as f32 + m.dp(12.0);
    let tall = (head_top + m.dp(22.0) + m.dp(10.0) + section_h + m.dp(8.0)) - top;
    c.fill_round_rect(x, top, wide, tall, m.card_radius, t.pal.card);
    if let Some(picture) = picture {
        // Its own size, its left at the stock's 29 dp into the card and its
        // top level with the title.
        // Its own shape kept: as big as the box allows, in the middle of it.
        let (bw, bh) = (m.dp(74.0), m.dp(82.0));
        let (pw, ph) = (picture.w as f32, picture.h as f32);
        let k = (bw / pw).min(bh / ph);
        let (w, h) = (pw * k, ph * k);
        let (dx, dy) = (x + m.dp(27.0) + (bw - w) / 2.0, title_top - m.dp(2.0) + (bh - h) / 2.0);
        crate::device::draw(c, picture, dx, dy, w, h);
    }
    c.text_top(&f.page, &i.model, label_x, title_top, title_px, t.pal.text, Some(wide - (label_x - x) - edge));
    let mut y = title_top + title_h + m.dp(12.0);
    for (label, value) in rows {
        c.text_vc(&f.label, label, label_x, y + row_h / 2.0, px, t.pal.subtitle, None);
        c.text_vc(&f.label, &value, value_x, y + row_h / 2.0, px, t.pal.text, Some(right - value_x - edge));
        y += row_h;
    }
    // The section's badge and its name, the dotted line running out from
    // them to the card's right edge, as the stock draws its SIM's.
    let (badge, head_px) = (m.dp(14.3), m.dp(14.0));
    let head_cy = head_top + m.dp(11.0);
    let (bx, by) = (x + m.dp(32.3), head_cy - badge / 2.0);
    c.fill_round_rect(bx, by, badge, badge, m.dp(4.0), t.pal.accent);
    icons::glyph(c, Icon::Info, bx + badge / 2.0, head_cy, badge * 0.62, Rgba::rgb(255, 255, 255));
    let said = l.pick(GORP_INFO);
    let said_x = bx + badge + m.dp(6.0);
    c.text_vc(&f.page, said, said_x, head_cy, head_px, t.pal.text, None);
    let dots_from = said_x + c.text_width(&f.page, said, head_px) + m.dp(9.0);
    let (dot, dot_gap) = (m.dp(1.6), m.dp(3.2));
    let mut dx = dots_from;
    while dx + dot < right - m.dp(32.0) {
        c.fill_rect(dx, head_cy - dot / 2.0, dot, dot, t.pal.rule);
        dx += dot_gap;
    }
    // The recovery's rows, their values at the card's right, as the stock
    // sets the phone's.
    let mut y = head_top + m.dp(22.0) + m.dp(10.0);
    let pitch = m.dp(24.7);
    let value_right = right - m.dp(53.0);
    for (label, value) in about {
        c.text_vc(&f.label, label, x + m.dp(54.3), y + pitch / 2.0, px, t.pal.subtitle, None);
        let wide_v = c.text_width(&f.label, &value, px);
        c.text_vc(&f.label, &value, value_right - wide_v, y + pitch / 2.0, px, t.pal.text, None);
        y += pitch;
    }
    top + tall
}

/// What the phone's battery says of itself, as the stock's own page tells
/// it: each reading a row with what it is, and the capacity's note below.
pub fn battery(cx: &Ctx) -> Frame {
    let (t, f, i, l) = (cx.t, cx.f, cx.info, cx.state.lang);
    let m = &t.m;
    let mut c = long_page(cx);
    let tone = Tone::page(t);
    let top = m.content_top;
    let mut rows: Vec<Row> = Vec::new();
    let (mut level, mut cycles_said, mut temp_said, mut health_said, mut typical, mut rated) =
        (String::new(), String::new(), String::new(), String::new(), String::new(), String::new());
    let _ = (&level, &cycles_said, &temp_said, &health_said, &typical, &rated);
    if let Some(b) = &i.battery {
        let state = match b.charge {
            gorp_info::Charge::Charging => l.pick(["充电中", "充電中", "Charging"]),
            gorp_info::Charge::Full => l.pick(["已充满电", "已充滿電", "Fully charged"]),
            _ => l.pick(["使用中", "使用中", "In use"]),
        };
        rows.push(Row::new(l.pick(BATTERY_STATE)).subtitle(state));
        level = format!("{}%", b.level);
        rows.push(Row::new(l.pick(BATTERY_LEVEL)).subtitle(&level));
        if let Some(cycles) = b.cycles {
            cycles_said = cycles.to_string();
            rows.push(Row::new(l.pick(BATTERY_CYCLES)).subtitle(&cycles_said));
        }
        if let Some(temp) = b.temp {
            temp_said = format!("{} °C", fmt::degrees(temp));
            rows.push(Row::new(l.pick(BATTERY_TEMP)).subtitle(&temp_said));
        }
        if let Some(health) = &b.health {
            health_said = match l {
                Lang::En => health.clone(),
                Lang::Hant => match health.as_str() {
                    "Good" => "良好".into(),
                    "Overheat" => "過熱".into(),
                    "Dead" => "已損壞".into(),
                    "Over voltage" => "電壓過高".into(),
                    "Cold" => "過冷".into(),
                    "Unspecified failure" => "未知故障".into(),
                    _ => "未知".into(),
                },
                Lang::Hans => match health.as_str() {
                    "Good" => "良好".into(),
                    "Overheat" => "过热".into(),
                    "Dead" => "已损坏".into(),
                    "Over voltage" => "电压过高".into(),
                    "Cold" => "过冷".into(),
                    "Unspecified failure" => "未知故障".into(),
                    _ => "未知".into(),
                },
            };
            rows.push(Row::new(l.pick(BATTERY_HEALTH)).subtitle(&health_said));
        }
        if let Some(design) = b.design {
            typical = format!("{}（{}）", fmt::mah(design), l.pick(["典型值", "典型值", "typical"]));
            rows.push(Row::new(l.pick(BATTERY_CAPACITY)).subtitle(&typical));
        }
        if let Some(full) = b.full {
            rated = fmt::mah(full);
            rows.push(Row::new(l.pick(["额定容量", "額定容量", "Rated capacity"])).subtitle(&rated));
        }
    }
    let card = widgets::list_toned(&mut c, t, f, top, &rows, &tone);
    // The note the stock's page keeps under the card.
    let note = match i.battery.as_ref() {
        Some(b) => format!(
            "{} {}",
            l.pick([
                "标称容量已在第三方实验室条件下进行测试。标称容量根据 IEC 61960 标准考虑到测试电池样品之间的偏差后得出的估计平均容量。",
                "標稱容量已在第三方實驗室條件下進行測試。標稱容量根據 IEC 61960 標準考慮到測試電池樣品之間的偏差後得出的估計平均容量。",
                "The typical capacity has been tested under third-party laboratory conditions. The typical capacity is the estimated average capacity considering the deviation among battery samples tested under the IEC 61960 standard.",
            ]),
            match (l, b.full) {
                (Lang::En, Some(full)) => format!("The rated capacity is {}. Actual battery life may vary depending on network environment, usage patterns and other factors.", fmt::mah(full)),
                (Lang::En, None) => "Actual battery life may vary depending on network environment, usage patterns and other factors.".to_string(),
                (_, Some(full)) => format!("额定容量为 {}。实际电池使用时间可能根据网络环境、使用模式和其他因素而不同。", fmt::mah(full)),
                (_, None) => "实际电池使用时间可能根据网络环境、使用模式和其他因素而不同。".to_string(),
            }
        ),
        None => l.pick([
            "实际电池使用时间可能根据网络环境、使用模式和其他因素而不同。",
            "實際電池使用時間可能根據網路環境、使用模式和其他因素而不同。",
            "Actual battery life may vary depending on network environment, usage patterns and other factors.",
        ]).to_string(),
    };
    let bottom = widgets::footnote(&mut c, t, f, card.bottom + m.dp(16.0), &note);
    Frame::new(t, fit(c, t, bottom), Vec::new(), l.pick(BATTERY_INFO), top)
}

const BATTERY_STATE: Text = ["电池状态", "電池狀態", "Battery status"];
const BATTERY_LEVEL: Text = ["电量", "電量", "Charge"];
const BATTERY_CYCLES: Text = ["电池循环次数", "電池循環次數", "Charge cycles"];
const BATTERY_TEMP: Text = ["温度", "溫度", "Temperature"];
const BATTERY_HEALTH: Text = ["健康度", "健康度", "Health"];

const GORP_INFO: Text = ["GORP信息", "GORP資訊", "GORP info"];
const BUILT_ON: Text = ["更新日期", "更新日期", "Built on"];



const PRODUCT: Text = ["设备名称", "裝置名稱", "Device name"];
const MODEL_NAME: Text = ["型号名称", "型號名稱", "Model name"];
const SERIAL: Text = ["序列号", "序號", "Serial number"];

const MODEL: Text = ["设备型号", "裝置型號", "Model"];
const PROCESSOR: Text = ["处理器", "處理器", "Processor"];
const RAM: Text = ["运行内存", "記憶體", "RAM"];
const BATTERY_CAPACITY: Text = ["电池容量", "電池容量", "Battery capacity"];
const SCREEN_SIZE: Text = ["屏幕尺寸", "螢幕尺寸", "Screen size"];
const RESOLUTION: Text = ["分辨率", "解析度", "Resolution"];
const OS_VERSION: Text = ["OS 版本", "OS 版本", "OS version"];
const GORP_VERSION: Text = ["GORP 版本", "GORP 版本", "GORP version"];
const MAINTAINER: Text = ["GORP 维护者", "GORP 維護者", "GORP maintainer"];

/// The name GORP's pages sign with.
const MAINTAINER_NAME: &str = "YanJiaMian";
const ANDROID_VERSION: Text = ["Android 版本", "Android 版本", "Android version"];
const DATA_PART: Text = ["data 分区", "data 分割區", "data partition"];

/// The phone's processor by its marketing name in `l`, from the phone's
/// settings, or else by its cores.
fn soc(l: Lang, i: &DeviceInfo) -> Option<&str> {
    i.soc.as_ref().map(|n| l.pick([n.hans.as_str(), n.hant.as_str(), n.en.as_str()]))
}

/// The About page's cards on `c`: what touching them does, where the
/// Every reading the recovery has, modelled on the stock「全部参数与信息」.
pub fn specs(cx: &Ctx) -> Frame {
    let (t, f, i, l) = (cx.t, cx.f, cx.info, cx.state.lang);
    let gap = t.m.card_gap;
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;

    let mut grid = vec![Spec { icon: Outline::Phone, label: l.pick(MODEL), value: fmt::model_lines(&i.model) }];
    let cpu = match soc(l, i) {
        Some(soc) => format!("{soc}\n{}", fmt::cpu(l, &i.cpu)),
        None => fmt::cpu(l, &i.cpu),
    };
    grid.push(Spec { icon: Outline::Chip, label: l.pick(PROCESSOR), value: cpu });
    grid.push(Spec { icon: Outline::Memory, label: l.pick(RAM), value: fmt::ram(i.ram_kib) });
    if let Some(p) = i.panel {
        grid.push(Spec { icon: Outline::Resolution, label: l.pick(RESOLUTION), value: fmt::panel(p) });
    }
    if let Some(d) = i.screen {
        grid.push(Spec { icon: Outline::Screen, label: l.pick(SCREEN_SIZE), value: fmt::inches(d) });
    }
    grid.push(Spec { icon: Outline::Storage, label: l.pick(["存储容量", "儲存容量", "Storage capacity"]), value: fmt::capacity(i.storage.total) });
    grid.push(Spec { icon: Outline::Tag, label: l.pick(["设备代号", "裝置代號", "Codename"]), value: i.codename.clone() });
    let y = widgets::spec_grid(&mut c, t, f, top, &grid);

    // The stock keeps one card under the grid, and every line of the
    // software the phone runs in it, a rule between the lines.
    let mut soft: Vec<(Text, String)> = Vec::new();
    let (mut android_at, mut build_at) = (None, None);
    if let Some(v) = &i.os_version {
        soft.push((OS_VERSION, v.clone()));
    }
    if let Some(r) = &i.android {
        android_at = Some(soft.len());
        soft.push((ANDROID_VERSION, r.clone()));
    }
    soft.push((["GORP-Recovery 版本", "GORP-Recovery 版本", "GORP-Recovery version"], VERSION.to_string()));
    if let Some(v) = &i.baseband {
        soft.push((["基带版本", "基帶版本", "Baseband version"], v.clone()));
    }
    soft.push((["内核版本", "核心版本", "Kernel version"], i.kernel.clone()));
    if let Some(v) = &i.build {
        build_at = Some(soft.len());
        soft.push((["编译编号", "編譯編號", "Build number"], v.clone()));
    }
    if let Some(unlocked) = i.boot.unlocked {
        let state = if unlocked { ["已解锁", "已解鎖", "Unlocked"] } else { ["已锁定", "已鎖定", "Locked"] };
        soft.push((["Bootloader", "Bootloader", "Bootloader"], l.pick(state).to_string()));
    }
    if let Some(v) = &i.se_state {
        soft.push((["Android 的 SE 状态", "Android 的 SE 狀態", "Android SE status"], v.clone()));
    }
    if let Some(v) = &i.carrier {
        soft.push((["运营商软件版本", "電信業者軟體版本", "Carrier software version"], v.clone()));
    }
    if let Some(p) = &i.security_patch {
        soft.push((["安全补丁级别", "安全性修補等級", "Security patch level"], fmt::patch(l, p)));
    }
    let rows: Vec<Row> = soft.iter().map(|(title, value)| Row::new(l.pick(*title)).subtitle(value)).collect();
    let block = widgets::list_toned(&mut c, t, f, y + gap, &rows, &Tone::page(t));
    // The Android version carries the stock's easter egg, tapped quickly;
    // the build number answers for the developer options it has none of.
    if let Some(at) = android_at {
        out.push(Hit { rect: block.rows[at], action: Action::AndroidTap });
    }
    if let Some(at) = build_at {
        out.push(Hit { rect: block.rows[at], action: Action::BuildTap });
    }
    Frame::new(t, fit(c, t, block.bottom), out, l.pick(SOFTWARE_INFO), top)
}

/// What the phone says of itself, on one card: whether its boot is
/// verified, where the data partition stands and how much room the storage
/// has; then, on a card of its own, the way to the logs.
pub fn status(cx: &Ctx) -> Frame {
    let (t, f, i, l) = (cx.t, cx.f, cx.info, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let tone = Tone::page(t);
    let top = t.m.content_top;
    let mut facts: Vec<(Text, String)> = Vec::new();
    if let Some(v) = &i.boot.verified {
        facts.push((["验证启动", "驗證開機", "Verified boot"], fmt::verified(l, v)));
    }
    facts.push((DATA_PART, fmt::data(l, &cx.state.data).to_string()));
    let total = fmt::capacity(i.storage.total);
    let storage = match i.storage.free.map(fmt::gb) {
        Some(free) => tr!(l, "可用存储 {free} / 总存储 {total}", "可用空間 {free} / 總容量 {total}", "{free} free of {total}"),
        None => tr!(l, "总存储 {total} · data 分区未挂载", "總容量 {total} · data 分割區未掛載", "{total} in all · data partition not mounted"),
    };
    facts.push((["机身存储", "內建儲存空間", "Internal storage"], storage));
    let rows: Vec<Row> = facts.iter().map(|(title, value)| Row::new(l.pick(*title)).subtitle(value)).collect();
    let y = widgets::list_toned(&mut c, t, f, top, &rows, &tone).bottom;
    let logs = widgets::list_toned(&mut c, t, f, y + t.m.card_gap, &[Row::new(l.pick(LOGS))], &tone);
    out.extend(hits(&logs.rows, &[Action::Open(Screen::Logs)]));
    Frame::new(t, fit(c, t, logs.bottom), out, l.pick(STATUS_INFO), top)
}

/// The easter egg the software page keeps behind its Android version, as
/// the system's own settings keep one: the robot over the version the
/// phone runs. A touch anywhere goes back.
pub fn egg(cx: &Ctx) -> Frame {
    let (t, f, i, l) = (cx.t, cx.f, cx.info, cx.state.lang);
    let mut c = page(cx);
    let m = &t.m;
    let (x, cy) = (m.w as f32 / 2.0, m.h as f32 * 0.38);
    let green = Rgba::rgb(0x3d, 0xdc, 0x84);
    let r = m.dp(64.0);
    // The head, a dome whose lower half is left to the page.
    c.fill_circle(x, cy, r, green);
    c.fill_rect(x - r - m.dp(1.0), cy, 2.0 * (r + m.dp(1.0)), r + m.dp(1.0), t.pal.bg);
    // The eyes, and the antennae standing out of the dome.
    c.fill_circle(x - r * 0.36, cy - r * 0.30, r * 0.105, t.pal.bg);
    c.fill_circle(x + r * 0.36, cy - r * 0.30, r * 0.105, t.pal.bg);
    let stroke = m.dp(4.6);
    for side in [-1.0f32, 1.0] {
        c.line(x + side * r * 0.52, cy - r * 0.70, x + side * r * 0.82, cy - r * 1.02, stroke, green);
        c.fill_circle(x + side * r * 0.86, cy - r * 1.06, r * 0.075, green);
    }
    let version = match &i.android {
        Some(v) => format!("Android {v}"),
        None => "Android".to_string(),
    };
    c.text_center(&f.page, &version, x, cy + r * 1.55, m.dp(30.0), t.pal.text);
    c.text_center(&f.body, l.pick(["轻触返回", "輕觸返回", "Tap to go back"]), x, cy + r * 2.30, m.dp(13.0), t.pal.subtitle);
    let out = vec![Hit { rect: Rect::new(0.0, 0.0, m.w as f32, m.h as f32), action: Action::Back }];
    Frame { header: false, ..Frame::new(t, c, out, "", 0.0) }
}

/// The data partition and its users' own files. The page opens the
/// partition as it shows, which is how it learns each user's screen lock;
/// a user whose files wait on one is asked with the control that lock is
/// answered with, from the start.
pub fn decrypt(cx: &Ctx) -> Frame {
    let (c, l) = (page(cx), cx.state.lang);
    match &cx.state.data {
        Data::Locked { user, keys, checking } => code(cx, c, *user, *keys, *checking),
        Data::Closed | Data::Opening => data_status(
            cx,
            c,
            Icon::Lock,
            l.pick(["解密 data 分区", "解密 data 分割區", "Decrypt the data partition"]),
            Some(l.pick(["正在读取锁屏方式", "正在讀取螢幕鎖定方式", "Reading the screen lock"])),
            None,
        ),
        Data::Open => data_status(
            cx,
            c,
            Icon::Folder,
            l.pick(["data 分区已解密", "data 分割區已解密", "The data partition is decrypted"]),
            Some(l.pick(["你可以在「文件管理」中查看本机文件", "你可以在「檔案管理」中查看本機檔案", "You can see the phone's files in File manager"])),
            None,
        ),
        Data::Failed(why) => data_status(cx, c, Icon::Lock, l.pick(["未能打开 data 分区", "無法開啟 data 分割區", "Couldn't open the data partition"]), None, Some(why)),
        Data::Erased => data_status(
            cx,
            c,
            Icon::Wipe,
            l.pick(DATA_ERASED),
            Some(l.pick(["下次开机时将重新创建", "下次開機時將重新建立", "It's made anew when the phone next starts"])),
            None,
        ),
    }
}

/// Where the partition stands, under its sign: a line on it, or why it
/// did not open and a way to try again; then the way off the page.
fn data_status(cx: &Ctx, mut c: Canvas, icon: Icon, title: &str, note: Option<&str>, why: Option<&str>) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let m = &t.m;
    let x = m.w as f32 / 2.0;
    let sign_cy = m.dp(150.0);
    c.fill_circle(x, sign_cy, m.dp(30.0), t.pal.card);
    icons::glyph(&mut c, icon, x, sign_cy, m.dp(40.0), t.pal.accent);
    c.text_center(&f.heading, title, x, sign_cy + m.dp(64.0), m.dp(24.0), t.pal.text);
    if let Some(note) = note {
        c.text_center(&f.body, note, x, sign_cy + m.dp(98.0), m.sub_px, t.pal.subtitle);
    }
    let mut out = Vec::new();
    if let Some(why) = why {
        widgets::paragraph(&mut c, t, f, sign_cy + m.dp(88.0), why);
        let again = widgets::button(&mut c, t, f, m.h as f32 * 0.62, l.pick(["重试", "重試", "Try again"]));
        out.push(Hit { rect: again, action: Action::OpenData });
    }
    let leave_cy = m.h as f32 - m.dp(64.0);
    let leave = l.pick(if matches!(cx.state.data, Data::Open | Data::Erased) { ["完成", "完成", "Done"] } else { NOT_NOW });
    c.text_center(&f.heading, leave, x, leave_cy, m.row_title_px, t.pal.accent);
    out.push(Hit { rect: Rect::new(x - m.dp(80.0), leave_cy - m.dp(24.0), m.dp(160.0), m.dp(48.0)), action: Action::Skip });
    Frame { header: false, ..Frame::new(t, c, out, l.pick(DECRYPT), 0.0) }
}

/// What leaves the decrypt page with the data partition left as it is.
const NOT_NOW: Text = ["暂不解密", "暫不解密", "Not now"];

/// What a row whose work waits on the data partition says under it until
/// that is decrypted.
const DECRYPT_NEEDED: Text = ["需先完成「解密」", "需先完成「解密」", "Decrypt first"];

/// A user's own files wait on their screen lock: the control it is
/// answered with, which takes nothing while what was entered is checked.
fn code(cx: &Ctx, mut c: Canvas, user: u32, keys: Keys, checking: bool) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let m = &t.m;
    let x = m.w as f32 / 2.0;
    let mut out = Vec::new();
    let title = match (keys == Keys::Pattern, user) {
        (true, 0) => l.pick(["绘制锁屏图案", "繪製螢幕鎖定圖案", "Draw the screen lock pattern"]).to_string(),
        (true, user) => tr!(l, "绘制用户 {user} 的锁屏图案", "繪製使用者 {user} 的螢幕鎖定圖案", "Draw user {user}'s screen lock pattern"),
        (false, 0) => l.pick(["输入锁屏密码", "輸入螢幕鎖定密碼", "Enter the screen lock"]).to_string(),
        (false, user) => tr!(l, "输入用户 {user} 的锁屏密码", "輸入使用者 {user} 的螢幕鎖定密碼", "Enter user {user}'s screen lock"),
    };
    let note = l.pick(if checking { ["正在验证", "正在驗證", "Checking"] } else { ["解密后可查看本机文件", "解密後可查看本機檔案", "Decrypt to see the phone's files"] });
    c.text_center(&f.heading, &title, x, m.dp(130.0), m.dp(24.0), t.pal.text);
    c.text_center(&f.body, note, x, m.dp(166.0), m.sub_px, t.pal.subtitle);
    let mut pattern = None;
    let bottom = match keys {
        Keys::Letters => {
            let top = m.h as f32 - widgets::keyboard_height(t);
            let caps = widgets::keyboard(&mut c, t, f, l, top, s.layer, s.key_held(), l.pick(DECRYPT));
            if !checking {
                out.extend(caps.into_iter().map(|(rect, cap)| Hit { rect, action: Action::Type(cap) }));
            }
            top
        }
        Keys::Pattern => {
            let span = m.dp(300.0);
            let cy = m.dp(300.0) + span / 2.0;
            widgets::pattern_lock(&mut c, t, x, cy, span, &s.pattern);
            if !checking {
                out.push(Hit { rect: Rect::new(x - span, cy - span, span * 2.0, span * 2.0), action: Action::Pattern });
                pattern = Some((x, cy, span));
            }
            m.h as f32 - m.dp(26.0)
        }
        Keys::Digits => {
            let top = m.h as f32 - widgets::keypad_height(t);
            let caps = widgets::keypad(&mut c, t, f, l, top, s.key_held());
            if !checking {
                out.extend(caps.into_iter().map(|(rect, cap)| Hit { rect, action: Action::Type(cap) }));
            }
            top
        }
    };
    // The dots sit just above whatever types into them; a pattern is its
    // own showing of what has been drawn.
    if keys != Keys::Pattern {
        widgets::code_dots(&mut c, t, x, bottom - m.dp(92.0), s.code.chars().count());
    }
    let skip_cy = bottom - m.dp(34.0);
    c.text_center(&f.heading, l.pick(NOT_NOW), x, skip_cy, m.row_title_px, t.pal.accent);
    out.push(Hit { rect: Rect::new(x - m.dp(80.0), skip_cy - m.dp(24.0), m.dp(160.0), m.dp(48.0)), action: Action::Skip });
    Frame { header: false, pattern, ..Frame::new(t, c, out, l.pick(DECRYPT), 0.0) }
}

/// Reboot target picker with a swipe-to-confirm control.
pub fn reboot(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let mut y = widgets::section_first(&mut c, t, f, top, l.pick(["重启到", "重新啟動到", "Reboot to"]));
    let rows: Vec<Row> = REBOOT_TARGETS
        .iter()
        .enumerate()
        .map(|(k, &(title, sub))| {
            let r = Row::new(l.pick(title)).trail(Trail::Check(s.reboot == k));
            match sub {
                // What a target is called elsewhere, in passing: set a step
                // under the page's own words under a row.
                Some(text) => r.subtitle(l.pick(text)).sub_small(t.m.dp(12.0)),
                None => r,
            }
        })
        .collect();
    let targets = widgets::list(&mut c, t, f, y, &rows);
    let picks: Vec<Action> = (0..TARGETS.len()).map(Action::RebootTarget).collect();
    out.extend(hits(&targets.rows, &picks));
    y = targets.bottom;
    let (label, danger) = confirm_label(Confirm::Reboot, cx.state);
    let track = widgets::confirm(&mut c, t, f, y + t.m.dp(28.0), label, danger, s.confirm);
    out.push(Hit { rect: track, action: Action::Confirm(Confirm::Reboot) });
    // Odin's mode answers to the keys alone, so the page says how.
    let note_y = widgets::footnote(&mut c, t, f, track.y + track.h + t.m.dp(20.0), l.pick(ODIN_NOTE));
    Frame::new(t, fit(c, t, note_y), out, l.pick(REBOOT), top)
}

/// Installing, opened from the home page: the system on the phone now, and
/// where a package can come from.
pub fn install(cx: &Ctx) -> Frame {
    let (t, f, i, l) = (cx.t, cx.f, cx.info, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let mut facts = Vec::new();
    if let Some(v) = &i.os_version {
        facts.push((l.pick(["当前系统", "目前系統", "Current system"]), v.clone()));
    }
    if let Some(p) = &i.security_patch {
        facts.push((l.pick(SECURITY_PATCH), fmt::patch(l, p)));
    }
    let ways = l.pick(["安装方式", "安裝方式", "Ways to install"]);
    let y = if facts.is_empty() {
        widgets::section_first(&mut c, t, f, top, ways)
    } else {
        let y = widgets::section_first(&mut c, t, f, top, l.pick(["本机", "本機", "This phone"]));
        let y = widgets::info_card(&mut c, t, f, y, &facts);
        widgets::section(&mut c, t, f, y, ways)
    };
    let mut rows = Vec::new();
    // Internal storage opens with the data partition, which the decrypt
    // page opens or tells why it does not.
    let data = &cx.state.data;
    let (storage, from_storage) = if data.storage_open() {
        (
            ["选择内部存储中的更新包或镜像", "選擇內部儲存空間中的更新檔或映像檔", "Choose a package or image in internal storage"],
            Action::Open(Screen::Choose(Place::Storage)),
        )
    } else if *data == Data::Erased {
        (DATA_ERASED, Action::Open(Screen::Decrypt))
    } else {
        (DECRYPT_NEEDED, Action::Open(Screen::Decrypt))
    };
    // The drive's page waits for one to be plugged in, and says why one
    // that is cannot be read; the card's waits for one in the slot, on a
    // phone that has one.
    let usb = match &cx.state.usb_drive {
        Some(Drive::Shown) => ["选择 U 盘中的更新包或镜像", "選擇 USB 隨身碟中的更新檔或映像檔", "Choose a package or image on the USB drive"],
        Some(Drive::Unreadable(_)) => USB_DRIVE_UNREADABLE,
        None => USB_DRIVE_WANTED,
    };
    rows.push(Row::new(install_title(l, Source::File(Place::Storage))).icon(BLUE, Icon::Phone).subtitle(l.pick(storage)));
    rows.push(Row::new(install_title(l, Source::File(Place::UsbDrive))).icon(PURPLE, Icon::UsbDrive).subtitle(l.pick(usb)));
    let mut ways = vec![from_storage, Action::Open(Screen::Choose(Place::UsbDrive))];
    if cx.state.sd_slot {
        let card = match &cx.state.sd_card {
            Some(Drive::Shown) => ["选择 SD 卡中的更新包或镜像", "選擇 SD 卡中的更新檔或映像檔", "Choose a package or image on the SD card"],
            Some(Drive::Unreadable(_)) => SD_CARD_UNREADABLE,
            None => SD_CARD_WANTED,
        };
        rows.push(Row::new(install_title(l, Source::File(Place::SdCard))).icon(ORANGE, Icon::Mount).subtitle(l.pick(card)));
        ways.push(Action::Open(Screen::Choose(Place::SdCard)));
    }
    let sideload = l.pick(["在电脑上运行 adb sideload", "在電腦上執行 adb sideload", "Run adb sideload on the computer"]);
    rows.push(Row::new(install_title(l, Source::Computer)).icon(GREEN, Icon::Usb).subtitle(sideload));
    ways.push(Action::Sideload);
    let methods = widgets::list(&mut c, t, f, y, &rows);
    let mut out = hits(&methods.rows[methods.rows.len() - ways.len()..], &ways);
    let what = l.pick([
        "支持安装带安装脚本的刷机包，以及刷入 boot、init_boot、vendor_boot、recovery、dtbo、vbmeta 分区镜像。选择文件时仅列出文件夹以及 .zip、.img 文件。",
        "支援安裝帶有安裝指令碼的刷機包，以及刷入 boot、init_boot、vendor_boot、recovery、dtbo、vbmeta 分割區映像檔。選擇檔案時僅列出資料夾以及 .zip、.img 檔案。",
        "Installs flashable zips with an install script, and flashes boot, init_boot, vendor_boot, recovery, dtbo and vbmeta partition images. Choosing a file lists only folders and .zip and .img files.",
    ]);
    let y = widgets::footnote(&mut c, t, f, methods.bottom, what);
    let y = widgets::section(&mut c, t, f, y, l.pick(["选项", "選項", "Options"]));
    let check = Row::new(l.pick(["验证刷机包签名", "驗證刷機包簽章", "Verify zip signatures"])).trail(Trail::Switch(cx.state.check_signature));
    let signature = widgets::list(&mut c, t, f, y, &[check]);
    out.extend(hits(&signature.rows, &[Action::Toggle(Switch::Signature)]));
    let note = l.pick(["开启后，仅安装带有本机官方签名的刷机包。", "開啟後，僅安裝帶有本機官方簽章的刷機包。", "When on, only zips signed with this phone's official keys install."]);
    let mut y = widgets::footnote(&mut c, t, f, signature.bottom, note);
    if cx.state.recovery_partitions {
        let row = Row::new(l.pick(["自动重新刷入 GORP", "自動重新刷入 GORP", "Flash GORP again"])).trail(Trail::Switch(cx.state.keep_recovery));
        let options = widgets::list(&mut c, t, f, y + t.m.card_gap, &[row]);
        out.extend(hits(&options.rows, &[Action::Toggle(Switch::KeepRecovery)]));
        let note = l.pick([
            "开启后，安装刷机包时被覆盖的 recovery 分区将重新刷入 GORP。",
            "開啟後，安裝刷機包時被覆寫的 recovery 分割區將重新刷入 GORP。",
            "When on, GORP goes back into the recovery partition a flashable zip writes over.",
        ]);
        y = widgets::footnote(&mut c, t, f, options.bottom, note);
    }
    Frame::new(t, fit(c, t, y), out, l.pick(["安装", "安裝", "Install"]), top)
}

const SECURITY_PATCH: Text = ["安全补丁", "安全性修補程式", "Security patch"];

/// How installing from `source` is named: on the install page, and as the
/// title of the page that installs.
fn install_title(l: Lang, source: Source) -> &'static str {
    l.pick(match source {
        Source::Computer => ["通过电脑安装", "透過電腦安裝", "Install from a computer"],
        Source::File(Place::Storage) => ["从内部存储安装", "從內部儲存空間安裝", "Install from internal storage"],
        Source::File(Place::UsbDrive) => ["从 U 盘安装", "從 USB 隨身碟安裝", "Install from a USB drive"],
        Source::File(Place::SdCard) => ["从 SD 卡安装", "從 SD 卡安裝", "Install from an SD card"],
        Source::Opened { .. } => ["从文件管理安装", "從檔案管理安裝", "Install from File manager"],
        Source::Rescue => ["救援模式", "救援模式", "Rescue mode"],
    })
}

/// What a place is called at the top of its folders.
fn place_name(l: Lang, place: Place) -> &'static str {
    l.pick(match place {
        Place::Storage => ["内部存储", "內部儲存空間", "Internal storage"],
        Place::UsbDrive => ["U 盘", "USB 隨身碟", "USB drive"],
        Place::SdCard => ["SD 卡", "SD 卡", "SD card"],
    })
}

/// A one-line card on how things stand.
fn standing<'a>(title: &'a str, color: Rgba, icon: Icon, detail: &'a str) -> Row<'a> {
    Row::new(title).icon(color, icon).subtitle(detail).trail(Trail::None)
}

fn share(done: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        (done as f64 / total as f64) as f32
    }
}

fn percent(share: f32) -> u32 {
    (share * 100.0).floor() as u32
}

const REFLASHING: Text = ["正在重新刷入 GORP", "正在重新刷入 GORP", "Flashing GORP again"];

/// What the card says while an install script runs, and how far it is: the
/// last line the script showed and how far it says it is, then GORP going
/// back into the recovery partition it wrote over.
fn script_stage<'a>(l: Lang, stage: Option<&Stage>, said: &'a [String]) -> (&'a str, Option<f32>) {
    let running = l.pick(["正在运行安装脚本", "正在執行安裝指令碼", "Running the install script"]);
    let last = said.iter().rev().map(|line| line.trim()).find(|line| !line.is_empty()).unwrap_or(running);
    match stage {
        Some(Stage::Reflashing { done, total }) => (l.pick(REFLASHING), Some(*done as f32 / *total as f32)),
        Some(Stage::Script { thousandths }) => (last, Some(f32::from(*thousandths) / 1000.0)),
        _ => (last, None),
    }
}

/// How GORP went back into the recovery partition the install wrote over,
/// where it did.
fn reflashed(c: &mut Canvas, cx: &Ctx, y: f32) -> f32 {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    match &cx.state.reflash {
        None => y,
        Some(Reflash::Written) => {
            let said = l.pick(["已将 GORP 重新刷入 recovery 分区。", "已將 GORP 重新刷入 recovery 分割區。", "GORP went back into the recovery partition."]);
            widgets::footnote(c, t, f, y, said)
        }
        Some(Reflash::Failed(why)) => {
            let note = l.pick(["未能将 GORP 重新刷入 recovery 分区。", "無法將 GORP 重新刷入 recovery 分割區。", "Couldn't flash GORP back into the recovery partition."]);
            let y = widgets::footnote(c, t, f, y, note);
            widgets::footnote(c, t, f, y, why)
        }
    }
}

/// What the install script showed, where there is any: its heading, and
/// under it the lines as the page's long list, the last thing on the page.
fn script_output(c: &mut Canvas, cx: &Ctx, y: f32, rows: &mut Option<Rows>) -> f32 {
    let lines = &cx.state.script_output;
    if lines.is_empty() {
        return y;
    }
    let y = widgets::section(c, cx.t, cx.f, y, cx.state.lang.pick(["安装脚本输出", "安裝指令碼輸出", "Install script output"]));
    *rows = Some(Rows { edges: widgets::output_edges(c, cx.t, cx.f, y, lines), action: None });
    y
}

/// Words the installing page says of more than one of its steps.
const SWITCHING_USB: Text = ["正在切换 USB 模式", "正在切換 USB 模式", "Switching USB mode"];
const READING_FILE: Text = ["正在读取文件", "正在讀取檔案", "Reading the file"];
const WAITING: Text = ["等待电脑发送", "等待電腦傳送", "Waiting for the computer"];
const CONNECT: Text = ["请用数据线连接电脑，并在电脑上运行以下命令", "請用傳輸線連接電腦，並在電腦上執行以下指令", "Connect a computer with a cable, and run these commands on it"];
const RUN_ON_COMPUTER: Text = ["在电脑上运行", "在電腦上執行", "Run on the computer"];
const KEEP_CABLE: Text = ["读取完成前，请不要断开数据线。", "讀取完成前，請不要拔除傳輸線。", "Keep the cable in until it's read."];
const KEEP_DRIVE: Text = ["读取完成前，请不要拔出 U 盘。", "讀取完成前，請不要拔出 USB 隨身碟。", "Keep the USB drive in until it's read."];
const KEEP_CARD: Text = ["读取完成前，请不要取出 SD 卡。", "讀取完成前，請不要取出 SD 卡。", "Keep the SD card in until it's read."];
const GETTING_READY: Text = ["正在准备", "正在準備", "Getting ready"];

/// Installing a package step by step: receiving what the computer sends
/// with `adb sideload`, or reading the file chosen, then installing it.
pub fn installing(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let (mut out, mut rows) = (Vec::new(), None);
    let top = t.m.content_top;
    let computer = s.source == Source::Computer;
    let bottom = match &s.install {
        Install::Idle | Install::Starting | Install::Ending if computer => {
            let row = standing(l.pick(SWITCHING_USB), GREEN, Icon::Usb, l.pick(["从 adb 调试切换到 sideload 模式", "從 adb 偵錯切換到 sideload 模式", "From adb debugging to sideload"]));
            widgets::list(&mut c, t, f, top, &[row]).bottom
        }
        Install::Idle | Install::Starting | Install::Ending if s.source == Source::Rescue => {
            let row = standing(l.pick(SWITCHING_USB), GREEN, Icon::Usb, l.pick(["从 adb 调试切换到救援模式", "從 adb 偵錯切換到救援模式", "From adb debugging to rescue mode"]));
            widgets::list(&mut c, t, f, top, &[row]).bottom
        }
        Install::Idle | Install::Starting | Install::Ending => {
            widgets::list(&mut c, t, f, top, &[Row::new(l.pick(READING_FILE)).icon(GREEN, Icon::Install).trail(Trail::None)]).bottom
        }
        Install::Waiting if s.source == Source::Rescue => {
            let row = standing(l.pick(WAITING), GREEN, Icon::Usb, l.pick(CONNECT));
            let y = widgets::list(&mut c, t, f, top, &[row]).bottom;
            let y = widgets::section(&mut c, t, f, y, l.pick(RUN_ON_COMPUTER));
            let y = widgets::info_card(&mut c, t, f, y, &[
                (
                    l.pick(["adb rescue install 文件名", "adb rescue install 檔案名稱", "adb rescue install <file>"]),
                    l.pick([
                        "将文件名替换为刷机包或分区镜像",
                        "將檔案名稱替換為刷機包或分割區映像檔",
                        "With a flashable zip or a partition image as <file>",
                    ])
                    .into(),
                ),
                ("adb rescue getprop", l.pick(["读取本机的版本和设备信息", "讀取本機的版本和裝置資訊", "Reads this phone's versions and device details"]).into()),
                ("adb rescue wipe userdata", l.pick(["清除本机的全部数据", "清除本機的全部資料", "Wipes all of this phone's data"]).into()),
            ]);
            let note = l.pick([
                "需在电脑上安装 Android SDK Platform-Tools。返回后将退出救援模式，并将 USB 切换回 adb 调试。",
                "需在電腦上安裝 Android SDK Platform-Tools。返回後將結束救援模式，並將 USB 切換回 adb 偵錯。",
                "The computer needs Android SDK Platform-Tools. Going back leaves rescue mode and switches USB back to adb debugging.",
            ]);
            widgets::footnote(&mut c, t, f, y, note)
        }
        Install::Waiting => {
            let row = standing(l.pick(WAITING), GREEN, Icon::Usb, l.pick(CONNECT));
            let y = widgets::list(&mut c, t, f, top, &[row]).bottom;
            let y = widgets::section(&mut c, t, f, y, l.pick(RUN_ON_COMPUTER));
            let y = widgets::info_card(&mut c, t, f, y, &[(
                l.pick(["adb sideload 文件名", "adb sideload 檔案名稱", "adb sideload <file>"]),
                l.pick([
                    "将文件名替换为刷机包或分区镜像，例如 boot.img",
                    "將檔案名稱替換為刷機包或分割區映像檔，例如 boot.img",
                    "With a flashable zip or a partition image as <file>, such as boot.img",
                ])
                .into(),
            )]);
            let note = l.pick([
                "需在电脑上安装 Android SDK Platform-Tools。返回后将停止等待，并将 USB 切换回 adb 调试。",
                "需在電腦上安裝 Android SDK Platform-Tools。返回後將停止等待，並將 USB 切換回 adb 偵錯。",
                "The computer needs Android SDK Platform-Tools. Going back stops waiting and switches USB back to adb debugging.",
            ]);
            widgets::footnote(&mut c, t, f, y, note)
        }
        Install::Checking { stage: Some(Stage::Signature { done, total }), .. } => {
            let read = share(*done, *total);
            let p = percent(read);
            let detail = tr!(l, "已读取 {p}%", "已讀取 {p}%", "{p}% read");
            let y = widgets::progress_card(&mut c, t, f, top, l.pick(["正在验证签名", "正在驗證簽章", "Verifying the signature"]), &detail, Some(read));
            let note = l.pick(match s.source {
                Source::Computer => [
                    "读取完成前，请不要断开数据线。返回将取消安装，并结束电脑上的 adb sideload。",
                    "讀取完成前，請不要拔除傳輸線。返回將取消安裝，並結束電腦上的 adb sideload。",
                    "Keep the cable in until it's read. Going back cancels the install and ends adb sideload on the computer.",
                ],
                Source::Rescue => [
                    "读取完成前，请不要断开数据线。返回将取消安装，并退出救援模式。",
                    "讀取完成前，請不要拔除傳輸線。返回將取消安裝，並結束救援模式。",
                    "Keep the cable in until it's read. Going back cancels the install and leaves rescue mode.",
                ],
                Source::File(Place::Storage) | Source::Opened { place: None | Some(Place::Storage) } => {
                    ["返回将取消安装。", "返回將取消安裝。", "Going back cancels the install."]
                }
                Source::File(Place::UsbDrive) | Source::Opened { place: Some(Place::UsbDrive) } => [
                    "读取完成前，请不要拔出 U 盘。返回将取消安装。",
                    "讀取完成前，請不要拔出 USB 隨身碟。返回將取消安裝。",
                    "Keep the USB drive in until it's read. Going back cancels the install.",
                ],
                Source::File(Place::SdCard) | Source::Opened { place: Some(Place::SdCard) } => [
                    "读取完成前，请不要取出 SD 卡。返回将取消安装。",
                    "讀取完成前，請不要取出 SD 卡。返回將取消安裝。",
                    "Keep the SD card in until it's read. Going back cancels the install.",
                ],
            });
            widgets::footnote(&mut c, t, f, y, note)
        }
        Install::Checking { size, .. } => {
            let size = fmt::bytes(*size);
            let detail = tr!(l, "文件大小 {size}", "檔案大小 {size}", "File size {size}");
            let y = widgets::list(&mut c, t, f, top, &[standing(l.pick(READING_FILE), GREEN, Icon::Install, &detail)]).bottom;
            match s.source {
                Source::Computer | Source::Rescue => widgets::footnote(&mut c, t, f, y, l.pick(KEEP_CABLE)),
                Source::File(Place::Storage) | Source::Opened { place: None | Some(Place::Storage) } => y,
                Source::File(Place::UsbDrive) | Source::Opened { place: Some(Place::UsbDrive) } => {
                    widgets::footnote(&mut c, t, f, y, l.pick(KEEP_DRIVE))
                }
                Source::File(Place::SdCard) | Source::Opened { place: Some(Place::SdCard) } => {
                    widgets::footnote(&mut c, t, f, y, l.pick(KEEP_CARD))
                }
            }
        }
        Install::Choosing(choice) => {
            let (name, holds) = fmt::image_kind(l, choice.kind);
            let size = fmt::bytes(choice.size);
            let detail = tr!(l, "{size}，{holds}", "{size}，{holds}", "{size} · {holds}");
            let y = widgets::list(&mut c, t, f, top, &[standing(name, GREEN, Icon::Install, &detail)]).bottom;
            let y = widgets::section(&mut c, t, f, y, l.pick(["分区", "分割區", "Partition"]));
            let rows: Vec<Row> = choice
                .partitions
                .iter()
                .enumerate()
                .map(|(k, p)| Row::new(p).subtitle(fmt::partition_role(l, p)).trail(Trail::Check(k == choice.partition)))
                .collect();
            let parts = widgets::list(&mut c, t, f, y, &rows);
            let choose: Vec<Action> = (0..choice.partitions.len()).map(Action::FlashPartition).collect();
            out.extend(hits(&parts.rows, &choose));
            let (label, danger) = confirm_label(Confirm::Flash, cx.state);
            let track = widgets::confirm(&mut c, t, f, parts.bottom + t.m.dp(28.0), label, danger, s.confirm);
            out.push(Hit { rect: track, action: Action::Confirm(Confirm::Flash) });
            let note = l.pick(match s.source {
                Source::Computer => [
                    "刷入将覆盖分区中的原有内容。返回将取消刷入，并结束电脑上的 adb sideload。",
                    "刷入將覆寫分割區中的原有內容。返回將取消刷入，並結束電腦上的 adb sideload。",
                    "Flashing writes over what the partition holds. Going back cancels it and ends adb sideload on the computer.",
                ],
                Source::Rescue => [
                    "刷入将覆盖分区中的原有内容。返回将取消刷入，并退出救援模式。",
                    "刷入將覆寫分割區中的原有內容。返回將取消刷入，並結束救援模式。",
                    "Flashing writes over what the partition holds. Going back cancels it and leaves rescue mode.",
                ],
                Source::File(_) | Source::Opened { .. } => [
                    "刷入将覆盖分区中的原有内容。返回将取消刷入。",
                    "刷入將覆寫分割區中的原有內容。返回將取消刷入。",
                    "Flashing writes over what the partition holds. Going back cancels it.",
                ],
            });
            widgets::footnote(&mut c, t, f, track.y + track.h, note)
        }
        Install::Flashing { partition, stage } => {
            let (detail, done) = match stage {
                Some(Stage::Flashing { done, total }) => {
                    let s = share(*done, *total);
                    let p = percent(s);
                    let detail = match done * 2 < *total {
                        true => tr!(l, "正在写入 {p}%", "正在寫入 {p}%", "Writing {p}%"),
                        false => tr!(l, "正在校验 {p}%", "正在驗證 {p}%", "Verifying {p}%"),
                    };
                    (detail, Some(s))
                }
                _ => (l.pick(GETTING_READY).into(), None),
            };
            let title = tr!(l, "正在刷入 {partition}", "正在刷入 {partition}", "Flashing {partition}");
            let y = widgets::progress_card(&mut c, t, f, top, &title, &detail, done);
            let keep = l.pick(match s.source {
                Source::Computer | Source::Rescue => ["刷入完成前，请不要断开数据线。", "刷入完成前，請不要拔除傳輸線。", "Keep the cable in until it's flashed."],
                Source::File(Place::Storage) | Source::Opened { place: None | Some(Place::Storage) } => {
                    ["刷入完成前，请不要关机。", "刷入完成前，請不要關機。", "Don't power off until it's flashed."]
                }
                Source::File(Place::UsbDrive) | Source::Opened { place: Some(Place::UsbDrive) } => {
                    ["刷入完成前，请不要拔出 U 盘。", "刷入完成前，請不要拔出 USB 隨身碟。", "Keep the USB drive in until it's flashed."]
                }
                Source::File(Place::SdCard) | Source::Opened { place: Some(Place::SdCard) } => {
                    ["刷入完成前，请不要取出 SD 卡。", "刷入完成前，請不要取出 SD 卡。", "Keep the SD card in until it's flashed."]
                }
            });
            widgets::footnote(&mut c, t, f, y, keep)
        }
        Install::ConfirmingScript => {
            let name = s.package_name.as_deref().unwrap_or(l.pick(["刷机包", "刷機包", "Flashable zip"]));
            let detail = l.pick([
                "该刷机包将运行其中的安装脚本，安装脚本可以改写本机的任何分区。",
                "這個刷機包將執行其中的安裝指令碼，安裝指令碼可以改寫本機的任何分割區。",
                "This zip runs the install script it holds, which can rewrite any partition of this phone.",
            ]);
            let y = widgets::list(&mut c, t, f, top, &[standing(name, ORANGE, Icon::Install, detail)]).bottom;
            let (label, danger) = confirm_label(Confirm::RunScript, cx.state);
            let track = widgets::confirm(&mut c, t, f, y + t.m.dp(28.0), label, danger, s.confirm);
            out.push(Hit { rect: track, action: Action::Confirm(Confirm::RunScript) });
            let note = l.pick(["返回将取消安装，不会运行安装脚本。", "返回將取消安裝，不會執行安裝指令碼。", "Going back cancels the install without running the script."]);
            widgets::footnote(&mut c, t, f, track.y + track.h, note)
        }
        Install::Scripting { stage, .. } => {
            let (detail, done) = script_stage(l, stage.as_ref(), &s.script_output);
            let y = widgets::progress_card(&mut c, t, f, top, l.pick(["正在安装", "正在安裝", "Installing"]), detail, done);
            let y = widgets::footnote(&mut c, t, f, y, until_installed(l, s.source));
            script_output(&mut c, cx, y, &mut rows)
        }
        Install::Wiping => {
            let y = widgets::progress_card(&mut c, t, f, top, l.pick(WIPING), &capitalized(l, &factory_reset(s)), None);
            widgets::footnote(&mut c, t, f, y, l.pick(KEEP_POWER))
        }
        Install::Wiped(Ok(())) => {
            let made_anew = l.pick(["下次开机时将重新创建 data 分区", "下次開機時將重新建立 data 分割區", "The data partition is made anew when the phone next starts"]);
            let y = widgets::list(&mut c, t, f, top, &[standing(l.pick(["已清除", "已清除", "Wiped"]), GREEN, Icon::Wipe, made_anew)]).bottom;
            widgets::footnote(&mut c, t, f, y, l.pick(MORE_COMMANDS))
        }
        Install::Wiped(Err(stop)) => {
            let (what, detail) = fmt::erase_stop(l, stop);
            let mut y = widgets::list(&mut c, t, f, top, &[standing(l.pick(WIPE_INCOMPLETE), RED, Icon::Wipe, &what)]).bottom;
            if let Some(d) = detail {
                y = widgets::footnote(&mut c, t, f, y, &d);
            }
            widgets::footnote(&mut c, t, f, y, l.pick(MORE_COMMANDS))
        }
        Install::Finished { outcome, damage } => finished(&mut c, cx, top, outcome, *damage, &mut out, &mut rows),
    };
    Frame { rows, ..Frame::new(t, fit(c, t, bottom), out, install_title(l, s.source), top) }
}

/// What a request the system made gives as why.
const REASON: Text = ["原因", "原因", "Reason"];
const ACTIONS: Text = ["操作", "操作", "Actions"];
/// What a partition or folder shown as unreadable says.
const UNREADABLE: Text = ["无法读取", "無法讀取", "Unreadable"];

const WIPING: Text = ["正在清除", "正在清除", "Wiping"];
const WIPE_INCOMPLETE: Text = ["清除未完成", "清除未完成", "Wipe incomplete"];
const KEEP_POWER: Text = ["清除完成前，请不要关机。", "清除完成前，請不要關機。", "Don't power off until it's wiped."];

/// What rescue says once a command is done with: the computer may send
/// another.
const MORE_COMMANDS: Text = ["你可以继续在电脑上发送命令。", "你可以繼續在電腦上傳送指令。", "You can send more commands from the computer."];

/// What not to do while a package from `source` is installed.
fn until_installed(l: Lang, source: Source) -> &'static str {
    l.pick(match source {
        Source::Computer | Source::Rescue => {
            ["安装完成前，请不要断开数据线或关机。", "安裝完成前，請不要拔除傳輸線或關機。", "Keep the cable in and don't power off until it's installed."]
        }
        Source::File(Place::Storage) | Source::Opened { place: None | Some(Place::Storage) } => {
            ["安装完成前，请不要关机。", "安裝完成前，請不要關機。", "Don't power off until it's installed."]
        }
        Source::File(Place::UsbDrive) | Source::Opened { place: Some(Place::UsbDrive) } => {
            ["安装完成前，请不要拔出 U 盘或关机。", "安裝完成前，請不要拔出 USB 隨身碟或關機。", "Keep the USB drive in and don't power off until it's installed."]
        }
        Source::File(Place::SdCard) | Source::Opened { place: Some(Place::SdCard) } => {
            ["安装完成前，请不要取出 SD 卡或关机。", "安裝完成前，請不要取出 SD 卡或關機。", "Keep the SD card in and don't power off until it's installed."]
        }
    })
}

/// A phrase that opens a line on its own: in English with its first letter
/// a capital.
fn capitalized(l: Lang, phrase: &str) -> String {
    let mut chars = phrase.chars();
    match (l, chars.next()) {
        (Lang::En, Some(first)) => first.to_uppercase().chain(chars).collect(),
        _ => phrase.to_string(),
    }
}

/// How an install ended, and where to go from there: another package from
/// the computer, or back to choose another file.
fn finished(
    c: &mut Canvas,
    cx: &Ctx,
    top: f32,
    outcome: &Outcome,
    damage: Option<Damage>,
    out: &mut Vec<Hit>,
    rows: &mut Option<Rows>,
) -> f32 {
    let (t, f, source, l) = (cx.t, cx.f, cx.state.source, cx.state.lang);
    let gap = t.m.card_gap;
    let choose_another = ["选择其他文件", "選擇其他檔案", "Choose another file"];
    let (again, another) = match source {
        Source::Computer => (Row::new(l.pick(["再次发送", "再次傳送", "Send again"])).icon(GREEN, Icon::Usb), Action::Sideload),
        Source::File(_) | Source::Opened { .. } => (Row::new(l.pick(choose_another)).icon(GREEN, Icon::Folder), Action::Back),
        Source::Rescue => (Row::new(l.pick(["退出救援模式", "結束救援模式", "Leave rescue mode"])).icon(GREEN, Icon::Usb), Action::Back),
    };
    let restart = Row::new(l.pick(["重启到系统", "重新啟動到系統", "Reboot to system"])).icon(ORANGE, Icon::Power);
    let installed = l.pick(["安装成功", "安裝成功", "Installed"]);
    let nothing_written = l.pick(["未写入任何内容。", "未寫入任何內容。", "Nothing was written."]);
    match outcome {
        Outcome::Flashed { partition } => {
            let detail = tr!(l, "{partition} 已刷入。", "{partition} 已刷入。", "Flashed to {partition}.");
            let y = widgets::list(c, t, f, top, &[standing(l.pick(["刷入成功", "刷入成功", "Flashed"]), GREEN, Icon::Install, &detail)]).bottom;
            let mut rows = vec![restart];
            let mut acts = vec![Action::RebootTo(Target::System)];
            if *partition == "recovery" {
                rows.push(Row::new(l.pick(["重启到恢复模式", "重新啟動到復原模式", "Reboot to recovery"])).icon(ORANGE, Icon::Power));
                acts.push(Action::RebootTo(Target::Recovery));
            }
            rows.push(again);
            acts.push(another);
            let next = widgets::list(c, t, f, y + gap, &rows);
            out.extend(hits(&next.rows, &acts));
            afterwards_of(c, cx, next.bottom)
        }
        Outcome::Ran { .. } => {
            let ran = l.pick(["安装脚本已运行完成。", "安裝指令碼已執行完成。", "The install script ran to its end."]);
            let y = widgets::list(c, t, f, top, &[standing(installed, GREEN, Icon::Install, ran)]).bottom;
            let next = widgets::list(c, t, f, y + gap, &[restart, again]);
            out.extend(hits(&next.rows, &[Action::RebootTo(Target::System), another]));
            let y = reflashed(c, cx, next.bottom);
            let y = afterwards_of(c, cx, y);
            script_output(c, cx, y, rows)
        }
        Outcome::Cancelled => {
            let y = widgets::list(c, t, f, top, &[standing(l.pick(["已取消", "已取消", "Cancelled"]), SLATE, Icon::Install, nothing_written)]).bottom;
            let next = widgets::list(c, t, f, y + gap, &[again]);
            out.extend(hits(&next.rows, &[another]));
            next.bottom
        }
        Outcome::Refused(r) => {
            let reason = fmt::refusal(l, r, source);
            let y = widgets::list(c, t, f, top, &[standing(l.pick(["无法安装", "無法安裝", "Can't install"]), ORANGE, Icon::Install, &reason)]).bottom;
            let next = widgets::list(c, t, f, y + gap, &[again]);
            out.extend(hits(&next.rows, &[another]));
            let y = widgets::footnote(c, t, f, next.bottom, nothing_written);
            afterwards_of(c, cx, y)
        }
        Outcome::Failed(failure) => {
            let (what, detail) = fmt::failure(l, failure, source);
            let y = widgets::list(c, t, f, top, &[standing(l.pick(["安装失败", "安裝失敗", "Install failed"]), RED, Icon::Install, &what)]).bottom;
            let next = widgets::list(c, t, f, y + gap, &[again, restart]);
            out.extend(hits(&next.rows, &[another, Action::RebootTo(Target::System)]));
            // The package is sent again, or installed or flashed again.
            let (install, flash) = match source {
                Source::Computer | Source::Rescue => (["重新发送", "重新傳送", "Send"], ["重新发送", "重新傳送", "Send"]),
                Source::File(_) | Source::Opened { .. } => (["重新安装", "重新安裝", "Install"], ["重新刷入", "重新刷入", "Flash"]),
            };
            let (install, flash) = (l.pick(install), l.pick(flash));
            let warning = match damage {
                Some(Damage::Partition(p)) => tr!(
                    l,
                    "{p} 仅写入了部分内容，重启后可能无法正常启动。请{flash}该镜像，刷入完成后再重启。",
                    "{p} 僅寫入了部分內容，重新啟動後可能無法正常啟動。請{flash}這個映像檔，刷入完成後再重新啟動。",
                    "{p} was only partly written, so the phone may not start properly after a reboot. {flash} the image again, and reboot once it's flashed."
                ),
                Some(Damage::Script) => tr!(
                    l,
                    "本机的分区可能已被部分改写，重启后可能无法正常启动。请{install}该刷机包，安装完成后再重启。",
                    "本機的分割區可能已被部分改寫，重新啟動後可能無法正常啟動。請{install}這個刷機包，安裝完成後再重新啟動。",
                    "This phone's partitions may have been partly rewritten, so it may not start properly after a reboot. {install} the zip again, and reboot once it's installed."
                ),
                None => l.pick(["当前系统未受影响。", "目前的系統未受影響。", "The current system is untouched."]).into(),
            };
            let mut y = widgets::footnote(c, t, f, next.bottom, &warning);
            if let Some(d) = detail {
                y = widgets::footnote(c, t, f, y, &d);
            }
            let y = reflashed(c, cx, y);
            let y = afterwards_of(c, cx, y);
            script_output(c, cx, y, rows)
        }
    }
}

/// What comes after an install, where it is not the user's to choose:
/// rescue waits for the computer's next command.
fn afterwards_of(c: &mut Canvas, cx: &Ctx, y: f32) -> f32 {
    match cx.state.source {
        Source::Rescue => widgets::footnote(c, cx.t, cx.f, y, cx.state.lang.pick(MORE_COMMANDS)),
        _ => y,
    }
}

/// What the wipe page lists of [`WIPES`] beyond everything, under the
/// partition each is in.
const WIPE_GROUPS: [(Text, &[Wipe]); 2] = [
    (DATA_PART, &[Wipe::AppData, Wipe::Media, Wipe::AppCaches, Wipe::SystemCaches, Wipe::Art, Wipe::Logs, Wipe::Updates]),
    (["cache 分区", "cache 分割區", "cache partition"], &[Wipe::Cache]),
];

/// What a factory reset erases, as the wipe page and an update that asks
/// for one tell it; in English as it goes on from what leads to it, its
/// first letter small.
fn factory_reset(s: &State) -> String {
    let also = s.lang.pick(match s.cache_partition {
        true => ["metadata 和 cache 分区", "metadata 和 cache 分割區", "the metadata and cache partitions"],
        false => ["metadata 分区", "metadata 分割區", "the metadata partition"],
    });
    tr!(
        s.lang,
        "清空 data 分区，包括应用、账户、设置和内部存储，并格式化 {also}",
        "清空 data 分割區，包括應用程式、帳戶、設定和內部儲存空間，並格式化 {also}",
        "empties the data partition, apps, accounts, settings and internal storage included, and formats {also}"
    )
}

/// A choice of the wipe page as it lists it: its title, and exactly what it
/// erases.
fn wipe_row(w: Wipe, s: &State) -> (&'static str, String) {
    let l = s.lang;
    let (title, what): (Text, String) = match w {
        Wipe::All => (["全部数据", "全部資料", "All data"], capitalized(l, &factory_reset(s))),
        Wipe::AppData => (
            ["应用数据", "應用程式資料", "App data"],
            l.pick([
                "/data/data、/data/user、/data/user_de，以及内部存储中的 Android/data、Android/media，应用将恢复到初始状态",
                "/data/data、/data/user、/data/user_de，以及內部儲存空間中的 Android/data、Android/media，應用程式將恢復到初始狀態",
                "/data/data, /data/user, /data/user_de, and Android/data and Android/media in internal storage. Apps go back to how they were first installed",
            ])
            .into(),
        ),
        Wipe::Media => (
            ["内部存储", "內部儲存空間", "Internal storage"],
            l.pick(["/data/media，即 /sdcard 中的照片、视频和文件", "/data/media，即 /sdcard 中的相片、影片和檔案", "/data/media: the photos, videos and files in /sdcard"]).into(),
        ),
        Wipe::AppCaches => (
            ["应用缓存", "應用程式快取", "App caches"],
            l.pick([
                "各应用数据中的 cache、code_cache，以及 Android/data 中的 cache，应用将按需重新生成",
                "各應用程式資料中的 cache、code_cache，以及 Android/data 中的 cache，應用程式將視需要重新產生",
                "cache and code_cache in each app's data, and cache in Android/data. Apps make them again as they need them",
            ])
            .into(),
        ),
        Wipe::SystemCaches => (
            ["系统缓存", "系統快取", "System caches"],
            l.pick([
                "/data/system/package_cache、/data/resource-cache、/data/cache，下次开机时重新生成",
                "/data/system/package_cache、/data/resource-cache、/data/cache，下次開機時重新產生",
                "/data/system/package_cache, /data/resource-cache and /data/cache, made again at the next start",
            ])
            .into(),
        ),
        Wipe::Art => (
            ["ART 缓存", "ART 快取", "ART cache"],
            l.pick([
                "/data/dalvik-cache、/data/misc/apexdata/com.android.art/dalvik-cache、/data/ota，下次开机时重新编译，启动时间较长",
                "/data/dalvik-cache、/data/misc/apexdata/com.android.art/dalvik-cache、/data/ota，下次開機時重新編譯，啟動時間較長",
                "/data/dalvik-cache, /data/misc/apexdata/com.android.art/dalvik-cache and /data/ota, compiled again at the next start, which then takes longer",
            ])
            .into(),
        ),
        Wipe::Logs => {
            let own = match (l, s.phone_logs) {
                (_, 0) => String::new(),
                (Lang::En, 1) => ", and this phone's own log folder".into(),
                (_, n) => tr!(l, "，以及本机的 {n} 个日志文件夹", "，以及本機的 {n} 個記錄資料夾", ", and this phone's own {n} log folders"),
            };
            let what = tr!(
                l,
                "/data/tombstones、/data/anr、/data/system/dropbox、/data/misc/logd 等系统日志和崩溃记录，各用户的错误报告{own}",
                "/data/tombstones、/data/anr、/data/system/dropbox、/data/misc/logd 等系統記錄和當機記錄，各使用者的錯誤報告{own}",
                "System logs and crash records, such as /data/tombstones, /data/anr, /data/system/dropbox and /data/misc/logd, each user's bug reports{own}"
            );
            (["日志", "記錄", "Logs"], what)
        }
        Wipe::Updates => (
            ["下载的更新包", "下載的更新檔", "Downloaded updates"],
            l.pick(["/data/ota_package 中的系统更新包", "/data/ota_package 中的系統更新檔", "System update packages in /data/ota_package"]).into(),
        ),
        Wipe::Cache => (
            ["全部内容", "全部內容", "Everything"],
            l.pick(["格式化 cache 分区，保留 recovery 文件夹中的日志", "格式化 cache 分割區，保留 recovery 資料夾中的記錄", "Formats the cache partition, keeping the logs in its recovery folder"]).into(),
        ),
    };
    (l.pick(title), what)
}

/// What to erase: everything, as a factory reset does, or parts of it on
/// their own, the cache partition among them where the phone has one; then
/// a swipe erases what is chosen.
pub fn wipe(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let chosen = |w: Wipe| s.wipe[WIPES.iter().position(|&x| x == w).expect("every choice is one of WIPES")];
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let y = widgets::section_first(&mut c, t, f, top, l.pick(["恢复出厂设置", "恢復原廠設定", "Factory reset"]));
    let (name, sub) = wipe_row(Wipe::All, s);
    let all = widgets::list(&mut c, t, f, y, &[Row::new(name).subtitle(&sub).trail(Trail::Check(chosen(Wipe::All)))]);
    out.extend(hits(&all.rows, &[Action::WipeItem(Wipe::All)]));
    let note = l.pick([
        "系统和已安装的更新不受影响，清除后需重新设置手机。",
        "系統和已安裝的更新不受影響，清除後需重新設定手機。",
        "The system and installed updates stay. The phone has to be set up again afterwards.",
    ]);
    let mut y = widgets::footnote(&mut c, t, f, all.bottom, note);
    for (title, items) in WIPE_GROUPS {
        let shown: Vec<Wipe> = items.iter().copied().filter(|&w| w != Wipe::Cache || s.cache_partition).collect();
        if shown.is_empty() {
            continue;
        }
        let below = widgets::section(&mut c, t, f, y, l.pick(title));
        let texts: Vec<(&str, String)> = shown.iter().map(|&w| wipe_row(w, s)).collect();
        let rows: Vec<Row> =
            shown.iter().zip(&texts).map(|(&w, (name, sub))| Row::new(name).subtitle(sub).trail(Trail::Check(chosen(w)))).collect();
        let list = widgets::list(&mut c, t, f, below, &rows);
        out.extend(hits(&list.rows, &shown.iter().map(|&w| Action::WipeItem(w)).collect::<Vec<_>>()));
        y = list.bottom;
    }
    let note = l.pick([
        "清除应用数据和应用缓存前，需先完成「解密」。清除后无法恢复。",
        "清除應用程式資料和應用程式快取前，需先完成「解密」。清除後無法復原。",
        "Wiping app data or app caches needs the data partition decrypted first. What is wiped can't be brought back.",
    ]);
    let y = widgets::footnote(&mut c, t, f, y, note);
    let (label, danger) = confirm_label(Confirm::Wipe, cx.state);
    let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
    out.push(Hit { rect: track, action: Action::Confirm(Confirm::Wipe) });
    Frame::new(t, fit(c, t, track.y + track.h), out, l.pick(["清除数据", "清除資料", "Wipe data"]), top)
}

/// A page laid out above the on-screen keyboard: where the keyboard's top
/// is, and its keys as touch targets.
fn keyboard_hits(c: &mut Canvas, t: &Theme, f: &Fonts, s: &State, enter: &str, out: &mut Vec<Hit>) -> f32 {
    let top = t.m.h as f32 - widgets::keyboard_height(t);
    let keys = widgets::keyboard(c, t, f, s.lang, top, s.layer, s.key_held(), enter);
    out.extend(keys.into_iter().map(|(rect, cap)| Hit { rect, action: Action::Type(cap) }));
    top
}

/// Finding a feature or partition: the field where the title would be, the
/// button that leaves the search beside it, what it finds, and the
/// keyboard.
pub fn search(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let m = &t.m;
    let mut c = page(cx);
    let mut out = Vec::new();
    let (at, cancel) = widgets::search_layout(t);
    let field = widgets::search_field(&mut c, t, f, at.x, at.w, at.y + at.h / 2.0, &s.search, l.pick(SEARCH_HINT));
    widgets::cancel_button(&mut c, t, cancel);
    out.push(Hit { rect: cancel, action: Action::CloseSearch });
    let top = field.field.y + field.field.h + m.dp(12.0);
    let kb_top = m.h as f32 - widgets::keyboard_height(t);
    if s.search.trim().is_empty() {
        let how = l.pick([
            "输入功能或分区名称，支持拼音全拼和首字母，例如输入 bf 可找到「备份」。",
            "輸入功能或分割區名稱，支援英文和漢語拼音的全拼與首字母，例如輸入 bf 可找到「備份」。",
            "Type the name of a feature or partition, such as backup to find Backup.",
        ]);
        widgets::footnote(&mut c, t, f, top, how);
    } else {
        let found = search::find_on(&s.search, l, |screen| s.offers(screen));
        if found.is_empty() {
            let typed = s.search.trim();
            let none = tr!(l, "未找到\"{typed}\"", "找不到「{typed}」", "Nothing found for “{typed}”");
            widgets::list(&mut c, t, f, top, &[Row::new(&none).trail(Trail::None)]);
        } else {
            let rows: Vec<Row> = found.iter().map(|e| Row::new(l.pick(e.title)).subtitle(l.pick(e.place))).collect();
            let list = widgets::list(&mut c, t, f, top, &rows);
            // The keyboard covers what does not fit above it.
            let shown = list.rows.iter().zip(&found).filter(|(r, _)| r.y + r.h <= kb_top);
            out.extend(shown.map(|(&rect, e)| Hit { rect, action: Action::Open(e.screen) }));
        }
    }
    let find = l.pick(["搜索", "搜尋", "Search"]);
    keyboard_hits(&mut c, t, f, s, find, &mut out);
    if let Some(rect) = field.clear {
        out.push(Hit { rect, action: Action::ClearSearch });
    }
    Frame { back: false, header: false, caret: Some(field.caret), ..Frame::new(t, c, out, find, 0.0) }
}

/// Backing up: what to take, where it goes, and how.
pub fn backup(cx: &Ctx) -> Frame {
    let (t, f, s, i, l) = (cx.t, cx.f, cx.state, cx.info, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let y = widgets::section_first(&mut c, t, f, top, l.pick(["备份内容", "備份內容", "Contents"]));
    let system = l.pick(["super 中的分区", "super 中的分割區", "Partitions in super"]);
    let data = l.pick(match s.data == Data::Open {
        true => ["应用、账户和设置，不包括内部存储、锁屏密码和指纹", "應用程式、帳戶和設定，不包括內部儲存空間、螢幕鎖定密碼和指紋", "Apps, accounts and settings, without internal storage, the screen lock or fingerprints"],
        false => [
            "应用、账户和设置，不包括内部存储、锁屏密码和指纹，需先完成「解密」",
            "應用程式、帳戶和設定，不包括內部儲存空間、螢幕鎖定密碼和指紋，需先完成「解密」",
            "Apps, accounts and settings, without internal storage, the screen lock or fingerprints. Decrypt first",
        ],
    });
    let boot = l.pick(["boot、init_boot、vendor_boot、dtbo、vbmeta 和 recovery", "boot、init_boot、vendor_boot、dtbo、vbmeta 和 recovery", "boot, init_boot, vendor_boot, dtbo, vbmeta and recovery"]);
    let modem = l.pick(["IMEI、基带设置和传感器校准数据", "IMEI、基頻設定和感應器校正資料", "IMEI, modem settings and sensor calibration"]);
    let subs = [boot, system, data, modem];
    let rows: Vec<Row> = BACKUP_PARTS
        .iter()
        .zip(subs)
        .enumerate()
        .map(|(k, (name, sub))| Row::new(l.pick(*name)).subtitle(sub).trail(Trail::Check(s.backup[k])))
        .collect();
    let parts = widgets::list(&mut c, t, f, y, &rows);
    out.extend(hits(&parts.rows, &[0, 1, 2, 3].map(Action::BackupPart)));
    let y = widgets::section(&mut c, t, f, parts.bottom, l.pick(["存放位置", "存放位置", "Save to"]));
    let storage = match (s.data.storage_open(), i.storage.free.map(fmt::gb)) {
        (true, Some(free)) => tr!(l, "剩余 {free}", "剩餘 {free}", "{free} free"),
        (true, None) => l.pick(["无法读取剩余空间", "無法讀取剩餘空間", "Free space unknown"]).to_string(),
        (false, _) if s.data == Data::Erased => l.pick(DATA_ERASED).to_string(),
        (false, _) => l.pick(DECRYPT_NEEDED).to_string(),
    };
    let usb = l.pick(match &s.usb_drive {
        Some(Drive::Shown) => ["已连接", "已連接", "Connected"],
        Some(Drive::Unreadable(_)) => USB_DRIVE_UNREADABLE,
        None => USB_DRIVE_WANTED,
    });
    let mut place_rows = vec![
        Row::new(place_name(l, Place::Storage)).subtitle(&storage).trail(Trail::Check(s.backup_to == Place::Storage)),
        Row::new(place_name(l, Place::UsbDrive)).subtitle(usb).trail(Trail::Check(s.backup_to == Place::UsbDrive)),
    ];
    let mut place_actions = vec![Action::BackupTo(Place::Storage), Action::BackupTo(Place::UsbDrive)];
    if s.sd_slot {
        let card = l.pick(match &s.sd_card {
            Some(Drive::Shown) => ["已插入", "已插入", "Inserted"],
            Some(Drive::Unreadable(_)) => SD_CARD_UNREADABLE,
            None => SD_CARD_WANTED,
        });
        place_rows.push(Row::new(place_name(l, Place::SdCard)).subtitle(card).trail(Trail::Check(s.backup_to == Place::SdCard)));
        place_actions.push(Action::BackupTo(Place::SdCard));
    }
    let places = widgets::list(&mut c, t, f, y, &place_rows);
    out.extend(hits(&places.rows, &place_actions));
    let y = widgets::section(&mut c, t, f, places.bottom, l.pick(["选项", "選項", "Options"]));
    let options = widgets::list(&mut c, t, f, y, &[
        Row::new(l.pick(["压缩", "壓縮", "Compress"])).subtitle(l.pick(["备份更小，耗时更长", "備份更小，耗時更長", "Smaller, and slower to make"])).trail(Trail::Switch(s.compress)),
        Row::new(l.pick(["完成后校验", "完成後驗證", "Verify when done"])).subtitle(l.pick(["确认备份文件完整", "確認備份檔案完整", "Checks the backup's files are whole"])).trail(Trail::Switch(s.verify)),
    ]);
    out.extend(hits(&options.rows, &[Action::Toggle(Switch::Compress), Action::Toggle(Switch::Verify)]));
    let note = l.pick([
        "备份将保存在 GORP/backups 文件夹中，以开始备份的时间命名。",
        "備份將儲存在 GORP/backups 資料夾中，以開始備份的時間命名。",
        "Backups go in the GORP/backups folder, named by when they began.",
    ]);
    let y = widgets::footnote(&mut c, t, f, options.bottom, note);
    let (label, danger) = confirm_label(Confirm::Backup, cx.state);
    let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
    out.push(Hit { rect: track, action: Action::Confirm(Confirm::Backup) });
    Frame::new(t, fit(c, t, track.y + track.h), out, l.pick(["备份", "備份", "Backup"]), top)
}

/// The backups found, newest first, to restore one; those that cannot be
/// read are listed after them, to be deleted.
pub fn restore(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let y = widgets::section_first(&mut c, t, f, top, l.pick(["备份", "備份", "Backups"]));
    let bottom = if s.backups.is_empty() {
        widgets::list(&mut c, t, f, y, &[Row::new(l.pick(["暂无备份", "沒有備份", "No backups"])).trail(Trail::None)]).bottom
    } else {
        let texts: Vec<(String, String)> = s
            .backups
            .iter()
            .map(|b| match &b.held {
                Ok(h) => (fmt::datetime(l, h.made, s.time_zone), format!("{} · {} · {}", fmt::parts(l, &h.parts), fmt::bytes(h.size), place_name(l, b.place))),
                Err(_) => (b.name.clone(), format!("{} · {}", l.pick(UNREADABLE), place_name(l, b.place))),
            })
            .collect();
        let rows: Vec<Row> = texts.iter().map(|(title, sub)| Row::new(title).subtitle(sub)).collect();
        let list = widgets::list(&mut c, t, f, y, &rows);
        out.extend(list.rows.iter().enumerate().map(|(k, &rect)| Hit { rect, action: Action::OpenBackup(k) }));
        list.bottom
    };
    let note = l.pick(if s.sd_slot {
        [
            "将在内部存储、U 盘和 SD 卡中的 GORP/backups 文件夹查找备份，查找内部存储需先完成「解密」。",
            "將在內部儲存空間、USB 隨身碟和 SD 卡中的 GORP/backups 資料夾尋找備份，尋找內部儲存空間需先完成「解密」。",
            "Backups are looked for in the GORP/backups folders of internal storage, the USB drive and the SD card. Internal storage needs the data partition decrypted first.",
        ]
    } else {
        [
            "将在内部存储和 U 盘中的 GORP/backups 文件夹查找备份，查找内部存储需先完成「解密」。",
            "將在內部儲存空間和 USB 隨身碟中的 GORP/backups 資料夾尋找備份，尋找內部儲存空間需先完成「解密」。",
            "Backups are looked for in the GORP/backups folders of internal storage and the USB drive. Internal storage needs the data partition decrypted first.",
        ]
    });
    let bottom = widgets::footnote(&mut c, t, f, bottom, note);
    Frame::new(t, fit(c, t, bottom), out, l.pick(["恢复", "還原", "Restore"]), top)
}

/// One backup: when and where it was made, and which of its parts to
/// restore. One made on another phone is not restored here, and one that
/// cannot be read can only be deleted.
pub fn restore_backup(cx: &Ctx) -> Frame {
    let (t, f, s, i, l) = (cx.t, cx.f, cx.state, cx.info, cx.state.lang);
    let (entry, chosen) = s.restore.as_ref().expect("the restore page shows a backup");
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let location = l.pick(["位置", "位置", "Location"]);
    let y = match &entry.held {
        Err(why) => {
            let facts = [(l.pick(["文件夹", "資料夾", "Folder"]), entry.name.clone()), (location, place_name(l, entry.place).to_string())];
            let y = widgets::info_card(&mut c, t, f, top, &facts);
            let note = tr!(
                l,
                "无法读取该备份，备份可能未完成或已损坏。{why}",
                "無法讀取這份備份，備份可能未完成或已損壞。{why}",
                "This backup can't be read. It may not have finished, or it may be damaged. {why}"
            );
            widgets::footnote(&mut c, t, f, y, &note)
        }
        Ok(held) => {
            let mut facts = vec![
                (l.pick(["备份时间", "備份時間", "Made"]), fmt::datetime(l, held.made, s.time_zone)),
                (l.pick(["大小", "大小", "Size"]), fmt::bytes(held.size)),
                (location, place_name(l, entry.place).to_string()),
            ];
            if let Some(system) = &held.system {
                facts.push((l.pick(["系统版本", "系統版本", "System version"]), system.clone()));
            }
            let y = widgets::info_card(&mut c, t, f, top, &facts);
            if held.device != i.codename {
                let device = &held.device;
                let note = tr!(
                    l,
                    "该备份来自其他设备（{device}），无法恢复到本机。",
                    "這份備份來自其他裝置（{device}），無法還原到本機。",
                    "This backup is from another device ({device}) and can't be restored to this phone."
                );
                widgets::footnote(&mut c, t, f, y, &note)
            } else {
                let y = widgets::section(&mut c, t, f, y, l.pick(["恢复内容", "還原內容", "Contents"]));
                let kept: Vec<usize> = (0..BACKUP_PARTS.len()).filter(|&k| held.parts[k]).collect();
                let rows: Vec<Row> = kept.iter().map(|&k| Row::new(l.pick(BACKUP_PARTS[k])).trail(Trail::Check(chosen[k]))).collect();
                let list = widgets::list(&mut c, t, f, y, &rows);
                out.extend(list.rows.iter().zip(&kept).map(|(&rect, &k)| Hit { rect, action: Action::RestorePart(k) }));
                let note = l.pick(["恢复后，所选内容的现有数据将被备份覆盖。", "還原後，所選內容的現有資料將被備份覆寫。", "Restoring writes the backup over what the parts chosen hold now."]);
                let mut y = widgets::footnote(&mut c, t, f, list.bottom, note);
                if chosen[2] {
                    let note = l.pick([
                        "data 分区将恢复应用、账户和设置，内部存储、锁屏密码和指纹保持不变。恢复出厂设置后，无法再恢复此前的 data 分区备份。",
                        "data 分割區將還原應用程式、帳戶和設定，內部儲存空間、螢幕鎖定密碼和指紋保持不變。恢復原廠設定後，無法再還原此前的 data 分割區備份。",
                        "The data partition gets its apps, accounts and settings back, and internal storage, the screen lock and fingerprints stay as they are. After a factory reset, an earlier backup of the data partition can't be restored.",
                    ]);
                    y = widgets::footnote(&mut c, t, f, y, note);
                }
                // The boot partitions' vbmeta checks the system's: one of
                // another version without the other may not start.
                if let (Some(was), Some(now)) = (&held.system, &i.os_version)
                    && was != now
                    && chosen[0] != chosen[1]
                {
                    let warn = tr!(
                        l,
                        "该备份来自 {was}，本机当前为 {now}。仅恢复启动分区或系统分区中的一项，可能导致无法开机。",
                        "這份備份來自 {was}，本機目前為 {now}。僅還原啟動分割區或系統分割區中的一項，可能導致無法開機。",
                        "This backup is from {was}, and this phone runs {now}. Restoring only one of the boot and system partitions may keep the phone from starting."
                    );
                    y = widgets::footnote(&mut c, t, f, y, &warn);
                }
                let (label, danger) = confirm_label(Confirm::Restore, cx.state);
                let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
                out.push(Hit { rect: track, action: Action::Confirm(Confirm::Restore) });
                track.y + track.h
            }
        }
    };
    let delete = widgets::list(&mut c, t, f, y + t.m.dp(28.0), &[Row::new(l.pick(["删除备份", "刪除備份", "Delete backup"])).tint(t.pal.danger).trail(Trail::None)]);
    out.extend(hits(&delete.rows, &[Action::AskDelete]));
    let mut bottom = delete.bottom;
    if s.asking_delete {
        let ask = l.pick(["删除该备份？删除后无法恢复。", "刪除這份備份？刪除後無法復原。", "Delete this backup? It can't be brought back."]);
        let y = widgets::footnote(&mut c, t, f, delete.bottom, ask);
        let (label, danger) = confirm_label(Confirm::DeleteBackup, cx.state);
        let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
        out.push(Hit { rect: track, action: Action::Confirm(Confirm::DeleteBackup) });
        bottom = track.y + track.h;
    }
    Frame::new(t, fit(c, t, bottom), out, l.pick(["恢复备份", "還原備份", "Restore backup"]), top)
}

/// The share of its pass the part under way has done.
fn part_share(a: &BackupAt) -> f32 {
    if a.of == 0 {
        1.0
    } else {
        share(a.done, a.of).min(1.0)
    }
}

/// How far backing up or restoring has come over all, 0 to 1, and the
/// bytes of the parts the pass under way has gone through, the part under
/// way by its share. Each part counts by its bytes in each pass: a restore
/// checks all its parts first, and a backup checks them last.
fn job_progress(job: &BackupJob, a: &BackupAt) -> (f32, u64) {
    let total: u64 = job.plan.iter().map(|(_, n)| n).sum();
    let before: u64 = job.plan[..a.item].iter().map(|(_, n)| n).sum();
    let passed = before as f64 + f64::from(part_share(a)) * job.plan[a.item].1 as f64;
    let second = job.checks && a.checking != job.restore;
    let passes = if job.checks { 2.0 } else { 1.0 };
    let over = (if second { total as f64 } else { 0.0 } + passed) / (passes * total.max(1) as f64);
    (over as f32, passed as u64)
}

/// What a backup, or a restore, has done to a part, and does to it, in
/// each language.
fn job_words(restore: bool) -> (Text, Text) {
    match restore {
        true => (["已恢复", "已還原", "Restored"], ["正在恢复", "正在還原", "Restoring"]),
        false => (["已备份", "已備份", "Backed up"], ["正在备份", "正在備份", "Backing up"]),
    }
}

const VERIFIED: Text = ["已校验", "已驗證", "Verified"];
const VERIFYING: Text = ["正在校验", "正在驗證", "Verifying"];
const WAITING_TURN: Text = ["等待中", "等待中", "Waiting"];
const DONE: Text = ["完成", "完成", "Done"];

/// Where part `k` of a backup or restore stands, as its row says it.
fn part_state(l: Lang, job: &BackupJob, k: usize) -> String {
    use std::cmp::Ordering;
    let (did, doing) = job_words(job.restore);
    let ended = job.outcome.is_some();
    let a = match (&job.outcome, job.at) {
        (Some(BackupEnd::Saved(_)), _) => return l.pick(if job.checks { VERIFIED } else { did }).to_string(),
        (Some(BackupEnd::Restored { .. }), _) => return l.pick(did).to_string(),
        (_, None) => return l.pick(if ended { ["未开始", "未開始", "Not started"] } else { WAITING_TURN }).to_string(),
        (_, Some(a)) => a,
    };
    let state = match k.cmp(&a.item) {
        Ordering::Less if a.checking => VERIFIED,
        Ordering::Less => did,
        Ordering::Equal if ended => ["未完成", "未完成", "Unfinished"],
        Ordering::Equal => return format!("{} {}%", l.pick(if a.checking { VERIFYING } else { doing }), percent(part_share(&a))),
        // Ahead of the pass under way: a backup checks its parts once all
        // are written, and a restore writes them once all are checked.
        Ordering::Greater => match (a.checking, job.restore, ended) {
            (true, false, false) => did,
            (true, false, true) => ["未校验", "未驗證", "Not verified"],
            (false, false, false) | (true, true, false) => WAITING_TURN,
            (false, false, true) => ["未备份", "未備份", "Not backed up"],
            (false, true, false) => VERIFIED,
            (_, true, true) => ["未恢复", "未還原", "Not restored"],
        },
    };
    l.pick(state).to_string()
}

/// Backing up or restoring: how far it has come over all, each part and
/// where it stands, and a way to stop while stopping breaks nothing. Once
/// it has ended, how, and where to go.
pub fn backup_job(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let job = s.backup_job.as_ref().expect("the backup page shows work");
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let (did, doing) = job_words(job.restore);
    let icon = if job.restore { Icon::Restore } else { Icon::Backup };
    let writing = job.at.is_some_and(|a| !a.checking);
    let mut y = match &job.outcome {
        None => {
            let (title, detail, done) = match job.at {
                Some(a) => {
                    let (over, passed) = job_progress(job, &a);
                    let total = fmt::bytes(job.plan.iter().map(|(_, n)| n).sum());
                    let (verb, past) = if a.checking { (l.pick(VERIFYING), l.pick(VERIFIED)) } else { (l.pick(doing), l.pick(did)) };
                    let (name, passed) = (&job.plan[a.item].0, fmt::bytes(passed));
                    (format!("{verb} {name}"), tr!(l, "{past} {passed}，共 {total}", "{past} {passed}，共 {total}", "{past} {passed} of {total}"), over)
                }
                None if job.restore => (
                    l.pick(["正在读取备份", "正在讀取備份", "Reading the backup"]).to_string(),
                    l.pick(["正在核对备份与本机", "正在核對備份與本機", "Checking the backup against this phone"]).to_string(),
                    0.0,
                ),
                None => (l.pick(GETTING_READY).to_string(), l.pick(["正在计算备份大小", "正在計算備份大小", "Working out the backup's size"]).to_string(), 0.0),
            };
            widgets::progress_card(&mut c, t, f, top, &title, &detail, Some(done))
        }
        Some(end) => {
            let gone = l.pick(if job.restore { ["未写入任何内容。", "未寫入任何內容。", "Nothing was written."] } else { ["未保存任何备份。", "未儲存任何備份。", "No backup was saved."] });
            let failed = l.pick(if job.restore { RESTORE_FAILED } else { ["备份失败", "備份失敗", "Backup failed"] });
            let (title, color, detail) = match end {
                BackupEnd::Saved(name) => {
                    let saved = match job.place {
                        Place::Storage => tr!(l, "已保存到内部存储的 GORP/backups/{name}", "已儲存到內部儲存空間的 GORP/backups/{name}", "Saved to GORP/backups/{name} in internal storage"),
                        Place::UsbDrive => tr!(l, "已保存到 U 盘的 GORP/backups/{name}", "已儲存到 USB 隨身碟的 GORP/backups/{name}", "Saved to GORP/backups/{name} on the USB drive"),
                        Place::SdCard => tr!(l, "已保存到 SD 卡的 GORP/backups/{name}", "已儲存到 SD 卡的 GORP/backups/{name}", "Saved to GORP/backups/{name} on the SD card"),
                    };
                    (l.pick(BACKUP_COMPLETE), GREEN, saved)
                }
                BackupEnd::Restored { .. } => {
                    (l.pick(RESTORE_COMPLETE), GREEN, l.pick(["重启手机后，将使用恢复的内容。", "重新啟動手機後，將使用還原的內容。", "The phone uses what was restored once it reboots."]).to_string())
                }
                BackupEnd::Stopped => (l.pick(["已停止", "已停止", "Stopped"]), SLATE, gone.to_string()),
                BackupEnd::Refused(r) => {
                    let title = l.pick(if job.restore { ["无法恢复", "無法還原", "Can't restore"] } else { ["无法备份", "無法備份", "Can't back up"] });
                    (title, ORANGE, fmt::backup_refusal(l, r))
                }
                BackupEnd::Failed(_) if job.restore && writing => {
                    let detail = l.pick([
                        "部分内容已写入，重启后可能无法正常启动。请重新恢复，完成后再重启。",
                        "部分內容已寫入，重新啟動後可能無法正常啟動。請重新還原，完成後再重新啟動。",
                        "Part of it was written, so the phone may not start properly after a reboot. Restore again, and reboot once it's done.",
                    ]);
                    (failed, RED, detail.to_string())
                }
                BackupEnd::Failed(_) => (failed, RED, gone.to_string()),
            };
            widgets::list(&mut c, t, f, top, &[standing(title, color, icon, &detail)]).bottom
        }
    };
    let keep = l.pick(match job.place {
        Place::Storage => ["请不要关机。", "請不要關機。", "Don't power off"],
        Place::UsbDrive => ["请不要拔出 U 盘或关机。", "請不要拔出 USB 隨身碟或關機。", "Keep the USB drive in and don't power off"],
        Place::SdCard => ["请不要取出 SD 卡或关机。", "請不要取出 SD 卡或關機。", "Keep the SD card in and don't power off"],
    });
    match &job.outcome {
        None => {
            let note = match (job.restore, job.at) {
                (false, _) => tr!(l, "备份完成前，{keep}停止后将删除未完成的备份。", "備份完成前，{keep}停止後將刪除未完成的備份。", "{keep} until the backup is done. Stopping deletes the unfinished backup."),
                (true, Some(a)) if !a.checking => tr!(l, "恢复完成前，{keep}", "還原完成前，{keep}", "{keep} until the restore is done."),
                (true, _) => l.pick(["校验备份完成前，不会写入任何内容。", "驗證備份完成前，不會寫入任何內容。", "Nothing is written until the backup is verified."]).to_string(),
            };
            y = widgets::footnote(&mut c, t, f, y, &note);
            // A restore that has begun writing goes on to its end.
            if !(job.restore && writing) {
                let label = l.pick(if job.stopping { ["正在停止", "正在停止", "Stopping"] } else { STOP });
                let stop = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(label).trail(Trail::None)]);
                if !job.stopping {
                    out.extend(hits(&stop.rows, &[Action::StopBackup]));
                }
                y = stop.bottom;
            }
        }
        Some(end) => {
            match end {
                BackupEnd::Restored { unmade, readonly } if !unmade.is_empty() || !readonly.is_empty() => {
                    if !readonly.is_empty() {
                        let parts = readonly.join(l.pick(["、", "、", ", "]));
                        let note = tr!(
                            l,
                            "本机把这些分区锁为只读，未写回：{parts}",
                            "本機將這些分割區鎖為唯讀，未寫回：{parts}",
                            "This phone keeps these partitions read-only, so they were left as they were: {parts}"
                        );
                        y = widgets::footnote(&mut c, t, f, y, &note);
                    }
                    if !unmade.is_empty() {
                        let folders = unmade.join(l.pick(["、", "、", ", "]));
                        let note = tr!(
                            l,
                            "以下文件夹所属的用户已不存在，其中的内容未恢复：{folders}",
                            "以下資料夾所屬的使用者已不存在，其中的內容未還原：{folders}",
                            "The users these folders belonged to no longer exist, so what they hold wasn't restored: {folders}"
                        );
                        y = widgets::footnote(&mut c, t, f, y, &note);
                    }
                }
                BackupEnd::Failed(why) => y = widgets::footnote(&mut c, t, f, y, why),
                _ => {}
            }
            let (rows, acts): (Vec<Row>, Vec<Action>) = match end {
                BackupEnd::Restored { .. } => (
                    vec![Row::new(l.pick(["重启到系统", "重新啟動到系統", "Reboot to system"])).icon(ORANGE, Icon::Power), Row::new(l.pick(DONE)).trail(Trail::None)],
                    vec![Action::RebootTo(Target::System), Action::Back],
                ),
                _ => (vec![Row::new(l.pick(DONE)).trail(Trail::None)], vec![Action::Back]),
            };
            let next = widgets::list(&mut c, t, f, y + t.m.card_gap, &rows);
            out.extend(hits(&next.rows, &acts));
            y = next.bottom;
        }
    }
    // The parts come after what can be done, which a long list would push
    // off the screen.
    if !job.plan.is_empty() {
        let heading = l.pick(if job.restore { ["恢复内容", "還原內容", "Contents"] } else { ["备份内容", "備份內容", "Contents"] });
        let y0 = widgets::section(&mut c, t, f, y, heading);
        let states: Vec<String> = (0..job.plan.len()).map(|k| part_state(l, job, k)).collect();
        let rows: Vec<Row> = job.plan.iter().zip(&states).map(|((name, _), state)| Row::new(name).trail(Trail::Text(state))).collect();
        y = widgets::list(&mut c, t, f, y0, &rows).bottom;
    }
    let title = l.pick(match (&job.outcome, job.restore) {
        (None, restore) => job_words(restore).1,
        (Some(BackupEnd::Saved(_)), _) => BACKUP_COMPLETE,
        (Some(BackupEnd::Restored { .. }), _) => RESTORE_COMPLETE,
        (Some(_), false) => ["备份未完成", "備份未完成", "Backup incomplete"],
        (Some(_), true) => ["恢复未完成", "還原未完成", "Restore incomplete"],
    });
    Frame { back: job.outcome.is_some(), ..Frame::new(t, fit(c, t, y), out, title, top) }
}

const BACKUP_COMPLETE: Text = ["备份完成", "備份完成", "Backup complete"];
const RESTORE_COMPLETE: Text = ["恢复完成", "還原完成", "Restore complete"];
const RESTORE_FAILED: Text = ["恢复失败", "還原失敗", "Restore failed"];
const STOP: Text = ["停止", "停止", "Stop"];

/// Tools for the experienced.
pub fn advanced(cx: &Ctx) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let mut c = page(cx);
    let top = t.m.content_top;
    let tools = widgets::list(&mut c, t, f, top, &[
        Row::new(l.pick(FILES)).icon(BLUE, Icon::Folder),
        Row::new(l.pick(TERMINAL)).icon(SLATE, Icon::Terminal),
        Row::new(l.pick(RELABEL)).icon(PURPLE, Icon::Shield),
        Row::new(l.pick(FILESYSTEMS)).icon(RED, Icon::Mount),
        Row::new(l.pick(LOGS)).icon(ORANGE, Icon::Log),
    ]);
    let out = hits(&tools.rows, &[
        Action::Open(Screen::Files),
        Action::Open(Screen::Terminal),
        Action::Open(Screen::Relabel),
        Action::Open(Screen::Filesystems),
        Action::Open(Screen::Logs),
    ]);
    Frame::new(t, c, out, l.pick(ADVANCED), top)
}

const RELABEL: Text = ["修复 SELinux 上下文", "修復 SELinux 上下文", "Fix SELinux contexts"];
const LOCK_SCREEN: Text = ["一键锁屏", "一鍵鎖屏", "Lock screen"];
const FILESYSTEMS: Text = ["文件系统", "檔案系統", "Filesystems"];
const STOPPED: Text = ["已停止", "已停止", "Stopped"];
const STOPPING: Text = ["正在停止", "正在停止", "Stopping"];

/// Giving the data partition's files the SELinux labels the installed
/// system's rules give them: what it does, and a swipe to start it; then
/// how far it has come, a way to stop it, and how it ended.
pub fn relabel(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let title = l.pick(RELABEL);
    let Some(job) = &s.relabel else {
        let what = l.pick([
            "按已安装系统的规则，重新设置 data 分区中文件的 SELinux 上下文，应用数据保持不变。",
            "按已安裝系統的規則，重新設定 data 分割區中檔案的 SELinux 上下文，應用程式資料保持不變。",
            "Gives the files in the data partition the SELinux contexts the installed system's rules give them. App data stays as it is.",
        ]);
        let mut y = widgets::paragraph(&mut c, t, f, top, what);
        let note = match s.data {
            Data::Open | Data::Locked { .. } => None,
            Data::Erased => Some(["data 分区已清除。", "data 分割區已清除。", "The data partition was wiped."]),
            Data::Closed | Data::Opening | Data::Failed(_) => {
                Some(["暂无法修复，需先在「解密」中打开 data 分区。", "暫時無法修復，需先在「解密」中開啟 data 分割區。", "Open the data partition in Decrypt first."])
            }
        };
        if let Some(note) = note {
            y = widgets::footnote(&mut c, t, f, y, l.pick(note));
        }
        let (label, danger) = confirm_label(Confirm::Relabel, cx.state);
        let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
        out.push(Hit { rect: track, action: Action::Confirm(Confirm::Relabel) });
        return Frame::new(t, c, out, title, top);
    };
    let repair = Verb::of(&crate::app::PartKind::Repair);
    let heading = match &job.outcome {
        None => repair.going(l),
        Some(JobEnd::Done) => repair.complete(l),
        Some(JobEnd::Stopped) => l.pick(STOPPED).into(),
        Some(JobEnd::Failed(_)) => repair.failed(l),
    };
    let detail = match (job.total, job.checked) {
        (0, _) if job.outcome.is_none() => l.pick(GETTING_READY).to_string(),
        (total, checked) => tr!(l, "已检查 {checked} 项，共 {total} 项", "已檢查 {checked} 項，共 {total} 項", "{checked} of {total} checked"),
    };
    let y = widgets::progress_card(&mut c, t, f, top, &heading, &detail, Some(share(job.checked, job.total)));
    match &job.outcome {
        None => {
            let label = l.pick(if job.stopping { STOPPING } else { STOP });
            let stop = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(label).trail(Trail::None)]);
            if !job.stopping {
                out.extend(hits(&stop.rows, &[Action::StopRelabel]));
            }
        }
        Some(end) => {
            let changed = job.changed;
            let note = match end {
                JobEnd::Done if changed == 0 => l
                    .pick(["全部文件的 SELinux 上下文都正确，无需修复。", "全部檔案的 SELinux 上下文都正確，無需修復。", "Every file's SELinux context is right, so nothing needed fixing."])
                    .to_string(),
                JobEnd::Done => tr!(
                    l,
                    "已按规则重新设置 {changed} 项的 SELinux 上下文。",
                    "已按規則重新設定 {changed} 項的 SELinux 上下文。",
                    "{changed} entries got the SELinux context the rules give them."
                ),
                JobEnd::Stopped => tr!(l, "已停止，已重新设置 {changed} 项。", "已停止，已重新設定 {changed} 項。", "Stopped, with {changed} entries set again."),
                JobEnd::Failed(why) => tr!(l, "修复失败：{why}", "修復失敗：{why}", "Repair failed: {why}"),
            };
            let y = widgets::footnote(&mut c, t, f, y, &note);
            let finish = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(l.pick(DONE)).trail(Trail::None)]);
            out.extend(hits(&finish.rows, &[Action::Back]));
        }
    }
    Frame { back: job.outcome.is_some(), ..Frame::new(t, c, out, title, top) }
}

/// The partitions whose filesystems can be repaired or made afresh as
/// another, each with what it holds and its size.
pub fn filesystems(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let y = widgets::section_first(&mut c, t, f, top, l.pick(["分区", "分割區", "Partitions"]));
    let bottom = match &s.filesystems {
        None => widgets::list(&mut c, t, f, y, &[Row::new(l.pick(["正在读取分区", "正在讀取分割區", "Reading the partitions"])).trail(Trail::None)]).bottom,
        Some(Err(why)) => {
            let y = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(["无法读取分区", "無法讀取分割區", "Couldn't read the partitions"])).trail(Trail::None)]).bottom;
            widgets::footnote(&mut c, t, f, y, why)
        }
        Some(Ok(rows)) if rows.is_empty() => {
            widgets::list(&mut c, t, f, y, &[Row::new(l.pick(["暂无可修复的分区", "沒有可修復的分割區", "No partitions to repair"])).trail(Trail::None)]).bottom
        }
        Some(Ok(rows)) => {
            let subs: Vec<String> = rows.iter().map(|r| format!("{} · {}", fs_held(l, r, &s.data), fmt::bytes(r.size))).collect();
            let shown: Vec<Row> = rows.iter().zip(&subs).map(|(r, sub)| Row::new(&r.name).subtitle(sub)).collect();
            let list = widgets::list(&mut c, t, f, y, &shown);
            out.extend(hits(&list.rows, &(0..rows.len()).map(Action::OpenFilesystem).collect::<Vec<_>>()));
            let note = l.pick(["仅显示本机分区表中可格式化的分区。", "僅顯示本機分割區表中可格式化的分割區。", "Only the partitions in this phone's partition table that can be formatted show here."]);
            widgets::footnote(&mut c, t, f, list.bottom, note)
        }
    };
    Frame::new(t, fit(c, t, bottom), out, l.pick(FILESYSTEMS), top)
}

/// What a partition holds, as its row and page name it: the data
/// partition's is read only once it is open, and until then the row says
/// where it stands, as the home page does.
fn fs_held(l: Lang, row: &FsRow, data: &Data) -> String {
    match (&row.filesystem, row.name == DATA_PARTITION) {
        (Some(filesystem), _) => filesystem.clone(),
        (None, true) => fmt::data(l, data).into(),
        (None, false) => l.pick(["无法识别", "無法辨識", "Unrecognized"]).into(),
    }
}

/// One partition: what it holds, what can be done to it, and a swipe to do
/// what is chosen.
pub fn filesystem(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let Some(Ok(rows)) = &s.filesystems else { unreachable!("a partition's page opens from the list read") };
    let row = &rows[s.fs_chosen];
    let data = row.name == DATA_PARTITION;
    let facts = [
        (l.pick(["挂载点", "掛載點", "Mount point"]), row.mount_point.clone()),
        (l.pick(["文件系统", "檔案系統", "Filesystem"]), fs_held(l, row, &s.data)),
        (l.pick(["大小", "大小", "Size"]), fmt::bytes(row.size)),
    ];
    let y = widgets::info_card(&mut c, t, f, top, &facts);
    let y = widgets::section(&mut c, t, f, y, l.pick(ACTIONS));
    let chosen = |action: &FsAction| s.fs_action == *action;
    let remakes: Vec<String> = row.others.iter().map(|fs| tr!(l, "更换为 {fs}", "更換為 {fs}", "Change to {fs}")).collect();
    let made: Vec<String> = row.others.iter().map(|_| remade(row, s)).collect();
    let repair = Row::new(l.pick(["修复文件系统", "修復檔案系統", "Repair the filesystem"]))
        .subtitle(l.pick(["检查整个文件系统，并修复发现的错误", "檢查整個檔案系統，並修復發現的錯誤", "Checks the whole filesystem and fixes the errors found"]))
        .trail(Trail::Check(chosen(&FsAction::Repair)));
    let mut shown = vec![repair];
    let mut actions = vec![Action::ChooseFs(FsChoice::Repair)];
    for (k, fs) in row.others.iter().enumerate() {
        shown.push(Row::new(&remakes[k]).subtitle(&made[k]).trail(Trail::Check(chosen(&FsAction::Remake(fs.clone())))));
        actions.push(Action::ChooseFs(FsChoice::Remake(k)));
    }
    let list = widgets::list(&mut c, t, f, y, &shown);
    out.extend(hits(&list.rows, &actions));
    let mut y = list.bottom;
    if row.others.is_empty() {
        let note = l.pick(["暂不支持更换该分区的文件系统。", "尚不支援更換這個分割區的檔案系統。", "This partition's filesystem can't be changed."]);
        y = widgets::footnote(&mut c, t, f, y, note);
    }
    if data {
        let note = l.pick([
            "修复前将关闭 data 分区，完成后需在「解密」中重新打开。",
            "修復前將關閉 data 分割區，完成後需在「解密」中重新開啟。",
            "The data partition closes for the repair, and opens again from Decrypt once it's done.",
        ]);
        y = widgets::footnote(&mut c, t, f, y, note);
    }
    if !row.others.is_empty() {
        y = widgets::footnote(&mut c, t, f, y, l.pick(["更换后，分区中的内容无法恢复。", "更換後，分割區中的內容無法復原。", "Once changed, what the partition held can't be brought back."]));
    }
    let (label, danger) = confirm_label(Confirm::Filesystem, s);
    let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
    out.push(Hit { rect: track, action: Action::Confirm(Confirm::Filesystem) });
    Frame::new(t, fit(c, t, track.y + track.h), out, partition_title(l, &row.name), top)
}

/// The title of the page of a partition the filesystem page lists.
fn partition_title(l: Lang, name: &str) -> &'static str {
    l.pick(match name {
        DATA_PARTITION => DATA_PART,
        "metadata" => ["metadata 分区", "metadata 分割區", "metadata partition"],
        "cache" => ["cache 分区", "cache 分割區", "cache partition"],
        _ => ["分区", "分割區", "Partition"],
    })
}

/// What making `row` afresh as another filesystem erases: the data
/// partition goes as a factory reset goes, with /metadata and the cache
/// partition beside it.
fn remade(row: &FsRow, s: &State) -> String {
    match row.name == DATA_PARTITION {
        true => {
            let parts = s.lang.pick(match s.cache_partition {
                true => ["data、cache、metadata 分区", "data、cache、metadata 分割區", "the data, cache and metadata partitions"],
                false => ["data、metadata 分区", "data、metadata 分割區", "the data and metadata partitions"],
            });
            tr!(s.lang, "格式化 {parts}，清空本机的全部数据", "格式化 {parts}，清空本機的全部資料", "Formats {parts}, emptying all of this phone's data")
        }
        false => {
            let name = &row.name;
            tr!(s.lang, "格式化 {name} 分区，清空其中的全部内容", "格式化 {name} 分割區，清空其中的全部內容", "Formats the {name} partition, emptying all it holds")
        }
    }
}

/// Work on whole partitions: each partition and where it stands, what the
/// program said of the last, and once it has ended, how. It goes back to
/// the page that asked for it.
pub fn part_work(cx: &Ctx) -> Frame {
    use crate::app::{ItemEnd, ItemState, PartKind};
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let work = s.part_work.as_ref().expect("the page of partition work shows work");
    let mut c = long_page(cx);
    let (mut out, mut rows) = (Vec::new(), None);
    let top = t.m.content_top;
    let verb = Verb::of(&work.kind);
    let title = match &work.kind {
        PartKind::Repair => ["修复文件系统", "修復檔案系統", "Repair filesystem"],
        PartKind::Remake(_) => ["更换文件系统", "更換檔案系統", "Change filesystem"],
    };
    let failed = |state: &ItemState| matches!(state, ItemState::Ended(ItemEnd::Failed(_)));
    let short = work.items.iter().any(|(_, state)| failed(state));
    let heading = match (work.ended, short) {
        (false, _) => verb.going(l),
        (true, false) => verb.complete(l),
        (true, true) => verb.failed(l),
    };
    let mut y = widgets::section_first(&mut c, t, f, top, &heading);
    if !work.items.is_empty() {
        let states: Vec<String> = work
            .items
            .iter()
            .map(|(_, state)| match state {
                ItemState::Waiting if work.ended => verb.not_done(l),
                ItemState::Waiting => l.pick(WAITING_TURN).into(),
                ItemState::Working => verb.going(l),
                ItemState::Ended(end) => fmt::item_end(l, end, verb),
            })
            .collect();
        let shown: Vec<Row> = work.items.iter().zip(&states).map(|((name, _), state)| Row::new(name).trail(Trail::Text(state))).collect();
        y = widgets::list(&mut c, t, f, y, &shown).bottom;
    }
    let mut notes: Vec<String> = Vec::new();
    if !work.ended {
        notes.push(verb.hold_on(l));
    }
    for (name, state) in &work.items {
        if let ItemState::Ended(ItemEnd::Failed(Some(why))) = state {
            let failed = verb.failed_on(l, name);
            notes.push(tr!(l, "{failed}：{why}", "{failed}：{why}", "{failed}: {why}"));
        }
    }
    for note in &notes {
        y = widgets::footnote(&mut c, t, f, y, note);
    }
    if work.ended {
        let finish = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(l.pick(DONE)).trail(Trail::None)]);
        out.extend(hits(&finish.rows, &[Action::Back]));
        y = finish.bottom;
    }
    if !work.output.is_empty() {
        let below = widgets::section(&mut c, t, f, y, l.pick(["程序输出", "程式輸出", "Program output"]));
        rows = Some(Rows { edges: widgets::output_edges(&c, t, f, below, &work.output), action: None });
        y = below;
    }
    let back = work.ended;
    Frame { rows, back, ..Frame::new(t, fit(c, t, y), out, l.pick(title), top) }
}

const CHECKING: Text = ["正在检查更新", "正在檢查更新", "Checking for updates"];
const CHECK_FOR_UPDATES: Text = ["检查更新", "檢查更新", "Check for updates"];
/// What checking for an update needs first, while the phone has joined no
/// network that reaches the internet.
const WLAN_FIRST: Text = ["需先连接 WLAN", "需先連接 Wi-Fi", "Connect to Wi-Fi first"];
const DOWNLOADING: Text = ["正在下载", "正在下載", "Downloading"];
const CHECKING_PART: Text = ["正在校验已下载的部分", "正在驗證已下載的部分", "Verifying what was downloaded"];
const NOTES: Text = ["注意事项", "注意事項", "Notes"];

/// What a progress card says of a download, and the share of it done:
/// what an earlier download left being checked, or the rest coming at
/// `rate` bytes a second.
fn downloaded(l: Lang, progress: Progress, rate: u64) -> (&'static str, String, Option<f32>) {
    match progress {
        Progress::Checking { done, total } => (l.pick(CHECKING_PART), format!("{} / {}", fmt::file_size(done), fmt::file_size(total)), Some(share(done, total))),
        Progress::Downloading { done, total } => (
            l.pick(DOWNLOADING),
            format!("{} / {} · {}/s", fmt::file_size(done), fmt::file_size(total), fmt::file_size(rate)),
            Some(share(done, total)),
        ),
    }
}

/// GORP's own update: the build running now; GORP's newest release
/// on GitHub, and updating to it; then what to note before updating.
pub fn gorp_update(cx: &Ctx) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let mut out = Vec::new();
    let y = widgets::section_first(&mut c, t, f, top, l.pick(["本机", "本機", "This phone"]));
    let y = widgets::info_card(&mut c, t, f, y, &[(l.pick(["当前版本", "目前版本", "Current version"]), VERSION.to_string())]);
    let y = widgets::section(&mut c, t, f, y, l.pick(["在线更新", "線上更新", "Online update"]));
    let y = gorp_online(&mut c, cx, y, &mut out);
    let points = [
        l.pick([
            "新版本从 GitHub 下载，校验 SHA-256 后写入 recovery 分区，不会改动系统和用户数据。",
            "新版本從 GitHub 下載，驗證 SHA-256 後寫入 recovery 分割區，不會改動系統和使用者資料。",
            "The new version is downloaded from GitHub and goes into the recovery partition once its SHA-256 checks out. The system and user data are left as they are.",
        ]),
        l.pick([
            "本机只有一个 recovery 分区，新版本直接写入其中。",
            "本機只有一個 recovery 分割區，新版本直接寫入其中。",
            "This phone has one recovery partition, and the new version goes into it.",
        ]),
        l.pick(["更新完成后，重启到恢复模式即可使用新版本。", "更新完成後，重新啟動到復原模式即可使用新版本。", "Once updated, reboot to recovery to use the new version."]),
    ];
    let y = widgets::notes(&mut c, t, f, y + t.m.card_gap, l.pick(NOTES), &points);
    Frame::new(t, fit(c, t, y), out, l.pick(GORP_UPDATE), top)
}

/// Asking GitHub for GORP's newest release, then updating to it: its
/// build for the phone downloaded and written into the recovery partition,
/// how far that has come, and how it ended.
fn gorp_online(c: &mut Canvas, cx: &Ctx, y: f32, out: &mut Vec<Hit>) -> f32 {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let gap = t.m.card_gap;
    let newest = match &s.gorp_check {
        GorpCheck::Asking => return widgets::list(c, t, f, y, &[Row::new(l.pick(CHECKING)).trail(Trail::None)]).bottom,
        GorpCheck::Answered(n) => n,
        other => {
            let mut row = Row::new(l.pick(CHECK_FOR_UPDATES));
            if !s.online() {
                row = row.subtitle(l.pick(WLAN_FIRST));
            }
            let check = widgets::list(c, t, f, y, &[row]);
            out.extend(hits(&check.rows, &[Action::CheckGORP]));
            return match other {
                GorpCheck::Failed(why) => widgets::footnote(c, t, f, check.bottom, &fmt::unanswered(l, why)),
                _ => check.bottom,
            };
        }
    };
    let version = &newest.version;
    let (title, detail) = match (newest.newer, &newest.build) {
        (true, Some(build)) => {
            let size = fmt::file_size(build.size);
            (tr!(l, "新版本 {version}", "新版本 {version}", "New version {version}"), tr!(l, "安装包 {size}", "安裝包 {size}", "Package {size}"))
        }
        (true, None) => (
            tr!(l, "新版本 {version}", "新版本 {version}", "New version {version}"),
            l.pick(["没有本机的安装包", "沒有本機的安裝包", "No package for this phone"]).to_string(),
        ),
        (false, _) => (
            l.pick(["已是最新版本", "已是最新版本", "Up to date"]).to_string(),
            tr!(l, "最新发布的版本为 {version}", "最新發佈的版本為 {version}", "The newest release is {version}"),
        ),
    };
    let y = widgets::list(c, t, f, y, &[Row::new(&title).icon(GREEN, Icon::Install).subtitle(&detail).trail(Trail::None)]).bottom;
    // The day the release came out, and what it says of itself a line each,
    // so that whoever looks at the new version sees what it changes.
    let y = match &newest.published {
        Some(day) => widgets::footnote(c, t, f, y, &tr!(l, "发布于 {day}", "發佈於 {day}", "Published {day}")),
        None => y,
    };
    let notes = match l {
        Lang::Hans => &newest.notes.hans,
        Lang::Hant => &newest.notes.hant,
        Lang::En => &newest.notes.en,
    };
    // A language the release says nothing in reads the English it has.
    let notes = if notes.is_empty() { &newest.notes.en } else { notes };
    let y = if notes.is_empty() {
        y
    } else {
        let mut at = y;
        for line in notes {
            at = widgets::footnote(c, t, f, at, line);
        }
        at
    };
    if !newest.newer || newest.build.is_none() {
        // An answer stands until it is asked for again: GitHub may have a
        // newer release since, and the page offers the asking.
        let mut row = Row::new(l.pick(CHECK_FOR_UPDATES));
        if !s.online() {
            row = row.subtitle(l.pick(WLAN_FIRST));
        }
        let check = widgets::list(c, t, f, y + gap, &[row]);
        out.extend(hits(&check.rows, &[Action::CheckGORP]));
        return check.bottom;
    }
    match &s.gorp_job {
        Some(job) if job.outcome.is_none() => {
            let (heading, detail, share) = match job.stage {
                None => (l.pick(GETTING_READY), String::new(), None),
                Some(GorpStage::Download(p)) => downloaded(l, p, job.rate),
                Some(GorpStage::Write { done, total }) => {
                    let part = share(done, total);
                    let p = percent(part);
                    (l.pick(["正在写入 recovery 分区", "正在寫入 recovery 分割區", "Writing the recovery partition"]), tr!(l, "已完成 {p}%", "已完成 {p}%", "{p}% done"), Some(part))
                }
            };
            let y = widgets::progress_card(c, t, f, y + gap, heading, &detail, share);
            if matches!(job.stage, Some(GorpStage::Write { .. })) {
                return widgets::footnote(c, t, f, y, l.pick(["写入完成前，请不要关机。", "寫入完成前，請不要關機。", "Don't power off until it's written."]));
            }
            let stop = widgets::list(c, t, f, y + gap, &[Row::new(l.pick(if job.stopping { STOPPING } else { STOP })).trail(Trail::None)]);
            if !job.stopping {
                out.extend(hits(&stop.rows, &[Action::StopGorpUpdate]));
            }
            stop.bottom
        }
        Some(GorpJob { outcome: Some(GorpEnd::Updated), .. }) => {
            let detail = tr!(
                l,
                "已将 GORP {version} 刷入 recovery 分区。",
                "已將 GORP {version} 刷入 recovery 分割區。",
                "GORP {version} is in the recovery partition."
            );
            let y = widgets::list(c, t, f, y + gap, &[standing(l.pick(["更新成功", "更新成功", "Updated"]), GREEN, Icon::Install, &detail)]).bottom;
            let restart = widgets::list(c, t, f, y + gap, &[Row::new(l.pick(["重启到恢复模式", "重新啟動到復原模式", "Reboot to recovery"])).icon(ORANGE, Icon::Power)]);
            out.extend(hits(&restart.rows, &[Action::RebootTo(Target::Recovery)]));
            restart.bottom
        }
        job => {
            let mut y = y;
            match job.as_ref().and_then(|j| j.outcome.as_ref()) {
                Some(GorpEnd::Stopped) => y = widgets::footnote(c, t, f, y, l.pick(["已停止下载。", "已停止下載。", "Download stopped."])),
                Some(GorpEnd::Download(why)) => y = widgets::footnote(c, t, f, y, &fmt::gorp_download_failure(l, why)),
                Some(GorpEnd::NotWritten(why)) => {
                    y = widgets::footnote(c, t, f, y, l.pick(["更新失败，未写入任何内容。", "更新失敗，未寫入任何內容。", "Couldn't update. Nothing was written."]));
                    y = widgets::footnote(c, t, f, y, why);
                }
                Some(GorpEnd::WriteFailed(why)) => {
                    let warning = l.pick([
                        "recovery 分区仅写入了部分内容，重启到恢复模式可能无法进入 GORP。请重新更新，完成后再重启。",
                        "recovery 分割區僅寫入了部分內容，重新啟動到復原模式可能無法進入 GORP。請重新更新，完成後再重新啟動。",
                        "The recovery partition was only partly written, so rebooting to recovery may not start GORP. Update again, and reboot once it's done.",
                    ]);
                    y = widgets::footnote(c, t, f, y, warning);
                    y = widgets::footnote(c, t, f, y, why);
                }
                Some(GorpEnd::Updated) => unreachable!("an update that went in shows how it did"),
                None => {}
            }
            let mut row = Row::new(l.pick(["下载并更新", "下載並更新", "Download and update"]));
            if !s.online() {
                row = row.subtitle(l.pick(WLAN_FIRST));
            }
            let update = widgets::list(c, t, f, y + gap, &[row]);
            out.extend(hits(&update.rows, &[Action::UpdateGORP]));
            update.bottom
        }
    }
}

/// The WLAN switch; then the network chosen and how joining it goes, and
/// the networks in range, strongest first.
pub fn wlan(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let w = s.wlan.as_ref().expect("the WLAN page shows on a phone whose WLAN is brought up");
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let on = !matches!(w.power, Power::Off | Power::Failed(_));
    let switch = widgets::list(&mut c, t, f, top, &[Row::new(l.pick(WLAN)).trail(Trail::Switch(on))]);
    out.extend(hits(&switch.rows, &[Action::Toggle(Switch::Wlan)]));
    let mut y = switch.bottom;
    match &w.power {
        Power::Off => {
            let note = l.pick([
                "开启后，可连接 WLAN 下载系统更新和 GORP 新版本。",
                "開啟後，可連接 Wi-Fi 下載系統更新和 GORP 新版本。",
                "When on, system updates and new versions of GORP can download over Wi-Fi.",
            ]);
            y = widgets::footnote(&mut c, t, f, y, note)
        }
        Power::Failed(why) => y = widgets::footnote(&mut c, t, f, y, &tr!(l, "无法开启 WLAN：{why}", "無法開啟 Wi-Fi：{why}", "Couldn't turn on Wi-Fi: {why}")),
        Power::Starting => y = widgets::footnote(&mut c, t, f, y, l.pick(["正在开启 WLAN", "正在開啟 Wi-Fi", "Turning on Wi-Fi"])),
        Power::On => {
            let locked = |s: Security| !matches!(s, Security::Open | Security::Owe);
            // The network chosen stands out in the accent, as the stock
            // page shows the one it is on.
            if let Some(j) = &w.joined {
                let found = w.networks.iter().find(|n| n.ssid == j.ssid);
                let (signal, bands) = match (&j.stage, found) {
                    (Joining::Connected(link), found) => (Some(link.signal), found.map_or(Bands::of(link.frequency), |n| n.bands)),
                    (_, Some(n)) => (Some(n.signal), n.bands),
                    (_, None) => (None, Bands::default()),
                };
                let tag = fmt::band_tag(bands);
                let mut row = Row::new(&j.name).fan(signal.map_or(0, fmt::signal_level)).subtitle(fmt::joining(l, &j.stage));
                row = row.trail(Trail::Network { locked: locked(j.security) });
                if let Some(tag) = &tag {
                    row = row.tag(tag);
                }
                let joined = widgets::list_toned(&mut c, t, f, y + t.m.card_gap, &[row], &Tone::lit(t));
                out.extend(hits(&joined.rows, &[Action::OpenJoined]));
                out.push(Hit { rect: widgets::round_button(t, joined.rows[0]), action: Action::OpenJoined });
                y = joined.bottom;
                if let Joining::Connected(link) = &j.stage
                    && let Some(note) = link.reach.as_ref().and_then(|r| fmt::reach(l, r))
                {
                    y = widgets::footnote(&mut c, t, f, y, &note);
                }
            }
            let others: Vec<(usize, &Network)> =
                w.networks.iter().enumerate().filter(|(_, n)| w.joined.as_ref().is_none_or(|j| j.ssid != n.ssid)).collect();
            let nearby = l.pick(["选取附近的 WLAN", "選擇附近的 Wi-Fi 網路", "Choose a nearby network"]);
            let (below, rescan) = widgets::section_action(&mut c, t, f, y, nearby, l.pick(["刷新", "重新整理", "Refresh"]));
            out.push(Hit { rect: rescan, action: Action::Rescan });
            y = below;
            if others.is_empty() {
                let looking = l.pick(["正在搜索附近的 WLAN", "正在搜尋附近的 Wi-Fi 網路", "Looking for nearby networks"]);
                y = widgets::footnote(&mut c, t, f, y - t.m.dp(10.0), looking) + t.m.card_gap;
            }
            let tags: Vec<Option<String>> = others.iter().map(|(_, n)| fmt::band_tag(n.bands)).collect();
            let mut rows: Vec<Row> = others
                .iter()
                .zip(&tags)
                .map(|((_, n), tag)| {
                    let row = Row::new(&n.name).fan(fmt::signal_level(n.signal)).trail(Trail::Network { locked: locked(n.security) });
                    match tag {
                        Some(tag) => row.tag(tag),
                        None => row,
                    }
                })
                .collect();
            // The list ends with adding a network by hand, as the stock one
            // does.
            rows.push(Row::new(l.pick(ADD_NETWORK)).tint(t.pal.accent).trail(Trail::None));
            let list = widgets::list(&mut c, t, f, y, &rows);
            let mut picks: Vec<Action> = others.iter().map(|(k, _)| Action::JoinNetwork(*k)).collect();
            picks.push(Action::AddNetwork);
            out.extend(hits(&list.rows, &picks));
            // The round buttons come after the rows they sit on, and a touch
            // finds the last control under it.
            for (rect, (k, _)) in list.rows.iter().zip(&others) {
                out.push(Hit { rect: widgets::round_button(t, *rect), action: Action::NetworkDetails(*k) });
            }
            y = list.bottom;
        }
    }
    Frame::new(t, fit(c, t, y), out, l.pick(WLAN), top)
}

const ADD_NETWORK: Text = ["添加网络", "新增網路", "Add network"];
const SHOW_PASSWORD: Text = ["显示密码", "顯示密碼", "Show password"];
const CONNECT_KEY: Text = ["连接", "連線", "Connect"];
const SECURITY: Text = ["安全性", "安全性", "Security"];

/// The password of the network chosen: its name, what is typed, a switch
/// to show it, and the keyboard.
pub fn wlan_password(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let network = s.joining.as_ref().expect("the password page is for a network");
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let y = widgets::section_first(&mut c, t, f, top, &network.name);
    let shown = if s.show_password { s.password.clone() } else { "•".repeat(s.password.chars().count()) };
    let (y, caret) = widgets::text_field(&mut c, t, f, y, &shown);
    let show = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(l.pick(SHOW_PASSWORD)).trail(Trail::Switch(s.show_password))]);
    out.extend(hits(&show.rows, &[Action::Toggle(Switch::ShowPassword)]));
    keyboard_hits(&mut c, t, f, s, l.pick(CONNECT_KEY), &mut out);
    Frame { caret: Some(caret), ..Frame::new(t, c, out, l.pick(["输入密码", "輸入密碼", "Enter password"]), top) }
}

/// A network added by hand: its name, how it is protected, its password
/// where it takes one with the switch that shows it, and the keyboard,
/// which types into the field touched. The protections open over the page
/// from their row, which alone then answers a touch.
pub fn wlan_add(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let m = &t.m;
    let a = s.adding.as_ref().expect("the page adds a network");
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = m.content_top;
    let field = |y: f32| Rect::new(m.margin, y, m.w as f32 - m.margin * 2.0, m.dp(56.0));
    let y = widgets::section_first(&mut c, t, f, top, l.pick(["网络名称", "網路名稱", "Network name"]));
    let (below, mut caret) = widgets::text_field(&mut c, t, f, y, &a.name);
    out.push(Hit { rect: field(y), action: Action::TypeInto(Field::Name) });
    // Held down while its list is open, as the stock row stays.
    let tone = if a.choosing { Tone::page(&t.pressed()) } else { Tone::page(t) };
    let protection = [Row::new(l.pick(SECURITY)).trail(Trail::Choice(fmt::security(l, a.security)))];
    let security = widgets::list_toned(&mut c, t, f, below + m.card_gap, &protection, &tone);
    out.extend(hits(&security.rows, &[Action::ChooseSecurity]));
    if a.security.password() {
        let y = widgets::section(&mut c, t, f, security.bottom, l.pick(["密码", "密碼", "Password"]));
        let shown = if s.show_password { s.password.clone() } else { "•".repeat(s.password.chars().count()) };
        let (below, typed) = widgets::text_field(&mut c, t, f, y, &shown);
        out.push(Hit { rect: field(y), action: Action::TypeInto(Field::Password) });
        if a.field == Field::Password {
            caret = typed;
        }
        let show = widgets::list(&mut c, t, f, below + m.card_gap, &[Row::new(l.pick(SHOW_PASSWORD)).trail(Trail::Switch(s.show_password))]);
        out.extend(hits(&show.rows, &[Action::Toggle(Switch::ShowPassword)]));
    }
    keyboard_hits(&mut c, t, f, s, l.pick(CONNECT_KEY), &mut out);
    if !a.choosing {
        return Frame { caret: Some(caret), ..Frame::new(t, c, out, l.pick(ADD_NETWORK), top) };
    }
    // A touch anywhere off the list closes it.
    out.clear();
    out.push(Hit { rect: Rect::new(0.0, 0.0, m.w as f32, m.h as f32), action: Action::CloseChoices });
    let names = ADDABLE.map(|p| fmt::security(l, p));
    let chosen = ADDABLE.iter().position(|&p| p == a.security);
    let held = ADDABLE.iter().position(|&p| s.held == Some(Action::PickSecurity(p)));
    let list = widgets::choices(&mut c, t, f, security.rows[0], &names, chosen, held);
    out.extend(hits(&list, &ADDABLE.map(Action::PickSecurity)));
    Frame::new(t, c, out, l.pick(ADD_NETWORK), top)
}

/// A network's details, in the stock page's grid: for the one chosen, how
/// joining it goes and what it gave, and forgetting it; for any other, how
/// strong and how protected it is.
pub fn wlan_network(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let network = s.details.as_ref().expect("the details page is of a network");
    let joined = s.wlan.as_ref().and_then(|w| w.joined.as_ref()).filter(|j| j.ssid == network.ssid);
    let y = widgets::section_first(&mut c, t, f, top, &network.name);
    let detail = |icon, title, value: String| Detail { icon, title, value };
    let security = detail(Outline::Shield, l.pick(SECURITY), fmt::security(l, network.security).to_string());
    let signal = l.pick(["信号强度", "訊號強度", "Signal strength"]);
    let title = l.pick(["网络详情", "網路詳細資料", "Network details"]);
    let Some(j) = joined else {
        let items = [
            detail(Outline::Wifi, l.pick(["频段", "頻段", "Bands"]), fmt::bands(l, network.bands)),
            detail(Outline::Signal, signal, fmt::signal(l, network.signal).to_string()),
            security,
        ];
        let y = widgets::detail_grid(&mut c, t, f, y, &items);
        return Frame::new(t, fit(c, t, y), out, title, top);
    };
    let mut items = vec![detail(Outline::Info, l.pick(["状态信息", "狀態資訊", "Status"]), fmt::joining(l, &j.stage).to_string())];
    match &j.stage {
        Joining::Connected(link) => {
            if let Some(n) = link.generation {
                items.push(detail(Outline::Wifi, l.pick(["技术标准", "技術標準", "Wi-Fi standard"]), fmt::generation(l, n)));
            }
            if let Some(speed) = link.speed {
                items.push(detail(Outline::Speed, l.pick(["连接速度", "連線速度", "Link speed"]), format!("{speed} Mbps")));
            }
            items.push(detail(Outline::Signal, signal, fmt::signal(l, link.signal).to_string()));
            items.push(security);
            items.push(detail(Outline::Address, l.pick(["IP 地址", "IP 位址", "IP address"]), link.address.to_string()));
            items.push(detail(Outline::Mask, l.pick(["子网掩码", "子網路遮罩", "Subnet mask"]), link.mask.to_string()));
            if let Some(router) = link.router {
                items.push(detail(Outline::Router, l.pick(["路由器", "路由器", "Router"]), router.to_string()));
            }
        }
        _ => {
            items.push(detail(Outline::Signal, signal, fmt::signal(l, network.signal).to_string()));
            items.push(security);
        }
    }
    let y = widgets::detail_grid(&mut c, t, f, y, &items);
    let forget = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(l.pick(["删除网络", "刪除網路", "Forget network"])).tint(t.pal.danger).trail(Trail::None)]);
    out.extend(hits(&forget.rows, &[Action::LeaveNetwork]));
    Frame::new(t, fit(c, t, forget.bottom), out, title, top)
}

/// The file manager, every entry of the folder shown, folders first.
pub fn files(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    // An entry picked to copy or move goes to the folder shown, from the
    // bar held at the bottom.
    let dock = s.clip.as_ref().map(|clip| {
        let go = l.pick(match clip.op {
            FileOp::Copy => ["复制到此处", "複製到這裡", "Copy here"],
            FileOp::Move => ["移动到此处", "移動到這裡", "Move here"],
        });
        let (canvas, rects) = widgets::dock_bar(t, f, files::page(t), &[l.pick(CANCEL), go]);
        Dock { canvas, hits: hits(&rects, &[Action::Unpick, Action::Paste]), over: false }
    });
    let button = Some((widgets::Glyph::Terminal, Action::TerminalHere));
    let root = l.pick(["根目录", "根目錄", "Root"]);
    Frame { dock, button, ..listing(cx, &s.files, root, None, l.pick(["暂无文件", "沒有檔案", "No files"]), Action::OpenEntry, l.pick(FILES)) }
}

const CANCEL: Text = ["取消", "取消", "Cancel"];

/// A place's folders and the files in them that can be installed, to
/// choose one. A USB drive's page waits for one to be plugged in, and the
/// drive's files show as soon as it is; an SD card's waits for one in the
/// slot the same way.
pub fn choose(cx: &Ctx, place: Place) -> Frame {
    let (s, l) = (cx.state, cx.state.lang);
    let unreadable;
    let absent = match (place, s.place_drive(place)) {
        (Place::UsbDrive, None) => Some((
            l.pick(["未连接 U 盘", "未連接 USB 隨身碟", "No USB drive"]),
            l.pick(["通过 OTG 连接 U 盘后，将在此显示其中的文件。", "透過 OTG 連接 USB 隨身碟後，將在此顯示其中的檔案。", "Connect a USB drive through OTG to see its files here."]),
        )),
        (Place::UsbDrive, Some(Drive::Unreadable(why))) => {
            unreadable = tr!(l, "请使用 FAT32 或 exFAT 格式的 U 盘。{why}", "請使用 FAT32 或 exFAT 格式的 USB 隨身碟。{why}", "Use a USB drive formatted as FAT32 or exFAT. {why}");
            Some((l.pick(USB_DRIVE_UNREADABLE), unreadable.as_str()))
        }
        (Place::SdCard, None) => Some((
            l.pick(["未插入 SD 卡", "未插入 SD 卡", "No SD card"]),
            l.pick(["插入 SD 卡后，将在此显示其中的文件。", "插入 SD 卡後，將在此顯示其中的檔案。", "Insert an SD card to see its files here."]),
        )),
        (Place::SdCard, Some(Drive::Unreadable(why))) => {
            unreadable = tr!(l, "请使用 FAT32 或 exFAT 格式的 SD 卡。{why}", "請使用 FAT32 或 exFAT 格式的 SD 卡。{why}", "Use an SD card formatted as FAT32 or exFAT. {why}");
            Some((l.pick(SD_CARD_UNREADABLE), unreadable.as_str()))
        }
        _ => None,
    };
    let empty = l.pick(["暂无可安装的文件", "沒有可安裝的檔案", "Nothing here to install"]);
    listing(cx, s.folder(Screen::Choose(place)), place_name(l, place), absent, empty, Action::ChooseEntry, l.pick(["选择文件", "選擇檔案", "Choose a file"]))
}

/// A folder laid out as the stock file manager lays one out: the path as
/// capsules from `top`, held under the bar once scrolled there, then the
/// entries in one list on the plain page, each row drawn as it scrolls into
/// view and touched for `action`. In place of the list, `absent` says why
/// nothing of the folder can be shown, and `empty` that it holds nothing.
fn listing(
    cx: &Ctx,
    folder: &Folder,
    top: &str,
    absent: Option<(&str, &str)>,
    empty: &str,
    action: fn(usize) -> Action,
    title: &'static str,
) -> Frame {
    let (t, f) = (cx.t, cx.f);
    let bg = files::page(t);
    let mut c = sheet(cx, t.m.h, bg);
    let rows = match (absent, &folder.entries) {
        (Some((note, why)), _) => {
            files::note(&mut c, t, f, note, Some(why));
            None
        }
        (None, Err(why)) => {
            files::note(&mut c, t, f, cx.state.lang.pick(["无法读取该文件夹", "無法讀取這個資料夾", "This folder can't be read"]), Some(why));
            None
        }
        (None, Ok(entries)) if entries.is_empty() => {
            files::note(&mut c, t, f, empty, None);
            None
        }
        (None, Ok(entries)) => Some(files::rows(t, f, entries, action)),
    };
    let pinned = Some(files::strip(t, f, top, &folder.path));
    Frame { bg, rows, pinned, ..Frame::new(t, c, Vec::new(), title, t.m.dp(files::STRIP_TOP_DP)) }
}

/// Row `i` of the page's long list over the whole of `c`, sized for it,
/// drawn as the row comes into view.
pub fn row(screen: Screen, cx: &Ctx, i: usize, c: &mut Canvas) {
    match screen {
        Screen::Files | Screen::Choose(_) => {
            let folder = cx.state.folder(screen);
            let entries = folder.entries.as_ref().expect("a folder listed draws its rows");
            files::row(c, cx.t, cx.f, cx.state.lang, &entries[i], folder.listed, cx.state.time_zone);
        }
        Screen::Installing => widgets::output_row(c, cx.t, cx.f, &cx.state.script_output, i),
        Screen::PartWork => {
            let work = cx.state.part_work.as_ref().expect("the page of partition work shows work");
            widgets::output_row(c, cx.t, cx.f, &work.output, i)
        }
        other => unreachable!("{other:?} draws no list row by row"),
    }
}

/// One entry of a folder, a file or a folder: what it is, and what can be
/// done with it. Deleting asks first, with a swipe.
pub fn file_info(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let e = s.file.as_ref().expect("the file page shows an entry");
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let folder = matches!(e.kind, FileKind::Folder { .. });
    let mut facts = vec![
        (l.pick(NAME), e.name.clone()),
        (l.pick(["位置", "位置", "Location"]), Path::new(&s.files.path).join(&e.name).to_string_lossy().into_owned()),
    ];
    let holds = l.pick(["内容", "內容", "Holds"]);
    match &e.kind {
        FileKind::Link { target, .. } => facts.push((l.pick(["指向", "指向", "Points to"]), target.clone())),
        FileKind::Folder { items: Some(n) } => {
            let items = match (l, n) {
                (Lang::En, 1) => "1 item".to_string(),
                (_, n) => tr!(l, "{n} 项", "{n} 項", "{n} items"),
            };
            facts.push((holds, items))
        }
        FileKind::Folder { items: None } => facts.push((holds, l.pick(UNREADABLE).to_string())),
        FileKind::File | FileKind::Special => {
            let (size, bytes) = (fmt::file_size(e.size), e.size);
            facts.push((l.pick(["大小", "大小", "Size"]), tr!(l, "{size}（{bytes} 字节）", "{size}（{bytes} 位元組）", "{size} ({bytes} bytes)")))
        }
    }
    facts.push((l.pick(["修改时间", "修改時間", "Modified"]), fmt::datetime(l, e.modified, s.time_zone)));
    let (mode, uid, gid) = (fmt::mode(e.mode), e.uid, e.gid);
    facts.push((l.pick(PERMISSIONS), tr!(l, "{mode}，所有者 {uid}，用户组 {gid}", "{mode}，擁有者 {uid}，群組 {gid}", "{mode}, owner {uid}, group {gid}")));
    let y = widgets::info_card(&mut c, t, f, top, &facts);
    let mut rows = Vec::new();
    let mut acts = Vec::new();
    // Images are flashed; packages and zips that install themselves are
    // installed.
    if installs(e) {
        let image = Path::new(&e.name).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("img"));
        rows.push(Row::new(l.pick(if image { ["刷入", "刷入", "Flash"] } else { ["安装", "安裝", "Install"] })));
        acts.push(Action::InstallEntry);
    }
    if e.kind == FileKind::File {
        rows.push(Row::new(l.pick(["编辑", "編輯", "Edit"])));
        acts.push(Action::EditEntry);
    }
    rows.extend([Row::new(l.pick(["复制", "複製", "Copy"])), Row::new(l.pick(["移动", "移動", "Move"])), Row::new(l.pick(RENAME))]);
    acts.extend([Action::PickEntry(FileOp::Copy), Action::PickEntry(FileOp::Move), Action::RenameEntry]);
    // A link's own permissions mean nothing; its target is changed where
    // it is.
    if !matches!(e.kind, FileKind::Link { .. }) {
        rows.push(Row::new(l.pick(CHANGE_PERMISSIONS)));
        acts.push(Action::OpenPermissions);
    }
    rows.push(Row::new(l.pick(["删除", "刪除", "Delete"])).tint(t.pal.danger).trail(Trail::None));
    acts.push(Action::AskDelete);
    let actions = widgets::list(&mut c, t, f, y + t.m.card_gap, &rows);
    let mut out = hits(&actions.rows, &acts);
    let mut bottom = actions.bottom;
    if s.asking_delete {
        let name = &e.name;
        let what = match folder {
            true => tr!(
                l,
                "删除\"{name}\"及其中的全部内容？删除后无法恢复。",
                "刪除「{name}」及其中的全部內容？刪除後無法復原。",
                "Delete “{name}” and everything in it? It can't be brought back."
            ),
            false => tr!(l, "删除\"{name}\"？删除后无法恢复。", "刪除「{name}」？刪除後無法復原。", "Delete “{name}”? It can't be brought back."),
        };
        let y = widgets::footnote(&mut c, t, f, actions.bottom, &what);
        let (label, danger) = confirm_label(Confirm::DeleteEntry, cx.state);
        let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
        out.push(Hit { rect: track, action: Action::Confirm(Confirm::DeleteEntry) });
        bottom = track.y + track.h;
    }
    let title = l.pick(if folder { ["文件夹信息", "資料夾資訊", "Folder info"] } else { ["文件信息", "檔案資訊", "File info"] });
    Frame::new(t, fit(c, t, bottom), out, title, top)
}

const NAME: Text = ["名称", "名稱", "Name"];
const PERMISSIONS: Text = ["权限", "權限", "Permissions"];
const CHANGE_PERMISSIONS: Text = ["修改权限", "修改權限", "Change permissions"];
const RENAME: Text = ["重命名", "重新命名", "Rename"];

/// The permission bits of the entry the file page shows, a switch each that
/// takes effect at once: reading, writing and running for its owner, its
/// group and everyone else, then the set-ID and sticky bits.
pub fn permissions(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let e = s.file.as_ref().expect("the permissions page shows an entry");
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let mode = e.mode & 0o7777;
    let bits = fmt::mode(e.mode);
    let facts = [(l.pick(NAME), e.name.clone()), (l.pick(PERMISSIONS), tr!(l, "{bits}，{mode:04o}", "{bits}，{mode:04o}", "{bits}, {mode:04o}"))];
    let mut y = widgets::info_card(&mut c, t, f, top, &facts);
    let mut out = Vec::new();
    let classes = [(["所有者", "擁有者", "Owner"], 6), (["用户组", "群組", "Group"], 3), (["其他用户", "其他使用者", "Others"], 0)];
    let (read, write, run) = (l.pick(["读取", "讀取", "Read"]), l.pick(["写入", "寫入", "Write"]), l.pick(["执行", "執行", "Execute"]));
    let groups = classes.map(|(title, shift)| (l.pick(title), [(read, 4 << shift), (write, 2 << shift), (run, 1 << shift)]));
    let special = (l.pick(["特殊权限", "特殊權限", "Special"]), [("SUID", 0o4000), ("SGID", 0o2000), (l.pick(["粘滞位", "黏滯位", "Sticky"]), 0o1000)]);
    for (title, bits) in groups.into_iter().chain([special]) {
        y = widgets::section(&mut c, t, f, y, title);
        let rows = bits.map(|(name, bit)| Row::new(name).trail(Trail::Switch(mode & bit != 0)));
        let list = widgets::list(&mut c, t, f, y, &rows);
        out.extend(hits(&list.rows, &bits.map(|(_, bit)| Action::ModeBit(bit))));
        y = list.bottom;
    }
    Frame::new(t, fit(c, t, y), out, l.pick(CHANGE_PERMISSIONS), top)
}

/// A new name for the entry the file page shows, typed on the keyboard.
pub fn rename(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let (y, caret) = widgets::text_field(&mut c, t, f, top, &s.new_name);
    widgets::footnote(&mut c, t, f, y, l.pick(["名称不能包含\"/\"。点击「完成」保存。", "名稱不能包含「/」。點選「完成」儲存。", "A name can't hold “/”. Tap Done to save it."]));
    keyboard_hits(&mut c, t, f, s, l.pick(DONE), &mut out);
    Frame { caret: Some(caret), ..Frame::new(t, c, out, l.pick(RENAME), top) }
}

/// The folder an entry goes to already holds its name: what to do.
pub fn clash(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let (clip, into, _) = s.clash.as_ref().expect("the clash page shows a clash");
    let name = Path::new(&clip.path).file_name().map_or_else(|| clip.path.clone(), |n| n.to_string_lossy().into_owned());
    let verb = l.pick(match clip.op {
        FileOp::Copy => ["复制", "複製", "copy"],
        FileOp::Move => ["移动", "移動", "move"],
    });
    let mut c = page(cx);
    let top = t.m.content_top;
    let there = tr!(l, "\"{into}\"中已有同名的\"{name}\"。", "「{into}」中已有同名的「{name}」。", "“{into}” already holds an entry named “{name}”.");
    let y = widgets::paragraph(&mut c, t, f, top, &there);
    let skip = tr!(l, "保留已有的同名项，不{verb}该项", "保留已有的同名項目，不{verb}這個項目", "Keeps the entry there, and doesn't {verb} this one");
    let choices = widgets::list(&mut c, t, f, y + t.m.dp(12.0), &[
        Row::new(l.pick(["替换", "取代", "Replace"])).subtitle(l.pick(["覆盖已有的同名项", "覆寫已有的同名項目", "Writes over the entry there"])),
        Row::new(l.pick(["跳过", "略過", "Skip"])).subtitle(&skip),
        Row::new(l.pick(["保留两者", "保留兩者", "Keep both"])).subtitle(l.pick(["自动为该项重新命名", "自動為這個項目重新命名", "Gives this one a new name"])),
    ]);
    let out = hits(&choices.rows, &[
        Action::Resolve(ClashChoice::Replace),
        Action::Resolve(ClashChoice::Skip),
        Action::Resolve(ClashChoice::KeepBoth),
    ]);
    Frame::new(t, c, out, l.pick(["名称已存在", "名稱已存在", "Name taken"]), top)
}

/// How work on files is told of: the Chinese verb its sentences build on,
/// in simplified and in traditional characters, then English's own words
/// for what is done and for doing it; the page's titles while it goes on
/// and once it ended short; and what stopping it may have left.
struct FileWords {
    verb: [&'static str; 2],
    done: &'static str,
    base: &'static str,
    titles: (Text, Text),
    stopped: Text,
}

fn file_words(task: &FileTask) -> FileWords {
    match task {
        FileTask::Copy { .. } => FileWords {
            verb: ["复制", "複製"],
            done: "copied",
            base: "copy",
            titles: (["正在复制", "正在複製", "Copying"], ["复制未完成", "複製未完成", "Copy incomplete"]),
            stopped: ["已停止，部分内容可能已复制到目标文件夹。", "已停止，部分內容可能已複製到目標資料夾。", "Stopped. Part of it may have been copied into the folder."],
        },
        FileTask::Move { .. } => FileWords {
            verb: ["移动", "移動"],
            done: "moved",
            base: "move",
            titles: (["正在移动", "正在移動", "Moving"], ["移动未完成", "移動未完成", "Move incomplete"]),
            stopped: ["已停止，部分内容可能已移动到目标文件夹。", "已停止，部分內容可能已移動到目標資料夾。", "Stopped. Part of it may have been moved into the folder."],
        },
        FileTask::Delete { .. } => FileWords {
            verb: ["删除", "刪除"],
            done: "deleted",
            base: "delete",
            titles: (["正在删除", "正在刪除", "Deleting"], ["删除未完成", "刪除未完成", "Delete incomplete"]),
            stopped: ["已停止，部分内容可能已删除。", "已停止，部分內容可能已刪除。", "Stopped. Part of it may have been deleted."],
        },
    }
}

/// Copying, moving or deleting: how far it has come and a way to stop it,
/// then, if it did not finish, why.
pub fn file_job(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let job = s.job.as_ref().expect("the job page shows work on files");
    let path = match &job.task {
        FileTask::Copy { path, .. } | FileTask::Move { path, .. } | FileTask::Delete { path } => path,
    };
    let words = file_words(&job.task);
    let ([hans, hant], done_en, base) = (words.verb, words.done, words.base);
    let name = Path::new(path).file_name().map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned());
    let share = |(done, total): (u64, u64)| if total == 0 { 0.0 } else { done as f32 / total as f32 };
    // The bar stays while the work measures, so that the button under it
    // does not move. Deleting, and copying entries that hold no bytes, is
    // counted in entries.
    let (detail, done) = match (job.progress, &job.task) {
        (None, _) => (l.pick(GETTING_READY).to_string(), 0.0),
        (Some((bytes, _)), FileTask::Copy { .. } | FileTask::Move { .. }) if bytes.1 > 0 => {
            let (did, total) = (fmt::file_size(bytes.0), fmt::file_size(bytes.1));
            (tr!(l, "已{hans} {did}，共 {total}", "已{hant} {did}，共 {total}", "{did} of {total} {done_en}"), share(bytes))
        }
        (Some((_, entries)), _) => {
            let (did, total) = entries;
            (tr!(l, "已{hans} {did} 项，共 {total} 项", "已{hant} {did} 項，共 {total} 項", "{did} of {total} items {done_en}"), share(entries))
        }
    };
    let mut c = page(cx);
    let top = t.m.content_top;
    let y = widgets::progress_card(&mut c, t, f, top, &name, &detail, Some(done));
    let mut out = Vec::new();
    match &job.outcome {
        None => {
            let label = l.pick(if job.stopping { STOPPING } else { STOP });
            let stop = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(label).trail(Trail::None)]);
            if !job.stopping {
                out.extend(hits(&stop.rows, &[Action::StopJob]));
            }
        }
        Some(end) => {
            let why = match end {
                JobEnd::Stopped => l.pick(words.stopped).to_string(),
                JobEnd::Failed(why) => tr!(l, "{hans}失败：{why}", "{hant}失敗：{why}", "Couldn't {base} it: {why}"),
                JobEnd::Done => unreachable!("work done leaves its page"),
            };
            let y = widgets::footnote(&mut c, t, f, y, &why);
            let finish = widgets::list(&mut c, t, f, y + t.m.card_gap, &[Row::new(l.pick(DONE)).trail(Trail::None)]);
            out.extend(hits(&finish.rows, &[Action::Back]));
        }
    }
    let title = l.pick(if job.outcome.is_none() { words.titles.0 } else { words.titles.1 });
    Frame { back: job.outcome.is_some(), ..Frame::new(t, c, out, title, top) }
}

/// A shell on a terminal: the screen it writes, the keys a phone keyboard
/// lacks, and the keyboard, every key of which goes to the shell.
pub fn terminal(cx: &Ctx) -> Frame {
    let (t, f, s) = (cx.t, cx.f, cx.state);
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    keyboard_hits(&mut c, t, f, s, s.lang.pick(["回车", "Enter", "Enter"]), &mut out);
    let l = term::layout(t, f, top);
    term::draw(&mut c, t, f, &l, cx.term);
    let held = cx.term.is_some_and(|term| term.ctrl);
    let keys = term::keys(&mut c, t, f, &l, &term::TERM_KEYS, held);
    out.extend(keys.into_iter().map(|(rect, key)| Hit { rect, action: Action::TermKey(key) }));
    Frame { scrollback: Some((l.card, l.pitch)), ..Frame::new(t, c, out, s.lang.pick(TERMINAL), top) }
}

/// A text file being edited: where it is, its lines wrapped on a card, the
/// keys a phone keyboard lacks for moving the cursor, and the keyboard.
/// Once it is changed, the round button saves it.
pub fn editor(cx: &Ctx) -> Frame {
    let (t, f, s) = (cx.t, cx.f, cx.state);
    let ed = s.editor.as_ref().expect("the editor page shows a file");
    let mut c = page(cx);
    let mut out = Vec::new();
    keyboard_hits(&mut c, t, f, s, s.lang.pick(["换行", "換行", "Return"]), &mut out);
    editor::caption(&mut c, t, f, &ed.path);
    let l = editor::layout(t, f);
    let caret = editor::draw(&mut c, t, f, &l, ed);
    let keys = term::keys(&mut c, t, f, &l, &editor::EDITOR_KEYS, false);
    out.extend(keys.into_iter().map(|(rect, key)| Hit { rect, action: Action::TermKey(key) }));
    let button = ed.changed.then_some((widgets::Glyph::Done, Action::SaveText));
    Frame { scrollback: Some((l.card, l.pitch)), caret, button, ..Frame::new(t, c, out, s.lang.pick(["编辑", "編輯", "Edit"]), t.m.content_top) }
}

/// The languages the pages speak, each named in itself, to speak another.
/// The lock screen's picture: the one worn, as tall as the page holds it,
/// and the entry that goes to the five to choose from.
pub fn wallpaper(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let m = &t.m;
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = m.content_top;
    // The picture stands in the panel's own shape, as it does on the lock
    // screen, and as tall as the room under the bar gives it.
    let room = m.h as f32 - top - m.dp(150.0);
    let (tall, wide) = (room.min(m.dp(430.0)), room.min(m.dp(430.0)) * m.w as f32 / m.h as f32);
    let rect = Rect::new((m.w as f32 - wide) / 2.0, top, wide, tall);
    crate::wallpaper::draw(s.wallpaper as usize, &mut c, rect, m.dp(18.0));
    let y = rect.y + rect.h + m.card_gap;
    let list = widgets::list(&mut c, t, f, y, &[Row::new(l.pick(["更换壁纸", "更換桌布", "Change wallpaper"]))]);
    out.extend(hits(&list.rows, &[Action::Open(Screen::WallpaperPick)]));
    Frame::new(t, fit(c, t, list.bottom), out, l.pick(["锁屏壁纸", "鎖屏桌布", "Lock screen wallpaper"]), top)
}

/// The five pictures the package carries, the one worn ringed in the blue
/// the pages mark their choices with.
pub fn wallpaper_pick(cx: &Ctx) -> Frame {
    let (t, s, l) = (cx.t, cx.state, cx.state.lang);
    let m = &t.m;
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = m.content_top;
    let (side, gap) = (m.margin, m.dp(12.0));
    let cols = 3usize;
    let cell = (m.w as f32 - side * 2.0 - gap * (cols as f32 - 1.0)) / cols as f32;
    let tall = cell * m.h as f32 / m.w as f32;
    for k in 0..crate::wallpaper::COUNT {
        let (col, row) = (k % cols, k / cols);
        let rect = Rect::new(side + (cell + gap) * col as f32, top + (tall + gap) * row as f32, cell, tall);
        crate::wallpaper::draw(k, &mut c, rect, m.dp(14.0));
        if k == s.wallpaper as usize {
            let (grow, ring) = (m.dp(3.0), m.dp(2.5));
            c.stroke_round_rect(rect.x - grow, rect.y - grow, rect.w + grow * 2.0, rect.h + grow * 2.0, m.dp(17.0), ring, t.pal.accent);
        }
        out.push(Hit { rect, action: Action::Wallpaper(k as u8) });
    }
    let rows = crate::wallpaper::COUNT.div_ceil(cols);
    Frame::new(t, fit(c, t, top + (tall + gap) * rows as f32), out, l.pick(["更换壁纸", "更換桌布", "Change wallpaper"]), top)
}

pub fn language(cx: &Ctx) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let mut c = page(cx);
    let top = t.m.content_top;
    let rows: Vec<Row> = Lang::ALL.iter().map(|&k| Row::new(k.name()).trail(Trail::Check(k == l))).collect();
    let list = widgets::list(&mut c, t, f, top, &rows);
    let out = hits(&list.rows, &Lang::ALL.map(Action::Language));
    Frame::new(t, c, out, l.pick(LANGUAGE), top)
}

/// The time zone the status bar's clock and the times on the pages keep.
/// Setting the date by hand: the year, the month and the day, each on its
/// own card, the one it stands at ticked.
pub fn set_date(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let m = &t.m;
    let (y, mo, d, _, _) = s.clock_parts;
    let mut out = Vec::new();
    let years: Vec<String> = YEARS.map(|k| k.to_string()).collect();
    let rows: Vec<Row> = years.iter().zip(YEARS).map(|(k, v)| Row::new(k.as_str()).trail(Trail::Check(v == y))).collect();
    let list = widgets::list(&mut c, t, f, m.content_top, &rows);
    out.extend(hits(&list.rows, &YEARS.map(Action::SetYear).collect::<Vec<_>>()));
    let months: Vec<String> = (1..=12i8).map(|k| k.to_string()).collect();
    let rows: Vec<Row> = months.iter().zip(1..=12i8).map(|(k, v)| Row::new(k.as_str()).trail(Trail::Check(v == mo))).collect();
    let list = widgets::list(&mut c, t, f, list.bottom + m.card_gap, &rows);
    out.extend(hits(&list.rows, &(1..=12i8).map(Action::SetMonth).collect::<Vec<_>>()));
    let days: Vec<String> = (1..=31i8).map(|k| k.to_string()).collect();
    let rows: Vec<Row> = days.iter().zip(1..=31i8).map(|(k, v)| Row::new(k.as_str()).trail(Trail::Check(v == d))).collect();
    let list = widgets::list(&mut c, t, f, list.bottom + m.card_gap, &rows);
    out.extend(hits(&list.rows, &(1..=31i8).map(Action::SetDay).collect::<Vec<_>>()));
    Frame::new(t, fit(c, t, list.bottom), out, l.pick(SET_DATE), m.content_top)
}

/// Setting the time by hand: the hour and the minute, the one it stands at
/// ticked.
pub fn set_time(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let m = &t.m;
    let (_, _, _, h, mi) = s.clock_parts;
    let mut out = Vec::new();
    let hours: Vec<String> = (0..24i8).map(|k| format!("{k:02}")).collect();
    let rows: Vec<Row> = hours.iter().zip(0..24i8).map(|(k, v)| Row::new(k.as_str()).trail(Trail::Check(v == h))).collect();
    let list = widgets::list(&mut c, t, f, m.content_top, &rows);
    out.extend(hits(&list.rows, &(0..24i8).map(Action::SetHour).collect::<Vec<_>>()));
    let minutes: Vec<String> = (0..60i8).map(|k| format!("{k:02}")).collect();
    let rows: Vec<Row> = minutes.iter().zip(0..60i8).map(|(k, v)| Row::new(k.as_str()).trail(Trail::Check(v == mi))).collect();
    let list = widgets::list(&mut c, t, f, list.bottom + m.card_gap, &rows);
    out.extend(hits(&list.rows, &(0..60i8).map(Action::SetMinute).collect::<Vec<_>>()));
    Frame::new(t, fit(c, t, list.bottom), out, l.pick(SET_TIME), m.content_top)
}

/// The date and the time: the zone the pages keep and whether the clock's
/// hours run over twenty-four or over twelve, with the time as it stands
/// under the card, told the way the switch says.
pub fn date_time(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let m = &t.m;
    let top = m.content_top;
    // The stock page's own rows: the time as the phone keeps it by itself,
    // and the same by hand under it, grey while it keeps it by itself;
    // then the zone in a card of its own; then how the clock tells its
    // hours, the time as it stands under them.
    let mut out = Vec::new();
    let grey = s.auto_time.then_some(t.pal.subtitle);
    let mut told = vec![
        Row::new(l.pick(AUTO_DATE_TIME)).trail(Trail::Switch(s.auto_time)),
        Row::new(l.pick(SET_DATE)).subtitle(s.date.as_str()),
        Row::new(l.pick(SET_TIME)).subtitle(s.now.as_str()),
    ];
    if let Some(grey) = grey {
        told[1].tint = Some(grey);
        told[2].tint = Some(grey);
    }
    let first = widgets::list(&mut c, t, f, top, &told);
    out.extend(hits(&first.rows[..1], &[Action::Toggle(Switch::AutoTime)]));
    if !s.auto_time {
        out.extend(hits(&first.rows[1..], &[Action::Open(Screen::SetDate), Action::Open(Screen::SetTime)]));
    }
    let zones = widgets::list(&mut c, t, f, first.bottom + m.card_gap, &[Row::new(l.pick(SET_TIME_ZONE)).subtitle(l.pick(TIME_ZONES[s.time_zone].0))]);
    out.extend(hits(&zones.rows, &[Action::Open(Screen::TimeZone)]));
    let hours = widgets::list(&mut c, t, f, zones.bottom + m.card_gap, &[
        Row::new(l.pick(HOUR24)).subtitle(s.now.as_str()).trail(Trail::Switch(s.hour24)),
    ]);
    out.extend(hits(&hours.rows, &[Action::Toggle(Switch::Hour24)]));
    Frame::new(t, fit(c, t, hours.bottom), out, l.pick(DATE_TIME), top)
}
pub fn time_zone(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let rows: Vec<Row> = TIME_ZONES
        .iter()
        .enumerate()
        .map(|(k, &(name, cities, _))| Row::new(l.pick(name)).subtitle(l.pick(cities)).trail(Trail::Check(k == s.time_zone)))
        .collect();
    let list = widgets::list(&mut c, t, f, top, &rows);
    let picks: Vec<Action> = (0..TIME_ZONES.len()).map(Action::TimeZone).collect();
    let out = hits(&list.rows, &picks);
    let note = l.pick(["状态栏和各页面中的时间按所选时区显示。", "狀態列和各頁面中的時間按所選時區顯示。", "The status bar and the pages tell times in the zone chosen."]);
    let bottom = widgets::footnote(&mut c, t, f, list.bottom, note);
    Frame::new(t, fit(c, t, bottom), out, l.pick(TIME_ZONE), top)
}

/// Saving the logs, as a bug report asks for them.
pub fn logs(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let y = widgets::section_first(&mut c, t, f, top, l.pick(["日志内容", "記錄內容", "Logs"]));
    let parts = widgets::list(&mut c, t, f, y, &[
        Row::new(l.pick(["Recovery 日志", "Recovery 記錄", "Recovery log"]))
            .subtitle(l.pick(["界面、安装和挂载的记录", "介面、安裝和掛載的記錄", "What the pages, installs and mounts did"]))
            .trail(Trail::Check(s.logs[0])),
        Row::new(l.pick(["内核日志", "核心記錄", "Kernel log"]))
            .subtitle(l.pick(["本次开机以来的内核消息", "本次開機以來的核心訊息", "The kernel's messages since this start"]))
            .trail(Trail::Check(s.logs[1])),
    ]);
    out.extend(hits(&parts.rows, &[Action::LogPart(0), Action::LogPart(1)]));
    let y = widgets::section(&mut c, t, f, parts.bottom, l.pick(["保存到", "儲存到", "Save to"]));
    let storage = l.pick(match cx.state.data.storage_open() {
        true => ["GORP/logs 文件夹", "GORP/logs 資料夾", "The GORP/logs folder"],
        false => DECRYPT_NEEDED,
    });
    let places = widgets::list(&mut c, t, f, y, &[
        Row::new(l.pick(["临时文件夹", "暫存資料夾", "Temporary folder"]))
            .subtitle(l.pick(["/gorp/run/logs，可通过 adb pull 导出到电脑", "/gorp/run/logs，可透過 adb pull 匯出到電腦", "/gorp/run/logs, which adb pull copies to a computer"]))
            .trail(Trail::Check(s.logs_to == 0)),
        Row::new(place_name(l, Place::Storage)).subtitle(storage).trail(Trail::Check(s.logs_to == 1)),
    ]);
    out.extend(hits(&places.rows, &[Action::LogsTo(0), Action::LogsTo(1)]));
    let note = l.pick([
        "每次导出保存在以导出时间命名的文件夹中。重启后将清空临时文件夹。",
        "每次匯出儲存在以匯出時間命名的資料夾中。重新啟動後將清空暫存資料夾。",
        "Each export goes in a folder named by when it was made. A reboot empties the temporary folder.",
    ]);
    let y = widgets::footnote(&mut c, t, f, places.bottom, note);
    let export = widgets::button(&mut c, t, f, y + t.m.dp(24.0), l.pick(["导出", "匯出", "Export"]));
    out.push(Hit { rect: export, action: Action::ExportLogs });
    Frame::new(t, c, out, l.pick(LOGS), top)
}

/// GORP's licence, in Chinese, ahead of the words the licence gives for
/// a program's notice; English reads those words alone.
const LICENSE_TERMS: Text = ["许可证", "授權條款", "License"];

/// GORP's own licence.
pub fn license(cx: &Ctx) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let tone = Tone::page(t);
    let terms = l.pick([
        "GNU 通用公共许可证第 3 版或更新的版本（GPL-3.0-or-later）",
        "GNU 通用公眾授權條款第 3 版或更新的版本（GPL-3.0-or-later）",
        "GNU General Public License, version 3 or later (GPL-3.0-or-later)",
    ]);
    let rows = widgets::list_toned(
        &mut c,
        t,
        f,
        top,
        &[
            Row::new(l.pick(LICENSE_ROW)).subtitle(terms),
            Row::new(l.pick(FONTS)).subtitle(FACES),
            Row::new(l.pick(ABOUT_GORP_ROW)).subtitle("Galaxy Oneui Recovery Project"),
        ],
        &tone,
    );
    out.extend(hits(
        &rows.rows,
        &[Action::Open(Screen::LicenseText), Action::Open(Screen::FontLicense), Action::Open(Screen::AboutGorp)],
    ));
    Frame::new(t, fit(c, t, rows.bottom), out, l.pick(LICENSE), top)
}

/// What GORP is, what it was made from and what it does, in the words the
/// introduction page carries.
pub fn about_gorp(cx: &Ctx) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let terms = l.pick([
        "GNU 通用公共许可证第 3 版或更新的版本（GPL-3.0-or-later）",
        "GNU 通用公眾授權條款第 3 版或更新的版本（GPL-3.0-or-later）",
        "GNU General Public License, version 3 or later (GPL-3.0-or-later)",
    ]);
    let y = widgets::info_card(&mut c, t, f, top, &[
        (l.pick(["名称", "名稱", "Name"]), "GORP".into()),
        (
            l.pick(["全称", "全名", "Full name"]),
            l.pick([
                "Galaxy Oneui Recovery Project\n（Galaxy One UI 恢复模式计划）",
                "Galaxy Oneui Recovery Project\n（Galaxy One UI 復原模式計畫）",
                "Galaxy Oneui Recovery Project",
            ])
            .into(),
        ),
        (l.pick(["开发者", "開發者", "Developer"]), MAINTAINER_NAME.into()),
        (l.pick(["源代码", "原始碼", "Source"]), "github.com/yanzihan/gorp-recovery".into()),
        (l.pick(LICENSE_TERMS), terms.to_string()),
    ]);
    let bottom = widgets::paragraph(&mut c, t, f, y, l.pick(GORP_INTRO));
    Frame::new(t, fit(c, t, bottom), Vec::new(), l.pick(ABOUT_GORP_ROW), top)
}

const ABOUT_GORP_ROW: Text = ["关于GORP", "關於GORP", "About GORP"];

/// The introduction, in four paragraphs: what GORP is, where it comes
/// from, what it does, and the terms and the risk it comes with.
const GORP_INTRO: Text = [GORP_INTRO_HANS, GORP_INTRO_HANT, GORP_INTRO_EN];

const GORP_INTRO_HANS: &str = "\
GORP 是 Galaxy Oneui Recovery Project 的缩写，意为「Galaxy One UI 恢复模式计划」。它是一个为三星 Galaxy 手机编写的开源恢复模式（Recovery），也是这套恢复模式自己的名字。与大多数建立在 TWRP 主题之上的第三方恢复模式不同，GORP 的界面完全由程序自己绘制：页面、卡片、开关、滑条、日历与时间滚轮、锁屏、状态栏，全部按照 One UI 9 的实测尺寸、颜色与动效做出，因此看起来与手机里的系统设置几乎没有分别。

GORP 基于 Kirk Lin 的 Skyward 项目改写而来。Skyward 是一个用 Rust 从头编写的安卓恢复模式，面向小米与 Redmi 手机（如 Xiaomi 13 Ultra、Xiaomi 17 Ultra、REDMI K60 Pro），以 GNU 通用公共许可证第 3 版或更新版本（GPL-3.0-or-later）发布，支持双系统、解密、安装与在线更新、备份恢复、MTP、adb 与 fastbootd。GORP 沿用的正是这套恢复模式骨架——解密（FBE）、安装 ZIP 与镜像、OTA 与在线更新、备份与恢复、文件管理、终端、WLAN 连接——把机型支持整个换成三星 Galaxy 的 A-only 机型，摘掉了双系统和小米相关的部分，并把整套界面按 One UI 9 重做，按 Galaxy S21 Ultra（p3q）、Galaxy Z Flip4（b4q）与 Galaxy S20+（y2q）逐项适配。目前只做这三款；后续会继续适配更多三星骁龙（Snapdragon）机型。

在功能上，GORP 可以解密并挂载已加密的 userdata，直接用电脑推入的镜像刷写 boot、recovery、dtbo、super 内的逻辑分区与整包 super；可以安装第三方 ROM 的 OTA 包，也可以在写入前备份分区；可以浏览、复制、移动、删除手机与 U 盘上的文件，运行 shell 命令，连接 WLAN 下载更新，并在「关于手机」里检查与安装 GORP 自己的新版本。所有页面都支持触摸与实体按键两种操作。

GORP 是自由软件：你可以按照 GPL-3.0-or-later 的条款使用、修改和再发布它，但它不提供任何担保。它是个人开发的项目，与三星电子没有任何关系；刷写固件与恢复模式有使手机无法开机的风险，请确认自己了解每一步在做什么，并自行承担后果。";

const GORP_INTRO_HANT: &str = "\
GORP 是 Galaxy Oneui Recovery Project 的縮寫，意為「Galaxy One UI 復原模式計畫」。它是一個為三星 Galaxy 手機撰寫的開放原始碼復原模式（Recovery），也是這套復原模式自己的名字。與大多數建立在 TWRP 主題之上的第三方復原模式不同，GORP 的介面完全由程式自己繪製：頁面、卡片、開關、滑桿、日曆與時間滾輪、鎖定螢幕、狀態列，全部按照 One UI 9 的實測尺寸、顏色與動效做出，因此看起來與手機裡的系統設定幾乎沒有分別。

GORP 基於 Kirk Lin 的 Skyward 專案改寫而來。Skyward 是一個用 Rust 從頭撰寫的 Android 復原模式，面向小米與 Redmi 手機（如 Xiaomi 13 Ultra、Xiaomi 17 Ultra、REDMI K60 Pro），以 GNU 通用公眾授權條款第 3 版或更新版本（GPL-3.0-or-later）發佈，支援雙系統、解密、安裝與線上更新、備份還原、MTP、adb 與 fastbootd。GORP 沿用的正是這套復原模式骨架——解密（FBE）、安裝 ZIP 與映像檔、OTA 與線上更新、備份與還原、檔案管理、終端機、WLAN 連線——把機型支援整個換成三星 Galaxy 的 A-only 機型，移除雙系統與小米相關的部分，並把整套介面按 One UI 9 重做，按 Galaxy S21 Ultra（p3q）、Galaxy Z Flip4（b4q）與 Galaxy S20+（y2q）逐項調整。目前只做這三款；後續會繼續支援更多三星驍龍（Snapdragon）機型。

在功能上，GORP 可以解密並掛載已加密的 userdata，直接用電腦推入的映像檔刷寫 boot、recovery、dtbo、super 內的邏輯分割區與整包 super；可以安裝第三方 ROM 的 OTA 包，也可以在寫入前備份分割區；可以瀏覽、複製、移動、刪除手機與 U 盤上的檔案，執行 shell 指令，連線 WLAN 下載更新，並在「關於手機」裡檢查與安裝 GORP 自己的新版本。所有頁面都支援觸控與實體按鍵兩種操作。

GORP 是自由軟體：你可以按照 GPL-3.0-or-later 的條款使用、修改和再散布它，但它不提供任何擔保。它是個人開發的專案，與三星電子沒有任何關係；刷寫韌體與復原模式有使手機無法開機的風險，請確認自己了解每一步在做什麼，並自行承擔後果。";

const GORP_INTRO_EN: &str = "\
GORP stands for Galaxy Oneui Recovery Project. It is an open-source recovery for Samsung Galaxy phones, and the name this recovery goes by. Unlike most third-party recoveries, which are built on TWRP themes, GORP draws its whole interface itself: pages, cards, switches, sliders, the calendar and time wheels, the lock screen and the status bar are all laid out at the sizes, colours and motions measured from One UI 9, so that they look almost the same as the phone's own Settings.

GORP is a rewrite of Kirk Lin's Skyward, an Android recovery written from scratch in Rust for Xiaomi and Redmi phones — the Xiaomi 13 Ultra, the Xiaomi 17 Ultra and the REDMI K60 Pro among them — and released under the GNU General Public License, version 3 or later, with dual boot, decryption, installing and online updates, backup and restore, MTP, adb and fastbootd. GORP takes that recovery backbone — decryption (FBE), installing ZIPs and images, OTA and online updates, backup and restore, file management, the terminal, WLAN — retargets it to Samsung Galaxy A-only models, leaves out dual boot and the Xiaomi parts, and lays the whole interface out again after One UI 9, model by model, for the Galaxy S21 Ultra (p3q), the Galaxy Z Flip4 (b4q) and the Galaxy S20+ (y2q). Those three are what GORP covers today; more Samsung Snapdragon models are to follow.

In use, GORP can decrypt and mount an encrypted userdata, and flash boot, recovery, dtbo, the logical partitions inside super or a whole super image straight from one pushed over the cable. It installs third-party OTA packages, can back a partition up before it is written, browses, copies, moves and deletes files on the phone and on a USB drive, runs shell commands, joins WLAN networks to download updates, and checks for and installs GORP's own new releases from About phone. Every page works by touch and by the hardware keys alike.

GORP is free software: you may use, change and pass it on under the terms of the GPL-3.0-or-later, and it comes with no warranty. It is an individual project with no connection to Samsung Electronics; flashing firmware and recoveries can leave a phone unable to start, so make sure you understand each step and accept the risk.";

/// The terms the recovery is licensed under, in full.
pub fn license_text(cx: &Ctx) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let bottom = match l {
        Lang::En => widgets::paragraph(&mut c, t, f, top, LICENSE_ORIGINAL),
        _ => {
            let notice = if l == Lang::Hans { LICENSE_NOTICE[0] } else { LICENSE_NOTICE[1] };
            let y = widgets::paragraph(&mut c, t, f, top, notice);
            widgets::paragraph(&mut c, t, f, y + t.m.dp(12.0), LICENSE_ORIGINAL)
        }
    };
    Frame::new(t, fit(c, t, bottom), Vec::new(), l.pick(LICENSE), top)
}

const LICENSE_NOTICE: [&str; 2] = [
    "本恢复模式按 GNU 通用公共许可证第 3 版或更新版本发布，源代码在 github.com/yanzihan/gorp-recovery。",
    "本復原模式按 GNU 通用公眾授權條款第 3 版或更新版本發佈，原始碼在 github.com/yanzihan/gorp-recovery。",
];

const LICENSE_ORIGINAL: &str = "Skyward\nCopyright (C) 2026 Kirk Lin\n\n\
This program is free software: you can redistribute it and/or modify it under\n\
the terms of the GNU General Public License as published by the Free Software\n\
Foundation, either version 3 of the License, or (at your option) any later\n\
version.\n\n\
This program is distributed in the hope that it will be useful, but WITHOUT ANY\n\
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A\n\
PARTICULAR PURPOSE.  See the GNU General Public License for more details.\n\n\
You should have received a copy of the GNU General Public License along with\n\
this program.  If not, see <https://www.gnu.org/licenses/>.\n";

/// The UI typefaces' licences, which name the copyright holders on their
/// first lines; the image carries the same files beside the fonts.
const UI_LICENSE: &str = include_str!("../../../resources/fonts/Inter-OFL.txt");
const UI_CJK_LICENSE: &str = include_str!("../../../resources/fonts/NotoSansSC-OFL.txt");

/// The monospaced typeface's licence, which names the copyright holders on
/// its first lines; the image carries the same file beside the font.
const MONO_LICENSE: &str = include_str!("../../../resources/fonts/KirkMono-OFL.txt");

/// The typefaces, as they name themselves, and the terms each is used under.
pub fn font_license(cx: &Ctx) -> Frame {
    let (t, f, l) = (cx.t, cx.f, cx.state.lang);
    let mut c = long_page(cx);
    let top = t.m.content_top;
    let (typeface, version, copyright) = (l.pick(["字体", "字型", "Typeface"]), l.pick(["版本", "版本", "Version"]), l.pick(["版权", "版權", "Copyright"]));
    let y = widgets::section_first(&mut c, t, f, top, l.pick(["界面文字", "介面文字", "Interface text"]));
    let holders: Vec<&str> = UI_LICENSE
        .lines()
        .chain(UI_CJK_LICENSE.lines())
        .take_while(|l| l.starts_with("Copyright") || l.starts_with("This Font Software"))
        .filter(|l| l.starts_with("Copyright"))
        .collect();
    let y = widgets::info_card(&mut c, t, f, y, &[
        (typeface, format!("{}（{}, {}）", f.info.family, l.pick(["西文与数字", "西文與數字", "Latin and digits"]), f.cjk_info.family)),
        (version, format!("{} / {}", f.info.version, f.cjk_info.version)),
        (copyright, holders.join("\n")),
        (l.pick(LICENSE_TERMS), l.pick(["SIL 开源字体许可证 1.1 版（OFL-1.1）", "SIL 開放字型授權條款 1.1 版（OFL-1.1）", "SIL Open Font License, version 1.1 (OFL-1.1)"]).to_string()),
    ]);
    let interface = l.pick([
        "界面文字的西文、数字与符号使用 Inter 字体，中文使用 Noto Sans SC 字体；两者都依据 SIL 开源字体许可证 1.1 版（OFL-1.1）免费使用，可自由使用、修改和再发布，但不允许单独出售字体，字体文件未经修改。\n\n许可证全文位于 /gorp/Inter-OFL.txt 与 /gorp/NotoSansSC-OFL.txt，也可在 openfontlicense.org 查看。",
        "介面文字的西文、數字與符號使用 Inter 字型，中文使用 Noto Sans SC 字型；兩者都依據 SIL 開放字型授權條款 1.1 版（OFL-1.1）免費使用，可自由使用、修改和再散布，但不允許單獨出售字型，字型檔案未經修改。\n\n授權條款全文位於 /gorp/Inter-OFL.txt 與 /gorp/NotoSansSC-OFL.txt，也可在 openfontlicense.org 查看。",
        "The interface text is set in Inter for Latin letters, digits and marks, and in Noto Sans SC for Chinese; both are used free of charge under the SIL Open Font License, version 1.1, which lets them be used, changed and passed on freely, but not sold on their own. The font files are unchanged.\n\nThe licences in full are at /gorp/Inter-OFL.txt and /gorp/NotoSansSC-OFL.txt, and on openfontlicense.org.",
    ]);
    let y = widgets::paragraph(&mut c, t, f, y + t.m.dp(4.0), interface);
    let y = widgets::section(&mut c, t, f, y, l.pick(["终端文字", "終端機文字", "Terminal text"]));
    let holders: Vec<&str> = MONO_LICENSE.lines().take_while(|l| l.starts_with("Copyright")).collect();
    let y = widgets::info_card(&mut c, t, f, y, &[
        (typeface, f.mono_info.family.clone()),
        (version, f.mono_info.version.clone()),
        (copyright, holders.join("\n")),
        (l.pick(LICENSE_TERMS), l.pick(["SIL 开源字体许可证 1.1 版（OFL-1.1）", "SIL 開放字型授權條款 1.1 版（OFL-1.1）", "SIL Open Font License, version 1.1 (OFL-1.1)"]).to_string()),
    ]);
    let mono = l.pick([
        "终端文字使用 Kirk Mono 等宽字体。该许可证允许自由使用、修改和再发布字体，但不允许单独出售字体。\n\n许可证全文位于 /gorp/KirkMono-OFL.txt，也可在 openfontlicense.org 查看。",
        "終端機文字使用 Kirk Mono 等寬字型。這份授權條款允許自由使用、修改和再散布字型，但不允許單獨出售字型。\n\n授權條款全文位於 /gorp/KirkMono-OFL.txt，也可在 openfontlicense.org 查看。",
        "The terminal text is set in the monospaced Kirk Mono. Its license lets the font be used, changed and passed on freely, but not sold on its own.\n\nThe license in full is at /gorp/KirkMono-OFL.txt, and on openfontlicense.org.",
    ]);
    let bottom = widgets::paragraph(&mut c, t, f, y + t.m.dp(4.0), mono);
    Frame::new(t, fit(c, t, bottom), Vec::new(), l.pick(FONTS), top)
}

/// The phone's own fastbootd serving the computer: whether it runs, how far
/// the computer has the port, and where to go from here, chosen with the
/// keys and lit where they are.
pub fn fastboot(cx: &Ctx) -> Frame {
    let (t, f, s, i, l) = (cx.t, cx.f, cx.state, cx.info, cx.state.lang);
    let mut c = page(cx);
    let top = t.m.content_top;
    let running = l.pick(if s.fastboot.running { ["正在运行", "正在執行", "Running"] } else { ["未运行", "未執行", "Not running"] });
    let link = l.pick(match s.fastboot.link {
        UsbLink::Connected => ["已连接电脑", "已連接電腦", "Computer connected"],
        UsbLink::Connecting => ["正在连接", "正在連線", "Connecting"],
        UsbLink::Unplugged => ["未连接电脑", "未連接電腦", "No computer"],
    });
    let facts = vec![
        Row::new("fastbootd").trail(Trail::Text(running)),
        Row::new("USB").trail(Trail::Text(link)),
        Row::new(l.pick(["设备代号", "裝置代號", "Codename"])).trail(Trail::Text(&i.codename)),
    ];
    let y = widgets::section_first(&mut c, t, f, top, l.pick(["状态", "狀態", "Status"]));
    let state = widgets::list(&mut c, t, f, y, &facts);
    let note = l.pick([
        "你可以在电脑上使用 fastboot 命令刷写分区，包括 super 中的逻辑分区。",
        "你可以在電腦上使用 fastboot 指令刷寫分割區，包括 super 中的邏輯分割區。",
        "fastboot commands on the computer can flash partitions, the logical ones in super among them.",
    ]);
    let y = widgets::footnote(&mut c, t, f, state.bottom, note);
    let y = widgets::section(&mut c, t, f, y, l.pick(["退出 fastboot", "結束 fastboot", "Leave fastboot"]));
    let rows: Vec<Row> = FASTBOOT_CHOICES.iter().map(|&(title, _)| Row::new(l.pick(title)).trail(Trail::None)).collect();
    let choices = widgets::list(&mut c, t, f, y, &rows);
    let actions: Vec<Action> = FASTBOOT_CHOICES.iter().map(|&(_, action)| action).collect();
    let out = hits(&choices.rows, &actions);
    widgets::footnote(&mut c, t, f, choices.bottom, l.pick(["按音量键选择，按电源键确认。", "按音量鍵選擇，按電源鍵確認。", "Choose with the volume keys, and press the power key to confirm."]));
    Frame { back: false, ..Frame::new(t, c, out, "Fastboot", top) }
}

/// Where to go once what the system asked for has stopped or cannot be
/// done, in the order the pages list them.
const AFTERWARDS: [(Text, Action); 3] = [
    (["重启到系统", "重新啟動到系統", "Reboot to system"], Action::RebootTo(Target::System)),
    (["进入恢复模式", "進入復原模式", "Enter recovery"], Action::Dismiss),
    (["关机", "關機", "Power off"], Action::RebootTo(Target::PowerOff)),
];

/// What work the system asked for says while it goes on of how the phone
/// leaves once it is done.
const POWERS_OFF_WHEN_DONE: Text = ["完成后将自动关机。", "完成後將自動關機。", "Powers off on its own once done."];
const REBOOTS_WHEN_DONE: Text = ["完成后将自动重启。", "完成後將自動重新啟動。", "Reboots on its own once done."];

/// The list of [`AFTERWARDS`] at `y`, and where it ends. Work the user
/// chose in the recovery goes back to its home page, rather than into it.
fn afterwards(c: &mut Canvas, t: &Theme, f: &Fonts, l: Lang, y: f32, asked: bool, out: &mut Vec<Hit>) -> f32 {
    let rows: Vec<Row> = AFTERWARDS
        .iter()
        .map(|&(title, action)| Row::new(l.pick(if action == Action::Dismiss && !asked { ["返回主页", "返回主頁", "Back to home"] } else { title })).trail(Trail::None))
        .collect();
    let choices = widgets::list(c, t, f, y, &rows);
    out.extend(hits(&choices.rows, &AFTERWARDS.map(|(_, action)| action)));
    choices.bottom
}

/// Erasing: each part and how far it has come, and once erasing has
/// stopped, why. What the system asked for leaves on its own once it is
/// done, and offers where to go only if it stops; what the user chose
/// offers where to go once it ends either way.
pub fn erase(cx: &Ctx) -> Frame {
    use std::cmp::Ordering;
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let e = &s.erase;
    let mut c = long_page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let failed = matches!(e.outcome, Some(Err(_)));
    // Only a part that went wrong was under way; whatever else stopped
    // erasing stopped it before any part began.
    let begun = !failed || matches!(e.outcome, Some(Err(EraseStop::Failed(..))));
    let wiped = ["已清除", "已清除", "Wiped"];
    let heading = l.pick(match &e.outcome {
        None => WIPING,
        Some(Ok(())) => wiped,
        Some(Err(_)) => WIPE_INCOMPLETE,
    });
    let mut y = widgets::section_first(&mut c, t, f, top, heading);
    if !e.parts.is_empty() {
        let states: Vec<String> = (0..e.parts.len())
            .map(|k| match (k.cmp(&e.done), failed) {
                (Ordering::Less, _) => l.pick(wiped).into(),
                (Ordering::Equal, false) => match e.progress {
                    Some((done, total)) if total > 0 => format!("{} {}%", l.pick(WIPING), percent(share(done, total))),
                    _ => l.pick(WIPING).into(),
                },
                (Ordering::Equal, true) if begun => l.pick(["未完成", "未完成", "Unfinished"]).into(),
                (Ordering::Greater, false) => l.pick(WAITING_TURN).into(),
                (Ordering::Equal | Ordering::Greater, true) => l.pick(["未清除", "未清除", "Not wiped"]).into(),
            })
            .collect();
        let rows: Vec<Row> = e.parts.iter().zip(&states).map(|(&part, state)| Row::new(fmt::part(l, part)).trail(Trail::Text(state))).collect();
        y = widgets::list(&mut c, t, f, y, &rows).bottom;
    }
    let notes: Vec<String> = match (&e.outcome, e.asked, e.reset) {
        (Some(Err(stop)), _, _) => {
            let (what, detail) = fmt::erase_stop(l, stop);
            std::iter::once(what).chain(detail).collect()
        }
        (_, true, true) => {
            let leaving = match s.asked.shutdown_after {
                true => ["本机的全部数据将被清除，完成后将自动关机。", "本機的全部資料將被清除，完成後將自動關機。", "All of this phone's data is being wiped, and it powers off on its own once done."],
                false => ["本机的全部数据将被清除，完成后将自动重启。", "本機的全部資料將被清除，完成後將自動重新啟動。", "All of this phone's data is being wiped, and it reboots on its own once done."],
            };
            vec![l.pick(leaving).into()]
        }
        (_, true, false) => vec![l.pick(if s.asked.shutdown_after { POWERS_OFF_WHEN_DONE } else { REBOOTS_WHEN_DONE }).into()],
        (None, false, _) => vec![l.pick(KEEP_POWER).into()],
        (Some(Ok(())), false, true) => {
            vec![l.pick(["下次开机时将重新创建 data 分区，启动时间较长。", "下次開機時將重新建立 data 分割區，啟動時間較長。", "The data partition is made anew at the next start, which then takes longer."]).into()]
        }
        (Some(Ok(())), false, false) => Vec::new(),
    };
    for note in &notes {
        y = widgets::footnote(&mut c, t, f, y, note);
    }
    if let (true, Some(reason)) = (e.asked, &s.asked.reason) {
        y = widgets::info_card(&mut c, t, f, y + t.m.dp(12.0), &[(l.pick(REASON), reason.clone())]);
    }
    if failed || (!e.asked && e.outcome.is_some()) {
        let below = widgets::section(&mut c, t, f, y, l.pick(ACTIONS));
        y = afterwards(&mut c, t, f, l, below, e.asked, &mut out);
    }
    let title = l.pick(match (e.reset, e.asked) {
        (true, _) => FACTORY_RESET,
        (false, true) => ["清除缓存", "清除快取", "Wipe cache"],
        (false, false) => ["清除数据", "清除資料", "Wipe data"],
    });
    Frame { back: false, ..Frame::new(t, fit(c, t, y), out, title, top) }
}

const FACTORY_RESET: Text = ["恢复出厂设置", "恢復原廠設定", "Factory reset"];

/// The system could not start Android and asks whether to erase all user
/// data: start it again, look around the recovery first, or erase.
pub fn cant_start(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let what = l.pick([
        "无法启动系统，本机数据可能已损坏。如果每次启动都停留在此页面，可恢复出厂设置，这将清除本机的全部数据。",
        "無法啟動系統，本機資料可能已損壞。如果每次啟動都停留在此頁面，可恢復原廠設定，這將清除本機的全部資料。",
        "The system couldn't start, and this phone's data may be damaged. If every start ends on this page, a factory reset may help, though it wipes all of this phone's data.",
    ]);
    let mut y = widgets::paragraph(&mut c, t, f, top, what);
    if let Some(reason) = &s.asked.reason {
        y = widgets::info_card(&mut c, t, f, y + t.m.dp(12.0), &[(l.pick(REASON), reason.clone())]);
    }
    y = widgets::section(&mut c, t, f, y, l.pick(ACTIONS));
    let rows = [
        Row::new(l.pick(["重试", "重試", "Try again"])).subtitle(l.pick(["重新启动系统", "重新啟動系統", "Starts the system again"])).trail(Trail::None),
        Row::new(l.pick(["进入恢复模式", "進入復原模式", "Enter recovery"])).subtitle(l.pick(["不清除任何内容", "不清除任何內容", "Wipes nothing"])).trail(Trail::None),
    ];
    let choices = widgets::list(&mut c, t, f, y, &rows);
    out.extend(hits(&choices.rows, &[Action::RebootTo(Target::System), Action::Dismiss]));
    let y = widgets::footnote(&mut c, t, f, choices.bottom, l.pick(["恢复出厂设置后，数据无法恢复。", "恢復原廠設定後，資料無法復原。", "Data a factory reset wipes can't be brought back."]));
    let (label, danger) = confirm_label(Confirm::FactoryReset, cx.state);
    let track = widgets::confirm(&mut c, t, f, y + t.m.dp(24.0), label, danger, s.confirm);
    out.push(Hit { rect: track, action: Action::Confirm(Confirm::FactoryReset) });
    Frame { back: false, ..Frame::new(t, c, out, l.pick(["无法启动系统", "無法啟動系統", "Can't start the system"]), top) }
}

/// Something the system asked of the recovery that it does not do: what
/// was asked, and where to go instead.
pub fn unhandled(cx: &Ctx) -> Frame {
    let (t, f, s, l) = (cx.t, cx.f, cx.state, cx.state.lang);
    let mut c = page(cx);
    let mut out = Vec::new();
    let top = t.m.content_top;
    let mut items = vec![(l.pick(["请求", "要求", "Request"]), s.asked.unhandled.clone().unwrap_or_default())];
    if let Some(reason) = &s.asked.reason {
        items.push((l.pick(REASON), reason.clone()));
    }
    let y = widgets::info_card(&mut c, t, f, top, &items);
    let y = widgets::footnote(&mut c, t, f, y, l.pick(["GORP 暂不支持该请求，本机未做任何改动。", "GORP 尚不支援這項要求，本機未做任何變更。", "GORP doesn't support this request, and changed nothing on this phone."]));
    let y = widgets::section(&mut c, t, f, y, l.pick(ACTIONS));
    afterwards(&mut c, t, f, l, y, true, &mut out);
    Frame { back: false, ..Frame::new(t, c, out, l.pick(["无法处理该请求", "無法處理這項要求", "Can't handle the request"]), top) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::BackupRefusal;

    fn job(restore: bool, checks: bool) -> BackupJob {
        let plan = vec![("boot".into(), 200), ("system".into(), 800)];
        BackupJob { restore, place: Place::Storage, checks, plan, at: None, outcome: None, stopping: false }
    }

    fn at(item: usize, done: u64, of: u64, checking: bool) -> BackupAt {
        BackupAt { item, done, of, checking }
    }

    #[test]
    fn a_script_shows_its_last_line_until_gorp_goes_back() {
        let said = ["- Flashing boot".to_string(), "  ".to_string()];
        let l = Lang::Hans;
        assert_eq!(script_stage(l, None, &[]), ("正在运行安装脚本", None));
        assert_eq!(script_stage(Lang::En, None, &[]), ("Running the install script", None));
        assert_eq!(script_stage(l, Some(&Stage::Script { thousandths: 250 }), &said), ("- Flashing boot", Some(0.25)), "past a blank line");
        assert_eq!(script_stage(l, Some(&Stage::Reflashing { done: 1, total: 4 }), &said), ("正在重新刷入 GORP", Some(0.25)));
    }

    #[test]
    fn a_backup_checks_its_parts_last_and_a_restore_first() {
        // Halfway through writing system, 600 of the 1000 bytes: the first
        // of two passes, then the second.
        assert_eq!(job_progress(&job(false, true), &at(1, 400, 800, false)), (0.3, 600));
        assert_eq!(job_progress(&job(false, true), &at(1, 400, 800, true)), (0.8, 600));
        assert_eq!(job_progress(&job(false, false), &at(1, 400, 800, false)), (0.6, 600), "without a check, writing is all");
        assert_eq!(job_progress(&job(true, true), &at(0, 100, 200, true)), (0.05, 100));
        assert_eq!(job_progress(&job(true, true), &at(0, 100, 200, false)), (0.55, 100));
    }

    #[test]
    fn each_part_says_where_it_stands() {
        let states = |j: &BackupJob| (0..2).map(|k| part_state(Lang::Hans, j, k)).collect::<Vec<_>>();
        let mut b = job(false, true);
        assert_eq!(states(&b), ["等待中", "等待中"]);
        b.at = Some(at(1, 400, 800, false));
        assert_eq!(states(&b), ["已备份", "正在备份 50%"]);
        b.at = Some(at(0, 50, 200, true));
        assert_eq!(states(&b), ["正在校验 25%", "已备份"]);
        b.outcome = Some(BackupEnd::Failed("the backup does not hold what was stored".into()));
        assert_eq!(states(&b), ["未完成", "未校验"]);
        b.outcome = Some(BackupEnd::Saved("20261021-141639".into()));
        assert_eq!(states(&b), ["已校验", "已校验"]);
        let mut r = job(true, true);
        r.at = Some(at(1, 0, 800, true));
        assert_eq!(states(&r), ["已校验", "正在校验 0%"]);
        r.at = Some(at(0, 200, 400, false));
        assert_eq!(states(&r), ["正在恢复 50%", "已校验"]);
        r.outcome = Some(BackupEnd::Failed("write /dev/block/by-name/boot".into()));
        assert_eq!(states(&r), ["未完成", "未恢复"]);
        r.at = None;
        r.outcome = Some(BackupEnd::Refused(BackupRefusal::DataReset));
        assert_eq!(states(&r), ["未开始", "未开始"]);
    }

    #[test]
    fn each_part_says_where_it_stands_in_the_language() {
        let mut b = job(false, true);
        b.at = Some(at(1, 400, 800, false));
        assert_eq!((0..2).map(|k| part_state(Lang::En, &b, k)).collect::<Vec<_>>(), ["Backed up", "Backing up 50%"]);
        let mut r = job(true, true);
        r.at = Some(at(0, 200, 400, false));
        assert_eq!((0..2).map(|k| part_state(Lang::Hant, &r, k)).collect::<Vec<_>>(), ["正在還原 50%", "已驗證"]);
    }

    #[test]
    fn a_phrase_that_opens_a_line_starts_with_a_capital_in_english() {
        assert_eq!(capitalized(Lang::En, "empties the data partition"), "Empties the data partition");
        assert_eq!(capitalized(Lang::Hans, "清空 data 分区"), "清空 data 分区");
    }
}
