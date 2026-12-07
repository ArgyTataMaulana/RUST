use std::fmt;

use crate::math::Vec2;
use crate::mechanisms::{Channel, Door, ExitPortal, LaserGate, PressurePlate};
use crate::tile::{TileKind, TileMap, TILE_SIZE};

/// Static level blueprint described using a human-readable ASCII tile grid.
#[derive(Debug, Clone, Copy)]
pub struct LevelDef {
    pub name: &'static str,
    pub hint: &'static str,
    pub loop_duration: f32,
    pub max_echoes: usize,
    pub ascii_map: &'static [&'static str],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LevelError {
    EmptyMap,
    InconsistentRowWidth { row: usize, expected: usize, got: usize },
    MissingSpawn,
    MissingExit,
    UnknownTile { row: usize, col: usize, ch: char },
}

impl fmt::Display for LevelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyMap => write!(f, "level map cannot be empty"),
            Self::InconsistentRowWidth { row, expected, got } => {
                write!(f, "row {row} width mismatch: expected {expected}, got {got}")
            }
            Self::MissingSpawn => write!(f, "level map is missing spawn tile 'S'"),
            Self::MissingExit => write!(f, "level map is missing exit portal 'E'"),
            Self::UnknownTile { row, col, ch } => {
                write!(f, "unknown tile '{ch}' at row {row}, col {col}")
            }
        }
    }
}

impl std::error::Error for LevelError {}

/// Parsed, runtime-ready puzzle level with map geometry and interactive objects.
#[derive(Debug, Clone)]
pub struct Level {
    pub name: String,
    pub hint: String,
    pub loop_duration: f32,
    pub max_echoes: usize,
    pub map: TileMap,
    pub spawn: Vec2,
    pub plates: Vec<PressurePlate>,
    pub doors: Vec<Door>,
    pub lasers: Vec<LaserGate>,
    pub portal: ExitPortal,
}

impl Level {
    /// Parses a `LevelDef` ASCII map into a playable `Level`.
    ///
    /// Legend:
    /// - `#`: Solid wall
    /// - `.`: Walkable floor
    /// - `S`: Player spawn
    /// - `E`: Exit portal
    /// - `a` / `b` / `c`: Pressure plate for channel 0 / 1 / 2
    /// - `A` / `B` / `C`: Door linked to channel 0 / 1 / 2
    /// - `1` / `2` / `3`: Laser gate linked to channel 0 / 1 / 2
    pub fn from_def(def: &LevelDef) -> Result<Self, LevelError> {
        let height = def.ascii_map.len();
        if height == 0 {
            return Err(LevelError::EmptyMap);
        }
        let width = def.ascii_map[0].chars().count();
        if width == 0 {
            return Err(LevelError::EmptyMap);
        }

        let mut map = TileMap::new(width, height, TILE_SIZE);
        let mut spawn: Option<Vec2> = None;
        let mut portal: Option<ExitPortal> = None;
        let mut plates = Vec::new();
        let mut doors = Vec::new();
        let mut lasers = Vec::new();

        for (row, line) in def.ascii_map.iter().enumerate() {
            let row_len = line.chars().count();
            if row_len != width {
                return Err(LevelError::InconsistentRowWidth {
                    row,
                    expected: width,
                    got: row_len,
                });
            }

            for (col, ch) in line.chars().enumerate() {
                let rect = map.tile_rect(col, row);
                match ch {
                    '#' => map.set(col, row, TileKind::Wall),
                    '.' | ' ' => {}
                    'S' => spawn = Some(rect.center()),
                    'E' => portal = Some(ExitPortal::new(rect, None)),
                    'a' => plates.push(PressurePlate::new(rect, Channel(0))),
                    'b' => plates.push(PressurePlate::new(rect, Channel(1))),
                    'c' => plates.push(PressurePlate::new(rect, Channel(2))),
                    'A' => doors.push(Door::new(rect, Channel(0))),
                    'B' => doors.push(Door::new(rect, Channel(1))),
                    'C' => doors.push(Door::new(rect, Channel(2))),
                    '1' => lasers.push(LaserGate::new(rect, Channel(0))),
                    '2' => lasers.push(LaserGate::new(rect, Channel(1))),
                    '3' => lasers.push(LaserGate::new(rect, Channel(2))),
                    other => return Err(LevelError::UnknownTile { row, col, ch: other }),
                }
            }
        }

        Ok(Self {
            name: def.name.to_string(),
            hint: def.hint.to_string(),
            loop_duration: def.loop_duration,
            max_echoes: def.max_echoes,
            map,
            spawn: spawn.ok_or(LevelError::MissingSpawn)?,
            plates,
            doors,
            lasers,
            portal: portal.ok_or(LevelError::MissingExit)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_ascii_level() {
        let def = LevelDef {
            name: "Test",
            hint: "Hold plate",
            loop_duration: 8.0,
            max_echoes: 2,
            ascii_map: &[
                "######",
                "#S.a.#",
                "###1##",
                "#.A.E#",
                "######",
            ],
        };
        let lvl = Level::from_def(&def).expect("level should parse");
        assert_eq!(lvl.map.width, 6);
        assert_eq!(lvl.map.height, 5);
        assert_eq!(lvl.plates.len(), 1);
        assert_eq!(lvl.doors.len(), 1);
        assert_eq!(lvl.lasers.len(), 1);
        assert_eq!(lvl.plates[0].channel, Channel(0));
    }

    #[test]
    fn rejects_missing_exit_and_bad_rows() {
        let no_exit = LevelDef {
            name: "Broken",
            hint: "",
            loop_duration: 5.0,
            max_echoes: 1,
            ascii_map: &["###", "#S#", "###"],
        };
        assert_eq!(Level::from_def(&no_exit).unwrap_err(), LevelError::MissingExit);

        let jagged = LevelDef {
            name: "Jagged",
            hint: "",
            loop_duration: 5.0,
            max_echoes: 1,
            ascii_map: &["####", "#SE#", "###"],
        };
        assert!(matches!(
            Level::from_def(&jagged).unwrap_err(),
            LevelError::InconsistentRowWidth { row: 2, .. }
        ));
    }
}
