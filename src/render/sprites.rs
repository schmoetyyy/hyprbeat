//! Gameplay scene — the phase-4 commit (b) view: hit circles, approach
//! and judgement rings, the cursor (Δ-V: SDF quads in the atlas-free
//! pipeline; Δ-AD: the rings; §5 tree) — and, since round 2, the rev B
//! point 10 judgement FEEDBACK rings (a hit ring expands and fades in
//! the judgement colour, a miss ring shrinks in hit_miss, both driven
//! by song time).
//!
//! Pure and I/O-free (I-09), the same one-way design as the visualizer's
//! `render::timeline`: [`GameplayScene`] bakes the size-independent
//! colors once per target format (`render::color_for_format`), then
//! [`GameplayScene::quads`] runs per frame over a [`GameplayCore`]
//! snapshot plus the caller-supplied song time. Nothing here mutates
//! the core — misses and drain are the caller's `advance()`/`tap()`
//! calls, exactly as the module docs of `game::session` pin; the live
//! wiring lands with `--play` in commit (d).
//!
//! What deliberately does NOT live here:
//! - **Judged objects' own fade-out** — a hit or miss pops the note
//!   off the field and leaves the transient feedback ring (below);
//!   dissolving the note's own circle+rings is phase-8 polish.
//! - **Sliders/spinners** — inert in phase-4 play (Δ-AC, commit d's
//!   warn line); the scene simply never receives them as playable
//!   notes.
//! - **Text on the HUD** — Δ-AE/D-35 posture: bars and pips only,
//!   exact values in the exit-summary log (the HUD itself is
//!   `render::ui`).
//! - **The playfield border** — the letterbox is invisible by design;
//!   the HUD strip anchors to the box instead.
//!
//! Layout constants are TUNABLE (the `render::timeline` precedent,
//! accepted 2026-11-19: judged on the rendered PNG, not re-litigated in
//! review). Sizes are logical (compositor) px unless a `_FRAC` suffix
//! says fraction.

use crate::config::theme::{Color, Palette};
use crate::game::GameplayCore;
use crate::game::Judgement;
use crate::game::{fade_in_ms, preempt_ms};
use crate::render::color_for_format;
use crate::render::pipeline::Quad;
use crate::render::ui::HUD_WORST_CASE_QUADS;

/// Playfield width in osu! virtual units (§3.5: 512×384 letterboxed).
pub const PLAYFIELD_W_OSU: f64 = 512.0;
/// Playfield height in osu! virtual units.
pub const PLAYFIELD_H_OSU: f64 = 384.0;
/// `[layout] playfield_margin` default (§6): 5% of each screen edge kept
/// empty around the 512×384 box — one margin fraction per side, so the
/// box fits inside `logical × (1 − 2·margin)` per axis.
pub const PLAYFIELD_MARGIN_FRAC: f32 = 0.05;

/// Alpha of the hit-circle fill.
pub const CIRCLE_FILL_ALPHA: f32 = 0.30;
/// Alpha of the judgement ring (the circle's border).
pub const JUDGEMENT_RING_ALPHA: f32 = 0.90;
/// Alpha of the approach ring.
pub const APPROACH_RING_ALPHA: f32 = 0.85;
/// Line thickness of both rings, as a fraction of the note radius.
pub const RING_THICKNESS_FRAC: f32 = 0.125;
/// The approach ring opens at this multiple of the note radius and
/// shrinks onto the judgement ring (classic osu approach circle).
pub const APPROACH_START_FRAC: f32 = 3.0;
/// Antialiasing feather for every SDF quad, in logical px.
pub const AA_PX: f32 = 1.5;
/// Cursor disc radius, as a fraction of the note radius (a stand-in —
/// the real cursor is skin-sized, phase 8).
pub const CURSOR_DISC_FRAC: f32 = 0.25;
/// Cursor ring mid-radius, same fraction units.
pub const CURSOR_RING_FRAC: f32 = 0.50;
/// Cursor ring thickness, same fraction units.
pub const CURSOR_RING_THICKNESS_FRAC: f32 = 0.06;
/// Judgement-feedback lifetime (rev B point 10): a hit or miss ring
/// animates over this many ms of SONG time past the judgement instant,
/// then is gone.
pub const FEEDBACK_MS: f64 = 300.0;
/// The hit ring's outer edge grows from the note radius to this
/// multiple of it over the feedback window (a clean expanding ripple
/// at constant thickness).
pub const HIT_RING_END_FRAC: f32 = 2.0;
/// Alpha of the feedback rings at the judgement instant, fading to 0
/// over [`FEEDBACK_MS`].
pub const FEEDBACK_ALPHA: f32 = 0.90;

/// The fitted 512×384 playfield on one output: scale (logical px per
/// osu!px) plus the letterbox origin (top-left of the box, logical px).
/// Fit: uniform scale = min of the per-axis available sizes
/// (`logical × (1 − 2·playfield_margin)`), box centred in the output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Playfield {
    scale: f32,
    origin: [f32; 2],
}

impl Playfield {
    /// Fit the playfield for one output's logical size (§3.5: game math
    /// stays in osu!px, converting only at draw time, D-17).
    pub fn fit(logical: (f32, f32)) -> Self {
        let avail_w = (logical.0 * (1.0 - 2.0 * PLAYFIELD_MARGIN_FRAC)).max(0.0);
        let avail_h = (logical.1 * (1.0 - 2.0 * PLAYFIELD_MARGIN_FRAC)).max(0.0);
        let scale = (avail_w / PLAYFIELD_W_OSU as f32)
            .min(avail_h / PLAYFIELD_H_OSU as f32)
            .max(0.0);
        let bw = PLAYFIELD_W_OSU as f32 * scale;
        let bh = PLAYFIELD_H_OSU as f32 * scale;
        Self {
            scale,
            origin: [(logical.0 - bw) * 0.5, (logical.1 - bh) * 0.5],
        }
    }

