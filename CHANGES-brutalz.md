# brutalz changes

Base: larp-more-better v0.6.3 (`af6892c`, engine `e605cbd`), unchanged apart from what is listed here.

## brutalz-0.8.7-teste1 (2027-01-01, test build)

For processors of up to 12 threads, such as the i5-12400F. On larger ones nothing changes.

- The game's thread that brings models and textures in is kept on time: once it is late by a frame of the console's it has
  the priority of the others until it has caught up (from Coroq 1.6.0; `CREDITS.md`). `LARP_WORLD_LOADER_PRIORITY=off`
  leaves it as it was.
- With that, processors of 10 to 15 threads record the frame on 6 threads (those of up to 12 had 5). Without it a sixth
  gave more frames by drawing 10% less of the scene.

Measured against 0.8.6 on an i9-14900K held to six cores, at 1080p, DLSS Balanced, Ray Reconstruction, no frame generation,
with as much drawn in each frame. Fast drive, three flights against two of 0.8.6: 44.5 to 47.2 frames a second, the slowest
1% from 30.9 to 34.9, stutters from 115 to 35 a minute. Dense streets, four against three: 42.4 to 44.1, 31.0 to 32.9, and
113 to 94 stutters, where single flights overlap. No gap in the sound in any. An i5's own cores are slower and its cache
smaller: not measured.

On the whole i9-14900K, where nothing of this turns on, it is level with 0.8.6 (4K, DLSS Balanced): 54.1 frames a second against
54.0 in dense streets, 53.7 against 53.6 on the fast drive.

## brutalz-0.8.6 (2027-01-01)

The picture at night, its edges, the textures, and the weather. The weather and the lamps were first in the test build
0.8.6-teste2.

Picture and launcher:

- Night Light (F10, Display & HDR, at once): a brighter night, from +0.5 to +3.0 stops, off by default. It is added to the
  game's own exposure before the tone mapping, so lamps, signs and sky keep their shape and black does not turn grey. It
  comes between half past six and eight in the evening and goes between four and half past five; the day measured the same
  with and without. `night_light`, `LARP_NIGHT_LIGHT`.
- Vignette (F10, Display & HDR, at once): off takes away the dark top, bottom and sides the game lays over its whole picture,
  by day and by night. On by default, as the game has it. Aiming and speed keep theirs. The launcher's Screen vignette, which
  left the top and bottom dark, now takes them too. From larpcity/larp by way of Mandy (`CREDITS.md`). `dark_edges`,
  `LARP_VIGNETTE=0`.
- Sharper textures with DLSS at Balanced and Quality: they get the whole of the sharpness the game asks for, which was eased
  before. At Balanced in 4K it is 8% more fine detail over twelve places (1% more flicker), and it cost nothing: 55.6 frames a
  second with it and 55.5 without on a fast drive, 56.0 and 56.0 over dense streets, the slowest 1% and the stutters alike
  (three flights each way on each). Performance, FSR, XeSS and Ray Reconstruction stay as they were. Texture sharpness in the
  classic menu still sets it by hand.
- `larp-launcher.exe` downloads the DLSS 5 files: Help & Tools, DLSS 5 files. It says whether they are installed. Before, it
  only offered them when DLSS 5 was switched on, and the button was in `launcher.cmd`.

Weather and lamps. In this build of the game 36 of the 43 kinds of wet weather have no rain in their data, and some a sunny sky, so
a rainy day could pass under the sun (Rockstar mended its weather in later versions). The stuck season and the weather locks
that missions leave behind were mended here already.

- Rain falls when the weather is rain, under clouds, outside missions and scenes (from larp-more-better v0.9.0; `CREDITS.md`).
  Seen in the game: the same spring shower had a blue sky before and a grey one now, and heavy rain a dark sky, mist and
  drops. The clouds take some 40 seconds to close. `LARP_RAIN_FIX=0` turns it off.
- It rains as hard as the game's own note on each weather says: a middling shower 0.4 where it was 0.2, rain 1.0 where it was
  0.6. It comes in later and ends sooner than the clouds do (both from Tequila v1.1.0; the second passed its tests and was not
  seen). Tequila's sky for it is off: it turned a shower's dark clouds white. `LARP_RAIN_SKY=1` turns it on.
