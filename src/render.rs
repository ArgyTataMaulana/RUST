use echo_loop::mechanisms::Channel;
use echo_loop::tile::{TileKind, TileMap};
use echo_loop::world::GameWorld;
use macroquad::prelude::*;

pub const HUD_TOP_HEIGHT: f32 = 76.0;

pub const BG_COLOR: Color = Color::new(0.043, 0.059, 0.102, 1.0); // #0b0f1a
const FLOOR_COLOR: Color = Color::new(0.067, 0.094, 0.157, 1.0);
const GRID_LINE_COLOR: Color = Color::new(0.118, 0.165, 0.259, 0.65);
const WALL_BASE: Color = Color::new(0.114, 0.161, 0.267, 1.0);
const WALL_INNER: Color = Color::new(0.165, 0.235, 0.380, 1.0);
const WALL_BORDER: Color = Color::new(0.32, 0.50, 0.78, 0.75);

/// Returns a distinct neon palette color for puzzle channel `0`, `1`, or `2`.
pub fn channel_color(channel: Channel) -> Color {
    match channel.0 % 3 {
        0 => Color::new(0.18, 0.88, 1.0, 1.0),  // Cyan  (A / 1)
        1 => Color::new(1.0, 0.68, 0.18, 1.0),  // Amber (B / 2)
        _ => Color::new(0.86, 0.36, 1.0, 1.0),  // Violet(C / 3)
    }
}

/// Returns the human-readable label letter for a channel.
pub fn channel_label(channel: Channel) -> &'static str {
    match channel.0 % 3 {
        0 => "A",
        1 => "B",
        _ => "C",
    }
}

/// Computes the top-left screen origin that centers the active tilemap below the HUD bar.
pub fn map_origin(map: &TileMap) -> (f32, f32) {
    let ox = (screen_width() - map.pixel_width()) * 0.5;
    let oy = HUD_TOP_HEIGHT;
    (ox, oy)
}

/// Draws the arena backdrop, subtle grid lines, beveled walls, and spawn pad.
pub fn draw_tilemap(world: &GameWorld, ox: f32, oy: f32) {
    let map = &world.level.map;
    let ts = map.tile_size;
    let mw = map.pixel_width();
    let mh = map.pixel_height();

    // Outer neon frame glow
    draw_rectangle(ox - 4.0, oy - 4.0, mw + 8.0, mh + 8.0, Color::new(0.15, 0.45, 0.85, 0.18));
    draw_rectangle(ox, oy, mw, mh, FLOOR_COLOR);

    // Subtle floor grid
    for col in 0..=map.width {
        let x = ox + col as f32 * ts;
        draw_line(x, oy, x, oy + mh, 1.0, GRID_LINE_COLOR);
    }
    for row in 0..=map.height {
        let y = oy + row as f32 * ts;
        draw_line(ox, y, ox + mw, y, 1.0, GRID_LINE_COLOR);
    }

    // Solid beveled wall tiles
    for row in 0..map.height {
        for col in 0..map.width {
            if map.get(col, row) == TileKind::Wall {
                let x = ox + col as f32 * ts;
                let y = oy + row as f32 * ts;
                draw_rectangle(x, y, ts, ts, WALL_BASE);
                draw_rectangle(x + 4.0, y + 4.0, ts - 8.0, ts - 8.0, WALL_INNER);
                draw_rectangle_lines(x + 0.5, y + 0.5, ts - 1.0, ts - 1.0, 1.5, WALL_BORDER);
            }
        }
    }

    // Spawn pad indicator
    let sx = ox + world.level.spawn.x;
    let sy = oy + world.level.spawn.y;
    let pulse = 1.0 + (world.elapsed_visual * 3.0).sin() * 0.08;
    draw_circle_lines(sx, sy, 17.0 * pulse, 1.5, Color::new(0.2, 0.92, 1.0, 0.35));
    draw_circle(sx, sy, 4.0, Color::new(0.2, 0.92, 1.0, 0.45));
}

pub fn draw_world(world: &GameWorld) {
    clear_background(BG_COLOR);
    let (ox, oy) = map_origin(&world.level.map);
    draw_tilemap(world, ox, oy);
}
