use std::f32::consts::{FRAC_PI_2, TAU};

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

fn draw_dashed_line(x1: f32, y1: f32, x2: f32, y2: f32, dash: f32, gap: f32, thickness: f32, color: Color) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < 1.0 {
        return;
    }
    let ux = dx / dist;
    let uy = dy / dist;
    let mut t = 0.0;
    while t < dist {
        let end = (t + dash).min(dist);
        draw_line(
            x1 + ux * t,
            y1 + uy * t,
            x1 + ux * end,
            y1 + uy * end,
            thickness,
            color,
        );
        t += dash + gap;
    }
}

/// Draws faint dashed channel wiring, pressure plates, doors, laser gates, and exit portal.
pub fn draw_mechanisms(world: &GameWorld, ox: f32, oy: f32) {
    let lvl = &world.level;
    let t = world.elapsed_visual;

    // 1. Subtle channel link lines from each plate to its linked doors & lasers
    for plate in &lvl.plates {
        let base = channel_color(plate.channel);
        let alpha = if plate.pressed { 0.42 } else { 0.14 };
        let wire_col = Color::new(base.r, base.g, base.b, alpha);
        let pc = plate.rect.center();

        for door in &lvl.doors {
            if door.channel == plate.channel {
                let dc = door.rect.center();
                draw_dashed_line(ox + pc.x, oy + pc.y, ox + dc.x, oy + dc.y, 7.0, 6.0, 1.5, wire_col);
            }
        }
        for laser in &lvl.lasers {
            if laser.channel == plate.channel {
                let lc = laser.rect.center();
                draw_dashed_line(ox + pc.x, oy + pc.y, ox + lc.x, oy + lc.y, 6.0, 7.0, 1.5, wire_col);
            }
        }
    }

    // 2. Pressure plates
    for plate in &lvl.plates {
        let c = channel_color(plate.channel);
        let r = plate.rect;
        let x = ox + r.x;
        let y = oy + r.y;

        if plate.pressed {
            draw_rectangle(x - 3.0, y - 3.0, r.w + 6.0, r.h + 6.0, Color::new(c.r, c.g, c.b, 0.25));
            draw_rectangle(x, y, r.w, r.h, Color::new(c.r, c.g, c.b, 0.78));
            draw_rectangle_lines(x, y, r.w, r.h, 2.5, WHITE);
        } else {
            draw_rectangle(x, y, r.w, r.h, Color::new(c.r, c.g, c.b, 0.16));
            draw_rectangle_lines(x, y, r.w, r.h, 2.0, c);
        }

        let lbl = channel_label(plate.channel);
        let text_col = if plate.pressed { BG_COLOR } else { c };
        draw_text(lbl, x + r.w * 0.5 - 5.0, y + r.h * 0.5 + 6.0, 20.0, text_col);
    }

    // 3. Doors
    for door in &lvl.doors {
        let c = channel_color(door.channel);
        let r = door.rect;
        let x = ox + r.x;
        let y = oy + r.y;

        if door.is_open {
            draw_rectangle(x + 2.0, y + 2.0, r.w - 4.0, r.h - 4.0, Color::new(c.r, c.g, c.b, 0.08));
            draw_rectangle_lines(
                x + 3.0,
                y + 3.0,
                r.w - 6.0,
                r.h - 6.0,
                1.5,
                Color::new(c.r, c.g, c.b, 0.45),
            );
        } else {
            draw_rectangle(x, y, r.w, r.h, Color::new(c.r * 0.45, c.g * 0.45, c.b * 0.45, 0.95));
            draw_rectangle(x + 6.0, y + 6.0, r.w - 12.0, r.h - 12.0, Color::new(c.r, c.g, c.b, 0.40));
            draw_rectangle_lines(x + 1.0, y + 1.0, r.w - 2.0, r.h - 2.0, 2.5, c);
            draw_text(
                channel_label(door.channel),
                x + r.w * 0.5 - 6.0,
                y + r.h * 0.5 + 7.0,
                22.0,
                WHITE,
            );
        }
    }

    // 4. Laser gates
    for laser in &lvl.lasers {
        let ch_col = channel_color(laser.channel);
        let r = laser.rect;
        let x = ox + r.x;
        let y = oy + r.y;

        if laser.is_active {
            let flicker = 0.72 + (t * 24.0 + x * 0.1).sin().abs() * 0.28;
            draw_rectangle(x, y, r.w, r.h, Color::new(1.0, 0.12, 0.26, 0.28 * flicker));
            // Vertical & horizontal energy beams
            let cx = x + r.w * 0.5;
            let cy = y + r.h * 0.5;
            draw_line(cx, y, cx, y + r.h, 5.0, Color::new(1.0, 0.18, 0.30, 0.92 * flicker));
            draw_line(cx, y, cx, y + r.h, 2.0, Color::new(1.0, 0.85, 0.88, flicker));
            draw_line(x + 4.0, cy, x + r.w - 4.0, cy, 2.0, Color::new(1.0, 0.25, 0.35, 0.65));
            // Channel emitter caps
            draw_rectangle(x + 12.0, y - 3.0, r.w - 24.0, 6.0, ch_col);
            draw_rectangle(x + 12.0, y + r.h - 3.0, r.w - 24.0, 6.0, ch_col);
        } else {
            draw_rectangle(x + 12.0, y - 3.0, r.w - 24.0, 5.0, Color::new(ch_col.r, ch_col.g, ch_col.b, 0.45));
            draw_rectangle(
                x + 12.0,
                y + r.h - 2.0,
                r.w - 24.0,
                5.0,
                Color::new(ch_col.r, ch_col.g, ch_col.b, 0.45),
            );
            draw_dashed_line(
                x + r.w * 0.5,
                y + 4.0,
                x + r.w * 0.5,
                y + r.h - 4.0,
                4.0,
                6.0,
                1.0,
                Color::new(0.4, 0.9, 0.7, 0.28),
            );
        }
    }

    // 5. Animated exit portal
    let pc = lvl.portal.rect.center();
    let px = ox + pc.x;
    let py = oy + pc.y;
    let portal_col = if lvl.portal.unlocked {
        Color::new(0.18, 1.0, 0.62, 1.0)
    } else {
        Color::new(0.45, 0.48, 0.58, 0.7)
    };
    let outer = 19.0 + (t * 4.5).sin() * 2.5;
    let inner = 11.0 + (t * 6.0 + 1.4).cos() * 2.0;
    draw_circle(px, py, outer + 5.0, Color::new(portal_col.r, portal_col.g, portal_col.b, 0.16));
    draw_circle_lines(px, py, outer, 2.5, portal_col);
    draw_circle_lines(px, py, inner, 2.0, WHITE);
    draw_circle(px, py, 5.0, portal_col);
}

