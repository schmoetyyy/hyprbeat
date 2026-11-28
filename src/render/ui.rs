//! HUD stand-ins (Δ-AE, ruling Q-I): HP bar, accuracy-distribution
//! bar, the centred hit-error bar with the mean-signed-error marker
//! (rev B point 10, the round-2 correction to the Δ-AE scope), score
//! fill vs the theoretical max, combo pips in up to two rows (the
//! round-3 user ruling: row 1 units, row 2 tens, both full at 100+,
//! no partial pips) — bars and pips only, exact values land in the
//! exit-summary log (D-35 posture: no text renders in phase 4;
//! cosmic-text is phase 8).
//!
//! Pure and I/O-free (I-09), same design as `render::timeline` and
//! `render::sprites`: [`Hud`] bakes the size-independent colors once
//! per target format, [`Hud::quads`] runs per frame over a
//! [`ScoreState`] snapshot anchored to the fitted [`Playfield`](crate::render::sprites::Playfield)
//! top strip. The bar strip sits INSIDE the playfield box (§6's margin
//! stays empty around the box).
//!
//! Layout constants are TUNABLE (the `render::timeline` precedent,
//! accepted 2026-11-19: judged on the rendered PNG, not re-litigated in
//! review). Sizes are logical (compositor) px.

use crate::config::theme::{Color, Palette};
use crate::game::ScoreState;
use crate::render::color_for_format;
use crate::render::pipeline::Quad;
use crate::render::sprites::Playfield;

/// Horizontal inset of the bar strip from the playfield box edges.
pub const HUD_INSET_PX: f32 = 12.0;
/// Strip top offset below the playfield box's top edge.
pub const HUD_TOP_PX: f32 = 10.0;
/// HP bar height.
pub const HP_BAR_H: f32 = 10.0;
/// Gap between the bars.
pub const BAR_GAP_PX: f32 = 4.0;
/// Accuracy-distribution bar height.
pub const ACC_BAR_H: f32 = 6.0;
/// Hit-error bar height (the markers overshoot it, see below).
pub const HITERR_BAR_H: f32 = 6.0;
/// One hit-error pip's width; the pip is taller than the bar so it
/// reads as a tick mark.
pub const ERR_PIP_W: f32 = 3.0;
/// One hit-error pip's height, centred on the bar (±1 px overshoot).
pub const ERR_PIP_H: f32 = 8.0;
/// The mean-signed-error marker's width.
pub const MEAN_MARKER_W: f32 = 3.0;
/// The mean-signed-error marker's height, centred on the bar (±3 px
/// overshoot — taller than the error pips so it cannot be mistaken
/// for one).
pub const MEAN_MARKER_H: f32 = 12.0;
/// Hit errors drawn on the bar: the NEWEST this many hits (bounded so
/// the worst-case statement stays a constant; tunable — the osu! bar
/// likewise shows only recent history).
pub const HITERR_PIPS: usize = 16;
/// Score-fill bar height.
pub const SCORE_BAR_H: f32 = 6.0;
/// Gap between the score bar and the pip row.
pub const PIP_ROW_GAP_PX: f32 = 8.0;
/// One combo pip's side.
pub const PIP_SIDE_PX: f32 = 8.0;
/// Gap between consecutive pips.
pub const PIP_SPACING_PX: f32 = 6.0;
/// Gap between the two pip rows.
pub const PIP_ROW2_GAP_PX: f32 = 6.0;
/// Pips per row — both rows hold ten slots (the round-3 user ruling:
/// row 1 counts units, row 2 tens).
pub const N_PIPS: usize = 10;
/// The two pip rows' combo base (ten) — also the combo the second
/// (tens) row appears at.
pub const PIP_COMBO_PER: u32 = 10;
/// Alpha of every bar background (panel color — the timeline band's
/// alpha).
pub const BAR_ALPHA: f32 = 0.55;
/// Alpha of the bar fills and accuracy segments.
pub const FILL_ALPHA: f32 = 0.85;
/// Alpha of a filled pip.
pub const PIP_FILLED_ALPHA: f32 = 0.90;
/// Alpha of a hollow pip (text_dim — `panel` is invisible on the dark
/// gradient behind the playfield; round 2's visibility fix).
pub const PIP_HOLLOW_ALPHA: f32 = 0.85;
/// Alpha of the hit-error pips and the mean marker.
pub const HITERR_ALPHA: f32 = 0.90;

