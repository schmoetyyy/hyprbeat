//! Phase-4 commit (c) — the input translation layer (§5's
//! `wayland/input.rs`; Δ-U / Δ-AA / Δ-AF of the phase-4 Δ registry in
//! CONTEXT.md; the Δ-AH log lines live in the handlers that call into
//! this module).
//!
//! Seat events become game-level [`InputEvent`]s here, and the §6
//! `[input]` cursor math is a set of pure functions over caller-supplied
//! state (I-09): nothing in this module opens a connection, touches a
//! surface or reads a clock, and the unit tests pin every mapping and
//! every flag combination without a compositor.
//!
//! Scope of commit (c): ONLY the translation layer and the CLI
//! stand-in flags. The gameplay consumption — taps driving
//! [`crate::game::session::GameplayCore`], the cursor feeding the scene —
//! is `--play`, commit (d). In wallpaper/demo mode the desktop pointer
//! stays passthrough 1:1 (I-13): these knobs never scale what the
//! compositor delivers to the desktop, only the in-play cursor.
//!
//! - **Δ-U** — tap keys match RAW evdev keycodes `44` (KEY_Z) and `45`
//!   (KEY_X): layout-independent, so a QWERTZ layout's y/x keysyms still
//!   tap (the §6 `key_main`/`key_alt` strings remain phase-5 semantics;
//!   the raw codes are phase-4's stand-in).
//! - **Δ-AA** — wl_pointer buttons as taps: BTN_LEFT/BTN_RIGHT only;
//!   every other button is ignored.
//! - **Δ-AF** — the CLI stand-ins for the §6 `[input]` knobs: the delta
//!   multiplier (sensitivity), the two inversions, the edge clamp
//!   (default ON) and the absolute mode (§6 `raw_input = false`).
//! - **Δ-AK context** — relative motion is focus-bound: relative deltas
//!   only arrive while a surface holds pointer focus, exactly like
//!   wl_pointer events.

// ---------------------------------------------------------------------------
// Δ-U / Δ-AA: the tap vocabulary
// ---------------------------------------------------------------------------

/// KEY_Z — the §6 `[gameplay] key_main = "z"` stand-in for phase 4 (Δ-U).
/// Matched as a RAW evdev keycode, so the mapping is layout-independent:
/// on QWERTZ the same key reports keysym `y` and still taps.
pub const TAP_KEY_MAIN: u32 = 44;
/// KEY_X — the §6 `[gameplay] key_alt = "x"` stand-in for phase 4 (Δ-U).
pub const TAP_KEY_ALT: u32 = 45;
/// BTN_LEFT — 0x110 (Δ-AA).
pub const BUTTON_LEFT: u32 = 0x110;
/// BTN_RIGHT — 0x111 (Δ-AA).
pub const BUTTON_RIGHT: u32 = 0x111;

/// Which tap source an event came from (Δ-U keys, Δ-AA buttons).
///
/// The discriminant order doubles as the index into
/// [`InputPipeline`]'s first-press slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapSource {
    /// Raw keycode 44 (KEY_Z) — the main tap key.
    KeyMain,
    /// Raw keycode 45 (KEY_X) — the alt tap key.
    KeyAlt,
    /// BTN_LEFT — the left tap button.
    ButtonLeft,
    /// BTN_RIGHT — the right tap button.
    ButtonRight,
}

/// One translated input event, game-level vocabulary (commit (c): the
/// pipeline records them; commit (d) consumes them).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InputEvent {
    /// A tap source was pressed.
    TapPressed(TapSource),
    /// A tap source was released.
    TapReleased(TapSource),
    /// A zwp_relative_pointer_v1 delta — the §6 `raw_input = true`
    /// default path (compositor acceleration bypassed).
    RelativeMotion { dx: f64, dy: f64 },
    /// An absolute wl_pointer surface position — the §6
    /// `raw_input = false` path (Δ-AF's `--absolute-mouse`).
    AbsoluteMotion { x: f64, y: f64 },
}

