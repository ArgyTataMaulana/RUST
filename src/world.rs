use crate::echo::{Echo, FrameSample, Recording};
use crate::input::InputState;
use crate::level::Level;
use crate::player::Player;

/// Fixed 60 Hz simulation timestep for deterministic echo playback.
pub const FIXED_DT: f32 = 1.0 / 60.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameScreen {
    Title,
    Playing,
    Paused,
    LevelComplete,
    AllComplete,
}

/// Authoritative runtime state for the active puzzle level and time-loop history.
#[derive(Debug, Clone)]
pub struct GameWorld {
    pub screen: GameScreen,
    pub current_level_idx: usize,
    pub level: Level,
    pub tick: usize,
    pub max_ticks: usize,
    pub player: Player,
    pub current_recording: Recording,
    pub echoes: Vec<Echo>,
    pub next_echo_id: usize,
    pub total_loops_used: usize,
    pub level_loops_used: usize,
    pub elapsed_visual: f32,
}

impl GameWorld {
    pub fn from_level(level: Level, level_idx: usize) -> Self {
        let max_ticks = (level.loop_duration / FIXED_DT).round().max(1.0) as usize;
        let spawn = level.spawn;
        Self {
            screen: GameScreen::Playing,
            current_level_idx: level_idx,
            level,
            tick: 0,
            max_ticks,
            player: Player::new(spawn),
            current_recording: Recording::with_capacity(max_ticks),
            echoes: Vec::new(),
            next_echo_id: 1,
            total_loops_used: 1,
            level_loops_used: 1,
            elapsed_visual: 0.0,
        }
    }

    pub fn time_remaining(&self) -> f32 {
        self.max_ticks.saturating_sub(self.tick) as f32 * FIXED_DT
    }

    pub fn loop_progress(&self) -> f32 {
        (self.tick as f32 / self.max_ticks as f32).clamp(0.0, 1.0)
    }

    pub fn toggle_pause(&mut self) {
        self.screen = match self.screen {
            GameScreen::Playing => GameScreen::Paused,
            GameScreen::Paused => GameScreen::Playing,
            other => other,
        };
    }

    /// Advances the simulation by exactly one fixed 60 Hz tick.
    pub fn step(&mut self, input: InputState) {
        self.elapsed_visual += FIXED_DT;
        if self.screen != GameScreen::Playing {
            return;
        }

        // Sync existing echoes to the current loop tick
        for echo in &mut self.echoes {
            echo.sync_to_tick(self.tick);
        }

        // Move the live player against static tilemap walls
        self.player
            .move_and_collide(input, FIXED_DT, &self.level.map, &[]);

        // Record player transform for future echo playback
        self.current_recording.push(FrameSample {
            pos: self.player.pos,
            facing: self.player.facing,
        });

        self.tick += 1;
    }
}
