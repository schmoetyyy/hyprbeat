# hyprbeat — Project Context & Architecture

> **PURPOSE OF THIS FILE** — This is the single source of truth for AI-assisted
> development of this project. Any new chat/session MUST read this file
> completely before writing a single line of code. Decisions recorded here are
> final unless explicitly marked `[REVISITABLE]`.
>
> **Last updated**: 2026-11-28 (phase 4, commit b ROUND 3 re-delivered
> against the FETCHED `30f39f3`: round 2's patch was built on the
> wrong base — its `src/game/session.rs` hunk carried pre-image
> `58119c3` (the unformatted commit-a delivery) instead of the pushed
> `5fa8322`, so the repo was CLONED from
> `github.com/schmoetyyy/hyprbeat` (not reconstructed), checked out at
> `30f39f3`, both anchor blobs verified by `git hash-object`
> (`src/game/session.rs` = `5fa8322…`, `CONTEXT.md` = `3c0162b…`),
> and round 2 PORTED onto the fetched tree via a 3-way rebase; then
> the user's five rulings: the false "30f39f3 has 15 pre-existing fmt
> hunks" claim RETRACTED (pristine 30f39f3 is fmt-clean — the hunks
> were round 2's own unformatted base; the delivery is now fmt-clean
> as delivered), clippy's `manual_range_contains` at sprites.rs:214
> fixed (the `contains` form), combo pips RE-RULED — row 1 counts
> units (`combo mod 10`), row 2 one pip per ten (from combo 10), at
> combo 100+ both rows full, NO partial pips, midplay pin combo 7
> (HUD worst 47 → MAX_INSTANCES bound 3·40+6+2+47 = 175) — and Δ-AM
> recorded as ACCEPTED by the user on the reviewer's recommendation,
> with the producing-sandbox's results marked as its own and the
> reviewer's as theirs; see the phase-4 record. Before that,
> 2026-11-28 (phase 4, commit b ROUND 2 re-delivered
> against `30f39f3` after review round C: rev B point 10's judgement
> feedback rings (hit expand+fade in the judgement colour, miss shrink
> in hit_miss, song-time driven over a new minimal `JudgementEvent`
> log in `src/game/session.rs` — the round's one allowed `src/game`
> change, listed and tested), the centred hit-error bar with the
> mean-signed-error marker (Δ-AE corrected), the draw order with the
> EARLIEST pending note on top, combo pips in up to two rows with
> clearly-visible hollow pips and the sub-10 trailing-partial rule
> (named in Δ-AE), the MAX_INSTANCES worst case re-stated
> (3·V + F + 2 + 49 = 177), and re-rendered pin frames showing a fresh
> 300, a fresh miss, two overlapping notes, hit errors on the bar and
> combo 2 — rendered, pixel-checked AND vision-checked in the producing
> sandbox via lavapipe this time; see the phase-4 record. Round 1 was
> verified by the reviewer — hashes match, fmt/clippy clean, 219
> tests, both pin frames render, test-card and timeline renders
> byte-identical, Δ-AM accepted — but returned for the missing rev B
> point 10 features). Before that, 2026-11-27 (phase 4, commit b
> DELIVERED against
> `30f39f3`: the gameplay scene — `render/sprites.rs` + `render/ui.rs`
> on the extended 48-byte quad instance (rect/disc/ring SDF, Δ-V);
> approach + judgement rings (Δ-AD), HUD bars/pips (Δ-AE), and Δ-AM
> named for ruling — the pin stills are written by a unit test, no CLI
> change; `src/game` untouched; the timeline/test-card/headless
> behaviour unchanged; the producing sandbox built the real crate —
> fmt/clippy clean, `cargo test --lib` 219 passed — but has no GPU
> adapter, so the pin frames were not rendered there; see the
> phase-4 record for the recipe). Before that, 2026-11-27 (phase 4,
> commit a RE-DELIVERED after review
> round B: module lives under `src/game/` per §5 and the module name is
> `game`; rev-A point 3 boundary enforced — a tap at exactly `t + w50`
> is a 50 and a miss fires only when `t' − t > w50` strictly, the same
> expression the tap check uses; the fail latch rules — once HP
> reaches 0.0 (miss or drain, including a drain inside `tap()`), no
> later hit raises HP or score, exposed as `failed()`; corrected pins
> (miss_resets_combo counts (6,0,0,1), case-A drain_time_s 2.0,
> full-sequence HP after 50@4120 = 0.8615 — the active drain ends at the
> span end); E0277 + the two clippy rewrites fixed; `cargo fmt` runs on
> the integration side, not hand-applied here). Before that, 2026-11-26
> (phase 4, session 1: design round closed — plan
> rev C approved with rulings Q-A..Q-K; commit a = the judgement core
> (Δ-P/Δ-Q/Δ-R/Δ-S/Δ-T + Δ-AJ accepted — gates and test
> counts run on the dev machine at apply time and are recorded there, not
> here); §10 phase-3 row flipped to DONE per the 2026-11-21 ruling; the
> phase-4 Δ registry lives in the phase-4 record below; Δ-AK ruled:
> relative pointer events are focus-bound, auto-pause when the pointer
> leaves all hyprbeat surfaces, no pointer lock in phase 4). Before that,
> 2026-11-19 (phase 3, session 5: the timeline visualizer
> LANDED — commit a `d3abcd4` + b1 `b68652e` + b2 `e7bf95b`, dev-machine
> gates green at each — `cargo test --lib` 173/180/183; commit c = this docs
> record (§7.3 ×100 correction, §6/D-20 stale-line updates, session-5
> record + Δ registry) + the committed `dev/fixtures/timeline.osz` (Δ-J) +
> `dev/validate-phase3-visualizer.sh` (Δ-G). Phase-3 exit validation
> PENDING. Session 4 (2026-11-16) was: commit 6 `1192a6e` =
> index schema v2 LANDED (D-45 per-set manifests + `resolve_set` loader) +
> D-37 amended (output-buffer default 256 → 512 — one-machine capture-tap
> crackle finding, [REVISITABLE]) + the mixer callback-size invariance test;
> commit 7 = the docs record, CONTEXT.md only. Session 3 (2026-11-15) was:
> import CLI (`--import`/`--library-root`) + `dev/validate-phase3-import.sh`
> + D-45 user-ruled ACCEPT; session-2 correction stands: the
> `rust-version` bump and the 10 clippy fixes landed in the preceding
> refactor commit, not in commit 4) — **phase 2 DONE** (validation run 2 =
> 14/14 at `851e68b`, 2026-11-12; optional §3.6 spot checks closed
> 2026-11-13 — numbers + carried items in the appended Phase-2 close-out
> record, mirrored in §10 row 2). **Session 1 landed and pushed**:
> `31e6175` (.osu v14 parser — pure, wiki-verified, D-40, §5.1/§7.3 fixes)
> → `5c61c05` (golden corpus — 7 fixtures + file-level tests, §5.1) →
> `f62b142` (session-1 close-out; gates green at `f62b142`: fmt, clippy
> `-D warnings`, 119 tests). **Session 2**: D-41 ruled 2026-11-15 (Q-13 →
> REFERENCE, §9; delete-while-referenced parked as §14 Q-14) and landed as
> `a579ca1` (library index per §5.2 — XDG dirs I-07, `index.json` D-13 v1,
> SHA-256 dedup, reference + dangling repair; serde/serde_json pulled
> forward per §4; gates green on the dev machine at rust-version 1.85:
> fmt, clippy `-D warnings`, 128 tests). Preceding refactor commit A
> `24707a1` (`refactor: clippy fixes for rust-version 1.88`):
> `rust-version` 1.85 → 1.88 ahead of `zip 9.6` (its MSRV floor, §4) +
> the 10 clippy hits the 1.88 lint set reports in the pre-existing
> audio/wayland code, fixed as 8 behavior-preserving rewrites
> (`as_chunks`, let-chains); applied on the dev machine — gates green
> (fmt, clippy `-D warnings`, 128 tests) + Wayland smoke pass. Commit 4
> `f4d1cb7` (applied AND pushed; dev-machine gates green, 143 tests) =
> the `.osz` zip import library: `src/beatmap/import.rs` + the D-42
> replace-on-update guard in `osz.rs`; `zip 9.6` added
> default-features-off. **Session 3**: commit 5 `fe15b35` = the
> import CLI: `--import PATH` / `--library-root DIR` (`cli.rs` +
> `main.rs` dispatch + `run_cli` in `import.rs`) +
> `dev/validate-phase3-import.sh` with committed synthetic fixtures
> (`dev/fixtures/`, generator committed for provenance — user-OK'd at
> the plan review); D-45 user-ruled ACCEPT (per-set manifest, index
> v2 — §9).
> **Current phase**: 3 — **IN PROGRESS** (parser + corpus + library index +
> `.osz` import library + import CLI + index v2 with per-set manifests +
> the timeline visualizer (commits a/b1/b2) done; §10 row 3).
> Real-specimen validation ran 2026-11-16 — Q-10 CLOSED (§14); its
> cold-start/full-RSS halves ride the visualizer script. Next: phase-3
> exit validation — run `dev/validate-phase3-visualizer.sh` (synthetic
> suite; `OSZ_SPECIMEN=` adds the live y/N + the Q-10 halves: cold start
> cache-warm ≤ 2 s, full-budget RSS ≤ 150 MB) and paste the results.
> Specimen paths stay outside the repo (I-03).
> 2026-11-14 audit note: this header was six commits stale (it still said
> phase 2 "awaiting validation run 2" — §13 item 4 had lapsed since
> `851e68b`). The same pass fixed: the Phase-2 close-out commit chain
> (missing `1ce7cad`), the §4/§7.6 rosu-pp rows (D-40 had settled them),
> §10 row 3 (unmarked), §12.1 devshell status, §12.3 stale bench figures.
> Records only — no roadmap, decision, or measurement changed. The phase-2
> delivery saga this header used to carry is preserved in D-37…D-39 and
> the Phase-2 close-out record.

---

## 1. What this project is

**hyprbeat** is a **Wayland-native rhythm game
that runs as your desktop wallpaper** on Hyprland (and other wlr-layer-shell
compositors such as sway/niri).

- It renders on the compositor's **background layer** via layer-shell.
- It is **playable**: click the exposed desktop → the wallpaper receives input,
  you play the currently loaded map. Focus another window → the game pauses.
- In idle "wallpaper mode" it runs an **autoplay demo bot** (attract mode)
  so the desktop looks alive, heavily dimmed.
- It reads the **osu! beatmap format** (`.osz` / `.osu` files) — it is a
  *client* for that format, not a clone of any specific game.
- Written in **Rust**. No servers, no hosting, no accounts.

**One-liner for README**: *"An open-source rhythm game that lives on your
desktop background, compatible with the osu! beatmap format. Built for
Hyprland/Wayland."*

### 1.1 What it is NOT

- **NOT a fork of osu!lazer.** Zero code is taken from ppy/osu. This is an
  independent reimplementation of publicly documented mechanics and file
  formats. (Lazer is MIT, so porting would be legal — it is simply not the
  chosen path. See §9, decision D-07.)
- **NOT a service.** No central beatmap mirror, no user accounts, no hosted
  content. Tool-maker posture (see §2).
- **NOT affiliated with osu!/ppy.** Never put "osu" in the product name.

---

## 2. Legal posture (READ BEFORE ANY RELEASE)

Position: **tool maker**, not service provider. Same category as VLC/mpv.

| Rule | Detail |
|---|---|
| No hosting | We never distribute beatmaps or audio from any server we run. Users import their own files. |
| DMCA machinery | **Not required.** DMCA §512 applies to service providers hosting user content. We host nothing, so there is nothing to take down. Do not build takedown flows. |
| Trademark | Product name must never contain "osu". Describe as *"compatible with the osu! beatmap format"*. peppy actively enforces the mark. |
| Bundled content | Default song pack and default hitsounds must be **CC-licensed or original only**. Nothing copyrighted ships with the binary. |
| Banlist (optional) | A hardcoded SHA-256 denylist of known-problematic files is *community optics*, not a legal shield. One const array, checked at load. Only add hashes if a specific complaint arrives. |
| Facilitation line | A file-picker for the user's own library = fine. A "search the internet for beatmaps" feature pointing at piracy sites = NOT fine. Never build the latter. |
| License | Code: MIT **or** Apache-2.0 (pick at phase 1 scaffold; default MIT). |
| README disclaimer | Must include: *"This is a standalone tool. We do not host or distribute copyrighted beatmaps; what users do with their own files is their responsibility."* |

**Trigger condition**: if a server-side beatmap listing, user accounts, or any
hosted community feature is ever added, the legal posture changes categorically
and a DMCA/DSA compliance layer becomes mandatory. This is a deliberate
non-goal for v0.x.

---

## 3. System architecture

### 3.1 High-level diagram

```
┌────────────────────────────── Hyprland (compositor) ──────────────────────────────┐
│                                                                                   │
│   ┌── background layer ──┐   ┌── normal windows ────────────────────────────┐    │
│   │  hyprbeat surface   │   │   terminals, browser, ... (above us always)   │    │
│   │  (zwlr_layer_surface)│   └───────────────────────────────────────────────┘    │
│   └──────────┬───────────┘                                                        │
└──────────────┼────────────────────────────────────────────────────────────────────┘
               │ wl_pointer / wl_keyboard / wl_touch / wl_tablet
               │ frame callbacks (damage-driven)
               │ wl_surface buffers (DMA-BUF, zero-copy)
┌──────────────▼────────────────────────────────────────────────────────────────────┐
│ hyprbeat (single process)                                                        │
│                                                                                   │
│  ┌────────────┐   AtomicU64    ┌──────────────────────────────────────────┐       │
│  │ cpal audio │──sample count─▶│ main thread (calloop)                    │       │
│  │ RT callback│                │  ├─ wayland dispatch (events, frame cb)  │       │
│  │ NO alloc   │                │  ├─ game logic (state machine)           │       │
│  │ NO locks   │                │  └─ wgpu render (instanced quads)        │       │
│  └────────────┘                └──────────────────────────────────────────┘       │
│  ┌────────────┐   RwLock<Config>                                                  │
│  │ config     │──hot reload────────────▶ read by everything                      │
│  │ watcher    │                                                                  │
│  │ (std thr)  │                                                                  │
│  └────────────┘                                                                  │
└───────────────────────────────────────────────────────────────────────────────────┘
```

### 3.2 Threading model

Minimum viable: **two threads + one watcher.**

| Thread | Role | Constraints |
|---|---|---|
| **Audio callback** (cpal, real-time) | Mix music + hitsound samples into the output buffer; increment the global sample counter. | **NEVER allocate. NEVER take a lock. ONLY `AtomicU64::fetch_add` and buffer writes.** (INVARIANT I-02) |
| **Main thread** (calloop event loop) | Wayland dispatch, input events, game logic, wgpu rendering driven by frame callbacks. | Single-threaded logic keeps the state machine trivial. All shared state owned here. |
| **Config watcher** (`std::thread` + `notify`) | Watch `config.toml`, validate, publish via `RwLock<Config>`. | On parse/validation failure: log + keep previous config. Never crash (INVARIANT I-06). |

A dedicated render thread is a **later optimization** only if profiling demands
it. Do not add it preemptively.

### 3.3 The audio clock — THE core invariant

Game time derives **exclusively** from the audio sample counter, never from
`Instant::now()`:

```rust
// audio/clock.rs
pub struct Clock {
    samples: AtomicU64,      // written ONLY by the audio callback
    sample_rate: u32,        // e.g. 48000
    started_at_sample: u64,  // sample index when the song started
    offset_ms: f64,          // per-map AudioLeadIn + universal offset (config)
}

impl Clock {
    /// THE time source for all game logic and rendering.
    pub fn time_ms(&self) -> f64 {
        let s = self.samples.load(Ordering::Relaxed);
        ((s - self.started_at_sample) as f64 / self.sample_rate as f64) * 1000.0
            + self.offset_ms
    }
}
```

Why: the player judges hits by **what they hear**. Deriving time from the audio
stream makes desync structurally impossible (this is how osu! itself works).
`Instant::now()` drifts against the DAC buffer and must never be used for
gameplay time. (INVARIANT I-01)

**Rendering lookahead**: draw frame *N+1* aimed at `time_ms + frame_time_ms`
to compensate display latency; make the lookahead a config value
(`[general] render_lookahead_ms`).

**Pausing**: pause = stop advancing `started_at_sample` mapping (store a
pause-point sample count; on resume, rebase `started_at_sample`). Audio device
time never rewinds — the mapping does.

**No-audio fallback (D-16)**: if the output stream cannot be opened at startup
or is lost at runtime, the clock degrades to `ClockSource::Wall`
(`Instant::now()`-based) and the HUD shows `"⚠ timing degraded — no audio"`.
Gameplay remains possible but scores in that session are marked unranked.
`--headless` and CI use this path explicitly. Never a hard crash on missing
audio — a wallpaper that dies with PipeWire is unacceptable (I-08, I-12).

### 3.4 Two-mode state machine (input switching)

Layer-shell lets us toggle input handling with two double-buffered requests —
this IS the wallpaper/game duality:

```
WALLPAPER_DEMO ⇄ PLAYING ⇄ PAUSED     (+ HIDDEN)
```

**The transition table below is normative** — the implementer codes against
it, not against prose:

| # | Current | Event | Next | Side effects |
|---|---|---|---|---|
| T1 | WALLPAPER_DEMO | click on exposed desktop OR `toggle_play` keybind | PLAYING | input region ON + kbd `on_demand`; map **restarts from the top** with lead-in (taking over a demo mid-map would be unjudged/unfair) |
| T2 | WALLPAPER_DEMO | song ends | WALLPAPER_DEMO | auto-advance playlist, autoplay continues |
| T3 | PLAYING | focus lost (any other window focused) | PAUSED | input region OFF, kbd `none`; audio frozen (§3.3 rebase) |
| T4 | PLAYING | `pause` keybind / Esc | PAUSED | same as T3 |
| T5 | PLAYING | song ends | WALLPAPER_DEMO | results overlay ~5 s → demo advances |
| T6 | PAUSED | click on exposed desktop OR `toggle_play` keybind | PLAYING | resume from pause point (audio rebase) |
| T7 | PAUSED | `paused_timeout_s` elapsed (default 30; 0 = never) | WALLPAPER_DEMO | demo bot takes over from the pause point |
| T8 | any | config `mode` becomes `hidden` | HIDDEN | flat theme `background` colour only — no map, no demo, no input; surface stays mapped (no flash on return) |
| T9 | HIDDEN | config `mode` leaves `hidden` | WALLPAPER_DEMO | demo resumes |
| T10 | any | `hyprbeat-ctl quit` | exit | clean shutdown |

Notes:
- **Song select is an overlay** (`render/ui.rs`), not a state — it can appear
  over DEMO or PAUSED; picking a song enters DEMO unless the user starts play.
- Every transition flips input atomically: `set_input_region(...)` +
  `set_keyboard_interactivity(...)` + `wl_surface.commit()` — double-buffered,
  no flicker. (INVARIANT I-05)

Keyboard interactivity: use **`on_demand`**, not `exclusive` — `exclusive`
would steal the keyboard from the whole session. **Phase-1 outcome (probe,
2026-11-12, Hyprland 0.57.1): WORKS FULLY on the background layer** —
`wl_keyboard.enter`/`leave` delivered, focus AUTO-GRANTED when the surface
maps on an empty workspace, and 65 key events delivered while focus held.
Keys go to any window that takes focus — exactly the T3 pause behaviour we
want. No fallback needed.

### 3.5 Rendering architecture

- **wgpu**, one instanced-quad pipeline for 95% of drawing
  (circles, approach rings, cursor, UI panels, slider bodies as triangle fans
  in a second small pipeline or via poly quads).
- **Texture atlas**: all sprites (hit circles, numbers, cursor, UI) in one
  atlas, one bind group → one draw call per layer batch.
- **Colors as instance attributes** → theming is free per-quad (§6).
- **Frame-callback driven**: render only when the compositor sends frame
  callbacks. ~~When fully occluded, Hyprland stops sending them → cost ~0
  ("free pause").~~ **[FALSIFIED on Hyprland 0.57.1 — D-29]**: under verified
  true fullscreen (opaque window, bar killed) callbacks keep arriving at
  ~the full output rate; occluded cost ≈ visible cost ≈ 1 %. The real pause
  is the phase-7 mode switch (stop requesting frames / detach);
  occlusion-pause remains a sway/niri portability question (verify later).
- **Idle mode**: in WALLPAPER_DEMO, self-throttle to `target_fps_idle`
  (default 30) by skipping frames between callbacks.
- Text: `cosmic-text` (or `glyphon`) rendered into atlas updates; avoid
  re-rasterizing per frame (cache glyphs by (font, size, color) key).
- Coordinates: osu! playfield is **512×384** virtual units, letterboxed into
  the output with configurable margins (see `[layout] playfield_margin`).
- **Scale (D-17)**: render at the compositor's per-output scale (§8 HiDPI);
  game math stays in logical osu!px and converts only at draw time.

### 3.6 Performance budgets (checked at phase exit, not vibes)

