//! Bots of different skill play whole Runs, to hold the difficulty to the design:
//! an average player lasts 2 to 4 minutes. After a tuning change, see every Run:
//! `cargo test --test balance -- --nocapture` in `.shells/`.
use exact_game::{InputEvent, PointerPhase, Sim, Transform, Vec3, sim_with_art};
use parashooter_logic::{Bomb, GROUND_Y, Heli, Jump, Missile, Options, PIVOT, Parashooter, Quad, Run, Trooper, darkness, fall_speed};

const SEEDS: std::ops::RangeInclusive<u64> = 1..=8;
/// A Run is stopped here: long enough to tell "too easy".
const CAP_S: f32 = 600.0;

#[derive(Clone, Copy)]
struct Player {
    name: &'static str,
    /// Seconds between looks at the sky, each choosing a new aim.
    reaction: f32,
    /// Standard deviation of the aim, in radians.
    wobble: f32,
    /// How much of a target's movement it allows for, 0 to 1.
    lead: f32,
}
const NOVICE: Player = Player { name: "novice", reaction: 0.9, wobble: 0.16, lead: 0.0 };
const AVERAGE: Player = Player { name: "average", reaction: 0.5, wobble: 0.08, lead: 0.4 };
const EXPERT: Player = Player { name: "expert", reaction: 0.25, wobble: 0.03, lead: 1.0 };

/// Uniform 0 to 1, seeded: the same Run every time.
struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % 100_000) as f32 / 100_000.0
    }
    /// Roughly normal, with a standard deviation of 1.
    fn normal(&mut self) -> f32 {
        (0..12).map(|_| self.roll()).sum::<f32>() - 6.0
    }
}

/// What a sensible player shoots next, and its velocity: what can end the Run,
/// then the lowest Trooper, then what is still to drop.
fn target(game: &Sim<Parashooter>) -> Option<(Vec3, Vec3)> {
    let world = game.world();
    if let Some(storm) = world.resource::<Run>().storm {
        return Some((Vec3::new(storm.side * 3.0, GROUND_Y + 0.6, 0.0), Vec3::ZERO));
    }
    let fall = fall_speed(world.resource::<Run>().wave);
    let mut seen: Vec<(f32, Vec3, Vec3)> = Vec::new();
    for (_, (pose, bomb)) in world.query::<(&Transform, &Bomb)>().iter() {
        seen.push((-20.0 + pose.position.y, pose.position, Vec3::NEG_Y * bomb.speed));
    }
    for (_, (pose, missile)) in world.query::<(&Transform, &Missile)>().iter() {
        let at = pose.position;
        if missile.diving.is_some() {
            seen.push((-20.0 + at.y, at, (PIVOT - at).normalize_or(Vec3::NEG_Y) * 3.4));
        } else {
            seen.push((50.0, at, Vec3::X * missile.velocity_x));
        }
    }
    for (e, (pose, trooper)) in world.query::<(&Transform, &Trooper)>().iter() {
        if !trooper.landed && !trooper.falling && pose.position.y > 3.5 {
            let along = world.get::<Jump>(e).map_or(0.0, |jump| jump.velocity_x);
            seen.push((pose.position.y, pose.position, Vec3::new(along, -fall, 0.0)));
        }
    }
    for (_, (pose, _)) in world.query::<(&Transform, &Quad)>().iter() {
        seen.push((9.0, pose.position, Vec3::ZERO));
    }
    for (_, (pose, heli)) in world.query::<(&Transform, &Heli)>().iter() {
        seen.push((if heli.dropped < heli.load { 14.0 } else { 40.0 }, pose.position, Vec3::X * heli.velocity_x));
    }
    let on_screen = seen.into_iter().filter(|(_, at, _)| at.x.abs() < 4.6);
    on_screen.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, at, velocity)| (at, velocity))
}