/// Δ-U: translate a raw evdev keycode into a tap event.
///
/// `None` = not one of the two tap keys (44/45) — every other key is
/// ignored. Raw-code matching is what makes the mapping
/// layout-independent: the keysym a layout produces for code 44 is
/// irrelevant to the match.
pub fn translate_key(raw_code: u32, pressed: bool) -> Option<InputEvent> {
    let source = match raw_code {
        TAP_KEY_MAIN => TapSource::KeyMain,
        TAP_KEY_ALT => TapSource::KeyAlt,
        _ => return None,
    };
    Some(if pressed {
        InputEvent::TapPressed(source)
    } else {
        InputEvent::TapReleased(source)
    })
}

/// Δ-AA: translate a wl_pointer button code into a tap event.
///
/// `None` = not BTN_LEFT/BTN_RIGHT — every other button (middle, side,
/// wheel-counts-as-button, …) is ignored.
pub fn translate_button(button: u32, pressed: bool) -> Option<InputEvent> {
    let source = match button {
        BUTTON_LEFT => TapSource::ButtonLeft,
        BUTTON_RIGHT => TapSource::ButtonRight,
        _ => return None,
    };
    Some(if pressed {
        InputEvent::TapPressed(source)
    } else {
        InputEvent::TapReleased(source)
    })
}

// ---------------------------------------------------------------------------
// Δ-AF: the §6 [input] knobs + the cursor math (I-09 pure functions)
// ---------------------------------------------------------------------------

/// The §6 `[input]` knobs, CLI stand-in form (Δ-AF; the config-file keys
/// are a phase-5 feature — `cli::Args` fills this in `wayland::run`).
///
/// I-13: these affect ONLY the in-play cursor — the desktop pointer is
/// never scaled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputConfig {
    /// Multiplier on relative pointer deltas; 1.0 = native feel.
    /// Ignored in absolute mode (it is a delta transform).
    pub mouse_sensitivity: f64,
    /// Mirror horizontal deltas.
    /// Ignored in absolute mode (it is a delta transform).
    pub invert_horizontal: bool,
    /// Mirror vertical deltas.
    /// Ignored in absolute mode (it is a delta transform).
    pub invert_vertical: bool,
    /// Clamp the cursor at the bounds edge (§6 default ON).
    pub edge_clamp: bool,
    /// Cursor follows absolute wl_pointer positions instead of relative
    /// deltas (§6 `raw_input = false`).
    pub absolute_mouse: bool,
}

impl Default for InputConfig {
    /// The §6 `[input]` defaults: sensitivity 1.0, no inversions, edge
    /// clamp ON, relative deltas.
    fn default() -> Self {
        Self {
            mouse_sensitivity: 1.0,
            invert_horizontal: false,
            invert_vertical: false,
            edge_clamp: true,
            absolute_mouse: false,
        }
    }
}

/// The in-play cursor position (logical coordinates inside the caller's
/// bounds box; commit (d) binds it to the playfield).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cursor {
    pub x: f64,
    pub y: f64,
}

/// The cursor math, relative branch — the mandated order:
/// **sensitivity → invert → clamp**.
///
/// `bounds` is the caller's clamp box (`(w, h)`; the playfield in commit
/// (d) — (c) feeds the surface's logical size so the math runs on real
/// geometry). With `edge_clamp` OFF the cursor may travel past the box.
pub fn apply_relative(
    cursor: Cursor,
    dx: f64,
    dy: f64,
    cfg: &InputConfig,
    bounds: (f64, f64),
) -> Cursor {
    // 1. sensitivity — the delta multiplier.
    let mut dx = dx * cfg.mouse_sensitivity;
    let mut dy = dy * cfg.mouse_sensitivity;
    // 2. invert — mirror the (already scaled) deltas.
    if cfg.invert_horizontal {
        dx = -dx;
    }
    if cfg.invert_vertical {
        dy = -dy;
    }
    // 3. move + clamp.
    let (w, h) = bounds;
    let x = cursor.x + dx;
    let y = cursor.y + dy;
    Cursor {
        x: if cfg.edge_clamp { x.clamp(0.0, w) } else { x },
        y: if cfg.edge_clamp { y.clamp(0.0, h) } else { y },
    }
}

