//! The launcher window: the SDK's hub (`rea_launcher_ui::hub`) for the nine
//! games, after Azimuth's Forza hub, dressed as the Shuto expressway at
//! night. This file is what the hub needs to know about the Wangan games
//! ([`Wangan`], a `HubBackend`): the table, the scan, each game's settings
//! ([`form::Form`]), its session, the controllers, and the board files a
//! game still needs (the hub's extra page).

pub(crate) mod form;

use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui::Color32;
use rea_launcher::catalog::{Host, Support};
use rea_launcher::cfg::OptionSpec;
use rea_launcher::fsx;
use rea_launcher::hub::bindings::{Bindings, WheelRebind, WheelRebindStep, reset_wheel_file};
use rea_launcher::hub::{HubConfig, HubPaths, Input, Need, display_path, expand_home};
use rea_launcher::library::{Found as Known, HashCache, Scan};
use rea_launcher::log::Log;
use rea_launcher::pad::PadNav;
use rea_launcher::wheel::wizard::{self, Status, Step, Wizard};
use rea_launcher::wheel::{Control, DeviceId, DeviceState, PadInput, WheelProfile};
use rea_launcher_native::feeder::{Command, InputService, Snapshot, WheelLiveDevices};
use rea_launcher_ui::hub::{
    self, ButtonView, Check, ControlsView, Device, ExtraPage, Found, HubBackend, HubGame,
    HubLayout, HubSpec, HubTheme, HubWords, Mark, Note, Reporter, Scanner, Session, WheelCapture,
};
use wangan_core::catalog::{self, GAMES, Game};
use wangan_core::firmware::{self, FileState, FirmwareSet};
#[cfg(test)]
use wangan_core::input::apply_default_h_shifter;
use wangan_core::input::{Button, Translator, describe_h_shifter};
use wangan_core::settings::Settings;

use crate::paths;
use crate::session::{self, Display};

use form::Form;

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// The Shuto expressway at night: asphalt, sodium lamps and the
/// green-and-white of Japanese expressway signs.
pub const THEME: HubTheme = HubTheme {
    base: rgb(0x0E1621),
    panel: rgb(0x16212E),
    line: rgb(0x6B7A8C),
    lamp: rgb(0xF2A33A),
    lamp_hover: rgb(0xF7B85E),
    sign: rgb(0x0F6B4A),
    ink: rgb(0xF4F7F2),
    muted: rgb(0x8A97A6),
    signal: rgb(0xB3261E),
    error: rgb(0xFF8A80),
    disabled: rgb(0x5E6B7A),
    focus_fill: rgb(0x1F2C3B),
    scrim: 240,
    brand: "B",
    title: crate::WINDOW_TITLE,
    app_id: "rea-wangan",
};

/// The words that differ from the other hubs.
const WORDS: HubWords = HubWords {
    setup_intro: "Type the path of a folder that holds your Wangan Midnight game folders and \
         add it. The launcher looks inside for each game and never changes what's there.",
    folders_button: "Game folders",
    not_here: form::NO_GAMESCOPE,
};

/// What the hub is, besides its backend.
pub fn spec(paths: HubPaths) -> HubSpec {
    HubSpec {
        theme: THEME,
        // nine tiles share the width; seven rows fit at 58 points
        layout: HubLayout::DEFAULT,
        words: WORDS,
        fields: paths::FIELDS,
        paths,
        version: env!("CARGO_PKG_VERSION"),
    }
}

/// Opens the window.
pub fn run(paths: HubPaths) -> Result<(), String> {
    let log = Log::new(paths.log());
    let bindings = crate::input::bindings(&paths, |w| log.warn(w));
    let service = crate::input::service(&paths, &bindings);
    let mut backend = Wangan::new(paths.clone(), Some(service));
    backend.bindings = bindings;
    hub::run(spec(paths), backend)
}

/// A game of the table as the hub shows it.
const fn hub_game(g: &Game) -> HubGame {
    HubGame {
        slug: g.slug,
        title: g.title,
        short: g.short,
        board: g.board,
        year: g.year,
    }
}

