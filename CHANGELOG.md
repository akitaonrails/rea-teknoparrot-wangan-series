# Changelog

All notable changes to this launcher. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/).

## Unreleased

## 0.11.1 - 2026-12-30

### Changed

- Updated `rea-launcher-sdk` from `v0.19.0` to `v0.21.1`.
- Updated `pcsx2x6` (Wangan Midnight R, Linux AppImage and Windows Qt x64
  archive) from `v0.4.0` to `v0.4.2`, adding Namco UE PCB (AN986 USB-Ethernet)
  netplay support
  ([#21](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/21),
  [#22](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/22)).

### Fixed

- Windows DirectInput8 wheels: refreshed joystick axes immediately after
  opening devices in `Devices::scan`, corrected Thrustmaster T300RS default
  shift paddle indices, rendered hub overlays in foreground areas so error
  dialogs always dismiss on click, and skipped Linux-only blocked first games
  on Windows startup (`rea-launcher-sdk` `v0.21.0` / `v0.21.1`;
  [rea-teknoparrot-sega-series#17](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/17),
  [rea-teknoparrot-initial-d-series#57](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/57)).

## 0.11.0 - 2026-12-22

### Added

- The Controls page lists the cabinet's **Operator test menu** and
  **Service** buttons (no default pad input, shown as `-`), so they can be
  bound to a spare pad input, a wheel button or a USB button box. The
  binding reaches Maximum Tune 3, 3DX+ (WanganArcadeLoader's input block),
  5, 5DX+, 6, 6R and 6RR (the I/O board) and Maximum Tune 1 (the Chihiro
  state, once it plays); Wangan Midnight R keeps pcsx2x6's own keys, F1 and
  F2 (rea-teknoparrot-initial-d-series#54).

### Changed

- Updated `rea-launcher-sdk` to `v0.19.0`.

### Fixed

- Windows: DirectInput wheels (such as the Moza R3) are seen again and get
  force feedback; since `0.10.0` (SDK `v0.17.0`) the Windows build's SDL3
  lacked its DirectInput8 backend and said "No controller found"
  (rea-teknoparrot-initial-d-series#53).

## 0.10.2 - 2026-12-21

### Changed

- Updated `pcsx2x6` (Wangan Midnight R, Linux AppImage and Windows Qt x64
  archive) from `v0.3.0` to `v0.4.0`
  ([#19](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/19),
  [#20](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/20)).

## 0.10.1 - 2026-12-20

### Changed

- Updated `rea-launcher-sdk` to `v0.18.0`.

### Fixed

- Scrubbed inherited host `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY` and
  `FTP_PROXY` variables (`NO_PROXY=*`) on spawned Linux and Windows game
  session commands via `rea_launcher::session::scrub_proxy_env` so local
  ALL.Net / Banapassport / Mucha emulation is never routed through a desktop
  HTTP proxy
  ([rea-teknoparrot-initial-d-series#48](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/48)).

## 0.10.0 - 2026-12-19

### Added

- Focus-gated keyboard driving across Maximum Tune 3, 3DX+, 5, 5DX+, 6, 6R and
  6RR, with smooth digital-to-analog steering ramp, fast counter-steering,
  auto-centring, conflict-free `Arrows` + `WASD` arcade defaults (`Left`/`Right`
  or `A`/`D` steer, `Up`/`W` gas, `Down`/`S` brake, `E`/`Q` shift, `Numpad 1`
  to `Numpad 6` 6-speed gears, `V` view, `Space` intrude, `F7`/`Tab` card, `5`
  coin, `Enter` test menu enter, `I`/`K` test menu up/down, `F1`/`F2`
  test/service), and optional `key_*` overrides in `controls.cfg`
  ([rea-teknoparrot-initial-d-series#34](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/34)).

### Changed

- Updated `rea-launcher-sdk` to `v0.17.0`, moving controller and wheel input
  from dynamically linked SDL2 to statically linked SDL 3.4.22 (`sdl3-sys`)
  with dynamic `libusb-1.0` loading (`libusb-1.0.dll` 1.0.30 bundled on
  Windows, system `libusb-1.0.so.0` on Linux) so USB HID gamepads including the
  Nintendo Switch 2 Pro Controller (`057e:2069`) initialize over USB out of the
  box
  ([rea-teknoparrot-initial-d-series#32](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/32)).

### Fixed

- Windows ES3B startup, ALL.NET/Mucha authentication, save mirroring, and
  Maximum Tune 5DX+ early crash fixes
  ([#3](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/3)):
  - Maximum Tune 6 and 6RR now wait for `AMAuthd.exe`'s Mucha service to write
    `"Service started"` to `AMCUS/muchacd.log` (accounting for
    `OpenParrotLoader64.exe`'s 2-second hook injection delay) before spawning
    the game process, preventing the game from querying `iauthdll.dll` before
    the COM server is ready.
  - Maximum Tune 6RR (`patches/openparrot-wmmt/0005-amauthd-writable-config-and-host-fallbacks.patch`):
    preserved existing dump `AMCUS/WritableConfig.ini` files that carry a
    non-empty `serialID=`, wrote valid fallback `netID=1234` and cabinet serial
    defaults when missing or blank, added `teknoparrot.ini` router host and
    `127.0.0.1` fallbacks in `getaddrinfoHookAMAuth`, and seeded
    `NetworkAdapterIP`, `ServerHost` and `[Authentication] NetID=1234` in
    `WMMT6RR.ini`.
  - Maximum Tune 6, 6R and 6RR: substituted the host's active local IPv4
    address (via a non-transmitting UDP routing lookup) into `RouterIP`,
    `NetworkIp` and `NetworkAdapterIP` at session preparation instead of
    leaving `127.0.0.1` on the cabinet's LAN adapter settings.
  - Maximum Tune 5 and 5DX+ (`patches/openparrot/0005-wmmt5-null-safe-saves-and-static-ip-strings.patch`)
    and 6RR: replaced blind pointer chains in the `openprogress.sav`,
    `mileage.sav`, `stars.bin`, `card_*.bin` and `setFullTune` hooks with
    null-safe helpers, guarded `fopen` results before `fwrite` and `fclose`,
    backed `ipaddrdxplus` and `ipaddr` with static `std::string` storage so
    long adapter IPs cannot dangle on the stack after `Init()` returns, and
    bypassed the `MFStartup` failure `DebugBreak` (`int3`) in 5DX+.
  - Save mirroring (`saves/<game>/`): added `OpenParrot_Cars/`, `mileage.dat`,
    and Maximum Tune 6RR's root-level `./F*`, `./G*` and `./J*` backup files
    (`*.lua.gz`, `*.bin.gz`, `FBK_*`/`GBK_*`/`JBK_*.bin` and `*.dat`) to the
    runtime copy and `saves/` mirror rules so root-level writes never hit
    read-only dump symlinks.
- Direct-drive wheel force feedback shaping in `rea-launcher-sdk v0.17.0` now
  applies 250 Hz software steering-velocity damping, a 3% centre ramp, and a
  50% minimum damper floor
  ([rea-teknoparrot-sega-series#6](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/6)).

## 0.9.0 - 2026-12-19

### Added

- 6-speed H-pattern shifter support (`Gear 1` through `Gear 6` plus neutral on
  release between gates, with seamless sequential paddle fallback) across
  Maximum Tune 3, 3DX+, 5, 5DX+, 6, 6R and 6RR: automatic default bindings
  (`BUTTON 13-18`) on Logitech G25, G27, G29, G920 and G923 wheel bases, and a
  6-gate `H-shifter` capture wizard on the Controls tab supporting wheel-port
  and standalone USB shifters
  ([#18](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/18)).
- `--remove-library <folder>` CLI flag (alongside the Remove button on the Game
  folders page) to remove a saved game library folder without editing
  `launcher.cfg` by hand.
- Added Logitech RS50 Direct Drive base (`046d:c276`) and dual-clutch rim
  pedal axis recognition via `rea-launcher-sdk v0.16.0`.

### Changed

- Updated `rea-launcher-sdk` to `v0.16.0`.

### Fixed

- 60 Hz frame pacing on high-refresh monitors (120 / 144 / 240 Hz): Maximum
  Tune 5, 5DX+, 6, 6R and 6RR now run with `DXVK_FRAME_RATE=60` under Wine,
  and Maximum Tune 3 and 3DX+ pace `adm_swap_buffers` to a monotonic 60 Hz
  frame period (`16_666_667 ns`) in
  `patches/wal/0002-frame-pacer-60hz.patch` so simulation and race speed stay
  at cabinet speed regardless of monitor refresh rate
  ([#13](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/13)).
- Linux / SteamOS / Bazzite Gaming Mode: when the launcher is already running
  inside an outer `gamescope` session (`GAMESCOPE_WAYLAND_DISPLAY`), it skips
  spawning a nested `gamescope` wrapper while keeping `NO_WSI` and read-only
  `bwrap` binds.

## 0.8.1 - 2026-12-14

### Changed

- The Linux package now bundles NVIDIA's Cg compiler (`components/cg/cgc`,
  Cg Toolkit 3.1 April 2012, unmodified, with its licence in
  `licenses/cg-toolkit/`), so Maximum Tune 3 and 3DX+ rebuild their
  NVIDIA-only effect shaders on AMD and Intel graphics without installing
  `nvidia-cg-toolkit`. The bundled compiler goes first; a `cgc` on PATH is
  the fallback (builds from source). The Windows package is unchanged: MT3
  and 3DX+ don't run on Windows
  ([#13](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/13)).

### Fixed

- `docs/RUNTIME_NOTES.md` held unresolved merge markers around the DXVK
  3.2.1 / pcsx2x6 v0.3.0 and N2 shader sections since 0.8.0.

## 0.8.0 - 2026-12-14

### Changed

- Updated `rea-launcher-sdk` from `v0.12.10` to `v0.15.0`. Besides the pad
  rumble fix below this brings the siblings' wheel changes: the game's force
  feedback is slew-limited with a damper and friction floor (calmer on
  direct-drive bases, which default to 50 % strength), and the hub redraws
  10 times a second while a game runs.
- Updated bundled Linux DXVK (`x64/d3d11.dll` and `dxgi.dll`) from `v3.2` to
  `v3.2.1`, a bugfix release (shader compiler lock-up, WebView2 start-up and
  D3D9 launcher regressions fixed upstream)
  ([#14](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/14)).
- Updated bundled pcsx2x6 (Wangan Midnight R) from `v0.2.22` to `v0.3.0`
  (Linux AppImage and Windows 7z). Upstream's change is emulated arcade card
  readers for other System 246/256 games; Wangan Midnight R boots to its
  title screen as before (headless check on Linux; no race or pad test, and
  not run on Windows)
  ([#16](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/16),
  [#17](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/17)).

### Fixed

- A pad that drives now rumbles with the game's vibration, at the force
  feedback strength; before, the vibration went to the wheel's haptic path,
  which a pad doesn't have, and was lost. Wheels keep their force feedback
  ([rea-launcher-sdk#7](https://github.com/akitaonrails/rea-launcher-sdk/issues/7)).
- The weekly upstream watch matches pcsx2x6's Linux AppImage and Windows 7z
  by pattern (`pcsx2x6-*-linux-appimage-x64-Qt.AppImage`,
  `pcsx2x6-*-windows-x64-Qt.7z`) instead of names with v0.2.22 baked in, which
  no newer release could match
  ([#16](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/16),
  [#17](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/17)).
- Maximum Tune 3 and 3DX+ on AMD or Intel graphics (Mesa): the dumps'
  effect shaders (`data/shader/*.fp`, `*.vp`: glow, blur, flare, radial
  blur, light trails, movies) are NVIDIA-only programs (`OPTION
  NV_fragment_program2` / `NV_vertex_program3`) that Mesa refuses, all 30 of
  them. When `cgc` (nvidia-cg-toolkit) is installed, the launcher now
  rebuilds them from the dumps' `.cg` sources into the runtime with the
  portable ARB profiles, as WanganArcadeLoader's own `start.sh` does; the
  dump is never written. Without `cgc` the shipped programs are kept and the
  launcher log says so. The runtime's `data/` and `data/shader/` are now
  real folders of links. Suspected cause of the in-game black flashes on a
  Radeon RX 9070 XT, not yet confirmed on AMD hardware
  ([#13](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/13)).

## 0.7.10 - 2026-12-06

### Fixed

- Maximum Tune 6, 6R and 6RR: the games' USB dongle scan walks every HID
  device on the PC and frees a stale pointer a second time when one of them
  cannot be opened or queried (heap corruption, `0xc0000374`). OpenParrot now
  makes that failure safe (`patches/openparrot/0004`,
  `patches/openparrot-wmmt/0004`). Found by reading the games' code; not yet
  confirmed on the Windows PC that reported the crash
  ([#3](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/3)).
- Maximum Tune 6RR: the launcher log now shows the game's own exit code
  (for example `0xc0000374`) instead of `1`, which OpenParrot_WMMT's loader
  always returned (`patches/openparrot-wmmt/0003`) (#3).
- Maximum Tune 6 and 6RR: an empty `AMCUS/dl_image` is created in the
  runtime when missing (never overwritten), so the Mucha daemon writes its own
  reserved block there instead of failing the download task and refusing the
  game ("Client is unauthenticated"). The 6R and 6RR dumps have no such file
  (#3).

## 0.7.9 - 2026-12-04

### Added

- Racing wheels (`rea-launcher-sdk v0.12.10`): when a racing wheel drives the
  car, the Controls tab now shows its live wheel layout (`Steer`, `Gas`,
  `Brake`, and every cabinet button) with interactive remapping across all 128
  SDL / `DIJOYSTATE2` buttons, steering and pedal axes, and separate USB pedal
  sets or button boxes (`Source::Aux`), saving to `wheel.ini`.

## 0.7.8 - 2026-12-04

### Changed

- Updated bundled Linux DXVK (`x64/d3d11.dll` and `dxgi.dll`) from `v3.1.1` to `v3.2` ([#9](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/9)).
- Updated bundled Linux Wine (`Kron4ek/Wine-Builds` WoW64) from `11.22` to `11.23` ([#10](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/10)).

## 0.7.7 - 2026-12-01

### Fixed

- Upgraded to `rea-launcher-sdk v0.12.8`: clicking the hub window's close
  button a second time while a session is stopping (or waiting 5 seconds if
  teardown hangs) now lets the window close instead of cancelling `WM_CLOSE`
  indefinitely ([#4](https://github.com/akitaonrails/rea-teknoparrot-wangan-series/issues/4)),
  and `watch-upstream.yml` now compares pre-release pins (such as `pcsx2x6`)
  against the newest non-draft release instead of older stable tags (#11, #12).

## 0.7.6 - 2026-11-23

### Changed

- Updated bundled Linux Wine from `11.21` to `11.22` (#5).
- Updated Proverb (`boot.elf` for Wangan Midnight R) from `nightly` to pinned release `v1.0.4` (#8).

## 0.7.5 - 2026-11-22

### Fixed

- Upgraded to `rea-launcher-sdk v0.12.7`: automatically falls back to the
  shared `wheel.ini` profile (`%LOCALAPPDATA%\rea\wheel.ini` on Windows,
  `~/.local/share/rea/wheel.ini` on Linux) when no per-launcher `wheel.ini`
  exists.

## 0.7.4 - 2026-11-21

### Fixed

- Maximum Tune 3 / 3DX+ (Linux N2): WanganArcadeLoader's input-block patch now
  decodes `Coin` (`Start` button → pulses WAL's `SERVICE` credit bit) and
  `Enter` (`A` button → digital gas/confirm).
- Upgraded to `rea-launcher-sdk v0.12.6`: `InputService` now uses
  `wheel::pick_wheel()` (preferring the haptic HID collection on
  multi-collection wheels like the Fanatec CSL DD), inspects the live post-pump
  axis state when SDL's initial sample arrives all-zero, and prefers a saved
  `wheel.ini` profile in the data folder when present.

## 0.7.1 - 2026-11-21

### Added

- Desktop shortcut icon: custom high-contrast 256×256 Wangan Midnight icon
  embedded in `wangan-launcher.exe` via `rea-launcher-build` and bundled with
  `wangan-launcher.desktop` in the Linux package.
- Weekly upstream component watch workflow (`watch-upstream.yml`).

### Fixed

- Windows unit test path separator in `wangan_r_runs_pcsx2x6_on_its_acgame_upscaled_for_the_window`.

## 0.7.0 - 2026-11-21

### Added

- Windows: unlocked **Wangan Midnight R** (`wangan-r`, Namco System 246) by
  bundling the official `pcsx2x6` v0.2.22 Windows x64 Qt build and Proverb
  `boot.elf`, launched with `-datapath` pointed at the game's isolated runtime.

### Fixed

- Windows: fixed `iauthdll.dll register failure` when launching `mt6` and
  `mt6rr` unelevated (#3). `patches/openparrot/0003-amauthd-hkcu-iauthdll-registration.patch`
  and `patches/openparrot-wmmt/0002-amauthd-hkcu-iauthdll-registration.patch`
  redirect `HKEY_CLASSES_ROOT` to `HKCU\Software\Classes` via
  `RegOverridePredefKey` during `DllRegisterServer()` and remove the blocking
  modal `MessageBox` on failure so `AMAuthd.exe` initializes cleanly without
  Administrator privileges.
- Windows: `end_helpers` now kills surviving helper groups before reaping them
  so a stuck helper cannot block session cleanup indefinitely, and `--check`
  no longer blocks on the single-instance lock when read-only (#4).
- Updated `rea-launcher-sdk` to v0.12.4 so wheel buttons (Start, Coin, face
  buttons) map automatically from `PadMap` and pedals re-guess on live axis
  state (rea-launcher-sdk#3).

## 0.6.2 - 2026-11-20

### Fixed

- Windows tests: expect the Windows-specific `mt1` pending reason in UI tests.

## 0.6.1 - 2026-11-20

### Fixed

- Windows: Maximum Tune 3.07 (`mt1`) now explains that no Chihiro emulator
  is bundled on Windows yet instead of blaming Wine (#2).
- Windows: updated `rea-launcher-sdk` to v0.12.2 so dumps on mapped network
  drives (`T:\...`) and UNC shares link cleanly via directory symlinks (or
  fall back to copying with a notice) instead of creating broken junctions
  (rea-launcher-sdk#2).

## 0.6.0 - 2026-11-20

### Added

- Games page: short trivia card over the top-right quarter of each game's
  hero art with release context and what sets each entry apart (5DX+, 6,
  6R, 6RR, etc.).

### Changed

- Updated rea-launcher-sdk to v0.12.1 (`HubBackend::blurb` hero trivia card
  and `Frame::dpad` support).

## 0.5.1 - 2026-11-19

### Fixed

- Maximum Tune 6RR: reverted native custom resolution (`RES=3840x2160`)
  back to 1360×768 upscaled by gamescope. OpenParrot_WMMT's `[Resolution]`
  patch resized the swapchain and 2D text but left the 3D scene stuck in
  the top-left corner.

## 0.5.0 - 2026-11-19

### Added

- Cards and saves now live in one backup-friendly folder per game
  (`saves/<game>/` inside the data folder), mirrored with each game's
  runtime before launch and after exit (older backups restored into
  `saves/<game>/` are kept, crashes recover on next launch, and
  `card.ini` is seeded once for ES3B titles; Wangan Midnight R's card
  is preserved across launches instead of reset).
- Maximum Tune 6RR now draws at your chosen render size (4K on a 4K
  screen with the Recommended look, or any size you pick in Settings /
  `--render`) through OpenParrot_WMMT's `[Resolution]` patch instead of
  staying at 1360×768 and relying on gamescope upscaling.

## 0.4.1 - 2026-11-19

### Fixed

- Linux: on an NVIDIA card under Wayland, gamescope 3.17 could crash a
  few seconds into a game (the window closed, often right as a race
  loaded). The game no longer goes through gamescope's Vulkan WSI layer;
  it shows through gamescope's own Xwayland instead.

### Changed

- Updated rea-launcher-sdk to v0.11.2: gamescope's WSI layer stays out
  of the game on Linux.

## 0.4.0 - 2026-11-19

### Added

- Controls: change a button. Choose a row of the pad layout (Gas,
  Brake, a cabinet button), then press the pad button or trigger it
  should use; Reset goes back to the launcher's layout. The layout is
  saved in the data folder's `controls.cfg` and used by the window and
  `--play`.

### Fixed

- Controls: pressing the pad's buttons to try them on the Controls page
  switched pages (LB/RB) or left it (B). The pad's presses now only light
  up the live check there; press Back and Start together to move through
  the menu with the pad, and "Test the pad" to try the buttons again (#1).
- A PXN wheel (the VD6 and other models with PXN's own USB ID) was
  listed as "Other" and nothing drove the car ("No controller"); it is a
  wheel now.

### Changed

- Updated rea-launcher-sdk to v0.11.1: PXN wheels (the VD6 and the older
  Lite Star models) are wheels, and the Controls page can test the pad.

## 0.3.1 - 2026-11-18

The first published release with everything in 0.3.0 below: 0.3.0 was
tagged, but its release build stopped on the dependency audit (the zip
advisories fixed here), so it was never published.

### Security

- The board-file search and Wangan R's dongle card read zip archives with
  zip 9.7 (was 2.6.1, with RUSTSEC-2026-0367, -0368, -0369, -0429, -0545
  and -0548). Entries are still read only up to the size they must have,
  and never unpacked to disk.

## 0.3.0 - 2026-11-18

### Fixed

- Closing the window while a game ran left the game, the I/O board and
  Wine running; a killed launcher did too. Both now end the whole session.
- On Windows the launcher no longer opens a black console window beside
  its own; commands still print to the terminal that started them.
- A second launcher no longer starts while one is open (`--list` still
  works beside it; `--list --library <folder>`, which writes, doesn't).
- Stopping a game tells the I/O board to quit only once the game has
  gone (or failed to stop politely), then ends Wine.
- A setting the launcher can't read (`fullscreen = off # mine`) stays as
  you wrote it; saving another setting no longer replaces it with the
  default. A settings file or `launcher.cfg` that can't be read is never
  overwritten, and a byte-order mark no longer hides the first key.
- The command line refuses options a game doesn't take (`--render` for
  the Maximum Tune 5-6RR games, gamescope's options on Windows), as the
  window shows them off.
- A folder with a stray file named like another game's main file no longer
  hides the game in it.
- A game folder on a drive that isn't plugged in no longer stops a game
  from starting (Linux), and with your home as a game folder
  (`--library ~`) the launcher's own folder stays writable.
- The Add files page no longer reads the board files at every frame.
- A tab click followed by a double click on a game no longer counts as a
  triple click: the game starts.
- Every copy in a game's runtime folder is writable (a read-only file in a
  dump broke the next start on Windows). On Windows a file in the runtime
  folder that differs from the dump's and wasn't copied there by the
  launcher (one the game wrote) is now kept as it is instead of being
  overwritten with the dump's.
- Errors before the window opens (a refused `--play`, another launcher
  open) are written to `launcher.log` and, when someone may be watching,
  shown in a message window.

### Added

- Looks: Original, Recommended and Steam Deck set the render size, the
  output size and the upscaler at once (window and `--look`). Until you
  choose a picture, a game uses the Recommended look for your screen (on
  a Steam Deck, the Steam Deck look), saved the first time the window or
  the Windows command line sees the screen. The Linux command line, which
  can't see it, uses the look for a 1920×1080 screen for that run only.
  `--look` followed by a picture flag (`--render`, `--output`,
  `--upscaler`) makes the picture custom.
- Every control of the window has an accessible name for screen readers.
- A settings row that is off says its whole reason (it was cut off on
  Windows).
- The running game has a Stop button, and closing the window while a game
  runs stops the game first.
- A game that closes by itself within seconds of its start says so, with
  the lines of its log that tell why.
- On Linux the game folders are bound read-only around the game when
  bubblewrap is installed.

### Changed

- The Barlow typefaces are inside the program; the packages no longer
  carry a `components/fonts` folder.
- `launcher.cfg` can name several game folders: `--library` (and the
  window's Game folders page) adds a folder instead of replacing the one
  before. The `library = …` line 0.2.0 wrote still reads.
- The command line is the hub family's: `--set <game> <options>` saves
  options (`--game` still works), `--check [<game>]` says whether a game
  could start without starting it, `--look`, `--key=value`, and the test
  options `--input-script` and `--seconds`. Exit codes: 0 done, 1 refused,
  2 bad command line.
- Each game's log (`<game>.log` in the data folder) starts afresh at every
  start.
- Updated rea-launcher-sdk to v0.10.0: the window, the command line, the
  library scan, the runtime folder, the game's processes and the input
  thread are now the SDK's TeknoParrot hub modules, shared with the
  Initial D, Nintendo and Sega launchers. The window keeps its look, its
  colours and its pages.

## 0.2.0 - 2026-11-17

### Added

- Wangan Midnight R (Namco System 246) plays on Linux through pcsx2x6,
  upscaled to fit the window (6× at 2160p), with the same pad and wheel
  controls as the other games. It needs the System 246 board files.
- Add files on a game's tile (or `wangan-launcher --add-files <folder>`)
  looks through a folder or zip and keeps only the board files whose size
  and SHA-1 match MAME's records, under any name. The launcher never
  downloads them.
- The I/O board gains a Chihiro mode (`wangan-io --chihiro`) for Maximum
  Tune 1, which stays off (its emulator freezes in most runs under Wine).

### Changed

- MT3/3DX+ draw at your output size when no render size is set.

## 0.1.0 - 2026-11-13

First release: Maximum Tune 3, 3DX+ (natively on Linux), 5, 5DX+, 6, 6R
and 6RR (OpenParrot under Wine, or directly on Windows) from one hub.
