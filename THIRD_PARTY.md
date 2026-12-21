# Third-party components and credits

Nothing from the games is in this repository or its packages. The player
points the launcher at their own dumps; the launcher reads them in place.

## Shipped with the launcher

| Component | What it does here | Licence | Source / pin |
|---|---|---|---|
| OpenParrot (teknogods) | Loader and game patches for Maximum Tune 5, 5DX+, 6, 6R (dongle/card emulation: owner decision 2026-11-13, see `docs/RESEARCH.md`) | GPL-3.0 | `OpenParrot64.dll`, `OpenParrotLoader64.exe` built in the release workflow with MSVC from fc8ba63 (`packaging/sources.sh`) + `patches/openparrot/0001-0005`; `iDmacDrv64.dll` from the release asset `OpenParrotx64.zip` sha256 `7da6b385b670734447fc1a56a13fb28361d517b0a4d7a56b24b2ec5c156ae5c0` (`packaging/components.pins`) |
| OpenParrot_WMMT (valkyrieasyraf) | The Maximum Tune 6RR module | GPL-3.0 | built the same way from a89d064 + `patches/openparrot-wmmt/0001-0005` |
| OpenBanapass (ProjectAsakura), as `bngrw.dll` in the OpenParrot package | Card reader stand-in | MIT | same archive |
| DXVK 3.2.1 | Direct3D 11 on Vulkan under Wine (Linux package) | zlib | `dxvk-3.2.1.tar.gz` sha256 `18798917339c189a6b310f7f72a52fb85bbffc3b2c947b7934b5d271e522405c` |
| WanganArcadeLoader (vixen256) | Runs Maximum Tune 3 / 3DX+ natively on Linux (dongle/card emulation: same owner decision) | GPL-3.0 | `libwal_3dxp.so` built from d3fc426 with `patches/wal/0001` (input block) by `scripts/build-wal.sh` on Debian bookworm; `libopenal.so`, `gamecontrollerdb.txt`, `tmp/` from release `0.5.1` `dist.zip` sha256 `3b04a845015caecbac610ec530cc35bd26ab4a1d2da718c9392fbb92bcbe66c1` |
| pcsx2x6 v0.4.0 (PS2Homebrew-arcade) | Runs Wangan Midnight R (Namco System 246); the Linux AppImage extracted, or the Windows 7z unpacked, into `components/pcsx2x6/app` | GPL-3.0; its card-printer font Kochi Gothic (`resources/fonts/kochi-gothic-subst.ttf`, Wada lab's font licence, freely redistributable) ships with its licence file `kochi-gothic-subst-license` beside it | `pcsx2x6-v0.4.0-linux-appimage-x64-Qt.AppImage` sha256 `cf216348c91b08b9ccf849887186b02c7accbcba0e1782df481429ffa12c00ee`, `pcsx2x6-v0.4.0-windows-x64-Qt.7z` sha256 `91ec48f3deab1aaab92f1353070b2f4cd6dbf3cdb3e36bc2a152af13cf18ca6b`; source: github.com/PS2Homebrew-arcade/pcsx2x6 tag `v0.4.0` (fceb2af) |
| Proverb (PS2Homebrew-arcade) | pcsx2x6's homebrew boot loader for Wangan Midnight R (`components/pcsx2x6/NM00005/boot.elf`) | AFL-3.0 | `bin/NM00005/boot.elf` from the `v1.0.4` release `proverb.zip` sha256 `f62543c96a109a7fdc387c4fc8e39b565509c7220df8a3664bbd478b50e12226` |
| Wine 11.23 (WineHQ; Kron4ek's portable WoW64 build) | Runs the Windows games on Linux (`components/wine` in the Linux package) | LGPL-2.1+ | `wine-11.23-amd64-wow64.tar.xz` sha256 `9f5cda8a0f5f8ca0e08337fd133952ae49f0eddf9f63a6879ccec47cdfcc294d`; source: unmodified WineHQ 11.23 |
| FFmpeg 4.4.5 (libavformat, libavcodec, libavutil) | Wine's movie demuxer (`winedmo`) links against FFmpeg 4; built without GPL parts or external libraries by `scripts/build-ffmpeg.sh` (`components/wine/lib/ffmpeg`) | LGPL-2.1+ | `ffmpeg-4.4.5.tar.xz` sha256 `f9514e0d3515aee5a271283df71636e1d1ff7274b15853bcd84e144be416ab07`; the tarball is in the release's source archive |
| NVIDIA Cg Toolkit 3.1 (April 2012), its compiler `cgc` only | Rebuilds Maximum Tune 3 / 3DX+'s NVIDIA-only effect shaders (`data/shader`) into portable ARB programs in the runtime, so they load on AMD and Intel graphics (`components/cg/cgc`, Linux package) | Proprietary, "License For Customer Use of NVIDIA Software" (shipped as `licenses/cg-toolkit/license.txt`). Clause 2.1.1 grants the right to "use, reproduce, distribute, publicly display and publicly perform the SOFTWARE"; its "No Modification" limitation reads "The SOFTWARE may be redistributed providing that distributed Cg compiler and runtime binaries are unmodified, except for decompression and compression." `cgc` ships byte for byte as in NVIDIA's archive, with the licence text and NVIDIA's notices intact; no reverse engineering, no rental | `Cg-3.1_April2012_x86_64.tgz` sha256 `e8ff01e6cc38d1b3fd56a083f5860737dbd2f319a39037528fb1a74a89ae9878` from developer.download.nvidia.com (`packaging/components.pins`); `usr/bin/cgc` sha256 `cea353a0c983244a5c324c0c804e55e730fa44fa9b5b1a6b02adf545cee35c68`. No source exists (closed, discontinued by NVIDIA in 2012) |
| SDL 3.4.22 | Pads, wheels and force feedback (including Nintendo Switch 2 Pro Controller support) | Zlib | Built from C source via `sdl3-sys` (`sdl3-src 3.4.22`) and statically linked into the launcher on Linux and Windows |
| libusb 1.0.30 | Dynamically loaded at runtime by SDL3 (`LoadLibrary` / `dlopen`) for USB HID controllers such as the Nintendo Switch 2 Pro Controller | LGPL-2.1-or-later (`licenses/libusb-COPYING.txt` in the Windows package) | Windows: `libusb-1.0.dll` built from the pinned `libusb-1.0.30.tar.bz2` release tarball (`sdk/packaging/sdl3.pins`); Linux: system `libusb-1.0.so.0` when installed |
| Barlow, Barlow Condensed (The Barlow Project Authors) | Interface typefaces, embedded in the program by rea-launcher-ui | SIL OFL 1.1 (`assets/fonts/OFL.txt`, shipped as `licenses/Barlow-OFL.txt`) | google/fonts `ofl/barlow`, `ofl/barlowcondensed` |

Corresponding source: every release has `WanganLauncher-<version>-source.tar.gz`
(`scripts/source-archive.sh`): this repository, the three GPL upstream
trees above at their pinned commits with our patches applied, and the
FFmpeg source.

## Code we ported or follow

| Project | What we took | Licence |
|---|---|---|
| TeknoParrotUI (teknogods; ProjectAsakura's fork of its source) | The Namco JVS I/O board replies, the Wangan control mapping and gear encoding, ported to Rust in `crates/wangan-jvs` | GPL-3.0 |
| TeknoParrotUI GameProfiles | Field lists of `teknoparrot.ini` for MT5–6RR (`crates/wangan-core/data/ini`) | GPL-3.0 |
| Wine (`wmvdecod`, `winegstreamer`) | Read to diagnose the movie crash; no code copied | LGPL-2.1 |

## Art

`assets/art/*.jpg` are original illustrations drawn by `scripts/art/scenes.py`
for this launcher (shapes and a fixed seed; no photos, no game files, no
official art). Licensed with the repository (GPL-3.0-or-later).

## Thanks

The Wangan Midnight emulation community, ProjectAsakura (OpenParrot fork,
Bayshore, OpenBanapass), vixen256 (WanganArcadeLoader), valkyrieasyraf
(OpenParrot_WMMT), PS2Homebrew-arcade (pcsx2x6), teknogods, and NVIDIA
(the Cg compiler).
