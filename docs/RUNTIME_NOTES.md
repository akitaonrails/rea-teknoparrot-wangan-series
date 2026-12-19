# Runtime notes

What was run against the real games, how, and what was seen. Observations
only; anything not listed here has **not** been verified.

Machine: Arch (Omarchy) host, `gaming` distrobox (docker network namespace),
NVIDIA RTX 5090, driver 615.78.08. Game runs are headless: `gamescope 3.17
--backend headless` inside the box, screenshots with `gamescopectl
screenshot`, key input with xdotool on gamescope's private Xwayland display
(never the desktop's). Probe scripts live in `.work/probe/` (not committed).

## Namco N2 — WanganArcadeLoader 0.5.1 (native Linux, no Wine)

Loader: `dist.zip` from release 0.5.1, SHA-256
`3b04a845015caecbac610ec530cc35bd26ab4a1d2da718c9392fbb92bcbe66c1`
(`libwal_3dxp.so`, `libopenal.so`, `gamecontrollerdb.txt`, templates).

Runtime layout that worked (the dump is never written):
- every top-level dump entry symlinked; `main` **copied** and made
  executable (MT3's `main` has no execute bit on the share);
- `libso/`: only real ELF libraries linked; the dump's lost symlinks
  (0-byte files in 3DX+, text stubs in MT3) ignored and each library's
  SONAME link rebuilt; the dump's `libstdc++`/`libz` left out so the system
  lib32 ones load (as the loader's own `start.sh` does);
- `tmp/` from the loader's template plus `sys_04.wav`; `config.toml`,
  `keyconfig.toml` in the runtime;
- `glfix/libGLX_nvidia.so.0 -> /usr/lib32/libGLX_nvidia.so.<ver>`: the box
  has the 32-bit NVIDIA GLX library only under its versioned name, and
  without the link glvnd would not pick NVIDIA.
- run: `env LC_ALL=C LD_LIBRARY_PATH=$RT/glfix:$RT:$RT/libso
  LD_PRELOAD=libwal_3dxp.so ./main` from the runtime folder.

| Check (2026-11-13) | MT3 (Export) | MT3DX+ (EXP) |
|---|---|---|
| Boots, GPU | yes, `libGLX_nvidia` mapped in `main` | yes, same |
| Resolution `width/height` 3840×2160 | yes (2026-11-14, through the launcher): `render destination width = 3840` in the game log, attract-mode 3D car with one-pixel edges in a 1:1 crop (`.work/out/mt3-4k-b/`) | full 16:9 frame at 3840×2160, sharp UI |
| 1280×720 | yes | yes |

Since 2026-11-14 an N2 game whose render size is unset draws at the output
size (4K by default), not 1280×720.
| Boot link screen skipped with View Change | yes | yes |
| Card creation (gas = Yes), brand/car/colour/transmission, name entry (wheel left/right + gas) | yes (Skyline GT-R) | yes (GT-R R35) |
| Story mode → level select → intro → **race on the Daikoku line** | yes | yes |
| Result screen | yes | yes |
| Keyboard input | only while the game window has X focus (loader checks `XGetInputFocus`); works after focusing | same |
| Gamepad (SDL) | **not yet tested** (needs a virtual pad; `/dev/uinput` is root-only here) | same |
| Wheel | not tested | not tested |
| Audio | not checked (headless, no sink) | not checked |
| Frame rate | not measured | not measured |
| Process cleanup after TERM to gamescope | no `main`/gamescope left (checked by exe path) | same |

Not usable: software GL under Xvfb segfaults early in boot (Mesa lib32) —
the loader needs a real GPU driver.

## Namco ES3B — OpenParrot + our I/O board (Wine 11.21, DXVK 3.1.1)

Loader: teknogods `OpenParrotx64.zip` (release tag `OpenParrotx64`, asset
built 2026-09-11, SHA-256
`7da6b385b670734447fc1a56a13fb28361d517b0a4d7a56b24b2ec5c156ae5c0`):
`OpenParrotLoader64.exe OpenParrot64 "<Z: path to wmn5r.exe>"` (the full
path is required: the loader takes the working directory from it).
DXVK 3.1.1 `d3d11.dll`/`dxgi.dll` beside the exe, `WINEDLLOVERRIDES=d3d11,dxgi=n,b`.
`teknoparrot.ini` written as TeknoParrotUI's `ConfigurationWriter` does.
Runtime: small top-level files copied (the game rewrites its `F*/G*` backup
files there), big files and data folders symlinked.

### Findings (MT5DX+ Export, `wmn5r.exe` 738e88b4…2b3a2a)

1. **Without an I/O board** the game stops at boot with *E0301 I/O error1 —
   Cannot find I/O board*. OpenParrot redirects the JVS port to
   `\\.\pipe\teknoparrot_jvs`; TeknoParrotUI normally answers it.
2. **`wangan-io.exe`** (this repository) answers it: reset, address,
   identity `NBGI.;NA-JV;Ver6.01;JPN,MK3100-1-NA-APR0-A01`, features,
   main-board id (`NBGI.;WinArc;Ver2.04;JPN`), then the steady poll
   `20 01 03 / 21 01 / 22 06 / 32 03 … / 70 15 00 FF`. Boot check passes.
3. **Movies crash the game** under stock Wine: the movie player asks
   `IMFSourceReader::SetCurrentMediaType` for RGB32; Wine's source hands
   out decoded YUV and finds no YUV→RGB32 decoder (`0xC00D5212`), the game
   asserts (`EXCEPTION_BREAKPOINT`). Two prefix settings fix it, both
   verified together:
   - `HKCU\Software\Wine\MediaFoundation\DisableGstByteStreamHandler=1`
     (REG_DWORD): Wine's FFmpeg-based `winedmo` source, which emits the
     compressed WMV2/WMV3 stream as Windows does;
   - add `{MFMediaType_Video, MFVideoFormat_RGB32}` to the registered
     `OutputTypes` of `HKLM\Software\Classes\MediaFoundation\Transforms\82d353df-90bd-4382-8bc2-3f6192b76e34`
     (WMVideo Decoder MFT). Wine's decoder accepts RGB32
     (`winegstreamer/video_decoder.c`, `wmv_decoder_output_types`), but
     `wmvdecod` registers RGB outputs only as the D3DFMT-style
     `DMOVideoFormat_RGB32`, so `MFTEnumEx(WMV→RGB32)` found nothing.
   With both, the intro movies, title and attract loop play.
4. **A full guest race works** with input from the block (gas, gears,
   steering): Banapass prompt (No) → car select (RX-8) → transmission →
   story episode 1 → intro → race on the Yokohama Minatomirai route, speed
   and gear on the HUD follow the inputs (61–85 km/h, 2nd gear).
5. **Stop order matters:** when the board exits while the game runs, the
   game shows *E0303 I/O error3 — Check I/O board connection*. The
   launcher must stop the game first, then the board.

GE-Proton 8-26 was tried for comparison: white screen and a page fault —
not used.

### Per game (2026-11-13, same setup; ini generated from TeknoParrot's GameProfile the way `ConfigurationWriter` writes it)

| Game | Result | Notes |
|---|---|---|
| MT5 (Japan 5.00) | **race played** | Japanese menus, episode 1, Yokohama route |
| MT5DX+ (Export) | **race played** | see above |
| MT6R (Japan) | **race played** | wheel range 20–236; no AMAuthd needed |
| MT6 (Export 1.03.04) | **blocked** | AMAuthd started first through the loader, as TeknoParrot does. A writable, empty `TP/` folder is required (OpenParrot redirects the game's save paths there); with it, boot and the Banapass prompt work. With `Banapass Connection=0` OpenParrot picks its *legacy* module, which crashes right after "Not Use Card": `SaveGameData()` in `WMMT6_LEG.cpp` calls `fwrite(carData, 1, 0xE0, file)` on the `FILE*` it closed a line earlier (should be `carSave`). With `Banapass Connection=1` the normal module stops at *E2212 STR PCB Link error* (steering board). Needs an OpenParrot build with the fix (MSVC toolchain). |
| MT6RR | not run | upstream OpenParrot has no 6RR module; valkyrieasyraf/OpenParrot_WMMT does (needs an MSVC build) |
| TeknoParrot core | not usable | `BudgieLoader.exe <game>` exits within seconds when started without TeknoParrotUI |

Runtime rules learned: dgVoodoo leftovers (`D3D8/D3D9/DDraw/D3DImm.dll`), `bngrw.dll(.bak)` from the dump and `[SYSTEM]`/`data_jp_ori` are left out; OpenParrot's own `bngrw.dll` (OpenBanapass) is used; `data_jp/network/` is copied (OpenParrot's WMMT6 module writes certificates there).

## Through the launcher (`wangan-launcher --play <game> --headless`, 2026-11-13)

Isolated data folder, the launcher's own Wine prefix (created on first
start with the two Media Foundation fixes), runtime built from the library
by edition hash, input block driven by `examples/drive` (`--no-input`).

| Game | Result |
|---|---|
| MT5DX+ | race played (104 km/h), steering input turned the car; clean exit |
| MT5 | race played (Galant, 104 km/h) |
| MT6R | race played (91 km/h) |
| MT3 | race played from the input block with the patched loader (`patches/wal`, `libwal_3dxp.so` b5bcd16f…f8a8): card creation, name entry by steering, story race, 103 km/h, steering |
| MT3DX+ | race played from the input block with the patched loader: manual gearbox 1→2→3 on the HUD, 108 km/h, steering both ways; card insert reloads the saved card |

gamescope's FSR output fails in the **headless** backend
(`SyncobjFdToHandle … failed to create fsr output`), so headless runs use
`upscaler = linear`. FSR/NIS on a real screen: **not yet verified**.
The first launcher build forgot WanganArcadeLoader's `keyconfig.toml`; the
loader panics without it (now always written, with a test).

## OpenParrot built from source (`scripts/build-openparrot.sh`, clang-cl + xwin SDK)

Reproducible builds (byte-identical twice). Patches: `patches/clang-cl/*`
(build-only), `patches/openparrot/0001-wmmt6-legacy-save-closed-file.patch`
(the `fwrite` on a closed `FILE*`).

| Build | OpenParrot64.dll SHA-256 |
|---|---|
| upstream fc8ba63 + fix | `1812cbbb92abef6acf5c97e6604ad158da11aecce80426e20a03236d3db16949` |
| valkyrieasyraf fork a89d064 | `9a922262a5a40b6c0c1c98b4714f33cc4e01102b2473abc1e5d1f2c56283537b` |

- MT5DX+ with the self-built upstream DLL: race played (regression OK).
- **MT6**: still crashes right after "Not Use Card", with the patched and
  the prebuilt DLL alike: access violation in Wine's ntdll relative-path
  code with a garbage current-directory pointer, the main thread on an
  unusual stack — memory corruption before any save (no `openprogress.sav`
  written, so the `fwrite` fix is real but not this crash). Suspect: the
  legacy module's load hooks (`imageBase+0x6C8818`, `+0x647FB0`); not proven.
- **MT6RR** with the fork DLL (`[Resolution] RES=1360x768`, AMAuthd first):
  boots (Rev 3.05.03, I/O OK), steering check stays "checking…", then
  *E0551*. The fork hooks COM3 for the steering board; nothing answers it.
  Like MT6's *E2212 STR PCB Link error*, this needs a steering-board
  emulator whose protocol we have not found documented.

## MT6 and 6RR fixed (2026-11-13)

- **MT6 root cause** (REA + diagnostic build): the game's boost.context
  `make_fcontext` (0x140CEE280) never initialises frame+0xB8;
  `jump_fcontext` (0x140CEE2F0) loads it into the TEB's `SubSystemTib`
  (gs:[0x18]). Windows ignores that field; Wine's ntdll uses it, when
  non-zero, to find the current directory. OpenParrot's legacy module runs
  `LoadGameData` inside a fresh coroutine, so its relative `fopen` faulted
  (logged: `slotB8=0x100`, `SubSystemTib=0x100`, then the AV at
  ntdll+0x5C0E6). Fix: `patches/openparrot/0002` hooks `make_fcontext`
  (found by a unique byte pattern) and zeroes the slot.
  Open: saves are written/read back without crashing, but the game does not
  yet show restored progress (it creates a new car each time).
- **6RR root cause**: with no `setting.lua.gz` the game writes defaults with
  `mForceFeedback = 1` (steering check waits for an FFB board on COM1,
  0x140742d18) and `mIcCardVender = 1` (IC-card vendor check NG → E0551 at
  0x140732970). `patches/openparrot-wmmt/0001` seeds the game's own default
  `setting.lua` with both at 0 when missing (never overwrites), and ports
  6R's terminal-link jump fix to 6RR (+0x744552 → +0x744627, original bytes
  checked). 6RR's module ignores TeknoParrot's FreePlay, so play is on
  credits: the launcher's Start button inserts a coin. AMAuthd is started
  first.
- **Through the launcher, silent** (`PULSE_SERVER`/`PIPEWIRE_REMOTE` pointed
  nowhere), components from the self-built DLLs: 6RR race 133 km/h, MT6 race
  104 km/h with steering, MT5 and 6R unchanged (races at 103 and 86 km/h).
  Screenshots `.work/out/batch-*/`.

## Release packages (CI-built, 2026-11-13)

Built by the release workflow (now `.github/workflows/build.yml`) from pinned sources (OpenParrot and
OpenParrot_WMMT with MSVC on a Windows runner; WanganArcadeLoader and the
launcher on Debian bookworm; portable Wine 11.21 with a minimal FFmpeg 4.4.5
for its `winedmo`). Played headless and silent:

| Package | Game | Result |
|---|---|---|
| Linux `.tar.gz`, unpacked, fresh data folder, bundled Wine | MT6 | race (96 km/h) with the CI-built DLL; bundled `winedmo.so` and `libavformat.so.58` loaded |
| same | MT3DX+ | race on the Daikoku line (92 km/h) with the CI-built loader |
| Windows `.zip`, run under Wine (Windows code path: board and loader started directly) | MT6 | race (105 km/h); leftovers in the runtime stopped on exit |
| Windows launcher (local build) under Wine | MT5DX+ | race (103 km/h); board quit after the game |

Not run: 6RR from the packages; the Windows build on a real Windows PC.

## Namco System 246: pcsx2x6 v0.2.22 (Wangan Midnight R, 2026-11-15)

pcsx2x6 `pcsx2x6-v0.2.22-linux-appimage-x64-Qt.AppImage` (sha256
a28e9354…255d), extracted, run natively in gamescope; Proverb `boot.elf`
from the `nightly` `proverb.zip` (sha256 ca1a6eae…7ed2). The owner's dump:
`wanganmr.zip` (MAME dongle files, SHA-1 matching MAME) and
`wanganmr/wmr1-a.chd`. BIOS: the owner's `r27v1602f.7d`, SHA-1 matching
MAME, added with `--add-files`.

| Check | Result |
|---|---|
| MAME 2 MiB BIOS named in `[Filenames] BIOS` | boots: `BIOS Found: COH-H System 246 Rack C 20021119-163841` |
| Dongle: `wmr1vera.ic002` pages interleaved with `_spr` spare bytes as `memcards/NM00005.ps2` (8,650,752 bytes) | `McdSlot 0 [File]: NM00005.ps2 [8 MB, Formatted]`; the game accepts it |
| CHD linked as `NM00005/NM00005.chd` | opened; attract mode, intro movies |
| Coin (`[JVS] Coin1`), Start, gas to decide | CREDIT(S) 2/1, car select (Skyline GT-R), shift select, name entry |
| **Race** | driven on the Shuto against a rival: gas held, 66–81 km/h, gear 2, steering; result screen (YOU LOSE) |
| `upscale_multiplier = 6` at 3840×2160 | 4K frame, geometry sharp in a 1:1 crop; the game is 4:3, pillarboxed |
| Escape (`[Hotkeys] ShutdownVM`) | game ends, launcher session ends with status 0, no pcsx2x6 left |
| Audio | not checked. With no sound server pcsx2x6 shows an error box over the game, so headless runs write `[SPU2/Output] Backend = Null` |
| Pad (SDL bindings in `[JVS]`) | **not yet tested** (keyboard bindings were used) |

Probe runs `.work/out/wmr-1…4`; through the launcher
(`--play wangan-r --headless --no-input`, silent) `.work/out/wmr-l1/`.

## Sega Chihiro: Cxbx-Reloaded CI-585c49a under Wine 11.21 (Maximum Tune 1, 2026-11-15)

Not playable yet. Probe only (`.work/c1/`, nothing wired into the
launcher). `CxbxReloaded-Release.zip` sha256 010d1e85…3bf43, portable
`settings.ini` beside the exe, the owner's four media-board files (MAME
SHA-1s) in `EmuMediaBoard/`, a probe prefix.

