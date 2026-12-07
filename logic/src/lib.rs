use exact_game::emitter::{Shape, WorldSpace};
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
/// Landed Troopers on one side that storm the Turret: they run to it,
/// mine it and blow it up, which ends the Run.
pub const STORM: u32 = 4;
/// Where stormers stop and plant the charge, either side of the Turret.
const STORM_X: f32 = 1.3;
const RUN_SPEED: f32 = 1.8;
const PLANT_S: f32 = 1.2;
/// From the blast to the end of the Run.
const BLAST_S: f32 = 0.9;
/// From the pivot to the barrels' tips.
const MUZZLE: f32 = 1.7;
/// Rounds in a full magazine, and the time to load the next.
pub const AMMO: u32 = 50;
const RELOAD_S: f32 = 1.6;
/// The gun's frames in gun.tex (its body) and barrel.tex (its left barrel):
/// turned right by 0°, 3° … 81°, flipped for the left.
const GUN_STEP: f32 = 3.0;
const GUN_FRAMES: u32 = 28;
const GUN_COLS: u32 = 5;
const GUN_FRAME: [u16; 2] = [341, 337];
/// The frames' pixels to a world unit, and the trunnion's place in a frame
/// (from the left, and from the top), as tools/cutout.mjs prints them.
const GUN_PPU: f32 = 140.0;
const GUN_PIVOT: [f32; 2] = [98.0, 244.0];
/// The barrels' axes either side of the trunnion (axesPx over GUN_PPU);
/// barrel.tex holds the left one and the right is drawn from it.
const BARREL_X: [f32; 2] = [-0.181, 0.185];
/// The barrels fire in turn, as in a Gast gun: each slams back this far into
/// its cradle in this long, and its spring runs it out again in this long.
const RECOIL: f32 = 0.14;
const RECOIL_S: f32 = 0.017;
const RETURN_S: f32 = 0.11;
/// A muzzle's flash lasts this long.
const FLASH_S: f32 = 0.06;
/// The barrels are harmonised: their shots cross this far out along the aim.
const CONVERGE: f32 = 12.0;
/// Each barrel's sprite, glow and flash, by name.
const BARRELS: [[&str; 3]; 2] = [["barrel-0", "glow-0", "muzzle-0"], ["barrel-1", "glow-1", "muzzle-1"]];
/// One day and night, and where a Run starts in it: before dawn.
pub const DAY_S: f32 = 180.0;
const DAY_START: f32 = 0.08;
/// The barrel's pivot, which aim and shots start from.
pub const PIVOT: Vec3 = Vec3::new(0.0, GROUND_Y + 1.25, 0.0);

const SHOT_SPEED: f32 = 22.0;
const SHOTS_PER_S: u32 = 6;
const HELI_SPEED: f32 = 2.4;
const FALL_SPEED: f32 = 1.8;
/// Helicopters enter and leave out of sight on the widest phone.
const OFFSCREEN_X: f32 = 8.0;
/// Where Troopers may drop: clear of the Turret, and visible on a 21:9 phone.
const DROP_X: std::ops::Range<f32> = 1.4..3.8;
/// A Trooper's centre when standing.
const STAND: f32 = 0.425;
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
/// The time of day: phase in the day, sky overhead, horizon glow,
/// the light on the world, and how bright the stars are.
struct Daylight {
    at: f32,
    zenith: &'static str,
    horizon: &'static str,
    light: [f32; 3],
    stars: f32,
}
const NIGHT: [f32; 3] = [0.3, 0.34, 0.52];
const DAY: [Daylight; 9] = [
    Daylight { at: 0.0, zenith: "#070b1f", horizon: "#1b2a4a", light: NIGHT, stars: 1.0 },
    Daylight { at: 0.14, zenith: "#141c3d", horizon: "#3a3e66", light: [0.4, 0.42, 0.6], stars: 0.8 },
    Daylight { at: 0.22, zenith: "#3b4f8a", horizon: "#f0a060", light: [0.85, 0.68, 0.6], stars: 0.1 },
    Daylight { at: 0.32, zenith: "#3f7fd0", horizon: "#bcdcf2", light: [1.0; 3], stars: 0.0 },
    Daylight { at: 0.62, zenith: "#3f7fd0", horizon: "#bcdcf2", light: [1.0; 3], stars: 0.0 },
    Daylight { at: 0.72, zenith: "#36457e", horizon: "#ff8a4a", light: [0.95, 0.62, 0.5], stars: 0.1 },
    Daylight { at: 0.8, zenith: "#141c3d", horizon: "#4a3558", light: [0.42, 0.4, 0.58], stars: 0.8 },
    Daylight { at: 0.9, zenith: "#070b1f", horizon: "#1b2a4a", light: NIGHT, stars: 1.0 },
    Daylight { at: 1.0, zenith: "#070b1f", horizon: "#1b2a4a", light: NIGHT, stars: 1.0 },
];
/// The sun is up between these phases; the moon the rest of the day.
const SUNRISE: f32 = 0.18;
const SUNSET: f32 = 0.76;
/// Every this many Waves, a fighter crosses with a bomb for the Turret.
pub const BOMBER_EVERY: u32 = 3;
/// Into the Wave: the warning light, then the bomber.
const WARN_S: f32 = 8.0;
const BOMBER_S: f32 = 10.0;
const BOMBER_Y: f32 = 18.4;
const BOMBER_SPEED: f32 = 4.0;
const BOMB_SPEED: f32 = 2.6;
/// A helicopter drops a Crate instead of a Trooper this often.
const CRATE_CHANCE: f32 = 0.12;
const CRATE_FALL: f32 = 1.4;
/// A landed Crate's centre.
const CRATE_REST: f32 = GROUND_Y + 0.3;
/// Where a Courier leaves and enters the Turret, either side.
const DOOR_X: f32 = 0.9;
const SLOW_S: f32 = 4.0;
/// Everything but the Turret and its shots moves at this pace in slow-mo.
const SLOW_PACE: f32 = 0.4;
const TRIPLE_S: f32 = 6.0;
/// Radians between the shots of a triple.
const FAN: f32 = 0.17;
const SHOCK_S: f32 = 0.6;
const FIREBALL_S: f32 = 0.45;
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
/// A spinning rotor, drawn by squeezing its sprite; coaxial rotors turn out of phase.
#[derive(Default, Component)]
pub struct Rotor {
    pub phase: f32,
}
/// A sprite lit by the time of day: `strength` 1 takes the full light,
/// `haze` blends it toward the horizon, as far scenery does.
#[derive(Default, Component)]
pub struct Daylit {
    pub strength: f32,
    pub haze: f32,
}
/// Scenery that shifts against the device's tilt; deeper layers shift more.
#[derive(Default, Component)]
pub struct Parallax {
    pub depth: f32,
    pub home: Vec2,
}
/// A fighter's afterburner glow.
#[derive(Default, Component)]
pub struct Afterburner;
/// The stormers' blinking charge at the Turret's foot.
#[derive(Default, Component)]
pub struct Charge;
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
    /// On the ground, waiting for a Courier.
    pub landed: bool,
}
/// The gunner's mate who runs out to a landed Crate and drags it back;
/// its bonus opens at the Turret.
#[derive(Default, Component)]
pub struct Courier {
    pub cargo: Option<Entity>,
    pub carrying: bool,
}
/// An explosion's fireball: it swells and fades.
#[derive(Default, Component)]
pub struct Fireball {
    pub born: u64,
    pub size: f32,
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
    /// Rounds left in the magazine.
    pub ammo: u32,
    /// When the magazine ran dry; the next is in after `RELOAD_S`.
    reload_from: Option<u64>,
    /// The Landed Troopers' assault, once one side fills.
    pub storm: Option<Storm>,
    /// The gun's turn in radians, anticlockwise from straight up.
    turn: f32,
    /// The device's tilt from where the player held it at first, -1 to 1 a side,
    /// and its eased follower that the scenery shifts by.
    tilt: Vec2,
    sway: Vec2,
    last_hit: Option<u64>,
    slow_until: u64,
    triple_until: u64,
    bomber_from: f32,
    next_shot: u64,
    /// The barrel to fire next, and when each last fired.
    barrel: u32,
    fired: [Option<u64>; 2],
    next_heli: u64,
}

