use exact_game::{Environment, InputEvent, PointerPhase, Sim, Sprite, Transform, Vec3, sim_with_art};
use parashooter_logic::{
    Canopy, Fallen,
    ARMOUR_HITS, Cause,
    BOMBER_EVERY, Chute, FOES, Foe, Crate, DAY_S, Bomb, Bomber, Bonus, CALM_S, GROUND_Y, Trooper, WAVE_S, spawn_bomb, spawn_crate, Heli, Missile, Options, PIVOT, Parashooter, Quad, Rotor, Run, Shot, Wreck, spawn_quad, spawn_trooper};

fn start() -> Sim<Parashooter> {
    let mut game: Sim<Parashooter> = sim_with_art!(Options {
        seed: 7,
        ..Options::default()
    })
    .unwrap();
    game.viewport(400.0, 800.0);
    game
}

fn finger(game: &mut Sim<Parashooter>, phase: PointerPhase, x: f32, y: f32) {
    game.input(InputEvent::Pointer {
        id: 1,
        phase,
        x,
        y,
        dx: 0.0,
        dy: 0.0,
        buttons: 0,
        at_ms: 0.0,
        player: 0,
    });
}

/// Land Troopers at these places, before the first helicopter arrives.
fn land(game: &mut Sim<Parashooter>, xs: &[f32]) {
    for &x in xs {
        spawn_trooper(game.world_mut(), Vec3::new(x, GROUND_Y + 0.5, 0.0));
    }
    game.run(500.0);
}

fn shots(game: &Sim<Parashooter>) -> u32 {
    game.world().count::<Shot>(|_| true)
}

#[test]
fn three_landed_on_each_side_is_survivable() {
    let mut game = start();
    land(&mut game, &[-1.5, -2.5, -3.5, 1.5, 2.5, 3.5]);
    let run = game.world().resource::<Run>();
    assert_eq!((run.left, run.right, run.over), (3, 3, false));
}

#[test]
fn a_fourth_landed_on_one_side_storms_the_turret_and_ends_the_run() {
    let mut game = start();
    land(&mut game, &[-1.5, -2.0, -2.5, -3.5]);
    {
        let run = game.world().resource::<Run>();
        assert!(run.storm.is_some() && !run.over, "they still have to reach and mine it");
    }
    game.run(8000.0);
    let run = game.world().resource::<Run>();
    assert_eq!((run.over, run.cause), (true, Cause::Storm));
}

#[test]
fn a_new_seed_starts_a_fresh_run() {
    use exact_game::Value;
    let mut game = start();
    land(&mut game, &[1.5, 2.0, 2.5, 3.5]);
    game.bind(&[Value::Number(8.0), Value::Bool(false)], None)
        .unwrap();
    let run = game.world().resource::<Run>();
    assert_eq!((run.right, run.over), (0, false));
}

#[test]
fn the_turret_fires_only_while_touched() {
    let mut game = start();
    game.run(300.0);
    assert_eq!(shots(&game), 0);
    finger(&mut game, PointerPhase::Down, 200.0, 100.0);
    game.run(300.0);
    let fired = shots(&game);
    assert!(fired > 0);
    finger(&mut game, PointerPhase::Up, 200.0, 100.0);
    game.run(300.0);
    assert!(shots(&game) <= fired);
    game.run(2000.0);
    assert_eq!(shots(&game), 0, "shots leave the sky");
}

#[test]
fn the_barrels_fire_in_turn() {
    let mut game = start();
    finger(&mut game, PointerPhase::Down, 200.0, 100.0);
    game.run(300.0);
    let world = game.world();
    let mut xs = Vec::new();
    for (_, (pose, _)) in world.query::<(&Transform, &Shot)>().iter() {
        xs.push(pose.position.x);
    }
    assert_eq!(xs.len(), 2);
    assert!(xs[0] * xs[1] < 0.0, "one round from each barrel, either side of the aim: {xs:?}");
}

#[test]
fn a_shot_at_the_finger_kills_a_trooper_there() {
    let mut game = start();
    // (2.5, 10) in the world is (300, 400) on this 400 x 800 screen.
    spawn_trooper(game.world_mut(), Vec3::new(2.5, 10.3, 0.0));
    finger(&mut game, PointerPhase::Down, 300.0, 400.0);
    game.run(700.0);
    assert_eq!(game.world().resource::<Run>().score, 10);
}

#[test]
fn a_helicopter_drops_a_trooper_that_lands() {
    let mut game = start();
    game.run(20_000.0);
    let run = game.world().resource::<Run>();
    assert!(run.left + run.right > 0);
}