| Step | Result |
|---|---|
| vcrun2019 (MSVCP140 14.29) | crash `0xC0000005` inside `MSVCP140.dll` at start; this build needs the 2022 runtime |
| vcrun2022 + d3dcompiler_47 | starts; Chihiro detected from `boot.id` |
| Boot path | `cxbxr-ldr` writes `Partition2/3.bin` from `fpr21042`, then starts a **second** loader process on SEGABOOT and exits: the session must wait for the Wine server, not the first process |
| No sound device (silent test) | fatal "select a valid audio adapter"; an ALSA `null` PCM as Wine's audio device works and stays silent |
| SEGABOOT | draws ("Initializing media board"); once ended at *Error 22: communication error between main board and media board*, later runs passed it (timing) |
| Game `A\V307.xbe` | started by SEGABOOT, writes `backup_ram.bin` and `ic11`, but the screen stays black for 5 minutes |
| Without `boot.id` | not possible: Cxbx-R's media board aborts "Could not open Chihiro boot.id" |

Next to look at: what V307 waits for at the black screen (the dump
ships YACardEmu, a card-reader emulator on a named pipe; Cxbx-R's
media-board stub answers only some commands).

## Sega Chihiro: TeknoParrot's Cxbx-Reloaded fork under Wine 11.21 (Maximum Tune 1, 2026-11-16)

