use crate::math::Vec2;

/// Snapshot of player input sampled once per fixed simulation tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct InputState {
    pub move_x: f32,
    pub move_y: f32,
    pub rewind_pressed: bool,
    pub reset_pressed: bool,
}

impl InputState {
    /// Returns a normalized 2D movement direction so diagonal speed matches cardinal speed.
    pub fn move_dir(self) -> Vec2 {
        Vec2::new(self.move_x, self.move_y).normalized()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_input_is_normalized() {
        let input = InputState {
            move_x: 1.0,
            move_y: 1.0,
            ..Default::default()
        };
        let dir = input.move_dir();
        assert!((dir.length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn zero_input_yields_zero_vector() {
        assert_eq!(InputState::default().move_dir(), Vec2::ZERO);
    }
}