#[test]
fn a_shot_destroys_a_missile_for_its_points() {
    let mut game = start();
    game.world_mut().spawn((
        Transform::at(0.0, 16.0, 0.0),
        Missile {
            velocity_x: 0.0,
            points: 40,
            reach: [0.8, 0.3],
            ..Missile::default()
        },
    ));
    finger(&mut game, PointerPhase::Down, 200.0, 100.0);
    game.run(700.0);
    assert_eq!(game.world().resource::<Run>().score, 40);
}

#[test]
fn missiles_cross_the_sky_from_the_second_wave() {
    let mut game = start();
    let missiles = |game: &Sim<Parashooter>| game.world().count::<Missile>(|_| true);
    survive(&mut game, WAVE_S + CALM_S - 0.5);
    assert_eq!(missiles(&game), 0);
    survive(&mut game, 1.0);
    assert!(missiles(&game) >= 1);
}

#[test]
fn a_shot_destroys_a_helicopter() {
    let mut game = start();
    game.world_mut().spawn((
        Transform::at(0.0, 16.0, 0.0),
        Heli {
            drops: [3.0; 3],
            load: 1,
            ..Heli::default()
        },
    ));
    finger(&mut game, PointerPhase::Down, 200.0, 100.0);
    game.run(700.0);
    assert_eq!(game.world().resource::<Run>().score, 20);
}

#[test]
fn a_parachute_hit_crushes_a_landed_trooper_below() {
    let mut game = start();
    // Landed in the first slot of the line, so it stays put.
    land(&mut game, &[2.6]);
    // The shot at (2.2, 10) meets the parachute's edge, clear of the body.
    spawn_trooper(game.world_mut(), Vec3::new(2.6, 9.6, 0.0));
    finger(&mut game, PointerPhase::Down, 288.0, 400.0);
    game.run(50.0);
    finger(&mut game, PointerPhase::Up, 288.0, 400.0);
    game.run(1500.0);
    let run = game.world().resource::<Run>();
    assert_eq!((run.right, run.score), (0, 10 + 30));
}

#[test]
fn combo_multiplies_points() {
    let mut game = start();
    game.world_mut().resource_mut::<Run>().streak = 3;
    spawn_trooper(game.world_mut(), Vec3::new(2.5, 10.3, 0.0));
    finger(&mut game, PointerPhase::Down, 300.0, 400.0);
    game.run(50.0);
    finger(&mut game, PointerPhase::Up, 300.0, 400.0);
    game.run(700.0);
    assert_eq!(game.world().resource::<Run>().score, 20);
}

#[test]
fn a_miss_resets_combo() {
    let mut game = start();
    game.world_mut().resource_mut::<Run>().streak = 9;
    finger(&mut game, PointerPhase::Down, 200.0, 100.0);
    game.run(50.0);
    finger(&mut game, PointerPhase::Up, 200.0, 100.0);
    game.run(1500.0);
    assert_eq!(game.world().resource::<Run>().combo(), 1);
}

#[test]
fn holding_fire_through_a_kill_keeps_combo() {
    let mut game = start();
    game.world_mut().resource_mut::<Run>().streak = 3;
    spawn_trooper(game.world_mut(), Vec3::new(2.5, 10.3, 0.0));
    finger(&mut game, PointerPhase::Down, 300.0, 400.0);
    game.run(600.0);
    finger(&mut game, PointerPhase::Up, 300.0, 400.0);
    game.run(1500.0);
    let run = game.world().resource::<Run>();
    assert_eq!((run.streak, run.score), (4, 20));
}

#[test]
fn holding_fire_at_empty_sky_after_a_kill_resets_combo() {
    let mut game = start();
    spawn_trooper(game.world_mut(), Vec3::new(2.5, 10.3, 0.0));
    finger(&mut game, PointerPhase::Down, 300.0, 400.0);
    game.run(2000.0);
    assert_eq!(game.world().resource::<Run>().streak, 0);
}

/// Play on for this long, clearing Landed Troopers so the Run cannot end.
fn survive(game: &mut Sim<Parashooter>, seconds: f32) {
    for _ in 0..(seconds * 10.0) as u32 {
        game.run(100.0);
        let mut run = game.world_mut().resource_mut::<Run>();
        (run.left, run.right) = (0, 0);
    }
}

fn helis(game: &Sim<Parashooter>) -> Vec<exact_game::Entity> {
    game.world().query::<&Heli>().iter().map(|(e, _)| e).collect()
}

#[test]
fn the_calm_after_a_wave_sends_no_helicopters() {
    let mut game = start();
    survive(&mut game, WAVE_S + 0.1);
    let before = helis(&game);
    survive(&mut game, CALM_S - 0.2);
    assert!(helis(&game).iter().all(|e| before.contains(e)));
    survive(&mut game, 3.0);
    assert!(helis(&game).iter().any(|e| !before.contains(e)));
}

