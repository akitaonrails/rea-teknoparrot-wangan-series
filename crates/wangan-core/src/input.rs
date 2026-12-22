//! The cabinet's buttons, the default pad layout, and the step from the
//! SDK's device-independent controls to the I/O board's controls.

use rea_launcher::wheel::{
    Action, Binding, Control, Controls as Read, PadInput, PadMap, Source, WheelProfile,
};
use wangan_jvs::controls::{Controls, Shifter};

/// Every button a Maximum Tune cabinet has (besides the pedals and wheel),
/// plus the sequential shift a pad or paddles use instead of the H lever, and
/// the 6-speed H-pattern gates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Button {
    GearUp,
    GearDown,
    View,
    Intrude,
    Card,
    Test,
    Service,
    MenuUp,
    MenuDown,
    Enter,
    /// A coin (6RR plays on credits).
    Coin,
    Gear1,
    Gear2,
    Gear3,
    Gear4,
    Gear5,
    Gear6,
}

impl Button {
    /// The six gates of Maximum Tune's H-pattern shifter, in order.
    pub const H_SHIFTER: [Self; 6] = [
        Button::Gear1,
        Button::Gear2,
        Button::Gear3,
        Button::Gear4,
        Button::Gear5,
        Button::Gear6,
    ];
}

impl Control for Button {
    const ALL: &'static [Self] = &[
        Button::GearUp,
        Button::GearDown,
        Button::View,
        Button::Intrude,
        Button::Card,
        Button::Test,
        Button::Service,
        Button::MenuUp,
        Button::MenuDown,
        Button::Enter,
        Button::Coin,
        Button::Gear1,
        Button::Gear2,
        Button::Gear3,
        Button::Gear4,
        Button::Gear5,
        Button::Gear6,
    ];

    fn key(self) -> &'static str {
        match self {
            Button::GearUp => "gear_up",
            Button::GearDown => "gear_down",
            Button::View => "view",
            Button::Intrude => "intrude",
            Button::Card => "card",
            Button::Test => "test",
            Button::Service => "service",
            Button::MenuUp => "menu_up",
            Button::MenuDown => "menu_down",
            Button::Enter => "enter",
            Button::Coin => "coin",
            Button::Gear1 => "gear_1",
            Button::Gear2 => "gear_2",
            Button::Gear3 => "gear_3",
            Button::Gear4 => "gear_4",
            Button::Gear5 => "gear_5",
            Button::Gear6 => "gear_6",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Button::GearUp => "Shift up",
            Button::GearDown => "Shift down",
            Button::View => "View change",
            Button::Intrude => "Intrude (accept a challenger)",
            Button::Card => "Insert card",
            Button::Test => "Operator test menu",
            Button::Service => "Service",
            Button::MenuUp => "Test menu up",
            Button::MenuDown => "Test menu down",
            Button::Enter => "Test menu enter",
            Button::Coin => "Insert coin",
            Button::Gear1 => "Gear 1",
            Button::Gear2 => "Gear 2",
            Button::Gear3 => "Gear 3",
            Button::Gear4 => "Gear 4",
            Button::Gear5 => "Gear 5",
            Button::Gear6 => "Gear 6",
        }
    }

    fn bit(self) -> u32 {
        1 << Self::ALL.iter().position(|&b| b == self).expect("in ALL")
    }
}

/// Seeds Logitech Driving Force Shifter gates (buttons 12..=17 on G25, G27,
/// G29, G920 and G923 wheel bases) when `profile` has no H-shifter gate bound
/// yet and all six buttons are present and free.
pub fn apply_default_h_shifter(profile: &mut WheelProfile<Button>, button_count: usize) -> bool {
    const LOGITECH: u16 = 0x046d;
    const LOGITECH_SHIFTER_BASES: [u16; 6] = [0xc299, 0xc29b, 0xc24f, 0xc262, 0xc266, 0xc26e];
    if profile.wheel.vid != LOGITECH
        || !LOGITECH_SHIFTER_BASES.contains(&profile.wheel.pid)
        || button_count < 18
    {
        return false;
    }
    if profile
        .buttons
        .iter()
        .any(|(b, _)| Button::H_SHIFTER.contains(b))
    {
        return false;
    }
    if profile
        .buttons
        .iter()
        .any(|(_, bind)| bind.source == Source::Wheel && (12..=17).contains(&bind.button))
    {
        return false;
    }
    for (offset, gear) in Button::H_SHIFTER.into_iter().enumerate() {
        profile.buttons.push((
            gear,
            Binding {
                source: Source::Wheel,
                button: 12 + offset,
            },
        ));
    }
    true
}

