use crate::echo::{Echo, FrameSample, Recording};
use crate::input::InputState;
use crate::level::Level;
use crate::levels::LEVELS;
use crate::math::Rect;
use crate::mechanisms::evaluate_mechanisms;
use crate::particles::ParticleSystem;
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
    pub particles: ParticleSystem,
    pub next_echo_id: usize,
    pub total_loops_used: usize,
    pub level_loops_used: usize,
    pub deaths: usize,
    pub screen_shake: f32,
    pub rewind_flash: f32,
    pub death_flash: f32,
    pub elapsed_visual: f32,
}

impl GameWorld {
    /// Creates a new campaign starting on the title screen with Level 1 loaded.
    pub fn new() -> Self {
        let level = Level::from_def(&LEVELS[0]).expect("built-in level 0 must be valid");
        let mut world = Self::from_level(level, 0);
        world.screen = GameScreen::Title;
        world
    }

    pub fn level_count() -> usize {
        LEVELS.len()
    }

    pub fn load_level(&mut self, idx: usize) {
        let clamped = idx % LEVELS.len();
        let level = Level::from_def(&LEVELS[clamped]).expect("built-in level must be valid");
        let max_ticks = (level.loop_duration / FIXED_DT).round().max(1.0) as usize;
        let spawn = level.spawn;
        self.current_level_idx = clamped;
        self.level = level;
        self.tick = 0;
        self.max_ticks = max_ticks;
        self.player = Player::new(spawn);
        self.current_recording = Recording::with_capacity(max_ticks);
        self.echoes.clear();
        self.particles.clear();
        self.next_echo_id = 1;
        self.level_loops_used = 1;
        self.screen_shake = 0.0;
        self.rewind_flash = 0.0;
        self.death_flash = 0.0;
        self.screen = GameScreen::Playing;
        self.refresh_mechanisms();
    }

    pub fn next_level(&mut self) {
        if self.current_level_idx + 1 < LEVELS.len() {
            self.load_level(self.current_level_idx + 1);
        } else {
            self.total_loops_used = 1;
            self.deaths = 0;
            self.load_level(0);
        }
    }

    pub fn prev_level(&mut self) {
        let prev = if self.current_level_idx == 0 {
            LEVELS.len() - 1
        } else {
            self.current_level_idx - 1
        };
        self.load_level(prev);
    }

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
            particles: ParticleSystem::default(),
            next_echo_id: 1,
            total_loops_used: 1,
            level_loops_used: 1,
            deaths: 0,
            screen_shake: 0.0,
            rewind_flash: 0.0,
            death_flash: 0.0,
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
        self.screen_shake = (self.screen_shake - FIXED_DT * 28.0).max(0.0);
        self.rewind_flash = (self.rewind_flash - FIXED_DT).max(0.0);
        self.death_flash = (self.death_flash - FIXED_DT).max(0.0);
        self.particles.update(FIXED_DT);
        if self.screen != GameScreen::Playing {
            return;
        }

        if input.reset_pressed {
            self.reset_level();
            return;
        }

        if input.rewind_pressed && self.tick > 0 {
            self.trigger_rewind();
            return;
        }

        // Sync existing echoes to the current loop tick
        for echo in &mut self.echoes {
            echo.sync_to_tick(self.tick);
        }

        // Evaluate pressure plates using echo + current player positions
        self.refresh_mechanisms();

        // Collect closed doors as dynamic solid obstacles
        let closed_doors: Vec<Rect> = self
            .level
            .doors
            .iter()
            .filter(|d| !d.is_open)
            .map(|d| d.rect)
            .collect();

        // Move the live player against static tilemap walls and closed doors
        let prev_pos = self.player.pos;
        self.player
            .move_and_collide(input, FIXED_DT, &self.level.map, &closed_doors);

        if self.tick % 3 == 0 && self.player.pos.distance_to(prev_pos) > 0.25 {
            self.particles
                .spawn_trail(self.player.pos, 5.0, 0.28, (0.20, 0.92, 1.0, 0.45));
        }
        if self.tick % 5 == 0 {
            for echo in &self.echoes {
                if echo.active && !echo.holding_final {
                    let color = match echo.color_index % 3 {
                        0 => (0.95, 0.35, 0.85, 0.32),
                        1 => (0.65, 0.45, 1.0, 0.32),
                        _ => (1.0, 0.72, 0.22, 0.32),
                    };
                    self.particles.spawn_trail(echo.pos, 4.0, 0.24, color);
                }
            }
        }

