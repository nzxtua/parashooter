use exact_game::*;

#[derive(Default, Args)]
pub struct Options {
    /// Each Run has its own seed, so a new seed also restarts the world.
    pub seed: u64,
    #[live]
    pub paused: bool,
}

/// World units from the bottom of the screen to the top.
pub const VIEW_HEIGHT: f32 = 20.0;
pub const GROUND_Y: f32 = 1.6;
/// Landed Troopers on one side that end the Run.
pub const STORM: u32 = 4;
/// From the pivot to the barrels' tips.
const MUZZLE: f32 = 1.64;
/// The barrel's pivot, which aim and shots start from.
pub const PIVOT: Vec3 = Vec3::new(0.0, GROUND_Y + 0.9, 0.0);

const SHOT_SPEED: f32 = 22.0;
const SHOTS_PER_S: u32 = 6;
const HELI_SPEED: f32 = 2.4;
const FALL_SPEED: f32 = 1.8;
/// Helicopters enter and leave out of sight on the widest phone.
const OFFSCREEN_X: f32 = 8.0;
/// Where Troopers may drop: clear of the Turret, and visible on a 21:9 phone.
const DROP_X: std::ops::Range<f32> = 1.4..3.8;
/// A Trooper's centre when standing.
const STAND: f32 = 0.35;
/// A Trooper without a parachute drops like a stone.
const STONE_SPEED: f32 = 9.0;
/// How far a falling Trooper reaches to crush a Landed one below.
const CRUSH_X: f32 = 0.5;
/// Consecutive hits per Combo level, and the top level.
const COMBO_STEP: u32 = 3;
const COMBO_MAX: u32 = 8;
/// A Wave of rising attack, then a calm with no new helicopters.
pub const WAVE_S: f32 = 40.0;
pub const CALM_S: f32 = 5.0;
/// One night sky per Wave, cycling; the calm fades to the next.
const SKIES: [&str; 5] = ["#1a1740", "#13284d", "#2b1747", "#0e3140", "#3a1a3c"];
/// Every this many Waves, a bomber crosses with a bomb for the Turret.
pub const BOMBER_EVERY: u32 = 3;
/// Into the Wave: the warning light, then the bomber.
const WARN_S: f32 = 8.0;
const BOMBER_S: f32 = 10.0;
const BOMBER_Y: f32 = 18.4;
const BOMBER_SPEED: f32 = 3.0;
const BOMB_SPEED: f32 = 2.6;
/// A helicopter drops a Crate instead of a Trooper this often.
const CRATE_CHANCE: f32 = 0.12;
const CRATE_FALL: f32 = 1.4;
const SLOW_S: f32 = 4.0;
/// Everything but the Turret and its shots moves at this pace in slow-mo.
const SLOW_PACE: f32 = 0.4;
const TRIPLE_S: f32 = 6.0;
/// Radians between the shots of a triple.
const FAN: f32 = 0.17;
const SHOCK_S: f32 = 0.6;
/// Shots fired up to this long after a hit cannot miss: holding fire
/// through a kill, then moving on, keeps Combo.
const GRACE_S: f32 = 0.35;

#[derive(Default, Component)]
pub struct Shot {
    pub velocity: Vec3,
    pub fired: u64,
}
#[derive(Default, Component)]
pub struct Heli {
    pub velocity_x: f32,
    pub drop_x: f32,
    pub dropped: bool,
}
#[derive(Default, Component)]
pub struct Trooper {
    pub landed: bool,
    /// Its parachute was shot through.
    pub falling: bool,
    pub falling_since: u64,
}
#[derive(Default, Component)]
pub struct Chute {
    /// When a shot tore it; it stays on, fluttering, as the Trooper falls.
    pub torn: Option<u64>,
}
/// A parachute's neon rim.
#[derive(Default, Component)]
pub struct Rim;
#[derive(Default, Component)]
pub struct TailRotor;
/// A spinning rotor, drawn by squeezing its sprite.
#[derive(Default, Component)]
pub struct Rotor;
/// A paper cloud drifting across the sky, wrapping at the edges.
#[derive(Default, Component)]
pub struct Cloud {
    pub speed: f32,
}
/// A one-off effect, removed once its particles are gone.
#[derive(Default, Component)]
pub struct Fx {
    pub until: u64,
}
#[derive(Default, Component)]
pub struct Bomber {
    pub velocity_x: f32,
    pub dropped: bool,
}
#[derive(Default, Component)]
pub struct Bomb;
/// The light that warns of a bomber, at the edge it enters from.
#[derive(Default, Component)]
pub struct Warning {
    pub until: u64,
}
#[derive(Default, Clone, Copy, PartialEq, Debug, Data)]
pub enum Bonus {
    #[default]
    Slow,
    Triple,
    Shock,
}
#[derive(Default, Component)]
pub struct Crate {
    pub bonus: Bonus,
}
/// The Shockwave's expanding ring.
#[derive(Default, Component)]
pub struct Ring {
    pub born: u64,
}

