//! What this launcher hands the SDK's input thread
//! (`rea_launcher_native::feeder`): the cabinet's controls as the game's
//! input block ([`Block`], a [`Wire`]) and the block file itself
//! ([`BlockSink`], the feed's sink).
//!
//! The block is a 64-byte file both sides map (`wangan_jvs::shared`): the
//! I/O board under Wine and the N2 loader read it, the launcher writes it
//! in place. The feeder's wire is text, so each frame travels as one line
//! of hex that the sink turns back into bytes at the block's start. The
//! sequence number changes every frame, so the feeder writes every tick
//! (4 ms), and the board sees a live block.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use rea_launcher::hub::HubPaths;
use rea_launcher::hub::bindings::Bindings;
use rea_launcher::wheel::KeyMap;
use rea_launcher_native::feeder::{Frame, InputService, Wire};
use wangan_core::input::{Button, Translator, UNBOUND, apply_default_h_shifter, default_pad_map};
use wangan_jvs::controls::Cabinet;
use wangan_jvs::shared::QUIT;

/// The cabinet's pad layout with its free [`UNBOUND`] rows (Test,
/// Service), before the player changes anything.
pub fn default_bindings() -> Bindings<Button> {
    Bindings::with_unbound(default_pad_map(), UNBOUND)
}

/// The player's pad layout: the cabinet's, with the changes saved in the
/// data folder's `controls.cfg`. A file that can't be read leaves the
/// cabinet's layout, and `warn` hears why.
pub fn bindings(paths: &HubPaths, warn: impl FnOnce(&str)) -> Bindings<Button> {
    let file = paths.controls_file();
    Bindings::load_with_unbound(&file, default_pad_map(), UNBOUND).unwrap_or_else(|e| {
        warn(&format!(
            "{}: {e}; the default pad layout is used",
            file.display()
        ));
        default_bindings()
    })
}

/// The input thread with the player's pad layout `bindings`; a wheel's
/// paddles shift. Prefers a saved `wheel.ini` in the data folder when present
/// and loads any custom `key_*` overrides from `controls.cfg`.
pub fn service(paths: &HubPaths, bindings: &Bindings<Button>) -> InputService {
    let svc = InputService::start_with_wheel_file(
        bindings.map().clone(),
        Some((Button::GearUp, Button::GearDown)),
        Some(paths.wheel_file()),
    );
    apply_key_overrides(paths, bindings, &svc);
    svc
}

/// Applies custom `key_*` lines from `controls.cfg` to `svc` when present.
pub fn apply_key_overrides(paths: &HubPaths, bindings: &Bindings<Button>, svc: &InputService) {
    if let Ok(text) = std::fs::read_to_string(paths.controls_file())
        && let Some(map) = custom_key_map(&text, bindings)
    {
        svc.set_key_map(map);
    }
}

fn custom_key_map(text: &str, bindings: &Bindings<Button>) -> Option<KeyMap<Button>> {
    let has_key_line = text.lines().any(|line| {
        let trimmed = line.trim_start();
        !trimmed.starts_with('#')
            && trimmed
                .split_once('=')
                .is_some_and(|(k, _)| k.trim().starts_with("key_"))
    });
    has_key_line.then(|| KeyMap::from_cfg(text, &KeyMap::defaults(bindings.map())))
}

/// Seeds Logitech Driving Force Shifter gates (buttons 12..=17) on the
/// input thread's active wheel profile when a compatible Logitech wheel base
/// is connected and has no H-shifter bound yet.
pub fn ensure_default_h_shifter(svc: &InputService) {
    if let Some((mut profile, live)) = svc.wheel_state()
        && let Some((_, state)) = live.first()
        && apply_default_h_shifter(&mut profile, state.buttons.len())
    {
        svc.set_wheel_profile(profile);
    }
}

/// A game's input block: the cabinet's controls (the gear kept between
/// frames, coins counted), all but the quit byte, which is the session's.
pub struct Block {
    cabinet: Cabinet,
    translator: Translator,
    sequence: u32,
}

