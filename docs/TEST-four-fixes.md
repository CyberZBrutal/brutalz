# Test guide: the four fixes on `claude/four-fixes-0.8.2`

This is for the tester (an AI or a person) with the game, a graphics card and Windows. The author read the source of
brutalz and of its sister ports and wrote four fixes, **without a GPU, without Windows and without the game**. Your job
is to find out which of the claims below are true. Each claim has a number, what would prove it, and what would prove it
wrong. Section 9 is the form to fill in.

Read sections 1 to 3 before you start. Sections 4 to 7 explain each fix down to the line. Section 8 has the author's
predictions, written before any run in the game.

---

## 1. What to expect, in short

| # | Fix | Kind | Matters only when | Expected change in fps, 1% low, latency |
|---|---|---|---|---|
| 1 | First binds of pipelines that share a shader take turns | crash in NVIDIA's driver | NVIDIA on Windows | none |
| 2 | A thread that asks a frame pool for memory too early waits | crash at the start | the first seconds of a start | none |
| 3 | Ray Reconstruction gets 32 jitter positions and no auto exposure | image quality | the upscaler is `dlss-rr` | none |
| 4 | The particles' pre-render cannot ask for a runaway dispatch | device removed in explosions | that particle program runs | none |

**None of the four is a speed-up.** If you measure more fps, look for a mistake in the test first. What the fps, 1% low
and latency runs answer is: *did these fixes cost anything?*

## 2. Identity: what is tested

| Item | Value |
|---|---|
| Repository | `https://github.com/CyberZBrutal/brutalz` |
| Branch | `claude/four-fixes-0.8.2` |
| Base ("before") | `df0df1a90b8cc1f3fd5716d7f34bd618f798ec7a` (brutalz-0.8.1) |
| Fix 1 | commit `ec4bed8` |
| Fix 2 | commit `20ad012` |
| Fix 3 | commit `d9b1003` |
| Fix 4 | commit `ea4a869` |
| After that | documents, the test script, one more unit test for fix 2, and a repair of the diagnostics build. Nothing that a normal build of the game's program contains |
| Game | Series build 1.0.2.1, `game_scarlett_master.exe`, BLAKE3 `b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93` |
| Shader cache | not changed by any fix; both arms use the same cache |

Line numbers below are those of commit `ea4a869`; "old line" is the base.

### One binary, two arms

**Compare switches in one `larp.exe`, not two builds.** The published 0.8.1 was built with profile-guided optimisation
(PGO) and yours will not be, so 0.8.1's exe against yours mixes the compiler's effect into the result. Every fix has a
switch, and the old behaviour is still in the binary:

| Switch | Arm A, `old` | Arm B, `all` | Fix |
|---|---|---|---|
| `LARP_PSO_FIRST_BIND_LOCK` | `pso` | `1` | 1 |
| `LARP_POOL_WAIT` | `0` | `1` | 2 |
| `LARP_RR_JITTER_32` | `0` | `1` | 3 |
| `LARP_RR_AUTO_EXPOSURE` | `1` | `0` | 3 |
| `LARP_PTFX_DISPATCH_CAP` | `0` | `1` | 4 |

Arm B is also what you get with no switch set. Two small ways in which arm A is not exactly 0.8.1: the lock table has 256
entries instead of 64, and each compute dispatch and each compute `ExecuteIndirect` tests one more `bool`. Neither can be
switched off. If you want to rule them out, build the base with the same command and run it as a third arm by hand.

## 3. Setting up

### 3.1 Build

Needs Windows 11 x64, Rust through `rustup` (the repository pins 1.98.1), Visual Studio Build Tools with the C++ workload
and a current Windows 11 SDK (its `dxc.exe` compiles the shaders).

```powershell
git clone --branch claude/four-fixes-0.8.2 https://github.com/CyberZBrutal/brutalz D:\src\brutalz
```

```powershell
cd D:\src\brutalz; $env:RUSTFLAGS = "-C target-cpu=x86-64-v3"; cargo build --profile dist --locked --target x86_64-pc-windows-msvc -p larp
```