#[derive(Default, Resource)]
pub struct Run {
    pub score: u32,
    /// Landed left and right of the Turret.
    pub left: u32,
    pub right: u32,
    pub over: bool,
    /// Consecutive hits; a miss resets it.
    pub streak: u32,
    /// The current Wave, from 1.
    pub wave: u32,
    last_hit: Option<u64>,
    slow_until: u64,
    triple_until: u64,
    bomber_from: f32,
    next_shot: u64,
    next_heli: u64,
}

pub struct Parashooter;
impl Game for Parashooter {
    const ID: &'static str = "parashooter";
    const HZ: u32 = 120;
    const ASSETS: &'static [&'static str] = &[
        "mountains.tex",
        "hills.tex",
        "ground.tex",
        "cloud.tex",
        "moon.tex",
        "heli.tex",
        "rotor.tex",
        "tail-rotor.tex",
        "trooper.tex",
        "chute.tex",
        "chute-rim.tex",
        "chute-torn.tex",
        "chute-rim-torn.tex",
        "bomber.tex",
        "mount.tex",
        "gun.tex",
        "ring.tex",
        "muzzle.tex",
        "crate.tex",
        "icon-slow.tex",
        "icon-triple.tex",
        "icon-shock.tex",
    ];
    type Args = Options;
    fn actions() -> Actions {
        Actions::new()
    }
    fn register(w: &mut World, _: &std::collections::BTreeMap<&str, Value>) {
        w.register::<Shot>();
        w.register::<Heli>();
        w.register::<Trooper>();
        w.register::<Chute>();
        w.register::<Rim>();
        w.register::<TailRotor>();
        w.register::<Bomber>();
        w.register::<Bomb>();
        w.register::<Warning>();
        w.register::<Crate>();
        w.register::<Ring>();
        w.register::<Rotor>();
        w.register::<Cloud>();
        w.register::<Fx>();
    }
    fn setup(w: &mut World, args: &Options) {
        w.reseed(args.seed);
        w.insert_resource(Run {
            wave: 1,
            next_heli: ticks(0.8),
            ..Run::default()
        });
        w.insert_resource(Environment {
            background: Some(Color::hex(SKIES[0])),
            ambient: 1.0,
            fog: None,
            // Paper is the world, neon is the action: only HDR neon blooms.
            bloom: Some(Bloom {
                threshold: 1.0,
                intensity: 0.5,
                radius: 2.0,
            }),
            ..Environment::default()
        });
        w.spawn_named(
            "camera",
            (
                Transform::at(0.0, VIEW_HEIGHT / 2.0, 30.0),
                Camera::orthographic(VIEW_HEIGHT),
            ),
        );
        w.spawn_named(
            "sun",
            (
                Transform::at(3.0, 20.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
                DirectionalLight::default(),
            ),
        );
        scenery(w);
        let turret = w.spawn_named("turret", Transform::at(PIVOT.x, PIVOT.y, 0.0));
        w.spawn_named(
            "gun",
            (
                Parent(turret),
                Transform::at(0.0, 0.0, -0.3),
                Sprite {
                    anchor: Vec2::new(0.5, 0.16),
                    ..Sprite::new("gun.tex", [1.0, 2.0])
                },
            ),
        );
        w.spawn_named(
            "muzzle",
            (
                Parent(turret),
                Transform::at(0.0, MUZZLE, -0.2),
                Sprite::new("muzzle.tex", [0.55, 0.55]),
            ),
        );
        w.spawn_named(
            "ring",
            (
                Transform::at(0.0, PIVOT.y - 0.12, 0.2),
                Sprite::new("ring.tex", [1.3, 0.59]),
            ),
        );
        publish(w);
    }
    fn paused(args: &Options) -> bool {
        args.paused
    }
    fn tick(w: &mut World, input: &Input, _: &Options) {
        if w.resource::<Run>().over {
            return;
        }
        w.busy("a Run is on");
        waves(w);
        turret(w, input);
        shots(w);
        helis(w);
        troopers(w);
        bombers(w);
        crates(w);
        rings(w);
        motion(w);
        muzzle(w);
        publish(w);
    }
}

fn ticks(seconds: f32) -> u64 {
    (seconds * Parashooter::HZ as f32) as u64
}

impl Run {
    /// The score multiplier.
    pub fn combo(&self) -> u32 {
        (1 + self.streak / COMBO_STEP).min(COMBO_MAX)
    }

    fn hit(&mut self, tick: u64, points: u32) {
        self.last_hit = Some(tick);
        self.streak += 1;
        self.score += points * self.combo();
    }
}

