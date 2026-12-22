//! Animation primitives: easing curves, timelines and transitions.
//!
//! Time comes from a [`Clock`], so applications can use [`RealClock`] in a
//! window loop and [`ManualClock`] in tests or deterministic playback.
//!
//! ```
//! use std::time::Duration;
//!
//! use rustui_widgets::animation::{Easing, ManualClock, Timeline, Transition};
//!
//! let mut clock = ManualClock::default();
//! let transition = Transition::new(&clock, 0.0, 10.0, Duration::from_millis(500))
//!     .with_easing(Easing::QuadOut);
//! clock.advance(Duration::from_millis(250));
//! let half = transition.value(&clock);
//! assert!(half > 0.0 && half < 10.0);
//!
//! let timeline = Timeline::new(Duration::from_millis(100))
//!     .keyframe(Duration::ZERO, 0.0)
//!     .keyframe(Duration::from_millis(100), 1.0);
//! assert_eq!(timeline.sample(Duration::from_millis(50)), 0.5);
//! ```

use std::time::{Duration, Instant};

/// A source of monotonic time.
pub trait Clock {
    /// Time elapsed since the clock's origin.
    fn now(&self) -> Duration;
}

/// A clock driven by wall time.
#[derive(Clone, Copy, Debug)]
pub struct RealClock {
    start: Instant,
}

impl RealClock {
    /// Starts a clock at the current instant.
    #[must_use]
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Default for RealClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for RealClock {
    fn now(&self) -> Duration {
        self.start.elapsed()
    }
}

/// A clock advanced explicitly, for tests and deterministic playback.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ManualClock {
    now: Duration,
}

impl ManualClock {
    /// A clock at zero.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Moves the clock forward.
    pub fn advance(&mut self, delta: Duration) {
        self.now += delta;
    }

    /// Sets the clock to an absolute time.
    pub fn set(&mut self, now: Duration) {
        self.now = now;
    }
}

impl Clock for ManualClock {
    fn now(&self) -> Duration {
        self.now
    }
}

/// An easing curve mapping progress `[0, 1]` to eased progress.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Easing {
    /// Constant speed.
    #[default]
    Linear,
    /// Accelerating quadratic.
    QuadIn,
    /// Decelerating quadratic.
    QuadOut,
    /// Accelerating then decelerating quadratic.
    QuadInOut,
    /// Accelerating cubic.
    CubicIn,
    /// Decelerating cubic.
    CubicOut,
    /// Accelerating then decelerating cubic.
    CubicInOut,
    /// Accelerating sine.
    SineIn,
    /// Decelerating sine.
    SineOut,
    /// Accelerating then decelerating sine.
    SineInOut,
    /// Overshoots the target and settles back.
    BackOut,
}

impl Easing {
    /// Eases `t`, clamped to `[0, 1]`.
    #[must_use]
    pub fn ease(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::QuadIn => t * t,
            Self::QuadOut => 1.0 - (1.0 - t) * (1.0 - t),
            Self::QuadInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            Self::CubicIn => t * t * t,
            Self::CubicOut => 1.0 - (1.0 - t).powi(3),
            Self::CubicInOut => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Self::SineIn => 1.0 - (t * std::f32::consts::FRAC_PI_2).cos(),
            Self::SineOut => (t * std::f32::consts::FRAC_PI_2).sin(),
            Self::SineInOut => (1.0 - (std::f32::consts::PI * t).cos()) / 2.0,
            Self::BackOut => {
                const OVERSHOOT: f32 = 1.701_58;
                let shifted = t - 1.0;
                1.0 + (OVERSHOOT + 1.0) * shifted.powi(3) + OVERSHOOT * shifted.powi(2)
            }
        }
    }
}

/// One point on a [`Timeline`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keyframe {
    /// Time of the keyframe.
    pub at: Duration,
    /// Target value.
    pub value: f32,
    /// Curve used from this keyframe to the next.
    pub easing: Easing,
}

/// A sequence of eased keyframes over a duration.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timeline {
    duration: Duration,
    keyframes: Vec<Keyframe>,
}

impl Timeline {
    /// An empty timeline lasting `duration`.
    #[must_use]
    pub fn new(duration: Duration) -> Self {
        Self {
            duration,
            keyframes: Vec::new(),
        }
    }

    /// Total duration.
    #[must_use]
    pub fn duration(&self) -> Duration {
        self.duration
    }

    /// The keyframes, sorted by time.
    #[must_use]
    pub fn keyframes(&self) -> &[Keyframe] {
        &self.keyframes
    }

    /// Adds a linearly interpolated keyframe.
    #[must_use]
    pub fn keyframe(self, at: Duration, value: f32) -> Self {
        self.keyframe_eased(at, value, Easing::Linear)
    }