/// The HUD's worst-case quad count (the MAX_INSTANCES budget statement,
/// `render::sprites::worst_case_quads`): HP bar 2, accuracy bar 1+4
/// segments, hit-error bar 1+16 ticks+1 mean marker, score bar 2, and
/// up to two pip rows of 10 quads each (round 3: no partial-pip
/// overlays — a slot is filled or hollow, never fractionally filled)
/// — 47 all told.
pub const HUD_WORST_CASE_QUADS: usize = 47;

/// The combo pip rows (the ROUND-3 USER RULING, 2026-11-28): row 1
/// counts UNITS (`combo mod 10` pips — combo 7 shows seven unit pips,
/// bright against the hollow slots, so sub-10 combo reads from the
/// pips alone), row 2 counts TENS (`combo / 10` pips). From combo 100
/// BOTH rows read FULL (ten pips — the display saturates; the exact
/// combo stays the exit summary's number, D-35). NO PARTIAL PIPS: a
/// slot is filled or hollow, never fractionally filled. The tens row
/// is drawn only from combo 10 ("up to two rows").
pub fn combo_pips(combo: u32) -> (usize, usize) {
    if combo >= PIP_COMBO_PER * PIP_COMBO_PER {
        (N_PIPS, N_PIPS)
    } else {
        (
            (combo % PIP_COMBO_PER) as usize,
            (combo / PIP_COMBO_PER) as usize,
        )
    }
}

/// Size-independent snapshot of the HUD colors (one per target format).
#[derive(Debug, Clone)]
pub struct Hud {
    bar_bg: [f32; 4],
    hp_fill: [f32; 4],
    hp_fill_failed: [f32; 4],
    acc_300: [f32; 4],
    acc_100: [f32; 4],
    acc_50: [f32; 4],
    acc_miss: [f32; 4],
    err_pip: [f32; 4],
    mean_marker: [f32; 4],
    score_fill: [f32; 4],
    pip_filled: [f32; 4],
    pip_hollow: [f32; 4],
}

impl Hud {
    /// Bake colors for one target format (`srgb_target` — see
    /// [`crate::render::color_for_format`]).
    pub fn new(pal: &Palette, srgb_target: bool) -> Self {
        let at = |mut c: Color, alpha: f32| {
            c.a = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
            color_for_format(c, srgb_target)
        };
        Self {
            bar_bg: at(pal.panel, BAR_ALPHA),
            hp_fill: at(pal.hit_100, FILL_ALPHA),
            hp_fill_failed: at(pal.hit_miss, FILL_ALPHA),
            acc_300: at(pal.hit_300, FILL_ALPHA),
            acc_100: at(pal.hit_100, FILL_ALPHA),
            acc_50: at(pal.hit_50, FILL_ALPHA),
            acc_miss: at(pal.hit_miss, FILL_ALPHA),
            err_pip: at(pal.text, HITERR_ALPHA),
            mean_marker: at(pal.accent, HITERR_ALPHA),
            score_fill: at(pal.accent, FILL_ALPHA),
            pip_filled: at(pal.text, PIP_FILLED_ALPHA),
            pip_hollow: at(pal.text_dim, PIP_HOLLOW_ALPHA),
        }
    }