        // Re-evaluate plates after live player movement so visuals match this tick
        self.refresh_mechanisms();

        // Check active laser hazards — restart only the live attempt (preserve echoes)
        let player_bounds = self.player.bounds();
        if self.level.lasers.iter().any(|l| l.hits(player_bounds)) {
            self.on_player_killed();
            return;
        }

        // Check exit portal victory condition
        if self.level.portal.reached_by(player_bounds) {
            self.particles.spawn_burst(
                self.level.portal.rect.center(),
                24,
                190.0,
                5.0,
                (0.25, 1.0, 0.65, 0.95),
            );
            self.screen = if self.current_level_idx + 1 >= LEVELS.len() {
                GameScreen::AllComplete
            } else {
                GameScreen::LevelComplete
            };
            return;
        }

        // Record player transform for future echo playback
        self.current_recording.push(FrameSample {
            pos: self.player.pos,
            facing: self.player.facing,
        });

        self.tick += 1;

        if self.tick >= self.max_ticks {
            self.commit_recording_and_rewind();
        }
    }

    /// Manually locks in the current run as an echo and rewinds to tick 0.
    pub fn trigger_rewind(&mut self) {
        if self.current_recording.is_empty() {
            self.current_recording.push(FrameSample {
                pos: self.player.pos,
                facing: self.player.facing,
            });
        }
        self.commit_recording_and_rewind();
    }

    /// Clears all recorded echoes and restarts the active level from loop 1.
    pub fn reset_level(&mut self) {
        self.tick = 0;
        self.player.reset_to(self.level.spawn);
        self.current_recording.clear();
        self.echoes.clear();
        self.particles.clear();
        self.next_echo_id = 1;
        self.level_loops_used = 1;
        self.screen_shake = 0.0;
        self.rewind_flash = 0.0;
        self.death_flash = 0.0;
        self.screen = GameScreen::Playing;
        self.refresh_mechanisms();
    }

    /// Recomputes pressed state of all pressure plates across the live player
    /// and every active ghost echo, updating linked doors, lasers, and portal.
    pub fn refresh_mechanisms(&mut self) {
        let mut actors: Vec<Rect> = Vec::with_capacity(self.echoes.len() + 1);
        if self.player.alive {
            actors.push(self.player.bounds());
        }
        for echo in &self.echoes {
            if echo.active {
                actors.push(echo.bounds());
            }
        }
        evaluate_mechanisms(
            &actors,
            &mut self.level.plates,
            &mut self.level.doors,
            &mut self.level.lasers,
            &mut self.level.portal,
        );
    }

    /// Saves the current player run as a new ghost echo (evicting the oldest
    /// when `max_echoes` is reached) and restarts the loop timer at tick 0.
    fn commit_recording_and_rewind(&mut self) {
        self.rewind_flash = 0.24;
        self.screen_shake = self.screen_shake.max(4.0);
        self.particles
            .spawn_burst(self.player.pos, 14, 130.0, 4.0, (0.55, 0.75, 1.0, 0.85));
        let finished = std::mem::replace(
            &mut self.current_recording,
            Recording::with_capacity(self.max_ticks),
        );

        if !finished.is_empty() && self.level.max_echoes > 0 {
            if self.echoes.len() >= self.level.max_echoes {
                self.echoes.remove(0);
            }
            let id = self.next_echo_id;
            self.next_echo_id += 1;
            let color_index = (id - 1) % 3;
            self.echoes.push(Echo::new(id, color_index, finished));
        }

        self.tick = 0;
        self.player.reset_to(self.level.spawn);
        for echo in &mut self.echoes {
            echo.sync_to_tick(0);
        }
        self.level_loops_used += 1;
        self.total_loops_used += 1;
        self.refresh_mechanisms();
    }

    /// Discards the failed run without removing existing echoes so laser deaths stay forgiving.
    fn on_player_killed(&mut self) {
        self.death_flash = 0.35;
        self.screen_shake = self.screen_shake.max(8.0);
        self.particles
            .spawn_burst(self.player.pos, 20, 175.0, 4.5, (1.0, 0.24, 0.36, 0.95));
        self.deaths += 1;
        self.tick = 0;
        self.current_recording.clear();
        self.player.reset_to(self.level.spawn);
        for echo in &mut self.echoes {
            echo.sync_to_tick(0);
        }
        self.refresh_mechanisms();
    }
}