Boots and plays some of the time, freezes most of the time: **not
ready**. Probe only (`.work/c1/`). Emulator: TeknoParrot's
`cxbxr_1.0.0.20.zip` (`cxbxr-emu.dll` sha256 4396e61e…), built from
the public GPL-2.0 fork `ReaverTeknoGods/Cxbx-Reloaded` master
2ed90fe6 (2026-08-08, no newer commits on 2026-11-16). Upstream
CI-585c49a lacks the fork's MT1 symbol fixes, hence its black screen.

| Step | Result |
|---|---|
| Data layout | "TeknoParrot mode": `<exe>/TeknoParrot/settings.ini`, `EmuMediaBoard/fpr21042_m29w160et.bin`, `EmuMediaBoard/Chihiro/{ic10_g24lc64,pc20_g24lc64,ic11_24lc024}.bin`; per-game state under `TeknoParrot/Games/<key>/` |
| `beta.ini` beside the exe | `wmmt_device_poll_yield_ms=1` and `wmmt_gamepad_init_bypass=1` needed under Wine (both 0: black screen; yield only: white screen) |
| Card reader | the fork is a client of `\\.\pipe\YACardEmu`, connecting once: the dump's `YACardEmu.exe` (`targetdevice = C1231LR`, API bound to 127.0.0.1) must start first, else "Card writer error E55" |
| Controls | read only from the `TeknoParrot_JvsState` section; `wangan-io --chihiro` fills it from the launcher block: coins (CREDIT(S) 2/2), gas, wheel and the card screens work |
| Seen in the game | handle check, attract (Namco logo, Sofdec intro, ranking), Purchase card → brand → body color (Chaser) → transmission → time zone → C1 inbound race running (once) |
| Freeze | most runs stall on a black screen at the attract or right after the gas press: render thread idle, six emulator threads at ~50 % CPU each (also normal in good runs) |