fn publish(w: &World) {
    let run = w.resource::<Run>();
    w.publish("score", run.score);
    w.publish("combo", run.combo());
    w.publish("wave", run.wave);
    w.publish("over", run.over);
}

/// The Wave at this tick, and seconds into it.
fn wave_at(tick: u64) -> (u32, f32) {
    let length = ticks(WAVE_S + CALM_S);
    let into = (tick % length) as f32 / Parashooter::HZ as f32;
    ((tick / length) as u32 + 1, into)
}

/// Advance the Wave, and fade the sky to the next one during the calm.
fn waves(w: &mut World) {
    let tick = w.tick();
    let (wave, into) = wave_at(tick);
    w.resource_mut::<Run>().wave = wave;
    if wave % BOMBER_EVERY == 0 {
        let at = tick % ticks(WAVE_S + CALM_S);
        if at == ticks(WARN_S) {
            let from = if w.rand(0.0..1.0) < 0.5 { -1.0 } else { 1.0 };
            w.resource_mut::<Run>().bomber_from = from;
            w.spawn((
                Transform::at(from * 3.9, BOMBER_Y, 0.5),
                Mesh::sphere(0.3),
                Material::hex("#ff4d5e"),
                Warning {
                    until: tick + ticks(BOMBER_S - WARN_S),
                },
            ));
        } else if at == ticks(BOMBER_S) {
            let from = w.resource::<Run>().bomber_from;
            spawn_bomber(w, from);
        }
    }
    let sky = |n: u32| Color::<3>::hex(SKIES[(n as usize - 1) % SKIES.len()]).0;
    let (from, to) = (sky(wave), sky(wave + 1));
    let t = ((into - WAVE_S) / CALM_S).clamp(0.0, 1.0);
    let mixed: [f32; 3] = std::array::from_fn(|i| math::lerp(from[i], to[i], t));
    w.resource_mut::<Environment>().background = Some(Color(mixed));
}

/// 0 to 1: how far into its kick the gun is, 1 the moment it fires.
fn recoil(w: &World) -> f32 {
    let fired = w.resource::<Run>().next_shot.saturating_sub(u64::from(Parashooter::HZ / SHOTS_PER_S));
    let since = w.tick().saturating_sub(fired) as f32;
    if w.resource::<Run>().next_shot == 0 {
        return 0.0;
    }
    (1.0 - since / ticks(0.1) as f32).max(0.0)
}

/// The muzzles glow brighter as Combo grows, and flash as the gun kicks.
fn muzzle(w: &mut World) {
    let kick = recoil(w);
    let glow = 0.35 + 0.45 * w.resource::<Run>().combo() as f32 + 4.0 * kick;
    w.require_mut::<Sprite>("muzzle").color = Color([glow, glow * 0.45, glow * 0.12, 1.0]);
    w.require_mut::<Transform>("gun").position.y = -0.1 * kick;
}

/// Aim at the finger and fire while it is down.
fn turret(w: &mut World, input: &Input) {
    let Some(finger) = input.pointer().filter(|p| p.down) else {
        return;
    };
    let view = input.viewport();
    if view.y <= 0.0 {
        return;
    }
    let scale = VIEW_HEIGHT / view.y;
    let at = Vec3::new(
        (finger.position.x - view.x / 2.0) * scale,
        VIEW_HEIGHT - finger.position.y * scale,
        0.0,
    );
    // A finger beside or below the pivot still aims just above the horizon.
    let to = at - PIVOT;
    let aim = Vec3::new(to.x, to.y.max(to.x.abs() * 0.15), 0.0).normalize_or(Vec3::Y);
    w.require_mut::<Transform>("turret").rotation =
        Quat::from_rotation_z(math::atan2(-aim.x, aim.y));

    let tick = w.tick();
    if tick < w.resource::<Run>().next_shot {
        return;
    }
    w.resource_mut::<Run>().next_shot = tick + u64::from(Parashooter::HZ / SHOTS_PER_S);
    let fan: &[f32] = if tick < w.resource::<Run>().triple_until {
        &[-FAN, 0.0, FAN]
    } else {
        &[0.0]
    };
    for &turn in fan {
        let dir = Quat::from_rotation_z(turn) * aim;
        let muzzle = PIVOT + aim * MUZZLE;
        w.spawn((
            Transform {
                rotation: Quat::from_rotation_z(math::atan2(-dir.x, dir.y)),
                ..Transform::at(muzzle.x, muzzle.y, 0.1)
            },
            Mesh::capsule(0.06, 0.6),
            Material::hex("#ffe2a8").emissive(6.0, 3.0, 0.8),
            Shot {
                velocity: dir * SHOT_SPEED,
                fired: tick,
            },
        ));
    }
}