#[derive(Default, Clone, Copy, PartialEq, Debug, Data)]
pub struct Storm {
    /// -1 left of the Turret, 1 right.
    pub side: f32,
    pub planted: Option<u64>,
    pub blast: Option<u64>,
}

pub struct Parashooter;
impl Game for Parashooter {
    const ID: &'static str = "parashooter";
    const HZ: u32 = 120;
    const ASSETS: &'static [&'static str] = &[
        "sky.tex",
        "stars.tex",
        "sun.tex",
        "moon.tex",
        "mountains.tex",
        "forest.tex",
        "ground.tex",
        "cloud.tex",
        "heli.tex",
        "rotor.tex",
        "trooper.tex",
        "chute.tex",
        "chute-rim.tex",
        "chute-torn.tex",
        "chute-rim-torn.tex",
        "jet.tex",
        "bar.tex",
        "gauge.tex",
        "mount.tex",
        "gun.tex",
        "barrel.tex",
        "gun-glow.tex",
        "muzzle.tex",
        "crate.tex",
        "icon-slow.tex",
        "icon-triple.tex",
        "icon-shock.tex",
    ];
    type Args = Options;
    fn actions() -> Actions {
        Actions::new().stick(
            "tilt",
            Stick::default().or_tilt(Tilt {
                max_degrees: 20.0,
                dead_zone: 1.0,
            }),
        )
    }
    fn register(w: &mut World, _: &std::collections::BTreeMap<&str, Value>) {
        w.register::<Shot>();
        w.register::<Heli>();
        w.register::<Trooper>();
        w.register::<Chute>();
        w.register::<Rim>();
        w.register::<Daylit>();
        w.register::<Parallax>();
        w.register::<Afterburner>();
        w.register::<Charge>();
        w.register::<Bomber>();
        w.register::<Bomb>();
        w.register::<Warning>();
        w.register::<Crate>();
        w.register::<Ring>();
        w.register::<Courier>();
        w.register::<Fireball>();
        w.register::<Rotor>();
        w.register::<Cloud>();
        w.register::<Fx>();
    }
    fn setup(w: &mut World, args: &Options) {
        w.reseed(args.seed);
        w.insert_resource(Run {
            wave: 1,
            ammo: AMMO,
            next_heli: ticks(0.8),
            ..Run::default()
        });
        w.insert_resource(Environment {
            background: Some(Color::hex(DAY[0].zenith)),
            ambient: 1.0,
            fog: None,
            // Only HDR light blooms: neon, flashes, the sun.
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
            "sunlight",
            (
                Transform::at(3.0, 20.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
                DirectionalLight::default(),
            ),
        );
        scenery(w);
        let turret = w.spawn_named("turret", Transform::at(PIVOT.x, PIVOT.y, 0.0));
        // The gun's frames, each a sprite about the trunnion: the body over its
        // two barrels, which recoil into it; the glow is a barrel's faint light
        // again, so the aim reads in the dark.
        let size = [f32::from(GUN_FRAME[0]) / GUN_PPU, f32::from(GUN_FRAME[1]) / GUN_PPU];
        let anchor = Vec2::new(GUN_PIVOT[0] / f32::from(GUN_FRAME[0]), 1.0 - GUN_PIVOT[1] / f32::from(GUN_FRAME[1]));
        let mut layers = vec![("gun", "gun.tex", -0.3)];
        for [barrel, glow, _] in BARRELS {
            layers.extend([(barrel, "barrel.tex", -0.32), (glow, "gun-glow.tex", -0.31)]);
        }
        for (name, texture, z) in layers {
            w.spawn_named(
                name,
                (
                    Parent(turret),
                    Transform::at(0.0, 0.0, z),
                    Sprite {
                        anchor,
                        frame: [0, 0, GUN_FRAME[0], GUN_FRAME[1]],
                        ..Sprite::new(texture, size)
                    },
                    Daylit { strength: 0.8, haze: 0.0 },
                ),
            );
        }
        // The flash at each muzzle, lit only as a round leaves it.
        for [_, _, muzzle] in BARRELS {
            w.spawn_named(
                muzzle,
                (
                    Parent(turret),
                    Transform::at(0.0, MUZZLE, -0.2),
                    Sprite::new("muzzle.tex", [0.55, 0.55]),
                ),
            );
        }
        // The ammo gauge: a dark back, the fill growing up from its foot, ten cells over it.
        let gauge = Vec3::new(1.45, GROUND_Y + 0.05, 0.4);
        w.spawn((
            Transform::at(gauge.x, gauge.y, gauge.z),
            Sprite {
                anchor: Vec2::new(0.5, 0.0),
                color: Color([0.0, 0.0, 0.0, 0.55]),
                ..Sprite::new("bar.tex", [0.19, 1.0])
            },
        ));
        w.spawn_named(
            "ammo",
            (
                Transform::at(gauge.x, gauge.y + 0.04, gauge.z + 0.01),
                Sprite {
                    anchor: Vec2::new(0.5, 0.0),
                    ..Sprite::new("bar.tex", [0.15, 0.92])
                },
            ),
        );
        w.spawn((
            Transform::at(gauge.x, gauge.y, gauge.z + 0.02),
            Sprite {
                anchor: Vec2::new(0.5, 0.0),
                ..Sprite::new("gauge.tex", [0.24, 1.0])
            },
        ));
        // The title shows the world paused, so its first frame is already lit.
        daylight(w);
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
        w.resource_mut::<Run>().tilt = input.stick("tilt");
        waves(w);
        turret(w, input);
        shots(w);
        helis(w);
        troopers(w);
        storm(w);
        bombers(w);
        crates(w);
        couriers(w);
        rings(w);
        daylight(w);
        motion(w);
        muzzle(w);
        fireballs(w);
        gauge(w);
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
    w.publish("ammo", run.ammo);
    w.publish("reload", reloaded(w).unwrap_or(0.0));
    w.publish("storm", run.storm.is_some());
}

/// 0 to 1 through a reload, or None with rounds in the magazine.
fn reloaded(w: &World) -> Option<f32> {
    let from = w.resource::<Run>().reload_from?;
    Some(((w.tick() - from) as f32 / ticks(RELOAD_S) as f32).min(1.0))
}

/// Fill the gauge with the rounds left, or with the reload's progress, pulsing amber.
fn gauge(w: &mut World) {
    let ammo = w.resource::<Run>().ammo;
    let (fill, color) = match reloaded(w) {
        Some(t) => {
            let pulse = 0.7 + 0.3 * math::sin(w.tick() as f32 * 0.25);
            (t, [3.2 * pulse, 1.7 * pulse, 0.3 * pulse, 1.0])
        }
        None if ammo <= AMMO / 5 => (ammo as f32 / AMMO as f32, [3.4, 0.5, 0.4, 1.0]),
        None => (ammo as f32 / AMMO as f32, [0.5, 2.4, 2.0, 1.0]),
    };
    w.require_mut::<Transform>("ammo").scale.y = fill.max(0.001);
    w.require_mut::<Sprite>("ammo").color = Color(color);
}

/// The Wave at this tick, and seconds into it.
fn wave_at(tick: u64) -> (u32, f32) {
    let length = ticks(WAVE_S + CALM_S);
    let into = (tick % length) as f32 / Parashooter::HZ as f32;
    ((tick / length) as u32 + 1, into)
}

/// Advance the Wave, and warn of the fighter on every third.
fn waves(w: &mut World) {
    let tick = w.tick();
    let (wave, _) = wave_at(tick);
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
}

fn mix<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
    std::array::from_fn(|i| math::lerp(a[i], b[i], t))
}

/// The sky, the horizon, the light and the stars at this point in the day.
fn day_at(tick: u64) -> ([f32; 3], [f32; 3], [f32; 3], f32, f32) {
    let phase = (DAY_START + tick as f32 / ticks(DAY_S) as f32).fract();
    let next = DAY.iter().position(|k| k.at > phase).unwrap_or(DAY.len() - 1);
    let (a, b) = (&DAY[next - 1], &DAY[next]);
    let t = (phase - a.at) / (b.at - a.at);
    let hex = |s: &str| Color::<3>::hex(s).0;
    (
        mix(hex(a.zenith), hex(b.zenith), t),
        mix(hex(a.horizon), hex(b.horizon), t),
        mix(a.light, b.light, t),
        math::lerp(a.stars, b.stars, t),
        phase,
    )
}

/// Where a body on its arc across the sky stands, `t` 0 rising to 1 setting.
fn arc(t: f32, sway: Vec2) -> Vec3 {
    if !(0.0..=1.0).contains(&t) {
        return Vec3::new(0.0, -10.0, -9.5);
    }
    let shift = sway * SKY_DEPTH;
    let y = GROUND_Y + 3.0 + 13.0 * math::sin(std::f32::consts::PI * t);
    Vec3::new(-4.2 + 8.4 * t - shift.x, y - shift.y, -9.5)
}

/// Turn the day: the sky and its glow, the sun and moon on their arcs,
/// the stars, and the light on everything lit.
fn daylight(w: &mut World) {
    let (zenith, horizon, light, stars, phase) = day_at(w.tick());
    let sway = w.resource::<Run>().sway;
    w.resource_mut::<Environment>().background = Some(Color(zenith));
    w.require_mut::<Sprite>("horizon").color = Color([horizon[0], horizon[1], horizon[2], 1.0]);
    w.require_mut::<Sprite>("stars").color.0[3] = stars;
    let sun = (phase - SUNRISE) / (SUNSET - SUNRISE);
    let moon = (phase - SUNSET).rem_euclid(1.0) / (1.0 - SUNSET + SUNRISE);
    w.require_mut::<Transform>("sun").position = arc(sun, sway);
    w.require_mut::<Transform>("moon").position = arc(moon, sway);
    // Low, the sun reddens; high, it whitens. Either way it blooms.
    let high = math::sin(std::f32::consts::PI * sun.clamp(0.0, 1.0));
    w.require_mut::<Sprite>("sun").color = Color(mix([3.4, 1.4, 0.5, 1.0], [2.6, 2.4, 2.0, 1.0], high));
    for (_, (sprite, lit)) in w.query::<(&mut Sprite, &Daylit)>().iter() {
        let shade = mix(mix([1.0; 3], light, lit.strength), horizon, lit.haze);
        sprite.color = Color([shade[0], shade[1], shade[2], sprite.color.0[3]]);
    }
}

/// Seconds since barrel `i` last fired, counting its firing tick.
fn since_fired(w: &World, i: usize) -> Option<f32> {
    let fired = w.resource::<Run>().fired[i]?;
    Some((w.tick() - fired + 1) as f32 / Parashooter::HZ as f32)
}

/// 0 to 1: how far back barrel `i` sits in its cradle. It slams back as its
/// round leaves, then its spring runs it out again, slowing as it closes.
fn recoil(w: &World, i: usize) -> f32 {
    let Some(t) = since_fired(w, i) else {
        return 0.0;
    };
    if t < RECOIL_S {
        return t / RECOIL_S;
    }
    let out = ((t - RECOIL_S) / RETURN_S).min(1.0);
    (1.0 - out) * (1.0 - out)
}

/// The frame drawn for a turn: its angle, its index, and whether it is flipped.
fn gun_frame(turn: f32) -> (f32, u32, bool) {
    let step = ((turn.abs().to_degrees() / GUN_STEP).round() as u32).min(GUN_FRAMES - 1);
    let flip = turn > 0.0;
    let drawn = (step as f32 * GUN_STEP).to_radians();
    (if flip { drawn } else { -drawn }, step, flip)
}

/// Barrel `i`'s axis across the gun, as drawn: a flipped frame mirrors it.
fn barrel_x(i: usize, flip: bool) -> f32 {
    if flip { -BARREL_X[i] } else { BARREL_X[i] }
}

/// Show the gun's frame for its aim and each barrel kicked back by its own
/// shot; the barrels glow brighter as Combo grows and each muzzle flashes as
/// its round leaves. The mount jolts back and toward the barrel that fired, as
/// its off-centre recoil twists it. Blown up, it is gone.
fn muzzle(w: &mut World) {
    if w.resource::<Run>().storm.is_some_and(|s| s.blast.is_some()) {
        for name in std::iter::once("gun").chain(BARRELS.into_iter().flatten()) {
            w.require_mut::<Sprite>(name).color.0[3] = 0.0;
        }
        return;
    }
    // The turret's turn, anticlockwise from straight up, picks the frame;
    // a sprite always faces the camera, so the turn is drawn, not rotated.
    // Offsets are laid out in the drawn frame, then turned into the turret's.
    let turn = w.resource::<Run>().turn;
    let (drawn, step, flip) = gun_frame(turn);
    let local = |v: Vec2| Quat::from_rotation_z(drawn - turn) * Vec3::new(v.x, v.y, 0.0);
    let combo = w.resource::<Run>().combo() as f32;
    let mut jolt = Vec2::ZERO;
    for (i, [barrel, glow, muzzle]) in BARRELS.into_iter().enumerate() {
        let kick = recoil(w, i);
        let across = barrel_x(i, flip);
        jolt += Vec2::new(0.02 * across.signum(), -0.025) * kick;
        let flash = since_fired(w, i).map_or(0.0, |t| (1.0 - t / FLASH_S).max(0.0));
        let at = local(Vec2::new(across - barrel_x(0, flip), -RECOIL * kick));
        for name in [barrel, glow] {
            let z = w.require::<Transform>(name).position.z;
            w.require_mut::<Transform>(name).position = Vec3::new(at.x, at.y, z);
        }
        let heat = 0.5 + 0.25 * combo + 1.5 * kick;
        w.require_mut::<Sprite>(glow).color = Color([heat * 1.3, heat * 0.55, heat * 0.15, 1.0]);
        let tip = local(Vec2::new(across, MUZZLE - RECOIL * kick));
        w.require_mut::<Transform>(muzzle).position = Vec3::new(tip.x, tip.y, -0.2);
        let light = 5.0 * flash;
        w.require_mut::<Sprite>(muzzle).color = Color([light, light * 0.5, light * 0.15, flash]);
    }
    let body = local(jolt);
    w.require_mut::<Transform>("gun").position = Vec3::new(body.x, body.y, -0.3);
    let [fw, fh] = GUN_FRAME;
    for name in std::iter::once("gun").chain(BARRELS.iter().flat_map(|b| [b[0], b[1]])) {
        let mut sprite = w.require_mut::<Sprite>(name);
        sprite.frame = [(step % GUN_COLS) as u16 * fw, (step / GUN_COLS) as u16 * fh, fw, fh];
        sprite.flip = [flip, false];
        // Mirrored, the trunnion is as far from the right as it was from the left.
        let from_left = GUN_PIVOT[0] / f32::from(fw);
        sprite.anchor.x = if flip { 1.0 - from_left } else { from_left };
    }
}

/// Aim at the finger and fire while it is down, one round a trigger,
/// reloading when the magazine runs dry. A blown-up Turret does nothing.
fn turret(w: &mut World, input: &Input) {
    let tick = w.tick();
    if reloaded(w).is_some_and(|t| t >= 1.0) {
        let mut run = w.resource_mut::<Run>();
        run.ammo = AMMO;
        run.reload_from = None;
    }
    if w.resource::<Run>().storm.is_some_and(|s| s.blast.is_some()) {
        return;
    }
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
    let turn = math::atan2(-aim.x, aim.y);
    w.require_mut::<Transform>("turret").rotation = Quat::from_rotation_z(turn);
    w.resource_mut::<Run>().turn = turn;

    let ready = {
        let run = w.resource::<Run>();
        tick >= run.next_shot && run.ammo > 0
    };
    if !ready {
        return;
    }
    let mut run = w.resource_mut::<Run>();
    run.next_shot = tick + u64::from(Parashooter::HZ / SHOTS_PER_S);
    run.ammo -= 1;
    if run.ammo == 0 {
        run.reload_from = Some(tick);
    }
    let barrel = run.barrel as usize;
    run.barrel ^= 1;
    run.fired[barrel] = Some(tick);
    let triple = tick < run.triple_until;
    drop(run);
    // The round leaves the firing barrel's muzzle, as drawn, toward where
    // the barrels' lines cross.
    let (drawn, _, flip) = gun_frame(turn);
    let muzzle = PIVOT + Quat::from_rotation_z(drawn) * Vec3::new(barrel_x(barrel, flip), MUZZLE, 0.0);
    let aim = (PIVOT + aim * CONVERGE - muzzle).normalize_or(aim);
    let fan: &[f32] = if triple {
        &[-FAN, 0.0, FAN]
    } else {
        &[0.0]
    };
    for &turn in fan {
        let dir = Quat::from_rotation_z(turn) * aim;
        w.spawn((
            Transform {
                rotation: Quat::from_rotation_z(math::atan2(-dir.x, dir.y)),
                ..Transform::at(muzzle.x, muzzle.y, 0.1)
            },
            // A slim white-hot core; its trail is born where the shot was.
            Mesh::capsule(0.028, 0.34),
            Material::hex("#fff2d0").emissive(9.0, 6.0, 2.6),
            WorldSpace::default(),
            Emitter {
                shape: Shape::Point,
                rate: 700.0,
                lifetime: 0.16,
                speed: 0.0,
                spread: 0.0,
                gravity: Vec3::ZERO,
                size: [0.09, 0.0],
                color: [[5.0, 2.4, 0.5, 0.9], [2.4, 0.3, 0.05, 0.0]],
                bound: [-0.5, -3.5, -0.5, 0.5, 0.5, 0.5],
                ..Emitter::sparks()
            },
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
                explode(w, at, 1.0);
            }
            Hit::Body(e) => {
                w.despawn(e);
                w.resource_mut::<Run>().hit(tick, 10);
                burst(w, at, [4.0, 2.0, 0.6], SMOKE, 16);
            }
            Hit::Chute(e) => {
                burst(w, at, [1.2, 4.0, 3.6], [0.6, 0.55, 0.9], 14);
                tear_chute(w, e);
                w.resource_mut::<Run>().hit(tick, 10);
            }
            Hit::Bomber(e) => {
                w.despawn(e);
                w.resource_mut::<Run>().hit(tick, 50);
                explode(w, at, 1.4);
            }
            Hit::Bomb(e) => {
                w.despawn(e);
                w.resource_mut::<Run>().hit(tick, 40);
                explode(w, at, 0.9);
            }
            Hit::Crate(e, bonus) => {
                w.despawn(e);
                burst(w, at, [4.0, 4.0, 4.0], SMOKE, 24);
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
        if d.x.abs() < 1.5 && d.y.abs() < 0.4 {
            return Some(Hit::Bomber(e));
        }
    }
    for (e, (pose, c)) in w.query::<(&Transform, &Crate)>().iter() {
        if c.landed {
            continue;
        }
        let d = at - pose.position;
        if d.x.abs() < 0.6 && (-0.45..1.1).contains(&d.y) {
            return Some(Hit::Crate(e, c.bonus));
        }
    }
    for (e, (pose, _)) in w.query::<(&Transform, &Heli)>().iter() {
        let d = at - pose.position;
        if d.x.abs() < 1.1 && d.y.abs() < 0.45 {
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
        if !trooper.falling && d.x.abs() < 0.7 && (0.4..1.3).contains(&d.y) {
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
        Daylit { strength: 0.6, haze: 0.0 },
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
                ..Sprite::new("heli.tex", [2.7, 1.06])
            },
            Daylit { strength: 0.6, haze: 0.0 },
        ));
        // Coaxial rotors on the mast, which stands 0.1 forward of the middle.
        for (y, phase) in [(0.47, 0.0), (0.17, 1.4)] {
            w.spawn((
                Parent(heli),
                Transform::at(-from * 0.1, y, 0.05),
                Sprite::new("rotor.tex", [2.5, 0.14]),
                Rotor { phase },
                Daylit { strength: 0.6, haze: 0.0 },
            ));
        }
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
        Sprite::new("trooper.tex", [0.363, 0.85]),
        Trooper::default(),
        Daylit { strength: 0.6, haze: 0.0 },
    ));
    spawn_chute(w, trooper, 0.85);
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
            burst(w, Vec3::new(at, GROUND_Y + STAND, 0.0), [4.0, 2.0, 0.6], SMOKE, 20);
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
        if run.storm.is_none() && (run.left >= STORM || run.right >= STORM) {
            let side = if run.left >= STORM { -1.0 } else { 1.0 };
            run.storm = Some(Storm { side, ..Storm::default() });
        }
    }
}