    /// Adds a keyframe whose outgoing segment uses `easing`.
    #[must_use]
    pub fn keyframe_eased(mut self, at: Duration, value: f32, easing: Easing) -> Self {
        let keyframe = Keyframe { at, value, easing };
        let index = self
            .keyframes
            .iter()
            .position(|existing| existing.at > at)
            .unwrap_or(self.keyframes.len());
        self.keyframes.insert(index, keyframe);
        self
    }

    /// Normalized progress at `time`, clamped to `[0, 1]`.
    #[must_use]
    pub fn progress(&self, time: Duration) -> f32 {
        let total = self.duration.as_secs_f32();
        if total <= 0.0 {
            1.0
        } else {
            (time.as_secs_f32() / total).clamp(0.0, 1.0)
        }
    }

    /// Whether `time` has reached the end.
    #[must_use]
    pub fn is_finished(&self, time: Duration) -> bool {
        time >= self.duration
    }

    /// The interpolated value at `time`.
    ///
    /// Before the first keyframe or after the last one the nearest value is
    /// held. An empty timeline samples to `0.0`.
    #[must_use]
    pub fn sample(&self, time: Duration) -> f32 {
        let Some(first) = self.keyframes.first() else {
            return 0.0;
        };
        if time <= first.at {
            return first.value;
        }
        let Some(last) = self.keyframes.last() else {
            return 0.0;
        };
        if time >= last.at {
            return last.value;
        }
        for pair in self.keyframes.windows(2) {
            let (start, end) = (pair[0], pair[1]);
            if time >= start.at && time <= end.at {
                let span = end.at.saturating_sub(start.at).as_secs_f32();
                let t = if span <= 0.0 {
                    1.0
                } else {
                    (time.saturating_sub(start.at)).as_secs_f32() / span
                };
                return start.value + (end.value - start.value) * start.easing.ease(t);
            }
        }
        last.value
    }
}

/// A one-shot animation from one value to another.
#[derive(Clone, Debug, PartialEq)]
pub struct Transition {
    from: f32,
    to: f32,
    duration: Duration,
    easing: Easing,
    start: Duration,
}

impl Transition {
    /// Starts a transition at the clock's current time.
    #[must_use]
    pub fn new(clock: &dyn Clock, from: f32, to: f32, duration: Duration) -> Self {
        Self {
            from,
            to,
            duration,
            easing: Easing::Linear,
            start: clock.now(),
        }
    }

    /// Sets the easing curve.
    #[must_use]
    pub fn with_easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    /// Start value.
    #[must_use]
    pub fn from(&self) -> f32 {
        self.from
    }

    /// Target value.
    #[must_use]
    pub fn to(&self) -> f32 {
        self.to
    }

    /// The easing curve.
    #[must_use]
    pub fn easing(&self) -> Easing {
        self.easing
    }

    /// Normalized progress at the clock's time.
    #[must_use]
    pub fn progress(&self, clock: &dyn Clock) -> f32 {
        let duration = self.duration.as_secs_f32();
        if duration <= 0.0 {
            return 1.0;
        }
        let elapsed = clock.now().saturating_sub(self.start).as_secs_f32();
        (elapsed / duration).clamp(0.0, 1.0)
    }

    /// The eased value at the clock's time.
    #[must_use]
    pub fn value(&self, clock: &dyn Clock) -> f32 {
        self.from + (self.to - self.from) * self.easing.ease(self.progress(clock))
    }

    /// Whether the transition has reached its end.
    #[must_use]
    pub fn is_done(&self, clock: &dyn Clock) -> bool {
        self.progress(clock) >= 1.0
    }