Freeze rate, 75 s runs (coin at 35 s, gas at 45 s), "good" = card
screen shown by 65 s:

| beta.ini | good |
|---|---|
| shipped | 2/8 (and 1/4 in an earlier batch) |
| `apc_try_lock=1`, `timer_try_lock=0` | 0/8 |
| `apc_try_lock=1` | 1/4 |

Also no help: `periodic_irq10=1`; `cooperative_self_suspend=1` with
`notification_event_wait_recheck=1`; pinning to 4 cores (worse); the
card-reader thread's 1 s read timeout patched to INFINITE (0/4; the
card protocol going quiet is a symptom, it only stopped mid-command in
one of four hangs). winedbg attaching kills or freezes the game; gdb
inside the box attaches cleanly but cannot unwind past Wine's syscall
layer into the 32-bit code.

Building the fork with clang-cl + xwin gets through SDL, the loader
and XbSymbolDatabase after local fixes (case symlinks, no -Werror,
gnu C mode, CRT shims), then stops on 43 MSVC `__declspec(naked)`
functions mixing C and inline asm (`Direct3D9.cpp`, `EmuFS.cpp`):
a source build needs MSVC (Windows CI or msvc-wine). The fork's
scheduler/CRI trace (`scheduler_io_trace`) is compiled out of release
builds and would be the next tool.