/// Slow-mo slows everything but the Turret and its shots.
fn pace(w: &World) -> f32 {
    if w.tick() < w.resource::<Run>().slow_until {
        SLOW_PACE
    } else {
        1.0
    }
}

/// Move shots; each destroys the first target it touches.
fn shots(w: &mut World) {
    let dt = w.dt();
    let tick = w.tick();
    let forgiven = w.resource::<Run>().last_hit.map(|t| t + ticks(GRACE_S));
    let mut gone = Vec::new();
    let mut hits = Vec::new();
    let mut missed = false;
    for (shot, (pose, s)) in w.query::<(&mut Transform, &Shot)>().iter() {
        pose.position += s.velocity * dt;
        let at = pose.position;
        if at.x.abs() > OFFSCREEN_X || at.y > VIEW_HEIGHT + 1.0 {
            gone.push(shot);
            missed |= forgiven.is_none_or(|until| s.fired >= until);
        } else {
            hits.push((shot, at));
        }
    }
    if missed {
        w.resource_mut::<Run>().streak = 0;
    }
    for e in gone {
        w.despawn(e);
    }
    for (shot, at) in hits {
        let Some(hit) = target_at(w, at) else {
            continue;
        };
        w.despawn(shot);
        match hit {
            Hit::Heli(e) => {
                w.despawn(e);
                w.resource_mut::<Run>().hit(tick, 20);
                burst(w, at, [6.0, 2.4, 0.6], PAPER, 36);
            }
            Hit::Body(e) => {
                w.despawn(e);
                w.resource_mut::<Run>().hit(tick, 10);
                burst(w, at, [4.0, 2.0, 0.6], PAPER, 16);
            }
            Hit::Chute(e) => {
                burst(w, at, [1.2, 4.0, 3.6], [0.6, 0.55, 0.9], 14);
                tear_chute(w, e);
                w.resource_mut::<Run>().hit(tick, 10);
            }
            Hit::Bomber(e) => {
                w.despawn(e);
                w.resource_mut::<Run>().hit(tick, 50);
                burst(w, at, [6.0, 1.6, 0.5], PAPER, 48);
            }
            Hit::Bomb(e) => {
                w.despawn(e);
                w.resource_mut::<Run>().hit(tick, 40);
                burst(w, at, [6.0, 0.6, 0.8], PAPER, 40);
            }
            Hit::Crate(e, bonus) => {
                w.despawn(e);
                burst(w, at, [4.0, 4.0, 4.0], PAPER, 24);
                w.resource_mut::<Run>().hit(tick, 5);
                open_crate(w, bonus);
            }
        }
    }
}

enum Hit {
    Heli(Entity),
    Body(Entity),
    /// The Trooper whose parachute was hit.
    Chute(Entity),
    Bomber(Entity),
    Bomb(Entity),
    Crate(Entity, Bonus),
}

fn target_at(w: &World, at: Vec3) -> Option<Hit> {
    for (e, (pose, _)) in w.query::<(&Transform, &Bomb)>().iter() {
        let d = at - pose.position;
        if d.x.abs() < 0.45 && d.y.abs() < 0.45 {
            return Some(Hit::Bomb(e));
        }
    }
    for (e, (pose, _)) in w.query::<(&Transform, &Bomber)>().iter() {
        let d = at - pose.position;
        if d.x.abs() < 1.2 && d.y.abs() < 0.5 {
            return Some(Hit::Bomber(e));
        }
    }
    for (e, (pose, c)) in w.query::<(&Transform, &Crate)>().iter() {
        let d = at - pose.position;
        if d.x.abs() < 0.6 && (-0.45..1.1).contains(&d.y) {
            return Some(Hit::Crate(e, c.bonus));
        }
    }
    for (e, (pose, _)) in w.query::<(&Transform, &Heli)>().iter() {
        let d = at - pose.position;
        if d.x.abs() < 0.95 && d.y.abs() < 0.5 {
            return Some(Hit::Heli(e));
        }
    }
    for (e, (pose, trooper)) in w.query::<(&Transform, &Trooper)>().iter() {
        if trooper.landed {
            continue;
        }
        let d = at - pose.position;
        if d.x.abs() < 0.4 && (-0.5..0.4).contains(&d.y) {
            return Some(Hit::Body(e));
        }
        // The parachute is a large target, so the skill shot is fair on a phone.
        if !trooper.falling && d.x.abs() < 0.7 && (0.4..1.2).contains(&d.y) {
            return Some(Hit::Chute(e));
        }
    }
    None
}

const RIM: [f32; 4] = [1.2, 4.0, 3.6, 1.0];