The author linked `larp.exe` for this target with Microsoft's SDK, but on Linux with clang and `lld` and in the `release`
profile (section 10). **Whether it builds with your real Visual Studio tools, in the `dist` profile, is a result to
report.** Test without `--features diagnostics`: that build is slower and logs more. (It did not compile in 0.8.1, where
`crates/larp-gpu/src/stall.rs` defined `notes` twice; this branch repairs that.)

### 3.2 Unit tests, on the real driver

```powershell
cargo test --locked -p larp-loader -p larp-gpu --lib
```

```powershell
cargo test --locked -p larp-gpu --lib the_clamp_caps -- --ignored
```

The second needs a D3D12 device and runs fix 4's shader on your card. Compare any failure with the base commit before you
blame a fix.

### 3.3 Package

1. Unpack `brutalz-0.8.1-windows-x64.zip` from the releases page into a **new** folder, for example `D:\brutalz-test`.
2. Replace `bin\larp.exe` with `target\x86_64-pc-windows-msvc\dist\larp.exe`.
3. Open `launcher.cmd`, choose the game's folder, start the game once by hand, answer its questions (NVIDIA's shader heap
   prompt in particular), let it build its cache, and quit.
4. In F10 set: motion blur off, HDR off, frame rate limit off, V-Sync off. Leave the rest alone and write it down.
5. Take every other mod out of `mods\`, `bin\mods\` and `%LOCALAPPDATA%\larp\mods\`.

### 3.4 Tools

- **VIrage** 1.0.1 or newer, the *headless* zip (`https://portwatch-vi.xyz/` leads to its repository). It flies a fixed
  camera path and measures the game's own frames. It never loads or writes a save.
- **PresentMon** 2.x, the console program, from `https://github.com/GameTechDev/PresentMon/releases`. Run the test from an
  administrator's PowerShell, or be in the "Performance Log Users" group: it records nothing otherwise.
- `tools\ab\four-fixes-ab.ps1` in this repository runs everything and works out the table.

### 3.5 The machine

Close browsers, overlays and recorders. Fixed power plan ("High performance"), no undervolt or overclock changes between
runs, G-Sync/FreeSync the same in every run, no other GPU load. Let the PC sit for two minutes before the first run.

### 3.6 The performance run

```powershell
powershell -ExecutionPolicy Bypass -File D:\src\brutalz\tools\ab\four-fixes-ab.ps1 -Mode ab -Package D:\brutalz-test -Virage D:\virage-headless -PresentMon D:\PresentMon.exe -Out D:\ab\noise -A old -B old -Pairs 5
```

```powershell
powershell -ExecutionPolicy Bypass -File D:\src\brutalz\tools\ab\four-fixes-ab.ps1 -Mode ab -Package D:\brutalz-test -Virage D:\virage-headless -PresentMon D:\PresentMon.exe -Out D:\ab\all -A old -B all -Pairs 5
```

The first compares arm A with itself. **It must come out `SAME`; if it does not, the PC is too noisy and nothing after it
counts.** The second is the test. A pair is two flights of about six minutes plus loading.

What the script does, so that you can do the same by hand:

- It starts the game through `bin\launch.ps1 -ToolEnv <file>`, which is how play starts it. Starting `larp.exe` directly
  would lose dozens of settings the launcher makes. (Any `LARP_` variable set in the shell is dropped by the launcher;
  `env.ini` wins over everything, so the script refuses to run if one of its names is in there. The
  tests by hand in sections 6 and 7 do use `env.ini`: take those lines out again afterwards.)
- Both arms: 3840x2160, DLSS at `native`, frame generation off, Reflex on. Change with `-Resolution`, `-Upscaler`,
  `-Scale`. Never change them between arms.
- Track `tracks\zones\fast-drive.toml`: the same road at 150 km/h (pass 1) and 220 km/h (pass 2), noon and night. This is
  the flight brutalz's published numbers come from.
- One flight to fill the caches, thrown away. Then A B, B A, A B, B A, A B, so that warming up favours neither.
- **A new process for every flight, and no warm-up flight inside it** (`VIRAGE_WARMUP_RUNS=0`). This matters: a pipeline
  has its first bind once per process. With a warm-up flight in the same process fix 1 would have nothing left to do in
  the measured one, and you would measure nothing.