static HUB_GAMES: [HubGame; GAMES.len()] = {
    let mut v = [hub_game(&GAMES[0]); GAMES.len()];
    let mut i = 1;
    while i < v.len() {
        v[i] = hub_game(&GAMES[i]);
        i += 1;
    }
    v
};

/// The Wangan games, for the hub.
pub struct Wangan {
    paths: HubPaths,
    log: Log,
    /// Each game's support on this computer (the tests set others).
    supports: Vec<Support>,
    /// Per game: its board files are in (or it needs none). Hashed when
    /// the window opens and after each search, never per frame.
    files_ok: Vec<bool>,
    /// Shared by every scan: a rescan during a scan reuses its digests.
    cache: HashCache,
    /// Owns SDL; `None` in the headless tests.
    input: Option<InputService>,
    /// The pads' menu buttons held at the last frame (a held direction
    /// repeats, as in 0.2.0).
    pad: PadNav,
    /// The cabinet's gear, for the Controls page.
    shifter: RefCell<Translator>,
    /// The player's pad layout (`controls.cfg`).
    bindings: Bindings<Button>,
    /// Active interactive wheel / pedal / button-box / H-shifter capture on Controls.
    wheel_rebind: Option<ActiveWheelRebind>,
    /// The tests' controllers, scan and next session.
    #[cfg(test)]
    fake: tests::Fake,
}

impl Wangan {
    pub fn new(paths: HubPaths, input: Option<InputService>) -> Wangan {
        let mut w = Wangan {
            log: Log::new(paths.log()),
            supports: GAMES
                .iter()
                .map(|g| g.support_on(Host::current()))
                .collect(),
            files_ok: vec![true; GAMES.len()],
            cache: HashCache::default(),
            input,
            pad: PadNav::with_repeat(Duration::from_millis(400), Duration::from_millis(120)),
            shifter: RefCell::default(),
            bindings: Bindings::new(wangan_core::input::default_pad_map()),
            wheel_rebind: None,
            #[cfg(test)]
            fake: tests::Fake::default(),
            paths,
        };
        w.check_files();
        w
    }

    /// Which games have their board files.
    fn check_files(&mut self) {
        for (i, g) in GAMES.iter().enumerate() {
            self.files_ok[i] = g
                .firmware
                .is_none_or(|set| set.complete(&set.dir(&self.paths.data)));
        }
    }

