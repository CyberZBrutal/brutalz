# Credits and Build Lineage

## Upstream foundation

This project is a branch from [larp-frontier](https://git.gtahub.st/cuddlyblanket/larp-frontier) from CuddlyBlanket on Forgejo (not on github, but it is GPL-3.0-or-later). It is specifically on the 0.6 branch and is trying to be compatible with the 0.6 launcher specifically from larp-frontier (`3355eda`). It includes the Xbox Series GDK loader, some host modules, a d3d12 translation layer and a shader compiler.

## Release chain from `larp-frontier` (`3355eda`) to `v0.6.3`

The larp-more-better repository is a set of larp-frontier changes recorded in a series of commits from the base 3355eda commit.

Every tagged release, the full engine source is committed at the root of the repository and the launcher source is at launcher/

The BUILD.txt file is a text file that is included in Windows archived files that details the engine commit and SHA256SUMS.txt is another text file that has checksums of binaries.

| Release | Engine / tag commit | Crates and paths | Recorded changes on top of `larp-frontier` (`3355eda`) |
|---|---|---|---|
| `v0.6.0` | `fe98c7b` | `crates/larp-gpu/`, `crates/larp-shader/`, `crates/larp-hle/`, `launcher/` | Parallel four-packfile `cache-v06` precompilation, 8 to 10 GB VRAM streaming cap with WDDM spill guard, planar and interior mirror constant-binding recovery (`#22`), free core placement on Intel hybrid CPUs (`f10205c`), DLAA mip-bias cap (`#46`, `ea948d4`), submerged-volume column-partition fix (`#90`, `moistman7`), native `5120x2160` ultrawide (`#124`, `33b5dfc`), and standalone Rust Desktop Launcher (`launcher/`) |
| `v0.6.1` | `5d9aea1` | `crates/larp-gpu/`, `crates/larp-ingame-ui/`, `packaging/frontier-launcher/` | Dedicated present-queue and 10-bit HDR10 Quick Side Panel and HUD rendering, wrapping menu navigation, `tree_tessellation_enabled` defaulting to `off` (`030a9dd`), and live presented FPS with active frame generator in the compact HUD (`04952d1`) |
| `v0.6.2` | `47542cc` (`a712fff`) | `crates/larp-shader/`, `crates/larp-ingame-ui/`, `packaging/frontier-launcher/` | Opt-in controller `Start+Select` chord (`a88b126`), live-lane gating and 32-bit tile-flag reads in the four tiled shadow classifiers (`490c1c5`), single-wave shared-memory merge barriers (`4d2ba45`), `LARP_TILED_SHADOWS=stripped` dispatch order (`cfdb762`), and `shader_replace = auto` (`406c3b8`) |
| `v0.6.3` | `5c6340c` (`e605cbd`) | `crates/larp-shader/src/emit/`, `crates/larp-gpu/src/perf_flags.rs`, `launcher/compat/v0.6/` | Zero bundled replacement shaders (`bin\shader-replace\` removed), native `CS_SortRayTiles` (`a1bf269d5b19f025`) and `b1317a69b11072be` radix-sort translation (`c4b86a9`, `64b80db`, verified with `zecadinha` and `skodar`), and conservative default-off `LARP_HEAP_PASS_CLAIM`, `LARP_DEEP_BARRIERS` and `LARP_COPY_BATCH_BARRIERS` across engine and launchers (`e605cbd`) |

## Reproducing a release from source

Building from source is possible but it does require some specific things:
windows 10 or 11 64 bit
Visual studio 2022 build tools with c++ support
The windows sdk
rust 1.98.1. You can pin this version in rust-toolchain.toml file.

It seems that the bin/larp.exe binary is built for x86-64-v3 with the dist Cargo profile and the bin/larp-znver5.exe is built with znver5 and the release-znver5 profile.

This file is used to ensure parity between launcher/compat/v0.6/ and Desktop Launcher settings as well as pinning engine shas.

```powershell
# 1. Verify workspace tests
cargo test --workspace --locked

# 2. Build bin\larp.exe (x86-64-v3 Fat-LTO profile)
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3"
cargo build --profile dist --locked --target x86_64-pc-windows-msvc -p larp

# 3. Build bin\larp-znver5.exe (AMD Zen 5 Fat-LTO profile)
$env:RUSTFLAGS = "-C target-cpu=znver5"
cargo build --profile release-znver5 --locked --target x86_64-pc-windows-msvc -p larp

# 4. Test and build larp-launcher.exe
Set-Location launcher
Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
cargo test --locked --release
cargo build --locked --release --target x86_64-pc-windows-msvc -p larp-launcher
```

## From larp-more-better after v0.6.3

From larp-more-better v0.8.0 and v0.8.1 (GPL-3.0-or-later), ported into brutalz-0.7.7: the D16_S8 depth-bias scaling
(Beer's, `crates/larp-gpu/src/pipeline/host.rs`), the guard that keeps `taa = 0` from removing the camera jitter under
an external upscaler (`crates/larp-hle/src/settings.rs`), and the PS5 Pro preset's texture levels.

## From VODKA

[VODKA](https://github.com/skuza-oss/vodka) by skuza and contributors (GPL-3.0, also a fork of `larp`): the base of brutalz's DLSS 5 Neural Rendering, and the 25 replacement shaders of v0.7.7 in `packaging/shader-replace-vodka/`, shipped (19 unchanged, 4 with their inputs rebound, 2 with v0.9.0's local-light shadow fix, #4057 by Zedjones) in `bin\shader-replace\`.

Fixes of VODKA v0.9.0 ported or adapted into brutalz, with the people it names for them:

| Fix | From | Where |
|---|---|---|
| Lighting Part C waits for Part A1 (flickering shadows) | #3666, larp-more-better #245: @iPixzl, @ZakME | `apps/larp/src/subrender.rs` |
| Reflection lighting waits for its shared table (glass flicker at night) | #5123: @Baboi2 | `apps/larp/src/subrender.rs` |
| Barrier before distant window draws | #4360: @BUZZARDGTA, @Obuk0 | `crates/larp-gpu/src/barriers.rs`, `draw.rs` |
| Road material gradients (specks under headlights) | #1566: @rison1337 | `crates/larp-shader/src/emit/bitcode/opt/road.rs` |
| Hair colour tables read at recording (grey hair at 30 fps) | #1881, #4932: @sanleesam, @pedrovl97-netizen, @fromthemoonx, @1tsethan | `crates/larp-gpu/src/hairtables.rs` |
| Material masks' specular decode | #4684: @fromthemoonx | `packaging/shader-replace-vodka/` |
| Water in Ray Reconstruction's guides | VODKA, after larp-more-better | `crates/larp-gpu/src/rrwater.rs`, `rrdecode.rs` |
| Faint fades hidden until their variant is made | recompdev/tequila e3a51c1, e39ba54 | `crates/larp-gpu/src/draw.rs` |
| Raw mouse input taken back from overlays | #4069: @Gaetarra | `crates/larp-hle/src/modules/gameinput/rawowner.rs` |
| Ray-traced local shadows change at the next start (a crash) | #5185: @man4red | `crates/larp-game/src/settings.rs` |
| One thread at a time for a pipeline's first bind (NVIDIA driver crash) | #2656: HombaGay420 | `crates/larp-gpu/src/pipeline/host.rs` |
| Texture release after the flag 0x40 assertion | #4312: @smasimar | `apps/larp/src/mips.rs` |
| Null task queue handles; stale memory reservations | #5061: @Nik1313132; larp-more-better v0.8.0 | `crates/larp-hle/src/modules/xasync.rs`, `xmem.rs` |

Fixes of VODKA v0.9.1:

| Fix | From | Where |
|---|---|---|
| Two null objects in story missions | VODKA, after the LinkoArts fork of larp and clancy-larp by ka1qux | `crates/larp-loader/src/script_guard.rs` |
| Geometry whose first upload failed | #5129: Ibn-batutta | `crates/larp-gpu/src/pieces.rs` |
| Texture space looked for again after a refusal | #5377: Ibn-batutta | `crates/larp-gpu/src/texevents.rs` |
| HDR10 asked for twice | VODKA | `crates/larp-gpu/src/hdr.rs` |
| Slower look for controllers while none is there | #5225: HabibX34, tested by adwen-007 | `crates/larp-hle/src/modules/gameinput/sdl.rs` |

## From larp-more-better v0.9.1 and Vodka Continued 1.1.x

Both GPL-3.0-or-later. [Vodka Continued](https://codefloe.com/ClemEsBot1/vodka-continued) carries on VODKA.

| Fix | From | Where |
|---|---|---|
| Frame pools asked before their set-up, the frame stall break, missing script lists | Vodka Continued 2bfc261 by Sanjxz, after Darner by trustno1-coder | `crates/larp-loader/src/pool_guard.rs` |
| Particle dispatches held to a limit (device removed in explosions) | Vodka Continued #17, #25: samblian | `crates/larp-gpu/src/indirect.rs`, `draw.rs` |
| A pipeline's first bind waits for those with a shader in common | Vodka Continued 06f72da | `crates/larp-gpu/src/pipeline/host.rs` |
| The save's buffer deadline in milliseconds | larp-more-better v0.9.1 | `apps/larp/src/buffer_deadline.rs` |
| Eight slots for the audio commands of a frame | larp-more-better v0.9.1 | `apps/larp/src/audio_cmd_ring.rs` |
| Time limit a frame for texture level jobs | larp-more-better v0.9.1 | `apps/larp/src/mips.rs` |
| Borderless window in the picture's own shape, black behind it | larp-more-better v0.9.1 | `crates/larp-gpu/src/host.rs` |
| Reflex minimum queue time (off here) | larp-more-better v0.9.1 | `crates/larp-gpu/src/reflex.rs` |

## From Tequila v1.0.0

From recompdev/tequila v1.0.0 (GPL-3.0-or-later), its Classic engine, ported by hand.

| Fix | From | Where |
|---|---|---|
| The card's clocks kept up behind menus and black screens | recompdev/tequila v1.0.0 | `crates/larp-gpu/src/cardawake.rs`, `reflex.rs` |
| The tick held until the frame before it is ready (off here) | recompdev/tequila v1.0.0 | `crates/larp-gpu/src/tickhold.rs`, `reflex.rs` |
| A cap for the title's thread priorities (off here) | recompdev/tequila v1.0.0 | `crates/larp-hle/src/modules/placement.rs` |
| Precise short sleeps while loading (off here) | recompdev/tequila v1.0.0 | `crates/larp-hle/src/modules/waits.rs` |
| Parachute task without its object | recompdev/tequila v1.0.0 | `crates/larp-loader/src/parachute_guard.rs` |

## Small processors

| Change | From | Where |
|---|---|---|
| The game's world loader kept on time on up to 12 logical processors | Coroq 1.6.0 (`a56ff042`, `world_loader.rs`, `rounds.rs`), GPL-3.0-or-later | `apps/larp/src/world_loader.rs` |

## Image fixes from PengVIn, Coroq and larp-more-better

Found missing by photographing the same twelve places in each port, 2026-12-30.

| Fix | From | Where |
|---|---|---|
| Distant power cables keep their width and most of their pixels | PengVIn c9d6c639, the places as in recompdev/tequila v1.0.0; GPL-3.0-or-later | `crates/larp-shader/src/emit/by_hash/code.rs` |
| Windows at night, each with its own room and light instead of one white | Coroq 1.6.0 (`converts_unorm16`), GPL-3.0 | `crates/larp-shader/src/emit/lower/unorm16.rs` |
| Lamps past about 80 m light the ground, walls and mist again | larp-more-better v0.9.1, the programs found by PandaChanMan; GPL-3.0-or-later | `crates/larp-shader/src/emit/lower/cube_arrays.rs` |

## Weather

| Fix | From | Where |
|---|---|---|
| The weather and its season no longer stuck | larp-more-better v0.6.3, a community fix; GPL-3.0-or-later | `apps/larp/src/weather.rs` |
| Rain that falls when the weather is rain | larp-more-better v0.9.0, a community fix (GPL-3.0-or-later / MIT) | `apps/larp/src/rain.rs` |
| How hard it rains, and the dry edges of a shower | recompdev/tequila v1.1.0; GPL-3.0-or-later | `apps/larp/src/rain.rs` |
| Lamps of parks and paths that light the ground from afar | crsN's Nightlight Fix, by way of LarpSandwich Native and recompdev/tequila v1.1.0; GPL-3.0-or-later | `apps/larp/src/street_lamps.rs` |
| Varied weather | Beer 0.13.0 by Foxhound, as larp-more-better v0.9.0 has it built in; GPL-3.0-or-later | `crates/larp-weather` |

## Repairs of the title's code from Mandy

From MandyFR/mandy by OreoFR and its contributors (GPL-3.0-or-later), at `01b160811`, its classic engine. Mandy credits
underlight3d, KittenSX, Darner, LarpSandwich, Tequila, PengVIn, larpcity, WingVIn, clancy-larp and Xiaohu for places and
ideas among them. Each is written only where the title's code is the one expected, and has a switch
(`docs/environment-variables.md`).

| Fix | From | Where |
|---|---|---|
| 38 places where the title's own code crashes, answered | Mandy `01b160811` (`title_faults.rs`) | `crates/larp-loader/src/title_faults.rs` |
| Small water at the console's speed at any frame rate | Xiaohu 4.2.0 (larpxiaohu `2cd9da2`) by way of Mandy `01b160811` | `apps/larp/src/title_fixes.rs` |
| Phone photos without the flash on them; sun shadows of things just made; trees that stay until their stand-in; more than 255 doors in sight; "no model"; room for named things | Mandy `01b160811` | `apps/larp/src/title_fixes.rs` |
| The picture without its dark edges | larpcity/larp `e04f8f0a1` (`screenfx.rs`, by lysergia25) by way of Mandy `2881a7943` (`dark_edges.rs`) | `apps/larp/src/picture_values.rs` |
| Exposure eases as the phone comes out | Mandy `01b160811` | `apps/larp/src/phone_exposure.rs` |
| Small things near the player hold still | Mandy `01b160811` | `apps/larp/src/near_detail.rs` |
| Indirect light kept through a change of DLSS mode | Mandy `01b160811` | `apps/larp/src/world_light.rs` |
| Light cache cleared after a change of settings | Mandy `01b160811` | `apps/larp/src/light_cache.rs` |
| Glass seen from under water | Mandy `01b160811` | `apps/larp/src/glass_under_water.rs` |
| The frame rate scripts are told | Mandy `01b160811` | `apps/larp/src/script_rate.rs` |
| Pools and searches that hang or end the title | Mandy `01b160811` | `apps/larp/src/` `slot_pools.rs`, `spare_jobs.rs`, `list_search.rs`, `lists_of_returns.rs`, `early_heap.rs`, `missing_part.rs`, `old_page.rs` |

## Third-party notices

See [`LICENSE`](LICENSE) for the `GPL-3.0-or-later` license text and [`packaging/frontier-launcher/THIRD-PARTY.txt`](packaging/frontier-launcher/THIRD-PARTY.txt) for unmodified redistributable runtime libraries, statically linked open-source libraries (`libdeflate` 1.27 under `MIT`, `libopus` 1.5.2 under `BSD-3-Clause`) and `RenoDX` (`MIT`, Carlos Lopez / `clshortfuse` and contributors).
