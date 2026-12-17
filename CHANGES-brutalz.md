# brutalz changes

Base: larp-more-better v0.6.3 (`af6892c`, engine `e605cbd`), unchanged apart from what is listed here.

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
