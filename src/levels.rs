use crate::level::LevelDef;

/// Ordered campaign levels designed for a 16x11 grid (`TILE_SIZE = 48.0`).
pub const LEVELS: &[LevelDef] = &[
    LevelDef {
        name: "01. First Echo",
        hint: "Step on plate [A], press SPACE to spawn an Echo, then walk through the open door.",
        loop_duration: 8.0,
        max_echoes: 2,
        ascii_map: &[
            "################",
            "#.........#....#",
            "#..S......#....#",
            "#.........#....#",
            "#.........#....#",
            "#.........A..E.#",
            "#....a....#....#",
            "#.........#....#",
            "#.........#....#",
            "#.........#....#",
            "################",
        ],
    },
    LevelDef {
        name: "02. Double Lock",
        hint: "Use two Echoes to hold plates [A] and [B] at the same time.",
        loop_duration: 9.0,
        max_echoes: 2,
        ascii_map: &[
            "################",
            "#....a...#..#..#",
            "#........#..#..#",
            "#........#..#..#",
            "#........#..#..#",
            "#.S......A..B.E#",
            "#........#..#..#",
            "#........#..#..#",
            "#........#..#..#",
            "#....b...#..#..#",
            "################",
        ],
    },
    LevelDef {
        name: "03. Laser Corridor",
        hint: "Lasers kill on touch. Send an Echo to plate [A] to disable the beam, then wait for it.",
        loop_duration: 9.0,
        max_echoes: 2,
        ascii_map: &[
            "################",
            "#.......#......#",
            "#.S.....#..a...#",
            "#.......#......#",
            "#...#####......#",
            "#..............#",
            "#...#####..#####",
            "#.......#..1...#",
            "#.......#..1.E.#",
            "#.......#..1...#",
            "################",
        ],
    },
    LevelDef {
        name: "04. Relay Race",
        hint: "Chain Echoes: #1 unlocks [A] so #2 can reach plate [B], opening the exit for you.",
        loop_duration: 10.0,
        max_echoes: 3,
        ascii_map: &[
            "################",
            "#....#....#....#",
            "#.S..A..b.#....#",
            "#....#....#....#",
            "#....######....#",
            "#.........B..E.#",
            "#....######....#",
            "#....#....#....#",
            "#.a..#....#....#",
            "#....#....#....#",
            "################",
        ],
    },
    LevelDef {
        name: "05. Crossfire Vault",
        hint: "Disable laser [A] for Echo #2 to reach plate [C], then hold [B] with Echo #3.",
        loop_duration: 10.0,
        max_echoes: 3,
        ascii_map: &[
            "################",
            "#..a.#....##...#",
            "#....#....##...#",
            "#....1..c.##...#",
            "#....#######...#",
            "#.S.......C2.E.#",
            "#....#######...#",
            "#....#....##...#",
            "#..b.#....##...#",
            "#....#....##...#",
            "################",
        ],
    },
    LevelDef {
        name: "06. Grand Paradox",
        hint: "Finale: [A] opens top & kills laser 1, [B] opens bottom & kills laser 2, [C] unlocks E.",
        loop_duration: 10.0,
        max_echoes: 3,
        ascii_map: &[
            "################",
            "#a...#....##...#",
            "#....A..b.##...#",
            "#....#....##...#",
            "###.########...#",
            "#.S....1..2C.E.#",
            "###.########...#",
            "#....#....##...#",
            "#....B..c.##...#",
            "#....#....##...#",
            "################",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Level;
    use crate::tile::TileKind;

    #[test]
    fn all_campaign_levels_parse_and_are_enclosed() {
        assert_eq!(LEVELS.len(), 6);
        for (i, def) in LEVELS.iter().enumerate() {
            let lvl = Level::from_def(def)
                .unwrap_or_else(|e| panic!("level {} ({}) failed to parse: {e}", i + 1, def.name));
            assert_eq!(lvl.map.width, 16, "level {} width", def.name);
            assert_eq!(lvl.map.height, 11, "level {} height", def.name);
            for col in 0..lvl.map.width {
                assert_eq!(lvl.map.get(col, 0), TileKind::Wall);
                assert_eq!(lvl.map.get(col, lvl.map.height - 1), TileKind::Wall);
            }
            for row in 0..lvl.map.height {
                assert_eq!(lvl.map.get(0, row), TileKind::Wall);
                assert_eq!(lvl.map.get(lvl.map.width - 1, row), TileKind::Wall);
            }
        }
    }
}