/// How long a Run lasts when `aim` picks the finger's place, or lifts it,
/// and the most Troopers in the air at once.
fn survive(seed: u64, every: f32, mut aim: impl FnMut(&Sim<Parashooter>, f32) -> Option<Vec3>) -> (f32, u32, String) {
    let mut game: Sim<Parashooter> = sim_with_art!(Options { seed, ..Options::default() }).unwrap();
    game.viewport(400.0, 800.0);
    let (mut down, mut next, mut at, mut crowd) = (false, 0.0, 0.0, 0);
    while at < CAP_S && !game.world().resource::<Run>().over {
        if at >= next {
            next = at + every;
            let place = aim(&game, at);
            let phase = match (down, place) {
                (false, None) => None,
                (false, Some(_)) => Some(PointerPhase::Down),
                (true, Some(_)) => Some(PointerPhase::Move),
                (true, None) => Some(PointerPhase::Up),
            };
            down = place.is_some();
            let place = place.unwrap_or(PIVOT);
            if let Some(phase) = phase {
                game.input(InputEvent::Pointer {
                    id: 1,
                    phase,
                    x: place.x * 40.0 + 200.0,
                    y: (20.0 - place.y) * 40.0,
                    dx: 0.0,
                    dy: 0.0,
                    buttons: 0,
                    at_ms: 0.0,
                    player: 0,
                });
            }
        }
        game.run(50.0);
        at += 0.05;
        crowd = crowd.max(game.world().count::<Trooper>(|t| !t.landed));
    }
    let run = game.world().resource::<Run>();
    (at, crowd, format!("{:?} wave {} score {} stands {} kills {:?}", run.cause, run.wave, run.score, run.stands, run.kills))
}

/// The middle length of this player's Runs, each on a thread of its own, and
/// their middle crowd.
fn median(name: &'static str, play: impl Fn(u64) -> (f32, u32, String) + Sync) -> (f32, u32) {
    let mut runs: Vec<(f32, u32, String)> = std::thread::scope(|scope| {
        let play = &play;
        let threads: Vec<_> = SEEDS.map(|seed| scope.spawn(move || play(seed))).collect();
        threads.into_iter().map(|thread| thread.join().unwrap()).collect()
    });
    runs.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (at, crowd, what) in &runs {
        println!("{name:8} {at:4.0} s  crowd {crowd} {what}");
    }
    let half = runs.len() / 2;
    let at = (runs[half - 1].0 + runs[half].0) / 2.0;
    runs.sort_by_key(|run| run.1);
    (at, runs[half].1)
}

fn lasts(player: Player) -> (f32, u32) {
    median(player.name, |seed| {
        let mut dice = Dice(seed * 7919 + 13);
        survive(seed, player.reaction, |game, _| {
            // The night hides foes from a person, so it costs a bot its aim.
            let wobble = player.wobble * (1.0 + 0.5 * darkness(game.world().tick()));
            let (at, velocity) = target(game)?;
            let low = at.y < 3.0;
            let flight = ((at - PIVOT).length() - 1.7).max(0.0) / 22.0;
            let to = at + velocity * flight * player.lead - PIVOT;
            if low {
                return Some(at + Vec3::new(dice.normal(), dice.normal(), 0.0) * wobble * 10.0);
            }
            let angle = to.y.atan2(to.x) + dice.normal() * wobble;
            Some(PIVOT + Vec3::new(angle.cos(), angle.sin(), 0.0) * 9.0)
        })
    })
}

/// A finger drawn to and fro without looking.
fn sweeps() -> (f32, u32) {
    median("sweep", |seed| {
        survive(seed, 0.05, |_, at| {
            let angle = std::f32::consts::FRAC_PI_2 + 0.45 * (at * 1.5).sin();
            Some(PIVOT + Vec3::new(angle.cos(), angle.sin(), 0.0) * 9.0)
        })
    })
}

#[test]
fn skill_decides_how_long_a_run_lasts() {
    let (average, crowd) = lasts(AVERAGE);
    assert!((120.0..=240.0).contains(&average), "an average player lasts 2 to 4 minutes, not {average}");
    assert!(crowd <= 15, "more Troopers at once than anyone can read: {crowd}");
    let (novice, sweep, expert) = (lasts(NOVICE).0, sweeps().0, lasts(EXPERT).0);
    assert!(novice > 60.0, "a novice sees the second Wave: {novice}");
    assert!(sweep < average * 0.9, "sweeping blindly keeps up with aiming: {sweep} to {average}");
    assert!(novice < average * 0.95 && average * 1.15 < expert, "{novice}, {average}, {expert}");
    assert!(expert < CAP_S, "nobody lasts for ever");
}