/// Swap in the holed canopy; it stays on the Trooper, who starts to fall.
fn tear_chute(w: &mut World, trooper: Entity) {
    let tick = w.tick();
    let chute = w
        .query::<(&Parent, &Chute)>()
        .iter()
        .find(|(_, (parent, _))| parent.0 == trooper)
        .map(|(e, _)| e);
    if let Some(chute) = chute {
        w.get_mut::<Chute>(chute).unwrap().torn = Some(tick);
        w.get_mut::<Sprite>(chute).unwrap().texture = "chute-torn.tex".into();
        let rim = w
            .query::<(&Parent, &Rim)>()
            .iter()
            .find(|(_, (parent, _))| parent.0 == chute)
            .map(|(e, _)| e);
        if let Some(rim) = rim {
            w.get_mut::<Sprite>(rim).unwrap().texture = "chute-rim-torn.tex".into();
        }
    }
    let mut t = w.get_mut::<Trooper>(trooper).unwrap();
    t.falling = true;
    t.falling_since = tick;
}

/// A paper canopy with a neon rim, the skill shot's target.
fn spawn_chute(w: &mut World, under: Entity, y: f32) {
    let chute = w.spawn((
        Parent(under),
        Transform::at(0.0, y, -0.05),
        Sprite::new("chute.tex", [1.3, 0.98]),
        Chute::default(),
    ));
    w.spawn((
        Parent(chute),
        Transform::at(0.0, 0.0, 0.02),
        Sprite {
            color: Color(RIM),
            ..Sprite::new("chute-rim.tex", [1.3, 0.98])
        },
        Rim,
    ));
}

fn drop_chute(w: &mut World, trooper: Entity) {
    let chutes: Vec<Entity> = w
        .query::<(&Parent, &Chute)>()
        .iter()
        .filter(|(_, (parent, _))| parent.0 == trooper)
        .map(|(e, _)| e)
        .collect();
    for chute in chutes {
        w.despawn(chute);
    }
}

/// Send helicopters across, each dropping one Trooper on its way.
fn helis(w: &mut World) {
    let tick = w.tick();
    let (wave, into) = wave_at(tick);
    if into < WAVE_S && tick >= w.resource::<Run>().next_heli {
        // Each Wave starts faster than the last, and speeds up by a quarter.
        let start = (2.8 - 0.35 * (wave - 1) as f32).max(1.0);
        let every = start * (1.0 - 0.25 * into / WAVE_S);
        w.resource_mut::<Run>().next_heli = tick + ticks(every);
        let from = if w.rand(0.0..1.0) < 0.5 { -1.0 } else { 1.0 };
        let side = if w.rand(0.0..1.0) < 0.5 { -1.0 } else { 1.0 };
        let y = w.rand(15.0..17.5);
        let drop_x = side * w.rand(DROP_X);
        let heli = w.spawn((
            Transform::at(from * OFFSCREEN_X, y, 0.0),
            Heli {
                velocity_x: -from * HELI_SPEED,
                drop_x,
                dropped: false,
            },
        ));
        // The art faces left; flip it to fly right.
        let flip = [from < 0.0, false];
        w.spawn((
            Parent(heli),
            Transform::default(),
            Sprite {
                flip,
                ..Sprite::new("heli.tex", [2.4, 1.36])
            },
        ));
        w.spawn((
            Parent(heli),
            Transform::at(0.0, 0.46, 0.05),
            Sprite::new("rotor.tex", [2.8, 0.24]),
            Rotor,
        ));
        w.spawn((
            Parent(heli),
            Transform::at(from * 0.99, 0.08, 0.05),
            Sprite::new("tail-rotor.tex", [0.5, 0.5]),
            TailRotor,
        ));
    }

    let dt = w.dt() * pace(w);
    let mut gone = Vec::new();
    let mut drops = Vec::new();
    for (e, (pose, heli)) in w.query::<(&mut Transform, &mut Heli)>().iter() {
        pose.position.x += heli.velocity_x * dt;
        let x = pose.position.x;
        let passed = (x - heli.drop_x) * heli.velocity_x >= 0.0;
        if passed && !heli.dropped {
            heli.dropped = true;
            drops.push(Vec3::new(heli.drop_x, pose.position.y - 0.9, 0.0));
        }
        if x * heli.velocity_x > 0.0 && x.abs() > OFFSCREEN_X {
            gone.push(e);
        }
    }
    for e in gone {
        w.despawn(e);
    }
    for at in drops.iter().copied() {
        if w.chance(CRATE_CHANCE) {
            let roll = w.rand(0.0..1.0);
            // Shockwave can play the game for the player, so it is the rarest.
            let bonus = if roll < 0.45 {
                Bonus::Slow
            } else if roll < 0.85 {
                Bonus::Triple
            } else {
                Bonus::Shock
            };
            spawn_crate(w, at, bonus);
        } else {
            spawn_trooper(w, at);
        }
    }
}