impl Block {
    pub fn boxed(cabinet: Cabinet) -> Box<dyn Wire> {
        Box::new(Block {
            cabinet,
            translator: Translator::default(),
            sequence: 0,
        })
    }
}

impl Wire for Block {
    fn encode(&mut self, frame: &Frame) -> String {
        let controls = self.translator.step(&frame.controls);
        self.sequence = self.sequence.wrapping_add(1);
        let coins = [self.translator.coins(), 0, 0, 0];
        let bytes = controls
            .to_snapshot(self.cabinet, coins, self.sequence)
            .encode();
        let mut line: String = bytes[..QUIT].iter().map(|b| format!("{b:02x}")).collect();
        line.push('\n');
        line
    }
}

/// The block file as the feed's sink: each line [`Block`] writes, put in
/// place at the start of the file (the board or the loader maps it).
pub struct BlockSink {
    file: File,
    line: Vec<u8>,
}

impl BlockSink {
    pub fn open(block: &Path) -> io::Result<BlockSink> {
        Ok(BlockSink {
            file: OpenOptions::new().write(true).open(block)?,
            line: Vec::new(),
        })
    }

    fn put(&self, hex: &[u8]) -> io::Result<()> {
        let bytes = decode(hex).ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))?;
        write_front(&self.file, &bytes)
    }
}