## On the SDK's hub modules (2026-11-17)

The launcher moved onto rea-launcher-sdk's hub pieces (v0.10.0): the game's
processes are a `group` (Linux: gamescope's process group, every process
tagged `WANGAN_SESSION`, a sentinel for a killed launcher) run by
`supervise`; the session ends game first, then the board (quit byte), then
`wineserver -k`. The input block is written by the SDK's input thread
(`feeder`, the block as a hex line put in place by `input::BlockSink`).
Release build, headless (`--linux --play <game> --headless`), silent
(`PULSE_SERVER`/`PIPEWIRE_REMOTE` pointed nowhere), fresh data folder,
input from `--input-script` (taps of View and Enter, then gas and
steering). Box: gamescope 3.17, the box's Wine, NVIDIA RTX 5090.
"Left" counts the processes of the game's kind (gamescope, Wine, the
board, the game, the emulator, bwrap, sh) that appeared during the run
and were still there 3 s after it.

| Game (route) | Ended by | Result | Left |
|---|---|---|---|
| MT3DX+ (N2, WanganArcadeLoader) | Stop (`--seconds 105`, the window's Stop flag) | link screen skipped with View from the block, attract mode at 1920×1080 (the Recommended look with no screen known) | 0 |
| MT3DX+ | the game's window closing (TERM to gamescope at 40 s) | session ended at once, no "couldn't start" message (ran > 20 s) | 0 |
| MT3DX+ | launcher killed (KILL at 40 s) | the sentinel ended the session | 0 |
| Wangan R (System 246, pcsx2x6) | Stop at 60 s | Proverb boot, the game's intro movie | 0 |
| Wangan R | window closing at 60 s | pcsx2x6 shut down gracefully | 0 |
| Wangan R | launcher killed at 60 s | — | 0 |
| MT6 (ES3B, OpenParrot under Wine) | Stop at 150 s | Wine prefix created on first start, game connected to `wangan-io`, which answered its JVS polls; DXVK presenting at 1360×768 | 0 |
| MT6 | window closing at 90 s | as above; two short-lived processes named `main` seen during the window were not this session's (no MT6 process has that name) and were gone a moment later | 0 |
| MT6 | launcher killed at 90 s | the sentinel ended gamescope, the game, the board and Wine | 0 |

gamescope 3.17 crashes on its own way out after a TERM (`SIGSEGV` in the
leader's exit status, also seen by the Initial D launcher before this
change); nothing of the game is left. In these runs the quit byte came
300 ms after the polite stop and `wineserver -k` reached the board first
(no "quit requested" in its log); since then a Stop waits for the game to
go (up to 5 s) before the quit byte, and `wineserver -k` stays last.
Rerun with that order (MT6, Stop at 90 s, twice): 0 of the session's
processes left; still no "quit requested" line, because gamescope's
reaper ends everything it started (the board too) as it goes, before the
quit byte. A shell and a Wine set seen in one of those windows had no
link to this session (another program on the shared machine).

`--check` against the owner's library: every game but Maximum Tune 1 ok
(its emulator stays off).

Quit paths: the cabinets have no quit from the game menu (only the
operator's test menu), so a game ends by its window closing (the TERM to
gamescope above), by the launcher window's Stop or close button (closing
the window while a game runs is a Stop, then the window closes), or by
SIGINT/SIGTERM (Ctrl+C) to `wangan-launcher --play`, which sets the same
stop flag as `--seconds` above. No leftover processes in any of the runs.

Again on the SDK branch at 860e4da (bubblewrap `--ro-bind-try` with the
data folder bound back writable, the gear on Controls), each run's sound
into a private PulseAudio null sink (`PULSE_SINK`, removed after the run;
`pactl list short sink-inputs` checked during it), and the session's own
processes followed by ancestry while it ran:

| Game | Stop (`--seconds`) | Launcher killed | Session processes left | Streams |
|---|---|---|---|---|
| MT3DX+ | 45 s | 45 s | 0 / 0 | 1, on the run's null sink |
| Wangan R | 60 s | 60 s | 0 / 0 | none (pcsx2x6's null audio) |
| MT6 | 90 s | 90 s | 0 / 0 | 1, on the run's null sink |

The earlier runs pointed `PULSE_SERVER` nowhere instead; a game falling
back to ALSA could then still reach the default output, so the null sink
is the rule now.

## Gamescope WSI layer kept out (SDK v0.11.2, 2026-11-19)

The SDK's `gamescope::CommandLine` now starts the game with
`env ENABLE_GAMESCOPE_WSI=0 DISABLE_GAMESCOPE_WSI=1`: on NVIDIA under
Wayland, gamescope 3.17 crashed (`SIGSEGV` 3 to 6 s in) when 32-bit DXVK
presented through its Vulkan WSI layer (seen by the Sega launcher with the
same windowsarcadeloader + DXVK setup). Release build, headless, fresh data
folder, sound into a private PipeWire's null sink (one stream there during
the MT6 run), box gamescope 3.17 on an RTX 5090:

| Game | Stop (`--seconds`) | `[Gamescope WSI]` lines | Left |
|---|---|---|---|
| MT3DX+ (WanganArcadeLoader, OpenGL) | 70 s | 0 | 0 |
| MT6 (OpenParrot under Wine, DXVK 3.1.1 presenting, swapchain recreated once) | 100 s (79 s of game) | 0 | 0 |

The `SIGSEGV` in both exit statuses is gamescope's own crash on its way
out after the TERM (see above), not the game.

## 6RR native 4K — reverted (2026-11-19)

Tried `[Resolution] RES=3840x2160` + `[Graphics] Use Custom Resolution=1`
with `OpenParrot_WMMT`: DXVK creates a `3840x2160@60` swapchain and 2D
text fills the screen, **but the 3D render canvas stays 1360×768 in the
top-left corner** (seen on a real 4K screen in v0.5.0). Upstream
`OpenParrot` on 6R ignores `Use Custom Resolution=1` and stays at
`1368x768@60`. Reverted 6RR to `render_fixed() = true` (`1360×768`,
upscaled to 4K by gamescope FSR 1).

## Windows 11 heap crash in MT6/6R/6RR, issue #3 (2026-12-06)

Reported on Windows 11 build 26300 (ntdll 10.0.26100.10068), v0.7.9:
MT6, 6R and 6RR end 10-12 s in with `0xc0000374` at the same ntdll
offset; MT5 plays. The shared ntdll offset is where the heap manager
reports damage, not where it was done. No Windows machine here.

- **What only the MT6 family runs** (imports of the five ES3B exes): only
  MT6/6R/6RR import `SETUPAPI.dll` (and `bngrw.dll`, `Nbam_QR_Code.dll`)
  and carry `hid.dll`/`HidD_GetPreparsedData`/`GUID_DEVINTERFACE_HID`. The
  code (6RR `0x1409c26b0`, MT6 `0x1408bbfc0`, 6R `0x14098e760`) is the USB
  dongle scan, run when no "SafeNet Inc. USB Key" is found: every present
  HID interface is opened with no access, `HidD_GetPreparsedData` is called
  without checking the result, then `HidP_GetCaps` and
  `HidD_FreePreparsedData` on the uninitialised local. A failed call leaves
  that pointer as it was (Wine's and ReactOS's `hid.dll`), so the previous
  interface's block is freed twice. That depends on the PC's HID devices;
  the box shows no HID devices to Wine, so the loop never runs here.
  `patches/openparrot/0004` and `patches/openparrot-wmmt/0004` hook the
  three `hid.dll` exports so a failed call yields NULL and NULL is refused or
  ignored. Checked with a Wine test program that repeats the sequence on a
  device that cannot be opened (`.work/hidtest/`): without the hook the stale
  pointer survives, with it the pointer is NULL and nothing is freed.
  **Not confirmed as the reporter's crash.**
- **Heap checks under Wine** (`WINEDEBUG=warn+heap`, then IFEO
  `GlobalFlag=0x70` for `wmn6r.exe`: tail, free and parameter checking),
  90 s each, headless: MT6, 6R, 6RR boot to attract with no `heap` message.
- **Our patches** (read again for heap misuse): 0001 closes only the files
  it opened, 0002 writes one slot inside the 0x128-byte boost.context frame
  the game just made, 0003 opens and closes one registry key, the 6RR seed
  writes a static array with `fopen`/`fclose`. None allocates or frees heap
  memory the game sees.
- **After the fixes** (self-built DLLs with all patches, `+loaddll`,
  headless, 100 s each): MT6, 6R, 6RR boot and keep polling the I/O board
  to the end (`hid.dll` loaded by OpenParrot for the hooks); a fresh 6RR
  runtime got the empty `dl_image` from the launcher and Mucha filled it.
  Not run: a race, and anything on Windows.
- **Exit code**: OpenParrot_WMMT's loader (6RR) returned 1 whatever the game
  did; `patches/openparrot-wmmt/0003` returns the game process's exit code.
  Wine, stand-in game ending with `0xC0000374`/`0x2A`/`0`: before 1/1/1,
  after 116/42/0 (Linux shows the low byte). teknogods' loader (MT5-6R)
  already returned the code.
- **`AMCUS/dl_image`**: Mucha's reserved-block file
  (`dtcfg-dl_image_path=.\dl_image`, written into `AMConfig.ini` by both
  AMAuthd hooks). The MT6 dump's copy is 16 KiB of encrypted, cabinet-made
  state; its `muchacd.log` shows the first start with an empty file
  (`size=0`, "reservedblock is invalid") and later starts reading
  `size=16384`. 6RR without the file: `open error errno=2`, then "Client is
  unauthenticated". With an empty file (launcher, since this change): Mucha
  writes its 16384-byte block, reads it back on the next start, no
  unauthenticated error.

