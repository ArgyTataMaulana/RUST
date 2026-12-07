use echo_loop::world::{GameScreen, GameWorld};
use macroquad::prelude::*;

const PANEL_BG: Color = Color::new(0.055, 0.078, 0.133, 0.96);
const PANEL_BORDER: Color = Color::new(0.20, 0.36, 0.58, 0.75);
const TEXT_MUTED: Color = Color::new(0.68, 0.76, 0.88, 1.0);
const CYAN: Color = Color::new(0.20, 0.94, 1.0, 1.0);

fn draw_centered_text(text: &str, y: f32, font_size: f32, color: Color) {
    let dims = measure_text(text, None, font_size as u16, 1.0);
    draw_text(text, (screen_width() - dims.width) * 0.5, y, font_size, color);
}

/// Draws the top status bar (level name, timer progress bar, echo slots, hint)
/// and the bottom keyboard shortcut strip.
pub fn draw_hud(world: &GameWorld) {
    let w = screen_width();
    let h = screen_height();

    // Top HUD bar
    draw_rectangle(0.0, 0.0, w, 70.0, PANEL_BG);
    draw_line(0.0, 70.0, w, 70.0, 1.5, PANEL_BORDER);

    // Left: Level title & loop count
    draw_text(&world.level.name, 22.0, 29.0, 25.0, WHITE);
    let meta = format!(
        "LEVEL {}/{}  |  LOOP #{}",
        world.current_level_idx + 1,
        GameWorld::level_count(),
        world.level_loops_used
    );
    draw_text(&meta, 22.0, 49.0, 15.0, TEXT_MUTED);

    // Center: Loop countdown bar
    let bar_w = 270.0;
    let bar_h = 16.0;
    let bar_x = (w - bar_w) * 0.5;
    let bar_y = 20.0;
    let remaining_ratio = (1.0 - world.loop_progress()).clamp(0.0, 1.0);
    let bar_col = if remaining_ratio < 0.25 {
        Color::new(1.0, 0.28, 0.36, 1.0)
    } else if remaining_ratio < 0.5 {
        Color::new(1.0, 0.76, 0.22, 1.0)
    } else {
        CYAN
    };

    draw_rectangle(bar_x, bar_y, bar_w, bar_h, Color::new(0.11, 0.15, 0.24, 1.0));
    draw_rectangle(bar_x, bar_y, bar_w * remaining_ratio, bar_h, bar_col);
    draw_rectangle_lines(bar_x, bar_y, bar_w, bar_h, 1.5, PANEL_BORDER);

    let timer_label = format!("LOOP TIMER  {:.1}s", world.time_remaining());
    draw_centered_text(&timer_label, 52.0, 16.0, bar_col);

    // Right: Active echo slots visual pips
    let max_echoes = world.level.max_echoes;
    let active = world.echoes.len();
    let slot_label = format!("ECHOES  {}/{}", active, max_echoes);
    draw_text(&slot_label, w - 188.0, 26.0, 16.0, TEXT_MUTED);
    for i in 0..max_echoes {
        let sx = w - 188.0 + i as f32 * 34.0;
        let sy = 36.0;
        if i < active {
            let pip_col = match world.echoes[i].color_index % 3 {
                0 => Color::new(0.95, 0.35, 0.85, 1.0),
                1 => Color::new(0.65, 0.45, 1.0, 1.0),
                _ => Color::new(1.0, 0.72, 0.22, 1.0),
            };
            draw_rectangle(sx, sy, 26.0, 18.0, pip_col);
            draw_text(&format!("{}", i + 1), sx + 9.0, sy + 14.0, 15.0, WHITE);
        } else {
            draw_rectangle(sx, sy, 26.0, 18.0, Color::new(0.12, 0.16, 0.25, 1.0));
            draw_rectangle_lines(sx, sy, 26.0, 18.0, 1.2, PANEL_BORDER);
        }
    }

    // Bottom hint & keybindings bar (two centered lines so text never overlaps)
    draw_rectangle(0.0, h - 36.0, w, 36.0, PANEL_BG);
    draw_line(0.0, h - 36.0, w, h - 36.0, 1.0, PANEL_BORDER);
    draw_centered_text(
        &world.level.hint,
        h - 20.0,
        15.0,
        Color::new(0.75, 0.90, 1.0, 0.95),
    );
    draw_centered_text(
        "[WASD / Arrows] Move   |   [SPACE] Spawn Echo & Rewind   |   [R] Reset   |   [P / N] Prev / Next Level   |   [ESC] Pause",
        h - 5.0,
        13.0,
        TEXT_MUTED,
    );
}