Performance is the reason this project is native Rust (D-01) — so it gets
numbers. Measured on the dev machine (discrete GPU + iGPU), recorded in the
§10 status row when a phase exits:

| Scenario | Budget |
|---|---|
| DEMO, fully occluded | **measured ≈ visible ≈ 0.7–1.0 %** — Hyprland 0.57.1 keeps sending callbacks under true fullscreen (D-29); "~0 %" withdrawn, real pause arrives with phase-7 mode switching |
| DEMO, visible @ 30 fps | ≤ 2% of one core |
| PLAYING | frame time ≤ 4 ms on iGPU-class hardware; ≤ 15% of one core |
| Input → sound → photon | ≤ 25 ms at 60 Hz (via `--latency-test`, phase 2) |
| RAM with one map + decode cache | ≤ 150 MB |
| Cold start → first frame | ≤ 2 s |

CI cannot measure these (no GPU/audio); they are **manual release gates**. A
phase whose exit criteria pass but budgets blow up is NOT done — investigate,
or record a dated waiver in §14.

---

## 4. Crate stack (pin versions at phase-1 scaffold)

| Concern | Crate | Why / notes |
|---|---|---|
| Wayland client | `smithay-client-toolkit` (sctk) | Native layer-shell. **winit is NOT usable** — its layer-shell support is still unmerged (rust-windowing/winit#2582). |
| Event loop | `calloop` + `calloop-wayland-source` | Clean main-loop; integrates Wayland dispatch. |
| Rendering | `wgpu` | Portable, instanced quads, mature. |
| Audio output | `cpal` (**not** rodio) | We need the raw output callback — it is both our clock and our latency floor. rodio hides it. |
| Audio decode | `symphonia` | mp3/ogg/flac/wav — the formats actually found in `.osz` zips. Decode to f32 in a worker (NOT in the RT callback; pre-decode whole file to RAM — songs are ~50 MB f32, fine). |
| Beatmap math | `rosu-pp` | ~~Parses `.osu` internally for PP calc. **Verify in phase 3** how much of the parsed model it exposes; supplement with our own parser where incomplete.~~ **Verified 2026-11-13 (D-40): NOT added** — calculation-oriented `Beatmap` via file-I/O `from_path`, no raw per-object fields, no zero-I/O parse (I-09); the game's loader is our own pure `src/beatmap` parser (§5.1). Parked as a v0.2+ candidate for star-rating/PP display only. |
| Config | `serde` + `toml` + `notify` + `parking_lot` | See §6. |
| Archives / hashing | `zip` + `sha2` | `.osz` import, content-addressed dedup, optional banlist. |
| Text | `cosmic-text` (or `glyphon`) | Song select, score, hints. |
| Paths | `directories` | XDG base dirs. |

Everything else std-only where possible. Keep the dependency tree small — this
runs 24/7 on people's desktops.

*Phase-1 status: versions are pinned in `Cargo.toml` with a committed
`Cargo.lock` (see D-25 for the realized stack and the wgpu-30 specifics).*

*Phase-2 status: `cpal 0.15` + `symphonia 0.5` (mp3/ogg/vorbis/flac/wav) +
`sha2` + `directories` landed per D-30/D-31/D-32; `calloop` gained the
`signals` feature (D-33); criterion is dev-only (D-36). `Cargo.lock`
re-committed.*

*Phase-3 status (library-index commit): `serde` + `serde_json` pulled
forward from the phase-5 config plan for `index.json` (D-13) — a
fail-safe JSON reader wants a battle-tested parser, and §6 config reuses
both. `Cargo.lock` re-committed.*

*Phase-3 status (.osz import commit): `zip 9.6` added with
`default-features = false` and only `deflate`, `deflate-flate2`,
`deflate64` — store + deflate read (importer) and write (in-memory test
fixtures), no crypto/bzip2/zstd/lzma/ppmd/time, so the tree stays small
(§4). `rust-version` 1.85 → 1.88 — zip 9.6 declares MSRV 1.88, making it
the crate-stack floor (amends D-25's phase-1 pin; the user verifies
`rustc >= 1.88` in the devshell) — landed in the preceding
`refactor: clippy fixes for rust-version 1.88` commit together with the
10 clippy hits the 1.88 lint set reports in the pre-existing
audio/wayland code (8 behavior-preserving rewrites: `as_chunks`,
let-chains), not in the .osz import commit itself. Corrected 2026-11-15:
the original note attributed the bump to the import commit.*

---

## 5. Module layout

```
src/
├── main.rs               entry: config load, wayland connect, calloop setup
│                         (thin shell over the lib.rs facade — D-36)
├── lib.rs                library facade (modules + crate Error) so benches
│                         and tests can import them
├── config/
│   ├── mod.rs            Config struct, load/validate/merge (defaults<file<CLI)
│   ├── theme.rs          Color newtype (hex parse, fail-loud), presets
│   └── watcher.rs        notify-based hot reload thread
├── wayland/
│   ├── mod.rs            connection, registry, outputs (one surface per output)
│   ├── surface.rs        layer-shell surface, mode switching (§3.4)
│   ├── input.rs          pointer/kbd/touch/tablet → game events; raw mouse deltas via zwp_relative_pointer_v1 for [input] sensitivity (§6)
│   ├── probe.rs          §14 diagnostic input probe (phase 1)
│   └── latency.rs        --latency-test tap recorder + report (phase 2)
├── audio/
│   ├── mod.rs            cpal stream setup (f32, native-rate-first), degrade
│   ├── clock.rs          §3.3 (+ D-16 wall fallback + pause/rebase)
│   ├── mixer.rs          sample-accurate mix of music + hitsounds (I-02/D-31)
│   └── decode.rs         symphonia → f32, SHA-256 cache, sinc resampler
├── beatmap/
│   ├── mod.rs
│   ├── osu.rs            .osu text parser (v14; see §5.1)
│   ├── osz.rs            library index + content store (D-13/D-41/D-42;
│                         D-45: index v2 sets manifests + the resolve_set
│                         loader — landed in commit 6)
│   ├── import.rs         .osz zip import: allowlist filter, set-id
│                         routing, unsubmitted hash8 dirs, caps +
│                         the --import CLI wrapper (run_cli)
│                         (D-43/D-44; records the D-45 v2 manifest for
│                         every kept entry)
│   ├── model.rs          Beatmap, HitObject, TimingPoint, Difficulty attrs
│   └── slider.rs         path math: Catmull-Rom / perfect arcs / linear,
│                         equidistant arc-length reparam, slider ticks
├── game/
│   ├── mod.rs            module facade — the phase-4 judgement core
│   ├── judge.rs          §7.2 formulas as pure functions: Q-A windows,
│   │                     circle radius, AR preempt/fade
│   ├── score.rs          ScoreV1 + accuracy + HP stand-ins, the fail
│   │                     latch, hit-error stats (§7.2, Q-C/Q-D/Q-E)
│   ├── session.rs        DrainPlan + GameplayCore: taps, notelock,
│   │                     miss deadlines, drain over active windows
│   ├── autoplay.rs       demo bot (always-perfect at T-0; grade target config; phase 7)
│   └── stacking.rs       note-stack offset algorithm (phase 6)
├── render/
│   ├── mod.rs            wgpu init, frame loop, damage/throttle policy
│   ├── pipeline.rs       instanced quad pipeline + atlas bind groups
│   ├── sprites.rs        circle/approach/slider/follow/cursor instances
│   └── ui.rs             song select, HUD, key hints, dim overlays
└── util/
    ├── color.rs          if not in config/theme
    └── math.rs           catmull, arc-length, easing
```

### 5.1 `.osu` format — condensed parser spec (v14)

Text format, `[Section]` headers, `key: value` / `key,value,...` lines.

- **[General]**: `AudioFilename`, `AudioLeadIn` (ms), `Mode` (0 = osu!standard
  only for v0.1; others → reject with clear error), `StackLeniency`.
- **[Metadata]**: `Title`, `TitleUnicode`, `Artist`, `ArtistUnicode`,
  `Creator`, `Version` (difficulty name), `BeatmapID`, `BeatmapSetID`.
- **[Difficulty]**: `HPDrainRate`, `CircleSize`, `OverallDifficulty`,
  `ApproachRate`, `SliderMultiplier` (base slider velocity, 100 osu-px/beat),
  `SliderTickRate`.
- **[TimingPoints]**: `time,beatLength,meter,sampleSet,sampleIndex,volume,
        uninherited,effects` — `uninherited=1` lines are BPM anchors
  (`beatLength` = ms per beat); `uninherited=0` inherit: slider velocity
  multiplier = `-100 / beatLength` (e.g. beatLength=-50 → 2× speed), volume,
  kiai = `effects` bit 0 (value 1); bit 3 (value 8) omits the first bar
  line — wiki-verified 2026-11-13 (earlier "bit 1" wording was wrong).
- **[HitObjects]**: `x,y,time,type,hitSound,objectParams,hitSample`
  - `type` bitmask: `1` circle, `2` slider, `8` spinner, `4` new combo,
    bits 4–6 = colour skip.
  - circle: no params. spinner: `endTime`.
  - slider params, comma-separated after `hitSound`:
    `curveType|curvePoints,slides,length,edgeSounds,edgeSets,hitSample` —
    the pipes live INSIDE the first field (`B|200:200|250:200`), and
    edgeSounds/edgeSets are pipe-lists in their own fields
    (wiki-verified 2026-11-13). curveType `B` (bezier; repeated ctrl
    points = segment break), `C` (centripetal catmull-rom), `L` (linear),
    `P` (perfect circle, max 3 points — more degrade to bezier).
  - Coordinates 0–512 × 0–384.
- Numbers may be `int` or `float` depending on field; parse leniently, store f32.

**Golden-file tests** (phase-3 commit 2): seven synthetic `.osu` fixtures
live under `assets/golden/` — invented metadata only (I-03; audio
filenames are placeholders, nothing playable) — covering circles, all curve
types, repeats, inherited points, kiai, legacy fallbacks (no ApproachRate,
missing ids, 7-field timing) and byte-level traps (BOM/CRLF/comments, one
known-bad line). File-level tests live in `src/beatmap/golden.rs` —
test-only I/O; the parser itself stays zero-I/O (I-09). Real-world
hardening runs at the phase-3 exit validation with user-supplied maps,
not against this corpus.

### 5.2 Library layout on disk (XDG)

```
~/.config/hyprbeat/config.toml
~/.local/share/hyprbeat/
    songs/<set-id>/{audio.mp3, *.osu, bg.jpg}     # extracted from .osz
    index.json (D-13; schema v2 since commit 6)    # sha256 → {path, size};
                                                   # sets = D-45 manifests
~/.cache/hyprbeat/
    decoded/<sha256>.f32                          # audio decode cache
```

Import flow: pick `.osz` → hash → dedupe (skip if seen) → extract → index →
available in song select. **Content-addressed by SHA-256 of each file** — same
audio across maps is stored once (mirrors lazer's hash-based storage).
CLI realization (phase 3, commit 5): `hyprbeat --import <file.osz>`,
optionally `--library-root DIR` to override the XDG default — skips are
reported (not fatal), hostile archives fail BEFORE any write (D-44). How a
later loader finds a set's files after a cross-set dedup = **D-45** (a
per-set manifest, index v2 — the v1 index cannot answer it). Landed in
commit 6: `resolve_set` = set → manifest → hashes → canonical paths; a v1
index reads as v2-with-empty-`sets` + warn (one re-import heals) and an old
binary cannot read a v2 index (D-13 `Corrupt`).

### 5.3 Default assets & first-run behaviour

- **Hitsounds**: a small CC0 default set ships embedded in the binary
  (`include_bytes!` from `assets/hitsounds/` in the repo, a few KB) so gameplay
  audio works with zero setup. Skins override later (v0.2+, §7.6).
- **Default song pack**: CC-licensed demo maps live in the repo under
  `assets/default-pack/` — NOT embedded (keeps the binary lean and the I-03
  audit trivial: `git ls-files assets/`). First run offers to install them
  into the library (`hyprbeat-ctl install-defaults` or hint-bar prompt).
- **First run**: if `config.toml` is missing, write a fully-commented default
  (§6) before loading, so users discover options by reading the file.
- **Empty-library state** (no songs → no demo possible): slow animated
  gradient in theme colours + hint bar ("no maps — `hyprbeat-ctl
  install-defaults` or press SUPER+G"). Never a black screen, never a crash.

---

## 6. Configuration system (fully designed — phase 5 implements this)

`~/.config/hyprbeat/config.toml`, TOML, hot-reloaded, validated-on-load with
fallback-to-previous. Hierarchy: **defaults < file < CLI flags**.

```toml
[general]
mode = "auto"                  # "auto" | "demo" | "play" | "hidden"
                               #   hidden = flat theme background only, no
                               #   demo/input (transition T8)
target_fps_idle = 30
target_fps_active = 240        # render cap while playing
volume = 0.7
render_lookahead_ms = 8.0      # §3.3 display-latency compensation
play_output = "primary"        # "primary" | "all" — which output shows the
                               #   playfield on multi-monitor (§8 layer)

[render]
# On Wayland the COMPOSITOR owns output scale — "auto" follows it (sharp at
# any fractional scale). An explicit number is a PERF OVERRIDE for weak GPUs:
# render lower-res, let the compositor upscale; values above the output's
# scale are clamped to it. NOT display DPI (D-17); mouse speed → `[input]` (D-18).
scale = "auto"                 # "auto" | 0.5–2.0
ui_scale = 1.0                 # HUD / song-select / panel text+size multiplier

[theme]
preset = "midnight"            # "" | "sunset" | "midnight" | "mint" | "mono"
accent       = "#ff66aa"       # overrides preset fields individually
background   = "#0a0a14"
panel        = "#1a1a2e"
text         = "#ffffff"
text_dim     = "#8888aa"
hit_300      = "#66eeff"
hit_100      = "#88ff66"
hit_50       = "#ffcc44"
hit_miss     = "#ff4466"
slider_track = "#ff66aa"
slider_fill  = "#ffffff"

[layout]
menu_form       = "panel"      # "panel" | "minimal" | "fullscreen" | "hidden"
menu_position   = "right"      # "left" | "center" | "right"
menu_width_pct  = 35
corner_radius   = 12
playfield_margin = 5.0         # % of screen kept empty around the 512×384 box
show_song_info  = true
show_score      = true
key_hints       = true

[gameplay]
key_main        = "z"
key_alt         = "x"
background_dim  = 0.4
show_hit_error  = true
universal_offset_ms = 0.0
paused_timeout_s = 30         # PAUSED → demo after N s (T7); 0 = stay paused

[input]
# Mouse / pointer behaviour during PLAYING. In wallpaper/demo mode the pointer
# is always passthrough to the desktop — these apply only while playing.
#
# Hardware mouse DPI is NOT a software setting (adjust it on your mouse);
# mouse_sensitivity below is the user-side multiplier only.
mouse_sensitivity = 1.0     # multiplier on pointer deltas; 1.0 = native feel
raw_input         = true    # true  = zwp_relative_pointer_v1 deltas, bypasses
                            #         compositor acceleration (recommended)
                            # false = absolute wl_pointer position; sensitivity
                            #         is then ignored
invert_horizontal = false
invert_vertical   = false
edge_clamp        = true    # cursor stops at playfield edge, not screen edge

[wallpaper_demo]
autoplay        = true
autoplay_grade  = "S"          # "SS" | "S" | "A" | "B" | "random"
dim_during_demo = 0.7

[keybinds]                     # resolved through Hyprland config, see §8 note
toggle_play     = "SUPER+O"
cycle_songs     = "SUPER+BRACKETRIGHT"
pause           = "SUPER+P"
open_songselect = "SUPER+G"

[paths]
beatmap_dirs = [
    "~/.local/share/hyprbeat/songs",
]
```

Implementation notes:
- `Color` is a newtype with a custom `Deserialize` — malformed hex **fails
  loudly at load**, the watcher keeps the previous config and logs.
- Presets: `[theme] preset` loads a palette, then any explicitly-set field
  overrides it. Implement via serde `#[serde(flatten)]` intermediate struct.
- Config struct is `Arc<RwLock<Config>>` (`parking_lot`); render reads it
  every frame, watcher writes rarely. No per-field atomics.
- CLI overrides via `clap` (add to stack in phase 5): `--volume`, `--config`.
  Updated 2026-11-19: `--map <path>` was listed here as a future clap flag —
  stale since the phase-3 visualizer landed it (with `--set`/`--diff`) as a
  hand-rolled flag, ruling 2026-11-17 (see D-20); clap still brings only the
  config-file flags.
- **First run**: missing `config.toml` → write fully-commented default (§5.3),
  then load it.

---

## 7. Gameplay specification (v0.1 = osu!standard mode only)

### 7.1 Hit objects

| Object | Behaviour |
|---|---|
| **Circle** | Tap within hit window. Judged by time delta: 300/100/50/miss. |
| **Slider** | Head judged as circle; follow the moving ball (ball snaps to cursor if inside follow circle, radius ~2.4×); ticks at `SliderTickRate` intervals; each repeat/reverse re-judges; tail judged; final 300/100/50/miss from fraction of ticks+edges hit. |
| **Spinner** | Rotate cursor (accumulated angle ≥ required revolutions before endTime). Required revolutions from OD. |

### 7.2 Difficulty formulas (classic osu! values — implement these for v0.1)

```
HIT WINDOW 300:  80  − 6·OD   ms      (OD10→20ms, OD0→80ms)
HIT WINDOW 100:  140 − 8·OD   ms
HIT WINDOW 50:   200 − 10·OD  ms

CIRCLE RADIUS:   54.4 − 4.48·CS   osu!px  (playfield 512×384)

APPROACH (preempt, time visible before hit):
  AR < 5:  1200 + 600·(5−AR)/5   ms
  AR ≥ 5:  1200 − 750·(AR−5)/5   ms     (AR10→450ms)
FADE-IN:
  AR < 5:   800 + 400·(5−AR)/5   ms
  AR ≥ 5:   800 − 500·(AR−5)/5   ms
```

> Note: osu!lazer introduced slightly different "lazer-mode" windows; v0.1
> targets the classic values above. If a `[gameplay] ruleset = "lazer"` option
> is ever added, do it as a formula set swap, never a fork of behaviour.

Score (v0.1, classic simplified): each judgement adds its base value (300/
100/50) multiplied by `1 + combo · multiplier / 25`, multiplier from map
difficulty. Accuracy = Σ(50·n50 + 100·n100 + 300·n300) / (300·Σn).
Exact multipliers get pinned in phase 4 with unit tests — treat the above as
the shape, verify constants against the community-documented formula when
implementing.

### 7.3 Slider path math (phase 6 — the boss fight)

- Parse curve into segments (type per segment from control points, §5.1).
- **Bézier** segments: repeated control points mark breaks; concatenate.
- **Catmull-Rom**: uniform, through all control points.
- **Perfect (P)**: circle through first three points; more than three
  points degrade the curve to bezier (wiki-verified 2026-11-13 —
  phase 6 replicates that degradation, not "ignore extras").
- **Length** — **corrected 2026-11-17 (user ruling; the original wording is
  quoted below — §13 hard rule)**: ONE slide (span) of a slider lasts
  `span_ms = length / (SliderMultiplier × 100 × SV) × beatLength` and the
  whole slider `span_ms × slides`, with SV from the active inherited timing
  point (`SV = -100 / inherited beatLength`) and beatLength = ms per beat of
  the active uninherited point. The ×100 is the unit conversion: §5.1
  defines `SliderMultiplier` as the base slider velocity in **hundreds of
  osu-px per beat**, so the travel velocity is `SliderMultiplier × 100 × SV`
  osu-px per beat. The corrected arithmetic landed in `beatmap::timeline`
  (`slider_span_ms`, pinned by a hand-computed unit test: length 300,
  SliderMultiplier 2.0, SV 2.0, beatLength 500 → 375 ms per slide —
  visualizer commit a) and in the committed fixture
  `dev/fixtures/timeline.osz` (Δ-J). The original text read:
  > **Length**: slider duration = `length / (SliderMultiplier · SV) ·
  > beatLength` with SV from the active inherited timing point.
  which is 100× too long (the same numbers give 37 500 ms per slide).
- Convert every path to a **polyline with equidistant arc-length
  parameterization** (sample ~2 osu-px steps, build a cumulative-length LUT,
  binary-search the LUT for `pos_at(d)`). Follow ball, ticks, and rendering all
  consume `pos_at(d)` — one LUT to rule them all.
- Rendering: triangle strip along the path with round caps; track colour from
  combo, fill via border/snaking per config.

### 7.4 Stacking

Consecutive stacked notes (same position, close in time) get rendered with a
small downward offset per stack level; algorithm derived from lazer's
`OsuHitObject` stacking (re-derive from behaviour, do not port code). Phase 6.

### 7.5 Autoplay bot (phase 7) — input simulation, NOT reward injection

**Design (D-15)**: the game loop has exactly ONE input path, fed by a source
abstraction:

```rust
enum InputSource {
    Wayland,   // real pointer/keyboard/touch events (phase 4+)
    Scripted,  // autoplay bot, replay playback (phase 7)
}

// both sources emit the same event type into the same pipeline:
struct InputEvent { at_ms: f64, pos: Option<(f32, f32)>, key: Option<KeyId>, down: bool }
```

The bot is a **pure function `(beatmap, time) → cursor position + taps at
T-0`** that emits the same `InputEvent`s a perfect human would. Judgement,
scoring, HP, hit-error, sounds — all flow through the one real pipeline.
Spinner: rotate the scripted cursor at max RPM.

Grade degradation (`autoplay_grade`) = timing jitter applied to scripted
input events (e.g. `target_acc` 98% → Gaussian jitter until accuracy matches) —
so the hit-error bar, HP drain and combo breaks look *authentic*.

**Why NOT "tell the reward function it hit" (direct judgement injection):**
- One judgement path: if scores can come from two places, they *will* drift
  apart and you chase phantom bugs. Demo mode must be **the real game played
  perfectly**, not a fake score feed.
- Demo mode doubles as a 24/7 pipeline self-test: any logic bug shows up on
  the idle desktop.
- **Unlocks replays for free**: replay playback = the same `Scripted` source
  fed a recorded input stream (osu! `.osr` is exactly that — a recorded
  input stream). Watching replays on your wallpaper becomes a v0.2 feature
  for ~zero extra architecture.
- Recording your own play for replays: log `InputEvent`s during PLAYING —
  the abstraction works in both directions.

Direct `judge(PERFECT)` calls are allowed **ONLY inside unit tests** of
scoring math (§11 I-09), never in the live game.

### 7.6 Deferred to v0.2+ (explicitly NOT in v0.1)

| Feature | Hook already in place |
|---|---|
| `.osr` replay recording + playback | `InputSource::Scripted` (§7.5) — record `InputEvent`s, feed them back |
| osu! skin format support | texture atlas is already swappable; needs a skin-element spec |
| Tablet area mapping (extend `[input]` config section) | `wl_tablet` already handled in `wayland/input.rs`; `[input]` mouse settings ship in v0.1 |
| Difficulty + PP display in song select | `rosu-pp` parked (D-40: NOT in the stack; v0.2+ candidate) |
| In-game beatmap editor | out of scope; enormous |
| `ruleset = "lazer"` timing option | formula-set swap only (§7.2 note) |

---

## 8. Wayland integration details

- **Layer**: `ZWLR_LAYER_SHELL_LAYER_BACKGROUND`, anchored all edges, per
  output (one `LayerSurface` per `wl_output`; render the same scene, accept
  that multi-monitor means mirrored gameplay on all — pick "primary output"
  config for v0.1, `[general] play_output = "primary" | "all"`).
- **Keyboard interactivity**: `on_demand` when PLAYING, `none` otherwise
  (§3.4 — validate in phase 1, record fallback decision here).
- **Frame pacing**: only render inside `frame` callbacks; in PLAYING render
  every callback up to `target_fps_active`; in DEMO skip to hold
  `target_fps_idle`.
- **Keybinds**: Hyprland owns global keybinds. The `[keybinds]` config
  documents what the USER should put in their `hyprland.conf` (e.g.
  `bind = SUPER, O, exec, hyprctl dispatch focuswindow ...` or a small
  `hyprbeat-ctl` helper that talks to the app via a Unix socket control
  interface — decide in phase 7; the socket approach is likely cleaner and
  also enables `hyprbeat-ctl next`, `hyprbeat-ctl pause`).
- **Control socket security (D-14)**: `$XDG_RUNTIME_DIR/hyprbeat.sock`,
  mode `0700`, peer credentials checked via `SO_PEERCRED` (same-uid only);
  refuse to open the socket if `XDG_RUNTIME_DIR` is missing. Another local
  user must not be able to drive your wallpaper.
- **HiDPI / fractional scaling**: per-output scale comes from the compositor
  (`wl_output` scale + `wp_fractional_scale_v1`; buffers via `wp_viewporter`).
  Never assume 1.0. Layout math in logical px; buffer = logical × scale.
  `[render] scale = "auto"` follows it; explicit values are perf overrides
  only, clamped (D-17). Phase 1 MUST exit having tested 100% AND 125%.
- **Minimum compositor**: expect Hyprland ≥ 0.41 (fractional-scale v1),
  layer-shell v4, `wp_viewporter`, `zwp_relative_pointer_v1` (raw input,
  §6 `[input]`; fallback `raw_input = false`). **Confirmed working on the dev
  machine: Hyprland 0.57.1** (Nix build, 2026-11-12 — viewporter,
  fractional-scale, background layer-shell all bind; 165 Hz output). Versions
  below 0.57.1 remain untested.
- **Cursor**: hide the compositor cursor over the surface when PLAYING
  (`wl_pointer` hide via `set_cursor` empty) and draw our own — osu! style.
  In PLAYING, consume `zwp_relative_pointer_v1` motion deltas for raw-input
  aim (§6 `[input]`); fall back to absolute `wl_pointer` position when
  `raw_input = false`. Pointer is always passthrough in wallpaper/demo mode.
  **Phase-1 probe finding (2026-11-12, Hyprland 0.57.1, empty workspace):
  pointer enter/button AND relative deltas all reach the background layer —
  raw input confirmed viable; `raw_input = true` stays the default (D-28).**
- **Debug tooling**: `WAYLAND_DEBUG=1` env for protocol traces; `wgpu`
  validation on in dev builds; `--headless` flag (no layer-shell, offscreen
  render to PNG) for CI and quick iteration without touching the live desktop.

---

## 9. Decision log (do not re-litigate unless `[REVISITABLE]`)

| ID | Decision | Rationale |
|---|---|---|
| D-01 | Native Rust client, not lazer-wrap, not webview | Performance ranking: input latency + 24/7 idle cost dominate; webview last (JS GC, WebKitGTK DMA-BUF issues). |
| D-02 | `smithay-client-toolkit` + `calloop`, **no winit** | winit layer-shell unmerged (rust-windowing/winit#2582). |
| D-03 | `cpal` raw callback, not rodio | The callback is the clock + latency floor. |
| D-04 | Audio clock is the only time source | Sync-to-heard-audio is a structural invariant; wall-clock drifts. |
| D-05 | wgpu + instanced quads + single atlas | Matches the workload (thousands of sprites); theming via instance colors. |
| D-06 | Two-mode input switching via layer-shell double-buffered state | No flicker, no focus hacks. |
| D-07 | Clean reimplementation, zero lazer code ported | Format spec is public; porting C#→Rust is more work than reimplementing, and keeps the story clean. |
| D-08 | Tool-maker legal posture; no hosting ever (v0.x non-goal) | No DMCA machinery needed; VLC/mpv category. |
| D-09 | Name must never contain "osu" | Trademark enforcement. "hyprbeat" is the product name (settled — see D-19). |
| D-10 | Classic timing/scoring formulas for v0.1 | Matches community expectations; lazer ruleset deferred. |
| D-11 | Single main thread for logic+render; RT audio separate | Simplicity; split render thread only if profiling demands. |
| D-12 | osu!standard mode only in v0.1 (`Mode: 0`) | Taiko/Catch/Mania = explicit non-goals for v0.1. |
| D-13 | SQLite deferred; JSON index for v0.1 | One less dep; migrate when library ops get slow. `[REVISITABLE]` at phase 8. |
| D-14 | Unix-socket control interface (`hyprbeat-ctl`) for keybind actions; socket at `$XDG_RUNTIME_DIR`, mode `0700`, `SO_PEERCRED` same-uid only | Hyprland binds shell out; app keeps state; local privilege separation. (Confirm in phase 7.) |
| D-15 | Autoplay demo + replays use **simulated input** through a single `InputSource` abstraction; direct judgement injection is unit-test-only | One judgement path (two score sources = phantom bugs); demo = real game played perfectly; input abstraction unlocks `.osr` replay playback later. |
| D-16 | Audio clock has an explicit **degraded wall-clock fallback** (no/lost audio device) | I-01 assumes a working stream; without a fallback phase 2 stalls on any PipeWire failure. Degraded state is HUD-visible, scores unranked. |
| D-17 | Output scale follows the compositor; user config exposes only `ui_scale` and a perf-only `[render] scale` override (clamped) | Wayland-correct: client-side "DPI" settings fight the compositor → blur / mis-sized rendering. |
| D-18 | Mouse speed = software sensitivity multiplier on pointer deltas (NOT a DPI setting); hardware DPI is the user's mouse config. Default `raw_input = true` bypasses compositor acceleration for predictable aim. Sensitivity applies only in PLAYING, never in wallpaper passthrough. | Wayland clients cannot set mouse DPI (that's hardware/libinput). What rhythm players want — "1 pad unit = N osu!px" — is a sensitivity multiplier; raw input removes inter-compositor aim inconsistency. |
| D-19 | Product name is `hyprbeat` (was working title "beatpaper"). Settled pre-code while the rename is free. | Satisfies D-09/I-04 (no "osu"). Aware of namespace overlap with Hyprland's `hyprpaper` (Vaxry's wallpaper daemon — different function: rhythm game vs static wallpaper); accepted the association as net-positive ecosystem fit. Do not re-litigate without a concrete conflict (trademark claim or documented user confusion). |
| D-20 | Phase-1 CLI is a minimal hand-rolled parser (`--headless --timeout --size --scale --out --testcard --probe --fps`); clap still lands in phase 5 with the config flags (§6). Phase 3 extended it with `--import PATH` / `--library-root DIR` (§5.2) — still clap-free. Updated 2026-11-19: the visualizer commits extended the phase-3 CLI scope further — `--map PATH` / `--set KEY` / `--diff NAME` (ruling 2026-11-17, Δ-L's strict per-flag split) plus their render/audio wiring in commit b2 (`--audio` override, `--no-audio`, `--headless` still-frame, Δ-F) — still clap-free | §4 "keep the dependency tree small"; every phase-1 flag is a dev/diagnostic flag |
| D-21 | Live rendering = one wgpu surface per output created over raw Wayland handles; fractional scale = buffer `round(logical×scale)` mapped 1:1 onto logical size via `wp_viewporter` source/dest; without viewporter, fall back to `wl_surface.set_buffer_scale(round(scale))` + warn. The wgpu 30 instance is handed the `wl_display` (`InstanceDescriptor::display`) so the GLES backend can present on Wayland. | Pixel-correct fractional scaling (D-17/I-11); wgpu-30-specific requirement discovered during the phase-1 build |
| D-22 | Wallpaper surfaces default to an EMPTY input region + `keyboard_interactivity=none` (pointer passthrough, I-13); `--probe` temporarily maps full input + `on_demand` to measure Q-1/Q-2 from the live desktop | Phase 1 must never eat desktop input; the probe doubles as the §14 instrument |
| D-23 | Frame loop: render only inside frame callbacks; idle cap by skipping with an EMPTY commit (some compositors only fire callbacks after a commit); a 250 ms watchdog re-requests callbacks (occlusion ⇒ callbacks stop ⇒ ~0 % CPU is expected and logged once) | §3.5 made concrete + self-healing; whether the empty commits are actually needed on Hyprland is Q-3 |
| D-24 | Live mode defaults to a 120 s safety `--timeout` (0 disables; probe defaults 10 s) | §12.3 "a broken build can't strand the user"; retire the default in phase 7 when real mode switching exists |
| D-25 | Toolchain pinned at phase-1 scaffold: edition 2024 / rust-version 1.85; wgpu 30 (vulkan+gles features only), sctk 0.21.1, wayland-client 0.31 with `system`+`dlopen` (raw `wl_display`/`wl_surface` pointers for wgpu surface creation; libwayland dlopened at runtime), wayland-protocols 0.32 (`staging`+`unstable`), calloop 0.14 + calloop-wayland-source 0.4; `Cargo.lock` committed | §4 "pin versions at phase-1 scaffold"; wgpu 30 API deltas (present moved to `Queue`, sRGB targets want linear shader input) were absorbed during the build |
| D-26 | First frame after a configure is presented **eagerly** (request callback → present, in that order); the starvation watchdog distinguishes "never rendered" (present one — deadlock fallback) from "rendered before, starved" (re-arm by request+commit or a bare commit, never a forced second concurrent callback, never a buffer present — occlusion must stay ~0 cost) | Live finding 2026-11-12: Hyprland does not composite a layer surface that has never attached a buffer, so no frame callback ever arrives to trigger frame 1 (observed: rendered=0, watchdog_rearms=20 for 10 s); a bare `wl_surface.frame` re-request without a following commit arms nothing. Also removes the double-arm hazard: each on_frame_done begets exactly one request, so a forced second pending callback would persist forever. |
| D-27 | **[SUPERSEDED by D-28 — probe conclusions (b) and (c) were confounded artifacts; (a) stands]** Phase-1 input probe v1 (Hyprland 0.57.1): (a) background-layer `on_demand` keyboard interactivity is protocol-supported; (b) relative pointer delivers nothing → `raw_input = false`; (c) zero pointer events observed | Probe v1 ran with a terminal window on the desktop, which correctly captured all pointer/keyboard input (windows sit above the background layer). (a) was confirmed by run 3; (b)/(c) were measurement error |
| D-28 | Probe v2 (2026-11-12, Hyprland 0.57.1, EMPTY workspace): background-layer surfaces receive FULL input — `wl_pointer` enter/button/motion, `zwp_relative_pointer_v1` deltas (4596 events in 10 s), sustained keyboard delivery (65 key events under auto-granted focus). `raw_input = true` stays the v0.1 default as designed; no `Layer::Bottom` workaround needed. Protocol for all future input probes: run on an EMPTY workspace (windows above the background layer legitimately consume input — that IS the wallpaper-mode passthrough working). | Corrects D-27(b)/(c); best-case outcome for §6 `[input]` and the §3.4 T1 "click desktop → play" transition — both mechanisms confirmed deliverable |
| D-29 | Hyprland 0.57.1 does **not** stop frame callbacks to a background-layer surface under true fullscreen occlusion (run 6: EasyEffects, opaque, `fullscreen: 2` verified via `hyprctl activewindow`, waybar killed, 35 s) — callbacks continued at ~165 Hz (two reports dipped to ~132/106 Hz during the window's startup churn; never stopped), rendered=137/5 s, watchdog_rearms=0, CPU 0.8–1.0 % ≈ visible cost. §3.5 free-pause assumption falsified on this machine; §3.6 occluded budget amended to ≈ visible (≤ 2 %); real pause = phase-7 mode switch (stop requesting frames). Caveat: gpu-screen-recorder was running during the test (capture may force full-scene compositing — optional retest without it) | Run 6 of the §3.6 spot-checks; runs 1–5 hit confounds (maximize-variant keybind, translucent browser/kitty, one exit-127 no-op run) |
| D-30 | Audio output config: open the cpal stream **at the decoded file's native rate** when the device advertises it (PipeWire always does), else fall back to a device-supported rate with the decode resampled at load time (windowed-sinc, cutoff 0.85·lower-Nyquist, 24 zero-crossings/side — measured ≈ 63 dB worst-case SNR; resampling NEVER happens in RT). The clock then counts exactly the file's samples in the common case. Cache stores the **native-rate** decode so it stays valid across sessions regardless of negotiated stream rate | Exact clock math at file rate for free; PipeWire resamples server-side with a better resampler than we would ship; the client-side sinc only covers the rare ALSA-direct mismatch (its cutoff is deliberately below the textbook 0.95: integer-spaced taps at near-Nyquist cutoff make the truncated kernel's alternating lobes reinforce at Nyquist — measured flat ≈1.6× gain, 15 dB SNR; 0.85/24-taps measures 63+ dB) |
| D-31 | I-02 made concrete for the mixer: the RT callback only touches single-word atomics (`samples` via one `fetch_add` per callback; `song_start`/`paused`/volume/envelope as relaxed loads/stores), a pre-allocated bounded SPSC queue (64 events) + fixed 8-voice array via `UnsafeCell` state owned by the single callback thread, and writes into the caller's buffer. **No locks, no allocation, no `tracing` (it allocates), no panic-capable indexing.** Diagnostics are counted in atomics (queue-full drops, voice exhaustion, clipped frames) and read by the main tick | The "ONLY AtomicU64::fetch_add" wording of I-02 is the clock-counter mechanism specifically; other one-word state must cross the boundary too. Recorded here so nobody re-litigates the wording later |
| D-32 | Decode cache format v1 ("HBD1" magic): 18-byte little-endian header (channels u16, rate u32, frames u64) + interleaved f32 LE payload, keyed by SHA-256 of the SOURCE file at `~/.cache/hyprbeat/decoded/<sha256>.f32`, written atomically (tmp+rename); a corrupt/failed cache entry never fails the load — it re-decodes (I-08 posture) | Native-rate payload keeps entries device-independent; content addressing gives dedup for the phase-3 library (§5.2) |
| D-33 | Phase-2 dev hooks: **SIGUSR1 = pause, SIGUSR2 = resume** (with §3.3 rebase), and `--latency-test` reuses the probe-style keyboard binding (empty workspace + on_demand). Signals are registered BEFORE the audio engine starts so the cpal thread inherits the blocked mask (an unmasked audio thread would take USR1's default terminate action). Both retire in phase 7 when real mode switching + the control socket land | Scriptable pause validation without input machinery (`dev/validate-phase2.sh` step 3); calloop's signalfd source is the mechanism |
| D-34 | Bundled hitsounds are ORIGINAL: `dev/gen_assets.py` (committed, seeded, deterministic) synthesized `assets/hitsounds/{normal,clap,whistle,finish}.wav` (16-bit PCM 44.1k mono) and `assets/test-tone.wav` (12 s, 440 Hz with 2 Hz amplitude beats — the sync/pause validation signal). Embedded via `include_bytes!`. Provenance audit = script + `assets/hitsounds/NOTICE.md` (I-03) | Zero third-party audio bytes in the repo; the test tone doubles as an audible+visible sync reference for validation |
| D-35 | I-12 phase-2 stand-in: the degraded wall clock shows as a **pulsing amber band along the top edge of the shader output** (no text renderer exists until phase 8's cosmic-text). `--no-audio` forces the path for validation. The real "⚠ timing degraded — no audio" HUD string lands in phase 8; anything silent remains a bug | The invariant demands visibility NOW, not in phase 8; a shader band is cheap and unmissable |
| D-36 | Criterion added as a dev-dependency ONLY (`default-features = false` + `cargo_bench_support`) with `benches/audio.rs` under `harness = false`; the release dependency tree is untouched (§4). A `src/lib.rs` facade exists so benches can import the modules (binary stays thin) | §12.3 mandates criterion benches for the clock math from phase 2 on; dev-dep-only keeps the shipped tree small |
| D-37 | **Output buffer: request `BufferSize::Fixed(512)` by default (amended 2026-11-16 — user-ruled; was `Fixed(256)`)**, `--buffer N` CLI (16–8192, 0 = device default); if the host refuses a fixed size, fall back to the device default with a warn log — never fatal (D-16 posture). One-time startup warn when the EFFECTIVE fixed request is below 512 (`small_fixed_request`, threshold test-pinned; `--buffer 0` never warns); the warning is tool-neutral ON PURPOSE — it names no capture product (the machine-specific workaround is recorded in this row's capture note only). Why 512 — measured, ONE machine (PipeWire 1.6.11), run counts approximate (session notes, not scripted counters), **[REVISITABLE]**: requesting 256 or 384 drove the PipeWire graph to a 64-frame quantum, and with a capture tap attached to the output FIRST and the game stream started SECOND the live output crackled intermittently (order-dependent — the reverse order was clean); seen on both the IEC958 and the analog sink; captured audio stayed clean throughout and pw-top ERR stayed flat; without a tap attached, quantum 64 did not crackle in my runs (uncontrolled). The claimed threshold is only "384 and below crackled, 512 and above clean" — nothing in between is measured (416/448/480 untested); 512 is the smallest request the quantum model (graph quantum = greatest power of two ≤ N/4) derives as clean (512/768/1024 all ran at quantum 128). Sizes ALSA refuses outright — fixed N not divisible by 4, e.g. 385/399 — fall back to the device default: those runs logged "device refused the fixed buffer size" with frames_per_callback=1411, so they never measured a 385-frame buffer. Capture note (HERE ONLY — the code warning stays tool-neutral): gpu-screen-recorder's inverse-app audio match `app-inverse:PipeWire ALSA [hyprbeat]` avoided the crackle on the dev machine; it depends on the ALSA client name (follows the process name), so it breaks if that name changes. Original rationale (2026-11-13, measured): validation run 1 negotiated a 32 ms / 1536-frame device default period, so the §3.6 input→sound budget (p95 audible ≤ 25 ms) was arithmetically unreachable (measured p95 62.58 ms = mixed 30.58 + period 32); Q-9's documented contingency engaged with data; the negotiated geometry is still observed at runtime (`frames_per_callback`) and printed by `--latency-test` (Q-11) | The budget is the point of the project (D-01); the 2026-11-16 amendment is a quantum/crackle ruling, not a latency one — 512 ≈ 10.7 ms @ 48 kHz stays inside §3.6 (budget test bound 7.0 → 12.5 ms = half the 25 ms budget; the dev machine negotiated a 2.67 ms callback period, tap→sound p95 5.17 ms), and the callback-rate cost stays bench-bounded (mix 512-frame 2.13–2.91 µs ≪ the period). **[SUPERSEDED 2026-11-16 — kept for the record, §13 hard rule]**: the original "Fixed(256) ≈ 5.3 ms @48 kHz" misread cpal's `BufferSize::Fixed(N)` — on ALSA it maps to period N/4 + ring N, so 256 frames is the RING length and the ALSA period is 64 frames ≈ 1.33 ms, exactly the observed run-2 callback period (Q-11 corrected accordingly) |
| D-38 | **Log-format contract for validation greps** (learned in run 1): tracing-subscriber's default formatter prints non-message string fields Debug-QUOTED (`cache="miss"`) while numbers print bare; and on the dev machine's redirected logs even numeric field greps (`rate=`, `song_ms=`) matched nothing — consistent with ANSI escapes around field names/`=` (verified against tracing-subscriber 0.3.23 source: field name painted italic, `=` painted dimmed). Fixes, in force from now on: (a) log greps in dev scripts must be ANSI-stripped (`sed $'s/\x1b\[[0-9;]*[mK]//g'`) and quote-tolerant (`cache="?miss"?`); (b) string fields we grep for use the `%` Display sigil to print bare (`cache=%(...)` — music decoded line now does); (c) dev scripts print the FULL matched line on extraction failure so misses self-diagnose; (d) phase scripts keep their log dir when anything fails (path printed) | A grep that silently matches nothing turns a passing system into a FAIL with no evidence; run 1 burned a dev-machine round trip on exactly that |
| D-39 | **`build_stream` ownership: one `Arc` clone per cpal callback closure** (fix for the E0382 that shipped in the 2026-11-13 fix drop). What happened: that drop was edited in a recycled sandbox that could no longer compile (no alsa/xkb headers), so the callback wiring never got borrow-checked — `let shared = shared.clone();` shadowed the `&Arc` param, the `move` data callback consumed the binding, and the error callback's own `let shared = shared.clone();` then borrowed a moved value. Fix in `src/audio/mod.rs`: the data callback captures its own `shared_data` clone; the error callback clones the ORIGINAL param (both callbacks must own an `Arc` — cpal requires `Send + 'static` closures). Process lesson, in force: **a re-delivery that cannot run at least `cargo check --all-targets` in its own sandbox is not verified** — byte-diff, fmt and grep anchors caught nothing here; this time check + fmt + clippy `-D warnings` + `test --lib` (84 passed) all ran green before sending | E0382-class ownership bugs are invisible to byte-comparisons; "awaiting run 2" was actually "run 2 cannot start". One compile gate in the producing sandbox keeps dev-machine round trips single-purpose |
| D-40 | Phase-3 parser is OUR OWN pure module (`src/beatmap`, §5.1) — **rosu-pp is NOT added**. §4's verify-in-phase-3 done (docs.rs, rosu-pp 4.0.1, checked 2026-11-13): it exposes a calculation-oriented `Beatmap` parsed via `Beatmap::from_path` (file I/O), a port of lazer's difficulty/PP calculators, with no documented old-format lenient parsing, no raw per-object fields (hitSample / edge sounds / combo skip), and no zero-I/O parse satisfying I-09. The game's loader stays dep-free and pure; rosu-pp stays parked as a candidate only for star-rating/PP display (v0.2+, revisit then). | Own parser keeps the tree small (§4), I-09-pure + unit-testable, and the D-07 posture clean; PP calc is not v0.1 scope. |
| D-41 | Known-hash re-import (Q-13) = **REFERENCE**: if the incoming file's SHA-256 is already indexed and the canonical copy exists, record a reference and write nothing. Import AND load verify the canonical target exists; a missing target is repaired by re-extracting the incoming bytes at the new target and repointing the entry (mandated test). Deleting a canonical extraction while still referenced is out of scope for the library-index commit → §14 Q-14. | §5.2 content addressing + the D-32 hash-keyed decode cache already store identical bytes once; re-extraction is wasted I/O. User-ruled 2026-11-15. |
| D-42 | **Map-update re-import = explicit REPLACE.** When hash-UNKNOWN bytes are stored at a target path another entry still claims (same set-id + entry name, different bytes), that entry is displaced BEFORE the write: its index entry removed, the new bytes written over the file, the new hash inserted at that path (`Imported::replaced` reports the displaced hash). Known hashes NEVER displace (D-41 reference wins, nothing written); the dangling-repair branch carries the same guard. Documented crash window: bytes hit disk before the batched index save (osz.rs ordering guarantee), so a crash mid-import can leave a stale claim until the next import of that hash — load verifies existence, not bytes; a byte-verify pass is parked as §14 Q-15. Mandated tests: unit in osz.rs (replace, dedup-no-displace, repair-displaces) + end-to-end in import.rs. | Overwriting while the old entry claims the path makes the index lie (old hash → new bytes). Refusing breaks the re-import-the-updated-.osz story; hash-suffixed names break the `songs/<set-id>/<name>` layout. User-ruled 2026-11-15. |
| D-43 | **`.osz` routing (import library commit)**: keep = `*.osu` + audio (`.mp3 .ogg .flac .wav` — mirrors the symphonia features) + images (`.jpg .jpeg .png`); everything else (video, `.osb`, skins, unknown) is skipped and reported. One `.osz` = one set: the set id comes from the kept `.osu` files' `[Metadata] BeatmapSetID` via a lenient metadata-only scan — NOT `parse_osu`, which mania diffs fail by design (D-12) while the importer must store bytes verbatim. All kept `.osu` must agree (conflict or submitted/unsubmitted mix = hard fail). Submitted → `songs/<set-id>/<entry name>`; unsubmitted (all ids ≤ 0/absent, per user veto of the hard fail) → `songs/unsubmitted/<hash8>/<entry name>`, `hash8` = first 8 hex of SHA-256 over, for every kept entry sorted by raw name, the line `<raw name>\n<sha256-hex>\n` — deterministic, so re-imports dedup (formula `[REVISITABLE]`). Entry names land verbatim after `sanitize_rel_path` + `.`-component/separator normalization (no case folding — Linux FS is case-sensitive). | §5.2 layout + the handoff note ("keep audio/.osu/bg image; skip video/.osb/skins"). Unsubmitted maps must not hard-fail (user veto P1) and must dedup deterministically. |
| D-44 | **`.osz` failure posture**: hard fail BEFORE any write on — no kept `.osu`, set-id conflict, two entries resolving to the same target (different raw spellings; same-name duplicates are collapsed by zip's reader before resolution, last wins — pinned by test), declared per-entry/total/entry-count caps (512 MiB / 2 GiB / 10 000, `[REVISITABLE]`). A failed import never touches `index.json` (fail-before-write, test-pinned). Unsafe entry names and filter misses are skips, reported. Every read is `take()`-guarded so a lying local header cannot exceed the per-entry cap; an actual-oversize abort mid-store leaves written bytes unindexed (index saved only at the end, osz.rs ordering guarantee). The index is saved once per import and only when mutated — a pure dedup re-import leaves `index.json` untouched. | Zip bombs and broken archives must never cost bytes or index state; ambiguity is refused, garbage entries are skipped — the split mirrors `sanitize_rel_path`'s doc ("the importer pre-filters skips with it, hard failures surface as BadPath"). |
| D-45 | **Library loading = per-set manifest (index schema v2). User-ruled 2026-11-15: ACCEPT — the user's ruling at the commit-5 plan review ("record it as my ruling"), with the v1-reads-as-v2 migration below; implementation LANDED in commit 6 `1192a6e` (2026-11-16) — `osz.rs`: `INDEX_VERSION` 2 + `SetManifest`, `record_set_manifest` (wholesale replace, the D-42 posture), `resolve_set` (set → manifest → hashes → canonical paths), all test-pinned; `import.rs` records EVERY kept entry after the store pass; `resolve_set` has no live caller yet — the visualizer's loader is its first consumer.** Why v1 cannot load a deduped set: D-41 dedup records only the EXISTING canonical path — when set B's file dedups into set A's copy, `store_file` returns without ever persisting that `songs/B/<name>` was supposed to exist. A directory-walk loader then finds B's `.osu` files but not B's audio, and a hash lookup cannot recover the mapping (the missing file's hash is unknowable from disk — B's `.osu` names the audio file but not its hash). Ruling: v2 adds `sets: BTreeMap<set-key, { entries: BTreeMap<entry-name, sha256> }>` recorded by the importer for EVERY kept entry (deduped or not); loaders resolve set → manifest → hashes → canonical paths; set-key = `<set-id>` or `unsubmitted/<hash8>` (the D-43 routing keys). Migration: a v1 index is READ as v2-with-empty-`sets` + a warn ("re-import your .osz files to rebuild manifests" — D-41 dedup makes that free); an index NEWER than supported stays a hard `Corrupt` (D-13) — one-directional ON PURPOSE: an OLD BINARY CANNOT READ A V2 INDEX. | A set whose audio dedups into another set must stay playable — the D-41 reference model is only sound if the set→files mapping survives dedup; song select (phase 8) needs set listing anyway. Hash-lookup-only was rejected: the requesting set's name→hash mapping is lost at dedup time. |

---

## 10. Build phases & status

| Phase | Scope | Exit criteria | Status |
|---|---|---|---|
| **0** | Architecture (this document) | CONTEXT.md complete | ✅ **DONE** |
| **1** | Cargo project, layer-shell surface, render loop, frame callbacks | Gradient/textured surface on Hyprland background, `--headless` PNG works, correct at 125% fractional scale | ✅ **DONE (2026-11-12, Hyprland 0.57.1)** — gradient live at 100 % (~27.4 fps @ 30 cap, 165 Hz output); test card sharp at 100 % AND 125 %; headless PNG confirmed; probes on an empty workspace: pointer enter/buttons, relative deltas (4596), sustained keys (65) — Q-1/Q-2/Q-6 PASS (D-28; D-27 superseded). 2 live render bugs fixed en route (D-26, frame-gate mix-up). §3.6 budgets: visible 0.7–1.0 % of one core across all runs (≤ 2 % — PASS), RAM 53 MB engine-only (≤ 150 MB — PASS), cold start ~0.3 s (≤ 2 s — PASS), occluded ≈ visible ≈ 1 % — the "~0 % free pause" is falsified on Hyprland 0.57.1 (D-29/Q-7; callbacks keep flowing under verified true fullscreen); real pause duty → phase 7 mode switch. |
| **2** | Audio engine: cpal callback, clock, decode cache, mixer, universal offset | Wallpaper animation synced to music; pause/rebase correct; degraded wall-clock path tested | ✅ **DONE (2026-11-12, run 2 at commit 851e68b): dev/validate-phase2.sh = 14/14.** Music sync (user y) and degraded amber band (user y). Q-8 answered: stream `rate=44100 channels=2` — the file's native rate accepted (mono source duplicated to stereo), clock counts the file's samples. §5.2 cache: miss→hit verified, entries under `~/.cache/hyprbeat/decoded/<sha256>.f32` (layout bug fixed en route: `cache_path` had written at the cache root, so the script's wipe never took effect). Pause/rebase: freeze at 1931 ms, final 4933 (expected ≈4931). D-37 live: `buffer=fixed-256`, observed callback period 1.33 ms (was 32 ms device default). §3.6: tap→mixed p50 0.64 / p95 1.27 ms; tap→sound p50 1.98 / p95 2.60 ms (≤ 25 ms — PASS, Q-9 estimate); tap→flash p50 13.31 / p95 35.06 ms. Benches: mix 512-frame stereo 2.15 µs (0.16 % of the 1.33 ms period); clock time_ms 1.75 ns; pause+resume 5.02 ns; resample 10 s stereo 44.1k→48k 30.8 ms (one-shot, off-RT). En-route fixes: D-37/D-38 script greps, E0382 in `build_stream` (D-39), cache layout. Optional spot checks (cold start ≤ 2 s, RSS ≤ 150 MB, CPU ≤ 2 %) closed 2026-11-13 (warm-up run; numbers + caveat in close-out) |
| **3** | `.osz`/`.osu` parse, golden tests, library index, hash dedup | Map loads; circles+timing visible on timeline (visualizer) | ✅ **DONE (user ruling 2026-11-21 — ≈200 MB RSS accepted over the 150 MB budget; open items stay listed and carried)** — session 1 (2026-11-14): parser (`31e6175`, D-40) + golden corpus (`5c61c05`) landed. Session 2 (2026-11-15): D-41 ruled (REFERENCE, §9) + library index landed (`a579ca1`: XDG dirs I-07, `index.json` D-13 v1, SHA-256 dedup, D-41 reference + dangling repair; serde/serde_json pulled forward per §4) + refactor commit A `24707a1` (`refactor: clippy fixes for rust-version 1.88`: `rust-version` 1.85→1.88 ahead of `zip 9.6`'s MSRV floor + the 10 clippy hits at 1.88 fixed as 8 behavior-preserving rewrites; applied on the dev machine — gates green, 128 tests, Wayland smoke pass) + commit 4 = `.osz` zip import library (`src/beatmap/import.rs` + D-42 replace-on-update in `osz.rs`: allowlist filter, set-id routing, unsubmitted `unsubmitted/<hash8>` dirs, fail-before-write caps — D-43/D-44; `zip 9.6`; committed `f4d1cb7` and PUSHED — dev-machine gates green, 143 tests). Session 3 (2026-11-15): commit 5 = import CLI (`--import PATH`/`--library-root DIR` + `run_cli` + D-38 log/exit contract) + `dev/validate-phase3-import.sh` (22 synthetic checks green in the producing sandbox against a clone of `f4d1cb7`; real-specimen section rides `OSZ_SPECIMEN`, Q-10) + committed fixtures (`dev/fixtures/`, generator committed — user-OK'd at the plan review); D-45 user-ruled ACCEPT (§9). Session 4 (2026-11-16): commit 6 `1192a6e` = D-45 index v2 LANDED (per-set manifests, v1-reads-as-v2, `resolve_set` loader — ahead of the visualizer) + D-37 amended (buffer default 256 → 512: one-machine capture-tap crackle finding, [REVISITABLE]) + mixer callback-size invariance test — dev-machine gates green (fmt/clippy clean, 157 tests, script 25/0/1, bench no regression: mix 512-frame 2.13 µs) + commit 7 = the docs record (CONTEXT.md only). Real-specimen validation RAN: Q-10 CLOSED (set 2536560 — script 30/0/0; synthetic 25/0/1). Next: the timeline visualizer, opened with a DESIGN ROUND (plan → user OK → code; consumes the landed D-45 loader; specimen paths stay outside the repo, I-03) → phase-3 exit validation. Session 5 (2026-11-19): the visualizer LANDED — commit a `d3abcd4` (timeline load, log, exit — the D-45 loader's first consumer; 173 tests), commit b1 `b68652e` (instanced quad pipeline + timeline scene, D-05; 180 tests), commit b2 `e7bf95b` (live + headless wiring: `--audio` override, PlainWall parked / DegradedWall + amber band, Δ-F/Δ-M; 183 tests) — dev-machine gates green at each. Commit c (this docs commit): the §7.3 ×100 correction, the §6 `--map` + D-20 phase-3-CLI-scope updates, the session-5 record + Δ registry, the committed `dev/fixtures/timeline.osz` (Δ-J) + generator change, and `dev/validate-phase3-visualizer.sh` (Δ-G — the synthetic suite + the Q-10 halves behind `OSZ_SPECIMEN`). **Phase-3 exit validation RAN 2026-11-21** — synthetic suite green; real set 1049618: cold start ≈221 ms PASS, peak RSS ≈200 MiB (VmHWM 205088 kB) vs the 150 MB budget, accepted by user ruling; AudioLeadIn live and sync accuracy still unmeasured (session-5 record). |
| **4** | Hit detection, judgement windows, combo/HP/score, hitsounds; pointer input (`wl_pointer` + `zwp_relative_pointer_v1`, §6 `[input]`) | Fully playable circles-only map; score/Acc/HP live | **IN PROGRESS** — session 1 (2026-11-26): design round closed (plan rev C — rulings Q-A..Q-K + correction rounds). Commit a = the judgement core + unit pins (Δ-P..Δ-T + Δ-AJ — registry in the phase-4 record below), re-delivered 2026-11-27 after review round B (module path `src/game/`, rev-A point 3 boundary, fail latch — see the phase-4 record), then applied and pushed as `30f39f3` on origin/main (dev-machine gates as pasted by the user: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test --lib` 207 passed — recorded there, not claimed elsewhere). Commit b = the gameplay scene (Δ-V/Δ-AD/Δ-AE + the Δ-AM pin mechanism) delivered 2026-11-27 against `30f39f3`; verified by the reviewer (hashes match, fmt/clippy clean, 219 tests, both pin frames render, test-card and timeline renders byte-identical, Δ-AM accepted) but returned for the missing rev B point 10 features — re-delivered as round 2 on 2026-11-28 (judgement feedback rings over a minimal `JudgementEvent` log in `src/game`, the centred hit-error bar + mean marker, earliest-pending-on-top draw order, two-row combo pips with the sub-10 partial rule; pin frames rendered and checked in the sandbox via lavapipe) — see the phase-4 record. Round 3 same day: the round-2 patch had been built on the WRONG base (the unformatted commit-a tree) — re-delivered against the FETCHED clone at `30f39f3` (blob hashes verified) after a 3-way port, with the user's five rulings: the false 15-fmt-hunks claim retracted and the fmt-clean delivery restored, the `manual_range_contains` lint fixed, combo pips re-ruled to units/tens rows (both full at 100+, no partials, midplay pin combo 7, HUD worst 47, MAX_INSTANCES bound 175), and Δ-AM recorded as user-accepted on the reviewer's recommendation with mine-vs-reviewer attribution — see the phase-4 record. Commit b pushed as `b9db348` (2026-11-28; dev machine: fmt --check clean, clippy -D warnings clean, test --lib 223 passed, both pin frames rendered). Commit c = the input translation layer + CLI stand-ins (2026-11-28 record below). Commits d–e pending: `--play` lifecycle + hitsounds, validation script. |
| **5** | Config system (§6 exactly), presets, hot reload, CLI flags | Edit config.toml live → theme/layout changes without restart | ⬜ |
| **6** | Sliders (§7.3), spinners, stacking, new-combo colours | A modern tech map plays correctly end-to-end | ⬜ |
| **7** | Mode switching, autoplay bot, `hyprbeat-ctl` socket, keybind docs | Click desktop → play; focus loss → pause; demo mode visible; socket `0700` + same-uid only | ⬜ |
| **8** | Song select UI, HUD polish, README, license, release tarball, **NixOS flake package output** (§12.1) | **v0.1.0** tag | ⬜ |

**Rules**: one phase per chat session. A phase may be split across sessions;
never merge two phases into one session if either is non-trivial. A phase is
DONE when its exit criteria pass AND the §3.6 budgets hold where measurable.

---

## 11. Invariants (must hold in every phase)

| ID | Invariant |
|---|---|
| **I-01** | Gameplay time comes ONLY from the audio clock (`Clock::time_ms`). `Instant::now()` is never used for gameplay time. |
| **I-02** | The audio callback never allocates, never locks, never panics. Only atomics and pre-allocated buffers. |
| **I-03** | The binary ships zero copyrighted bytes (audio, images, fonts bundled must be CC/PD/original; fonts: use a CC0 font e.g. Inter under OFL — check OFL terms, fine). |
| **I-04** | Product naming/branding never contains "osu". |
| **I-05** | Mode switching uses double-buffered layer-shell state; no window recreation, no flicker. |
| **I-06** | A broken `config.toml` can never crash or freeze the app: log, keep previous, keep rendering. |
| **I-07** | XDG paths only (`directories` crate). No writes outside config/data/cache dirs + temp. |
| **I-08** | Panic in any thread ≠ dead wallpaper: catch at thread boundary, log, keep the surface alive with last-good frame where feasible. |
| **I-09** | All core modules (parser, rules, logic, slider math, clock) are unit-testable with zero Wayland/audio I/O. |
| **I-10** | This file is updated at the end of every session: status table + new decisions appended. |
| **I-11** | Surface scale always follows the compositor (`scale = "auto"`); a manual `[render] scale` is a perf override only, clamped to output scale. |
| **I-12** | Degraded timing (wall clock) is always HUD-visible; silent timing degradation is a bug. |
| **I-13** | Mouse sensitivity (§6 `[input]`) affects only the in-playfield cursor during PLAYING; wallpaper/demo-mode pointer passthrough to the desktop is always 1:1, never scaled. |

---

## 12. Environment, testing & tooling

### 12.1 Development environment — **NixOS** (target machine is NixOS)

The dev machine runs NixOS + Hyprland. Implications:

- **No rustup.** Use the Rust toolchain from nixpkgs inside a flake devshell.
  Mixing rustup toolchains with nix-provided system libs is THE classic
  NixOS Rust link failure — don't do it.
- **Devshell** (`flake.nix` — written in phase 1 as the sketch below refined
  for the realized stack; `nix develop` validated on the machine 2026-11-14 —
  session-1 gates + commit ran inside it; see the minimal-contents note
  below):

```nix
# flake.nix (devshell sketch — validate in phase 1)
{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";   # adjust for aarch64 if needed
      pkgs = nixpkgs.legacyPackages.${system};
      libs = with pkgs; [
        wayland          # wl protocols/client headers (sctk build)
        libxkbcommon     # keymap handling
        vulkan-loader    # wgpu link + runtime
        alsa-lib         # cpal (cpal speaks ALSA directly on Linux)
      ];
    in {
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          rustc cargo clippy rustfmt rust-analyzer
          pkg-config
        ] ++ libs;
        # wgpu/vulkan loader must be discoverable at runtime
        shellHook = ''
          export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath libs}:$LD_LIBRARY_PATH"
        '';
      };
    };
}
```

- Devshell contents are minimal: the Rust toolchain + stdenv basics
  (bash, coreutils, sed, tar, git) — and no python3 (phase-3 session 1: a
  fixture generator assumed it and died with command not found). Anything
  pasted INTO the devshell must be pure bash (heredoc + sed/printf); borrow
  one-off tools with `nix shell nixpkgs#python3` rather than widening the
  flake.

- **Runtime audio**: cpal opens ALSA devices; on a standard NixOS desktop,
  PipeWire's ALSA compatibility layer satisfies this (standard Hyprland
  setups already enable it). If stream-open fails: check
  `services.pipewire.alsa.*` in the NixOS config.
- **Runtime graphics**: Vulkan loader + Mesa drivers are already present on
  any Hyprland NixOS box (the compositor itself needs them) — the devshell
  `LD_LIBRARY_PATH` covers dev; the final packaged build wires it via
  `runtimeDependencies`.
- **QoL**: `direnv` + `nix-direnv` (`.envrc` = `use flake`) so the shell
  activates on `cd`.
- **Editor**: Helix/Neovim work natively (rust-analyzer from the shell or
  system). VSCode only via `vscode-fhs` (unwrapped VSCode breaks extensions
  on NixOS).
- **Debugging**: `gdb`/`lldb` from nixpkgs; `WAYLAND_DEBUG=1` works as-is;
  `RUST_LOG=hyprbeat=trace` for internal tracing.
- **Packaging (phase 8)**: ship a `packages.hyprbeat` flake output (build via
  `naersk`/`buildRustPackage` or crane) + optional Home-Manager module — for a
  NixOS user this is the natural distribution channel; also a plain `cargo
  build --release` tarball for everyone else.

### 12.2 Repo location (developer choice, not architectural)

The project folder location is irrelevant to the app: **all runtime state is
absolute XDG paths** (§5.2) and never relative to the repo. Conventions:
- Fine: `~/dev/hyprbeat`, `~/projects/hyprbeat`, anywhere except…
- **Never inside the app's own XDG dirs** (`~/.local/share/hyprbeat` is the
  *runtime library*, not the source tree — cloning the repo there would make
  Cargo outputs and song storage collide).
- Nothing in this document needs updating if the repo moves; do not
  hardcode repo paths in code or config.

### 12.3 General tooling

- **Rust**: stable, edition 2021 (bump to 2024 in phase 1 if toolchain current).
  *Phase-1 status: edition 2024 on rustc 1.99 — done.*
- **Dev loop on Hyprland**: `cargo run` in a TTY session or from a terminal —
  the surface appears behind everything immediately; kill with `hyprbeat-ctl
  quit` or `--timeout <s>` dev flag so a broken build can't strand the user
  (`--timeout` is implemented — default 120 s in live mode, 0 disables, D-24;
  phase-1 exit-criteria runner: `dev/validate-phase1.sh`). Also test on sway
  for layer-shell compat.
- **CI (phase 3+)**: `cargo fmt --check`, `cargo clippy -- -D warnings`,
  `cargo test` (parser + rules + slider math are pure — no GPU needed).
  *Phase-1 status: all three gates already pass offline (27 tests).*
  *Phase-3 session-1 status: green at `f62b142` — 119 lib tests, run in
  the devshell on the dev machine.*
- **Benchmarks** (phase 2+): criterion for clock math + slider LUT; manual
  latency measurement via `--latency-test` flag (tap-to-sound offset report).
  *Phase-2 status (run 2 on the dev machine — final; the earlier
  build-sandbox figures — clock 6.7 ns, pause+resume 8.2 ns, mix 2.9 µs at
  the 10.7 ms pre-D-37 period — are superseded): `benches/audio.rs` runs
  (`cargo bench`): clock time_ms 1.75 ns, pause+resume 5.02 ns, 512-frame
  stereo mix 2.15 µs (0.16 % of the observed 1.33 ms callback period —
  I-02 headroom), 10 s stereo 44.1→48 kHz resample 30.8 ms.
  `--latency-test` implemented (D-33). Expect
  `cargo bench --bench audio` to take ~30–60 s of MEASUREMENT after ~30 s of
  compiling (criterion: 3 s warmup + 5 s measurement per bench) — it is not
  stuck; the tables print at the end. The slider LUT bench lands with phase 6.*
- **Logging**: `tracing` + `tracing-subscriber`, `RUST_LOG=hyprbeat=debug`.
  Add to crate stack in phase 1.

---

## 13. Session handoff protocol

**Opening message for every new session** (paste verbatim):

> Read CONTEXT.md at the repo root completely. You are continuing the
> **hyprbeat** project — a Wayland layer-shell rhythm-game wallpaper client
> in Rust. Current phase is in §10. Follow the invariants in §11. Decisions in
> §9 are final unless marked `[REVISITABLE]`; do not re-open them. Begin.

**End of every session**:
1. Update the §10 status table (mark what's done, set NEXT).
2. Append any new decisions to §9 with one-line rationale.
3. Append any new invariants to §11 (rare).
4. Update "Last updated / Current phase" at the top.
5. Note open questions discovered during the session in a short
   `## 14. Open questions` running list (keep it, append-only, resolve by
   striking through with date).

**Hard rule**: if a session discovers a decision in §9 was wrong, it does not
silently change course — it marks the old decision `[SUPERSEDED by D-xx]`,
adds the new one, and updates dependent sections.

---

## 14. Open questions

- **Q-1 (verify phase 1)**: ~~does `on_demand` keyboard interactivity actually
  work on background-layer surfaces in Hyprland / sway?~~ **ANSWERED
  2026-11-12 (Hyprland 0.57.1): YES, fully** — enter/leave delivered, focus
  auto-granted at map on an empty workspace, 65 key events delivered while
  focus held (probe v2). §3.4 updated; no fallback needed.
- **Q-2 (verify phase 1)**: ~~does `zwp_relative_pointer_v1` deliver motion
  deltas to a background-layer surface with input region ON?~~ **ANSWERED
  2026-11-12 (Hyprland 0.57.1, empty workspace): YES** — 4596 relative-motion
  events in a 10 s probe. The run-2 "NO" was a confound (terminal window
  captured the pointer). `raw_input = true` stays the v0.1 default (D-28).
- **Q-3 (new, phase 1)**: ~~do frame callbacks keep arriving on Hyprland for a
  background surface that commits an EMPTY buffer between throttled frames?~~
  **ANSWERED 2026-11-12 (dev machine, Hyprland, 165 Hz output): YES** — run 2
  logged skipped=824 empty-commit skips over 5 s with callbacks continuous at
  ~165 Hz and watchdog_rearms=0. The empty-commit skip path works on Hyprland;
  keep it (it is the portability belt for compositors that do require a
  commit per callback). The D-26 half (never-attached buffer ⇒ no callbacks)
  stays recorded in the decision log.
- **Q-4 (new, phase 1)**: hybrid-GPU boxes — the adapter is currently picked
  without a compatible surface (phase-1 simplification, see `render::Gpu`
  docs); if validation ever shows a black surface on dGPU/iGPU setups, select
  the adapter after the first surface exists (sctk's wgpu example pattern).
- **Q-5 (new, 2026-11-12, validation run 1)**: ~~the user answered **"no"** to
  "does the headless test card look geometric?"~~ **RESOLVED same day:
  prompt misunderstanding** — the user read the question as being about the
  desktop background, not a file to open. On the rerun (prompt reworded:
  "open it in an image viewer") the answer was **"y"** — border, grid, rings,
  checker strip, sweep band all present and straight. No renderer defect;
  the RADV-produced PNG matches the committed reference.
- **Q-6 (new, 2026-11-12, probe v1)**: ~~do POINTER events (enter / button /
  absolute motion) reach a background-layer surface on Hyprland 0.57.1 at
  all?~~ **ANSWERED 2026-11-12 (probe v2, empty workspace): YES** — pointer
  entered, 25 buttons, continuous motion + relative deltas. Probe v1's
  zero-pointer result was the terminal-window confound (windows above the
  background layer legitimately consume input — that is wallpaper-mode
  passthrough working as designed). Lesson recorded in D-28: input probes
  must run on an empty workspace; `dev/validate-phase1.sh` instructions
  updated accordingly.
- **Q-7 (new, 2026-11-12, §3.6 spot-check run 6)**: ~~do frame callbacks stop
  arriving when an opaque window truly fullscreens over the background layer
  (the §3.5 "free pause")?~~ **ANSWERED 2026-11-12 (Hyprland 0.57.1): NO** —
  fullscreen verified (`fullscreen: 2`), waybar killed, opaque EasyEffects
  covering the output for 35 s: callbacks continued (~165 Hz; rendered=137
  per 5 s, watchdog_rearms=0), CPU stayed 0.8–1.0 %. Recorded as D-29;
  §3.5/§3.6 amended; real pause duty moved to phase 7. (gpu-screen-recorder
  was running; optional retest without it.)
- **Q-8 (new, 2026-11-12, phase 2)**: ~~does the dev machine's default output
  (PipeWire's ALSA compat node) accept the **file's native rate** and f32
  sample format as cpal sees it, making the clock count exactly the file's
  samples (D-30's happy path)?~~ **ANSWERED 2026-11-12 (run 2): YES** —
  `audio stream started` logged `rate=44100 channels=2` for the mono 44.1 kHz
  test tone (mixer duplicates mono into stereo), and no "device refused the
  file's native rate" line appeared, so the D-30 resampler fallback never
  engaged and the audio clock counts the file's own samples. Recorded in
  §10 row 2.
- **Q-9 (new, 2026-11-12, phase 2)**: ~~the `--latency-test` audible-time
  estimate is `mixed + callback period`; it cannot see the true DAC/output
  latency beyond the buffer geometry without a microphone (no hardware
  loop-back on the dev machine).~~ **ANSWERED for v0.1 (run 2, 2026-11-12)**:
  with D-37 live the estimate reads tap→sound p50 1.98 ms / p95 2.60 ms —
  ~10× under the 25 ms budget, so estimate-vs-truth is no longer
  decision-relevant. The microphone loop-back stays parked in the close-out
  open items; re-open only if taps feel late or a real audible budget is set.
- **Q-10 (new, 2026-11-12, phase 2)**: mp3/ogg/vorbis decode paths are unit-
  tested only via WAV round-trips (the committed assets are WAV); the dev
  machine should spot-check ONE real mp3 from the user's own library through
  `--audio` during validation (decode + playback + cache hit on re-run). No
  automated fixture shipped — real `.osz`-grade audio arrives with phase 3's
  golden files. **Update 2026-11-15 (commit 5)**: now scripted —
  `dev/validate-phase3-import.sh` step 8 (`OSZ_SPECIMEN=…`) imports the real
  `.osz`, proves real-bytes dedup, then plays the imported audio through
  `--audio` (cache miss → hit) under a redirected `XDG_CACHE_HOME`.
  ~~Awaiting the specimen from the user (kept outside the repo, I-03);~~
  **CLOSED 2026-11-16 (real specimen, dev machine — the user's wording)**:
  decode miss→hit verified on real audio; audible. The intermittent static
  was traced to small buffers while a capture tool is attached — NOT the
  decoder; clean at ≥ 512 on the dev machine (the D-37 amendment, §9).
  Script run with `OSZ_SPECIMEN` (real set 2536560): 30 passed / 0 failed /
  0 skipped; the synthetic run stays 25/0/1 (specimen section skipped). The
  specimen stays outside the repo (I-03); the cold-start/full-RSS halves of
  the old phase-2 spot check still ride the visualizer (full engine + one
  map).
- **Q-11 (new, 2026-11-13, phase 2)**: ~~does PipeWire's ALSA compat node
  actually honor cpal's `BufferSize::Fixed(256)` (D-37), or does it clamp /
  adjust the period?~~ **ANSWERED 2026-11-12 (run 2): YES — accepted, and
  served smaller** — the stream logged `buffer=fixed-256` (fixed request
  accepted, no "fixed refused" fallback to the device default), and the
  `--latency-test` report observed an actual callback period of **1.33 ms**,
  smaller than the 5.3 ms the request implies. The arithmetic (1.33 ms ≈ 64
  frames @ 48 kHz; run-1's 32 ms default = 1536 frames @ 48 kHz) suggests the
  node serves its own 48 kHz-domain quantum rather than enlarging our
  request. The observed period is what feeds the §3.6 budget — p95 audible
  2.60 ms vs 25 ms, ~10× headroom; exact frames-per-callback is in the kept
  latency logs if it ever matters. **CORRECTION 2026-11-16 (the D-37
  amendment)**: both this answer and the old D-37 rationale misread cpal's
  `BufferSize::Fixed(N)` — on ALSA it maps to period N/4 + ring N. The
  observed 1.33 ms period WAS the honored request (64 = 256/4 frames @
  48 kHz), not the node substituting "its own" quantum; and the old D-37
  "Fixed(256) ≈ 5.3 ms @48 kHz" described the RING length, not the period
  (marked [SUPERSEDED] in the D-37 row, §9 — not silently edited, §13 hard
  rule). At the amended default the period is 128 frames ≈ 2.67 ms @ 48 kHz
  (dev machine; tap→sound p95 5.17 ms — Q-9 estimates).
- **Q-12 (new, 2026-11-13, phase 2)**: ~~run 1's redirected logs defeated
  field greps (`rate=`, `song_ms=`) while message greps matched — consistent
  with ANSI escapes painted around field names/`=` (tracing-subscriber 0.3.23
  paints the name italic + `=` dimmed; D-38), though the same crate versions
  print clean when redirected in the build sandbox. The new script ANSI-strips
  every log before grepping, so this is belt-and-braces — but the ROOT cause
  on that machine (why escapes landed in a non-tty file) is still unidentified.
  If run 2's logs again contain escapes, inspect one directly (`cat -v` on a
  kept log) and record the finding here; consider
  `.with_ansi(stderr().is_terminal())` in main.rs as a hard guarantee.~~
  **CLOSED 2026-11-13 (as moot)**: run 2's greps were clean with the D-38
  contract (ANSI-strip + `%`-sigil greppable fields) in force, so no script
  depends on log purity; the run-1 root cause stays unidentified but
  toothless. The 2-line guard
  (`.with_ansi(std::io::stderr().is_terminal())` in main.rs) stays listed
  here as a ready hardening — land it before ever trusting raw redirected
  logs for a gate again.
- **Q-13 (new, 2026-11-14, phase 3)**: ~~known-hash re-import behaviour for
  the library index (commit 3): when an incoming file's SHA-256 is already
  in `index.json`, record a reference to the existing extraction, or
  re-extract from the new `.osz`?~~ **ANSWERED 2026-11-15 — ruled D-41:
  REFERENCE** (import/load verify the canonical target exists; a missing
  target is repaired by re-extracting the incoming bytes and repointing
  the entry — §9 D-41). Deleting a canonical extraction while still
  referenced is parked as Q-14.
- **Q-14 (new, 2026-11-15, phase 3, from the D-41 ruling)**: library
  management (delete / remove-set) is out of scope for v0.1, but the
  D-41 reference model has one sharp edge to design BEFORE any delete
  feature exists: deleting a canonical extraction that other sets still
  reference dangles them. Until designed: the app never deletes stored
  files; dangling references are detected on index load (reported,
  entries kept) and repaired on re-import of the same hash (D-41).
- **Q-15 (new, 2026-11-15, phase 3, from the D-42 crash window)**: index
  load verifies that each entry's canonical file EXISTS, not that its
  bytes still hash to the claimed value (hashing every file on load is
  O(library) I/O per start). A crash between a D-42 replace-write and the
  batched index save can therefore leave a stale claim (old hash → new
  bytes) that existence checks cannot see; no code path creates this
  state except a crash mid-import, and the next import of that hash
  rewrites the file. Parked until there is a real need: a `verify`
  subcommand — hash every stored file, report/repair mismatches (the
  `git fsck` analogue). Do not add it speculatively.
- **Q-16 (new, 2026-11-16, from the D-37 amendment)**: parked, not
  scheduled — an OPTIONAL opt-in setting that floors the PipeWire graph
  quantum while hyprbeat runs (target ≥ 128, the measured-clean quantum on
  the dev machine) and restores the previous value on exit. Opt-in and
  scoped by design: the quantum is graph-wide state, so nothing may touch
  it without the user asking, and restore-on-exit leaves other clients
  unaffected. Parked because the 512 default is clean on the only machine
  tested ([REVISITABLE] D-37) and no second data point exists — do not
  build it speculatively (the Q-15 posture). The REJECTED alternatives and
  why (auto-detecting a capture tool at startup to pick the buffer; a
  helper process that rewrites the quantum) are recorded in the session-4
  record: global side effects, the order-dependent glitch happens before
  they could react, detection gaps.

---


<!-- ---------------------------------------------------------------- -->
<!-- Phase-2 close-out record (appended 2026-11-12). Roadmap sections
     above remain authoritative for phase numbering. -->

## Phase-2 close-out (2026-11-12) — VALIDATED 14/14

Gate: `nix develop -c dev/validate-phase2.sh` → 14 passed, 0 failed.
Commits: `22dab61` (phase 2: audio engine + run-1 fixes, D-37/D-38) →
`1ce7cad` (D-39: E0382 `build_stream` ownership fix) → `851e68b` (decode
cache under `decoded/` per §5.2). Run 2 validated the tree at `851e68b`.

Fixes landed during phase-2 validation:

1. E0382 in `src/audio/mod.rs`: the `Arc` is now cloned BEFORE it is moved
   into the cpal `data_callback` closure (the closure body no longer clones
   an already-moved value).
2. Cache layout: `cache_path()` now nests under `<cache_root>/decoded/`
   (previously wrote at the cache root, so the phase-2 script's wipe of
   `…/hyprbeat/decoded` never took effect and "first run = miss" could never
   pass). `write_cache` already created `path.parent()`, so no change needed
   there. Layout is pinned by `decode_file_cached_hits_second_time`.

### Measurements — mirrored in §10 row 2 + Q-8/Q-9/Q-11

- Q-8: stream rate=44100 channels=2 (mono source duplicated to stereo)
- D-37: buffer=fixed-256 frames; observed callback period 1.33 ms
- §5.2 cache: miss→hit verified; entry `~/.cache/hyprbeat/decoded/<sha256>.f32`
  (test-tone: 2,116,818 B = 12 s × 44.1 kHz × mono × 4 B + 18 B header)
- §3.6 latency: tap→mixed p50 0.64 / p95 1.27 ms; tap→sound p50 1.98 /
  p95 2.60 ms (budget ≤ 25 ms — PASS; Q-9 estimate); tap→flash p50 13.31 /
  p95 35.06 ms (photon ≈ +vsync beyond)
- pause/rebase: freeze at 1931 ms, final 4933 ms (expected ≈4931)
- RT cost (`cargo bench --bench audio`): mix 512-frame stereo callback
  2.15 µs (0.16 % of the 1.33 ms period); clock/time_ms 1.75 ns;
  pause+resume cycle 5.02 ns; resample 10 s stereo 44.1k→48k 30.8 ms
  (one-shot, off-RT, 0.3 % of real-time)

### Open items (carried to the next session)

- [x] §3.6 optional spot checks (2026-11-13 warm-up run, dev machine, release
      build at 0b02167): cold start cache-warm = 3.066 s wall for a 3 s
      timeout → ≈ 66 ms startup+teardown (≤ 2 s — PASS, ~30× headroom);
      visible CPU = 2.0 % (top 2 s interval, ~15 s into a 20 s music run —
      ≤ 2 % — PASS at the boundary; phase-1 gradient-only visible was
      0.7–1.0 %; plausibly the audio thread's ~750 wakeups/s at Q-11's
      1.33 ms quantum on top of the 30 fps render, attribution unverified —
      re-measure if later phases creep, levers: idle fps, PipeWire quantum,
      §14 waiver); RSS = 63 188 KiB ≈ 61.7 MiB, stable across samples
      (≤ 150 MB — PASS as the engine+test-tone floor; one-map full budget
      rides on the real-mp3 spot check below)
- [ ] decode a REAL song (minutes long; f32 ≈ 50 MB) — cache + cold start
      + full-budget RSS → folded into phase-3 validation (Q-10 spot check)
- [ ] Q-9: microphone loopback to replace the mixed+period audible estimate
- [ ] tap→flash p95 ≈ 34–35 ms — frame pacing, if a photon budget is set

### Handoff notes — written for phase-3 session 1 (2026-11-14; served)

- Repo lives on the user's machine (`~/hyprbeat`, Nix flake devshell). The
  assistant has NO filesystem access to it: request command runs and pasted
  output; deliver changes as a full zip or exact terminal commands only.
- Always answer in English.
- Entry points: `nix develop -c dev/validate-phase{1,2}.sh` (phase-2 has two
  interactive y/N prompts — user must be present); `nix develop -c cargo
  bench --bench audio` ≈ 40 s, tables print at the end.
- Commit style: lowercase prefix + D-/§- refs, e.g. `docs(context): …`.
- Read this file top-to-bottom before planning; the roadmap above decides
  what phase 3 contains.

---

<!-- ---------------------------------------------------------------- -->
<!-- Phase-3 progress record (appended 2026-11-14, session 1). -->

## Phase-3 session 1 (2026-11-14) — parser + golden corpus landed

Commits (both pushed): `31e6175` (feat(beatmap): .osu v14 parser) →
`5c61c05` (feat(beatmap): golden .osu corpus). Offline gates green at
HEAD: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test --lib` = 119 passed.

- Parser (`src/beatmap/mod.rs`, pure/zero-I/O): section grammar, BOM +
  CRLF + comment tolerance, hit-object type bitmask (circles/sliders/
  spinners; mania-hold rejected per D-12), combo-colour skip = type bits
  4–6, raw slider anchors for all curve types (phase 6 / §7.3 consumes
  them; P-with->3-points kept raw + Perfect), inherited points with
  `sv_multiplier = -100/beat_length`, kiai = effects bit 0, omit-bar-line
  = bit 3, lenient empty timing fields (empty meter defaults to 4),
  pre-v8 AR→OD fallback, physical line numbers in parse errors.
- Golden corpus (`assets/golden/` + `src/beatmap/golden.rs`): 7 fixtures —
  v14-standard (flagship; doubles as the timeline-visualizer fixture),
  v14-lazer (v128 header kept), v6-legacy, bom-crlf-comments,
  curves-and-edges, unsubmitted (negative ids), invalid-line (parse must
  fail at line 22). Fixtures written by a pure-bash generator (LF heredoc
  + `sed 's/$/\r/'` + printf BOM) because the devshell has no python3 —
  byte-exactness proven by in-paste `sha256sum -c` gates.

### Handoff notes for the next session (phase 3, commit 3 onward)

- Repo: `github.com/schmoetyyy/hyprbeat` (public), branch `main`; dev tree
  `~/hyprbeat` on the user's NixOS machine. The assistant has NO write
  access to the dev tree: every edit ships as a paste of exact terminal
  commands (bash heredocs / `git apply` patches) or a zip of changed
  files, and a change is only "applied" after the user pastes back the
  gates output. The assistant MAY clone the public repo read-only to
  verify patches and read source before proposing edits — never guess
  file contents or line numbers.
- Working rules (in force): always answer in English; one change at a
  time, small commits in the established style (lowercase prefix + §/D/Q
  refs); every edit paste includes the offline gates (`cargo fmt --check
  && cargo clippy --all-targets -- -D warnings && cargo test --lib`);
  `cargo bench --bench audio` (~40 s) and the phase-2 validation script
  only when audio code is touched.
- Next change (commit 3): library index per §5.2 — XDG dirs via the
  `directories` crate (I-07), `index.json` (D-13), SHA-256 dedup. Open the
  D-41 ruling first (Q-13: known-hash re-import — record a reference vs
  re-extract; lean: reference).
- After commit 3: `.osz` zip import (keep audio/.osu/bg image; skip
  video/.osb/skins per §5.2), then the timeline visualizer, then exit
  validation on a real user-supplied map + audio (Q-10 rides on it).
  Never invent beatmap/audio data — request the specimen early.
- Session-1 post-audit (2026-11-14, later): a commit-by-commit pass over
  the 12 pushed commits vs. this file found records lagging history —
  header six commits stale (§13-4), Phase-2 close-out chain missing
  `1ce7cad` (D-39), §4/§7.6 rosu-pp rows predating D-40 (one claimed
  "already in the stack" — it never was), §10 row 3 unmarked, §12.1
  devshell "to be validated" though it ran the session-1 gates, §12.3
  carrying pre-D-37 bench figures contradicting the run-2 close-out.
  Fixed in the audit commit; records only, nothing else moved.

<!-- ---------------------------------------------------------------- -->
<!-- Phase-3 session 2 record (appended 2026-11-15). -->

## Phase-3 session 2 (2026-11-15) — D-41, library index, .osz import library

Commits: `a579ca1` (commit 3: library index per §5.2 — XDG dirs I-07,
`index.json` D-13 v1, SHA-256 dedup, D-41 reference + dangling repair;
serde/serde_json pulled forward; offline gates green on the dev machine
at rust-version 1.85: fmt, clippy `-D warnings`, `cargo test --lib` =
128 passed; Cargo.lock diff = the two serde lines inside the hyprbeat
stanza) → commit A `24707a1`, `refactor: clippy fixes for rust-version 1.88`
(`rust-version` 1.85 → 1.88 ahead of `zip 9.6` — its MSRV is the crate
floor — plus the 10 clippy hits the 1.88 lint set reports in the
pre-existing audio/wayland code, fixed as 8 behavior-preserving
rewrites: `as_chunks` in `decode.rs`, let-chains in `mixer.rs`,
`latency.rs`, `wayland/mod.rs`; 5 files, +64/−63; applied on the dev
machine — gates green (fmt, clippy `-D warnings`, `cargo test --lib` =
128 passed) and the Wayland smoke passed; CONTEXT.md untouched —
this record carries the documentation for both commits) → commit 4 (this
commit: `.osz` zip import library `src/beatmap/import.rs` + the D-42
replace-on-update guard in `osz.rs`; `zip 9.6` added default-features-off
with `deflate`/`deflate-flate2`/`deflate64`). Correction (2026-11-15):
the original close-out attributed the `rust-version` bump to commit 4
and implied clippy was green at 1.88 — it was not: clippy at 1.88
reported these 10 hits the moment the bump was applied, and no clippy
run had passed at 1.88 before commit A. Sections touched by commit 4:
header, §4, §5, §9 (D-42/D-43/D-44), §10 row 3, §14 (Q-15), this record.

- D-41 ruled (user, 2026-11-15): known-hash re-import = REFERENCE (§9;
  Q-13 closed; delete-while-referenced parked as Q-14).
- D-42 (user-ruled): a map-update re-import (same set-id + entry name,
  different bytes) = explicit replace that fixes the stale entry — the
  displaced entry is removed before the overwrite; known hashes never
  displace (D-41 precedence). Crash window documented; byte-verify parked
  as Q-15.
- D-43: `.osz` routing — allowlist filter (osu/audio/images, rest
  skipped+reported), one-.osz-one-set set-id scan, submitted →
  `songs/<set-id>/<name>`, unsubmitted → `songs/unsubmitted/<hash8>/`
  with hash8 = SHA-256 over sorted `name\nhash\n` lines of kept entries
  (first 8 hex; `[REVISITABLE]`).
- D-44: fail-before-write posture — duplicate resolved target, set-id
  conflict, no `.osu`, caps 512 MiB/2 GiB/10 000 entries
  (`[REVISITABLE]`) hard-fail before any byte is stored; unsafe names and
  filter misses skip with report; `take()`-guarded reads; index saved
  once, only when mutated.
- Import library is CLI-free by design (user P4 split): commit 5 adds the
  CLI dispatch + the validation script on a real user-supplied `.osz`
  specimen (request it then; Q-10 rides on it).

<!-- ---------------------------------------------------------------- -->
<!-- Phase-3 session 3 record (appended 2026-11-15). -->

## Phase-3 session 3 (2026-11-15) — import CLI + validation script (commit 5)

Commits: 4 `f4d1cb7` applied and PUSHED to `origin/main` (dev-machine
offline gates green: fmt, clippy `-D warnings`, `cargo test --lib` =
143 passed; staged stat matched the prediction — 6 files, +1390/−26) →
commit 5 (this commit: `--import PATH` / `--library-root DIR` in `cli.rs`
+ dispatch in `main.rs` + `run_cli`/log contract in `import.rs` +
`dev/validate-phase3-import.sh` + committed synthetic fixtures
`dev/fixtures/{submitted,unsubmitted,oversize}.osz` with the generator
`dev/gen_osz_fixtures.py` committed for provenance — I-03: every byte
synthetic; the dev machine has no python3, so the fixtures are committed
binaries, sha256-pinned in the script, the D-34 pattern).

- Baseline method upgraded: this is the first delivery verified against a
  CLONE of the public repo at `f4d1cb7` (the handoff note's read-only
  clone authorization), not a reconstruction — the sandbox gates ran on
  the user's actual tree (143 tests) before any commit-5 byte was added.
  The user's regenerated `Cargo.lock` matched the sandbox's byte-for-byte
  (blob `ca049e3…`).
- CLI shape: `--import` is a pure library operation (no render, no audio
  device); it conflicts with `--headless`/`--probe`/`--latency-test`/
  `--audio`/`--no-audio`; `--library-root` without `--import` is an error
  until song select grows its own library flag (phase 8); inert knobs
  (`--fps`, `--size`, `--timeout`) stay legal alongside and are ignored.
- Exit-code + log contract (new, D-38 style): skips are reported, not
  failures — a successful import (even with skips) exits 0, `ImportError`
  exits 1; one info line per skipped entry (`name=… reason=…`), one warn
  line per D-41 repair / D-42 displacement, one grep-able summary line
  (`osz import complete set=… stored=… deduped=… repaired=… replaced=…
  skipped=… index_saved=…`; string fields via the `%` sigil).
- `ImportError` grew two wrapper variants: `Open` (the `.osz` file itself
  unopenable) and `NoDataDir` (no `--library-root` and no XDG data dir
  resolves).
- Script: hermetic (every import lands in a throwaway `--library-root`/
  redirected XDG dir; the real library + cache are never touched); steps:
  fixture sha256s → submitted import + layout + index → dedup re-import
  with byte-identical `index.json` → skip reporting → unsubmitted
  `unsubmitted/<hash8>` routing (+ deterministic re-import) → hostile
  600-MiB-declared archive refused with NOTHING written → XDG default
  root → `OSZ_SPECIMEN` real-specimen section (import, real-bytes dedup,
  Q-10 `--audio` decode miss→hit, `XDG_CACHE_HOME`-redirected). Sandbox
  runs, both specimen-less (awaiting the user's `.osz`): a first full
  run on a pre-final revision of the script was dropped — a run
  certifies only the bytes it ran — and the final run on the shipped
  script bytes: **22 passed, 0 failed, 1 skipped** (the specimen
  section, by design).
- Δ-from-approved, flagged at delivery per the caps lesson (D-44 note):
  (a) committed binary fixtures + generator — flagged, user-OK'd at the
  commit-5 plan review; justification: no python3 on the dev machine,
  deterministic fixtures make the script self-contained and repeatable;
  (b) script env knobs `BIN=` /
  `OSZ_SPECIMEN=` / `HYPRBEAT_AUDIO_SPECIMEN=0`; (c) `--library-root`
  strictness (error without `--import`); (d) the exit-code/log contract
  above; (e) Q-10 split: decode+cache rides this script as §14 always
  said, cold-start/full-RSS ride the visualizer (they were phase-2's
  optional spot checks, not Q-10).
- D-45 ruled (user ACCEPT, 2026-11-15, at the commit-5 plan review —
  recorded as the user's ruling, with the v1-reads-as-v2 migration):
  library loading needs a per-set manifest (index schema v2) — §9. NOT
  in this commit (CLI-only scope, user P4 split); the visualizer commit
  carries it with its loader + tests. Until then imports write v1
  indexes without manifests; one re-import after v2 heals them (D-41
  dedup makes that free).
- Gates on the clone of `f4d1cb7` + this tree (cargo 1.100.0): baseline
  143 passed at `f4d1cb7`, then `cargo check --locked`, `cargo fmt
  --check`, `cargo clippy --all-targets --locked -- -D warnings`,
  `cargo test --lib` = 146 passed (143 + 3 new: the `cli.rs` import-flag
  suite + the two `run_cli` tests), lock blob unchanged after all gates.
- Sections touched by commit 5: header, §3 (tree note), §5.2 (index.json
  line + CLI realization), §9 (D-20 amendment + D-45), §10 row 3, §14
  (Q-10), this record.

<!-- ---------------------------------------------------------------- -->
<!-- Phase-3 session 4 record (appended 2026-11-16). -->

## Phase-3 session 4 (2026-11-16) — commit 6: index v2 + D-37 amendment; commit 7: this docs record

Commits: 5 `fe15b35` (session 3) → commit 6 `1192a6e`
(`feat(beatmap): index schema v2 — per-set manifests, v1-reads-as-v2,
resolve_set loader (§5.2, D-45); audio: D-37 buffer default 512
(amendment); mixer callback-size invariance test (C.3)`; 7 files,
+699/−44, Cargo.lock blob unchanged `ca049e3…`) applied AND PUSHED →
commit 7 (this commit: **CONTEXT.md ONLY** — the docs record for commit 6,
the section amendments above, and this record; zero code bytes change
after `1192a6e`).

- Commit-6 dev-machine gates (user-pasted — the authoritative check):
  fmt + clippy clean, `cargo test --lib` = 157 passed (146 + 11),
  `dev/validate-phase3-import.sh` 25 passed / 0 failed / 1 skipped (the
  specimen section, by design), bench no regression (mix 512-frame
  2.13 µs). Real-output smoke: default logs `buffer=fixed-512` with NO
  warning; `--buffer 256` logs the one-time startup warning. Sandbox
  gates on a clone of `fe15b35` preceded delivery: fmt --check + rustfmt
  per shipped file, clippy `--all-targets --locked -D warnings` clean,
  test --lib 157, script 22/0/1 via `BIN=release`, bench mix 2.91 µs /
  clock 6.7 ns / pause+resume 8.2 ns / resample 38.8 ms.
- D-37 amendment (user-ruled 2026-11-16; one machine, PipeWire 1.6.11,
  [REVISITABLE] — full finding + capture note live in the §9 D-37 row):
  default 256 → 512 because requesting 256/384 drove the graph to a
  64-frame quantum and crackled the LIVE output while a capture tap was
  already attached (order-dependent; reverse order clean). Code shape:
  `DEFAULT_BUFFER_FRAMES` 512; `small_fixed_request()` pure predicate
  with the 512 threshold pinned by test; one-time tool-neutral startup
  warn for any effective fixed request < 512; budget test bound 7.0 →
  12.5 ms (half the §3.6 budget) with the old-vs-new rationale in the
  test comment; `--buffer` help updated (default 512 ≈ 10.7 ms @ 48 kHz;
  not-divisible-by-4 sizes refused by ALSA → device default).
- Fixed(N) correction (Q-11, §14): cpal `BufferSize::Fixed(N)` = ALSA
  period N/4 + ring N. The old rationale's "256 ≈ 5.3 ms" described the
  ring; the ALSA period was 64 frames ≈ 1.33 ms — exactly the observed
  run-2 callback period. The old rationale is marked [SUPERSEDED] in the
  D-37 row — not silently edited (§13 hard rule).
- 385/399 fallback evidence: those runs logged "device refused the fixed
  buffer size" with frames_per_callback=1411 — they ran the DEVICE
  DEFAULT, not 385-frame buffers, so they say nothing about 385-frame
  behavior. 416/448/480 remain untested in the accepted state; only
  "384 and below crackled, 512 and above clean" is claimed.
- Real-specimen validation ran (Q-10 CLOSED, §14): script with
  `OSZ_SPECIMEN` (real set 2536560): 30 passed / 0 failed / 0 skipped;
  synthetic run stays 25/0/1. The user's wording: decode miss→hit
  verified on real audio; audible; the intermittent static was traced to
  small buffers while a capture tool is attached — NOT the decoder; clean
  at ≥ 512 on the dev machine. Specimen paths stay outside the repo
  (I-03).
- C.3 finding (mixer callback-size invariance test
  `variable_callback_sizes_render_bit_identical`): same samples, one
  pre-pushed (non-overlapping) schedule; a continuous 1000-frame
  callback vs alternating 117/118 and 64/128 (+ tails) renders
  bit-identical, clip/voice-drop counters equal, finished latches; dues
  sit on both patterns' chunk boundaries (activation edge pinned: never
  late, never twice) and one long voice spans chunks (voice-state
  persistence). Found while writing it: with OVERLAPPING voices, chunked
  renders reorder the f32 accumulation via voice-slot reuse (~1 ulp,
  inaudible) — documented in the test; no RT-path change. The static
  that motivated the check was host/capture-side (D-37), not the mixer.
- Blind-ish check: the user could not tell 256 from 512 by feel (one
  user, not blind) — the 512 default costs nothing perceptible.
- End-of-song restart report: no looping exists in the code; not
  reproduced.
- Rejected (user, 2026-11-16): auto-detecting a capture tool at startup
  to pick the buffer, and a helper process that rewrites the PipeWire
  quantum. Reasons: global side effects; the order-dependent glitch
  happens before they could react; detection gaps. The parked,
  consent-scoped alternative is Q-16 (opt-in quantum-floor setting,
  restore on exit, §14).
- Δ-from-approved (commit 6) accepted in full by the user 2026-11-16;
  the two called out at close: Δ9 — the `validate-phase2.sh` buffer note
  reworded for the 512 default; Δ10 — the C.3 schedule made
  non-overlapping + the f32 slot-reuse finding documented in the test.
- Discord streaming also seemed to trigger the crackle — the observation
  was NOT controlled (no isolation run); recorded as an anecdote only,
  not evidence.
- Capture-tool workaround: recorded in the D-37 row ONLY (gsr
  inverse-app audio match; client-name-dependent); the startup warning
  stays tool-neutral by design.
- Run counts throughout this session's D-37 work are the user's
  approximations (session notes, not scripted counters) — labeled as
  such in the D-37 row.

### Handoff notes for the next session (the visualizer — new chat)

- Entry: the §13 opening message + read CONTEXT.md fully; current HEAD =
  commit 7 (this docs commit) on top of `1192a6e`; the session-3 and
  session-4 records carry everything since `f4d1cb7`.
- D-45 loader scope: per-set manifests (index v2) + `resolve_set` ALREADY
  LANDED in commit 6 (`osz.rs`/`import.rs`, tests pinned) — the
  visualizer CONSUMES `resolve_set` (set → manifest → hashes → canonical
  paths); it does not re-land it. v1 indexes read as
  v2-with-empty-`sets` + warn (one re-import heals); an OLD binary
  cannot read a v2 index (D-13 `Corrupt`).
- The visualizer opens with a DESIGN ROUND: plan → user OK → code. No
  code before the OK.
- Specimen paths stay OUTSIDE the repo (I-03): reference via env knobs
  (`OSZ_SPECIMEN`), never committed bytes.
- Standing gates: fmt/clippy/`cargo test --lib` every commit; bench +
  `validate-phase2.sh` only when audio code is touched; the
  cold-start/full-RSS spot checks (the forward-carried Q-10 halves)
  close with the visualizer.

<!-- ---------------------------------------------------------------- -->
<!-- Phase-3 session 5 record (appended 2026-11-19). -->

## Phase-3 session 5 (2026-11-19) — the visualizer landed (commits a/b1/b2) + this docs record (commit c)

Commits (all pushed): a `d3abcd4` (feat(beatmap): visualizer commit a —
timeline load, log, exit — the D-45 `resolve_set` loader's first consumer)
→ b1 `b68652e` (feat(render): visualizer commit b1 — instanced quad
pipeline + timeline scene, D-05) → b2 `e7bf95b` (feat(visualizer): commit
b2 — render the map: live + headless wiring). Dev-machine gates green at
each: fmt/clippy clean, `cargo test --lib` 173 → 180 → 183 passed. Commit
c (this commit): CONTEXT.md only on the docs side (the §7.3 ×100
correction, the §6 `--map` + D-20 phase-3-CLI-scope updates, this record
and the Δ registry below) plus `dev/fixtures/timeline.osz` + the
`dev/gen_osz_fixtures.py` change (Δ-J) and `dev/validate-phase3-visualizer.sh`
(Δ-G). Nothing under `src/` changes in commit c.

### Design-round Δ registry (the visualizer's deviation ledger)

| Δ | Change | Status |
|---|---|---|
| Δ-A | `--map` pulled forward from phase 5 into the phase-3 visualizer CLI | accepted 2026-11-17 (landed commit a) |
| Δ-B | `--library-root` extended from `--import`-only to also root `--set` | accepted 2026-11-17 (landed commit a) |
| Δ-C | slider duration computed from the scalar `length` field via the corrected §7.3 formula (not integrated curve length) | accepted 2026-11-17 (landed commit a) |
| Δ-E | the map's `AudioLeadIn` applied CALLER-side (`StartOptions.lead_in_ms`); the engine maps song t=0 | accepted 2026-11-17 (landed commit b2) |
| Δ-F | `--headless` no longer implies `--testcard`; the conflict matrix opens `--headless`/`--testcard`/`--audio`/`--no-audio` alongside `--map`/`--set` (`--probe`/`--latency-test` stay refused) | accepted 2026-11-19 (landed commit b2, with Δ-M) |
| Δ-G | the visualizer validation script and this CONTEXT.md record land together in commit c | accepted 2026-11-19 (this commit) |
| Δ-H | shared probing resolver for `--map`/`--set` (one spelling, filesystem probe first) | WITHDRAWN 2026-11-17 — a file named like the set key could hijack the lookup; replaced by Δ-L |
| Δ-I | map audio matched against manifest entries EXACT, then `normalize_rel`-normalized — never basename-only | accepted 2026-11-17 (landed commit a) |
| Δ-J | committed synthetic `dev/fixtures/timeline.osz` + the `dev/gen_osz_fixtures.py` change (every byte invented, I-03; deterministic generation, sha256-pinned in the script) | accepted 2026-11-19 (this commit) |
| Δ-K | import.rs's `normalize_rel` made `pub(crate)` so the loader's audio match reuses the importer's exact path normalization for Δ-I (relabelled from Δ-J) | accepted 2026-11-19 (landed commit a `d3abcd4`) |
| Δ-L | strict per-flag split: `--set` resolves through the D-45 manifest ONLY (no filesystem probe), `--map` loads ONE direct `.osu` — no fallback in either direction | accepted 2026-11-17 (landed commit a; replaces withdrawn Δ-H) |
| Δ-M | cli.rs test renamed `headless_has_no_forced_testcard_and_no_timeout` (rides Δ-F) | accepted 2026-11-19 (landed commit b2) |
| Δ-N | `dev/validate-phase1.sh` + `dev/validate-phase2.sh` updated for the b2 flag matrix | accepted 2026-11-19 (landed commit b2) |
| Δ-O | `--testcard` replaces the map view (live and headless); the headless map still frame is the parked PlainWall view, never the amber band | accepted 2026-11-19 (landed commit b2 `e7bf95b`) |

(Δ-D does not appear in the reviewer's commit-c registry enumeration —
A, B, C, E, F, G, H withdrawn, I, J, K, L, M, N, O; the quad-pipeline
work the writer's truncated notes had labelled Δ-D landed in commit b1 as
approved plan.)

### Results (dev machine, user-observed 2026-11-19 — nothing else is claimed)

- Headless PNG of `assets/golden/v14-standard.osu`: all object types,
  orientation and the parked playhead correct.
- Loader summary (golden): `objects=10 circles=4 sliders=4 spinners=2
  kiai=1` span 0..8500, `audio=none`.
- Live, no audio: playhead parked, no amber band.
- Live `--no-audio`: playhead sweeps, degraded path logged.
- Live with `--audio assets/test-tone.wav`: audio clock `degraded=false`,
  playhead moved and stopped at the right end, no amber band.
- Real set (kept outside the repo, I-03), imported into a scratch library:
  set=1049618, 3 difficulties, first difficulty used with a warning
  listing all, `objects=129 circles=72 sliders=56 spinners=1 kiai=1`
  `span_start_ms=11705`, audio resolved from the manifest, music played,
  playhead parked ~10 s then moved with the music, no amber band.

### Q-10 and exit validation (dev machine, user-run 2026-11-21 — nothing else is claimed)

- `dev/validate-phase3-visualizer.sh` full run: 49 passed, 1 failed (RSS, below), 0 skipped. Steps 0b–6 all PASS, including the script's own fmt/clippy/test gates. The script's pins were corrected by the reviewer before this run: the loader logs spans as f64 (`span_start_ms=0.0 span_end_ms=8500.0`) and the stub set's refusal text is `has no playable .osu`.
- Real specimen (kept outside the repo, I-03): set 1049618, diff `i came`: `objects=129 circles=72 sliders=56 spinners=1 kiai=1`, `span_start_ms=11705.0`, audio resolved from the manifest, audio clock clean (`degraded=false`, no amber band).
- Live visuals: the user answered `y` at the script's prompt. The prompt precedes the 30 s run (script ordering defect, open item below).
- Cold start cache-warm: ≈221 ms (≤ 2 s) PASS, served from the decode cache.
- RSS: script run peak VmRSS 202120 kB, VmHWM 205088 kB → FAIL against ≤ 150 MB. Isolation runs (one run each): with audio VmHWM 204544 kB cold / 198716 kB warm; `--no-audio` VmHWM 63256 kB; no-map `--audio assets/test-tone.wav` VmHWM 62292 kB (matches phase 2's 61.7 MiB). The growth is tied to the song being loaded; map, timeline and quad pipeline cost ≈ 0–2 MB. Mechanism not established (hypothesis, unverified: about two decoded copies at peak). The song length was not recorded; memory is expected to scale with it.
- Ruling (user, 2026-11-21): ≈ 200 MB peak for a full song is accepted for phase 3; the 150 MB figure is not met. `src/audio` was not touched in phase 3 (Δ-E).

### Not yet measured

- AudioLeadIn live (Δ-E is unit-tested; no live lead-in observation yet).
- Sync accuracy (playhead-vs-music measured, not only observed).

### Open items

- `dev/validate-phase3-visualizer.sh` asks its y/N before the live run instead of after: move the `ask` behind the run.
- Audio memory: measure how the decoded song is held (copies, resample, cache read) before changing anything.

**Phase-3 exit status: CLOSED by user ruling 2026-11-21** — Q-10 cold start PASS, RSS above the original 150 MB budget and accepted; AudioLeadIn live and sync accuracy carried forward.

### Handoff notes for the next session

- Phase 4 next (§10). Carried: the script y/N ordering, AudioLeadIn live check, sync-accuracy measurement, audio-memory investigation (Open items above).
- The timeline fixture's expected summaries are pinned by the script and
  derived in `dev/gen_osz_fixtures.py`'s docstring: Normal `objects=4
  circles=2 sliders=1 spinners=1 kiai=1` span 0..4200 (slider 2000..2750 =
  375 ms/slide × 2, kiai 4000..8000 clamped), Hard `objects=6 circles=4
  sliders=1 spinners=1 kiai=1` span 0..3700 (slider 1500..1875, kiai
  3000..8000 clamped).

---

## Phase-4 session 1 (2026-11-26) — design round closed; commit a: judgement core

Design round (three revisions, A/B/C): plan approved by the user on
2026-11-26 with rulings Q-A..Q-K and two final corrections — (1) the
drain pins (the circle@1000→slider@3000 gap is exactly 2000 ms → an
inferred break by the ≥ rule; case A active drain is (4000, 5000] only,
HP 0.5 → 0.475; case B's sub-2000 gap tests the slider exclusion alone,
0.5 → 0.425), and (2) relative motion is focus-bound (per the
zwp_relative_pointer_v1 protocol XML: it shares wl_pointer's focus and
only emits events while focused) → Δ-AK: auto-pause when the pointer
leaves ALL hyprbeat surfaces (moving between our own outputs must not
pause), no pointer lock in phase 4, live checks cover multi-monitor /
bar-under-cursor / focus-follows-mouse. `src/audio` stays untouched by
the whole phase.

### Phase-4 Δ registry

| Δ | Change | Status |
|---|---|---|
| Δ-P | Simplified notelock (Q-B): time-ordered earliest unjudged playable object with an open window is the only eligible target; taps that judge nothing are ignored (no ghost miss) | accepted 2026-11-26 — commit a |
| Δ-Q | HP stand-ins (Q-E): 300 +0.05 / 100 +0.03 / 50 +0.01 / miss −0.10; passive drain 5e-6 × HPDrainRate per ms of ACTIVE drain time | accepted 2026-11-26 — commit a |
| Δ-R | ACTIVE drain windows (HP) = object span − inferred breaks − non-circle intervals; separate from the multiplier's drain time (span − breaks, all objects) | accepted 2026-11-26 — commit a |
| Δ-S | ScoreV1 pinned to the live-wiki form (Q-C: C = max(combo_before − 1, 0); Q-D: wiki difficulty multiplier, raw values, nomod, f64, no floor) | accepted 2026-11-26 — commit a |
| Δ-T | Breaks inferred from object gaps ≥ BREAK_GAP_MS (2000 ms); `[Events]` stays unparsed — `[REVISITABLE]` when a later phase parses it | accepted 2026-11-26 — commit a |
| Δ-AJ | Delivery shape: every commit carries its own CONTEXT.md update; README flag docs land in the commit adding the flags (c: input flags, d: --play) | accepted 2026-11-26 — commit a |
| Δ-U | Tap keys matched by raw evdev keycodes 44 (KEY_Z) / 45 (KEY_X) — layout-independent (QWERTZ keysyms y/x); §6 key_main/key_alt strings remain phase-5 semantics | approved 2026-11-26 — commit c |
| Δ-V | D-05 texture atlas not built in phase 4; circles/rings stay SDF quads in the atlas-free pipeline; atlas deferred to skin support / phase 8 | approved 2026-11-26 — commit b |
| Δ-W | --play rides --map/--set: a play session without phase-7 mode switching; states PLAYING/PAUSED/FAILED/FINISHED; refuses --headless | approved 2026-11-26 — commit d |
| Δ-X | --play defaults to no timeout (D-24 carve-out); explicit --timeout (incl. 0) still wins | approved 2026-11-26 — commit d |
| Δ-Y | Lifecycle: SIGUSR2 after fail/finish = full restart with lead-in; unpause = 1 s countdown with frozen clock; playfield click resumes/restarts (consumed, reclaims keyboard focus); taps inert outside PLAYING | approved 2026-11-26 — commit d |
| Δ-Z | Hitsound layering: hitnormal always plays; each addition (whistle/finish/clap) as its own mixer voice (wiki-cited); miss fires nothing | approved 2026-11-26 — commit d |
| Δ-AA | wl_pointer buttons as taps: BTN_LEFT/BTN_RIGHT only; all other buttons ignored | approved 2026-11-26 — commit c |
| Δ-AB | T3 focus-loss auto-pause pulled forward into --play (Q-H) | approved 2026-11-26 — commit d |
| Δ-AC | Sliders/spinners in --play: inert, not rendered, one warn line with counts (Q-G); visualizer unchanged | approved 2026-11-26 — commit d |
| Δ-AD | Ring quads (Q-J): approach + judgement rings as ring-shaped SDF quads — and, from round 2, the judgement-feedback rings (hit ring expanding and fading in the judgement colour, miss ring shrinking in hit_miss) ride the same ring kind, rev B point 10 | approved 2026-11-26 — commit b (feedback rings: round 2, 2026-11-28) |
| Δ-AE | HUD bars/pips stand-ins (Q-I): HP bar, accuracy-distribution bar, the centred hit-error bar with the mean-signed-error marker (added round 2, rev B point 10), score fill vs theoretical max, combo pips in up to two rows — THE ROUND-3 USER RULING: row 1 counts UNITS (`combo mod 10` — combo 1..9 reads from the pips alone as that many bright unit pips against the hollow slots, the sub-10 rule), row 2 counts TENS (`combo / 10`, drawn only from combo 10), at combo 100+ BOTH rows read full (ten pips — the display saturates; `ui::combo_pips` is the named arithmetic), and NO PARTIAL PIPS (a slot is filled or hollow; the round-2 trailing-partial mechanism is gone); hollow pips in `text_dim` (clearly visible on the dark background); exact values only in the exit-summary log (D-35 posture) | approved 2026-11-26 — commit b; hit-error bar added round 2; pip rows re-ruled by the user round 3 (2026-11-28) |
| Δ-AF | CLI stand-ins for §6 [input]: --invert-horizontal, --invert-vertical, --edge-clamp/--no-edge-clamp, --absolute-mouse, --mouse-sensitivity (default 1.0, I-13) | approved 2026-11-26 — commit c |
| Δ-AG | Latency instrumentation reroute: tap→dispatch and tap→photon stamps; phase-2's tap→flash p95 35.06 ms "queue-depth" explanation recorded as hypothesis, not finding | approved 2026-11-26 — commit e |
| Δ-AH | New log lines: startup tap-keys line (raw 44/45 + layout note), first-press keysym observation, exit summary with mean signed hit error + p50/p95, inert-object warn | approved 2026-11-26 — commits c/d |
| Δ-AI | dev/validate-phase4-play.sh + synthetic circles-only gameplay fixtures land with the docs/test commit | approved 2026-11-26 — commit e |
| Δ-AK | Relative motion IS focus-bound (zwp_relative_pointer_v1 shares wl_pointer's focus — protocol XML): auto-pause when the pointer leaves ALL hyprbeat surfaces (moving between our own outputs must NOT pause); NO pointer lock in phase 4 | ruled 2026-11-26 — commits c/d/e |
| Δ-AM | Phase-4 commit-b pin frames: the synthetic mid-play stills are rendered by a unit test (`render::sprites::tests::pin_frames_render_headless_pngs`) through the production gradient+quad pipeline offscreen, writing `/tmp/hyprbeat-gameplay-pin-{approach,midplay}.png`; no CLI flag, no behaviour change; skips with a printed NOTE where no GPU adapter exists | ACCEPTED 2026-11-28 by the USER, on the reviewer's recommendation. What is verified, and by whom: the REVIEWER's round-C run verified round 1 on `30f39f3` (hashes match, fmt/clippy clean at rustc 1.97, 219 tests, both pin frames render, test-card and timeline renders byte-identical); the PRODUCING SANDBOX's results are its own (rustc 1.100.0: fmt --check clean, clippy clean, 223 tests, both frames rendered via lavapipe and pixel-checked, test-card and timeline renders byte-identical to the base's) — the reviewer's 1.97 run governs |

Commit a (this commit) implements Δ-P, Δ-Q, Δ-R, Δ-S, Δ-T under Δ-AJ's
per-commit docs discipline: `src/game/{mod,judge,score,session}.rs`
plus the `lib.rs` module wiring — §7.2 windows as inclusive half-widths
(Q-A) + circle radius + AR preempt/fade (fix 1: AR10 fade-in 300 ms);
ScoreState (ScoreV1 with the wiki difficulty multiplier, §7.2 accuracy,
Q-E HP constants + drain, the fail latch, hit-error stats for the exit
summary); DrainPlan (Δ-T break inference, Δ-R active windows vs
multiplier drain time); GameplayCore (the tap / advance state machine:
Δ-P notelock head resolution, misses only strictly past t + w50,
drain over active windows). Pure std, zero I/O (I-09), no new
dependencies; no src/audio, wayland or render changes. Unit pins cover
every boundary: inclusive windows at exact edges, break-gap == 2000
exactly, the tap-at-exact-deadeline boundary (rev-A point 3), notelock
head resolution, the position gate, the fail latch (miss path, drain
path, and drain-emptying-HP-inside-tap), and drain cases A/B from the
rev-C corrections. Gates and test counts run on the dev machine at
apply time and are recorded there, not here.

Review round B (2026-11-27, applied before the first commit): commit
(a)'s delivery was rejected at apply/verify time and re-delivered —
(1) E0277 `f64::from(u64)` in the multiplier's objects term → the
parameter is `u32`; (2) clippy −D warnings rewrites: `collapsible_if`
in `merge_intervals` (let chain, edition 2024) and `while_let_loop` in
`advance`; (3) three wrong test expectations against correct code:
`miss_resets_combo` counts are (6,0,0,1), case-A `drain_time_s` is
2.0 (span − breaks = 4 s − 2 s), and the full-sequence HP after
50@4120 is 0.8615 (the active drain ends at the span end 4000 — the
[4000, 4120] slice contributes nothing); (4) rev-A point 3 enforced:
a tap at exactly `t + w50` is a 50 and a miss fires only when
`t' − t > w50` strictly — `advance` breaks on the same `≤ w50`
expression the tap check uses, and the module docs/tests follow; (5)
the fail latch (point above) added to the core and exposed as
`failed()`; (6) the module moved from `src/gameplay/` to `src/game/`
(module `game`, this §5 tree). The delivery is not hand-formatted for
rustfmt — `cargo fmt` runs on the integration side and is recorded in
the commit message there.

Commit b (2026-11-27, delivered against `30f39f3` — the pushed, applied
and dev-machine-gated commit a; `cargo fmt` applied integration-side
there, recorded above) implements Δ-V, Δ-AD and Δ-AE under Δ-AJ's
per-commit docs discipline, plus one mechanism addition named for ruling
(Δ-AM). `src/game/` is UNTOUCHED — the commit-a accessors
(`notes()`, `score()`, `cursor()`, `radius_osupx()`, the judge
free functions) already cover everything the scene reads; no new
dependencies. Files:

- `render/pipeline.rs` + `render/quad.wgsl` — the quad instance grows
  from 32 to 48 bytes: `shape = [kind, inner_fraction, aa_px, unused]`
  after pos/size/color. Kind 0 (rectangle) short-circuits the fragment
  shader to the instance color, so the timeline view's pixels are
  BYTE-IDENTICAL to the phase-3 pipeline (`render/timeline.rs` is a
  mechanical port to `Quad::rect`); kinds 1/2 are the Δ-V SDF disc and
  ring coverage models (unit-space SDF over the quad, logical-px feather
  through the shape word). The WGSL contract is re-pinned by the
  updated `quad_instance_layout_is_pinned` + the new
  `quad_shape_constructors_are_pinned` (hand-computed ring fractions).
- `render/sprites.rs` (new, the §5 tree's name) — `Playfield`: the
  512×384 letterbox against a logical output with the §6
  `[layout] playfield_margin` default of 5% (per side — the box fits
  `logical × (1 − 2·margin)` per axis, uniformly scaled, centred;
  hand-computed pins for 1920×1080 → scale 2.53125, origin (312, 54),
  and 1280×1024 → 2.25, (64, 80)); `GameplayScene`: pending circles
  draw as fill disc + judgement ring + approach ring (outer edge
  3R → R over the §7.2 preempt, clamped at R past the hit time; the
  judgement ring's outer edge sits exactly at the position-gate radius)
  with the §7.2 fade ramp, the cursor as disc + ring on top. Judged
  notes pop (fade-out animations are phase-8 polish); non-finite song
  time draws the cursor only (I-08). The MAX_INSTANCES worst-case
  statement lives here and in pipeline.rs: 3 quads per visible pending
  circle + 2 cursor + 19 HUD, V bounded by the `[t − preempt, t + w50]`
  window over the note spacing — 40 circles at the widest (AR0 + OD0,
  20 notes/s) → a 141-quad upper bound, ≈58× under the 8192 cap;
  same-time stacks keep hitting the existing warn-once truncation
  (I-08). Pinned by tests, including the exact worst-case frame.
- `render/ui.rs` (new, the §5 tree's name) — the Δ-AE HUD stand-ins,
  bars and pips only (D-35: exact values stay in the exit-summary log):
  HP bar (miss colour when the fail latch is set), the
  accuracy-distribution bar (n300/n100/n50/nmiss segments proportional
  to the judged count), the score fill against the ScoreV1 theoretical
  max (`theoretical_max_score`, the closed form cross-pinned against
  score.rs's three-perfect-hits 948), and 10 combo pips at 10 combo
  each (capped row; exact combo is an exit-summary number). The strip
  anchors INSIDE the playfield box's top edge. Layout constants are
  tunable under the timeline-scene precedent (judged on the rendered
  PNG, accepted 2026-11-19).
- `render/mod.rs` — module wiring + the phase-4 doc note.

Δ-AM (the mechanism addition, named at the top of the delivery for
ruling): the pin stills — `render::sprites::tests::
pin_frames_render_headless_pngs` drives a synthetic seven-circle map
(OD8/CS4/AR10) to a mid-play state (counts (2,1,1,1), combo 2,
HP 0.94775 — the tap-order arithmetic is pinned in the test) and
renders the REAL frame through the production gradient+quad pipeline
offscreen exactly the way `render::headless` does for the CLI, writing
`/tmp/hyprbeat-gameplay-pin-approach.png` (t=900, three circles at
three fade stages, empty bars, hollow pips) and
`/tmp/hyprbeat-gameplay-pin-midplay.png` (t=1700, mid-play). No CLI
flag, no behaviour change; where no GPU adapter exists the test skips
with a printed NOTE (the producing sandbox has none — see below).
Recipe for a machine with a Vulkan/GLES driver:
`cargo test --lib render::sprites -- --nocapture` prints the two paths.

Not changed: `cli.rs`, `main.rs`, `render/headless.rs`, `src/wayland/`,
`src/audio/`, `benches/`, README (Δ-AJ: flag docs land with the flags
they document — commit b adds none). The visualizer, test-card and
headless behaviour are unchanged; the phase-1..3 scripts' offline
gates (fmt/clippy/test) stay green.

Verification in the producing sandbox, against a worktree of the REAL
crate at `30f39f3` (the three dev libraries the reviewer named —
libasound2-dev, libxkbcommon-dev, libwayland-dev — were unpacked into a
user-local sysroot, no root: `PKG_CONFIG_PATH` build; toolchain rustc
1.100.0, all features stable since 1.88): `cargo build` clean, `cargo
fmt` applied THEN `cargo fmt --check` clean (this delivery IS formatted
— per the reviewer's instruction, unlike commit a), `cargo clippy
--all-targets -- -D warnings` clean, `cargo test --lib` = **219 passed,
0 failed** (207 baseline + 12 new: pipeline 1 net — the layout pin
updated in place plus the new shape-constructor pin — sprites 5, ui 6).
`naga-cli 30.0.1` (the exact locked naga) validates both shaders. The
sandbox has NO GPU adapter (`--headless --testcard` fails with "no
suitable GPU adapter found") — the pin frames were NOT rendered or seen
in the producing environment; their geometry, colours, counts and
ordering are pinned by the unit tests above, and the frames themselves
are the reviewer's to render with the recipe.

Commit b, review round 2 (2026-11-28, re-delivered against
`30f39f3`): round 1 was verified by the reviewer (hashes match,
fmt/clippy clean, 219 tests, both pin frames render, test-card and
timeline renders byte-identical, Δ-AM accepted) but returned for the
missing rev B point 10 features. Round 2 delivers them:

- **Judgement feedback rings** (rev B point 10, Δ-AD's mechanism): a
  hit ring's outer edge EXPANDS from the note radius to 2× it over 300
  ms of SONG time (constant thickness, alpha fading to 0) in the
  judgement's colour (`hit_300`/`hit_100`/`hit_50`); a miss ring
  SHRINKS uniformly (outer edge AND thickness) onto the note's centre
  in `hit_miss`. Driven purely by song time — the age of each event —
  never wall time. They paint at the BOTTOM of the field (under every
  pending note), then the pending notes, then the cursor.
- **The `src/game` change (the round's one allowed, listed and
  tested)**: `game::session` grows a `JudgementEvent` log —
  `at_ms`/`x`/`y`/`judgement`/`hit_error` per judged note, appended
  by `tap()` (hits: the tap time and the signed delta) and `advance()`
  (misses: the advance time, `hit_error: None`) in judgement order,
  exposed as `GameplayCore::judgement_events()`. The note's
  `judgement` field cannot say WHEN a judgement happened; the
  feedback rings need exactly that. No other `src/game` byte changes;
  `score.rs`, `judge.rs` and `mod.rs` untouched. Pinned by
  `judgement_events_record_when_where_and_error` (exact struct
  contents, miss/hit shapes, one entry per judged note).
- **Draw order (the reviewer's point 3)**: pending notes paint LATER
  notes first, so the EARLIEST pending note paints LAST — on top
  wherever circles overlap. Pinned by
  `draw_order_earliest_pending_note_on_top` (two overlapping notes,
  plus the feedback-below/notes-above/cursor-top ordering) and by the
  reworked `visibility_order_and_fade_pins` (the midplay pin frame's
  P/Q pair also demonstrates it: P's judgement ring visibly overlays
  Q's fill in the rendered PNG).
- **The centred hit-error bar with the mean-signed-error marker**
  (rev B point 10; the Δ-AE correction): the strip centre is the
  zero-error instant, `±w50` maps to the bar's ends (OD-scaled via
  `Hud::quads`'s new `w50_ms` parameter); one tick per hit among the
  NEWEST 16 recorded errors (a bounded window — tunable, osu!-like
  recency), and the mean marker over ALL hits (the exit summary's
  calibration figure) in the accent colour, taller than the ticks so
  it cannot be mistaken for one. Pinned by
  `hit_error_bar_window_and_scale_pins` (hand-computed tick/marker
  positions, the 16-tick window, ±w50 edge clamping) and
  `hud_strip_geometry_pins`.
- **Combo pips, up to two rows** (rev B): row 0 counts tens (pip `i`
  full at combo ≥ 10·(i+1)), row 1 — drawn only from combo 100 —
  counts hundreds the same way; the rows cap at 10 full slots (the
  exact combo stays the exit summary's number, D-35). Hollow pips are
  `text_dim` at alpha 0.85 — `panel` was invisible on the dark
  gradient behind the playfield (round 2's visibility fix; pixel-
  verified: (127,127,158) against a (26,23,42) background). **Combo
  1..9 shows by the trailing partial pip**: the slot at
  `floor(combo/scale)` fills its left `(combo mod scale)/scale`
  fraction — combo 2 paints 0.2 of slot 0. Named in the Δ-AE row.
  Pinned by `pip_rows_and_partial_pips` (sub-10, 27, 107, the 1000
  cap).
- **MAX_INSTANCES worst case re-stated**: 3·V + F + 2 scene quads +
  49 HUD worst — V ≤ 40 (the AR0/OD0 2000 ms visible-pending window at
  20 notes/s), F ≤ 6 (the 300 ms feedback window at the same
  density) → **177** quads, ≈46× under the 8192 cap; same-time stacks
  keep hitting the warn-once truncation (I-08). The statement lives
  in `sprites::worst_case_quads` and pipeline.rs's `MAX_INSTANCES`
  doc; pinned by `worst_case_frame_stays_under_max_instances`
  (40-circle frame = 122 scene + 15 fresh HUD = 137 actual, bound
  177).
- **The pin frames re-rendered** (Δ-AM, accepted): an ELEVEN-circle
  map (A/B/C/D/E/F/M/N1/N2/P/Q — P@2300 (350,80) and Q@2450
  (365,92) sit 19.2 osu!px apart: the overlapping pair; M@2000
  misses inside N1@2100's tap at 2130, N2@2200 hits at 2210). Frame
  1 (t=900): three circles at three fade stages, empty bars, hollow
  pips. Frame 2 (t=2250): N2's fresh 300 (age 40) AND N1's (age 120)
  expanding in cyan, M's fresh miss (age 120) shrinking in red, P/Q
  overlapping with P on top, seven hit-error ticks + the mean marker
  on the bar, and combo 2 → slot 0's 0.2 partial fill. The state is
  hand-pinned: counts (5,1,1,2), combo 2, HP 0.985, score 1698,
  mean error 200/7. THE PRODUCING SANDBOX RENDERED THEM THIS TIME:
  a user-local mesa lavapipe (software Vulkan) .deb satisfied the
  wgpu adapter, the frames were pixel-checked (every element above
  sampled and confirmed at its computed coordinate/colour) and
  inspected with a vision model (the layout reads correctly: bars,
  ticks + taller marker, visible pips with the brighter partial
  sliver, the red miss ring, the cyan expanding rings, the overlap
  cluster, no stray text, no layout defects). The `cargo test --lib
  render::sprites -- --nocapture` recipe still prints the two paths;
  without a GPU adapter the test still skips with the NOTE.
- **Not built from rev B point 10 / Δ-AD / Δ-AE** (stated for the
  record): the judged note's OWN circle+rings do not dissolve (a
  pop — phase-8 polish); no hit flash/lighting on the field; no
  combo bursts; the error ticks do not fade by age (the last-16
  window replaces a time window — tunable); error ticks are
  monochrome `text` (not per-judgement-coloured — the mean marker is
  the distinct one); row 1 of the pips does not appear before
  combo 100 and both rows cap at 1000 combo; no HUD text of any kind
  (D-35 stands).

Not changed beyond the above: `quad.wgsl` and the pipeline's WGSL
contract (the feedback rings reuse `Quad::ring` — zero shader
changes), `cli.rs`, `main.rs`, `render/headless.rs`, `src/wayland/`,
`src/audio/`, `benches/`, README. The visualizer, test-card and
headless behaviour are unchanged; the timeline port keeps its
byte-identical pixels; the phase-1..3 scripts' offline gates stay
green.

Verification in the producing sandbox (fresh toolchain install this
session — rustc 1.100.0 via rustup, the three dev libraries
libasound2-dev/libxkbcommon-dev/libwayland-dev unpacked user-locally,
PKG_CONFIG_PATH build): `cargo build` clean; `cargo clippy
--all-targets -- -D warnings` clean; `cargo test --lib` = **223
passed, 0 failed** (219 round-1 + 4 net new: session 1, sprites +2,
ui +1 net — `pip_fill_boundaries` folded into the wider
`pip_rows_and_partial_pips`). `cargo fmt --check` — round 2's fmt claim
about the base tree was FALSE and is RETRACTED by the round-3
record below: round 2 was built on the unformatted commit-a tree,
and pristine 30f39f3 is fmt-clean. No
shader changed, so no naga re-validation was needed (round 1's
naga-cli 30.0.1 validation of both shaders covers the unchanged
WGSL). The pin frames WERE rendered here (lavapipe) and both
pixel-checked and vision-checked as above.

Commit b, review round 3 (2026-11-28, re-delivered against the
FETCHED `30f39f3`): the user ruled the round-2 patch was built on the
wrong base — its `src/game/session.rs` hunk carried pre-image
`58119c3` (the unformatted commit-a delivery) instead of the pushed
blob `5fa8322` — and ordered the repo cloned, NOT reconstructed:
`git clone https://github.com/schmoetyyy/hyprbeat`, `git checkout
30f39f3`, both anchor blobs re-verified with `git hash-object`
(`src/game/session.rs` = `5fa8322…`, `CONTEXT.md` = `3c0162b…`).
Round 2 was rebuilt inside that clone for the port (af45b20 + the
accepted commit-a patch reproduces the `58119c3` tree exactly; the
round-2 patch on top reproduces every round-2 result blob), then
PORTED onto `30f39f3` by a git rebase (a true 3-way port, zero
conflicts — the ported `session.rs` sits on the formatted base,
the only carried edit being the `.copied()` borrow fix). Then the
user's five rulings, in their order:

1. **Base**: the port above; this patch diffs the fetched tree and
   nothing else (the untouched base files — `score.rs`, `judge.rs`,
   `mod.rs`, `cli.rs`, `main.rs`, `headless.rs`, wayland, audio —
   are byte-identical to `30f39f3` in the delivery).
2. **The retraction**: round 2's claim that the base tree
   itself carried 15 fmt hunks in `src/game/{mod,score,session}.rs`
   (and that its own code added zero new fmt diffs) was FALSE and
   is removed from this record and the commit message. Pristine `30f39f3` is
   fmt-clean — verified FIRST in the producing sandbox before any
   change (`cargo fmt --check` clean, rustfmt 1.11.0/rustc 1.100.0)
   and independently by the reviewer's round-C verification (their
   rustc 1.97). The 15 hunks were round 2's own unformatted base
   bleeding through, not base defects. Round 3 is fmt-clean AS
   DELIVERED (sandbox rustfmt 1.11.0; the reviewer's 1.97 governs).
3. **clippy**: the `manual_range_contains` failure at
   `src/render/sprites.rs:214` (the feedback-age guard `age < 0.0
   || age >= FEEDBACK_MS` — rustc 1.97's lint; the sandbox's clippy
   1.100.0 does not fire it) is now the `contains` form
   `!(0.0..FEEDBACK_MS).contains(&age)`, immune under every version.
4. **Combo pips, the user's ruling**: row 1 = one pip per combo
   UNIT (`combo mod 10`), row 2 = one pip per TEN (`combo / 10`,
   drawn only from combo 10); at combo 100+ BOTH rows show full
   (ten pips — the display saturates); NO partial pips — a slot is
   filled or hollow. The round-2 trailing-partial mechanism and its
   test are GONE (`pip_rows_and_partial_pips` →
   `pip_rows_follow_the_units_tens_ruling`, with `ui::combo_pips`
   as the named arithmetic; combo 0/7/9/10/23/99/100/137/1000
   pinned). Sub-10 combo reads from the pips alone: combo 7 = seven
   bright unit pips against three hollow slots. The midplay pin
   frame uses COMBO 7. HUD worst case: two rows × 10 slots = 20 pip
   quads → 47 (was 49); the MAX_INSTANCES worst case is
   `3·40 + 6 + 2 + 47 = 175` (was 177), 8192/175 ≈ 46.8×.
5. **Δ-AM**: recorded as ACCEPTED by the user on the reviewer's
   recommendation — the registry row above now separates what the
   reviewer verified (round 1 on 30f39f3 at rustc 1.97) from what
   the producing sandbox ran (rustc 1.100.0).

Round 3 also re-rendered and re-checked the demanded pin content:
the pin map grew to SIXTEEN circles (the early run A..F, the idle
miss M, the seven-note burst b1..b7 with judgements
50/50/100/100/300/300/300 — the whole feedback-ring palette — and
the pending P/Q overlap pair). The midplay drive is hand-pinned:
counts (5,3,2,4) of 14 judged, combo 7, HP 0.8547 (misses
−0.10 × C/E/F/M + the burst's gains against the 5e-6·5·ms drain),
score 2524 (M = 4, C = combo_before − 1), ten hit errors with mean
35.8. Frame 2 (t=2250) shows b7's fresh 300 (age 28), F's and M's
fresh miss rings (age 220 — combo 7 and a fresh miss compress
eight judgements into the 300 ms feedback window; the ruling chose
combo 7), the P/Q overlap, ten hit-error ticks + the mean marker,
and combo 7's single pip row. Frame 1 (t=900) is byte-identical to
round 2's delivery (sha256 `e4473686…` — combo 0 renders the same
hollow row under both pip rules; the only frame whose pixels the
ruling changed is the midplay one).

Round-3 verification in the producing sandbox (rustc 1.100.0 /
rustfmt 1.11.0 / clippy 1.100.0 — the reviewer checks on 1.97 and
their run governs; pristine `30f39f3` was fmt-check-verified clean
BEFORE any work): `cargo build` clean; `cargo fmt --check` clean
AS DELIVERED; `cargo clippy --all-targets -- -D warnings` clean;
`cargo test --lib` = **223 passed, 0 failed** (the round-2 test set
with the pip test reworked in place). Both pin frames RENDERED
here via lavapipe and pixel-checked at 23 hand-computed samples
(the seven filled + three hollow unit pips with no second row,
b7's cyan fresh-300 ring at (94,218,234), F/M's red miss rings,
the P/Q fills, the tick row with the taller accent mean marker,
the 0.8547 HP fill). The test-card render (`--headless --testcard
--size 1920x1080 --scale 1.25`) and the timeline render (`--map
assets/golden/v14-standard.osu --headless`) are BYTE-IDENTICAL
between pristine `30f39f3` and this tree in this sandbox
(sha256 `c118d3b4…` / `b9c9dd65…` on both sides). No shader
changed, so round 1's naga-cli 30.0.1 validation still covers the
WGSL bytes.

Handoff note for commit (d) (ruled by the reviewer, 2026-11-27, NOT
for this commit): after a fail the core still counts taps and hit
errors, so the play layer must stop sending taps once `failed()` is
true — including when the drain inside that same `tap()` caused it.

## Phase-4 session 2 (2026-11-28) — commit c: the input translation layer

Delivered from a FRESH FETCH per the round-3 ruling (the recycled
sandbox tree was not reused): `git clone
https://github.com/schmoetyyy/hyprbeat`, `git checkout
b9db3482f018604764f0a66aa17e1c7f60cee51e`, anchors re-verified with
`git hash-object` (CONTEXT.md = `5126df05…`; the recycled tree's stale
`target/` build cache was deleted for disk space only — its sources
and the lost session's untracked `src/wayland/input.rs` leftover were
touched by nothing and reused for nothing). Implements Δ-U, Δ-AA, Δ-AF
and the commit-c part of Δ-AH ("startup tap-keys line + first-press
keysym observation"; the exit summary and inert-object warn stay
commit d per the registry row) under Δ-AJ's per-commit docs discipline.
`src/game`, `src/audio`, `src/render` are UNTOUCHED — (c) never feeds
taps into the core; probe.rs, latency.rs, surface.rs, headless.rs,
main.rs, lib.rs: byte-identical to b9db3482. Files:

- `src/wayland/input.rs` (new, §5's planned name) — the I-09 pure
  translation layer: `TapSource` + `InputEvent` (press/release per
  key/button, relative + absolute motion), the raw constants (44/45,
  0x110/0x111), `translate_key`/`translate_button` (None = ignored),
  `InputConfig` (the §6 stand-ins, §6 defaults), the cursor math —
  `apply_relative` in the mandated order sensitivity → invert → clamp,
  `apply_absolute` per §6's raw_input=false note (sensitivity AND the
  inversions ignored — they are delta transforms — clamp still
  applies) — and `InputPipeline` (once-per-source first-press
  bookkeeping + cursor state; mode-gated feed: relative moves the
  cursor only in the default mode, absolute only in
  `--absolute-mouse`). 14 unit tests pin every mapping, every flag,
  the transform order, the clamp boundary and the mode exclusivity.
- `src/wayland/mod.rs` — wiring only: `App` grows `input_cfg` +
  `input_pipeline`; `run()` builds the config from the parsed flags
  and logs the Δ-AH startup line; `press_key`/`release_key` translate
  by `KeyEvent::raw_code` (verified against the vendored sctk 0.21.1
  source, `seat/keyboard/mod.rs:278` — not memory docs; likewise
  `PointerEvent.position` `seat/pointer/mod.rs:106`, the
  `PointerEventKind::Press{button}` arms `:121`, and
  `RelativeMotionEvent.delta` `seat/relative_pointer.rs:43`); the
  key first-press log observes `event.keysym` (Δ-AH: layout check);
  `pointer_frame` calls the new `translate_pointer_events` in every
  input mode; `relative_pointer_motion` feeds the deltas (focus-bound,
  Δ-AK). The §14 probe report lines and the `--latency-test`
  tap/flash path are byte-identical.
- `src/cli.rs` — the Δ-AF flags (`--mouse-sensitivity`,
  `--invert-horizontal`, `--invert-vertical`, `--edge-clamp`,
  `--no-edge-clamp`, `--absolute-mouse`), validation (sensitivity
  finite, > 0, ≤ 10; the edge-clamp pair conflicting is an ERROR —
  the parser has no last-wins anywhere), HELP entries, and one test
  (defaults, every knob, both pair orders, the bounds, inertness
  alongside `--headless`/`--import`/`--probe` — inert knobs stay
  legal per the parser's precedent).
- `README.md` — the flag docs + the "Input (phase 4)" section (Δ-AJ:
  flag docs land with the flags they document).
- `CONTEXT.md` — this record.

Design decisions, named for the record: (1) the startup line is a NEW
tracing event, not fields bolted onto "hyprbeat starting" — one grep
(`input: taps matched by raw code`) reads the whole input posture
including the Δ-AF values; (2) first-press logs fire once per tap
SOURCE (Z, X, BTN_LEFT, BTN_RIGHT), and the key line's keysym value is
layout-dependent BY DESIGN — that is the observation; (3) the
translation runs in input modes only (probe/latency-test — the two
modes binding the full input region; the wallpaper keeps
interactivity=none + empty region, so no events exist to translate and
passthrough stays 1:1, I-13). One Δ-AA consequence, named: pointer
frames are now PROCESSED in `--latency-test` mode (previously dropped
at the probe gate) — the only effect there is the translation feed +
the first-press button log; the latency report and the keyboard-driven
`on_latency_tap` are unchanged; (4) cursor-math bounds = the first
output's logical size, cursor spawning at (0,0) — both inert until d
and listed in the handoff below; (5) the 0 < sensitivity ≤ 10 range
is this commit's guard (§6 sets none; zero would pin the cursor,
mirroring is the invert flags' job).

Not built (stated): `--play`, taps feeding `GameplayCore`, the pause/
fail lifecycle — commit d; the cursor is maintained but never
rendered; the Δ-AH exit summary + inert-object warn — commit d; touch/
tablet (§5's `input.rs` sketch names them — they are not in the
approved commit-c plan); config-file `[input]` keys — phase 5;
auto-pause on focus loss — Δ-AK's commit-d half.

Verification in the producing sandbox (fresh fetch; rustc 1.100.0 /
rustfmt 1.11.0 / clippy 0.1.100 — the reviewer checks on 1.97 and
their run governs): `cargo build` clean; `cargo clippy --all-targets
-- -D warnings` clean; `cargo test --lib` = **238 passed, 0 failed**
(223 baseline + 15 new: input 14, cli 1 — one first-draft expectation
was wrong against correct code, the default-ON clamp pins an inverted
delta at 0 rather than −20, and was corrected, the commit-a round-B
lesson); `cargo fmt` applied THEN `cargo fmt --check` clean as
delivered. The Δ-AM pin-frame test still renders via lavapipe and
passes inside the 238. The test-card (`--headless --testcard --size
1920x1080 --scale 1.25`) and timeline (`--map
assets/golden/v14-standard.osu --headless`) renders from THIS tree
hash to sha256 `c118d3b4…` / `b9c9dd65…` — the exact values the
round-3 record already pinned as byte-identical between pristine
`30f39f3` and the accepted commit-b tree: (c) adds zero pixel change.
The sandbox has NO compositor, so the startup/first-press log lines
were not observed here — their strings are pinned in the delivery text
and are the reviewer's to observe on the Hyprland box (probe recipe
included there).

Reviewer-side edits on top of the delivered patch (2026-11-28): the
sensitivity cap changed from 100 to the approved 10 (plan rev C, fix 7)
in code, test, README and this record; this section's date corrected
from 2026-11-29; the §10 row 4 text updated. The producing-sandbox
results above describe the patch before these edits.

Handoff additions for commit (d) (beyond the failed()-taps note
above): spawn the cursor centred in the playfield like osu! does;
rebind `input_bounds` to the played output's PLAYFIELD box (§6: edge
clamp is a playfield clamp, not a screen clamp); wire `InputEvent`
taps into `GameplayCore::tap` and the pipeline cursor into the scene;
land the Δ-AH exit-summary lines.

*End of CONTEXT.md. If you are an AI session reading this: welcome back.
Check §10, do the next unfinished phase (phase 4), keep the invariants,
leave the file better than you found it.*