    /// Starts a new transition from the current value toward `to`.
    pub fn retarget(&mut self, clock: &dyn Clock, to: f32) {
        self.from = self.value(clock);
        self.to = to;
        self.start = clock.now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_hits_both_endpoints() {
        for easing in [
            Easing::Linear,
            Easing::QuadIn,
            Easing::QuadOut,
            Easing::QuadInOut,
            Easing::CubicIn,
            Easing::CubicOut,
            Easing::CubicInOut,
            Easing::SineIn,
            Easing::SineOut,
            Easing::SineInOut,
            Easing::BackOut,
        ] {
            assert!(easing.ease(0.0).abs() < 1e-6, "{easing:?} at 0");
            assert!((easing.ease(1.0) - 1.0).abs() < 1e-6, "{easing:?} at 1");
        }
    }

    #[test]
    fn easing_clamps_outside_the_unit_range() {
        assert_eq!(Easing::QuadIn.ease(-1.0), 0.0);
        assert_eq!(Easing::QuadIn.ease(2.0), 1.0);
    }

    #[test]
    fn easing_is_monotonic_for_standard_curves() {
        for easing in [Easing::QuadIn, Easing::CubicOut, Easing::SineInOut] {
            let mut previous = 0.0;
            for step in 0..=20 {
                let value = easing.ease(step as f32 / 20.0);
                assert!(value >= previous - 1e-5, "{easing:?} at {step}");
                previous = value;
            }
        }
    }

    #[test]
    fn manual_clock_advances() {
        let mut clock = ManualClock::default();
        assert_eq!(clock.now(), Duration::ZERO);
        clock.advance(Duration::from_millis(250));
        assert_eq!(clock.now(), Duration::from_millis(250));
        clock.set(Duration::from_secs(1));
        assert_eq!(clock.now(), Duration::from_secs(1));
    }

    #[test]
    fn timeline_interpolates_and_clamps() {
        let timeline = Timeline::new(Duration::from_millis(100))
            .keyframe(Duration::ZERO, 0.0)
            .keyframe(Duration::from_millis(100), 10.0);
        assert_eq!(timeline.sample(Duration::ZERO), 0.0);
        assert_eq!(timeline.sample(Duration::from_millis(50)), 5.0);
        assert_eq!(timeline.sample(Duration::from_millis(100)), 10.0);
        assert_eq!(timeline.sample(Duration::from_secs(5)), 10.0, "holds the end");
        assert_eq!(timeline.progress(Duration::from_millis(25)), 0.25);
        assert!(!timeline.is_finished(Duration::from_millis(99)));
        assert!(timeline.is_finished(Duration::from_millis(100)));
    }

    #[test]
    fn timeline_sorts_keyframes_and_applies_easing() {
        let timeline = Timeline::new(Duration::from_millis(100))
            .keyframe(Duration::from_millis(100), 10.0)
            .keyframe_eased(Duration::ZERO, 0.0, Easing::QuadIn);
        assert_eq!(timeline.keyframes()[0].at, Duration::ZERO);
        assert_eq!(timeline.keyframes()[1].at, Duration::from_millis(100));
        let half = timeline.sample(Duration::from_millis(50));
        assert!((half - 2.5).abs() < 1e-5, "quad easing slows the start: {half}");
    }

    #[test]
    fn empty_timeline_samples_zero() {
        let timeline = Timeline::new(Duration::from_secs(1));
        assert_eq!(timeline.sample(Duration::from_millis(500)), 0.0);
        assert_eq!(timeline.progress(Duration::ZERO), 0.0);
    }

    #[test]
    fn zero_duration_timeline_is_finished_immediately() {
        let timeline = Timeline::new(Duration::ZERO).keyframe(Duration::ZERO, 3.0);
        assert_eq!(timeline.progress(Duration::ZERO), 1.0);
        assert!(timeline.is_finished(Duration::ZERO));
        assert_eq!(timeline.sample(Duration::ZERO), 3.0);
    }

    #[test]
    fn transition_follows_the_clock() {
        let mut clock = ManualClock::default();
        let transition =
            Transition::new(&clock, 0.0, 10.0, Duration::from_millis(1000));
        assert_eq!(transition.value(&clock), 0.0);
        clock.advance(Duration::from_millis(500));
        assert!((transition.value(&clock) - 5.0).abs() < 1e-5);
        clock.advance(Duration::from_millis(500));
        assert!((transition.value(&clock) - 10.0).abs() < 1e-5);
        assert!(transition.is_done(&clock));
        clock.advance(Duration::from_secs(1));
        assert!((transition.value(&clock) - 10.0).abs() < 1e-5, "clamped");
    }

    #[test]
    fn transition_easing_changes_the_curve() {
        let mut clock = ManualClock::default();
        clock.advance(Duration::from_millis(250));
        let linear = Transition::new(&ManualClock::default(), 0.0, 100.0, Duration::from_millis(1000));
        let eased = linear.clone().with_easing(Easing::QuadIn);
        assert!((linear.value(&clock) - 25.0).abs() < 1e-5);
        assert!(eased.value(&clock) < linear.value(&clock));
    }

    #[test]
    fn transition_retargets_from_the_current_value() {
        let mut clock = ManualClock::default();
        let mut transition =
            Transition::new(&clock, 0.0, 10.0, Duration::from_millis(1000));
        clock.advance(Duration::from_millis(500));
        transition.retarget(&clock, 20.0);
        assert!((transition.from() - 5.0).abs() < 1e-5);
        assert_eq!(transition.to(), 20.0);
        assert_eq!(transition.progress(&clock), 0.0);
        clock.advance(Duration::from_millis(500));
        assert!((transition.value(&clock) - 12.5).abs() < 1e-5);
    }

    #[test]
    fn any_clock_impl_can_drive_a_transition() {
        struct FixedClock(Duration);
        impl Clock for FixedClock {
            fn now(&self) -> Duration {
                self.0
            }
        }
        let clock = FixedClock(Duration::from_millis(200));
        let transition = Transition::new(
            &FixedClock(Duration::ZERO),
            0.0,
            1.0,
            Duration::from_millis(400),
        );
        assert!((transition.value(&clock) - 0.5).abs() < 1e-5);
    }
}