#[test]
fn the_sky_turns_gradually_from_night_to_day() {
    let mut game = start();
    let sky = |game: &Sim<Parashooter>| game.world().resource::<Environment>().background.unwrap().0;
    let brightness = |c: [f32; 3]| c.iter().sum::<f32>();
    let mut last = sky(&game);
    let night = brightness(last);
    for _ in 0..(DAY_S * 0.3) as u32 {
        survive(&mut game, 1.0);
        let now = sky(&game);
        let jump = (0..3).map(|i| (now[i] - last[i]).abs()).fold(0.0, f32::max);
        assert!(jump < 0.05, "no sudden change: {jump}");
        last = now;
    }
    assert!(brightness(last) > night * 2.0, "day has come");
}

#[test]
fn an_empty_magazine_pauses_fire_for_a_reload() {
    let mut game = start();
    finger(&mut game, PointerPhase::Down, 200.0, 100.0);
    game.run(13_300.0);
    assert_eq!(shots(&game), 0, "fifty rounds are gone and the last has left the sky");
    game.run(1000.0);
    assert!(shots(&game) > 0, "reloaded, it fires again");
}

/// Fire one burst straight up.
fn shoot_up(game: &mut Sim<Parashooter>) {
    finger(game, PointerPhase::Down, 200.0, 100.0);
    game.run(50.0);
    finger(game, PointerPhase::Up, 200.0, 100.0);
}

#[test]
fn a_bomb_that_reaches_the_turret_ends_the_run() {
    let mut game = start();
    spawn_bomb(game.world_mut(), Vec3::new(0.0, 8.0, 0.0), 1.0);
    game.run(3000.0);
    assert!(game.world().resource::<Run>().over);
}

#[test]
fn a_shot_bomb_spares_the_turret() {
    let mut game = start();
    spawn_bomb(game.world_mut(), Vec3::new(0.0, 14.0, 0.0), 1.0);
    shoot_up(&mut game);
    game.run(6000.0);
    let world = game.world();
    assert!(!world.resource::<Run>().over);
    assert_eq!(world.count::<Bomb>(|_| true), 0);
}

#[test]
fn a_quadcopter_hovers_over_the_turret_and_its_bomb_ends_the_run() {
    let mut game = start();
    spawn_quad(game.world_mut(), 1.0, 10.0, 0.0);
    game.run(6000.0);
    assert_eq!(game.world().count::<Bomb>(|_| true), 0, "it hovers before the drop");
    game.run(6000.0);
    assert!(game.world().resource::<Run>().over);
}

#[test]
fn a_quadcopter_shot_while_hovering_never_drops() {
    let mut game = start();
    spawn_quad(game.world_mut(), 1.0, 10.0, 0.0);
    game.run(6000.0);
    shoot_up(&mut game);
    game.run(6000.0);
    let world = game.world();
    assert!(!world.resource::<Run>().over);
    assert_eq!(world.count::<Quad>(|_| true), 0);
    assert_eq!(world.resource::<Run>().score, 25);
}

#[test]
fn only_every_third_wave_brings_a_bomber() {
    let mut game = start();
    let bombers = |game: &Sim<Parashooter>| game.world().count::<Bomber>(|_| true);
    let wave = WAVE_S + CALM_S;
    survive(&mut game, (BOMBER_EVERY - 2) as f32 * wave + 11.0);
    assert_eq!(bombers(&game), 0);
    survive(&mut game, wave);
    assert_eq!(bombers(&game), 1);
}

#[test]
fn slow_mo_slows_falling_troopers() {
    let mut game = start();
    spawn_crate(game.world_mut(), Vec3::new(0.0, 14.0, 0.0), Bonus::Slow);
    let trooper = spawn_trooper(game.world_mut(), Vec3::new(3.0, 15.0, 0.0));
    shoot_up(&mut game);
    game.run(1000.0);
    let y = |game: &Sim<Parashooter>| game.world().get::<Transform>(trooper).unwrap().position.y;
    let before = y(&game);
    game.run(1000.0);
    assert!(before - y(&game) < 1.0, "a Trooper falls 1.8 a second unslowed");
}

#[test]
fn triple_shot_fires_a_fan_of_three() {
    let mut game = start();
    spawn_crate(game.world_mut(), Vec3::new(0.0, 14.0, 0.0), Bonus::Triple);
    shoot_up(&mut game);
    game.run(1500.0);
    finger(&mut game, PointerPhase::Down, 100.0, 100.0);
    game.run(10.0);
    assert_eq!(shots(&game), 3);
}

