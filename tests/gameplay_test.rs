use echo_loop::input::InputState;
use echo_loop::math::Vec2;
use echo_loop::world::{GameScreen, GameWorld};

/// Steers the live player toward `target` using standard directional inputs
/// until within `tolerance` pixels or `max_ticks` elapse.
fn walk_to(world: &mut GameWorld, target: Vec2, tolerance: f32, max_ticks: usize) {
    for _ in 0..max_ticks {
        if world.screen != GameScreen::Playing {
            return;
        }
        let diff = target - world.player.pos;
        if diff.length() <= tolerance {
            return;
        }
        let move_x = if diff.x.abs() > 2.0 { diff.x.signum() } else { 0.0 };
        let move_y = if diff.y.abs() > 2.0 { diff.y.signum() } else { 0.0 };
        world.step(InputState {
            move_x,
            move_y,
            ..Default::default()
        });
    }
}

#[test]
fn all_six_campaign_levels_load_cleanly() {
    assert_eq!(GameWorld::level_count(), 6);
    let mut world = GameWorld::new();
    assert_eq!(world.screen, GameScreen::Title);

    for idx in 0..GameWorld::level_count() {
        world.load_level(idx);
        assert_eq!(world.screen, GameScreen::Playing);
        assert_eq!(world.current_level_idx, idx);
        assert_eq!(world.tick, 0);
        assert!(world.echoes.is_empty());
    }
}

#[test]
fn recording_and_early_rewind_replays_exact_positions_and_holds() {
    let mut world = GameWorld::new();
    world.load_level(0);

    let mut expected_positions = Vec::new();
    for _ in 0..30 {
        world.step(InputState {
            move_x: 1.0,
            ..Default::default()
        });
        expected_positions.push(world.player.pos);
    }

    // Trigger manual early rewind (Space)
    world.step(InputState {
        rewind_pressed: true,
        ..Default::default()
    });
    assert_eq!(world.echoes.len(), 1);
    assert_eq!(world.tick, 0);
    assert!(world.rewind_flash > 0.0);

    // Every replayed tick matches the recorded position verbatim
    for (t, &expected) in expected_positions.iter().enumerate() {
        world.step(InputState::default());
        assert_eq!(
            world.echoes[0].pos, expected,
            "echo position drifted at tick {t}"
        );
        assert!(!world.echoes[0].holding_final);
    }

    // Past the end of an early-rewound recording, echo anchors on its final spot
    let final_pos = *expected_positions.last().unwrap();
    for _ in 0..20 {
        world.step(InputState::default());
        assert_eq!(world.echoes[0].pos, final_pos);
        assert!(world.echoes[0].holding_final);
    }
}

#[test]
fn level_1_solved_by_cooperating_with_echo() {
    let mut world = GameWorld::new();
    world.load_level(0); // 01. First Echo

    assert!(!world.level.doors[0].is_open, "door A must start closed");
    let plate_a = world.level.plates[0].rect.center();
    let before_door = world.level.map.tile_center(9, 5);
    let exit_center = world.level.portal.rect.center();

    // Loop 1: walk onto plate [A], then lock in Echo #1 early
    walk_to(&mut world, plate_a, 4.0, 240);
    assert!(world.level.plates[0].pressed);
    assert!(world.level.doors[0].is_open);

    world.step(InputState {
        rewind_pressed: true,
        ..Default::default()
    });
    assert_eq!(world.echoes.len(), 1);

    // Loop 2: approach door A, wait for Echo #1 to hold plate [A], then enter portal
    walk_to(&mut world, before_door, 4.0, 240);
    for _ in 0..240 {
        if world.level.doors[0].is_open {
            break;
        }
        world.step(InputState::default());
    }
    assert!(
        world.level.doors[0].is_open,
        "Echo #1 should hold plate [A] open"
    );

    walk_to(&mut world, exit_center, 6.0, 240);
    assert_eq!(world.screen, GameScreen::LevelComplete);
}

#[test]
fn level_3_laser_kills_player_and_echo_disables_it() {
    let mut world = GameWorld::new();
    world.load_level(2); // 03. Laser Corridor

    // Spawn 1 echo first to prove laser death preserves existing echoes
    world.step(InputState {
        move_y: 1.0,
        ..Default::default()
    });
    world.step(InputState {
        rewind_pressed: true,
        ..Default::default()
    });
    assert_eq!(world.echoes.len(), 1);

    // Walk into active laser at col 11, row 8
    let wp_corridor_left = world.level.map.tile_center(2, 5);
    let wp_corridor_turn = world.level.map.tile_center(9, 5);
    let wp_before_laser = world.level.map.tile_center(9, 8);
    let wp_laser = world.level.map.tile_center(11, 8);

    walk_to(&mut world, wp_corridor_left, 4.0, 200);
    walk_to(&mut world, wp_corridor_turn, 4.0, 240);
    walk_to(&mut world, wp_before_laser, 4.0, 200);
    for _ in 0..120 {
        if world.deaths > 0 {
            break;
        }
        world.step(InputState {
            move_x: 1.0,
            ..Default::default()
        });
    }
    assert_eq!(world.deaths, 1, "active laser should kill player");
    assert_eq!(world.echoes.len(), 1, "existing echoes must survive laser reset");
    assert_eq!(world.tick, 0, "laser death restarts loop at tick 0");
    assert!(world.death_flash > 0.0);

    // Now reset level and solve it properly using Echo #1 on plate [A]
    world.reset_level();
    let wp_plate_col = world.level.map.tile_center(11, 5);
    let plate_a = world.level.plates[0].rect.center();
    let exit_center = world.level.portal.rect.center();

    // Loop 1: send Echo #1 to plate [A]
    walk_to(&mut world, wp_corridor_left, 4.0, 200);
    walk_to(&mut world, wp_plate_col, 4.0, 260);
    walk_to(&mut world, plate_a, 4.0, 200);
    assert!(world.level.plates[0].pressed);
    assert!(world.level.lasers.iter().all(|l| !l.is_active));

    world.step(InputState {
        rewind_pressed: true,
        ..Default::default()
    });
    assert_eq!(world.echoes.len(), 1);

    // Loop 2: move to just left of the laser, wait for Echo #1 to disable it, then cross
    walk_to(&mut world, wp_corridor_left, 4.0, 200);
    walk_to(&mut world, wp_corridor_turn, 4.0, 240);
    walk_to(&mut world, wp_before_laser, 4.0, 200);
    for _ in 0..300 {
        if world.level.lasers.iter().all(|l| !l.is_active) {
            break;
        }
        world.step(InputState::default());
    }
    assert!(
        world.level.lasers.iter().all(|l| !l.is_active),
        "Echo #1 must deactivate laser gate"
    );

    walk_to(&mut world, wp_laser, 4.0, 120);
    walk_to(&mut world, exit_center, 6.0, 120);
    assert_eq!(world.deaths, 1, "crossing disabled laser must be safe");
    assert_eq!(world.screen, GameScreen::LevelComplete);
}