## DXVK 3.2.1 and pcsx2x6 v0.3.0 (2026-12-14, #14, #16, #17)

Release build of the launcher, `--linux --play <game> --headless --no-input
--seconds N`, components assembled by hand (the CI-built OpenParrot DLLs of
0.7.10, the release DLLs and AppImage of each version swapped in), a fresh
data folder, audio to a private null sink, the box's Wine.

| Run | Result |
|---|---|
| MT6, DXVK 3.2.1 (`x64/d3d11.dll` 6ddc278e…761a, `dxgi.dll` eeada6e9…e401) | log `DXVK: 3.2.1`, swapchain 1360×768, runs to the 60–90 s stop; screenshot at 60 s: the attract screen |
| MT5, DXVK 3.2.1 and 3.2, three runs each (A/B) | both run to the stop with the DXVK swapchain up (no screenshot taken) |
| Wangan R, pcsx2x6 v0.2.22 and v0.3.0 (A/B, 75–90 s) | `PCSX2x6 v0.3.0`, `BIOS Found: COH-H System 246 Rack C`, `McdSlot 0 [File]: NM00005.ps2 [8 MB, Formatted]`, CHD opened, `boot.elf` run, pads configured by the game; screenshot at 60 s: the same title screen on both versions |

The session's end status is often `signal: 11` on both sides of every A/B
(DXVK 3.1.1, 3.2 and 3.2.1; pcsx2x6 v0.2.22 and v0.3.0): gamescope itself
crashes in an exit handler after the launcher's SIGTERM (core dump stack:
`exit` → gamescope + 0x132a10 → unmapped address). The game had already
gone; no process was left over. Not caused by these updates.

Not run: a race, coins or a pad with either new version; the Windows
package; MT3/3DX+ (no DXVK there).

## N2 effect shaders on Mesa (#13, 2026-12-14)

Report: 3DX+ on Linux, Radeon RX 9070 XT, the picture going black and back
"like an impulse" in game; attract mode fine.