/// The cursor math, absolute branch — the §6 `raw_input = false` mode:
/// the compositor's absolute position IS the cursor, so sensitivity and
/// the inversions are ignored (they are delta transforms); only the
/// edge clamp still applies.
pub fn apply_absolute(x: f64, y: f64, cfg: &InputConfig, bounds: (f64, f64)) -> Cursor {
    let (w, h) = bounds;
    Cursor {
        x: if cfg.edge_clamp { x.clamp(0.0, w) } else { x },
        y: if cfg.edge_clamp { y.clamp(0.0, h) } else { y },
    }
}

// ---------------------------------------------------------------------------
// The pipeline (I-09: pure state machine over caller-supplied events)
// ---------------------------------------------------------------------------

/// What feeding one event observed — the handler only logs; the pipeline
/// never does I/O.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputObservation {
    /// The FIRST press of this tap source in the run (Δ-AH): the caller
    /// logs it once per source.
    FirstPress(TapSource),
    /// Nothing observable.
    None,
}

/// Runtime input pipeline state: the once-per-source first-press bookkeeping
/// (Δ-AH) and the in-play cursor (the commit-(d) scene reads it).
///
/// [`InputPipeline::feed`] is the whole pipeline: translate-to-event happens
/// in the callers (the sctk handlers), everything after translation —
/// first-press detection, cursor math, mode gating — happens here, pure.
#[derive(Debug)]
pub struct InputPipeline {
    /// One slot per [`TapSource`] variant (index = discriminant).
    first_press_seen: [bool; 4],
    cursor: Cursor,
}

impl InputPipeline {
    /// New pipeline with the caller's start cursor (commit (c) starts at
    /// the bounds origin; commit (d) will spawn it like osu! does, centred
    /// in the playfield).
    pub fn new(start: Cursor) -> Self {
        Self {
            first_press_seen: [false; 4],
            cursor: start,
        }
    }

    /// Feed one translated event; returns what to log.
    ///
    /// Mode gating per §6: relative deltas move the cursor only in the
    /// default (relative) mode; absolute positions move it only in
    /// `--absolute-mouse` mode. Each mode ignores the other's events.
    pub fn feed(
        &mut self,
        event: InputEvent,
        cfg: &InputConfig,
        bounds: (f64, f64),
    ) -> InputObservation {
        match event {
            InputEvent::TapPressed(source) => {
                let slot = &mut self.first_press_seen[source as usize];
                if *slot {
                    InputObservation::None
                } else {
                    *slot = true;
                    InputObservation::FirstPress(source)
                }
            }
            InputEvent::TapReleased(_) => InputObservation::None,
            InputEvent::RelativeMotion { dx, dy } => {
                if !cfg.absolute_mouse {
                    self.cursor = apply_relative(self.cursor, dx, dy, cfg, bounds);
                }
                InputObservation::None
            }
            InputEvent::AbsoluteMotion { x, y } => {
                if cfg.absolute_mouse {
                    self.cursor = apply_absolute(x, y, cfg, bounds);
                }
                InputObservation::None
            }
        }
    }