#[test]
fn shockwave_clears_the_air_but_not_the_ground() {
    let mut game = start();
    land(&mut game, &[2.5]);
    spawn_trooper(game.world_mut(), Vec3::new(-3.0, 12.0, 0.0));
    game.world_mut().spawn((
        Transform::at(4.0, 16.0, 0.0),
        Heli {
            ..Heli::default()
        },
    ));
    spawn_crate(game.world_mut(), Vec3::new(0.0, 14.0, 0.0), Bonus::Shock);
    shoot_up(&mut game);
    game.run(800.0);
    let world = game.world();
    assert_eq!(world.count::<Heli>(|_| true), 0);
    assert_eq!(world.count::<Trooper>(|t| !t.landed), 0);
    assert_eq!(world.resource::<Run>().right, 1);
}

#[test]
fn a_shot_parachute_tears_but_stays_on() {
    let mut game = start();
    spawn_trooper(game.world_mut(), Vec3::new(3.0, 9.6, 0.0));
    finger(&mut game, PointerPhase::Down, 300.0, 400.0);
    game.run(50.0);
    finger(&mut game, PointerPhase::Up, 300.0, 400.0);
    game.run(450.0);
    let world = game.world();
    assert_eq!(world.count::<Chute>(|c| c.torn.is_some()), 1);
    assert_eq!(world.count::<Trooper>(|t| t.falling), 1);
}

#[test]
fn a_landed_crate_is_fetched_and_opens_at_the_turret() {
    let mut game = start();
    spawn_crate(game.world_mut(), Vec3::new(2.5, GROUND_Y + 1.0, 0.0), Bonus::Triple);
    game.run(1500.0);
    assert_eq!(game.world().count::<Crate>(|_| true), 1, "still out there, being fetched");
    game.run(4000.0);
    assert_eq!(game.world().count::<Crate>(|_| true), 0);
    finger(&mut game, PointerPhase::Down, 100.0, 100.0);
    game.run(10.0);
    assert_eq!(shots(&game), 3, "its Triple is on");
}

/// Shots fired in a second of holding fire straight up.
fn fired_in_a_second(game: &mut Sim<Parashooter>) -> u32 {
    let before = game.world().resource::<Run>().ammo;
    finger(game, PointerPhase::Down, 100.0, 100.0);
    game.run(1000.0);
    finger(game, PointerPhase::Up, 100.0, 100.0);
    before - game.world().resource::<Run>().ammo
}

#[test]
fn rapid_fire_doubles_the_rate_for_a_while() {
    let mut game = start();
    let normal = fired_in_a_second(&mut game);
    game.run(1500.0);
    spawn_crate(game.world_mut(), Vec3::new(0.0, 14.0, 0.0), Bonus::Rapid);
    shoot_up(&mut game);
    game.run(500.0);
    let rapid = fired_in_a_second(&mut game);
    assert_eq!((normal, rapid), (4, 8));
    game.run(9000.0);
    assert_eq!(fired_in_a_second(&mut game), 4, "it wears off");
}

#[test]
fn quick_kills_build_a_spree_and_the_announcer_names_multi() {
    use exact_game::Value;
    let mut game: Sim<Parashooter> = sim_with_art!(Options {
        seed: 7,
        voice: 1.0,
        ..Options::default()
    })
    .unwrap();
    game.viewport(400.0, 800.0);
    for y in [10.3, 11.5, 12.7] {
        spawn_trooper(game.world_mut(), Vec3::new(2.5, y, 0.0));
    }
    finger(&mut game, PointerPhase::Down, 300.0, 400.0);
    let mut levels = Vec::new();
    for _ in 0..30 {
        game.run(50.0);
        if let Some(Value::Number(n)) = game.world().published("spree") {
            if n > 0.0 && levels.last() != Some(&n) {
                levels.push(n);
            }
        }
    }
    assert_eq!(levels, [1.0, 2.0], "Double, then Multi");
    let voiced = game.world().journal().iter().filter(|e| e.line.contains("sfx voice-")).count();
    assert_eq!(voiced, 1, "Double is only a sticker");
}

#[test]
fn kills_far_apart_make_no_spree() {
    let mut game = start();
    spawn_trooper(game.world_mut(), Vec3::new(2.5, 10.3, 0.0));
    finger(&mut game, PointerPhase::Down, 300.0, 400.0);
    game.run(600.0);
    finger(&mut game, PointerPhase::Up, 300.0, 400.0);
    game.run(2000.0);
    spawn_trooper(game.world_mut(), Vec3::new(2.5, 10.3, 0.0));
    finger(&mut game, PointerPhase::Down, 300.0, 400.0);
    game.run(600.0);
    assert_eq!(game.world().published("spreeId"), Some(exact_game::Value::Number(0.0)));
}