    /// Logical px per osu!px (degenerate outputs fit at scale 0 — the
    /// view degrades to invisible quads, never a panic, I-08).
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Top-left of the letterboxed box, logical px.
    pub fn origin(&self) -> [f32; 2] {
        self.origin
    }

    /// An osu!px point (0..512 × 0..384, but any value converts — the
    /// cursor may leave the box) to logical px.
    pub fn to_logical(&self, x: f64, y: f64) -> [f32; 2] {
        [
            self.origin[0] + x as f32 * self.scale,
            self.origin[1] + y as f32 * self.scale,
        ]
    }

    /// An osu!px length (radii, offsets) to logical px.
    pub fn osu_len(&self, osu: f64) -> f32 {
        osu as f32 * self.scale
    }
}

/// Size-independent snapshot of the scene colors (one per target
/// format) plus the map's approach timing; the per-frame geometry comes
/// from the [`GameplayCore`] snapshot.
#[derive(Debug, Clone)]
pub struct GameplayScene {
    preempt: f64,
    fade: f64,
    circle_fill: [f32; 4],
    judgement_ring: [f32; 4],
    approach_ring: [f32; 4],
    cursor_disc: [f32; 4],
    cursor_ring: [f32; 4],
    /// Rev B point 10 feedback rings: one per judgement kind, in that
    /// judgement's colour (the miss ring in hit_miss).
    fb_300: [f32; 4],
    fb_100: [f32; 4],
    fb_50: [f32; 4],
    fb_miss: [f32; 4],
}

impl GameplayScene {
    /// Bake colors for one target format (`srgb_target` — see
    /// [`crate::render::color_for_format`]) and approach timing from the
    /// map's ApproachRate (§7.2 via [`preempt_ms`]/[`fade_in_ms`]).
    pub fn new(approach_rate: f64, pal: &Palette, srgb_target: bool) -> Self {
        let at = |mut c: Color, alpha: f32| {
            c.a = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
            color_for_format(c, srgb_target)
        };
        Self {
            preempt: preempt_ms(approach_rate),
            fade: fade_in_ms(approach_rate),
            circle_fill: at(pal.hit_300, CIRCLE_FILL_ALPHA),
            judgement_ring: at(pal.text, JUDGEMENT_RING_ALPHA),
            approach_ring: at(pal.accent, APPROACH_RING_ALPHA),
            cursor_disc: at(pal.accent, 0.90),
            cursor_ring: at(pal.text, 0.80),
            fb_300: at(pal.hit_300, FEEDBACK_ALPHA),
            fb_100: at(pal.hit_100, FEEDBACK_ALPHA),
            fb_50: at(pal.hit_50, FEEDBACK_ALPHA),
            fb_miss: at(pal.hit_miss, FEEDBACK_ALPHA),
        }
    }

    /// The frame's quads in logical px, painter-ordered (bottom to top):
    /// judgement feedback rings first, then pending notes — LATER notes
    /// first, so the EARLIEST pending note paints LAST (on top) wherever
    /// circles overlap (the draw order the reviewer ruled on) — then the
    /// cursor on top of everything. Within one note: fill disc, judgement
    /// ring, approach ring (the approach ring on top of the judgement
    /// ring).
    ///
    /// A pending note draws while `judgement.is_none()` (the caller's
    /// `advance()` pops missed notes at their deadlines) and STRICTLY
    /// past its appearance (`t > time − preempt`); §7.2 fade: alpha
    /// ramps over `fade_in_ms` from the appearance instant. The approach
    /// ring shrinks `APPROACH_START_FRAC → 1` note-radii over the
    /// preempt and clamps at 1 past the hit time.
    ///
    /// Judgement feedback (rev B point 10), driven by SONG time over
    /// [`JudgementEvent`]s: a hit ring's outer edge expands from the
    /// note radius to [`HIT_RING_END_FRAC`] note-radii at constant
    /// thickness, fading to zero alpha over [`FEEDBACK_MS`], in the
    /// judgement's colour; a miss ring shrinks uniformly (outer edge
    /// and thickness) from the note radius to nothing, in hit_miss.
    /// Non-finite `time_ms` draws the cursor only (I-08: the view never
    /// panics, whatever the clock produced).
    pub fn quads(&self, core: &GameplayCore, pf: &Playfield, time_ms: f64) -> Vec<Quad> {
        let r = pf.osu_len(core.radius_osupx());
        let thickness = RING_THICKNESS_FRAC * r;
        let mut out = Vec::new();

        if time_ms.is_finite() {
            // judgement feedback, under everything the player still
            // needs to read
            for ev in core.judgement_events() {
                let age = time_ms - ev.at_ms;
                // the `contains` form, not `< lo || >= hi`: clippy's
                // manual_range_contains (rustc 1.97, round-3 point 3)
                if !(0.0..FEEDBACK_MS).contains(&age) {
                    continue; // not judged yet (non-monotonic clock) / gone
                }
                let u = (age / FEEDBACK_MS) as f32; // 0..1
                let c = pf.to_logical(ev.x, ev.y);
                let (outer, t, color) = match ev.judgement {
                    Judgement::Miss => {
                        // shrinks uniformly onto the note's centre
                        (r * (1.0 - u), thickness * (1.0 - u), self.fb_miss)
                    }
                    Judgement::Hit300 => (
                        r * (1.0 + (HIT_RING_END_FRAC - 1.0) * u),
                        thickness,
                        self.fb_300,
                    ),
                    Judgement::Hit100 => (
                        r * (1.0 + (HIT_RING_END_FRAC - 1.0) * u),
                        thickness,
                        self.fb_100,
                    ),
                    Judgement::Hit50 => (
                        r * (1.0 + (HIT_RING_END_FRAC - 1.0) * u),
                        thickness,
                        self.fb_50,
                    ),
                };
                out.push(Quad::ring(
                    c,
                    outer - t * 0.5,
                    t,
                    AA_PX,
                    faded(color, 1.0 - u),
                ));
            }

            // pending notes, later notes first → the earliest on top
            let mut pending: Vec<&crate::game::CircleNote> = core
                .notes()
                .iter()
                .filter(|n| n.judgement.is_none())
                .collect();
            pending.reverse();
            for note in pending {
                let appear = note.time_ms - self.preempt;
                let age = time_ms - appear;
                if age <= 0.0 {
                    continue; // not on screen yet (alpha 0 at the boundary)
                }
                let fade = (age / self.fade).clamp(0.0, 1.0) as f32;
                let c = pf.to_logical(note.x, note.y);

                // fill disc
                out.push(Quad::disc(c, r, AA_PX, faded(self.circle_fill, fade)));

                // judgement ring — the border of the hit circle. Its
                // OUTER edge sits exactly at the note radius: the
                // position gate the core's tap check enforces.
                out.push(Quad::ring(
                    c,
                    r - thickness * 0.5,
                    thickness,
                    AA_PX,
                    faded(self.judgement_ring, fade),
                ));

                // approach ring, shrinking onto the judgement ring: its
                // OUTER edge walks `3R → R` over the preempt (classic
                // osu approach circle — at k = 1 it exactly overlays the
                // judgement ring), clamped at 1× past the hit time
                let k = (1.0
                    + f64::from(APPROACH_START_FRAC - 1.0) * (note.time_ms - time_ms)
                        / self.preempt)
                    .clamp(1.0, f64::from(APPROACH_START_FRAC));
                out.push(Quad::ring(
                    c,
                    r * k as f32 - thickness * 0.5,
                    thickness,
                    AA_PX,
                    faded(self.approach_ring, fade),
                ));
            }
        }

        // cursor: disc + ring, on top
        let (cx, cy) = core.cursor();
        let c = pf.to_logical(cx, cy);
        out.push(Quad::disc(c, r * CURSOR_DISC_FRAC, AA_PX, self.cursor_disc));
        out.push(Quad::ring(
            c,
            r * CURSOR_RING_FRAC,
            r * CURSOR_RING_THICKNESS_FRAC,
            AA_PX,
            self.cursor_ring,
        ));
        out
    }
}

