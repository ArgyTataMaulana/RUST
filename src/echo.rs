use crate::math::{Rect, Vec2};
use crate::player::PLAYER_SIZE;

/// Single fixed-timestep snapshot of a player's transform.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameSample {
    pub pos: Vec2,
    pub facing: Vec2,
}

/// Ordered sequence of `FrameSample` recorded during one time loop.
#[derive(Debug, Clone, Default)]
pub struct Recording {
    samples: Vec<FrameSample>,
}

impl Recording {
    pub fn with_capacity(max_ticks: usize) -> Self {
        Self {
            samples: Vec::with_capacity(max_ticks),
        }
    }

    pub fn push(&mut self, sample: FrameSample) {
        self.samples.push(sample);
    }

    pub fn sample_at(&self, tick: usize) -> Option<FrameSample> {
        self.samples.get(tick).copied()
    }

    /// Returns the last recorded position so an early-rewound echo holds its final spot.
    pub fn last(&self) -> Option<FrameSample> {
        self.samples.last().copied()
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    pub fn clear(&mut self) {
        self.samples.clear();
    }
}

/// Ghost clone that deterministically replays a previous loop's `Recording`.
#[derive(Debug, Clone)]
pub struct Echo {
    pub id: usize,
    pub color_index: usize,
    pub size: f32,
    pub pos: Vec2,
    pub facing: Vec2,
    pub active: bool,
    pub holding_final: bool,
    recording: Recording,
}

impl Echo {
    pub fn new(id: usize, color_index: usize, recording: Recording) -> Self {
        let initial = recording.sample_at(0).unwrap_or(FrameSample {
            pos: Vec2::ZERO,
            facing: Vec2::new(1.0, 0.0),
        });
        let active = !recording.is_empty();
        Self {
            id,
            color_index,
            size: PLAYER_SIZE,
            pos: initial.pos,
            facing: initial.facing,
            active,
            holding_final: false,
            recording,
        }
    }

    /// Updates the echo's transform to match `tick`. If `tick` passes the end of
    /// an early-rewound recording, the echo stays anchored at its last sample.
    pub fn sync_to_tick(&mut self, tick: usize) {
        if let Some(sample) = self.recording.sample_at(tick) {
            self.pos = sample.pos;
            self.facing = sample.facing;
            self.active = true;
            self.holding_final = false;
        } else if let Some(last) = self.recording.last() {
            self.pos = last.pos;
            self.facing = last.facing;
            self.active = true;
            self.holding_final = true;
        } else {
            self.active = false;
            self.holding_final = false;
        }
    }

    pub fn bounds(&self) -> Rect {
        Rect::from_center(self.pos, self.size, self.size)
    }

    pub fn recorded_len(&self) -> usize {
        self.recording.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echo_replays_exact_samples_and_holds_final_position() {
        let mut rec = Recording::with_capacity(3);
        rec.push(FrameSample {
            pos: Vec2::new(10.0, 20.0),
            facing: Vec2::new(1.0, 0.0),
        });
        rec.push(FrameSample {
            pos: Vec2::new(15.0, 20.0),
            facing: Vec2::new(1.0, 0.0),
        });

        let mut echo = Echo::new(1, 0, rec);
        echo.sync_to_tick(0);
        assert_eq!(echo.pos, Vec2::new(10.0, 20.0));
        assert!(!echo.holding_final);

        echo.sync_to_tick(1);
        assert_eq!(echo.pos, Vec2::new(15.0, 20.0));
        assert!(!echo.holding_final);

        // Past end of early-rewound recording: remains anchored on final position
        echo.sync_to_tick(100);
        assert_eq!(echo.pos, Vec2::new(15.0, 20.0));
        assert!(echo.active);
        assert!(echo.holding_final);
    }

    #[test]
    fn empty_recording_yields_inactive_echo() {
        let mut echo = Echo::new(1, 0, Recording::default());
        assert!(!echo.active);
        echo.sync_to_tick(0);
        assert!(!echo.active);
    }
}