/// Short summary of `profile`'s H-shifter bindings for the Controls page
/// (`"BUTTON 13-18"`, `"AUX BUTTON 1-6"`, `"6 GEARS"`, `"5/6 GEARS"`, `"-"`).
pub fn describe_h_shifter(profile: &WheelProfile<Button>) -> String {
    let gates: Vec<Binding> = Button::H_SHIFTER
        .into_iter()
        .filter_map(|gear| {
            profile
                .buttons
                .iter()
                .find_map(|&(b, bind)| (b == gear).then_some(bind))
        })
        .collect();
    if gates.is_empty() {
        return "-".into();
    }
    if gates.len() == Button::H_SHIFTER.len() {
        let first = gates[0];
        let consecutive = gates
            .iter()
            .enumerate()
            .all(|(i, b)| b.source == first.source && b.button == first.button + i);
        if consecutive {
            let prefix = match first.source {
                Source::Wheel => "BUTTON",
                Source::Aux => "AUX BUTTON",
            };
            return format!("{prefix} {}-{}", first.button + 1, first.button + 6);
        }
        return "6 GEARS".into();
    }
    format!("{}/6 GEARS", gates.len())
}

/// The cabinet buttons the Controls page lists although the default pad
/// layout leaves them free: the operator test menu and the service button,
/// so a player can put them on a wheel button, a USB button box or a spare
/// pad input. Both reach every game that reads the launcher's input block
/// (Test as special bit 7, Service as P1 byte 0 bit 6): the I/O board for
/// MT5–6RR, WanganArcadeLoader's block patch for MT3/3DX+ and the Chihiro
/// state for MT1. Wangan R (pcsx2x6) reads its own keys (F1, F2).
pub const UNBOUND: &[Button] = &[Button::Test, Button::Service];

/// The pad layout a player gets before changing anything: triggers for the
/// pedals, the left stick steers (the SDK's pad reader), shoulders shift.
pub fn default_pad_map() -> PadMap<Button> {
    PadMap::with(&[
        (Action::Accelerate, &[PadInput::RightTrigger]),
        (Action::Brake, &[PadInput::LeftTrigger]),
        (Action::Press(Button::GearUp), &[PadInput::RightShoulder]),
        (Action::Press(Button::GearDown), &[PadInput::LeftShoulder]),
        (Action::Press(Button::View), &[PadInput::Y]),
        (Action::Press(Button::Intrude), &[PadInput::X]),
        (Action::Press(Button::Card), &[PadInput::Back]),
        (Action::Press(Button::Enter), &[PadInput::A]),
        (Action::Press(Button::Coin), &[PadInput::Start]),
    ])
}

/// Turns one frame of SDK controls into the board's controls, keeping the
/// gear between frames: a shift happens on the press, not while held.
#[derive(Debug, Default, Clone)]
pub struct Translator {
    shifter: Shifter,
    positional: bool,
    last: u32,
    coins: u16,
}

impl Translator {
    pub fn gear(&self) -> u8 {
        self.shifter.gear()
    }

    /// Coins inserted since the game started (slot 1).
    pub fn coins(&self) -> u16 {
        self.coins
    }