impl Write for BlockSink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        for &b in buf {
            if b == b'\n' {
                let line = std::mem::take(&mut self.line);
                self.put(&line)?;
            } else {
                self.line.push(b);
            }
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The bytes of a hex line; `None` when it isn't one.
fn decode(hex: &[u8]) -> Option<Vec<u8>> {
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    hex.chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
        .collect()
}

/// Writes `b` at the start of the block, in place.
fn write_front(f: &File, b: &[u8]) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        f.write_all_at(b, 0)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut done = 0;
        while done < b.len() {
            match f.seek_write(&b[done..], done as u64)? {
                0 => return Err(io::ErrorKind::WriteZero.into()),
                n => done += n,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rea_launcher::wheel::{Control, Controls, PadInput, PadSettings, PadState, read_pad};
    use wangan_jvs::shared::Snapshot;

    fn frame(buttons: u32, steer: f32) -> Frame {
        Frame {
            controls: Controls {
                steer,
                buttons,
                ..Controls::default()
            },
            ..Frame::default()
        }
    }

    #[test]
    fn the_block_is_written_in_place_and_the_quit_byte_left_alone() {
        let t = tempfile::tempdir().unwrap();
        let path = t.path().join("input.block");
        let fresh = Snapshot {
            quit: true,
            ..Snapshot::default()
        };
        std::fs::write(&path, fresh.encode()).unwrap();
        let mut wire = Block::boxed(Cabinet::Wmmt5);
        let mut sink = BlockSink::open(&path).unwrap();
        // a line may reach the sink in pieces
        let line = wire.encode(&frame(Button::GearUp.bit(), -1.0));
        let (a, b) = line.as_bytes().split_at(7);
        sink.write_all(a).unwrap();
        sink.write_all(b).unwrap();
        let read = Snapshot::decode(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(read.sequence, 1);
        assert!(read.quit, "the quit byte is the session's");
        let line = wire.encode(&frame(Button::Coin.bit(), 0.0));
        sink.write_all(line.as_bytes()).unwrap();
        let read = Snapshot::decode(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!((read.sequence, read.coins[0]), (2, 1));
        assert_eq!(
            std::fs::read(&path).unwrap().len(),
            wangan_jvs::shared::SIZE
        );
    }

    #[test]
    fn every_frame_is_a_new_line_so_the_board_sees_it_live() {
        let mut wire = Block::boxed(Cabinet::Wmmt6RR);
        let still = frame(0, 0.0);
        assert_ne!(wire.encode(&still), wire.encode(&still));
    }

    #[test]
    fn a_line_that_is_no_block_is_an_error() {
        let t = tempfile::tempdir().unwrap();
        let path = t.path().join("input.block");
        std::fs::write(&path, [0u8; 64]).unwrap();
        let mut sink = BlockSink::open(&path).unwrap();
        assert!(sink.write_all(b"zz\n").is_err());
        assert!(sink.write_all(b"abc\n").is_err());
    }

    /// The block bytes the game reads for one pad state, read through
    /// `bindings` the way the input thread reads it.
    fn block_for(bindings: &Bindings<Button>, pad: &PadState) -> Snapshot {
        let read = read_pad(&PadSettings::new(bindings.map().clone()), pad, None);
        let line = Block::boxed(Cabinet::Wmmt5).encode(&Frame {
            controls: read,
            ..Frame::default()
        });
        let mut bytes = decode(line.trim_end().as_bytes()).unwrap();
        bytes.resize(wangan_jvs::shared::SIZE, 0);
        Snapshot::decode(&bytes).unwrap()
    }

    /// The Controls page row named `label`.
    fn row(bindings: &Bindings<Button>, label: &str) -> usize {
        bindings
            .layout()
            .iter()
            .position(|(what, _)| what == label)
            .unwrap_or_else(|| panic!("no {label:?} row in {:?}", bindings.layout()))
    }

    #[test]
    fn test_and_service_bound_on_the_controls_page_reach_the_games_block() {
        let t = tempfile::tempdir().unwrap();
        let paths = HubPaths {
            data: t.path().into(),
            components: t.path().join("c"),
            dev_assets: None,
        };
        let file = paths.controls_file();
        let mut b = default_bindings();
        let test = row(&b, Button::Test.label());
        let service = row(&b, Button::Service.label());
        assert_eq!((&*b.layout()[test].1, &*b.layout()[service].1), ("-", "-"));
        assert!(b.rebindable().contains(&test) && b.rebindable().contains(&service));
        b.rebind_saved(test, PadInput::LeftStick, &file).unwrap();
        b.rebind_saved(service, PadInput::RightStick, &file)
            .unwrap();

        // what a later start reads back from controls.cfg
        let b = bindings(&paths, |w| panic!("{w}"));

        let idle = block_for(&b, &PadState::default());
        assert_eq!((idle.special, idle.players[0][0] & 0x40), (0, 0));
        let pressed = block_for(
            &b,
            &PadState {
                left_stick: true,
                right_stick: true,
                ..PadState::default()
            },
        );
        // JVS switches as the I/O board (MT5–6RR) and the WAL block patch
        // (MT3/3DX+) read them: Test = special bit 7, Service = P1 byte 0 0x40
        assert_eq!(pressed.special & 0x80, 0x80, "Test");
        assert_eq!(pressed.players[0][0] & 0x40, 0x40, "Service");
        // and the Chihiro state (MT1): Test 0x01, Service 0x40
        let chihiro = wangan_jvs::chihiro::control(&pressed);
        assert_eq!(chihiro & 0x41, 0x41, "{chihiro:#x}");
    }

    #[test]
    fn controls_cfg_key_overrides_parse_on_top_of_cabinet_defaults() {
        use rea_launcher::wheel::{Action, Key};
        let b = default_bindings();
        assert!(custom_key_map("pad_coin = start\n", &b).is_none());
        let map = custom_key_map("key_accel = rshift\nkey_view = c\n", &b).unwrap();
        assert_eq!(
            map.keys_for(Action::Accelerate).keys().collect::<Vec<_>>(),
            [Key::RightShift]
        );
        assert_eq!(
            map.keys_for(Action::Press(Button::View))
                .keys()
                .collect::<Vec<_>>(),
            [Key::C]
        );
        assert_eq!(
            map.keys_for(Action::Press(Button::Coin))
                .keys()
                .collect::<Vec<_>>(),
            [Key::Digit5, Key::Backspace]
        );
    }
}