The metrics, and where they come from:

| Metric | Source | Definition |
|---|---|---|
| `avg_fps` | VIrage `run_NN.json` | frames / summed frame time; generated frames are not counted |
| `low_1pct_fps` | VIrage `low_1pct_avg_fps` | the slowest 1% of frames: their number / their summed time |
| `p99_ms`, `worst_ms`, `hitches_50ms` | VIrage | as named |
| `long_frames` | `run_NN.csv` | frames 30% longer than the mean of the two beside them |
| `display_latency_ms` | PresentMon `DisplayLatency` | start of the frame on the CPU until it is on the screen, mean over the pass |
| `pc_latency_ms` | PresentMon `PCLatency` | only if the game sends PC Latency markers; may be empty |

PresentMon's rows are cut to the measured pass by the performance counter (`capture_start_qpc_ticks` to
`capture_end_qpc_ticks`), so loading does not count. **Neither latency is click-to-photon**: compare B with A, and do not
compare with latencies published elsewhere, which may be another quantity.

How a verdict is made. The unit is the *pair*: B minus A, its mean, and Student's 95% interval over the pairs.

| Metric | Margin |
|---|---|
| `avg_fps` | 1% of A |
| `low_1pct_fps`, `p99_ms` | 3% of A |
| latencies | 1.0 ms |

- `SAME`: the whole interval is inside the margin. This is the result the author predicts.
- `WORSE` / `BETTER`: the mean is outside the margin and the interval does not reach zero.
- `NOT DECIDED`: neither. Run more pairs (`-Pairs 10` in a new folder). **It does not mean "same".**
- `long_frames`, `hitches_50ms`, `worst_ms` are shown and not judged. They swing by themselves: 5.0 and 8.3 long frames a
  run between 0.7.9 and 0.8.0 with the same fps.

If `all` is `WORSE`, find the culprit with one fix at a time: `-B bind`, then `-B pool`, `-B cap`, and `-B rr` with
`-Upscaler dlss-rr`, each into a new `-Out`.

For orientation, published for 0.8.1 on an RTX 4090 with an i9-14900K at these settings: 40.1 fps, 1% low 33.0. Your
numbers will differ with your PC; the difference between the arms is what counts.

---

## 4. Fix 1: first binds that share a shader take turns

**Files:** `crates/larp-gpu/src/pipeline/host.rs:755-1030`, `crates/larp-gpu/src/draw.rs:5307`.

### The problem

Several threads record command lists at once. The first `SetPipelineState` of a new pipeline makes NVIDIA's driver finish
work it had put off. When two threads do that at the same moment for the same driver object, `nvwgf2umx.dll` reads address
`0x444` through a null pointer (`0xC0000005`), or stops itself a moment later (`0xC0000409`).

0.8.0 added a lock per pipeline: two threads could no longer first-bind **the same** pipeline together. The crash was still
reported elsewhere with that lock in place (RTX 5060 and 5060 Ti, frame generation, driver 621.47).

**The hypothesis:** two *different* pipelines made of the same vertex or pixel shader share an object inside the driver. A
lock chosen by the pipeline's address does not see that.

### Before (old lines 790-810)

```rust
let stripe = ((key as u64 >> 4).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 58) as usize & (FIRST_BIND_STRIPES - 1);
let _held = FIRST_BIND_LOCKS[stripe].lock()...;   // one lock, from the pipeline's address, of 64
let result = bind();
```

### After (`host.rs:810`, `:906`)

```rust
Self::Shaders => {
    // the pipeline's name is "[vertex <16 hex digits>, pixel <16 hex digits>]"
    let mut stripes: Vec<usize> = /* one stripe per shader hash, of 256 */;
    if stripes.is_empty() { stripes.push(first_bind_stripe(key)); }
    stripes.sort_unstable();
    stripes.dedup();
    stripes
}
```

All of a pipeline's stripes are held during its first bind.