    /// The strip's quads in logical px, painter-ordered: HP bar
    /// (background, fill), accuracy-distribution bar (background, then
    /// the n300/n100/n50/nmiss segments proportional to the judged
    /// count), hit-error bar (background, one tick per recent hit
    /// error, the mean-signed-error marker on top), score bar
    /// (background, fill vs the theoretical max), combo pips (up to
    /// two rows). Zero-width fills are skipped rather than drawn
    /// invisible.
    ///
    /// The hit-error bar (rev B point 10): centred — the strip centre
    /// is the zero-error instant, `±w50_ms` maps to the bar's ends; one
    /// tick per hit among the NEWEST [`HITERR_PIPS`] recorded errors,
    /// plus the mean-signed-error marker (over ALL hits, the
    /// exit-summary's calibration figure) in the accent color.
    ///
    /// Combo pips (up to two rows, the round-3 user ruling): row 1
    /// counts UNITS (`combo mod 10` pips), row 2 counts TENS
    /// (`combo / 10` pips) and is drawn only from combo 10; from combo
    /// 100 BOTH rows read full (ten pips — the display saturates).
    /// NO partial pips: a slot is filled or hollow, so combo 1..9
    /// reads as that many bright unit pips against the hollow slots
    /// (the Δ-AE sub-10 rule). The exact combo is an exit-summary
    /// number (D-35).
    pub fn quads(
        &self,
        score: &ScoreState,
        notes_total: usize,
        w50_ms: f64,
        pf: &Playfield,
    ) -> Vec<Quad> {
        let [ox, oy] = pf.origin();
        let w = crate::render::sprites::PLAYFIELD_W_OSU as f32 * pf.scale() - 2.0 * HUD_INSET_PX;
        let x = ox + HUD_INSET_PX;
        let mut y = oy + HUD_TOP_PX;
        let mut out = Vec::with_capacity(HUD_WORST_CASE_QUADS);

        // HP bar
        out.push(Quad::rect([x, y], [w, HP_BAR_H], self.bar_bg));
        let hp = score.hp().clamp(0.0, 1.0);
        if hp > 0.0 {
            let color = if score.failed() {
                self.hp_fill_failed
            } else {
                self.hp_fill
            };
            out.push(Quad::rect([x, y], [w * hp as f32, HP_BAR_H], color));
        }
        y += HP_BAR_H + BAR_GAP_PX;

        // accuracy-distribution bar
        out.push(Quad::rect([x, y], [w, ACC_BAR_H], self.bar_bg));
        let (n300, n100, n50, nmiss) = score.counts();
        let judged = n300 + n100 + n50 + nmiss;
        if judged > 0 {
            let seg_w = |n: u32| w * (f64::from(n) / f64::from(judged)) as f32;
            let mut seg_x = x;
            for (count, color) in [
                (n300, self.acc_300),
                (n100, self.acc_100),
                (n50, self.acc_50),
                (nmiss, self.acc_miss),
            ] {
                let sw = seg_w(count);
                if sw > 0.0 {
                    out.push(Quad::rect([seg_x, y], [sw, ACC_BAR_H], color));
                }
                seg_x += sw;
            }
        }
        y += ACC_BAR_H + BAR_GAP_PX;

        // hit-error bar, centred: 0 error at the strip centre, ±w50 at
        // the ends; ticks at each recent hit error, the mean marker on
        // top (rev B point 10 — the Δ-AE round-2 correction)
        out.push(Quad::rect([x, y], [w, HITERR_BAR_H], self.bar_bg));
        let centre = x + w * 0.5;
        let half = w * 0.5;
        let tick = |err: f64, mw: f32, mh: f32| {
            let f = (err / w50_ms).clamp(-1.0, 1.0) as f32;
            let tx = (centre + f * half - mw * 0.5).clamp(x, x + w - mw);
            let ty = y + (HITERR_BAR_H - mh) * 0.5;
            Quad::rect([tx, ty], [mw, mh], self.err_pip)
        };
        let errors = score.hit_errors();
        let from = errors.len().saturating_sub(HITERR_PIPS);
        for &err in &errors[from..] {
            out.push(tick(err, ERR_PIP_W, ERR_PIP_H));
        }
        if let Some(mean) = score.mean_signed_error() {
            let f = (mean / w50_ms).clamp(-1.0, 1.0) as f32;
            let tx = (centre + f * half - MEAN_MARKER_W * 0.5).clamp(x, x + w - MEAN_MARKER_W);
            let ty = y + (HITERR_BAR_H - MEAN_MARKER_H) * 0.5;
            out.push(Quad::rect(
                [tx, ty],
                [MEAN_MARKER_W, MEAN_MARKER_H],
                self.mean_marker,
            ));
        }
        y += HITERR_BAR_H + BAR_GAP_PX;

        // score fill vs the theoretical max
        out.push(Quad::rect([x, y], [w, SCORE_BAR_H], self.bar_bg));
        let max = theoretical_max_score(notes_total as u32, score.difficulty_multiplier());
        if max > 0.0 {
            let fill = ((score.score() / max).clamp(0.0, 1.0)) as f32;
            if fill > 0.0 {
                out.push(Quad::rect([x, y], [w * fill, SCORE_BAR_H], self.score_fill));
            }
        }
        y += SCORE_BAR_H + PIP_ROW_GAP_PX;

        // combo pips, up to two rows (the round-3 user ruling):
        // row 1 = units (combo mod 10), row 2 = tens (combo / 10)
        // drawn only from combo 10; at combo 100+ both rows are full
        // (combo_pips saturates). No partial pips — a slot is filled
        // or hollow.
        let combo = score.combo();
        let (units, tens) = combo_pips(combo);
        let rows = [(units, 0.0), (tens, PIP_SIDE_PX + PIP_ROW2_GAP_PX)];
        for (row, (filled, dy)) in rows.iter().enumerate() {
            if row != 0 && combo < PIP_COMBO_PER {
                break; // the tens row exists only from combo 10
            }
            let py = y + dy;
            for i in 0..N_PIPS {
                let px = x + i as f32 * (PIP_SIDE_PX + PIP_SPACING_PX);
                let filled_pip = i < *filled;
                out.push(Quad::rect(
                    [px, py],
                    [PIP_SIDE_PX, PIP_SIDE_PX],
                    if filled_pip {
                        self.pip_filled
                    } else {
                        self.pip_hollow
                    },
                ));
            }
        }
        out
    }
}