The N2 games load precompiled Cg programs from `data/shader/*.fp` / `*.vp`
(`data/shader/glow.fp` and the others are strings in `main`; the Cg
runtime loads them with `cgGLLoadProgram`). All 30 in the 3DX+ dump (and
MT3's) are NVIDIA assembly: `!!ARBfp1.0` / `OPTION NV_fragment_program2`
(`-profile fp40`, cgc 1.5) and `!!ARBvp1.0` / `OPTION NV_vertex_program3`
(`vp40`). WanganArcadeLoader 0.5.1's `start.sh` ("Recompile shaders for
non-nvidia cards") rebuilds them from the dump's 19 `.cg` files with
`cgc -profile arbfp1 … -entry p_main` / `arbvp1 … -entry v_main`; the
launcher, which never runs `start.sh` and linked `data/` to the dump, did
not, until this change.

Checked headless (no window), Mesa 26.3.1, nvidia-cg-toolkit 3.1-8's `cgc`
(Arch package, signature checked, unpacked into `.work/`, not installed;
since 0.8.1 the package bundles the same build, below):

| Check | Dump's programs | Rebuilt by `cgc` |
|---|---|---|
| `glProgramStringARB` in a surfaceless EGL context, llvmpipe (Mesa's ARB parser is core Mesa, the same for radeonsi and iris) | 30 of 30 refused: `invalid ARB fragment program option` / `vertex program option` | 38 of 38 load (19 sources × 2) |
| The game through the launcher, `--headless`, gamescope 3.17, Mesa llvmpipe (`__GLX_VENDOR_LIBRARY_NAME=mesa LIBGL_ALWAYS_SOFTWARE=1`), 1280×720, View tapped from an input script, `MESA_DEBUG=1`, 110 s | 9 098 each of `GL_INVALID_OPERATION in glProgramStringARB(invalid ARB fragment program option)`, `(… vertex program option)` and `glProgramString(bad program)`: the game retries the loads all through the attract | no Mesa error |
| Same, 180 s, screenshots at 50–170 s | attract plays (title, ranking, car scenes) | attract plays |

The runtime's `data/` and `data/shader/` are now real folders of links;
the session runs `cgc` (when on PATH) for every program that is still the
dump's, writes it to a temporary file in the runtime's shader folder and
renames it over the link (never through it; a linked shader folder is
refused). Without `cgc` the launcher log says so and the dump's programs
stay (NVIDIA reads them).

Not checked: the game on AMD or Intel hardware (llvmpipe is Mesa's software
driver), a race on Mesa, and whether the rebuilt programs change the
picture on NVIDIA (this box's 32-bit NVIDIA GL is 615.78.08 against a
620.85.02 kernel driver, so GLX context creation fails and the game can't
run on the GPU here: `GLFW Error: GLX: Failed to create context: BadValue`).
That the refused programs are the reporter's black flashes is likely, not
seen.

## Bundled `cgc` (#13, 2026-12-14)

The owner approved bundling the Cg compiler so players on AMD or Intel
graphics don't install `nvidia-cg-toolkit`. Only the Linux package ships
it: MT3/3DX+ are Linux games (`Route::NativeN2` is blocked on Windows), so
the Windows build never rebuilds shaders and needs no `cgc.exe`.

- **Pin**: `Cg-3.1_April2012_x86_64.tgz` from developer.download.nvidia.com,
  sha256 `e8ff01e6…9878` (md5 `88ba727c…4762`, the one Arch's PKGBUILD
  pins). The February 2012 archive (`Cg-3.1_February2012_x86_64.tgz`,
  sha256 `cbe55228…8e6f`) holds `cgc` 3.1.0010; April's is 3.1.0013, the
  last Cg release and the build v0.8.0 was checked with, so April is pinned.
- **What ships**: `usr/bin/cgc` only, byte for byte (sha256 `cea353a0…5c68`),
  as `components/cg/cgc`. Its `NEEDED` entries are `libc.so.6`,
  `ld-linux-x86-64.so.2`, `libm.so.6` and `libpthread.so.0`: it doesn't
  load `libCg.so`/`libCgGL.so` or any GL/GLUT library, so nothing else is
  needed (its newest symbol version is `GLIBC_2.2.5`; `ldd` in the `gaming` box,
  Arch, glibc 2.44: all resolved; `cgc -v` runs with
  an empty environment). The game's own 32-bit `libCg.so` stays the dump's.
- **Licence**: `usr/local/Cg/docs/license.txt` ("License For Customer Use
  of NVIDIA Software"), shipped as `licenses/cg-toolkit/license.txt`.
  2.1.1: "Customer may use, reproduce, distribute, publicly display and
  publicly perform the SOFTWARE." 2.1.2 No Modification: "The SOFTWARE may
  be redistributed providing that distributed Cg compiler and runtime
  binaries are unmodified, except for decompression and compression." The
  package copies `cgc` unmodified (not stripped), keeps the licence text and
  NVIDIA's notices; the other limitations (no reverse engineering, no
  rental, no support from NVIDIA) are about use, not shipping. February's
  and April's licence texts are identical.
- **Which `cgc`**: the bundled one first, else `cgc` on PATH (a build from
  source, or a package missing `components/cg`), else the dump's programs
  stay and the log says so. Bundled first because it is the build checked
  here and every distribution ships the same binary (Cg is discontinued), so
  an installed one can't be newer.

Checked headless, the bundled `cgc` (from the pinned archive) on both dumps,
read-only, output into `.work/`:

| Check | MT3 (Export) | MT3DX+ (EXP) |
|---|---|---|
| `.cg` sources rebuilt with `start.sh`'s arguments | 19 → 38 programs, 0 failures | 19 → 38, 0 failures |
| Rebuilt programs with an `OPTION NV_` line | 0 | 0 |
| `glProgramStringARB`, surfaceless EGL, Mesa 26.3.1 llvmpipe | 38 of 38 load | 38 of 38 load |
| The dump's own programs, same check | | 30 of 30 refused |
| Bundled `cgc`'s output against Arch's (stripped) build | 76 of 76 programs byte-identical | |

The launcher itself (debug build, `--linux --play mt3dxp --headless
--no-input`, `PATH=/usr/bin:/bin` with no `cgc` on it, `WANGAN_COMPONENTS`
with `cg/cgc` from the pinned archive, a fresh data folder, audio drivers
off): `launcher.log` says `shaders: 38 effect programs rebuilt with
…/components/cg/cgc for any graphics card`, the runtime's 30 `.fp`/`.vp`
plus the 8 new ones are real files, the dump's links stay for the `.cg`
sources. A second run (programs already rebuilt, cgc not run again) on
Mesa llvmpipe with `MESA_DEBUG=1`, 70 s: no `glProgramString` error in the
session log; with no input the game stayed on its link-check screen, so
this run is not the attract-mode comparison above (that one used Arch's
`cgc`, whose 76 programs are byte-identical to the bundled one's).

Not checked: the game on AMD or Intel hardware (still llvmpipe only), and
the mirror copy (`thirdparty` release), which has to be uploaded before the
fallback URL works.

## Pending hardware verification (`rea-launcher-sdk v0.17.0` and `#3`, 2026-12-19)

- Windows ES3B and MT5DX+ startup and authentication fixes (#3: `AMCUS/muchacd.log` `"Service started"` wait, 6RR `WritableConfig.ini` preservation/defaults and `getaddrinfo` host fallbacks, active local IPv4 substitution for MT6-family `RouterIP`/`NetworkIp`/`NetworkAdapterIP`, MT5/5DX+/6RR null-safe save pointers and static `std::string` IP storage, `MFStartup` `DebugBreak` bypass, and `OpenParrot_Cars`/`mileage.dat`/6RR root `./F*`/`./G*`/`./J*` save mirroring): verified by unit tests, patch application checks, and headless Wine tests; confirmation on a native Windows 11 PC is still pending.
- SDL 3.4.22 + `libusb 1.0.30` (`initial-d#32`) on a physical Nintendo Switch 2 Pro Controller (`057e:2069`) over USB, and visible desktop gameplay with focus-gated keyboard driving (`initial-d#34`).