    /// The board files game `i` still waits for.
    fn missing_files(&self, i: usize) -> Option<&'static FirmwareSet> {
        GAMES[i].firmware.filter(|_| !self.files_ok[i])
    }

    /// Game `i`'s settings ([`crate::load_settings`]); the lines its file
    /// couldn't read go to `launcher.log`.
    fn settings(&self, i: usize, screen: Option<(u32, u32)>) -> Result<Settings, String> {
        crate::load_settings(&self.paths, &GAMES[i], screen, |w| self.log.warn(w))
    }

    /// Hands the changed pad layout to the input thread; what the
    /// Controls page says (a save that failed also goes to `launcher.log`).
    fn bindings_changed(&self, done: Result<String, String>) -> Note {
        if let Some(i) = &self.input {
            i.set_pad_map(self.bindings.map().clone());
            crate::input::apply_key_overrides(&self.paths, &self.bindings, i);
        }
        match done {
            Ok(said) => Note::ok(said),
            Err(e) => {
                self.log.error(&e);
                Note::error(e)
            }
        }
    }

    fn snapshot(&self) -> Snapshot {
        #[cfg(test)]
        if let Some(s) = &self.fake.snapshot {
            return s.clone();
        }
        self.input
            .as_ref()
            .map(InputService::snapshot)
            .unwrap_or_default()
    }

    fn wheel_state(&self) -> Option<(WheelProfile<Button>, WheelLiveDevices)> {
        #[cfg(test)]
        if let Some((mut p, live)) = self.fake.wheel_state.clone() {
            if let Some((_, st)) = live.first() {
                apply_default_h_shifter(&mut p, st.buttons.len());
            }
            return Some((p, live));
        }
        if let Some(i) = &self.input {
            crate::input::ensure_default_h_shifter(i);
            return i.wheel_state();
        }
        None
    }

    fn active_wheel(&self) -> Option<WheelProfile<Button>> {
        let snap = self.snapshot();
        let wheel_drives = snap
            .driver
            .and_then(|i| snap.devices.get(i))
            .is_some_and(|d| d.kind == rea_launcher::wheel::Kind::Wheel);
        wheel_drives
            .then(|| self.wheel_state().map(|(p, _)| p))
            .flatten()
    }

    /// The session of game `i`, found in `library`, to run on the session thread.
    fn real_session(
        &self,
        i: usize,
        library: &Scan<Game>,
        config: &HubConfig,
        screen: Option<(u32, u32)>,
    ) -> Result<Session, String> {
        let game = &GAMES[i];
        let entry = library
            .by_game()
            .get(&game.id)
            .map(|e| (*e).clone())
            .ok_or_else(|| format!("{} is not in your game folders", game.title))?;
        let settings = self.settings(i, screen)?;
        let paths = self.paths.clone();
        let libraries = config.libraries.clone();
        let input = match &self.input {
            Some(service) => {
                crate::input::ensure_default_h_shifter(service);
                session::Input::Devices {
                    tx: service.sender(),
                    deadzone: settings.deadzone,
                }
            }
            None => session::Input::None,
        };
        Ok(Box::new(move |reporter: &Reporter| {
            let prepared =
                session::prepare(&paths, game, &entry, &settings).map_err(|e| format!("{e:#}"))?;
            reporter.playing();
            let stop = reporter.stop_flag();
            session::run(
                &paths,
                game,
                &prepared,
                Display::Screen,
                &libraries,
                &input,
                &stop,
            )
            .map(|_| ())
            .map_err(|e| format!("{e:#}"))
        }))
    }
}

const WHEEL_HEADER: &str = "wheel.ini - written by the launcher";

enum ActiveWheelRebind {
    Single(WheelRebind<Button>),
    HShifter {
        wizard: Wizard<Button>,
        devices: Vec<DeviceId>,
    },
}

fn h_shifter_row(bindings: &Bindings<Button>) -> usize {
    bindings.layout().len()
}

fn h_shifter_prompt(gear: Button, index: usize, secs: u64) -> String {
    format!(
        "Shift into {} ({}/{}, {secs} s). Esc: keep it as it is.",
        gear.label(),
        index + 1,
        Button::H_SHIFTER.len(),
    )
}

fn match_live_states(
    devices: &[DeviceId],
    live: &[(DeviceId, DeviceState)],
) -> Option<Vec<DeviceState>> {
    let (wheel_id, wheel_state) = live.first()?;
    if (wheel_id.vid, wheel_id.pid) != (devices[0].vid, devices[0].pid) {
        return None;
    }
    let mut states = Vec::with_capacity(devices.len());
    states.push(wheel_state.clone());
    for wanted in &devices[1..] {
        let found = live[1..]
            .iter()
            .find(|(id, _)| {
                (id.vid, id.pid) == (wanted.vid, wanted.pid)
                    && id.guid.eq_ignore_ascii_case(&wanted.guid)
            })
            .or_else(|| {
                live[1..]
                    .iter()
                    .find(|(id, _)| (id.vid, id.pid) == (wanted.vid, wanted.pid))
            })
            .map(|(_, st)| st.clone())
            .unwrap_or_default();
        states.push(found);
    }
    Some(states)
}

fn save_wheel_profile(
    profile: &WheelProfile<Button>,
    said: String,
    file: &Path,
) -> Result<String, String> {
    let write = (|| -> io::Result<()> {
        let existing = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        fsx::write_atomic(file, profile.to_cfg(&existing, WHEEL_HEADER))
    })();
    match write {
        Ok(()) => Ok(format!("{said}. Saved.")),
        Err(e) => Err(format!(
            "{said}, until the launcher closes: {} can't be written ({e})",
            file.display()
        )),
    }
}