- **No deadlock:** every thread takes stripes in ascending order, and `SetPipelineState` never calls back into brutalz.
- **Cost after the first bind:** one atomic load, as before.
- **Cost of a first bind:** two small allocations, up to a few uncontended locks, and two clock reads. The author expects
  microseconds; not measured.
- **Default:** by shader on NVIDIA under Windows; per pipeline (as in 0.8.1) on AMD, Intel and Wine.
- **Values:** `1` or unset is the default, `pso` is 0.8.1, `all` is one turn for everything, `0` is no lock.
- **Why not `all`:** Vodka Continued measured a 100 ms hitch with it.

### Not covered

- `draw.rs:6993` binds a second "uber" pipeline without this lock. The feature that uses it is off by default.
- *Creating* a pipeline while another thread first-binds one that shares its shader.
- brutalz's own small helper pipelines.

### In the log (`play.log`)

- `pipelines: which first binds take turns (LARP_PSO_FIRST_BIND_LOCK)` with `lock=Shaders nvidia=true` in arm B and
  `lock=PerPso` in arm A. **If arm B says `PerPso`, fix 1 is not on** (not an NVIDIA card, or Wine).
- `pipelines: a first bind waited for others` with `waited_ms`: a wait of 2 ms or more, at most 32 lines a run.

### Claims to test

- **1a. It costs nothing you can measure.** The performance run is `SAME`. *Wrong if* `-B bind` alone is `WORSE`, or if
  arm B logs waits of 16 ms or more where arm A has no such frame. Report the largest `waited_ms`.
- **1b. Pipelines that share a shader do meet in their first bind.** *Shown by* `a first bind waited` lines in arm B whose
  `shaders` share a hash with another pipeline. None at all means the overlap is rarer than 2 ms can show; that weakens the
  hypothesis and does not refute it.
- **1c. The crash is gone.** This can hardly be proved. Try: NVIDIA, frame generation 3x or 4x, driving fast through new
  districts for 30 minutes at a time, first in arm A until it crashes, then in arm B for **at least three times as long as
  arm A lasted on average**. *Wrong if* arm B crashes in `nvwgf2umx.dll` reading `0x444` or with `0xC0000409`. If arm A
  never crashes on your PC, write "not testable here", not "works".

**Confidence:** 90% that it is free, 55% that it removes most of these crashes. The cause was never reproduced by anyone.
Vodka Continued has the same lock and still advises against NVIDIA's 621 drivers.

---

## 5. Fix 2: the frame pool that is not there yet

**Files:** `crates/larp-loader/src/pool_wait.rs` (new), `crates/larp-loader/src/crash.rs:374`,
`apps/larp/src/run.rs:296-302`.

### The problem

The game has six frame pools. One 64-bit word for each, at `title+0x77ae340 + 8 * pool`, says what is left in it. One
thread writes these words during set-up (`title+0xcc8570`) while others already run. An allocation (`title+0x31e30`) that
comes first reads 0. To the game 0 means "full", and a full pool ends in `int3` at `title+0x31f50`: the game closes in its
first seconds. A race in the game itself; on the console the threads' timing hides it.

The code around the stop:

```text
+0x31ee0  lea rax, [+0x77ae340]
+0x31ee7  mov r14, [rax + r12*8]     ; r12 = pool, r14 = its word
   ...
+0x31f1e  the compare-and-swap       ; fails if the word has changed since: begins anew
   ...
+0x31f48  mov rcx, rbp
+0x31f4b  call +0x4b40               ; takes a lock
+0x31f50  int3                       ; the stop
+0x31f51  mov rcx, rbp
+0x31f54  call +0x4d9dab0            ; gives the lock back
+0x31f59  jmp +0x31f1e
```

### After

brutalz's exception handler now looks at this one stop. If the pool is truly not set up, the thread sleeps 1 ms at a time,
10 s at most, until the word, the pool's base and its first buffer are all written. Then (`pool_wait.rs`, `wait`):

```rust
ctx.Rbx = offset.wrapping_add(base).wrapping_sub(first_buffer); // worked out too early: again
ctx.R14 = 0;                       // what the game read, so its compare fails ...
ctx.R15 = 0;
ctx.Rip = (base + 0x31f51) as u64; // ... after it has given its lock back
```