fn echo_color(color_index: usize) -> Color {
    match color_index % 3 {
        0 => Color::new(0.95, 0.35, 0.85, 1.0), // Magenta
        1 => Color::new(0.65, 0.45, 1.0, 1.0),  // Violet
        _ => Color::new(1.0, 0.72, 0.22, 1.0),  // Amber
    }
}

pub fn draw_particles(world: &GameWorld, ox: f32, oy: f32) {
    for p in &world.particles.items {
        let ratio = p.alpha_ratio();
        let (r, g, b, a) = p.color;
        let col = Color::new(r, g, b, a * ratio);
        draw_circle(ox + p.pos.x, oy + p.pos.y, p.radius * ratio.max(0.25), col);
    }
}

pub fn draw_echoes(world: &GameWorld, ox: f32, oy: f32) {
    for (slot, echo) in world.echoes.iter().enumerate() {
        if !echo.active {
            continue;
        }
        let c = echo_color(echo.color_index);
        let x = ox + echo.pos.x;
        let y = oy + echo.pos.y;
        let half = echo.size * 0.5;

        // Soft holographic halo
        draw_circle(x, y, half + 6.0, Color::new(c.r, c.g, c.b, 0.16));
        draw_rectangle(
            x - half,
            y - half,
            echo.size,
            echo.size,
            Color::new(c.r, c.g, c.b, 0.42),
        );
        draw_rectangle_lines(
            x - half,
            y - half,
            echo.size,
            echo.size,
            2.0,
            Color::new(c.r, c.g, c.b, 0.92),
        );

        // Anchor ring when holding its final recorded position after early rewind
        if echo.holding_final {
            draw_circle_lines(x, y, half + 4.0, 1.2, Color::new(1.0, 1.0, 1.0, 0.45));
        }

        // Number badge (#1, #2, #3)
        let label = format!("#{}", slot + 1);
        draw_text(&label, x - 9.0, y + 5.0, 16.0, WHITE);
    }
}

