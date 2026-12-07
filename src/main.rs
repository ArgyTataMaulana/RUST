mod render;
mod ui;

use echo_loop::input::InputState;
use echo_loop::world::{GameScreen, GameWorld, FIXED_DT};
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "ECHO-LOOP".to_owned(),
        window_width: 960,
        window_height: 640,
        window_resizable: false,
        ..Default::default()
    }
}

fn sample_movement() -> (f32, f32) {
    let mut mx = 0.0;
    let mut my = 0.0;
    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
        mx -= 1.0;
    }
    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        mx += 1.0;
    }
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        my -= 1.0;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        my += 1.0;
    }
    (mx, my)
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut world = GameWorld::new();
    let mut accumulator = 0.0_f32;
    let mut pending_rewind = false;
    let mut pending_reset = false;

    loop {
        // Screen-level navigation shortcuts
        match world.screen {
            GameScreen::Title => {
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    world.screen = GameScreen::Playing;
                    accumulator = 0.0;
                }
            }
            GameScreen::Playing => {
                if is_key_pressed(KeyCode::Escape) {
                    world.toggle_pause();
                } else if is_key_pressed(KeyCode::N) {
                    world.next_level();
                    accumulator = 0.0;
                } else if is_key_pressed(KeyCode::P) {
                    world.prev_level();
                    accumulator = 0.0;
                } else {
                    pending_rewind |= is_key_pressed(KeyCode::Space);
                    pending_reset |= is_key_pressed(KeyCode::R);
                }
            }
            GameScreen::Paused => {
                if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Enter) {
                    world.toggle_pause();
                } else if is_key_pressed(KeyCode::R) {
                    world.reset_level();
                    accumulator = 0.0;
                }
            }
            GameScreen::LevelComplete | GameScreen::AllComplete => {
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    world.next_level();
                    accumulator = 0.0;
                } else if is_key_pressed(KeyCode::R) {
                    world.reset_level();
                    accumulator = 0.0;
                }
            }
        }

        // Fixed 60 Hz simulation accumulator (clamped to avoid spiral of death)
        let frame_dt = get_frame_time().min(0.1);
        accumulator += frame_dt;
        let (move_x, move_y) = sample_movement();

        while accumulator >= FIXED_DT {
            let input = InputState {
                move_x,
                move_y,
                rewind_pressed: std::mem::take(&mut pending_rewind),
                reset_pressed: std::mem::take(&mut pending_reset),
            };
            world.step(input);
            accumulator -= FIXED_DT;
        }

        render::draw_world(&world);
        ui::draw_ui(&world);

        next_frame().await;
    }
}