The compare at `+0x31f1e` sees a word that is no longer 0, fails, and the game begins the allocation again by itself.

**Where this differs from most ports.** Vodka Continued, Tequila, Darner and others go back to `+0x31ee7` instead. That
skips the `call` at `+0x31f54`, so the lock taken at `+0x31f4b` stays held. This one follows clancy-larp and goes *forward*
past the `int3`. The lock before the stop is confirmed by a second source, brutalz's own rewrite of the same function
(`crates/larp-recomp/src/alloc.rs`, `oom_trap`).

It does nothing unless all of this holds: the known game build, the exact bytes at `+0x31ee0` and `+0x31f48`, a breakpoint
exception at that address, `r14 == 0`, `r12 < 6`. A pool that was set up and used up (it has a base and no word left) is
left to crash as before.

### Not covered and not certain

- With `LARP_RECOMP=1` or `LARP_RECOMP_ALLOC=1` (off by default) the stop is in brutalz's own copy of the function and is
  not caught.
- That `rbx` is the only value to work out again was taken from clancy-larp and not checked by the author in a
  disassembly. **A disassembly of `+0x31e30` to `+0x31f5b` would settle it; please do it if you can.** If it is wrong,
  expect a crash or damaged memory shortly after a "waited" line.
- Vodka Continued has two more start guards (`+0x2279daa`, `+0x3de39f1`). They are not in this branch.

### In the log

- Every start: `frame pool wait on`. `frame pool wait off: not the title image it knows` means another game build.
- On a save: `frame pools: a thread asked for memory before the set-up; it waited and goes on (LARP_POOL_WAIT)` with
  `pool` and `waited_ms`.

### The test

```powershell
powershell -ExecutionPolicy Bypass -File D:\src\brutalz\tools\ab\four-fixes-ab.ps1 -Mode starts -Package D:\brutalz-test -Virage D:\virage-headless -Out D:\ab\starts-new -B all -Starts 64
```

It starts the game, flies 30 seconds, quits, 64 times over. The last line counts the starts that were saved, the ones
that stopped at `+0x31f50`, and other bad exits. Run it again with `-B old` into `D:\ab\starts-old`.

**One saved start is worth more than a hundred clean ones.** A "waited" line is a start that would have closed without the
fix. The rate differs a lot between PCs: about 1 start in 22 on one developer's, 28 of 1013 PCs in a survey. At 1 in 22, 64
starts have a 95% chance of showing it at least once; at a lower rate, seeing nothing is normal. More threads busy at the
start (a slow disk, a CPU with few cores) should make it likelier.

### Claims to test

- **2a. The saves happen and the game goes on.** *Shown by* a start with `saved = True` and `exit = 0`. *Wrong if* a saved
  start hangs or crashes within the flight.
- **2b. No start stops at `+0x31f50` in arm B.** *Wrong if* `stopped_at_31f50` is 1 or more there.
- **2c. Waits are short,** under 100 ms. *Wrong if* `waited_ms` comes near 10000: then the pool is never set up and the
  cause is another.
- **2d. No effect on play.** After the start the handler is never entered for this.

**Confidence:** 85% for 2a, 90% for 2b, 98% for 2d.

---

## 6. Fix 3: Ray Reconstruction's jitter and exposure

**File:** `crates/larp-gpu/src/dlss.rs:1679-1757` (jitter), `:1829-1865` and `:2394` (exposure).

### The problem

An upscaler gathers detail from many frames, each drawn with the camera shifted by a part of a pixel. The game asks how many
different shifts to use. brutalz answered with FSR's rule for every upscaler: `8 * (display / render)^2`. For Super
Resolution (SR) that is right. Ray Reconstruction (RR) also has to clean up ray-traced noise, for which 8 shifts are few:
other ports use at least 32 and cite NVIDIA's RR guide, section 3.6 (which the author has not read).

Also, RR was created with the "auto exposure" flag wherever SR would be. RR works out exposure by itself.

### Before (old lines 1722 and 2339)