    /// The current in-play cursor (commit (d)'s scene reads it; (c) only
    /// moves it).
    pub fn cursor(&self) -> Cursor {
        self.cursor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDS: (f64, f64) = (1920.0, 1080.0);

    fn cfg() -> InputConfig {
        InputConfig::default()
    }

    fn cursor() -> Cursor {
        Cursor { x: 100.0, y: 100.0 }
    }

    // -- Δ-U: raw-code tap-key matching ------------------------------------

    #[test]
    fn tap_keys_match_raw_codes_44_45_only() {
        assert_eq!(
            translate_key(44, true),
            Some(InputEvent::TapPressed(TapSource::KeyMain))
        );
        assert_eq!(
            translate_key(45, true),
            Some(InputEvent::TapPressed(TapSource::KeyAlt))
        );
        // releases pair with the presses
        assert_eq!(
            translate_key(44, false),
            Some(InputEvent::TapReleased(TapSource::KeyMain))
        );
        assert_eq!(
            translate_key(45, false),
            Some(InputEvent::TapReleased(TapSource::KeyAlt))
        );
        // 43 (KEY_RO?) / 46 (KEY_C) / 30 (KEY_A) are not tap keys
        assert_eq!(translate_key(30, true), None);
        assert_eq!(translate_key(43, true), None);
        assert_eq!(translate_key(46, true), None);
        assert_eq!(translate_key(0, true), None);
    }

    // -- Δ-AA: button matching ----------------------------------------------

    #[test]
    fn buttons_match_left_right_only() {
        assert_eq!(
            translate_button(0x110, true),
            Some(InputEvent::TapPressed(TapSource::ButtonLeft))
        );
        assert_eq!(
            translate_button(0x111, true),
            Some(InputEvent::TapPressed(TapSource::ButtonRight))
        );
        assert_eq!(
            translate_button(0x110, false),
            Some(InputEvent::TapReleased(TapSource::ButtonLeft))
        );
        // BTN_MIDDLE (0x112), BTN_SIDE (0x113), wheel-count buttons: ignored
        assert_eq!(translate_button(0x112, true), None);
        assert_eq!(translate_button(0x113, true), None);
        assert_eq!(translate_button(0, true), None);
    }

    // -- Δ-AF: the §6 defaults ------------------------------------------------

    #[test]
    fn config_defaults_follow_section_6() {
        let c = InputConfig::default();
        assert_eq!(c.mouse_sensitivity, 1.0);
        assert!(!c.invert_horizontal);
        assert!(!c.invert_vertical);
        assert!(c.edge_clamp);
        assert!(!c.absolute_mouse);
    }

    // -- the cursor math: sensitivity -> invert -> clamp ---------------------

    #[test]
    fn relative_math_identity_at_defaults() {
        let got = apply_relative(cursor(), 10.0, 20.0, &cfg(), BOUNDS);
        assert_eq!(got, Cursor { x: 110.0, y: 120.0 });
    }

    #[test]
    fn sensitivity_scales_before_everything_else() {
        let mut c = cfg();
        c.mouse_sensitivity = 2.0;
        let got = apply_relative(cursor(), 10.0, 20.0, &c, BOUNDS);
        assert_eq!(got, Cursor { x: 120.0, y: 140.0 });
        // fractional multipliers too
        c.mouse_sensitivity = 0.5;
        let got = apply_relative(cursor(), 10.0, 20.0, &c, BOUNDS);
        assert_eq!(got, Cursor { x: 105.0, y: 110.0 });
    }

    #[test]
    fn invert_mirrors_only_its_axis() {
        let mut c = cfg();
        c.invert_horizontal = true;
        let got = apply_relative(cursor(), 10.0, 20.0, &c, BOUNDS);
        assert_eq!(got, Cursor { x: 90.0, y: 120.0 });
        c = cfg();
        c.invert_vertical = true;
        let got = apply_relative(cursor(), 10.0, 20.0, &c, BOUNDS);
        assert_eq!(got, Cursor { x: 110.0, y: 80.0 });
        // both: a full mirror
        c.invert_horizontal = true;
        let got = apply_relative(cursor(), 10.0, 20.0, &c, BOUNDS);
        assert_eq!(got, Cursor { x: 90.0, y: 80.0 });
    }

    #[test]
    fn order_is_sensitivity_then_invert() {
        // sensitivity 0.5 applied FIRST, the mirror SECOND: dx 10 -> 5 -> -5
        let mut c = cfg();
        c.mouse_sensitivity = 0.5;
        c.invert_horizontal = true;
        let got = apply_relative(cursor(), 10.0, 0.0, &c, BOUNDS);
        assert_eq!(got, Cursor { x: 95.0, y: 100.0 });
    }

    #[test]
    fn edge_clamp_pins_the_cursor_to_the_bounds_box() {
        // right/bottom edges
        let got = apply_relative(
            Cursor {
                x: 1910.0,
                y: 1070.0,
            },
            100.0,
            100.0,
            &cfg(),
            BOUNDS,
        );
        assert_eq!(
            got,
            Cursor {
                x: 1920.0,
                y: 1080.0
            }
        );
        // left/top edges
        let got = apply_relative(Cursor { x: 5.0, y: 5.0 }, -100.0, -100.0, &cfg(), BOUNDS);
        assert_eq!(got, Cursor { x: 0.0, y: 0.0 });
        // clamp applies AFTER the sensitivity+invert transforms: a mirrored
        // delta that would leave the box lands ON the edge, not past it
        let mut c = cfg();
        c.mouse_sensitivity = 2.0;
        c.invert_horizontal = true;
        let got = apply_relative(cursor(), 100.0, 0.0, &c, BOUNDS);
        assert_eq!(got, Cursor { x: 0.0, y: 100.0 });
    }

    #[test]
    fn no_edge_clamp_lets_the_cursor_leave_the_box() {
        let mut c = cfg();
        c.edge_clamp = false;
        let got = apply_relative(Cursor { x: 1910.0, y: 5.0 }, 100.0, -100.0, &c, BOUNDS);
        assert_eq!(
            got,
            Cursor {
                x: 2010.0,
                y: -95.0
            }
        );
    }

    // -- the absolute branch ---------------------------------------------------

    #[test]
    fn absolute_math_positions_directly_and_clamps() {
        // within bounds: the position IS the cursor
        let got = apply_absolute(500.0, 600.0, &cfg(), BOUNDS);
        assert_eq!(got, Cursor { x: 500.0, y: 600.0 });
        // past the edges: clamped
        let got = apply_absolute(3000.0, -10.0, &cfg(), BOUNDS);
        assert_eq!(got, Cursor { x: 1920.0, y: 0.0 });
        // clamp off: passthrough
        let mut c = cfg();
        c.edge_clamp = false;
        let got = apply_absolute(3000.0, -10.0, &c, BOUNDS);
        assert_eq!(
            got,
            Cursor {
                x: 3000.0,
                y: -10.0
            }
        );
        // sensitivity/invert are delta transforms and are IGNORED here even
        // if set (§6: "sensitivity is then ignored" in raw_input=false mode)
        c.mouse_sensitivity = 9.0;
        c.invert_horizontal = true;
        c.invert_vertical = true;
        let got = apply_absolute(500.0, 600.0, &c, BOUNDS);
        assert_eq!(got, Cursor { x: 500.0, y: 600.0 });
    }

    // -- the pipeline: first-press bookkeeping + mode gating -------------------

    #[test]
    fn first_press_observed_once_per_source() {
        let mut p = InputPipeline::new(Cursor { x: 0.0, y: 0.0 });
        // each of the four sources fires exactly once
        for (event, source) in [
            (
                InputEvent::TapPressed(TapSource::KeyMain),
                TapSource::KeyMain,
            ),
            (InputEvent::TapPressed(TapSource::KeyAlt), TapSource::KeyAlt),
            (
                InputEvent::TapPressed(TapSource::ButtonLeft),
                TapSource::ButtonLeft,
            ),
            (
                InputEvent::TapPressed(TapSource::ButtonRight),
                TapSource::ButtonRight,
            ),
        ] {
            assert_eq!(
                p.feed(event, &cfg(), BOUNDS),
                InputObservation::FirstPress(source)
            );
        }
        // the second press of each is quiet
        assert_eq!(
            p.feed(InputEvent::TapPressed(TapSource::KeyMain), &cfg(), BOUNDS),
            InputObservation::None
        );
        assert_eq!(
            p.feed(
                InputEvent::TapPressed(TapSource::ButtonLeft),
                &cfg(),
                BOUNDS
            ),
            InputObservation::None
        );
    }

    #[test]
    fn releases_are_fed_but_never_observed() {
        let mut p = InputPipeline::new(Cursor { x: 0.0, y: 0.0 });
        assert_eq!(
            p.feed(InputEvent::TapReleased(TapSource::KeyMain), &cfg(), BOUNDS),
            InputObservation::None
        );
        // a release does not consume the source's first-press slot
        assert_eq!(
            p.feed(InputEvent::TapPressed(TapSource::KeyMain), &cfg(), BOUNDS),
            InputObservation::FirstPress(TapSource::KeyMain)
        );
    }

    #[test]
    fn pipeline_feeds_relative_deltas_through_the_cursor_math() {
        let mut p = InputPipeline::new(Cursor { x: 0.0, y: 0.0 });
        // default cfg: identity
        p.feed(
            InputEvent::RelativeMotion { dx: 10.0, dy: 20.0 },
            &cfg(),
            BOUNDS,
        );
        assert_eq!(p.cursor(), Cursor { x: 10.0, y: 20.0 });
        // the flags apply end-to-end through the pipeline too: dx 10 at
        // sensitivity 2 moves +20; dy 20 scaled to 40 and mirrored drives
        // y = 20 − 40 = −20, which the default-ON edge clamp pins to 0
        // (the clamp is the LAST step of the mandated order — the assertion
        // pins that too)
        let mut c = cfg();
        c.mouse_sensitivity = 2.0;
        c.invert_vertical = true;
        p.feed(
            InputEvent::RelativeMotion { dx: 10.0, dy: 20.0 },
            &c,
            BOUNDS,
        );
        assert_eq!(p.cursor(), Cursor { x: 30.0, y: 0.0 });
        // with the clamp OFF the same delta travels past the box freely
        let mut c2 = cfg();
        c2.mouse_sensitivity = 2.0;
        c2.edge_clamp = false;
        p.feed(
            InputEvent::RelativeMotion { dx: 10.0, dy: 20.0 },
            &c2,
            BOUNDS,
        );
        assert_eq!(p.cursor(), Cursor { x: 50.0, y: 40.0 });
    }

    #[test]
    fn pipeline_modes_are_mutually_exclusive() {
        // default (relative) mode: absolute positions are ignored
        let mut p = InputPipeline::new(Cursor { x: 0.0, y: 0.0 });
        p.feed(
            InputEvent::AbsoluteMotion { x: 500.0, y: 600.0 },
            &cfg(),
            BOUNDS,
        );
        assert_eq!(p.cursor(), Cursor { x: 0.0, y: 0.0 });
        // relative deltas still move it
        p.feed(
            InputEvent::RelativeMotion { dx: 10.0, dy: 0.0 },
            &cfg(),
            BOUNDS,
        );
        assert_eq!(p.cursor(), Cursor { x: 10.0, y: 0.0 });

        // absolute mode: relative deltas are ignored, positions land directly
        let mut c = cfg();
        c.absolute_mouse = true;
        let mut p = InputPipeline::new(Cursor { x: 0.0, y: 0.0 });
        p.feed(
            InputEvent::RelativeMotion {
                dx: 100.0,
                dy: 100.0,
            },
            &c,
            BOUNDS,
        );
        assert_eq!(p.cursor(), Cursor { x: 0.0, y: 0.0 });
        p.feed(
            InputEvent::AbsoluteMotion { x: 500.0, y: 600.0 },
            &c,
            BOUNDS,
        );
        assert_eq!(p.cursor(), Cursor { x: 500.0, y: 600.0 });
        // ...and the clamp still applies on top
        p.feed(
            InputEvent::AbsoluteMotion {
                x: 5000.0,
                y: 600.0,
            },
            &c,
            BOUNDS,
        );
        assert_eq!(
            p.cursor(),
            Cursor {
                x: 1920.0,
                y: 600.0
            }
        );
    }
}