pub fn spawn_trooper(w: &mut World, at: Vec3) -> Entity {
    let trooper = w.spawn((
        Transform::at(at.x, at.y, 0.0),
        Sprite::new("trooper.tex", [0.5, 0.78]),
        Trooper::default(),
    ));
    spawn_chute(w, trooper, 0.75);
    trooper
}

/// Lower Troopers to the ground, and end the Run when one side fills.
/// A Trooper without a parachute dies on impact and crushes a Landed one below.
fn troopers(w: &mut World) {
    let dt = w.dt() * pace(w);
    let tick = w.tick();
    let mut landed = Vec::new();
    let mut crashed = Vec::new();
    for (e, (pose, trooper)) in w.query::<(&mut Transform, &mut Trooper)>().iter() {
        if trooper.landed {
            continue;
        }
        // A holed canopy still drags a little: the fall builds up over half a second.
        let speed = if trooper.falling {
            let t = (tick - trooper.falling_since) as f32 / ticks(0.5) as f32;
            math::lerp(FALL_SPEED, STONE_SPEED, t.min(1.0))
        } else {
            FALL_SPEED
        };
        pose.position.y -= speed * dt;
        if pose.position.y <= GROUND_Y + STAND {
            pose.position.y = GROUND_Y + STAND;
            if trooper.falling {
                crashed.push((e, pose.position.x));
            } else {
                trooper.landed = true;
                landed.push((e, pose.position.x));
            }
        }
    }
    for (trooper, x) in crashed {
        w.despawn(trooper);
        let below = w
            .query::<(&Transform, &Trooper)>()
            .iter()
            .find(|(_, (pose, t))| t.landed && (pose.position.x - x).abs() < CRUSH_X)
            .map(|(e, (pose, _))| (e, pose.position.x));
        if let Some((victim, at)) = below {
            w.despawn(victim);
            burst(w, Vec3::new(at, GROUND_Y + STAND, 0.0), [4.0, 2.0, 0.6], PAPER, 20);
            let mut run = w.resource_mut::<Run>();
            if at < 0.0 {
                run.left -= 1;
            } else {
                run.right -= 1;
            }
            run.hit(tick, 30);
        }
    }
    for (trooper, x) in landed {
        drop_chute(w, trooper);
        let mut run = w.resource_mut::<Run>();
        if x < 0.0 {
            run.left += 1;
        } else {
            run.right += 1;
        }
        run.over |= run.left >= STORM || run.right >= STORM;
    }
}

pub fn spawn_bomber(w: &mut World, from: f32) -> Entity {
    let bomber = w.spawn((
        Transform::at(from * OFFSCREEN_X, BOMBER_Y, 0.0),
        Bomber {
            velocity_x: -from * BOMBER_SPEED,
            dropped: false,
        },
    ));
    w.spawn((
        Parent(bomber),
        Transform::default(),
        Sprite {
            flip: [from < 0.0, false],
            ..Sprite::new("bomber.tex", [3.0, 1.03])
        },
    ));
    w.spawn((
        Parent(bomber),
        Transform::at(from * -0.32, -0.14, 0.1),
        Mesh::sphere(0.12),
        Material::hex("#ff4d5e").emissive(4.0, 0.3, 0.4),
    ));
    bomber
}

pub fn spawn_bomb(w: &mut World, at: Vec3) -> Entity {
    w.spawn((
        Transform::at(at.x, at.y, 0.0),
        Mesh::sphere(0.3),
        Material::hex("#ff4d5e").emissive(2.5, 0.2, 0.3),
        Bomb,
    ))
}

/// Blink the warning, fly the bomber over the Turret, and drop the bomb.
/// A bomb that reaches the Turret ends the Run.
fn bombers(w: &mut World) {
    let tick = w.tick();
    let mut gone = Vec::new();
    for (e, (warning, material)) in w.query::<(&Warning, &mut Material)>().iter() {
        let on = (tick / ticks(0.2)) % 2 == 0;
        material.emissive = if on { [4.0, 0.4, 0.5] } else { [0.0; 3] };
        if tick >= warning.until {
            gone.push(e);
        }
    }

    let dt = w.dt() * pace(w);
    let mut drops = Vec::new();
    for (e, (pose, bomber)) in w.query::<(&mut Transform, &mut Bomber)>().iter() {
        pose.position.x += bomber.velocity_x * dt;
        let x = pose.position.x;
        if !bomber.dropped && x * bomber.velocity_x >= 0.0 {
            bomber.dropped = true;
            drops.push(Vec3::new(0.0, BOMBER_Y - 0.6, 0.0));
        }
        if x * bomber.velocity_x > 0.0 && x.abs() > OFFSCREEN_X {
            gone.push(e);
        }
    }
    for at in drops {
        spawn_bomb(w, at);
    }

    let mut hit = false;
    for (_, (pose, _)) in w.query::<(&mut Transform, &Bomb)>().iter() {
        pose.position.y -= BOMB_SPEED * dt;
        hit |= pose.position.y <= PIVOT.y + 0.5;
    }
    for e in gone {
        w.despawn(e);
    }
    w.resource_mut::<Run>().over |= hit;
}