```rust
let count = (8.0f32 * (display as f32 / render as f32).powf(2.0)) as i32;
let auto_exposure = ctx.flags & FFX_AUTO_EXPOSURE != 0 || exposure.is_none();
```

### After (`dlss.rs:1690`, `:1841`)

```rust
fn jitter_phases(render: u32, display: u32, rr: bool) -> i32 {
    let count = (8.0f32 * (display as f32 / render as f32).powf(2.0)) as i32;
    if rr { count.max(RR_PHASES) } else { count }          // RR_PHASES = 32
}
fn wants_auto_exposure(ctx_flags: u32, exposure_given: bool, rr: bool, rr_too: bool) -> bool {
    (!rr || rr_too) && (ctx_flags & FFX_AUTO_EXPOSURE != 0 || !exposure_given)
}
```

Shifts at 3840 wide:

| Mode | Render width | SR, both arms | RR, arm A | RR, arm B |
|---|---|---|---|---|
| native | 3840 | 8 | 8 | **32** |
| quality | 2560 | 18 | 18 | **32** |
| balanced | 2224 | 23 | 23 | **32** |
| performance | 1920 | 32 | 32 | 32 |
| ultra performance | 1280 | 72 | 72 | 72 |

So **test at native**, where the change is largest. At performance and below the jitter half does nothing at all.

If RR fails and brutalz falls back to SR, the next question gets SR's number again.

### In the log

- `upscaler: jitter positions told to the title` with `count` and `ray_reconstruction`.
- `DLSS: feature made` with `flags`: bit `0x40` is auto exposure.
- `upscaler: the title made its FidelityFX context` with `auto_exposure`.

### The test

Speed, with RR:

```powershell
powershell -ExecutionPolicy Bypass -File D:\src\brutalz\tools\ab\four-fixes-ab.ps1 -Mode ab -Package D:\brutalz-test -Virage D:\virage-headless -PresentMon D:\PresentMon.exe -Out D:\ab\rr -A old -B rr -Upscaler dlss-rr -Pairs 5
```

Picture: choose DLSS Ray Reconstruction and `rr_mode = native` in F10. Find a night scene with wet ground, neon and glass,
stand still, freeze weather and time if a tool allows it. In each arm (put the two RR switches into `env.ini`, restart)
save 64 frames in a row with `bin\launch.ps1 -CaptureDir D:\cap\A -CaptureFrames 64` and F12, three times. Then, per pixel:

1. the standard deviation of luma over the 64 frames;
2. leave out pixels that move (people, cars, water): keep the half with the lowest deviation in both arms together;
3. the mean of what is kept is the **flicker** of that capture. Take the three captures' spread as the noise.

Also compare one still from each arm at 400% for thin lines (wires, railings), and pan the camera to look for trails.

### Claims to test

- **3a. RR's flicker in a still scene at native is lower or the same in arm B.** *Wrong if* it is higher by more than the
  spread of the captures.
- **3b. Thin edges are cleaner or the same.** *Wrong if* arm B is softer or has more trails when the camera moves.
- **3c. The logs agree:** `count=8` in arm A and `count=32` in arm B at native, RR on. *Wrong if* they are equal: then the
  game asked before RR was chosen, and the fix is not reaching it. Check the last such line, not the first.
- **3d. SR is untouched:** with `-Upscaler dlss` both arms log the same `count` and `flags`.
- **3e. The exposure half may do nothing.** If `flags` lacks `0x40` in **both** arms, the game never triggered it and only
  the jitter half is under test. If it is in arm A only, look for brightness differences after leaving a dark interior.
- **3f. No cost:** the RR performance run is `SAME`.

**Confidence:** 95% for 3c and 3d, 70% for a visible gain at native, 40% at balanced, 50% that the exposure half ever
matters, 97% for 3f.

---

## 7. Fix 4: the runaway particle dispatch

**Files:** `crates/larp-gpu/src/indirect.rs:451-499`, `crates/larp-gpu/src/draw.rs:6878` and `:10953`,
`crates/larp-gpu/src/pipeline/host.rs:1999`.

### The problem

