# brutalz changes

Base: larp-more-better v0.6.3 (`af6892c`, engine `e605cbd`), unchanged apart from what is listed here.

## Unreleased
- Launcher, Setup tab: Download MFG Unlocker, the same pinned DLL VODKA installs (dashdogy/MFG-Unlocker 1.7.3,
  archive and DLL checked by SHA-256), put in `bin\mfg\MFGUnlocker.dll`. Launcher only: larp-more-better v0.6.3
  already loads that DLL before Streamline starts (`mfg_unlocker` Auto or On) and runs DLSS frame generation
  through Streamline up to 6x on RTX 20, 30 and 40. `mfg_unlocker = off` leaves it unloaded. Not needed on RTX 50.
- Checked on an RTX 4090 at 4K: started at 2x, F10 changed 2x, 3x, 4x, 5x, 6x and back while playing (the HUD read
  96, 185 and 260 fps at 2x, 4x and 6x); F3 (DLSS 5) still works with it loaded.
- Same 2x performance with and without it (ABBA, same save and route, 130 s windows): 45.3 and 45.6 fps of the
  title without the DLL, 45.7 and 45.7 with it; no hitches.

## brutalz-0.1 (2026-12-17)
- DLSS 5 Neural Rendering, from VODKA (`crates/larp-gpu/src/dlss/nr*`, `signcheck.rs`; authors bangforyourbuck-sudo,
  somacoder, Git-Uzair, morphberry, Giuseppe Barchetta, Jx275; GPL-3.0), as larp-brutal carried it:
  - The model runs on the finished picture at present, before frame generation, guided by the depth and motion
    vectors frame generation already gathers. RTX 50: NVIDIA's signed `dlss\nvngx_dlssnr.dll`; RTX 20/30/40: the
    hash-pinned openNR build in `dlss-nr-compat\`.
  - Settings `neural_rendering` (off by default) and `neural_rendering_scale` (100%, 75%, 50%, 25%), live in F10.
  - F3 switches it on or off in play, with a toast that says what happened: on, off, files not installed, needs the
    DLSS upscaler, or unavailable.
- Launcher: Setup tab Download DLSS 5 (pinned dlss-unlocked NR-v0.10.11, checked by SHA-256); the NVIDIA tab's
  DLSS 5 section drives the two settings; the wizard's DLSS 5 step downloads the same files; F3 listed among larp's keys.
- Measured on an RTX 4090 at 4K (DLSS Performance, FG 2x, unlimited, same save and camera route, 130 s windows,
  ABBA): larp-more-better v0.6.3 48.9 and 48.8 fps, brutalz with DLSS 5 off 48.8 and 48.7. DLSS 5 on at 100%:
  about 47 to 39 fps.
- Package: larp-more-better v0.6.3's release with brutalz's `bin\larp.exe`, `bin\launcher.ps1` and
  `bin\settings-template.ini`. Start it with `launcher.cmd`. Left out: `larp-launcher.exe` (it accepts only the
  official v0.6.3 files) and `larp-znver5.exe` (every CPU runs `bin\larp.exe`, x86-64-v3). No DLSS 5 files inside.
