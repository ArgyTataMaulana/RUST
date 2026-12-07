use crate::input::InputState;
use crate::math::{Rect, Vec2};
use crate::tile::TileMap;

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

    /// Moves the player along X then Y independently so pushing diagonally against
    /// a wall or closed door slides smoothly along the surface.
    pub fn move_and_collide(
        &mut self,
        input: InputState,
        dt: f32,
        map: &TileMap,
        solid_rects: &[Rect],
    ) {
        if !self.alive {
            return;
        }
        let delta = self.compute_displacement(input, dt);
        let size = self.size;

        let is_blocked = |candidate: Vec2| -> bool {
            let r = Rect::from_center(candidate, size, size);
            map.collides_rect(r) || solid_rects.iter().any(|s| r.overlaps(*s))
        };

        // Resolve X axis first
        let next_x = Vec2::new(self.pos.x + delta.x, self.pos.y);
        if !is_blocked(next_x) {
            self.pos.x = next_x.x;
        }

        // Resolve Y axis second
        let next_y = Vec2::new(self.pos.x, self.pos.y + delta.y);
        if !is_blocked(next_y) {
            self.pos.y = next_y.y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::{TileKind, TILE_SIZE};

    #[test]
    fn slides_along_wall_when_moving_diagonally() {
        let mut map = TileMap::new(5, 5, TILE_SIZE);
        // Vertical wall along column 2
        for row in 0..5 {
            map.set(2, row, TileKind::Wall);
        }

        let start = Vec2::new(TILE_SIZE * 2.0 - PLAYER_SIZE * 0.5 - 0.5, map.tile_center(1, 2).y);
        let mut player = Player::new(start);
        let input = InputState {
            move_x: 1.0,
            move_y: 1.0,
            ..Default::default()
        };

        player.move_and_collide(input, 1.0 / 60.0, &map, &[]);
        // X movement is blocked by the wall, Y still slides downward
        assert!((player.pos.x - start.x).abs() < 1e-4);
        assert!(player.pos.y > start.y);
    }

    #[test]
    fn dynamic_solid_rect_blocks_player() {
        let map = TileMap::new(5, 5, TILE_SIZE);
        let door = map.tile_rect(2, 1);
        let start = Vec2::new(door.x - PLAYER_SIZE * 0.5 - 0.5, door.center().y);
        let mut player = Player::new(start);
        let input = InputState {
            move_x: 1.0,
            ..Default::default()
        };

        player.move_and_collide(input, 1.0 / 60.0, &map, &[door]);
        assert!((player.pos.x - start.x).abs() < 1e-4);
    }
}