The compute program `ptfx_CS_PreRenderViewportSprite` (`186de5778eb555c8`) was the last work on the card before two device
removals (`0x887A0005` / `0x887A0006`) during explosions, reported to Vodka Continued: once behind a direct dispatch, once
behind an indirect one. brutalz already limits most indirect dispatches with a "clamp" pass, and runs this one as the game
made it.

**The hypothesis:** in an explosion the game computes a group count that is far too large. D3D12 allows 65,535 groups an
axis; more is undefined, and even an allowed amount can run longer than Windows waits for the card (2 seconds).

### After

For this one program, direct or indirect:

```rust
pub(crate) fn cap_direct(groups: [u32; 3]) -> [u32; 3] {
    let groups = groups.map(|n| n.min(PART));                       // 65,535 an axis
    let all: u64 = groups.into_iter().map(u64::from).product();
    if all > MOST_GROUPS { [0; 3] } else { groups }                 // more than 2^20 in all: run none
}
```

- **Direct** (`draw.rs:6878`): the numbers go through `cap_direct`. Before, an axis over the limit was cut and the total was
  not looked at.
- **Indirect** (`draw.rs:10953`, `bound_capped`): brutalz's existing clamp shader copies the records with the same limits
  into a scratch buffer, and `ExecuteIndirect` reads that one. Same number of records, same stride, same count buffer.
- **Cost:** for each indirect dispatch of this program one compute pass of one group and one barrier.

### Weak points

- The clamp also counts the list's work so far. If a list's budget (2^27) is spent, the particles' record comes out empty.
  Not expected with real frames, but it would look like **missing smoke or sparks**.
- If the clamp cannot be recorded, the dispatch is dropped, not run unlimited.
- If the count is not the cause of the device removals, this fix does nothing against them.

### In the log

- `perf: the particles' pre-render held to 65,535 groups an axis and 2^20 a dispatch (LARP_PTFX_DISPATCH_CAP, default on)`
  with `on`. It is written when this program's pipeline is first made. **No line, no test:** the program was never used.
- `dispatch: the particles' pre-render asked for more groups than it is held to` (once a run): the game **did** ask for too
  much in a direct dispatch. That would confirm the hypothesis. Indirect ones are limited without a line.

### The test

By hand, in both arms (`env.ini`, restart): 20 minutes of explosions with as many as possible at once: petrol stations,
rows of cars, rocket launcher, near water, by day and night, and the largest explosions of the story. Film the same
explosion in both arms.

### Claims to test

- **4a. Explosions look the same.** *Wrong if* smoke, fire, sparks or water spray are missing, cut off or flicker in arm B.
- **4b. No device removal in this program in arm B.** *Wrong if* one happens and the log names `186de5778eb555c8` as the
  last work. If arm A never fails either, write "not testable here".
- **4c. The runaway count exists.** *Shown by* the `asked for more groups` line.
- **4d. No cost:** the performance run is `SAME`, and explosions are not slower (compare PresentMon's `FrameTime` over the
  same explosion).
- **4e. The shader does what `cap_direct` does.** `cargo test ... the_clamp_caps -- --ignored` (section 3.2) passes on your
  card.

**Confidence:** 93% for 4a, 60% for 4b, 45% for 4c, 95% for 4d, 99% for 4e.

---

## 8. The author's predictions

Written before any run in the game. B minus A, arms `all` against `old`, settings of section 3.6.

| Quantity | Prediction | Confidence |
|---|---|---|
| Average fps | within 1%, best guess 0.0 | 95% |
| 1% low | within 3%, best guess 0.0 | 90% |
| p99 frame time | within 3% | 90% |
| Display latency | within 1 ms, best guess 0.0 | 95% |
| Long frames | no change that can be told from chance | 85% |
| Frame generation, HDR, saves, shader cache | not affected | 97% |
| Fix most likely to be wrong | 1 (the cause is a guess), then 4 (the same) | |
| Fix most likely to show an effect | 3 at native; 2 if your PC has the race | |

## 9. Report

Fill this in and return it with the `-Out` folders (`machine.json`, `runs.csv`, `summary.csv`, `starts.csv`, the logs).
Look through the logs for user names before you publish them.