    pub fn step(&mut self, r: &Read) -> Controls {
        let pressed = |b: Button| r.buttons & b.bit() != 0;
        let edge = |b: Button| pressed(b) && self.last & b.bit() == 0;
        let active_gate = Button::H_SHIFTER
            .into_iter()
            .enumerate()
            .find_map(|(i, b)| pressed(b).then_some((i + 1) as u8));
        if let Some(gear) = active_gate {
            self.positional = true;
            self.shifter.set(gear);
        } else {
            if self.positional && !edge(Button::GearUp) && !edge(Button::GearDown) {
                self.shifter.set(0);
            }
            if edge(Button::GearUp) {
                self.positional = false;
                if self.shifter.gear() == 0 {
                    self.shifter.set(1);
                } else {
                    self.shifter.up();
                }
            }
            if edge(Button::GearDown) {
                self.positional = false;
                if self.shifter.gear() == 0 {
                    self.shifter.set(1);
                } else {
                    self.shifter.down();
                }
            }
        }
        if edge(Button::Coin) {
            self.coins = self.coins.wrapping_add(1);
        }
        self.last = r.buttons;
        Controls {
            wheel: r.steer,
            gas: r.accel,
            brake: r.brake,
            gear: self.shifter.gear(),
            view: pressed(Button::View),
            intrude: pressed(Button::Intrude),
            card: pressed(Button::Card),
            test: pressed(Button::Test),
            service: pressed(Button::Service),
            menu_up: pressed(Button::MenuUp),
            menu_down: pressed(Button::MenuDown),
            enter: pressed(Button::Enter),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rea_launcher::wheel::{PadSettings, PadState, read_pad};

    #[test]
    fn bits_are_distinct() {
        let mut seen = 0u32;
        for b in Button::ALL {
            assert_eq!(seen & b.bit(), 0);
            seen |= b.bit();
        }
    }

    #[test]
    fn a_coin_counts_once_per_press() {
        let mut t = Translator::default();
        let coin = Read {
            buttons: Button::Coin.bit(),
            ..Read::default()
        };
        t.step(&coin);
        t.step(&coin);
        t.step(&Read::default());
        t.step(&coin);
        assert_eq!(t.coins(), 2);
    }

    #[test]
    fn shifting_happens_on_the_press_only() {
        let mut t = Translator::default();
        let up = Read {
            buttons: Button::GearUp.bit(),
            ..Read::default()
        };
        let none = Read::default();
        t.step(&up);
        t.step(&up); // held: no second shift
        assert_eq!(t.gear(), 2);
        t.step(&none);
        t.step(&up);
        assert_eq!(t.gear(), 3);
    }

    #[test]
    fn a_pad_drives_wheel_pedals_and_view_through_the_default_map() {
        let settings = PadSettings::new(default_pad_map());
        let pad = PadState {
            left_x: 32767,
            right_trigger: 32767,
            y: true,
            ..PadState::default()
        };
        let read = read_pad(&settings, &pad, None);
        let c = Translator::default().step(&read);
        assert!(c.wheel > 0.9, "{c:?}");
        assert!(c.gas > 0.9);
        assert!(c.view);
        assert!(!c.intrude);
    }

    #[test]
    fn h_shifter_gates_select_1_to_6_return_to_neutral_and_yield_to_paddles() {
        let mut t = Translator::default();
        assert_eq!(t.gear(), 1);
        for (i, gate) in Button::H_SHIFTER.into_iter().enumerate() {
            let c = t.step(&Read {
                buttons: gate.bit(),
                ..Read::default()
            });
            assert_eq!(c.gear, (i + 1) as u8);
        }
        // Letting go between H-shifter gates returns to Neutral (0), as on the cabinet.
        let neutral = t.step(&Read::default());
        assert_eq!(neutral.gear, 0);
        // Pressing a paddle / sequential shift resumes sequential shifting from gear 1.
        let seq = t.step(&Read {
            buttons: Button::GearUp.bit(),
            ..Read::default()
        });
        assert_eq!(seq.gear, 1);
        assert_eq!(t.step(&Read::default()).gear, 1);
    }

    #[test]
    fn logitech_shifter_defaults_seed_and_describe_cleanly() {
        use rea_launcher::wheel::{DeviceId, DeviceState};
        let id = DeviceId {
            vid: 0x046d,
            pid: 0xc262, // G920
            guid: "g920".into(),
            name: "Logitech G920".into(),
        };
        let st = DeviceState {
            axes: vec![0; 4],
            buttons: vec![false; 18],
        };
        let mut profile = WheelProfile::guess(id, &st, Some((Button::GearUp, Button::GearDown)));
        assert_eq!(describe_h_shifter(&profile), "-");
        assert!(apply_default_h_shifter(&mut profile, st.buttons.len()));
        assert_eq!(describe_h_shifter(&profile), "BUTTON 13-18");
        assert!(!apply_default_h_shifter(&mut profile, st.buttons.len()));
    }
}
