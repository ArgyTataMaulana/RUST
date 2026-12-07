use crate::input::InputState;
use crate::math::{Rect, Vec2};

pub const PLAYER_SIZE: f32 = 28.0;
pub const PLAYER_SPEED: f32 = 210.0;

/// The live player-controlled runner in the current time loop.
#[derive(Debug, Clone)]
pub struct Player {
    pub pos: Vec2,
    pub size: f32,
    pub speed: f32,
    pub facing: Vec2,
    pub alive: bool,
}

impl Player {
    pub fn new(spawn: Vec2) -> Self {
        Self {
            pos: spawn,
            size: PLAYER_SIZE,
            speed: PLAYER_SPEED,
            facing: Vec2::new(1.0, 0.0),
            alive: true,
        }
    }

    pub fn bounds(&self) -> Rect {
        Rect::from_center(self.pos, self.size, self.size)
    }

    pub fn bounds_at(&self, pos: Vec2) -> Rect {
        Rect::from_center(pos, self.size, self.size)
    }

    /// Computes desired displacement for one fixed tick and updates facing direction.
    pub fn compute_displacement(&mut self, input: InputState, dt: f32) -> Vec2 {
        let dir = input.move_dir();
        if dir.length() > f32::EPSILON {
            self.facing = dir;
        }
        dir * (self.speed * dt)
    }

    pub fn reset_to(&mut self, spawn: Vec2) {
        self.pos = spawn;
        self.facing = Vec2::new(1.0, 0.0);
        self.alive = true;
    }
}