```markdown
## Machine
GPU / driver / CPU / RAM / Windows / monitor and refresh rate:
larp.exe SHA-256, commit built, build command, warnings or errors:
Settings from F10 that are not the default:

## Unit tests (3.2)
passed / failed / names of failures / the same on df0df1a?

## Performance (3.6)
noise run (old against old), summary table:
all against old, summary table:
dlss-rr, rr against old, summary table:
invalid runs and why:

## Claims
| Claim | Verdict | Evidence (log line, file, number) |
|---|---|---|
| 1a | RIGHT / WRONG / NOT TESTABLE HERE / NOT DECIDED | |
| 1b ... 4e | | |

## Predictions of section 8
| Quantity | Predicted | Measured (mean, 95% interval) | Right? |

## What the author got wrong
Statement in this document, what is true instead, how you know:

## Per fix: keep, change or remove, and why
```

Rules for the verdicts:

- `RIGHT` needs the evidence named under the claim. "It did not crash" is not evidence unless arm A crashed on the same PC.
- `NOT TESTABLE HERE` is a proper answer, for fix 1 on AMD for one.
- Count a claim as `WRONG` also when the result is good but the explanation is not.
- Check the *reasons* as well: the lock and the jump in section 5, the shared shader in section 4, the formula in section 6.
  Finding an error in the reasoning is as useful as a number.

## 10. What the author checked, and what not

Checked, on Linux, with builds for Windows run under Wine:

- `larp.exe` compiles and links for `x86_64-pc-windows-msvc` in the `release` profile, all replacement shaders included
  (clang-cl 18, `lld-link`, Microsoft's SDK 10.0.28000, dxc 1.9). It starts, answers `--version` and `--help`, exports
  `D3D12SDKVersion` and `D3D12SDKPath`, and contains the four fixes' log lines.
- The 14 new or changed unit tests that need no device pass: five for fix 1, five for fix 2, two for fix 3 and two for
  fix 4, both in a build for that target and (but for the last one of fix 2) in one for `x86_64-pc-windows-gnu`.
- Fix 2 on a real stop: the title's own bytes from `+0x31f48` run into their `int3` on a thread, under brutalz's exception
  handler, while another thread sets the pool up. The thread waits, the lock is taken once and given back once, and `rbx`,
  `r14` and `r15` are right. The two functions the bytes call and the compare behind them are stand-ins, so this does not
  show what the game does next.
- The clamp test (4e) passes on a software D3D12 device (vkd3d on Mesa's llvmpipe) with Microsoft's shader compiler.
- `larp-gpu`'s whole suite: 1303 passed, 26 failed. The base: 1296 passed, 25 failed. The 25 are the same tests on both.
  The 26th (`corrupt_or_refused_blob_is_repaired_once_...`) failed 12 times out of 12 on **both** when run alone: under Wine
  it cannot find a file it wrote. `larp-loader`: 50 passed and one failed; the base has the same failure and 45 passed.
- `larp` type-checks with `--features diagnostics` too; each of the four commits type-checks by itself for `larp-gpu` and
  `larp-loader`.
- The test script was run against stand-ins for the game, VIrage and PresentMon under PowerShell 7 on Linux. It found a
  drop of 3 fps in the 1% low that was put there, and called the rest the same.

**Not** checked:

- A build with Visual Studio's own compiler and linker, and the `dist` profile.
- The game: not one start, frame or crash. Every number about the game here is quoted from somebody else.
- Real NVIDIA, AMD or Intel drivers, NGX, DLSS, Ray Reconstruction, frame generation.
- The test script with the real VIrage and PresentMon, or in Windows PowerShell 5.1. If it stops, section 3.6 says what to
  do by hand.
- The game's machine code: read through other ports' sources and through `larp-recomp`, not disassembled.

## 11. Where the fixes come from

All GPL-3.0; the names are in `CREDITS.md`. Fix 1: Vodka Continued 1.1.4, `06f72da4`. Fix 2: clancy-larp by ka1qux, cause
found in Darner, `94172d25ee`. Fix 3: Tequila, after Darner #1229. Fix 4: Vodka Continued 1.1.4, `2ceec4ff`, there marked
"not tested on a GPU".