#[test]
fn landed_troopers_run_to_the_line_beside_the_turret_nearest_first() {
    let mut game = start();
    land(&mut game, &[3.6, 2.4]);
    game.run(2500.0);
    let mut xs: Vec<f32> =
        game.world().query::<(&Transform, &Trooper)>().iter().filter(|(_, (_, t))| t.landed).map(|(_, (pose, _))| pose.position.x).collect();
    xs.sort_by(f32::total_cmp);
    assert!((xs[0] - 2.6).abs() < 0.01 && (xs[1] - 3.1).abs() < 0.01, "{xs:?}");
}

#[test]
fn lite_graphics_play_the_same_run() {
    let play = |lite: bool| {
        let mut game: Sim<Parashooter> = sim_with_art!(Options { seed: 7, lite, ..Options::default() }).unwrap();
        game.viewport(400.0, 800.0);
        finger(&mut game, PointerPhase::Down, 260.0, 300.0);
        game.run(30_000.0);
        let run = game.world().resource::<Run>();
        (run.score, run.wave, run.left, run.right, run.over, run.ammo, game.world().count::<Trooper>(|_| true))
    };
    assert_eq!(play(true), play(false));
}

fn kills(game: &Sim<Parashooter>, foe: Foe) -> u32 {
    game.world().resource::<Run>().kills[foe as usize]
}

#[test]
fn a_trooper_shot_through_the_parachute_is_one_kill_even_after_it_crashes() {
    let mut game = start();
    spawn_trooper(game.world_mut(), Vec3::new(3.0, 9.6, 0.0));
    finger(&mut game, PointerPhase::Down, 300.0, 400.0);
    game.run(50.0);
    finger(&mut game, PointerPhase::Up, 300.0, 400.0);
    game.run(3000.0);
    assert_eq!(game.world().count::<Trooper>(|t| t.falling), 0, "it has crashed");
    assert_eq!(kills(&game, Foe::Trooper), 1);
}

#[test]
fn a_crushed_landed_trooper_is_a_second_kill() {
    let mut game = start();
    land(&mut game, &[2.6]);
    spawn_trooper(game.world_mut(), Vec3::new(2.6, 9.6, 0.0));
    finger(&mut game, PointerPhase::Down, 288.0, 400.0);
    game.run(50.0);
    finger(&mut game, PointerPhase::Up, 288.0, 400.0);
    game.run(1500.0);
    assert_eq!(kills(&game, Foe::Trooper), 2);
}

#[test]
fn each_shot_down_target_counts_under_its_own_kind() {
    let mut game = start();
    game.world_mut().spawn((
        Transform::at(0.0, 16.0, 0.0),
        Missile {
            foe: Foe::Rocket,
            velocity_x: 0.0,
            points: 40,
            reach: [0.8, 0.3],
            ..Missile::default()
        },
    ));
    finger(&mut game, PointerPhase::Down, 200.0, 100.0);
    game.run(700.0);
    let run = game.world().resource::<Run>();
    let mut expected = [0; FOES];
    expected[Foe::Rocket as usize] = 1;
    assert_eq!(run.kills, expected);
}

#[test]
fn a_shockwave_counts_what_it_clears_but_leaves_the_spree() {
    let mut game = start();
    let world = game.world_mut();
    world.spawn((
        Transform::at(-3.0, 14.0, 0.0),
        Missile {
            foe: Foe::Shahed,
            points: 20,
            reach: [0.5, 0.3],
            ..Missile::default()
        },
    ));
    spawn_quad(world, 1.0, 10.0, 0.0);
    spawn_trooper(world, Vec3::new(-2.0, 12.0, 0.0));
    spawn_crate(world, Vec3::new(0.0, 14.0, 0.0), Bonus::Shock);
    shoot_up(&mut game);
    game.run(800.0);
    assert_eq!(kills(&game, Foe::Shahed), 1);
    assert_eq!(kills(&game, Foe::Quad), 1);
    assert_eq!(kills(&game, Foe::Trooper), 1);
    assert_eq!(game.world().count::<Missile>(|_| true), 0);
    assert_eq!(game.world().count::<Quad>(|_| true), 0);
}