fn draw_modal_card(title: &str, subtitle: &str, accent: Color, lines: &[String], footer: &str) {
    let w = screen_width();
    let h = screen_height();
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.03, 0.07, 0.78));

    let card_w = 540.0;
    let card_h = 260.0 + lines.len() as f32 * 26.0;
    let cx = (w - card_w) * 0.5;
    let cy = (h - card_h) * 0.5;

    draw_rectangle(cx - 4.0, cy - 4.0, card_w + 8.0, card_h + 8.0, Color::new(accent.r, accent.g, accent.b, 0.16));
    draw_rectangle(cx, cy, card_w, card_h, PANEL_BG);
    draw_rectangle_lines(cx, cy, card_w, card_h, 2.0, accent);

    draw_centered_text(title, cy + 68.0, 46.0, accent);
    draw_centered_text(subtitle, cy + 104.0, 19.0, TEXT_MUTED);
    draw_line(cx + 46.0, cy + 124.0, cx + card_w - 46.0, cy + 124.0, 1.0, PANEL_BORDER);

    for (i, line) in lines.iter().enumerate() {
        draw_centered_text(line, cy + 162.0 + i as f32 * 28.0, 18.0, WHITE);
    }

    draw_centered_text(footer, cy + card_h - 32.0, 19.0, accent);
}

pub fn draw_ui(world: &GameWorld) {
    draw_hud(world);

    let blink = (world.elapsed_visual * 3.2).sin() > -0.25;

    match world.screen {
        GameScreen::Playing => {}
        GameScreen::Title => {
            let lines = vec![
                "Cooperate with past ghost clones of yourself.".to_string(),
                "Move with WASD or Arrow keys.".to_string(),
                "Press SPACE to lock an Echo and rewind early.".to_string(),
                "Hold pressure plates to open doors & disable lasers.".to_string(),
            ];
            let footer = if blink { "PRESS [ENTER] TO START" } else { "" };
            draw_modal_card(
                "ECHO-LOOP",
                "2D TIME-CLONE PUZZLE GAME  |  6 LEVELS",
                CYAN,
                &lines,
                footer,
            );
        }
        GameScreen::Paused => {
            let lines = vec![
                format!("Current Level: {}", world.level.name),
                "[ESC] or [ENTER] to Resume".to_string(),
                "[R] to Reset All Echoes".to_string(),
            ];
            draw_modal_card(
                "PAUSED",
                "TIMELINE FROZEN",
                Color::new(1.0, 0.72, 0.22, 1.0),
                &lines,
                "TAKE A BREATH — PLAN YOUR NEXT LOOP",
            );
        }
        GameScreen::LevelComplete => {
            let lines = vec![
                format!("Cleared: {}", world.level.name),
                format!("Loops used this level: {}", world.level_loops_used),
                format!("Active Echoes: {}", world.echoes.len()),
            ];
            let footer = if blink {
                "PRESS [ENTER] FOR NEXT LEVEL"
            } else {
                ""
            };
            draw_modal_card(
                "TIMELINE SYNCED",
                "LEVEL COMPLETE",
                Color::new(0.18, 1.0, 0.62, 1.0),
                &lines,
                footer,
            );
        }
        GameScreen::AllComplete => {
            let lines = vec![
                "All 6 paradox vaults cleared!".to_string(),
                format!("Total Loops Used: {}", world.total_loops_used),
                format!("Laser Resets: {}", world.deaths),
            ];
            let footer = if blink {
                "PRESS [ENTER] TO PLAY AGAIN"
            } else {
                ""
            };
            draw_modal_card(
                "PARADOX MASTER",
                "CAMPAIGN COMPLETE",
                Color::new(0.86, 0.42, 1.0, 1.0),
                &lines,
                footer,
            );
        }
    }
}