/// A button's name on the live check (the full one is in the pad layout).
fn short_label(b: Button) -> &'static str {
    match b {
        Button::GearUp => "Shift up",
        Button::GearDown => "Shift down",
        Button::View => "View change",
        Button::Intrude => "Intrude",
        Button::Card => "Insert card",
        Button::Test => "Test",
        Button::Service => "Service",
        Button::MenuUp => "Menu up",
        Button::MenuDown => "Menu down",
        Button::Enter => "Enter",
        Button::Coin => "Insert coin",
        Button::Gear1 => "Gear 1",
        Button::Gear2 => "Gear 2",
        Button::Gear3 => "Gear 3",
        Button::Gear4 => "Gear 4",
        Button::Gear5 => "Gear 5",
        Button::Gear6 => "Gear 6",
    }
}

/// What the Controls page shows of the input thread's `snap`, with the
/// cabinet's current `gear` and the player's pad or wheel layout.
fn controls_view(
    snap: &Snapshot,
    gear: u8,
    bindings: &Bindings<Button>,
    wheel: Option<&WheelProfile<Button>>,
) -> ControlsView {
    let (layout, layout_note) = match wheel {
        Some(profile) => {
            let mut rows = bindings.wheel_layout(profile);
            rows.push(("H-shifter".into(), describe_h_shifter(profile)));
            (
                rows,
                "Click Change beside any axis, button or H-shifter to remap it on your wheel, pedals or shifter."
                    .into(),
            )
        }
        None => (
            bindings.layout(),
            "A wheel steers with its wheel and pedals, and its paddles or H-shifter shift.".into(),
        ),
    };
    let c = snap.controls;
    ControlsView {
        error: snap.error.clone(),
        devices: snap
            .devices
            .iter()
            .map(|d| Device {
                name: d.name.clone(),
                kind: d.kind,
            })
            .collect(),
        driver: snap.driver,
        layout,
        layout_note,
        steer: c.steer,
        accel: c.accel,
        brake: c.brake,
        buttons: Button::ALL
            .iter()
            .map(|b| ButtonView {
                key: b.key(),
                label: short_label(*b).to_string(),
                pressed: c.buttons & b.bit() != 0,
            })
            .collect(),
        feeding: snap.feeding,
        lines: vec![("Gear".into(), gear.to_string())],
    }
}

/// A size as the checklist says it.
fn human_size(bytes: u64) -> String {
    match bytes {
        b if b >= 1 << 20 => format!("{} MB", b >> 20),
        b if b >= 1 << 10 => format!("{} KB", b >> 10),
        b => format!("{b} bytes"),
    }
}

/// What a search for the board files found, as the player reads it.
fn search_note(set: &FirmwareSet, src: &std::path::Path, r: &firmware::Report) -> Note {
    if r.missing.is_empty() {
        return Note::ok(format!("All {} files are in.", set.files.len()));
    }
    if r.added.is_empty() {
        return Note::error(format!(
            "None of the missing files were found in {} (looked at {} file{} of the right \
             size). Choose the folder or zip that has them.",
            display_path(src),
            r.looked_at,
            if r.looked_at == 1 { "" } else { "s" }
        ));
    }
    Note::error(format!(
        "Added {}. Still missing: {}.",
        r.added.join(", "),
        r.missing.join(", ")
    ))
}

impl HubBackend for Wangan {
    type Library = Scan<Game>;
    type Form = Form;

    fn games(&self) -> &[HubGame] {
        &HUB_GAMES
    }