#[test]
fn a_finger_on_the_stormed_ground_wins_the_last_stand() {
    let mut game = start();
    land(&mut game, &[2.0, 2.6, 3.1, 3.6]);
    assert!(game.world().resource::<Run>().storm.is_some());
    finger(&mut game, PointerPhase::Down, 330.0, 720.0);
    // Won in two seconds; the finger rests there on, and Combo outlives it.
    game.run(5000.0);
    {
        let run = game.world().resource::<Run>();
        assert_eq!((run.right, run.storm.is_some(), run.down, run.over), (0, false, None, false));
        assert_eq!(run.combo(), 2);
    }
    let before = shots(&game);
    finger(&mut game, PointerPhase::Move, 330.0, 200.0);
    game.run(100.0);
    assert!(shots(&game) > before, "back on the sky, the gun fires again");
}

#[test]
fn a_finger_on_the_wrong_side_loses_the_last_stand() {
    let mut game = start();
    land(&mut game, &[2.0, 2.6, 3.1, 3.6]);
    finger(&mut game, PointerPhase::Down, 70.0, 720.0);
    game.run(8000.0);
    assert!(game.world().resource::<Run>().over);
}

#[test]
fn a_won_last_stand_can_be_followed_by_a_storm_on_the_other_side() {
    let mut game = start();
    land(&mut game, &[2.0, 2.6, 3.1, 3.6]);
    finger(&mut game, PointerPhase::Down, 330.0, 720.0);
    game.run(3500.0);
    finger(&mut game, PointerPhase::Up, 330.0, 720.0);
    land(&mut game, &[-2.0, -2.6, -3.1, -3.6]);
    game.run(100.0);
    assert_eq!(game.world().resource::<Run>().storm.map(|s| s.side), Some(-1.0));
}

#[test]
fn armour_takes_hits_without_breaking_combo() {
    let mut game = start();
    game.world_mut().resource_mut::<Run>().streak = 3;
    game.world_mut().spawn((
        Transform::at(0.0, 16.0, 0.0),
        Heli { armoured: true, armour: ARMOUR_HITS - 1, ..Heli::default() },
    ));
    finger(&mut game, PointerPhase::Down, 200.0, 100.0);
    game.run(850.0);
    assert_eq!(game.world().count::<Heli>(|h| h.armoured), 1, "two rounds only dent it");
    game.run(300.0);
    finger(&mut game, PointerPhase::Up, 200.0, 100.0);
    assert_eq!(game.world().count::<Heli>(|h| h.armoured), 0);
    assert_eq!(game.world().resource::<Run>().score, 120, "60, at the Combo it began with");
}

/// Everything that comes in the first five Waves: when, and what it is.
fn attack(seed: u64, play: impl Fn(&mut Sim<Parashooter>)) -> Vec<String> {
    let mut game: Sim<Parashooter> = sim_with_art!(Options { seed, ..Options::default() }).unwrap();
    game.viewport(400.0, 800.0);
    play(&mut game);
    let (mut seen, mut log) = (std::collections::BTreeSet::new(), Vec::new());
    for step in 0..2000 {
        game.run(100.0);
        let mut run = game.world_mut().resource_mut::<Run>();
        (run.left, run.right) = (0, 0);
        run.down = None;
        drop(run);
        let world = game.world();
        let mut came = Vec::new();
        for (e, heli) in world.query::<&Heli>().iter() {
            came.push((e, format!("heli {:?} {} {:?} {}", heli.drops, heli.load, heli.cargo, heli.armoured)));
        }
        for (e, missile) in world.query::<&Missile>().iter() {
            came.push((e, format!("{:?} {} {}", missile.foe, missile.velocity_x, missile.dives)));
        }
        for (e, quad) in world.query::<&Quad>().iter() {
            came.push((e, format!("quad {} {}", quad.from, quad.hover_x)));
        }
        for (e, bomber) in world.query::<&Bomber>().iter() {
            came.push((e, format!("bomber {}", bomber.velocity_x)));
        }
        log.extend(came.into_iter().filter(|(e, _)| seen.insert(*e)).map(|(_, what)| format!("{step} {what}")));
    }
    log.sort();
    log
}

/// The daily Run rests on this: what a player shoots down must not change what comes next.
#[test]
fn a_seed_sends_the_same_attack_however_it_is_played() {
    let (idle, firing) = std::thread::scope(|scope| {
        let idle = scope.spawn(|| attack(20_261_225, |_| {}));
        let firing = scope.spawn(|| attack(20_261_225, |game| finger(game, PointerPhase::Down, 260.0, 300.0)));
        (idle.join().unwrap(), firing.join().unwrap())
    });
    for kind in ["heli", "Cruise", "Shahed", "quad", "bomber"] {
        assert!(idle.iter().any(|what| what.contains(kind)), "no {kind} came");
    }
    assert_eq!(idle, firing);
}