/// The ScoreV1 theoretical maximum for `n` circles at multiplier `m`
/// (Δ-AE: the score fill's denominator): every hit a 300, so the k-th
/// hit lands at `combo_before = k−1` → `C = k−2` —
/// `300·(n + (m/25)·(n−1)(n−2)/2)`. Degenerate `n ≤ 2` collapses to
/// `300·n` (C stays 0 — the closed form's factors would otherwise go
/// positive-negative-negative).
pub fn theoretical_max_score(n: u32, multiplier: u32) -> f64 {
    let n = f64::from(n);
    // Σ max(k−2, 0), k = 1..=n — 0 for n ≤ 2, (n−1)(n−2)/2 beyond
    let c_sum = if n > 2.0 {
        (n - 1.0) * (n - 2.0) / 2.0
    } else {
        0.0
    };
    300.0 * (n + f64::from(multiplier) / 25.0 * c_sum)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::theme::midnight;
    use crate::game::Judgement;
    use crate::render::sprites::Playfield;

    /// OD8's w50 = 120 ms (the pin map's scale — §7.2: 200 − 10·OD).
    const W50: f64 = 120.0;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    /// The pin-frame mid-play state (see `render::sprites`' pin test,
    /// whose judgement sequence this mirrors EXACTLY — minus the
    /// session drain, which lives in the pin drive's taps): counts
    /// (5,3,2,4) of 14 judged, combo 7 (the round-3 user ruling's pin
    /// combo), M=4, score 2524, HP 0.88, hit errors
    /// (0, 60, 0, 118, 90, 62, 34, 6, −12, 0) — mean 35.8.
    fn pin_score() -> ScoreState {
        let mut s = ScoreState::new(4);
        // the pin drive's judgements, in order: A 300, B 100, C miss,
        // D 300, E/F/M miss (the map's idle misses), then the seven-hit
        // burst b1..b7 = 50, 50, 100, 100, 300, 300, 300
        let judge = |j: Judgement, err: Option<f64>, s: &mut ScoreState| {
            s.apply(j);
            if let Some(e) = err {
                s.record_hit_error(e);
            }
        };
        judge(Judgement::Hit300, Some(0.0), &mut s); // A
        judge(Judgement::Hit100, Some(60.0), &mut s); // B
        s.apply(Judgement::Miss); // C
        judge(Judgement::Hit300, Some(0.0), &mut s); // D
        s.apply(Judgement::Miss); // E
        s.apply(Judgement::Miss); // F
        s.apply(Judgement::Miss); // M
        judge(Judgement::Hit50, Some(118.0), &mut s); // b1
        judge(Judgement::Hit50, Some(90.0), &mut s); // b2
        judge(Judgement::Hit100, Some(62.0), &mut s); // b3
        judge(Judgement::Hit100, Some(34.0), &mut s); // b4
        judge(Judgement::Hit300, Some(6.0), &mut s); // b5
        judge(Judgement::Hit300, Some(-12.0), &mut s); // b6
        judge(Judgement::Hit300, Some(0.0), &mut s); // b7
        s
    }

    /// HAND-COMPUTED strip geometry on the 1920×1080 playfield (origin
    /// (312, 54), scale 2.53125 → strip x = 324, w = 1296 − 24 =
    /// 1272): HP bar at y 64, accuracy at 78, hit-error at 88, score
    /// at 98, the units pip row at 112 (the tens row at 126 exists only
    /// from combo 10 — combo 7 draws ONE row); counts (5,3,2,4) of 14
    /// judged → segments 5/14·3/14·2/14·4/14 of 1272 = 454.29 / 272.57
    /// / 181.71 / 363.43; the score fill is 2524/9840 × 1272 = 326.53
    /// (the 16-note pin map's theoretical max: 300·(16 + 0.16·105) =
    /// 9840). The hit-error bar: centre x 960, ±120 ms over ±636 →
    /// err 0 at 958.5, +60 at 1276.5, +118 at 1583.9, +90 at 1435.5,
    /// +62 at 1287.1, +34 at 1138.7, +6 at 990.3, −12 at 894.9;
    /// the mean 35.8 at 960 + 35.8/120·636 − 1.5 = 1148.24, marker
    /// 3×12. Combo 7 (the round-3 ruling): seven FILLED unit pips
    /// then three hollow — no partial pip, no second row.
    #[test]
    fn hud_strip_geometry_pins() {
        let hud = Hud::new(&midnight(), false);
        let score = pin_score();
        assert_eq!(score.counts(), (5, 3, 2, 4));
        assert_eq!(score.combo(), 7);
        assert!((score.score() - 2524.0).abs() < 1e-9);
        assert!((score.hp() - 0.88).abs() < 1e-9);
        assert!(close(score.mean_signed_error().unwrap() as f32, 35.8));

        let pf = Playfield::fit((1920.0, 1080.0));
        let q = hud.quads(&score, 16, W50, &pf);

        // HP bg + fill, acc bg + 4 segments, hiterr bg + 10 ticks +
        // mean marker, score bg + fill, 10 pips (one row at combo 7)
        assert_eq!(q.len(), 2 + 5 + 12 + 2 + 10, "the pin state");

        // HP bar
        assert!(close(q[0].pos[0], 324.0));
        assert!(close(q[0].pos[1], 64.0));
        assert!(close(q[0].size[0], 1272.0));
        assert!(close(q[0].size[1], HP_BAR_H));
        assert!(close(q[1].size[0], 1272.0 * 0.88), "hp fill width");
        assert_eq!(q[1].color, hud.hp_fill);

        // accuracy bar: y = 64 + 10 + 4 = 78, four segments over 14
        // judged (5 + 3 + 2 + 4)
        assert!(close(q[2].pos[1], 78.0));
        assert!(close(q[3].pos[0], 324.0), "n300 segment starts at x");
        assert!(close(q[3].size[0], 1272.0 * 5.0 / 14.0));
        assert!(close(q[4].pos[0], 324.0 + 1272.0 * 5.0 / 14.0));
        assert!(close(q[4].size[0], 1272.0 * 3.0 / 14.0));
        assert!(close(q[5].pos[0], 324.0 + 1272.0 * 8.0 / 14.0));
        assert!(close(q[6].pos[0], 324.0 + 1272.0 * 10.0 / 14.0));

        // hit-error bar: y = 78 + 6 + 4 = 88, ten ticks (3 wide,
        // centred on the error's x) in recorded order, then the mean
        assert!(close(q[7].pos[1], 88.0));
        assert!(close(q[7].size[0], 1272.0));
        assert!(close(q[8].pos[0], 958.5), "err 0 tick (A)");
        assert!(close(q[8].pos[1], 87.0), "tick ±1 around the bar");
        assert!(close(q[8].size[1], ERR_PIP_H));
        assert!(close(q[9].pos[0], 1276.5), "err +60 tick (B)");
        assert!(close(q[11].pos[0], 1583.9), "err +118 tick (b1)");
        assert!(close(q[12].pos[0], 1435.5), "err +90 tick (b2)");
        assert!(close(q[15].pos[0], 990.3), "err +6 tick (b5)");
        assert!(close(q[16].pos[0], 894.9), "err −12 tick (b6)");
        assert_eq!(q[8].color, hud.err_pip);
        // mean marker: y 85 (±3), accent, on top of the ticks
        assert!(
            close(q[18].pos[0], 960.0 + 35.8 / W50 as f32 * 636.0 - 1.5),
            "mean 35.8 marker"
        );
        assert!(close(q[18].pos[1], 85.0));
        assert!(close(q[18].size[1], MEAN_MARKER_H));
        assert_eq!(q[18].color, hud.mean_marker);

        // score bar: y = 88 + 6 + 4 = 98, fill 2524/9840 × 1272
        assert!(close(q[19].pos[1], 98.0));
        assert!(close(q[20].size[0], 1272.0 * 2524.0 / 9840.0));

        // pips: y = 98 + 6 + 8 = 112, spacing 14 px — combo 7: seven
        // FILLED unit slots then three hollow; NO second row (combo <
        // 10), no partial fills anywhere (round 3: a slot is filled
        // or hollow)
        assert!(close(q[21].pos[0], 324.0));
        assert!(close(q[21].pos[1], 112.0));
        assert_eq!(q[21].color, hud.pip_filled, "combo 7: slot 0 filled");
        assert_eq!(q[27].color, hud.pip_filled, "slot 6 filled");
        assert_eq!(q[28].color, hud.pip_hollow, "slot 7 hollow");
        assert_eq!(q[30].color, hud.pip_hollow, "slot 9 hollow");
        assert!(close(q[28].pos[0], 324.0 + 7.0 * 14.0), "slot 7 x");
        // all ten pip quads sit on the single row: no quad below y 112
        // within the pip block, and no pip-sized quad anywhere else
        assert!(q[21..31].iter().all(|quad| close(quad.pos[1], 112.0)));
    }

    /// The empty state: full HP fill, bare accuracy/hit-error/score
    /// backgrounds, hollow pips — 15 quads.
    #[test]
    fn fresh_state_draws_the_empty_strip() {
        let hud = Hud::new(&midnight(), false);
        let score = ScoreState::new(4);
        let pf = Playfield::fit((1920.0, 1080.0));
        let q = hud.quads(&score, 7, W50, &pf);
        assert_eq!(q.len(), 15);
        assert!(close(q[1].size[0], 1272.0), "full HP");
        // backgrounds at q[0] HP, q[2] accuracy, q[3] hit-error, q[4]
        // score — the hit-error bar is bare (no hits yet, no marker)
        assert!(close(q[3].pos[1], 88.0));
        assert!(close(q[3].size[0], 1272.0));
        let pips = &q[q.len() - N_PIPS..];
        assert_eq!(pips[0].color, hud.pip_hollow);
    }

    /// The fail posture: HP 0 draws no fill; a failed-but-nonzero HP
    /// draws the miss colour.
    #[test]
    fn hp_fill_colour_and_zero_skip() {
        let hud = Hud::new(&midnight(), false);
        let pf = Playfield::fit((1920.0, 1080.0));

        let mut s = ScoreState::new(4);
        s.apply(Judgement::Miss); // hp 0.9, not failed
        let q = hud.quads(&s, 7, W50, &pf);
        assert_eq!(q[1].color, hud.hp_fill);
        assert!(close(q[1].size[0], 1272.0 * 0.9));

        // drive to 0.0 through the latch: eleven misses — the tenth
        // leaves an f64 cancellation residue above zero, the eleventh
        // clamps it to exactly 0.0 and latches
        let mut dead = ScoreState::new(4);
        for _ in 0..11 {
            dead.apply(Judgement::Miss);
        }
        dead.apply(Judgement::Hit300); // still counts, HP stays 0
        dead.record_hit_error(5.0);
        assert_eq!(dead.hp(), 0.0);
        assert!(dead.failed());
        let q = hud.quads(&dead, 7, W50, &pf);
        // hp bg (no fill), acc bg + BOTH segments (the latched Hit300
        // still counts → a thin n300 sliver next to the miss wall),
        // hiterr bg + 1 tick + mean marker, the score bg (score frozen
        // at 0 → no fill), 10 hollow pips — the latched Hit300 does
        // NOT raise combo (it stays 0 → every unit slot hollow)
        assert_eq!(q.len(), 1 + 3 + 3 + 1 + 10);
    }

    /// Kind colors at the baked alphas, srgb_target = false (the
    /// timeline scene's color-pin precedent).
    #[test]
    fn hud_colors_come_from_the_palette() {
        let pal = midnight();
        let hud = Hud::new(&pal, false);
        let expect = |c: Color, alpha: f32| {
            let mut c = c;
            c.a = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
            c.to_rgba_srgb()
        };
        assert_eq!(hud.bar_bg, expect(pal.panel, BAR_ALPHA));
        assert_eq!(hud.hp_fill, expect(pal.hit_100, FILL_ALPHA));
        assert_eq!(hud.hp_fill_failed, expect(pal.hit_miss, FILL_ALPHA));
        assert_eq!(hud.acc_300, expect(pal.hit_300, FILL_ALPHA));
        assert_eq!(hud.acc_50, expect(pal.hit_50, FILL_ALPHA));
        assert_eq!(hud.acc_miss, expect(pal.hit_miss, FILL_ALPHA));
        assert_eq!(hud.err_pip, expect(pal.text, HITERR_ALPHA));
        assert_eq!(hud.mean_marker, expect(pal.accent, HITERR_ALPHA));
        assert_eq!(hud.score_fill, expect(pal.accent, FILL_ALPHA));
        assert_eq!(hud.pip_filled, expect(pal.text, PIP_FILLED_ALPHA));
        // round 2: hollow pips are text_dim (panel is invisible on the
        // dark gradient behind the playfield)
        assert_eq!(hud.pip_hollow, expect(pal.text_dim, PIP_HOLLOW_ALPHA));
    }

    /// The hit-error bar's mapping and window: centre = zero error,
    /// ±w50 = the ends; only the newest 16 hits draw, but the marker
    /// rides the mean over ALL hits. HAND-COMPUTED on 1272 px: ±636
    /// from centre 960; a 20-hit series with errors −30, −27, …, +27
    /// (k·3 − 30) has mean −1.5; the newest 16 are −18 … +27.
    #[test]
    fn hit_error_bar_window_and_scale_pins() {
        let hud = Hud::new(&midnight(), false);
        let pf = Playfield::fit((1920.0, 1080.0));

        // 20 hits: errors −30, −27, …, +27 (k·3 − 30)
        let mut s = ScoreState::new(4);
        for k in 0..20 {
            s.record_hit_error(f64::from(k * 3 - 30));
        }
        assert!(close(s.mean_signed_error().unwrap() as f32, -1.5));
        let q = hud.quads(&s, 20, W50, &pf);
        // hp bg+fill, acc bg, hiterr bg + 16 ticks + marker, score bg,
        // 10 pips (combo 0 — the errors were recorded without apply
        // calls, so the units row stands all-hollow)
        assert_eq!(q.len(), 2 + 1 + 18 + 1 + 10);
        let ticks = &q[4..20];
        assert!(
            close(ticks[0].pos[0], 960.0 + (-18.0 / W50) as f32 * 636.0 - 1.5),
            "-18 tick"
        );
        assert!(
            close(ticks[15].pos[0], 960.0 + (27.0 / W50) as f32 * 636.0 - 1.5),
            "+27 tick"
        );
        // the marker: the mean over all 20 is −1.5
        let marker = &q[20];
        assert!(close(
            marker.pos[0],
            960.0 + (-1.5 / W50) as f32 * 636.0 - 1.5
        ));
        assert_eq!(marker.color, hud.mean_marker);

        // the exact-edge errors clamp inside the bar: ±w50 map to the
        // very ends, zero sits centred (tick left edge x = 324 / 1245)
        let mut edge = ScoreState::new(4);
        edge.record_hit_error(-120.0);
        edge.record_hit_error(120.0);
        edge.record_hit_error(0.0);
        let q = hud.quads(&edge, 3, W50, &pf);
        let ticks = &q[4..7];
        assert!(close(ticks[0].pos[0], 324.0), "-w50 at the left end");
        assert!(
            close(ticks[1].pos[0], 324.0 + 1272.0 - 3.0),
            "+w50 at the right end"
        );
        assert!(close(ticks[2].pos[0], 960.0 - 1.5), "zero centred");
    }

    /// Pips across the combo range, the ROUND-3 USER RULING: row 1
    /// counts units (`combo mod 10`), row 2 tens (`combo / 10`, drawn
    /// from combo 10); at combo 100+ BOTH rows read full (saturated);
    /// NO PARTIAL PIPS anywhere — a slot is filled or hollow.
    #[test]
    fn pip_rows_follow_the_units_tens_ruling() {
        // the ruling's arithmetic, pinned directly
        assert_eq!(combo_pips(0), (0, 0));
        assert_eq!(combo_pips(7), (7, 0), "the midplay pin combo");
        assert_eq!(combo_pips(9), (9, 0));
        assert_eq!(combo_pips(10), (0, 1), "odometer roll: units 0, one ten");
        assert_eq!(combo_pips(23), (3, 2));
        assert_eq!(combo_pips(99), (9, 9));
        assert_eq!(combo_pips(100), (10, 10), "100+: both rows FULL");
        assert_eq!(combo_pips(137), (10, 10), "saturated past 100");
        assert_eq!(combo_pips(1000), (10, 10));

        let hud = Hud::new(&midnight(), false);
        let pf = Playfield::fit((1920.0, 1080.0));

        // pip-row quads live at y ≥ 112 (the bars end at 104)
        let pips_of = |q: &[Quad]| -> Vec<(f32, f32, [f32; 4])> {
            q.iter()
                .filter(|quad| quad.pos[1] >= 112.0)
                .map(|quad| (quad.pos[1], quad.size[0], quad.color))
                .collect()
        };
        let combo = |n: u32| {
            let mut s = ScoreState::new(4);
            for _ in 0..n {
                s.apply(Judgement::Hit300);
            }
            s
        };

        // combo 7: ONE row — seven filled unit slots then three hollow,
        // NO partial pip, nothing at the tens row's y
        let q = hud.quads(&combo(7), 20, W50, &pf);
        let pips = pips_of(&q);
        assert_eq!(pips.len(), 10, "7 filled + 3 hollow, no overlays");
        assert!(pips.iter().all(|p| close(p.0, 112.0)), "units row only");
        assert_eq!(pips[0].1, PIP_SIDE_PX);
        assert_eq!(pips[0].2, hud.pip_filled, "slot 0 filled");
        assert_eq!(pips[6].2, hud.pip_filled, "slot 6 filled");
        assert_eq!(pips[7].2, hud.pip_hollow, "slot 7 hollow");
        assert_eq!(pips[9].2, hud.pip_hollow, "slot 9 hollow");
        assert_eq!(combo_pips(7), (7, 0));

        // combo 10: the tens row appears — units row all hollow (0
        // units), one filled ten below
        let q = hud.quads(&combo(10), 20, W50, &pf);
        let pips = pips_of(&q);
        assert_eq!(pips.len(), 20);
        let row1: Vec<_> = pips.iter().filter(|p| close(p.0, 112.0)).collect();
        let row2: Vec<_> = pips.iter().filter(|p| close(p.0, 126.0)).collect();
        assert_eq!(row1.len(), 10);
        assert!(row1.iter().all(|p| p.2 == hud.pip_hollow), "units 0");
        assert_eq!(row2.len(), 10);
        assert_eq!(row2[0].2, hud.pip_filled, "one ten");
        assert!(row2[1..].iter().all(|p| p.2 == hud.pip_hollow));

        // combo 23: 3 units + 2 tens
        let q = hud.quads(&combo(23), 20, W50, &pf);
        let pips = pips_of(&q);
        let row1: Vec<_> = pips.iter().filter(|p| close(p.0, 112.0)).collect();
        let row2: Vec<_> = pips.iter().filter(|p| close(p.0, 126.0)).collect();
        assert!(row1[0..3].iter().all(|p| p.2 == hud.pip_filled));
        assert!(row1[3..].iter().all(|p| p.2 == hud.pip_hollow));
        assert!(row2[0..2].iter().all(|p| p.2 == hud.pip_filled));
        assert!(row2[2..].iter().all(|p| p.2 == hud.pip_hollow));

        // combo 100 and 1000: both rows FULL, ten slots each
        for n in [100_u32, 137, 1000] {
            let q = hud.quads(&combo(n), 2000, W50, &pf);
            let pips = pips_of(&q);
            assert_eq!(pips.len(), 20, "combo {n}: both rows full");
            assert!(
                pips.iter()
                    .all(|p| p.1 == PIP_SIDE_PX && p.2 == hud.pip_filled),
                "combo {n}: every slot filled — no hollows, no partials"
            );
        }
    }

    /// Theoretical-max pins: the closed form vs a real ScoreState driven
    /// to all-300s (948 — the score.rs three-perfect-hits pin), the
    /// seven-circle pin map (2820), and the degenerate shapes. Tolerance
    /// comparisons — 4/25 is not exact in binary.
    #[test]
    fn theoretical_max_pins() {
        // 3 notes at M=4: 300 + 300 + 348 = 948
        let max3 = theoretical_max_score(3, 4);
        assert!((max3 - 948.0).abs() < 1e-9);
        let mut s = ScoreState::new(4);
        for _ in 0..3 {
            s.apply(Judgement::Hit300);
        }
        assert!((s.score() - 948.0).abs() < 1e-9);
        assert!((s.score() - max3).abs() < 1e-9);

        // the pin map: 7 notes, M=4 → 300·(7 + 0.16·15) = 2820
        assert!((theoretical_max_score(7, 4) - 2820.0).abs() < 1e-9);
        // degenerate: n=1 → 300 (C stays 0); n=0 → 0
        assert_eq!(theoretical_max_score(1, 4), 300.0);
        assert_eq!(theoretical_max_score(0, 4), 0.0);
        // multiplier 0: no combo bonus → 300·n
        assert_eq!(theoretical_max_score(5, 0), 1500.0);
    }
}
