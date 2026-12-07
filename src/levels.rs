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
];
