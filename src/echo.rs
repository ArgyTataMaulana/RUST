use crate::math::Vec2;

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
