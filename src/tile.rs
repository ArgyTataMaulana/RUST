use crate::math::{Rect, Vec2};

/// Default square tile size in world pixels.
pub const TILE_SIZE: f32 = 48.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileKind {
    Floor,
    Wall,
}

/// 2D grid of static floor and wall tiles stored in row-major order.
#[derive(Debug, Clone)]
pub struct TileMap {
    pub width: usize,
    pub height: usize,
    pub tile_size: f32,
    tiles: Vec<TileKind>,
}

impl TileMap {
    pub fn new(width: usize, height: usize, tile_size: f32) -> Self {
        Self {
            width,
            height,
            tile_size,
            tiles: vec![TileKind::Floor; width * height],
        }
    }

    pub fn set(&mut self, col: usize, row: usize, kind: TileKind) {
        if col < self.width && row < self.height {
            self.tiles[row * self.width + col] = kind;
        }
    }

    pub fn get(&self, col: usize, row: usize) -> TileKind {
        if col < self.width && row < self.height {
            self.tiles[row * self.width + col]
        } else {
            TileKind::Wall
        }
    }

    pub fn is_solid(&self, col: isize, row: isize) -> bool {
        if col < 0 || row < 0 || col >= self.width as isize || row >= self.height as isize {
            return true;
        }
        self.get(col as usize, row as usize) == TileKind::Wall
    }

    pub fn tile_rect(&self, col: usize, row: usize) -> Rect {
        Rect::new(
            col as f32 * self.tile_size,
            row as f32 * self.tile_size,
            self.tile_size,
            self.tile_size,
        )
    }

    pub fn tile_center(&self, col: usize, row: usize) -> Vec2 {
        self.tile_rect(col, row).center()
    }

    pub fn pixel_width(&self) -> f32 {
        self.width as f32 * self.tile_size
    }

    pub fn pixel_height(&self) -> f32 {
        self.height as f32 * self.tile_size
    }

    /// Returns `true` if `rect` overlaps any solid wall tile or lies outside the map bounds.
    pub fn collides_rect(&self, rect: Rect) -> bool {
        if rect.x < 0.0
            || rect.y < 0.0
            || rect.right() > self.pixel_width()
            || rect.bottom() > self.pixel_height()
        {
            return true;
        }

        let min_col = (rect.x / self.tile_size).floor() as isize;
        let max_col = ((rect.right() - 0.001) / self.tile_size).floor() as isize;
        let min_row = (rect.y / self.tile_size).floor() as isize;
        let max_row = ((rect.bottom() - 0.001) / self.tile_size).floor() as isize;

        for row in min_row..=max_row {
            for col in min_col..=max_col {
                if self.is_solid(col, row) {
                    return true;
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_and_bounds_collision() {
        let mut map = TileMap::new(4, 4, TILE_SIZE);
        map.set(2, 1, TileKind::Wall);

        // Open floor
        let open = Rect::from_center(map.tile_center(1, 1), 24.0, 24.0);
        assert!(!map.collides_rect(open));

        // Overlapping wall tile (2, 1)
        let hitting = Rect::from_center(map.tile_center(2, 1), 24.0, 24.0);
        assert!(map.collides_rect(hitting));

        // Out of bounds treated as solid
        let oob = Rect::new(-1.0, 10.0, 20.0, 20.0);
        assert!(map.collides_rect(oob));
    }

    #[test]
    fn tile_center_matches_expected_coordinates() {
        let map = TileMap::new(3, 3, 48.0);
        assert_eq!(map.tile_center(0, 0), Vec2::new(24.0, 24.0));
        assert_eq!(map.tile_center(2, 1), Vec2::new(120.0, 72.0));
    }
}