pub fn spawn_crate(w: &mut World, at: Vec3, bonus: Bonus) -> Entity {
    let (icon, neon) = match bonus {
        Bonus::Slow => ("icon-slow.tex", [1.0, 3.4, 5.0, 1.0]),
        Bonus::Triple => ("icon-triple.tex", [5.0, 3.6, 0.8, 1.0]),
        Bonus::Shock => ("icon-shock.tex", [5.0, 1.0, 4.2, 1.0]),
    };
    let crate_ = w.spawn((
        Transform::at(at.x, at.y, 0.0),
        Sprite::new("crate.tex", [0.75, 0.75]),
        Crate { bonus },
    ));
    w.spawn((
        Parent(crate_),
        Transform::at(0.0, 0.0, 0.05),
        Sprite {
            color: Color(neon),
            ..Sprite::new(icon, [0.5, 0.5])
        },
    ));
    spawn_chute(w, crate_, 0.8);
    crate_
}

/// Lower Crates; one that reaches the ground is lost.
fn crates(w: &mut World) {
    let dt = w.dt() * pace(w);
    let mut gone = Vec::new();
    for (e, (pose, _)) in w.query::<(&mut Transform, &Crate)>().iter() {
        pose.position.y -= CRATE_FALL * dt;
        if pose.position.y <= GROUND_Y + 0.3 {
            gone.push(e);
        }
    }
    for e in gone {
        w.despawn(e);
    }
}

fn open_crate(w: &mut World, bonus: Bonus) {
    let tick = w.tick();
    match bonus {
        Bonus::Slow => w.resource_mut::<Run>().slow_until = tick + ticks(SLOW_S),
        Bonus::Triple => w.resource_mut::<Run>().triple_until = tick + ticks(TRIPLE_S),
        Bonus::Shock => shockwave(w),
    }
}

/// Clear everything in the air; Landed Troopers stay.
fn shockwave(w: &mut World) {
    let tick = w.tick();
    let mut cleared: Vec<(Entity, u32)> = Vec::new();
    cleared.extend(w.query::<&Heli>().iter().map(|(e, _)| (e, 20)));
    cleared.extend(w.query::<&Bomber>().iter().map(|(e, _)| (e, 50)));
    cleared.extend(w.query::<&Bomb>().iter().map(|(e, _)| (e, 40)));
    cleared.extend(w.query::<&Crate>().iter().map(|(e, _)| (e, 0)));
    cleared.extend(
        w.query::<&Trooper>()
            .iter()
            .filter(|(_, t)| !t.landed)
            .map(|(e, _)| (e, 10)),
    );
    for (e, points) in cleared {
        w.despawn(e);
        if points > 0 {
            w.resource_mut::<Run>().hit(tick, points);
        }
    }
    w.spawn((
        Transform {
            rotation: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            ..Transform::at(PIVOT.x, PIVOT.y, 0.5)
        },
        Mesh::ring(0.85, 1.0),
        Material::hex("#ff6bd6").emissive(4.0, 0.8, 3.4),
        Ring { born: tick },
    ));
}

/// Grow the Shockwave's ring past the screen, then remove it.
fn rings(w: &mut World) {
    let tick = w.tick();
    let mut gone = Vec::new();
    for (e, (pose, ring)) in w.query::<(&mut Transform, &Ring)>().iter() {
        let t = (tick - ring.born) as f32 / ticks(SHOCK_S) as f32;
        pose.scale = Vec3::splat(1.0 + t * 24.0);
        if t >= 1.0 {
            gone.push(e);
        }
    }
    for e in gone {
        w.despawn(e);
    }
}

/// Scraps of dark paper, as the world is cut from.
const PAPER: [f32; 3] = [0.09, 0.07, 0.3];