/// Multiply a baked color's alpha by a 0..1 factor (the per-note fade).
fn faded(mut c: [f32; 4], factor: f32) -> [f32; 4] {
    c[3] *= factor;
    c
}

/// Worst-case quad count of ONE gameplay frame — the MAX_INSTANCES
/// budget statement (pipeline.rs): `3·V + F + 2` scene quads for `V`
/// visible pending circles and `F` live feedback rings, plus
/// [`HUD_WORST_CASE_QUADS`] from `render::ui`. `V` is bounded by the
/// visible-pending window `[t − preempt, t + w50]` (half-open on the
/// right — a note at exactly its appearance instant is still alpha-0)
/// divided by the map's note spacing: at the widest (AR0 preempt 1800 +
/// OD0 w50 200 = 2000 ms) and a 20 notes/s stream (50 ms spacing) that
/// is 40 circles; `F` is bounded by the 300 ms feedback window at the
/// same density → 6 rings. Worst case: `3·40 + 6 + 2 + 47 = 175`
/// quads (round 3: the pip rows dropped their partial overlays — two
/// rows × 10 slots), 8192/175 ≈ 46.8× under the cap. Same-time note
/// stacks (unbounded in principle) hit the pipeline's existing
/// warn-once truncation instead (I-08).
pub fn worst_case_quads(visible_notes: usize, feedback_events: usize) -> usize {
    3 * visible_notes + feedback_events + 2 + HUD_WORST_CASE_QUADS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::beatmap::parse_osu;
    use crate::beatmap::timeline::Timeline;
    use crate::config::theme::midnight;
    use crate::game::Tap;
    use crate::render::pipeline::{KIND_DISC, KIND_RING, MAX_INSTANCES};
    use crate::render::ui::Hud;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    /// Baked alphas round-trip through u8 (`Color::to_rgba_srgb`):
    /// the byte the bake writes is `round(alpha·255)`.
    fn baked_alpha(a: f32) -> f32 {
        (a * 255.0).round() / 255.0
    }

    /// Synthetic circles-only map via the parser (the only `Beatmap`
    /// constructor), invented metadata only (I-03). Default scaffold:
    /// HP5/CS4/OD8/AR10 (windows 32/76/120, radius 36.48, preempt
    /// 450 / fade 300).
    fn core_with(od: &str, objects: &str) -> GameplayCore {
        let map = parse_osu(&format!(
            "osu file format v14\n\
             \n\
             [General]\n\
             AudioFilename: test.mp3\n\
             Mode: 0\n\
             \n\
             [Metadata]\n\
             Version: Synthetic\n\
             \n\
             [Difficulty]\n\
             HPDrainRate: 5\n\
             CircleSize: 4\n\
             OverallDifficulty: {od}\n\
             ApproachRate: 10\n\
             SliderMultiplier: 1.0\n\
             SliderTickRate: 1\n\
             \n\
             [TimingPoints]\n\
             0,500,4,2,0,60,1,0\n\
             \n\
             [HitObjects]\n\
             {objects}\n"
        ))
        .unwrap();
        let timeline = Timeline::build(&map).unwrap();
        GameplayCore::new(&map, &timeline)
    }

    fn core(objects: &str) -> GameplayCore {
        core_with("8", objects)
    }

    /// The SIXTEEN-circle pin map (round 3, grown for combo 7): the
    /// early run A@1000 (120,140), B@1150 (300,200), C@1300 (420,260),
    /// D@1450 (250,300), E@1600 (480,150), F@1800 (160,240), the idle
    /// miss M@1900 (460,60), the seven-note burst b1..b7 = @1912
    /// (200,100), @1972 (400,180), @2032 (300,280), @2092 (120,220),
    /// @2152 (250,150), @2202 (380,320), @2222 (450,200), and the
    /// pending pair P@2300 (350,80), Q@2450 (365,92) — P and Q overlap
    /// (19.2 osu!px apart, 2R = 73), the burst carries the combo-7
    /// pins, and F/M carry the fresh-miss rings at t=2250.
    fn pin_core() -> GameplayCore {
        core(
            "120,140,1000,1,0\n\
              300,200,1150,1,0\n\
              420,260,1300,1,0\n\
              250,300,1450,1,0\n\
              480,150,1600,1,0\n\
              160,240,1800,1,0\n\
              460,60,1900,1,0\n\
              200,100,1912,1,0\n\
              400,180,1972,1,0\n\
              300,280,2032,1,0\n\
              120,220,2092,1,0\n\
              250,150,2152,1,0\n\
              380,320,2202,1,0\n\
              450,200,2222,1,0\n\
              350,80,2300,1,0\n\
              365,92,2450,1,0",
        )
    }

    fn scene() -> GameplayScene {
        GameplayScene::new(10.0, &midnight(), false)
    }

    /// HAND-COMPUTED letterbox pins (§6 margin 5% per side):
    /// 1920×1080 → avail 1728×972, scale min(3.375, 2.53125) = 2.53125,
    /// box 1296×972, origin (312, 54); 1280×1024 → avail 1152×921.6,
    /// scale 2.25, box 1152×864, origin (64, 80).
    #[test]
    fn playfield_letterbox_pins() {
        let pf = Playfield::fit((1920.0, 1080.0));
        assert!(close(pf.scale(), 2.53125));
        assert_eq!(pf.origin(), [312.0, 54.0]);
        // playfield centre → screen centre
        assert_eq!(pf.to_logical(256.0, 192.0), [960.0, 540.0]);
        assert!(close(pf.osu_len(36.48), 92.34));

        let pf = Playfield::fit((1280.0, 1024.0));
        assert!(close(pf.scale(), 2.25));
        assert_eq!(pf.origin(), [64.0, 80.0]);
        assert_eq!(pf.to_logical(512.0, 384.0), [1216.0, 944.0]);

        // degenerate output: scale 0, invisible quads, no panic (I-08)
        let pf = Playfield::fit((0.0, 0.0));
        assert_eq!(pf.scale(), 0.0);
        assert_eq!(pf.to_logical(256.0, 192.0), [0.0, 0.0]);
    }

    /// HAND-COMPUTED note geometry on the 1920×1080 playfield (scale
    /// 2.53125, radius 36.48 osu!px → 92.34 logical px; ring thickness
    /// 0.125×92.34 = 11.5425). At t=900 the visible pending notes are
    /// A, B, C — drawn LATER-FIRST (C's quads at 0..2, B's at 3..5,
    /// A's at 6..8), then the cursor. A@1000 at (120,140) → centre
    /// (615.75, 408.375); at t=900 A's approach factor is
    /// 1 + 2·(1000−900)/450 = 1.4444 → mid 133.38.
    #[test]
    fn note_geometry_pins() {
        let s = scene();
        let c = pin_core();
        let pf = Playfield::fit((1920.0, 1080.0));
        let q = s.quads(&c, &pf, 900.0);

        // three visible notes × 3 quads + cursor (2) — see the next
        // test for the visibility reasoning
        assert_eq!(q.len(), 11, "A, B, C × 3 + cursor");

        // A's disc is drawn LAST among the notes (earliest on top)
        let disc = &q[6];
        assert_eq!(disc.shape[0], KIND_DISC);
        assert!(close(disc.pos[0], 615.75 - 92.34));
        assert!(close(disc.pos[1], 408.375 - 92.34));
        assert!(close(disc.size[0], 2.0 * 92.34));
        // A is fully faded in: fill alpha is the baked CIRCLE_FILL_ALPHA
        assert!(close(disc.color[3], baked_alpha(CIRCLE_FILL_ALPHA)));

        // A's judgement ring: mid 92.34 − 11.5425/2 = 86.56875, box
        // spans ± (86.56875 + 11.5425/2) = ±92.34 — the OUTER edge is
        // exactly the note radius (the position gate)
        let jring = &q[7];
        assert_eq!(jring.shape[0], KIND_RING);
        assert!(close(jring.pos[0], 615.75 - 92.34));
        assert!(close(jring.size[0], 2.0 * 92.34));
        let f = (92.34 - 11.5425) / 92.34;
        assert!(close(jring.shape[1], f), "inner fraction {f}");
        assert!(close(jring.color[3], baked_alpha(JUDGEMENT_RING_ALPHA)));

        // A's approach ring at t=900: outer edge 92.34 × 1.44444 = 133.38
        // (the box spans ±outer; mid is one half-thickness inside)
        let aring = &q[8];
        assert_eq!(aring.shape[0], KIND_RING);
        assert!(close(aring.pos[0], 615.75 - 133.38));
        assert!(close(aring.size[0], 2.0 * 133.38));
        assert!(close(aring.color[3], baked_alpha(APPROACH_RING_ALPHA)));

        // B@1150 (drawn second): appear 700, age 200 of fade 300 →
        // alpha 2/3
        assert!(close(
            q[3].color[3],
            baked_alpha(CIRCLE_FILL_ALPHA) * 2.0 / 3.0
        ));
        // C@1300 (drawn first): appear 850, age 50 → alpha 1/6
        assert!(close(q[0].color[3], baked_alpha(CIRCLE_FILL_ALPHA) / 6.0));

        // cursor: disc r = 0.25×92.34 = 23.085, ring mid 46.17
        let (cdisc, cring) = (&q[9], &q[10]);
        assert_eq!(cdisc.shape[0], KIND_DISC);
        assert!(close(cdisc.size[0], 2.0 * 92.34 * 0.25));
        assert_eq!(cring.shape[0], KIND_RING);
        assert!(close(cring.size[0], 2.0 * 92.34 * 0.5 + 92.34 * 0.06));
    }

    /// Visibility and painter order: only pending notes past their
    /// appearance draw; LATER notes paint first, the EARLIEST pending
    /// note LAST (on top) — the draw order the reviewer ruled on.
    /// Judged notes (hit or miss) leave only the transient feedback
    /// ring; non-finite time draws the cursor only.
    #[test]
    fn visibility_order_and_fade_pins() {
        let s = scene();
        let c = pin_core();
        let pf = Playfield::fit((1920.0, 1080.0));

        // t=900: C, B, A visible (drawn in that order), each disc first
        let q = s.quads(&c, &pf, 900.0);
        assert_eq!(q.len(), 3 * 3 + 2);
        assert_eq!(q[0].shape[0], KIND_DISC, "per-note order disc first");

        // judge A (Hit300), then advance past B's and C's deadlines —
        // A's feedback ring expires (age 450 ≥ 300) while B and C pop
        // and leave FRESH miss rings (age 29). At t=1450 the pending,
        // on-screen notes are D (appear 1000, opaque), E@1600 (appear
        // 1150, age 300 → opaque) and F@1800 (appear 1350, age 100 →
        // alpha 1/3); M@1900 hits its appearance instant EXACTLY at
        // t=1450 (alpha-0, the half-open window — not drawn), and the
        // burst notes appear from 1462 on. The miss
        // rings paint first (bottom), then F, E, D, cursor.
        let mut driven = pin_core();
        driven.tap(Tap {
            at_ms: 1000.0,
            pos: Some((120.0, 140.0)),
        });
        driven.advance(1421.0); // strictly past B's and C's deadlines
        let q = s.quads(&driven, &pf, 1450.0);
        // B and C both missed at 1421 → two fresh miss rings, then the
        // notes F, E, D, then the cursor
        assert_eq!(q.len(), 2 + 3 * 3 + 2);
        assert_eq!(q[0].shape[0], KIND_RING, "B's fresh miss ring");
        assert_eq!(q[0].color[0..3], s.fb_miss[0..3]);
        assert_eq!(q[1].shape[0], KIND_RING, "C's fresh miss ring");
        // F's fill paints first among notes: alpha (1450−1350)/300 = 1/3
        assert!(close(q[2].color[3], baked_alpha(CIRCLE_FILL_ALPHA) / 3.0));
        // D's disc paints last: centre x = 312 + 250×2.53125 = 944.8125
        assert!(close(q[8].pos[0] + 92.34, 944.8125));

        // non-finite time: cursor only (no feedback rings either)
        let q = s.quads(&c, &pf, f64::NAN);
        assert_eq!(q.len(), 2);
        assert_eq!(q[0].shape[0], KIND_DISC);

        // approach ring clamps at 1× past the hit time: the untouched
        // core (nothing judged — every note still pending) shows
        // ELEVEN visible notes at t=1700 (A..F, M, and the burst's
        // b1..b4 — b5 appears at 1702, not yet), painted latest-first:
        // b4, b3, b2, b1, M, F, E, D, C, B, A, then the cursor.
        // D@1450 (still pending, inside its w50 window — no advance
        // has fired) has its approach ring fully shrunk; quads 21/22/23.
        let q = s.quads(&c, &pf, 1700.0);
        assert_eq!(q.len(), 11 * 3 + 2);
        let d_aring = &q[23]; // D: fill 21, judgement ring 22, approach 23
        assert!(
            close(d_aring.size[0], 2.0 * 92.34),
            "shrunk onto the border"
        );
        // and its box equals the judgement ring's box
        let d_jring = &q[13];
        assert_eq!(d_aring.size, d_jring.size);
    }

    /// Judgement feedback (rev B point 10), driven by SONG time over
    /// the core's judgement-event log: a hit ring EXPANDS from the
    /// note radius to HIT_RING_END_FRAC×R at constant thickness,
    /// fading in the judgement's colour; a miss ring SHRINKS uniformly
    /// in hit_miss. HAND-COMPUTED on 1920×1080 (R = 92.34,
    /// thickness 11.5425): X's Hit300 at 1000 → at t=1050 (u = 1/6)
    /// outer edge 92.34·7/6 = 107.73, alpha 5/6 of the baked
    /// FEEDBACK_ALPHA; gone by age 300.
    #[test]
    fn judgement_feedback_rings_pin() {
        let s = scene();
        let pf = Playfield::fit((1920.0, 1080.0));

        let mut c = core("100,100,1000,1,0\n200,100,1300,1,0\n300,100,1600,1,0");
        let hit = c.tap(Tap {
            at_ms: 1000.0,
            pos: Some((100.0, 100.0)),
        });
        assert!(hit.is_some()); // X: Hit300 at Δ0

        // t=1050: X's 300 ring (u = 50/300 = 1/6) under Y's pending
        // note (Y@1300 appear 850, age 200)
        let q = s.quads(&c, &pf, 1050.0);
        assert_eq!(q.len(), 1 + 3 + 2, "one ring + one note + cursor");
        let ring = &q[0];
        assert_eq!(ring.shape[0], KIND_RING);
        assert!(
            close(ring.pos[0], 565.125 - 107.73),
            "centre (565.125, 307.125)"
        );
        assert!(close(ring.size[0], 2.0 * 107.73));
        assert_eq!(ring.color[0..3], s.fb_300[0..3], "the judgement colour");
        assert!(close(
            ring.color[3],
            baked_alpha(FEEDBACK_ALPHA) * 5.0 / 6.0
        ));
        // constant thickness: inner fraction matches the judgement
        // ring's at every u (outer and mid shrink/grow together)
        assert!(close(ring.shape[1], (107.73 - 11.5425) / 107.73));

        // Y's turn: a tap at exactly +w100 (1376 = 1300 + 76) is a
        // Hit100 (Q-A inclusivity) — the 100-coloured ring, at t=1401
        // (u = 25/300 = 1/12) outer edge 92.34·13/12 = 100.0375 under
        // Z's pending note
        assert!(
            c.tap(Tap {
                at_ms: 1376.0,
                pos: Some((200.0, 100.0))
            })
            .is_some()
        );
        let q = s.quads(&c, &pf, 1401.0);
        assert_eq!(q.len(), 1 + 3 + 2);
        let ring = &q[0];
        assert_eq!(ring.color[0..3], s.fb_100[0..3], "the 100 colour");
        assert!(close(ring.size[0], 2.0 * 92.34 * 13.0 / 12.0));
        assert!(close(
            ring.color[3],
            baked_alpha(FEEDBACK_ALPHA) * 11.0 / 12.0
        ));

        // the miss ring: advance strictly past Z's deadline (1600+120)
        // fires the miss at 1721; at t=1751 (u = 0.1) it has shrunk to
        // 0.9× on both axes and faded to 0.9 of the baked alpha
        c.advance(1721.0);
        let q = s.quads(&c, &pf, 1751.0);
        assert_eq!(q.len(), 1 + 2, "one ring + cursor");
        let ring = &q[0];
        assert_eq!(ring.shape[0], KIND_RING);
        assert!(close(ring.size[0], 2.0 * 92.34 * 0.9), "0.9× outer edge");
        assert_eq!(ring.color[0..3], s.fb_miss[0..3], "misses wear hit_miss");
        assert!(close(ring.color[3], baked_alpha(FEEDBACK_ALPHA) * 0.9));
        // uniform shrink: the thickness scaled too (inner fraction
        // keeps the judgement ring's 0.875)
        let f = (92.34 - 11.5425) / 92.34;
        assert!(close(ring.shape[1], f), "same inner fraction, thinner ring");

        // and 300 ms after the miss it is gone entirely
        let q = s.quads(&c, &pf, 2021.0);
        assert_eq!(q.len(), 2, "cursor only");
    }

    /// The draw order pin (the reviewer's point 3): with two
    /// overlapping pending notes, the EARLIER note paints LATER (on
    /// top); feedback rings paint below every pending note; the cursor
    /// paints above everything.
    #[test]
    fn draw_order_earliest_pending_note_on_top() {
        let s = scene();
        let pf = Playfield::fit((1920.0, 1080.0));
        let mut c = core("100,100,1000,1,0\n120,120,1100,1,0"); // 28.3 osu!px apart
        c.set_cursor(256.0, 192.0);

        // t=900: both notes visible (appear 550 / 650); later note
        // L2@1100 paints first, earlier L1@1000 paints last
        let q = s.quads(&c, &pf, 900.0);
        assert_eq!(q.len(), 3 * 2 + 2);
        let at = |quad: &Quad| {
            (
                quad.pos[0] + quad.size[0] * 0.5,
                quad.pos[1] + quad.size[1] * 0.5,
            )
        };
        // L1 centre (565.125, 307.125), L2 centre (615.75, 357.75)
        let discs: Vec<usize> = (0..6).filter(|&i| q[i].shape[0] == KIND_DISC).collect();
        let l1 = (0..6).find(|&i| close(at(&q[i]).0, 565.125) && close(at(&q[i]).1, 307.125));
        let l2 = (0..6).find(|&i| close(at(&q[i]).0, 615.75) && close(at(&q[i]).1, 357.75));
        let (l1, l2) = (l1.unwrap(), l2.unwrap());
        assert!(l1 > l2, "earlier note on top (painted later)");
        assert!(l2 < l1, "later note painted first");
        assert_eq!(discs.len(), 2);
        // the cursor paints above both notes
        let cursor = &q[6];
        assert!(close(at(cursor).0, 960.0));
        assert!(l1 < 6 && l2 < 6);

        // with a fresh judgement ring in the frame (tap L1 at 1000),
        // it paints BELOW the pending note: feedback 0, note 3..5,
        // cursor 6/7
        c.tap(Tap {
            at_ms: 1000.0,
            pos: Some((100.0, 100.0)),
        });
        let q = s.quads(&c, &pf, 1000.0);
        assert_eq!(q.len(), 1 + 3 + 2);
        assert_eq!(q[0].shape[0], KIND_RING, "feedback first (bottom)");
        assert!(close(at(&q[3]).0, 615.75), "the pending note above it");
    }

    /// MAX_INSTANCES worst case (the budget statement, see
    /// [`worst_case_quads`]): 40 circles at 50 ms spacing — the 2000 ms
    /// AR0/OD0 visible-pending window (preempt 1800 + w50 200, half-open)
    /// at 20 notes/s stream density. The frame is 3·40 + 2 = 122 scene
    /// quads + 15 fresh-state HUD = 137; the documented bound adds the
    /// 6-ring feedback window and the HUD's own 47-quad worst (all four
    /// accuracy segments + 16 hit-error ticks + the mean marker + both
    /// pip rows, ten slots each — round 3 dropped the partial overlays)
    /// → `3·40 + 6 + 2 + 47 = 175`, 8192/175 ≈ 46.8× under the cap.
    #[test]
    fn worst_case_frame_stays_under_max_instances() {
        let objects: String = (0..40)
            .map(|k| format!("{},256,{},1,0\n", 100 + k * 4, 2600 + k * 50))
            .collect();
        let mut c = core_with("0", &objects); // OD0: w50 = 200 → 2000 ms window
        let s = GameplayScene::new(0.0, &midnight(), false); // AR0: preempt 1800
        let pf = Playfield::fit((1920.0, 1080.0));
        c.advance(2800.0); // no deadlines passed: everything stays pending
        let scene_quads = s.quads(&c, &pf, 2800.0);
        assert_eq!(scene_quads.len(), 3 * 40 + 2);

        let hud = Hud::new(&midnight(), false);
        let hud_quads = hud.quads(c.score(), c.notes().len(), c.windows().hit50, &pf);
        assert_eq!(hud_quads.len(), 15, "fresh state: empty bars, hollow pips");
        assert_eq!(scene_quads.len() + hud_quads.len(), 137);

        let bound = worst_case_quads(40, 6);
        assert_eq!(bound, 175);
        assert!(bound <= MAX_INSTANCES, "the worst-case frame must fit");
        assert!(
            MAX_INSTANCES / bound >= 46,
            "the documented ≈46.8× headroom (integer floor 46)"
        );
    }

    /// The pin frames (Δ-AM): a synthetic mid-play state rendered as the
    /// two headless stills the reviewer looks at. Geometry is pinned by
    /// the unit tests above; this renders the REAL frame through the
    /// production pipeline (gradient + quads) and writes PNGs to the
    /// system temp dir. Skips with a printed NOTE when no GPU adapter
    /// exists in the running environment.
    ///
    /// Frame 1 (t=900, fresh): three approaching circles at three fade
    /// stages, full HP, empty bars, hollow pips (one row — combo 0).
    ///
    /// Frame 2 (t=2250, mid-play) carries everything the rounds
    /// demand: a FRESH 300 (b7's ring, age 28 — b5's at 92, b6's at
    /// 60), a FRESH miss (F and M's shrinking rings, age 220 — combo 7
    /// and a fresh miss compress eight judgements into the 300 ms
    /// feedback window; the ruling chose combo 7), TWO OVERLAPPING
    /// notes (P and Q, 19.2 osu!px apart), hit errors on the bar (ten
    /// ticks + the mean marker), and COMBO 7 (the round-3 ruling:
    /// seven filled unit pips then three hollow, no partial pip, no
    /// second row). The tap order arithmetic is pinned in the asserts:
    /// counts (5,3,2,4), combo 7, HP 0.8547, score 2524, mean error
    /// 35.8 over ten hits.
    #[test]
    fn pin_frames_render_headless_pngs() {
        let mut c1 = pin_core();
        c1.set_cursor(256.0, 192.0);

        // the midplay drive (see judgement_events in game::session):
        // A 300 (Δ0), B 100 (Δ60), D 300 (Δ0 — C missing inside the
        // same advance: 150 > 120), an idle advance at 1730 (E's
        // deadline passed — its miss ring is long gone by t=2250),
        // then the seven-hit burst b1..b7 = 50 (Δ118), 50 (Δ90), 100
        // (Δ62), 100 (Δ34), 300 (Δ6), 300 (Δ−12), 300 (Δ0) with F and
        // M missing inside b1's advance (230 / 130 past their
        // deadlines). HP: 1.0 → (A) 1.0 → (B) 1.0 → (C miss −0.10,
        // drain 240 ms −0.006) 0.894 → +0.05 → (E miss at 1730: drain
        // 280 ms −0.007) 0.837 → (b1's advance: drain 300 ms −0.0075,
        // F+M miss −0.20) 0.6295 → +0.01 (b1) 0.6395 → (b2) drain 32
        // ms −0.0008 +0.01 → (b3) −0.0008 +0.03 → (b4) −0.0008 +0.03
        // → (b5) −0.0008 +0.05 → (b6) −0.0008 +0.05 → (b7) −0.0008
        // +0.05 → 0.8547. Score: 300 + 100 + 300 + 50 + 50 + 100·1.16
        // + 100·1.32 + 300·1.48 + 300·1.64 + 300·1.8 = 2524 (M = 4,
        // C = combo_before − 1).
        let mut c2 = pin_core();
        for &(at, x, y) in &[
            (1000.0, 120.0, 140.0), // A: Δ0 → Hit300
            (1210.0, 300.0, 200.0), // B: Δ60 → Hit100
            (1450.0, 250.0, 300.0), // D: Δ0 → Hit300 (C misses inside)
        ] {
            assert!(
                c2.tap(Tap {
                    at_ms: at,
                    pos: Some((x, y))
                })
                .is_some()
            );
        }
        assert_eq!(c2.advance(1730.0), 1); // E's deadline (130 > 120) fires
        for &(at, x, y) in &[
            (2030.0, 200.0, 100.0), // b1: Δ118 → Hit50 (F+M miss inside)
            (2062.0, 400.0, 180.0), // b2: Δ90 → Hit50
            (2094.0, 300.0, 280.0), // b3: Δ62 → Hit100
            (2126.0, 120.0, 220.0), // b4: Δ34 → Hit100
            (2158.0, 250.0, 150.0), // b5: Δ6 → Hit300
            (2190.0, 380.0, 320.0), // b6: Δ−12 → Hit300
            (2222.0, 450.0, 200.0), // b7: Δ0 → Hit300
        ] {
            assert!(
                c2.tap(Tap {
                    at_ms: at,
                    pos: Some((x, y))
                })
                .is_some()
            );
        }
        c2.set_cursor(450.0, 200.0); // resting on b7, the fresh 300
        assert_eq!(c2.score().counts(), (5, 3, 2, 4));
        assert_eq!(c2.score().combo(), 7);
        assert!((c2.score().hp() - 0.8547).abs() < 1e-9);
        assert!((c2.score().score() - 2524.0).abs() < 1e-6);
        assert_eq!(c2.score().hit_errors().len(), 10);
        assert_eq!(c2.judgement_events().len(), 14);
        assert!((c2.score().mean_signed_error().unwrap() - 35.8).abs() < 1e-9);

        let logical = (1920.0, 1080.0);
        let pf = Playfield::fit(logical);
        let pal = midnight();
        let scene = GameplayScene::new(10.0, &pal, true);
        let hud = Hud::new(&pal, true);
        let w50 = c2.windows().hit50;

        let frame = |core: &GameplayCore, t: f64| {
            let mut quads = scene.quads(core, &pf, t);
            quads.extend(hud.quads(core.score(), core.notes().len(), w50, &pf));
            quads
        };

        // counts double as cross-module pins: 26 = 11 scene + 15 HUD
        // (empty accuracy/score/hit-error: backgrounds only, one row
        // of hollow pips) and 48 = 17 scene (9 feedback rings — b7's
        // fresh 300, b5/b6's 300s, b3/b4's 100s, b1/b2's 50s, and F/M's
        // miss rings — plus 2 overlapping notes × 3 and the cursor) +
        // 31 HUD (4 accuracy segments, 10 hit-error ticks + the mean
        // marker, the score fill, and combo 7's single pip row: seven
        // filled + three hollow)
        assert_eq!(frame(&c1, 900.0).len(), 26);
        assert_eq!(frame(&c2, 2250.0).len(), 48);

        write_pin_frame("approach", logical, &frame(&c1, 900.0));
        write_pin_frame("midplay", logical, &frame(&c2, 2250.0));
    }

    /// Render one still frame offscreen exactly the way
    /// `render::headless` does for the CLI (same format, same
    /// gradient-then-quads composition) and write it as a PNG next to
    /// the other test I/O (I-07: the system temp dir; test-only I/O,
    /// the `beatmap::golden` precedent).
    fn write_pin_frame(label: &str, logical: (f32, f32), quads: &[Quad]) {
        use std::fs::File;
        use std::io::BufWriter;
        use std::path::PathBuf;
        use std::sync::mpsc;

        use crate::render::{FrameParams, Renderer, accent_for_frame, corners_for_frame};

        const HEADLESS_TIME_MS: f64 = 1234.0;
        let path: PathBuf = std::env::temp_dir().join(format!("hyprbeat-gameplay-pin-{label}.png"));

        let gpu = match crate::render::Gpu::new(None) {
            Ok(gpu) => gpu,
            Err(e) => {
                println!(
                    "NOTE (pin frame {label}): no GPU adapter in this environment ({e}) — \
                     the still frame was NOT rendered here; its geometry is pinned by the \
                     unit tests above. Run on a machine with a Vulkan/GLES driver to \
                     produce {}",
                    path.display()
                );
                return;
            }
        };
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let renderer = Renderer::new(&gpu.device, format);
        let bw = logical.0 as u32;
        let bh = logical.1 as u32;
        let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("hyprbeat gameplay pin target"),
            size: wgpu::Extent3d {
                width: bw,
                height: bh,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let frame = FrameParams {
            logical,
            buffer: (bw as f32, bh as f32),
            time_ms: HEADLESS_TIME_MS as f32,
            testcard: false,
            level: 0.0,
            flash: 0.0,
            degraded: false,
            corners: corners_for_frame(HEADLESS_TIME_MS, true),
            accent: accent_for_frame(true),
        };
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("hyprbeat gameplay pin"),
            });
        renderer.render(&gpu.queue, &mut encoder, &view, &frame, quads);

        let bytes_per_row = (bw * 4).next_multiple_of(256);
        let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("hyprbeat gameplay pin staging"),
            size: (bytes_per_row * bh) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(bh),
                },
            },
            wgpu::Extent3d {
                width: bw,
                height: bh,
                depth_or_array_layers: 1,
            },
        );
        gpu.queue.submit([encoder.finish()]);

        let (tx, rx) = mpsc::channel();
        staging
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                let _ = tx.send(result);
            });
        gpu.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("GPU poll");
        rx.recv()
            .expect("mapping callback")
            .expect("buffer mapping");
        let padded = staging.slice(..).get_mapped_range().expect("mapped");
        let mut pixels = Vec::with_capacity((bw * bh * 4) as usize);
        for row in 0..bh {
            let start = (row * bytes_per_row) as usize;
            pixels.extend_from_slice(&padded[start..start + (bw * 4) as usize]);
        }
        drop(padded);
        staging.unmap();

        let file = File::create(&path).unwrap_or_else(|e| panic!("create {}: {e}", path.display()));
        let mut encoder = png::Encoder::new(BufWriter::new(file), bw, bh);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("png header");
        writer.write_image_data(&pixels).expect("png data");
        writer.finish().expect("png finish");

        // light honest assertions: PNG signature, IHDR dims, non-trivial
        // payload (the gradient background alone dwarfs 10 kB)
        let bytes = std::fs::read(&path).expect("written pin frame");
        assert_eq!(
            &bytes[..8],
            &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a],
            "PNG signature"
        );
        let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
        let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
        assert_eq!((w, h), (bw, bh), "IHDR dimensions");
        assert!(bytes.len() > 10_000, "non-trivial frame ({})", bytes.len());
        println!("pin frame written: {}", path.display());
    }
}