pub fn draw_player(world: &GameWorld, ox: f32, oy: f32) {
    if !world.player.alive {
        return;
    }
    let p = &world.player;
    let x = ox + p.pos.x;
    let y = oy + p.pos.y;
    let half = p.size * 0.5;
    let cyan = Color::new(0.20, 0.94, 1.0, 1.0);

    // Outer neon bloom
    draw_circle(x, y, half + 9.0, Color::new(cyan.r, cyan.g, cyan.b, 0.18));
    draw_rectangle(x - half, y - half, p.size, p.size, Color::new(0.08, 0.60, 0.78, 1.0));
    draw_rectangle(x - half + 4.0, y - half + 4.0, p.size - 8.0, p.size - 8.0, cyan);
    draw_rectangle_lines(x - half, y - half, p.size, p.size, 2.0, WHITE);

    // Directional visor dot
    let vx = x + p.facing.x * 7.0;
    let vy = y + p.facing.y * 7.0;
    draw_circle(vx, vy, 3.2, BG_COLOR);

    // Segmented circular loop countdown ring around the live player
    let remaining = (1.0 - world.loop_progress()).clamp(0.0, 1.0);
    let segments = 24;
    let ring_r = half + 8.5;
    let ring_col = if remaining < 0.25 {
        Color::new(1.0, 0.28, 0.36, 0.92)
    } else if remaining < 0.5 {
        Color::new(1.0, 0.76, 0.22, 0.88)
    } else {
        Color::new(0.20, 0.94, 1.0, 0.78)
    };
    let lit = (remaining * segments as f32).ceil() as usize;
    for i in 0..lit {
        let a0 = -FRAC_PI_2 + (i as f32 / segments as f32) * TAU;
        let a1 = -FRAC_PI_2 + ((i + 1) as f32 / segments as f32) * TAU;
        draw_line(
            x + a0.cos() * ring_r,
            y + a0.sin() * ring_r,
            x + a1.cos() * ring_r,
            y + a1.sin() * ring_r,
            2.2,
            ring_col,
        );
    }
}

pub fn draw_world(world: &GameWorld) {
    clear_background(BG_COLOR);
    let (base_ox, base_oy) = map_origin(&world.level.map);
    let shake = world.screen_shake;
    let t = world.elapsed_visual;
    let ox = base_ox + (t * 95.0).sin() * shake;
    let oy = base_oy + (t * 127.0).cos() * shake;

    draw_tilemap(world, ox, oy);
    draw_mechanisms(world, ox, oy);
    draw_particles(world, ox, oy);
    draw_echoes(world, ox, oy);
    draw_player(world, ox, oy);

    // Subtle full-screen feedback flashes for time rewind & laser hazard hits
    if world.rewind_flash > 0.0 {
        let alpha = (world.rewind_flash / 0.24).clamp(0.0, 1.0) * 0.22;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.25, 0.85, 1.0, alpha));
    }
    if world.death_flash > 0.0 {
        let alpha = (world.death_flash / 0.35).clamp(0.0, 1.0) * 0.30;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(1.0, 0.16, 0.28, alpha));
    }
}