#[test]
fn an_empty_magazine_does_not_lose_the_last_stand() {
    let mut game = start();
    finger(&mut game, PointerPhase::Down, 200.0, 100.0);
    game.run(12_400.0);
    assert_eq!(game.world().resource::<Run>().ammo, 0);
    // The helicopters' own Troopers are not this test's.
    let strays: Vec<_> = game.world().query::<&Trooper>().iter().map(|(e, _)| e).collect();
    for e in strays {
        game.world_mut().despawn(e);
    }
    let mut run = game.world_mut().resource_mut::<Run>();
    (run.left, run.right) = (0, 0);
    drop(run);
    finger(&mut game, PointerPhase::Move, 330.0, 720.0);
    for x in [1.6, 2.6, 3.1, 3.6] {
        spawn_trooper(game.world_mut(), Vec3::new(x, GROUND_Y + 0.5, 0.0));
    }
    game.run(200.0);
    assert!(game.world().resource::<Run>().storm.is_some());
    game.run(3200.0);
    let run = game.world().resource::<Run>();
    assert_eq!((run.storm.is_some(), run.down), (false, None));
}

#[test]
fn a_shahed_dives_on_the_turret_from_the_fourth_wave() {
    let mut game = start();
    let mut dived = false;
    for _ in 0..2600 {
        game.run(100.0);
        let mut run = game.world_mut().resource_mut::<Run>();
        (run.left, run.right) = (0, 0);
        let (wave, cause) = (run.wave, run.down.map(|_| run.cause));
        run.down = None;
        drop(run);
        if cause == Some(Cause::Shahed) {
            assert!(wave >= 4, "it only passes before that");
            dived = true;
            break;
        }
    }
    assert!(dived);
}

#[test]
fn a_trooper_who_lands_under_a_falling_one_is_crushed_at_once() {
    let mut game = start();
    spawn_trooper(game.world_mut(), Vec3::new(2.6, GROUND_Y + 0.43, 0.0));
    let faller = spawn_trooper(game.world_mut(), Vec3::new(2.6, GROUND_Y + 0.43, 0.0));
    game.world_mut().get_mut::<Trooper>(faller).unwrap().falling = true;
    game.run(100.0);
    assert_eq!(game.world().count::<Trooper>(|_| true), 0);
    assert_eq!(game.world().resource::<Run>().right, 0);
}

#[test]
fn a_run_saved_mid_fight_plays_on_the_same() {
    let mut game = start();
    finger(&mut game, PointerPhase::Down, 260.0, 300.0);
    // Into the second Wave, with helicopters, shots and missiles about.
    game.run(35_000.0);
    survive(&mut game, 20.0);
    let saved = game.save().unwrap();
    let mut restored = start();
    restored.restore(&saved).unwrap();
    for game in [&mut game, &mut restored] {
        game.run(3000.0);
    }
    assert!(game.save().unwrap() == restored.save().unwrap());
}

#[test]
fn a_big_kill_holds_even_the_rotors_still() {
    let mut game = start();
    game.run(1500.0);
    spawn_bomb(game.world_mut(), Vec3::new(0.0, 9.0, 0.0), 0.75);
    finger(&mut game, PointerPhase::Down, 200.0, 100.0);
    let mut waited = 0;
    while game.world().count::<Bomb>(|_| true) > 0 {
        game.run(1000.0 / 120.0);
        waited += 1;
        assert!(waited < 200, "the bomb was never hit");
    }
    let rotors = |game: &Sim<Parashooter>| -> Vec<f32> {
        game.world().query::<(&Transform, &Rotor)>().iter().map(|(_, (pose, _))| pose.scale.x).collect()
    };
    game.run(1000.0 / 120.0);
    let held = rotors(&game);
    assert!(!held.is_empty());
    game.run(40.0);
    assert_eq!(rotors(&game), held);
    game.run(60.0);
    assert_ne!(rotors(&game), held, "they spin again after");
}

#[test]
fn a_quadcopter_leans_into_its_flight_and_levels_out() {
    let mut game = start();
    let quad = spawn_quad(game.world_mut(), 1.0, 10.0, 0.0);
    let frame = |game: &Sim<Parashooter>| game.world().get::<Sprite>(quad).unwrap().frame;
    let level = frame(&game);
    game.run(1000.0);
    assert_ne!(frame(&game), level);
    while game.world().get::<Quad>(quad).unwrap().hovered < 1.0 {
        game.run(100.0);
    }
    assert_eq!(frame(&game), level, "hovering");
}

