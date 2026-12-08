//! Learner window zoom is independent of the editor's own font preference.
use gpui::{Keystroke, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

pub const DEFAULT: u16 = 100;
const MIN: u16 = 75;
const MAX: u16 = 150;
const STEP: u16 = 5;
const PIXELS_PER_STEP: f32 = 48.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    In,
    Out,
    Reset,
}

pub fn clamp(percent: u16) -> u16 {
    percent.clamp(MIN, MAX)
}

pub fn apply(percent: u16, change: Change) -> u16 {
    clamp(match change {
        Change::In => percent.saturating_add(STEP),
        Change::Out => percent.saturating_sub(STEP),
        Change::Reset => DEFAULT,
    })
}

pub fn keyboard(keystroke: &Keystroke) -> Option<Change> {
    let mods = keystroke.modifiers;
    if !(mods.control || mods.platform) || mods.alt || mods.function {
        return None;
    }
    match keystroke.key.as_str() {
        "+" | "=" => Some(Change::In),
        "-" | "_" => Some(Change::Out),
        "0" if !mods.shift => Some(Change::Reset),
        _ => None,
    }
}

fn wheel_modifier(mods: Modifiers) -> bool {
    mods.control && !mods.platform && !mods.alt && !mods.shift && !mods.function
}

#[derive(Default)]
pub struct Wheel {
    remainder: f32,
}

impl Wheel {
    /// Outer option claims the event, inner option is a completed zoom step.
    /// Precise scrolling accumulates small deltas instead of zooming per event.
    pub fn route(&mut self, event: &ScrollEvent) -> Option<Option<Change>> {
        if !wheel_modifier(event.modifiers) || event.source != ScrollSource::Pointer {
            self.remainder = 0.0;
            return None;
        }
        if matches!(event.touch_phase, TouchPhase::Started | TouchPhase::Ended) {
            self.remainder = 0.0;
        }

        let (x, y, precise) = match event.delta {
            ScrollDelta::Lines(p) => (p.x, p.y, false),
            ScrollDelta::Pixels(p) => (f32::from(p.x), f32::from(p.y), true),
        };
        if y == 0.0 || x.abs() > y.abs() {
            return None;
        }
        let direction = if y > 0.0 { Change::In } else { Change::Out };
        if !precise {
            self.remainder = 0.0;
            return Some(Some(direction));
        }
        if self.remainder.signum() != y.signum() {
            self.remainder = 0.0;
        }
        self.remainder += y;
        if self.remainder.abs() >= PIXELS_PER_STEP {
            self.remainder %= PIXELS_PER_STEP;
            Some(Some(direction))
        } else {
            Some(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px};

    fn scroll(delta: ScrollDelta, control: bool) -> ScrollEvent {
        ScrollEvent {
            delta,
            modifiers: Modifiers {
                control,
                ..Default::default()
            },
            touch_phase: TouchPhase::Moved,
            ..Default::default()
        }
    }

    #[test]
    fn only_ctrl_vertical_wheel_zooms_and_respects_direction() {
        let mut wheel = Wheel::default();
        assert_eq!(
            wheel.route(&scroll(ScrollDelta::Lines(point(0., 1.)), false)),
            None
        );
        assert_eq!(
            wheel.route(&scroll(ScrollDelta::Lines(point(1., 0.)), true)),
            None
        );
        assert_eq!(
            wheel.route(&scroll(ScrollDelta::Lines(point(0., 3.)), true)),
            Some(Some(Change::In))
        );
        assert_eq!(
            wheel.route(&scroll(ScrollDelta::Lines(point(0., -3.)), true)),
            Some(Some(Change::Out))
        );
    }

    #[test]
    fn precise_scroll_accumulates_without_leaking_plain_scroll() {
        let mut wheel = Wheel::default();
        let delta = ScrollDelta::Pixels(point(px(0.), px(24.)));
        assert_eq!(wheel.route(&scroll(delta, true)), Some(None));
        assert_eq!(wheel.route(&scroll(delta, true)), Some(Some(Change::In)));
        assert_eq!(wheel.route(&scroll(delta, true)), Some(None));
        assert_eq!(wheel.route(&scroll(delta, false)), None);
        assert_eq!(wheel.route(&scroll(delta, true)), Some(None));
    }

    #[test]
    fn zoom_clamps_and_resets() {
        assert_eq!(apply(MAX, Change::In), MAX);
        assert_eq!(apply(MIN, Change::Out), MIN);
        assert_eq!(apply(DEFAULT, Change::Out), 95);
        assert_eq!(apply(MAX, Change::Reset), DEFAULT);
    }
}