/// The paper night behind the action: moon, ranges, clouds and the ground.
fn scenery(w: &mut World) {
    let layers: [(&str, &str, [f32; 2], [f32; 3]); 4] = [
        ("moon", "moon.tex", [2.4, 2.4], [2.4, 16.6, -9.0]),
        ("mountains", "mountains.tex", [12.0, 5.0], [0.0, GROUND_Y + 2.2, -8.0]),
        ("hills", "hills.tex", [12.0, 3.5], [0.0, GROUND_Y + 1.2, -6.0]),
        ("ground", "ground.tex", [12.0, 3.28], [0.0, GROUND_Y - 1.33, -1.0]),
    ];
    for (name, texture, size, [x, y, z]) in layers {
        w.spawn_named(name, (Transform::at(x, y, z), Sprite::new(texture, size)));
    }
    w.spawn_named(
        "mount",
        (
            Transform::at(0.0, PIVOT.y - 0.25, -0.5),
            Sprite::new("mount.tex", [2.4, 1.4]),
        ),
    );
    for (i, (x, y, speed)) in [(-2.5, 12.5, 0.12), (2.8, 9.2, -0.08), (0.5, 15.2, 0.05)]
        .into_iter()
        .enumerate()
    {
        let scale = 1.0 - i as f32 * 0.15;
        w.spawn((
            Transform::at(x, y, -4.0 - i as f32 * 0.5),
            Sprite::new("cloud.tex", [4.0 * scale, 1.72 * scale]),
            Cloud { speed },
        ));
    }
}

/// Spin rotors and drift clouds; presentation only, never read by the rules.
fn motion(w: &mut World) {
    let t = w.tick() as f32 / Parashooter::HZ as f32;
    let dt = w.dt() * pace(w);
    let spin = math::cos(t * 28.0).abs().max(0.15);
    for (_, (pose, _)) in w.query::<(&mut Transform, &Rotor)>().iter() {
        pose.scale.x = spin;
    }
    for (_, (pose, _)) in w.query::<(&mut Transform, &TailRotor)>().iter() {
        pose.rotation = Quat::from_rotation_z(t * 40.0);
    }
    // A torn canopy flaps and sags; its neon rim stutters.
    let tick = w.tick();
    let mut torn = Vec::new();
    for (e, (pose, chute)) in w.query::<(&mut Transform, &Chute)>().iter() {
        let Some(at) = chute.torn else { continue };
        let age = (tick - at) as f32 / Parashooter::HZ as f32;
        let sag = (age / 0.6).min(1.0);
        pose.scale = Vec3::new(1.0 + 0.1 * math::sin(age * 38.0), 1.0 - 0.3 * sag, 1.0);
        pose.rotation = Quat::from_rotation_z(0.14 * math::sin(age * 21.0));
        torn.push((e, age));
    }
    for (chute, age) in torn {
        let flicker = 0.25 + 0.75 * math::sin(age * 47.0).abs() * (1.0 - (age / 1.2).min(0.8));
        for (_, (parent, sprite, _)) in w.query::<(&Parent, &mut Sprite, &Rim)>().iter() {
            if parent.0 == chute {
                sprite.color = Color(RIM.map(|c| c * flicker));
            }
        }
    }
    for (_, (pose, cloud)) in w.query::<(&mut Transform, &Cloud)>().iter() {
        pose.position.x += cloud.speed * dt;
        if pose.position.x.abs() > OFFSCREEN_X {
            pose.position.x = -pose.position.x.signum() * (OFFSCREEN_X - 0.1);
        }
    }
    let done: Vec<Entity> = w
        .query::<&Fx>()
        .iter()
        .filter(|(_, fx)| tick >= fx.until)
        .map(|(e, _)| e)
        .collect();
    for e in done {
        w.despawn(e);
    }
}

/// A burst of neon sparks and paper scraps where something was shot down.
fn burst(w: &mut World, at: Vec3, neon: [f32; 3], scraps: [f32; 3], count: u32) {
    let until = w.tick() + ticks(1.2);
    let seed = w.tick();
    w.spawn((
        Transform::at(at.x, at.y, 0.3),
        Emitter {
            spread: std::f32::consts::PI,
            speed: 4.0,
            drag: 2.5,
            gravity: Vec3::new(0.0, -3.0, 0.0),
            size: [0.16, 0.0],
            color: [[neon[0], neon[1], neon[2], 1.0], [neon[0], neon[1] * 0.3, 0.0, 0.0]],
            bound: [-4.0, -4.0, -1.0, 4.0, 4.0, 1.0],
            ..Emitter::sparks().rate(0.0).lifetime(0.6).seed(seed).burst(count)
        },
        Fx { until },
    ));
    w.spawn((
        Transform::at(at.x, at.y, 0.25),
        Emitter {
            spread: std::f32::consts::PI,
            speed: 2.2,
            drag: 1.2,
            gravity: Vec3::new(0.0, -2.5, 0.0),
            size: [0.14, 0.1],
            color: [[scraps[0], scraps[1], scraps[2], 1.0], [scraps[0], scraps[1], scraps[2], 0.0]],
            additive: false,
            bound: [-4.0, -6.0, -1.0, 4.0, 4.0, 1.0],
            ..Emitter::sparks().rate(0.0).lifetime(1.1).seed(seed + 1).burst(count / 2)
        },
        Fx { until },
    ));
}