- The lamps of parks and paths light the ground from afar too, out to 850 m (crsN's Nightlight Fix, by way of Tequila v1.1.0).
  Before, each stood on a dark spot until one came near. Streets and avenues looked the same in the photos. On a night flight
  over dense streets, three times each way, it cost nothing: 53.7 fps with and without. `LARP_STREET_LAMPS=0` turns it off.
- F10, Display & HDR: Weather. Story (as before, now with the rain) is the weather of the chapter reached. Varied is new, from
  Beer 0.13.0 by way of larp-more-better: about 40% of the time the story's weather, the rest clouds, rain and storms, with a
  hurricane now and then, and never in story missions. Game's own is the game as it is, faults and all. It takes a restart.
  Seen in the game: Varied took over the sky of a save in chapter 2. A whole spell of it, a hurricane and a mission were not.
- The log says the season, the chapter's, who holds the weather and what it is, each time one of them changes.

There is no tornado: none of the game's 168 weathers is one.

Speed, in two steps, at 4K with DLSS Balanced and no frame generation. Over dense streets a test build with the rain and the
varied weather drew 47.5 frames a second where 0.8.5 drew 47.8, seven flights each, with the slowest 1% alike (38.4). On a
fast drive this release, with Night Light at +2.0 and the vignette off, drew 55.2 over three flights where 0.8.6-teste2 drew
55.6 over four; the slowest 1% alike (42.3 and 42.4), and no more stutters. It was not flown against 0.8.5 in turns, and
nothing was measured while it rains.

Sharpening (F10) at 0.2 adds 10% more fine detail on top of the sharper textures, for 8% more flicker and 0.7 of a frame a
second; at 0.4 dark asphalt gets a grid that is not in the game. It stays off by default.

## brutalz-0.8.5 (2026-12-31)

Repairs of the title's own code, from Mandy (who made each: `CREDITS.md`). Most are for what the game counts in frames where
it means time, so they show on a PC that draws more than a console's 30. Each has a switch
(`docs/environment-variables.md`), and nothing is written where the game's code is not the one expected.

Picture:

- Photos of the phone no longer have the white flash on them. Seen in the game at some 70 frames a second: the darkest parts of
  a saved photo went from 51 to 10 (of 255).
- The game's own simulation of small water goes by the clock and not by the frame: counted at 60 frames a second, it ran 2.0
  times as fast. The waves one sees from the shore have another clock and look as before (filmed from 2, 16 and 40 metres), so
  this can only show in waves that somebody makes in the water, which was not seen.
- A thing that has just come into view or changed its detail no longer counts as having moved across the map, which could leave
  its ray-traced sun shadow as dots. On the route flown to look for it, the shadows were clean before and after.
- At tree quality high and ultra a tree stays until its flat stand-in is there. This shows only with `LARP_TREES_ABOVE_RETAIL=1`:
  without it tree quality is held at the game's own, where no tree vanishes. Ultra looked no better than that.
- The brightness no longer jumps as the phone comes out and goes away.
- Small things near the player no longer go for a picture at a time while the camera stands.
- Changing the upscaler or its quality no longer empties the indirect light, which left dark rooms for a second or two; and
  the light cache is cleared after a change of the graphics settings, as the game means to.
- Glass seen from under water shows what is behind it.

Crashes and hangs:

- 38 known places where the game's own code reads what is no longer there are answered, and the game goes on
  (`LARP_FAULT_GUARD=0` turns it off). The log names each the first time. 22 of them were made to fail in the running game, on
  foot and at the wheel, and it went on; with the guard off it closed at the first.
- More than 255 doors and windows in sight, or an empty pool of jobs, no longer stop the picture for good. More room for named
  things and for what a frame gives back.
- Without a frame rate limit the game's scripts hear 60 frames a second and not 1,000, so waits they count in frames end.

F10: Ray Reconstruction is on the first page, under Upscale Quality. It was only in Advanced (M), under Upscaling & FG. While
it is on, DLSS 5 in Pre-SR runs as Final, and DLSS 5 Mode says so: "Pre-SR (as Final)".

Speed is that of 0.8.4: eight flights over the city in turns, 50.6 frames a second against 50.7 and 38.2 against 38.5 in the
slowest 1% (RTX 4090, 4K, DLSS Balanced, DLSS 5, no frame generation).

## brutalz-0.8.4 (2026-12-31)

- F10, Frame Rate Limit now counts the frames on screen, generated ones included, which is the number F10's counter shows:
  120 with 3x is 40 frames drawn by the game. Up to 0.8.3 it counted only the game's own, so a limit of 60 or 120 did
  nothing visible when the card drew 45 and 3x showed 135.
- The limit never makes the game draw under 30 frames a second: the multiplier goes down instead. 60 with 3x shows 2x (30
  drawn, 60 shown), and 30 or 40 show no generated frames.
- Whoever had a limit together with frame generation sees fewer frames than before with the same number: for 60 drawn and
  120 shown, pick 120 with 2x. `LARP_FRAME_LIMIT_COUNTS=game` in env.ini goes back to counting the game's own.
- Seen on an RTX 4090 on a 144 Hz screen at 4K, flying fast over the city: 3x with a limit of 120 reaches the screen 119
  times a second, one every 7.4 to 9.6 ms; 3x with 60 does 60. HDR with it was not tested.

## brutalz-0.8.3 (2026-12-31)

- Frame generation: the scenery no longer flickers when driving fast on RTX 40. Two causes. larp's own path told DLSS the
  size of the motion vectors as a fraction of the picture instead of in pixels. And its own pacing showed the generated
  picture for almost no time with the card at 100%. The first is fixed; for the second, RTX 40 now uses NVIDIA's own path,
  Streamline, as the other cards did.
- RTX 40: 2x to 6x through Streamline with nothing to download. The built-in unlocker also opens the second check
  (`cap_mfg_gate`), which Streamline reads its limit from. (larp-more-better 0.9.1) This takes back the 0.7.5 choice of
  larp's own path for RTX 40. That path stays for FSR's and larp's own generators, when a Streamline file is missing, when
  the unlocker does not know the `nvngx_dlssg.dll` in use, and with `LARP_FG_BACKEND=native` in env.ini.
- F10, Frame Rate Limit: 40 and 240 added, and the text says what it counts: the frames the game itself draws. 60 with 2x
  shows up to 120. (larp-more-better)
- F10 no longer says that 3x with a limit of 60 leaves 20 real frames, nor offers to go back to 2x for it: it is 60 real
  ones. (larp-more-better took it out too)
- Seen on an RTX 4090 on a 144 Hz screen at 4K, a still scene: 2x shows about 103 pictures a second, 3x reaches the
  screen's 144, 3x with a limit of 40 shows 120 evenly. 5x and 6x without a limit go past the screen and leave pauses of
  about 21 ms. With frame generation off, speed is the same as 0.8.2. HDR with it was not tested.

## brutalz-0.8.2 (2026-12-31)

Fixes from other ports, read side by side with brutalz (who made each: `CREDITS.md`). Only the shaders concerned are
translated again; the rest of the shader cache stays.

Picture, seen against nine builds of eight other ports in the same places at 4K:

- Windows at night have their own light again. The number of each window's material was read one too low from a 16-bit
  image, so most took one and the same white. Fewer of them are lit now, the same ones as in five other ports. Not
  compared with a real Xbox. (Coroq)
- Lamps past about 80 m light their surroundings again, and signs that stayed dark are lit (`LARP_CUBE_ARRAYS=0` turns it
  off). (larp-more-better)
- Distant power cables are whole. (PengVIn, as in Tequila)
- With DLSS at native resolution, textures take the game's own sharpness: 6% more fine detail in twelve captures, no more
  flicker. `LARP_TEXTURE_BIAS=0.58` or `texture_bias = 0.5` is about as before. Other DLSS modes, Ray Reconstruction and
  the other upscalers are unchanged.
- Borderless on a screen that is not 16:9: the finished picture was shrunk and stretched back by Windows. The window now
  has the picture's own shape (`LARP_BORDERLESS_STRETCH=1` goes back). On a 4096x2160 screen, 30% more fine detail in
  twelve captures. No difference on a 16:9 screen. (larp-more-better)

Stability:

- Guards for title crashes, missing script lists and frame pools not set up yet; the save's deadline in milliseconds; an
  audio command ring of eight slots; a cap for the particles' sprite dispatches. (larp-more-better, Vodka Continued)
- The card is kept awake behind menus, and a guard for the parachute. (Tequila)
- Animated wallpapers no longer draw behind the game in borderless.

Options, off by default:

- `LARP_TICK_HOLD=auto`: with 2x frame generation the layer paces the game's ticks in place of the driver. 4K native, two
  runs each. Where Streamline spaces the generated frames itself (a 60 Hz screen that is not 16:9 here): 71.0 to 73.0 fps,
  frames 30% over their neighbours 58 to 12 a run, latency 46.5 to 50.1 ms. Where the driver spaces them (a 144 Hz 16:9
  screen): 73.3 to 76.7 fps, 5 to 10 a run, latency 45.2 to 49.6 ms. `=1` has it without frame generation too. (Tequila)
- `LARP_REFLEX_MIN_QUEUE=1`, `LARP_TITLE_PRIORITY_MAX` and `LARP_SHORT_SLEEP_HIRES`.

Measured on an RTX 4090 and i9-14900K at 4K native DLSS without frame generation, fast-drive (VIrage), 0.8.1 / this, five
runs each: 40.5 / 40.4 fps, 1% low 33.3 / 33.0, frames 30% over their neighbours 4.6 / 6.8 a run (3 to 11 from run to
run), latency 42.6 / 42.7 ms.

## brutalz-0.8.1 (2026-12-23)

Fixes from VODKA v0.9.1 (who made each: `CREDITS.md`). The shader cache stays as it is.

- Two crashes in story missions (title+0x3de5030 when the game console mission starts, title+0x4aad563 in an entity
  search): the script or the search goes on where it would without the missing object, instead of the game closing
  (`LARP_SCRIPT_GUARD=0` turns it off). Not played here: whether those missions can be finished afterwards is not known.
- Streamed geometry whose bytes could not go up to the card is served from the game's memory. It was drawn with whatever
  its place on the card had before.
- A texture upload is not lost when the card refuses it a new block and another thread made room meanwhile.
- HDR10 is asked for twice before the run stays in SDR.
- With no controller connected, one is looked for every 16 ms instead of every 1 ms. PlayStation controllers read by the
  native reader count as connected (in VODKA's version of this they would be read every 16 ms).
- Tried and left out, three runs each:
  - VODKA's order for the game's real-time storage reads: level at 4K. Held to six cores, the slowest 5% of the reads
    took 40 ms instead of 26, with 40 frames 30% over their neighbours instead of 33.
  - Its raised priority for two storage readers: 71 such frames instead of 33 on six cores.
  - The motion of reflections for Ray Reconstruction (`GBuffer.SpecularMvec`): no difference on night water at two camera
    speeds, two pairs of captures each.
- Already here in another form: the road's rings under headlights, the dark 8x8 blocks of local shadows (VODKA's come from
  its replacement shaders, brutalz translates the game's) and the saved draw distance on load.
- Measured on an RTX 4090 and i9-14900K at 4K native DLSS, fast-drive (VIrage), 0.8.0 (four runs) / this (three): 40.0 /
  40.1 fps, 1% low 32.9 / 33.0, frames 30% over their neighbours 4.8 / 4.7 a run, latency 43.0 / 43.1 ms.

## brutalz-0.8.0 (2026-12-22)

Fixes from VODKA v0.9.0 that brutalz was missing (who made each: `CREDITS.md`). None changes the shader cache but for the
one road program: its other 25,000 translations stay as they are.

- Lights and reflections at night: in the four-way lighting split Part C now waits for Part A1 (flickering shadows;
  `LARP_LIGHTING_A1_SYNC=0` turns it off), and the reflection lighting waits for the table it shares with Part A2
  (building glass flickered).
- Reflections and materials: `f0c91b4d2578f5bf`, taken from VODKA v0.7.7, decoded the specular colour as x^2 (2 - x)
  where the title has x^2 (2 - x^2).
- Distant windows could stay white or flash at night: a barrier before their indirect draws (`LARP_WINDOW_FENCE=0`).
- Asphalt no longer flashes with single dark pixels under headlights: the road's normals get gradients from where their
  coordinates join.
- Water with DLSS Ray Reconstruction: its surface joins the guides, so what it reflects is cleaned as a reflection
  (`LARP_RR_WATER=0`). In a night scene by a bridge the reflections flickered 7 to 9% less (two pairs of captures).
- Hair colours are read when the copy is recorded: hair could flash grey with the game held at 30 fps.
- Characters and distant models at the faint end of a fade no longer flash in whole while their pipeline is made.
- Mouse: the raw input is taken back after an overlay (NVIDIA's, for one) took it.
- Stability: a pipeline's first bind runs on one thread at a time (a crash inside NVIDIA's driver,
  `LARP_PSO_FIRST_BIND_LOCK=0`); ray-traced local shadows change at the next start; a texture release goes on after the
  title's flag 0x40 assertion; null task queue handles; stale memory reservations.
- Measured on an RTX 4090 and i9-14900K at 4K native DLSS, fast-drive (VIrage), three runs each, 0.7.9 / this: 40.2 /
  40.3 fps, 1% low 33.0 / 33.0, frames 30% over their neighbours 5.0 / 8.3 a run, latency 42.9 / 42.8 ms. With the game
  held to six cores of the i9 at 1080p: 40.2 / 40.0 fps, 1% low 29.0 / 30.1, 52 / 33 such frames.
- Left out: VODKA's frame pacer (fewer long frames than without it there, but 3 ms more latency and still more of them
  than here), its fix for global illumination after Ultra (RT Ultra's own guards hook the same function), and the
  lighting split's wait for Part A2 (`LARP_LIGHTING_3WAY_SYNC=past46`: more stutters on six cores).

## brutalz-0.7.9 (2026-12-22)

- F10: Upscale Quality works while DLSS Ray Reconstruction is on, as the PS5 Pro and High End PC presets set it.
  Ray Reconstruction takes its render size from a mode of its own (`rr_mode`), so the pick was saved and changed
  nothing in the picture until the Upscaler row was changed, which turns Ray Reconstruction off. A pick now sets both
  modes, the row shows the one in use, and the linked rows of the menu follow each other
  (`crates/larp-hle/src/settings/menu.rs`, `settings/overlay.rs`, `crates/larp-ingame-ui/src/shell.rs`).
- Checked in the game with DLSS, frame generation, DLSS 5 and Ray Reconstruction: the render size follows each pick
  within about 3 seconds. Before, with Ray Reconstruction, it stayed at 2224 pixels wide through four picks.
- Nothing else changed in the engine; speed is meant to be that of 0.7.8 (not measured again).

## brutalz-0.7.8 (2026-12-22)

- Smoother frames and about 1 ms less latency. Once a frame one recording thread brought the view heap's changed
  buffer views (about 1,200 in a city flight, 1.3 to 2.1 ms) up to date while three or four others stood at its lock.
  The waiting threads now take blocks of that work and go on as soon as every view is ready
  (`crates/larp-gpu/src/passhelp.rs`). What the pass leaves is the same. `LARP_HEAP_PASS_HELP=0` turns it off.
- `larp.exe` is compiled with a profile of the game running (PGO, from five VIrage flights), as larp-more-better's
  own releases are.
- Measured on an RTX 4090 and i9-14900K at 4K native DLSS, fast-drive (VIrage), 0.7.7 (3 runs) against 0.7.8 (4 runs):
  40.7 / 40.9 fps, 1% low 33.1 / 33.6, frames 30% over their neighbours 6.7 / 4.0 a run, latency 43.3 / 42.3 ms, its
  99th percentile 55.3 / 53.1 ms. With the game held to six cores of the i9, PGO gave 2% more fps (39.5 / 40.3).
- Tried and left out: `LARP_CORES=fast` and `LARP_SMT_POLICY=hybrid-auto` (more stutters), Reflex without its sleep
  (2 fps for 8.6 ms of latency), async compute off, `LARP_HEAP_AHEAD` and `LARP_HEAP_PASS_CLAIM` (smoother, but they can
  show a frame's old data), more recording threads on 12-thread processors (higher fps only because the game then drew
  less of the scene).

## brutalz-0.7.7 (2026-12-21)

- Headlight shadows no longer ripple. The title's 16-bit depth with stencil is hosted as D24_UNORM_S8_UINT, so one
  step of its depth bias is 256 steps on the PC; the bias now scales with the format (Beer's D16_S8 depth-bias scaling,
  from larp-more-better v0.8.1). `LARP_D16_BIAS=0` keeps the title's bias.
- Ray-traced shadows of local lights: the two VODKA shaders brutalz ships for them added the nine shadow samples
  without averaging them, which made 8x8 blocks and the denoiser's blowups. They now divide by 9 (VODKA v0.9.0's fix,
  #4057 by Zedjones).
- `taa = 0` is ignored while DLSS, FSR or XeSS upscales: it also took away the camera jitter those need (from
  larp-more-better v0.8.0). `LARP_BYPASS_GAME_TAA=1` still forces it.
- PS5 Pro preset: sharper textures, as in larp-more-better v0.8.1. Texture streaming high (was medium), people and
  their props ultra (was high, below the game's own ultra), weapons high (was medium), in launcher.cmd's preset and in
  larp-launcher.exe's signed v0.6 plan (signed again with brutalz's key).
- Measured on an RTX 4090 at 4K native DLSS, fast-drive (VIrage), against 0.7.6's code: the same speed and smoothness
  (40.8 fps, 1% low 33.4 with all changes; the shadow shaders 40.0 vs 40.3 fps over three runs each; the PS5 Pro
  textures 34.9 fps both and the same card memory with the card held to about 16 GB).
- Tried and left out, as they did not help here: Reflex's simulation ending at the first heap flip (no change in
  latency), and larp-more-better v0.8.1's repair of incomplete streamed textures (the case never came up in about 600
  runs, even with the card held to 12 GB, and stutters went from 3.5 to 6.8).