#[test]
fn a_trooper_carried_on_by_the_flight_still_lands_in_his_lane() {
    let mut game = start();
    game.world_mut().spawn((
        Transform::at(-6.0, 16.0, 0.0),
        Heli { velocity_x: 2.4, drops: [-2.5; 3], load: 1, ..Heli::default() },
    ));
    let place = |game: &Sim<Parashooter>| -> Option<Vec3> {
        game.world().query::<(&Transform, &Trooper)>().iter().map(|(_, (pose, _))| pose.position).find(|at| at.x < 0.0)
    };
    while place(&game).is_none() {
        game.run(1000.0 / 120.0);
    }
    assert!(place(&game).unwrap().x < -3.2, "let go early");
    game.run(3000.0);
    let x = place(&game).unwrap().x;
    assert!((x + 2.5).abs() < 0.03, "{x}");
}

#[test]
fn a_downed_helicopter_crashes_clear_of_the_turret() {
    for from in [-1.0, 1.0] {
        let mut game = start();
        // Its flight would bring it down right on the Turret.
        game.world_mut().spawn((Transform::at(0.0, 16.0, 0.0), Heli { velocity_x: 0.2 * from, ..Heli::default() }));
        shoot_up(&mut game);
        let mut last = None;
        for _ in 0..400 {
            game.run(1000.0 / 120.0);
            let now = game.world().query::<(&Transform, &Wreck)>().iter().map(|(_, (pose, _))| pose.position).next();
            if last.is_some() && now.is_none() {
                break;
            }
            last = now;
        }
        let at: Vec3 = last.expect("it was shot down");
        assert!(at.y < GROUND_Y + 0.6 && (at.x - PIVOT.x) * from > 2.0, "{at}");
        assert!(game.world().resource::<Run>().down.is_none());
    }
}

#[test]
fn a_bomb_gathers_speed_and_strikes_on_time() {
    let mut game = start();
    // 13 above where it strikes: five seconds at its mean speed.
    let bomb = spawn_bomb(game.world_mut(), Vec3::new(0.0, PIVOT.y + 13.5, 0.0), 1.0);
    game.run(2500.0);
    let y = game.world().get::<Transform>(bomb).unwrap().position.y;
    assert!(y > PIVOT.y + 0.5 + 13.0 / 2.0 + 1.0, "slow at first: {y}");
    game.run(2400.0);
    assert!(game.world().resource::<Run>().down.is_none());
    game.run(200.0);
    assert_eq!(game.world().resource::<Run>().down.map(|_| ()), Some(()));
}

#[test]
fn a_shockwave_reaches_the_near_before_the_far() {
    let mut game = start();
    let near = spawn_trooper(game.world_mut(), Vec3::new(-2.0, 6.0, 0.0));
    let far = spawn_trooper(game.world_mut(), Vec3::new(3.0, 18.0, 0.0));
    spawn_crate(game.world_mut(), Vec3::new(0.0, 10.0, 0.0), Bonus::Shock);
    shoot_up(&mut game);
    let gone = |game: &Sim<Parashooter>, e| game.world().get::<Trooper>(e).is_none();
    while !gone(&game, near) {
        game.run(1000.0 / 120.0);
        assert!(game.world().tick() < 240);
    }
    assert!(!gone(&game, far));
    game.run(600.0);
    assert!(gone(&game, far));
}

#[test]
fn the_gun_swings_onto_a_new_aim_but_fires_at_it_at_once() {
    let mut game = start();
    // 45 degrees right of straight up.
    finger(&mut game, PointerPhase::Down, 360.0, 526.0);
    game.run(1000.0 / 60.0);
    let turn = |game: &Sim<Parashooter>| {
        let (axis, angle) = game.world().require::<Transform>("turret").rotation.to_axis_angle();
        (axis.z * angle).to_degrees().abs()
    };
    assert!(turn(&game) < 35.0, "still on its way: {}", turn(&game));
    let flight = game.world().query::<&Shot>().iter().map(|(_, s)| s.velocity).next().expect("it has fired");
    assert!((flight.x / flight.y - 1.0).abs() < 0.15, "{flight}");
    game.run(150.0);
    assert!((turn(&game) - 45.0).abs() < 1.5, "{}", turn(&game));
}

#[test]
fn a_crushed_troopers_body_and_the_canopies_are_cleared_away() {
    let mut game = start();
    spawn_trooper(game.world_mut(), Vec3::new(2.6, GROUND_Y + 0.43, 0.0));
    let faller = spawn_trooper(game.world_mut(), Vec3::new(2.6, GROUND_Y + 0.43, 0.0));
    game.world_mut().get_mut::<Trooper>(faller).unwrap().falling = true;
    game.run(300.0);
    let left = |game: &Sim<Parashooter>| (game.world().count::<Fallen>(|_| true), game.world().count::<Canopy>(|_| true));
    assert_eq!(left(&game), (2, 2));
    game.run(2500.0);
    assert_eq!(left(&game), (0, 0));
}