/// The side's Landed Troopers run to the Turret; the first there plants a
/// charge, which blows the Turret up, and the Run ends.
fn storm(w: &mut World) {
    let Some(storm) = w.resource::<Run>().storm else {
        return;
    };
    let tick = w.tick();
    let dt = w.dt() * pace(w);
    let goal = storm.side * STORM_X;
    let mut arrived = false;
    for (_, (pose, trooper)) in w.query::<(&mut Transform, &Trooper)>().iter() {
        let x = pose.position.x;
        if !trooper.landed || x * storm.side <= 0.0 {
            continue;
        }
        let step = (goal - x).clamp(-RUN_SPEED * dt, RUN_SPEED * dt);
        pose.position.x += step;
        // A stride's bob while running; still once there.
        let bob = if step.abs() > 0.0 { 0.06 * math::sin(tick as f32 * 0.4).abs() } else { 0.0 };
        pose.position.y = GROUND_Y + STAND + bob;
        arrived |= (pose.position.x - goal).abs() < 0.01;
    }
    if arrived && storm.planted.is_none() {
        w.resource_mut::<Run>().storm.as_mut().unwrap().planted = Some(tick);
        w.spawn((
            Transform::at(storm.side * (STORM_X - 0.22), GROUND_Y + 0.12, 0.5),
            Mesh::sphere(0.08),
            Material::hex("#ff3b3b").emissive(5.0, 0.3, 0.3),
            Charge,
        ));
    }
    let charges: Vec<Entity> = w.query::<&Charge>().iter().map(|(e, _)| e).collect();
    for &e in &charges {
        let on = (tick / ticks(0.15)) % 2 == 0;
        w.get_mut::<Material>(e).unwrap().emissive = if on { [5.0, 0.3, 0.3] } else { [0.4, 0.0, 0.0] };
    }
    match (storm.planted, storm.blast) {
        (Some(planted), None) if tick >= planted + ticks(PLANT_S) => {
            for e in charges {
                w.despawn(e);
            }
            w.resource_mut::<Run>().storm.as_mut().unwrap().blast = Some(tick);
            explode(w, PIVOT, 1.8);
            explode(w, Vec3::new(storm.side * 0.9, GROUND_Y + 0.4, 0.0), 1.1);
        }
        (_, Some(blast)) if tick >= blast + ticks(BLAST_S) => {
            w.resource_mut::<Run>().over = true;
        }
        _ => {}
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
    // The art faces left; flip it to fly right. The nozzle is at its tail.
    w.spawn((
        Parent(bomber),
        Transform::default(),
        Sprite {
            flip: [from < 0.0, false],
            ..Sprite::new("jet.tex", [3.4, 0.9])
        },
        Daylit { strength: 0.6, haze: 0.0 },
    ));
    w.spawn((
        Parent(bomber),
        Transform::at(from * 1.6, -0.09, 0.05),
        Sprite {
            color: Color([4.0, 2.0, 0.8, 1.0]),
            ..Sprite::new("muzzle.tex", [0.8, 0.42])
        },
        Afterburner,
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
    let icon = match bonus {
        Bonus::Slow => "icon-slow.tex",
        Bonus::Triple => "icon-triple.tex",
        Bonus::Shock => "icon-shock.tex",
    };
    let crate_ = w.spawn((
        Transform::at(at.x, at.y, 0.0),
        Sprite::new("crate.tex", [0.75, 0.75]),
        Crate { bonus, landed: false },
        Daylit { strength: 0.6, haze: 0.0 },
    ));
    w.spawn((
        Parent(crate_),
        Transform::at(0.0, 0.0, 0.05),
        Sprite::new(icon, [0.5, 0.5]),
    ));
    spawn_chute(w, crate_, 0.8);
    crate_
}

/// Lower Crates. One that lands sends a Courier out of the Turret to fetch it.
fn crates(w: &mut World) {
    let dt = w.dt() * pace(w);
    let mut landed = Vec::new();
    for (e, (pose, c)) in w.query::<(&mut Transform, &mut Crate)>().iter() {
        if c.landed {
            continue;
        }
        pose.position.y -= CRATE_FALL * dt;
        if pose.position.y <= CRATE_REST {
            pose.position.y = CRATE_REST;
            c.landed = true;
            landed.push((e, pose.position.x));
        }
    }
    for (e, x) in landed {
        drop_chute(w, e);
        w.spawn((
            Transform::at(x.signum() * DOOR_X, GROUND_Y + STAND, 0.15),
            Sprite::new("trooper.tex", [0.363, 0.85]),
            Daylit { strength: 0.6, haze: 0.0 },
            Courier { cargo: Some(e), carrying: false },
        ));
    }
}

/// A Courier runs to its Crate, then drags it back; at the Turret it opens.
fn couriers(w: &mut World) {
    let dt = w.dt() * pace(w);
    let tick = w.tick();
    let moves: Vec<(Entity, Entity, bool)> = w
        .query::<&Courier>()
        .iter()
        .filter_map(|(e, c)| Some((e, c.cargo?, c.carrying)))
        .collect();
    for (e, cargo, carrying) in moves {
        let Some(crate_x) = w.get::<Transform>(cargo).map(|p| p.position.x) else {
            // Its Crate is gone, cleared by a Shockwave: back inside.
            w.despawn(e);
            continue;
        };
        let mut pose = w.get_mut::<Transform>(e).unwrap();
        let x = pose.position.x;
        // Fetching, it stops beside the Crate on the Turret's side; dragging
        // the Crate home, it is slower.
        let (goal, speed) = if carrying {
            (x.signum() * DOOR_X, RUN_SPEED * 0.6)
        } else {
            (crate_x - crate_x.signum() * 0.45, RUN_SPEED)
        };
        let step = (goal - x).clamp(-speed * dt, speed * dt);
        pose.position.x += step;
        pose.position.y = GROUND_Y + STAND + 0.06 * math::sin(tick as f32 * 0.4).abs();
        let there = (pose.position.x - goal).abs() < 0.01;
        let at = pose.position.x;
        drop(pose);
        if carrying {
            w.get_mut::<Transform>(cargo).unwrap().position.x = at + at.signum() * 0.45;
            if there {
                let bonus = w.get::<Crate>(cargo).unwrap().bonus;
                w.despawn(cargo);
                w.despawn(e);
                open_crate(w, bonus);
            }
        } else if there {
            w.get_mut::<Courier>(e).unwrap().carrying = true;
        }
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
    cleared.extend(w.query::<&Crate>().iter().filter(|(_, c)| !c.landed).map(|(e, _)| (e, 0)));
    cleared.extend(
        w.query::<&Trooper>()
            .iter()
            .filter(|(_, t)| !t.landed)
            .map(|(e, _)| (e, 10)),
    );
    let vehicles: Vec<(Vec3, f32)> = w
        .query::<(&Transform, &Heli)>()
        .iter()
        .map(|(_, (p, _))| (p.position, 0.8))
        .chain(w.query::<(&Transform, &Bomber)>().iter().map(|(_, (p, _))| (p.position, 1.1)))
        .collect();
    for (at, scale) in vehicles {
        explode(w, at, scale);
    }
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

/// Debris and smoke where something is shot down.
const SMOKE: [f32; 3] = [0.06, 0.06, 0.055];

/// The world behind the action, far to near: the sky's glow, stars, sun and
/// moon, the ranges, clouds and the ground under the Turret.
fn scenery(w: &mut World) {
    w.spawn_named(
        "horizon",
        (Transform::at(0.0, GROUND_Y + 6.0, -10.0), Sprite::new("sky.tex", [14.0, 14.0])),
    );
    w.spawn_named(
        "stars",
        (
            Transform::at(0.0, 11.0, -11.0),
            Sprite::new("stars.tex", [12.0, 18.0]),
            Parallax { depth: SKY_DEPTH, home: Vec2::new(0.0, 11.0) },
        ),
    );
    w.spawn_named("sun", (Transform::at(0.0, -10.0, -9.5), Sprite::new("sun.tex", [3.4, 3.4])));
    // Lit past 1.0, the moon blooms into its own halo.
    w.spawn_named(
        "moon",
        (
            Transform::at(0.0, -10.0, -9.5),
            Sprite {
                color: Color([3.2, 3.2, 3.4, 1.0]),
                ..Sprite::new("moon.tex", [1.25, 1.25])
            },
        ),
    );
    // Name, texture, size, place, light (strength, haze) and parallax depth.
    // The ground's grass tips stand 0.3 over GROUND_Y; the mount's plate top
    // sits under the gun's hub.
    let layers: [(&str, &str, [f32; 2], [f32; 3], [f32; 2], f32); 4] = [
        ("mountains", "mountains.tex", [12.0, 2.69], [0.0, GROUND_Y + 2.55, -8.0], [1.0, 0.25], 0.35),
        ("forest", "forest.tex", [12.0, 2.96], [0.0, GROUND_Y + 1.58, -6.0], [1.0, 0.05], 0.6),
        ("ground", "ground.tex", [12.0, 2.33], [0.0, GROUND_Y - 0.87, -1.0], [1.0, 0.0], 0.0),
        ("mount", "mount.tex", [2.15, 1.2], [0.0, GROUND_Y + 0.5, -0.5], [0.85, 0.0], 0.0),
    ];
    for (name, texture, size, [x, y, z], [strength, haze], depth) in layers {
        w.spawn_named(
            name,
            (
                Transform::at(x, y, z),
                Sprite::new(texture, size),
                Daylit { strength, haze },
                Parallax { depth, home: Vec2::new(x, y) },
            ),
        );
    }
    for (i, (x, y, speed)) in [(-2.5, 12.5, 0.12), (2.8, 9.2, -0.08), (0.5, 15.2, 0.05)]
        .into_iter()
        .enumerate()
    {
        let scale = 1.0 - i as f32 * 0.15;
        w.spawn((
            Transform::at(x, y, -4.0 - i as f32 * 0.5),
            Sprite::new("cloud.tex", [4.0 * scale, 1.62 * scale]),
            Cloud { speed },
            Daylit { strength: 1.0, haze: 0.15 },
        ));
    }
}

/// How far the sky's bodies and the clouds shift against the tilt.
const SKY_DEPTH: f32 = 0.15;
const CLOUD_DEPTH: f32 = 0.4;

/// Spin rotors, flap torn canopies, drift clouds and shift the scenery
/// against the device's tilt; presentation only, never read by the rules.
fn motion(w: &mut World) {
    let t = w.tick() as f32 / Parashooter::HZ as f32;
    let dt = w.dt() * pace(w);
    for (_, (pose, rotor)) in w.query::<(&mut Transform, &Rotor)>().iter() {
        pose.scale.x = math::cos(t * 28.0 + rotor.phase).abs().max(0.15);
    }
    for (_, (pose, _)) in w.query::<(&mut Transform, &Afterburner)>().iter() {
        pose.scale = Vec3::new(1.0 + 0.25 * math::sin(t * 61.0), 1.0 + 0.1 * math::sin(t * 47.0), 1.0);
    }
    // A torn canopy flaps, sways and sags; its neon rim stutters.
    let tick = w.tick();
    let mut torn = Vec::new();
    for (e, (pose, chute)) in w.query::<(&mut Transform, &Chute)>().iter() {
        let Some(at) = chute.torn else { continue };
        let age = (tick - at) as f32 / Parashooter::HZ as f32;
        let sag = (age / 0.6).min(1.0);
        pose.scale = Vec3::new(1.0 + 0.1 * math::sin(age * 38.0), 1.0 - 0.3 * sag, 1.0);
        pose.position.x = 0.07 * math::sin(age * 21.0);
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
    let ease = (w.dt() * 3.0).min(1.0);
    let (before, sway) = {
        let mut run = w.resource_mut::<Run>();
        let before = run.sway;
        let next = run.sway + (run.tilt - run.sway) * ease;
        run.sway = next;
        (before, run.sway)
    };
    for (_, (pose, layer)) in w.query::<(&mut Transform, &Parallax)>().iter() {
        // Tilts are small next to the view, so the shift is in world units per full tilt.
        pose.position.x = layer.home.x - sway.x * layer.depth;
        pose.position.y = layer.home.y - sway.y * layer.depth * 0.5;
    }
    for (_, (pose, cloud)) in w.query::<(&mut Transform, &Cloud)>().iter() {
        pose.position.x += cloud.speed * dt - (sway.x - before.x) * CLOUD_DEPTH;
        pose.position.y -= (sway.y - before.y) * CLOUD_DEPTH * 0.5;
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

/// A vehicle's death: a swelling fireball, fire sparks, black smoke rolling up
/// and debris falling away. `scale` 1 is a helicopter's.
fn explode(w: &mut World, at: Vec3, scale: f32) {
    let tick = w.tick();
    let until = tick + ticks(2.2);
    w.spawn((
        Transform::at(at.x, at.y, 0.6),
        Sprite::new("muzzle.tex", [1.0, 1.0]),
        Fireball { born: tick, size: 3.2 * scale },
        Fx { until: tick + ticks(FIREBALL_S) },
    ));
    let n = |count: f32| (count * scale) as u32;
    let spread = std::f32::consts::PI;
    let bound = [-6.0, -8.0, -1.0, 6.0, 6.0, 1.0];
    w.spawn((
        Transform::at(at.x, at.y, 0.5),
        Emitter {
            spread,
            speed: 7.0 * scale,
            drag: 2.2,
            gravity: Vec3::new(0.0, -2.0, 0.0),
            size: [0.22 * scale, 0.0],
            color: [[8.0, 3.6, 0.9, 1.0], [5.0, 0.8, 0.1, 0.0]],
            bound,
            ..Emitter::sparks().rate(0.0).lifetime(0.7).seed(tick).burst(n(70.0))
        },
        Fx { until },
    ));
    w.spawn((
        Transform::at(at.x, at.y, 0.4),
        Emitter {
            spread,
            speed: 1.6 * scale,
            drag: 1.5,
            gravity: Vec3::new(0.0, 0.9, 0.0),
            size: [0.45 * scale, 1.3 * scale],
            color: [[0.07, 0.06, 0.06, 0.85], [0.18, 0.17, 0.16, 0.0]],
            additive: false,
            bound,
            ..Emitter::sparks().rate(0.0).lifetime(1.9).seed(tick + 1).burst(n(26.0))
        },
        Fx { until },
    ));
    w.spawn((
        Transform::at(at.x, at.y, 0.45),
        Emitter {
            spread,
            speed: 6.0 * scale,
            drag: 0.4,
            gravity: Vec3::new(0.0, -9.0, 0.0),
            size: [0.13, 0.1],
            color: [[0.1, 0.1, 0.09, 1.0], [0.05, 0.05, 0.05, 1.0]],
            additive: false,
            bound,
            ..Emitter::sparks().rate(0.0).lifetime(1.4).seed(tick + 2).burst(n(24.0))
        },
        Fx { until },
    ));
}

/// Swell each fireball and fade it from white-hot to dark red.
fn fireballs(w: &mut World) {
    let tick = w.tick();
    for (_, (pose, sprite, ball)) in w.query::<(&mut Transform, &mut Sprite, &Fireball)>().iter() {
        let t = ((tick - ball.born) as f32 / ticks(FIREBALL_S) as f32).min(1.0);
        pose.scale = Vec3::splat(ball.size * (0.3 + 0.7 * (1.0 - (1.0 - t) * (1.0 - t))));
        let heat = 1.0 - t;
        sprite.color = Color([9.0 * heat + 0.4, 4.0 * heat * heat, 1.2 * heat * heat * heat, heat]);
    }
}

/// A burst of sparks and debris where something was shot down.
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