    fn options(&self) -> &'static [OptionSpec] {
        wangan_core::settings::OPTIONS
    }

    /// A game waiting for its board files offers to add them first,
    /// whatever else keeps it from starting (Maximum Tune's emulator, the
    /// Windows build): the files come before the rest, as in 0.2.0.
    fn support(&self, game: usize) -> Support {
        match self.missing_files(game) {
            Some(_) => Support::Ready,
            None => self.supports[game],
        }
    }

    fn need(&self, game: usize) -> Option<Need> {
        self.missing_files(game).map(|set| Need {
            chip: "Needs board files",
            badge: "Add files",
            action: "Add files",
            reason: format!("Also needs the {}.", set.title),
        })
    }

    fn blurb(&self, game: usize) -> Option<&str> {
        Some(GAMES[game].blurb)
    }

    fn scanner(&self) -> Scanner<Scan<Game>> {
        #[cfg(test)]
        if let Some(s) = self.fake.scanner.borrow_mut().take() {
            return s;
        }
        let library = catalog::library(self.cache.clone());
        Box::new(move |roots: &[PathBuf]| library.scan(roots))
    }

    fn found(library: &Scan<Game>, game: usize) -> Option<Found> {
        let e = *library.by_game().get(&GAMES[game].id)?;
        let edition = match &e.found {
            Known::Known { edition, .. } => Some(edition.label.to_string()),
            Known::Unknown { .. } => None,
        };
        Some(Found {
            dir: e.dir.clone(),
            edition,
        })
    }

    fn unknown(library: &Scan<Game>) -> Vec<String> {
        let unreadable = library
            .problems
            .iter()
            .map(|p| format!("couldn't read {p}"));
        let unknown = library.entries.iter().filter_map(|e| match &e.found {
            Known::Unknown { file, digest } => Some(format!(
                "unknown build {file} sha256 {digest} in {}",
                display_path(&e.dir)
            )),
            Known::Known { .. } => None,
        });
        unreadable.chain(unknown).collect()
    }

    fn form(&mut self, game: usize, screen: Option<(u32, u32)>) -> Form {
        let settings = self.settings(game, screen).unwrap_or_else(|e| {
            self.log.error(&e);
            Settings::default()
        });
        Form::new(settings, &GAMES[game], screen)
    }

    fn session(
        &mut self,
        game: usize,
        library: &Scan<Game>,
        config: &HubConfig,
        screen: Option<(u32, u32)>,
    ) -> Result<Session, String> {
        #[cfg(test)]
        if let Some(s) = self.fake.session.take() {
            return Ok(s);
        }
        self.real_session(game, library, config, screen)
    }

    fn game_log(&self, game: usize) -> Option<PathBuf> {
        Some(session::session_log(&self.paths, &GAMES[game]))
    }

    fn ended(&mut self) {
        if let Some(i) = &self.input {
            let _ = i.sender().send(Command::Detach);
        }
    }

    /// The gear follows the shift presses the window sees, as the
    /// cabinet's lever would.
    fn controls(&self) -> ControlsView {
        let snap = self.snapshot();
        let gear = self.shifter.borrow_mut().step(&snap.controls).gear;
        controls_view(&snap, gear, &self.bindings, self.active_wheel().as_ref())
    }

    fn pad(&mut self) -> Vec<Input> {
        let bits = self.snapshot().nav;
        Input::from_pad(&mut self.pad, bits)
    }

    fn pad_now(&self) -> Option<(u16, Option<PadInput>)> {
        let snap = self.snapshot();
        Some((snap.nav, snap.held))
    }

    fn rebindable(&self) -> Vec<usize> {
        if self.wheel_rebind_active() {
            let mut rows = self.bindings.wheel_rebindable();
            rows.push(h_shifter_row(&self.bindings));
            rows
        } else {
            self.bindings.rebindable()
        }
    }

    fn rebind(&mut self, row: usize, input: PadInput) -> Note {
        let file = self.paths.controls_file();
        let done = self.bindings.rebind_saved(row, input, &file);
        self.bindings_changed(done)
    }

    fn reset_bindings(&mut self) -> Note {
        if self.wheel_rebind_active() {
            self.wheel_rebind = None;
            let file = self.paths.wheel_file();
            let done = reset_wheel_file(&file);
            if let Some(i) = &self.input {
                i.reset_wheel_profile();
                crate::input::ensure_default_h_shifter(i);
            }
            #[cfg(test)]
            if let Some((p, live)) = &mut self.fake.wheel_state
                && let Some((id, st)) = live.first()
            {
                *p = WheelProfile::guess(id.clone(), st, Some((Button::GearUp, Button::GearDown)));
                apply_default_h_shifter(p, st.buttons.len());
            }
            return match done {
                Ok(said) => Note::ok(said),
                Err(e) => {
                    self.log.error(&e);
                    Note::error(e)
                }
            };
        }
        let file = self.paths.controls_file();
        let done = self.bindings.reset_saved(&file);
        self.bindings_changed(done)
    }

    fn wheel_rebind_active(&self) -> bool {
        self.active_wheel().is_some()
    }

    fn start_wheel_rebind(&mut self, row: usize) -> Option<String> {
        let (profile, live) = self.wheel_state()?;
        if row == h_shifter_row(&self.bindings) {
            let (wheel_id, _) = live.first()?;
            if (wheel_id.vid, wheel_id.pid) != (profile.wheel.vid, profile.wheel.pid) {
                return None;
            }
            let devices: Vec<DeviceId> = live.iter().take(4).map(|(id, _)| id.clone()).collect();
            let steps = Button::H_SHIFTER.map(Step::Button).to_vec();
            self.wheel_rebind = Some(ActiveWheelRebind::HShifter {
                wizard: Wizard::new(steps, profile.steer_axis),
                devices,
            });
            return Some(h_shifter_prompt(
                Button::Gear1,
                0,
                wizard::BUTTON_TIMEOUT_MS / 1000,
            ));
        }
        let (rebind, prompt) = WheelRebind::start(&self.bindings, row, &profile, &live)?;
        self.wheel_rebind = Some(ActiveWheelRebind::Single(rebind));
        Some(prompt)
    }

    fn tick_wheel_rebind(&mut self, now_ms: u64) -> WheelCapture {
        let Some((mut profile, live)) = self.wheel_state() else {
            self.wheel_rebind = None;
            return WheelCapture::Cancelled;
        };
        let Some(rebind) = self.wheel_rebind.as_mut() else {
            return WheelCapture::Cancelled;
        };
        let file = self.paths.wheel_file();
        let finish = |profile: WheelProfile<Button>,
                      done: Result<String, String>,
                      input: &Option<InputService>,
                      log: &Log| {
            if let Some(i) = input {
                i.set_wheel_profile(profile);
            }
            match done {
                Ok(said) => Note::ok(said),
                Err(e) => {
                    log.error(&e);
                    Note::error(e)
                }
            }
        };
        match rebind {
            ActiveWheelRebind::Single(single) => {
                match single.tick(now_ms, &self.bindings, &mut profile, &live, &file) {
                    WheelRebindStep::Waiting(prompt) => WheelCapture::Waiting(prompt),
                    WheelRebindStep::Saved(done) => {
                        self.wheel_rebind = None;
                        #[cfg(test)]
                        if let Some((stored, _)) = &mut self.fake.wheel_state {
                            *stored = profile.clone();
                        }
                        WheelCapture::Done(finish(profile, done, &self.input, &self.log))
                    }
                    WheelRebindStep::TimedOut => {
                        self.wheel_rebind = None;
                        WheelCapture::TimedOut
                    }
                    WheelRebindStep::Disconnected => {
                        self.wheel_rebind = None;
                        WheelCapture::Cancelled
                    }
                }
            }
            ActiveWheelRebind::HShifter { wizard, devices } => {
                let Some(states) = match_live_states(devices, &live) else {
                    self.wheel_rebind = None;
                    return WheelCapture::Cancelled;
                };
                match wizard.tick(now_ms, &states) {
                    Status::WarmingUp => {
                        let gear = match wizard.current() {
                            Some(Step::Button(b)) => b,
                            _ => Button::Gear1,
                        };
                        WheelCapture::Waiting(h_shifter_prompt(
                            gear,
                            0,
                            wizard::BUTTON_TIMEOUT_MS / 1000,
                        ))
                    }
                    Status::Waiting {
                        step: Step::Button(gear),
                        index,
                        remaining_ms,
                    } => WheelCapture::Waiting(h_shifter_prompt(
                        gear,
                        index,
                        remaining_ms.div_ceil(1000),
                    )),
                    Status::Waiting { .. } | Status::Pressing { .. } => {
                        WheelCapture::Waiting("Let go. Esc: keep it as it is.".into())
                    }
                    Status::Done(captures) => {
                        if captures.buttons.is_empty() {
                            self.wheel_rebind = None;
                            return WheelCapture::TimedOut;
                        }
                        profile
                            .buttons
                            .retain(|(b, _)| !Button::H_SHIFTER.contains(b));
                        profile.apply(&captures, devices);
                        let said = format!("H-shifter: {}", describe_h_shifter(&profile));
                        let done = save_wheel_profile(&profile, said, &file);
                        self.wheel_rebind = None;
                        #[cfg(test)]
                        if let Some((stored, _)) = &mut self.fake.wheel_state {
                            *stored = profile.clone();
                        }
                        WheelCapture::Done(finish(profile, done, &self.input, &self.log))
                    }
                }
            }
        }
    }

    fn cancel_wheel_rebind(&mut self) {
        self.wheel_rebind = None;
    }

    fn extra(&self, game: usize) -> Option<ExtraPage> {
        let g = &GAMES[game];
        let set = g.firmware?;
        let checklist = set
            .check(&set.dir(&self.paths.data))
            .into_iter()
            .map(|(f, state)| {
                let (mark, word) = match state {
                    FileState::Present => (Mark::Good, "In"),
                    FileState::Missing => (Mark::Missing, "Missing"),
                    FileState::Wrong => (Mark::Bad, "Wrong file"),
                };
                Check {
                    mark,
                    word,
                    text: format!("{}  ·  {}", f.name, human_size(f.size)),
                }
            })
            .collect();
        let downloads = expand_home("~/Downloads");
        Some(ExtraPage {
            title: format!("Add the {}", set.title),
            intro: format!(
                "{} needs these files from the original board. Type the folder or zip \
                 where you keep them: the launcher looks inside (zips and subfolders too), \
                 keeps only exact matches whatever their names, and copies them to its own \
                 folder.",
                g.title
            ),
            checklist,
            label: "Folder or zip with the board files",
            placeholder: "/path/to/your/files",
            hint: "A folder, a zip, or ~/Downloads. Press Enter to look.",
            button: "Look for the files",
            start: if downloads.is_dir() {
                "~/Downloads".into()
            } else {
                String::new()
            },
        })
    }

    fn submit_extra(&mut self, game: usize, typed: &str) -> Note {
        let Some(set) = GAMES[game].firmware else {
            return Note::error("This game needs no board files.");
        };
        if typed.trim().is_empty() {
            return Note::error("Type the folder's path first.");
        }
        let src = expand_home(typed);
        if !src.exists() {
            return Note::error(format!(
                "{} isn't a folder or file this computer can open. Check the path and try \
                 again.",
                display_path(&src)
            ));
        }
        let dest = set.dir(&self.paths.data);
        let note = match firmware::import(set, &src, &dest) {
            Ok(r) => {
                self.log.line(&format!(
                    "board files ({}) from {}: added {:?}, missing {:?}, {} looked at",
                    set.id,
                    display_path(&src),
                    r.added,
                    r.missing,
                    r.looked_at
                ));
                search_note(set, &src, &r)
            }
            Err(e) => Note::error(format!(
                "Couldn't finish the search: {e}. Check that {} can be written.",
                display_path(&dest)
            )),
        };
        self.check_files();
        note
    }
}

#[cfg(test)]
mod tests;