## brutalz-0.7.6 (2026-12-20)

- launcher.cmd: a preset picked by itself no longer goes above the monitor. On a fresh install, cards with up to
  8.5 GB get the Series S preset (2560x1440) and up to 6.5 GB the Low-End one (1920x1080), whatever the monitor:
  on a 1080p monitor the game drew 2560x1440 that the screen cannot show. Now the size gives way to the monitor's,
  or to the biggest of the game's own sizes that fits (a 1600x900 or 1366x768 monitor takes 1280x720, as a Series S
  takes no other). This also holds when `data\` and an older `options.ini` were copied from an earlier version. A size
  written in options.ini on purpose, and a preset picked by hand, stay. larp-launcher.exe picks no preset by itself.
- Launcher tests: the script count includes dlss5.ps1 (it was never parsed), and the core placement test keeps
  LARP_CORES on Windows. All 140 pass.
- Unchanged from 0.7.5: bin/larp.exe and larp-launcher.exe (same files), so speed and controls are those of 0.7.5.
- Checked: the nine resolution cases in the launcher tests, through launch.ps1's own preset code; the game started
  from the package with the validation script. Not checked in the game: the automatic preset itself (the test PC has
  a 24 GB card and a 4K monitor, where no preset is picked by itself).

## brutalz-0.7.5 (2026-12-20)
- RTX 40: **frame generation 3x to 6x works without MFG Unlocker.** Without its DLL, F10 offered 3x and up, but
  Streamline's DLSS-G answered "invalid state" and stayed at 2x without a word. On RTX 40 without the DLL, both
  launchers (`launch.ps1` and `larp-launcher.exe`, which picks the backend by itself) now pick larp's own DLSS frame generation (`LARP_FG_BACKEND=native`), whose built-in Ada unlocker (from
  larp-more-better) makes 2x to 6x. With the DLL, or with `LARP_FG_BACKEND` set, nothing changes.
- MFG Unlocker's own menu no longer opens over the game the first time and keeps the keyboard: both launchers (and
  launcher.cmd's download) write `bin\RTX40MFG-UI.ini` with the menu recorded as shown, when the file is not there
  yet. Backspace still opens it.
- F10 says when Streamline's DLSS-G gave fewer generated frames than asked for (RTX 20 and 30 without MFG Unlocker),
  and that MFG Unlocker gives 3x and up. Before, it said the built-in unlocker was active up to 6x.
- **The game follows the monitor's size by default.** Before, a new install ran at the game's own default, 4K, on any
  monitor. Both launchers already measure the primary monitor in real pixels (the card's own list of outputs in
  larp-launcher.exe, the screen in launcher.cmd); `resolution = monitor` (Output resolution from = This monitor) is now
  the shipped value. Following the monitor, a size in settings.ini bigger than the monitor (a settings.ini brought from
  a 4K PC) gives way to the monitor's. A size picked on purpose, or the High End PC, XSX and Series S presets, stay.
- larp-launcher.exe carries larp-more-better v0.6's launcher plan as signed data (`launcher/compat/v0.6`). The plan's
  shipped resolution is now `monitor` and three of its RTX 40 parity cases expect the native backend; the files are
  signed again with brutalz's own key (`fixture.pub`), as any change to them breaks the old signature.
- README brought up to date.
- Checked on an RTX 4090 at 4K (i9-14900K) with the validation script: all 100 checks pass with MFG Unlocker installed
  (Streamline, 2x / 3x / 4x as before, its menu stays closed). Without it: 2x, 3x and 4x read 118, 169 and 194 fps on
  screen (60, 56 and 54 fps of the game), and switching off works. A capture of the screen showed the frames made by
  larp's own path differ from one another (none repeated).
- Not checked in the game: the resolution rule (the test PC's monitor is 4K; covered by tests in both launchers),
  RTX 20, 30 and 50 cards.

## brutalz-0.7.4 (2026-12-20)
- Fixed: a frame rate limit picked in F10 did not last. The next time the game applied its display settings (switching
  motion blur, for one) it went back to 60 fps, while the menu still said Unlimited or 120. The limit picked in F10 now
  stays until another one is picked, as the one in settings.ini already did. The fault came with larp-more-better.
- The programs no longer hold folder names of the PC they were built on.
- Everything else is the same as in 0.7.3.

## brutalz-0.7.3 (2026-12-20)
- Fewer stutters. Two places where the processor waited inside a frame are gone:
  - The game reads back a few very small textures while it plays, and each read waited 6 to 17 ms for the card. Loaded
    textures of one level, uncompressed and up to 64 KB now keep their bytes in memory, and the read is served from
    there (`LARP_SMALL_TEXTURE_BYTES`, `0` = off).
  - Video memory no longer in use was freed in the middle of a frame, with the threads that record it waiting. A
    background thread frees it now (`LARP_REAP_MEMORY`, `0` = off).
- Measured against 0.7.2 with VIrage's fast road flight (RTX 4090, i9-14900K, native 4K, no frame generation, DLSS 5
  off, three runs each, alternated), averages per 172 s run: frames at least 30% longer than their neighbours 18.7 -> 8.3,
  at least 50% longer 5.0 -> 1.3, longest frame 41.9 -> 37.2 ms, 1% low 30.7 -> 31.7, p99.9 35.3 -> 33.1 ms. Average fps
  (40.7 -> 40.6) and latency (43.4 -> 43.7 ms) are the same. Runs differ a lot: 8 to 27 such frames in 0.7.2, 7 to 10 here.
- Stutters were measured on that road only, the route with the most of them, and on an RTX 4090 only.
- What is left is mild and comes while the map is being unpacked. One 80 ms frame seen once in testing, when a new 32 MB
  upload buffer was made, is not addressed.
- Shaders and presets are the ones of 0.7.2.

## brutalz-0.7.2 (2026-12-19)
- Faster where the card is the limit: shaders reach their inputs by shorter paths.
  - Pixel shaders of screen passes read their textures and read-only buffers from root tables, not through the heap
    (`LARP_DIRECT_SRVS_PS`, `0` = off). Those passes and the longest scene materials get up to 4 constant buffers as
    root views (`LARP_GFX_ULDC_PS_S2_CAP`, `0` = off; `LARP_GFX_ULDC_PS_S2_SCREEN`).
  - A shader reads its interpolated inputs where they are first needed (`LARP_SHADER_SINK_INPUTS`, `0` = off).
  - 4 more VODKA v0.7.7 shaders (screen-space GI, its temporal pass, material masks), with their inputs rebound to
    brutalz's layout: 25 now. `.promo` files next to them say what each needs; when the engine's own translation does
    not match, the replacement is refused. `shader_replace = off` in options.ini goes back.
- Measured against 0.7.1 with VIrage (RTX 4090, i9-14900K, native 4K, no frame generation, DLSS 5 off, road flight by day
  and by night, three runs each, alternated): fps 40.2 -> 42.1, 1% low 36.1 -> 38.5, p99 frame time 27.7 -> 26.0 ms, latency
  39.9 -> 37.9 ms. The finished package, two runs each: 40.6 -> 42.3 fps, 1% low 37.0 -> 38.0,
  p99 27.0 -> 26.3 ms, latency 39.2 -> 38.4 ms. No loss measured where the processor is the
  limit. Photos at the same moments of the flight
  look the same apart from the traffic, which changes from run to run.
- Only an RTX 4090 was tested.
- Shaders and pipelines are made again on the first start, as the translator changed.

## brutalz-0.7.1 (2026-12-19)
- Fixed: **on mouse and keyboard, the mouse buttons were gas and brake, and W / S did nothing at the wheel.** The
  bundled `bindings.ini` already gave the pedals to W / S and the left button to the weapon, but the engine follows
  that only with `keyboard_driving` on, which larp-more-better leaves off. It is on by default now, also for a
  `bindings.ini` kept from before. Off: `keyboard_driving = 0`, or F10 > Controls > Vehicle.
- R reloads (the `INPUT_RELOAD` line was never read), and at the wheel G is the horn. H, the headlights, works at
  the wheel now, as it needs keyboard driving too.
- Checked in the game, in a car: W, S, the two mouse buttons and H. R and G only by tests.
- Still not read from `bindings.ini`: the other `INPUT_` lines (V camera, G quick throw, X shoulder, comma / period
  radio, weapon slots, aircraft). Aiming from a car stays on Tab. In aircraft the mouse buttons are still the throttle.

## brutalz-0.7 (2026-12-19)
- brutalz-0.7-test2 as it was tested, now the stable release: the DLSS 5 switch fix and the 21 VODKA shaders (both
  described below). Same `bin\larp.exe` and `larp-launcher.exe`.
- Measured against brutalz-0.6 with VIrage (RTX 4090, i9-14900K, native 4K, no frame generation, DLSS 5 off), fps /
  1% low: daytime road flight, two runs each, 40.0 / 36.6 -> 40.7 / 37.2; an 8 km flight that switches between noon and
  night, two runs each, 40.4 / 33.3 -> 41.0 / 33.6. Latency is the same (39 and 41 ms). Photos taken at the same
  moments of the flight show no defect.
- Tried and left out, because they did not hold up: 4 direct constant buffers in pixel shaders
  (`LARP_GFX_ULDC_PS_S2_CAP=4`: +2% at native 4K, nothing at DLSS Balanced, -2% where the processor is the limit) and
  `LARP_CORES=tiers` on Intel hybrid processors (+6% on one native 4K route, -25% where the processor is the limit).

## brutalz-0.7-test2 (2026-12-18, branch shaders-vodka, pre-release)
- Fixed: **switching DLSS 5 on did nothing** in a new folder (since 0.2, when `larp-launcher.exe` came in).
  - `larp-launcher.exe` offered "DLSS neural rendering" (`dlss_nr` in options.ini), an option larp-more-better left
    without a backend: nothing reads it. It is gone. Graphics has a **DLSS 5** row instead, the same switch as F3 and
    F10 (`neural_rendering` in settings.ini).
  - The DLSS 5 files are not in the package, and only launcher.cmd could download them. Switching the new row on
    without them opens `bin\dlss5.ps1`, which asks, downloads the same pinned archive and checks each file by SHA-256
    (`-Yes`: no questions).
  - In play, F10 showed DLSS 5 on while nothing ran. Now F10 shows the same message as F3, and the full menu says
    the files are missing and where to get them.
  - Missing files no longer switch DLSS 5 off until the game restarts: download them with the game open, then switch
    DLSS 5 off and on.

## brutalz-0.7-test1 (2026-12-18, branch shaders-vodka, pre-release)
- `bin\shader-replace\` is back with 21 shaders from VODKA v0.7.7 (`packaging/shader-replace-vodka/`, with their
  sources), used in place of the translated ones. `shader_replace = auto` loads them; `off` in options.ini goes back.
- Measured on an RTX 4090 at 4K (DLSS Balanced, FG 3x, DLSS 5 off, motel at night, camera turning; two runs each),
  base fps / 1% low: brutalz-0.6 40.7 / 36.1, with the 21 shaders 42.4 / 37.7. No difference seen in the picture.
- Not checked yet: daytime, sea, under water, driving, other cards.
- Left out: 52 VODKA shaders whose inputs are laid out differently here, 12 ray tracing ones (no gain), and the two
  ray-tile sorts larp-more-better v0.6.3 fixed natively for black sky bars on RTX 20, 30 and 40.
- Package: brutalz-0.6's, same `bin\larp.exe` and `larp-launcher.exe`, plus the 21 files and `bin\version.json` =
  `v0.6.3-brutalz-0.7-test1`.

## brutalz-0.6 (2026-12-18)
- F10: new row **DLSS 5 Passes**, 1x, 2x or 3x, live (Quick, after DLSS 5 Mode, and the Upscaling & FG tab;
  `neural_rendering_passes` in settings.ini and the launcher's In-game tab). Each pass is a DLSS 5 model of its own,
  with its own history, shown what the pass before it gave. With Pre-SR all passes run at the render size and DLSS
  Super Resolution then upscales the result; with Final they run on the finished picture. A pass NGX refuses leaves
  the picture as the passes before it gave it.
- **Pre-SR is the default DLSS 5 Mode** (it was Final), shown as "Pre-SR (Recommended)" in F10 and "pre-sr
  (Recommended)" in the launcher, and no longer called experimental. A mode picked before is kept. Where Pre-SR
  cannot run (Ray Reconstruction, FSR, XeSS, or it failed in this run) DLSS 5 runs as Final and the status says so;
  before, picking Pre-SR there left DLSS 5 off.
- Why: RTX 4090, 4K, DLSS Balanced, FG 3x, strength 1.0, camera turning in one place, two cycles of 12 s each, fps /
  1% low: off 134 / 121, Pre-SR 1x 119 / 104, Pre-SR 2x 108 / 100, Final 1x 103 / 83, Hybrid 1x 94 / 83.
- Checked in play with the mode left at its default: DLSS runs Pre-SR; switching to FSR in F10, and a start with Ray
  Reconstruction, run Final.
- DLSS 5 Mode has a third choice, **Pre Post NR Hybrid** (experimental; `pre-post-hybrid` in settings.ini): DLSS 5
  runs before the upscaler (as many passes as DLSS 5 Passes asks) and then once more on the upscaled picture. The
  first stage changes light, shade and skin at the render size; the second adds fine detail only the upscaled
  picture has (droplets, wall texture, writing). Needs DLSS without Ray Reconstruction.
- Checked the same way, switching Pre-SR, Hybrid and Final in one place three times (1 pass each, render 2224x1248):
  about 131 fps Pre-SR, 102 Hybrid, 109 Final, 139 off. Split in one frame (Pre-SR against Pre-SR plus the pass on
  the upscaled picture), the second pass sharpens droplets, wall texture and writing and brightens around lamps,
  with no fringes at the seam.
- The Quick tab now has 15 rows.
- Checked on an RTX 4090 at 4K (render 2224x1248, FG 3x, DLSS 5 at 100%, strength 1.0), each switch in F10 while
  playing: Pre-SR 134, 112, 99 fps at 1x, 2x, 3x; Final 104, 87, 74; off 128 (different moments of the same
  scene). With the picture split in one frame, the contrast DLSS 5 adds grows with each pass.
- Package: brutalz-0.5's with the new `bin\larp.exe` (sha256 8bd7097e...), `larp-launcher.exe` rebuilt for it,
  the new `bin\launcher.ps1`, `bin\settings-template.ini` and `bin\version.json` = `v0.6.3-brutalz-0.6`.

## brutalz-0.5 (2026-12-17)
- F10: new row **DLSS 5 Mode**, Final or **Pre-SR** (experimental), live (Quick, after DLSS 5 Strength, and the
  Upscaling & FG tab; `neural_rendering_mode` in settings.ini and the launcher's In-game tab). Pre-SR runs DLSS 5
  at the title's DLSS Super Resolution dispatch, on the scene at its render size, before it is upscaled: the scene's
  exposure is measured (it is linear HDR light there), the model is evaluated with the upscaler's own depth and
  motion vectors, and DLSS SR takes a copy of the colour with the model's change on it. Strength and Resolution
  apply to it too. Not with Ray Reconstruction, FSR or XeSS (F10 says so). Final is DLSS 5 as before.
- The Quick tab now has 14 rows.
- Checked on an RTX 4090 at 4K (DLSS Performance, render 1920x1088, FG 3x, DLSS 5 at 100%): switched Off, Pre-SR
  and Final in one place three times: about 199 fps off, 182 with Pre-SR, 145 with Final.
- Package: brutalz-0.4's with the new `bin\larp.exe` (sha256 24b3265a...), `larp-launcher.exe` rebuilt for it,
  the new `bin\launcher.ps1`, `bin\settings-template.ini` and `bin\version.json` = `v0.6.3-brutalz-0.5`.

## brutalz-0.4 (2026-12-17)
- F10: new row **DLSS 5 Strength**, 1.0 to 5.0 in steps of 0.5, live (Quick, after DLSS 5 Resolution, and the
  Upscaling & FG tab; `neural_rendering_strength` in settings.ini and the launcher's In-game tab). Our resolve pass
  raises the model's change of light per channel to that power, so 1.0 is DLSS 5 as before and higher values
  deepen what it does (shadows, contrast, colour). No fps cost. From about 4.0 coloured fringes show at hard
  edges. The model's own `DLSSNR.Intensity` was tried first: values above 1.0 made no visible change.
- The Quick tab now has 13 rows.
- Checked on an RTX 4090 at 4K (DLSS Performance, FG 3x, DLSS 5 at 100%): stepped 1.0 to 5.0 in F10 while playing,
  132 fps at 2.0; the comparison was made with the picture split in one frame (before and after).
- Package: brutalz-0.3's with the new `bin\larp.exe` (sha256 9912aa31...), `larp-launcher.exe` rebuilt for it,
  the new `bin\launcher.ps1`, `bin\settings-template.ini` and `bin\version.json` = `v0.6.3-brutalz-0.4`.

## brutalz-0.3 (2026-12-17)
- F10 Quick panel: two new rows, **DLSS 5** (on/off) and **DLSS 5 Resolution** (25%, 50%, 75%, 100%), live, after
  Frame Generation; also on the Upscaling & FG tab. They drive `neural_rendering` and `neural_rendering_scale`. F3
  still switches DLSS 5, and the panel shows what F3 set. The Quick tab now has 12 rows and scrolls.
- F11 takes a screenshot in SDR too (before: HDR only): the frame as shown, full size, without larp's overlay, as a
  PNG in `screenshots\` (in HDR also a JPEG XR, and the HDR calibration's capture after it, as before). A toast says
  whether it was saved. The title no longer gets F11.
- Checked on an RTX 4090 at 4K (FG 3x): DLSS 5 on at 100%, 75%, 50%, 25% read 136, 168, 180, 169 fps; F11 saved a
  3840x2160 PNG.
- Package: brutalz-0.2's with the new `bin\larp.exe` (sha256 50889248...), `larp-launcher.exe` rebuilt for it,
  the new `bin\launcher.ps1` and `bin\version.json` = `v0.6.3-brutalz-0.3`.

## brutalz-0.2 (2026-12-17)
- Launcher, Setup tab: Download MFG Unlocker, the same pinned DLL VODKA installs (dashdogy/MFG-Unlocker 1.7.3,
  archive and DLL checked by SHA-256), put in `bin\mfg\MFGUnlocker.dll`. Launcher only: larp-more-better v0.6.3
  already loads that DLL before Streamline starts (`mfg_unlocker` Auto or On) and runs DLSS frame generation
  through Streamline up to 6x on RTX 20, 30 and 40. `mfg_unlocker = off` leaves it unloaded. Not needed on RTX 50.
- Checked on an RTX 4090 at 4K: started at 2x, F10 changed 2x, 3x, 4x, 5x, 6x and back while playing (the HUD read
  96, 185 and 260 fps at 2x, 4x and 6x); F3 (DLSS 5) still works with it loaded.
- Same 2x performance with and without it (ABBA, same save and route, 130 s windows): 45.3 and 45.6 fps of the
  title without the DLL, 45.7 and 45.7 with it; no hitches.
- Native launcher back: `larp-launcher.exe` from larp-more-better v0.6.3 (Home, quality presets such as PS5 Pro,
  Graphics, Display & HDR, Controls, Help & Tools), built so it accepts brutalz's `bin\larp.exe`. The only code change
  is in `launcher/crates/larp-settings/src/legacy.rs`: the larp.exe hash it checks comes from `LARP_V06_V3_SHA256` at
  build time (`launcher/tools/build-brutalz-launcher.ps1`), falling back to v0.6.3's. It does not download DLSS 5 or
  MFG Unlocker: `launcher.cmd` (Setup tab) still does that, and both launchers use the same install. `bin\version.json`
  must stay a v0.6.x version for it (for example `v0.6.3-brutalz-0.2`).
- Checked on an RTX 4090: Play started the brutalz larp.exe with MFG Unlocker loaded; F10 4x gave 181 fps
  ("DLSS 4x") and F3 turned DLSS 5 on.
- Package: brutalz-0.1's with `larp-launcher.exe` built for its `bin\larp.exe` (same larp.exe as 0.1, sha256
  22080dd8...), the new `bin\launcher.ps1` and `bin\version.json` = `v0.6.3-brutalz-0.2`. Still no `larp-znver5.exe`,
  DLSS 5 files or MFG Unlocker DLL inside; the Setup tab of `launcher.cmd` downloads them.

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
