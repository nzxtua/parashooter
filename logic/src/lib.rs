use exact_game::audio::{self, AudioListener, AudioSource, Sample, Spatial};
use exact_game::emitter::{Shape, WorldSpace};
use exact_game::*;

#[derive(Default, Args)]
pub struct Options {
    /// Each Run has its own seed, so a new seed also restarts the world.
    pub seed: u64,
    #[live]
    pub paused: bool,
    /// Volumes, 0 to 1: everything, then effects and the announcer within it.
    #[live]
    pub master: f64,
    #[live]
    pub sfx: f64,
    #[live]
    pub voice: f64,
    #[live]
    pub music: f64,
    /// Whether explosions shake the view.
    #[live]
    pub shake: bool,
    /// Lite graphics, for weak GPUs: see `graphics`.
    #[live]
    pub lite: bool,
    /// Restarts the world too: a daily Run is played again on the same seed.
    pub attempt: u64,
}

/// World units from the bottom of the screen to the top.
pub const VIEW_HEIGHT: f32 = 20.0;
pub const GROUND_Y: f32 = 1.6;
/// Landed Troopers on one side that storm the Turret: they advance on it,
/// mine it and blow it up, which ends the Run, unless the Last Stand stops them.
pub const STORM: u32 = 4;
/// Where stormers stop and plant the charge, either side of the Turret.
const STORM_X: f32 = 1.3;
const RUN_SPEED: f32 = 1.8;
/// The charge's fuse.
const PLANT_S: f32 = 1.2;
/// The Last Stand: stormers raise their rifles this long, then advance at this
/// speed; each stand in a Run after the first is this much quicker.
const RALLY_S: f32 = 0.7;
const STORM_SPEED: f32 = 0.8;
const STORM_HASTE: f32 = 0.5;
/// Rounds that stop a stormer, and how far each knocks him back.
const STORMER_HITS: u32 = 2;
const KNOCK_X: f32 = 0.12;
/// A finger below this height on the stormed side has the guard fire along
/// the ground; anywhere else the gun keeps firing at the sky.
const LOW_Y: f32 = GROUND_Y + 3.0;
/// The guard's rifle muzzle, from the Turret's middle and the ground.
const RIFLE_X: f32 = 1.15;
const RIFLE_Y: f32 = GROUND_Y + 0.55;
/// Landed Troopers wait in line beside the Turret: the first slot's distance
/// from the pivot, the gap between slots, and the pause to get up after landing.
const QUEUE_X: f32 = STORM_X + 1.3;
const QUEUE_GAP: f32 = 0.5;
const GET_UP_S: f32 = 0.35;
/// From the Turret's fall to the end of the Run, and the world's pace in it.
const DOWN_S: f32 = 1.2;
const DOWN_PACE: f32 = 0.25;
/// A big kill holds the world still this long.
const FREEZE_S: f32 = 0.07;
/// The view shakes this long after a blast.
const SHAKE_S: f32 = 0.45;
/// tools/booms.mjs stores the explosions this much quieter, so they don't clip.
const BOOM_HEADROOM: f32 = 2.0;
/// From the pivot to the barrels' tips.
const MUZZLE: f32 = 1.7;
/// Rounds in a full magazine, and the time to load the next.
pub const AMMO: u32 = 50;
const RELOAD_S: f32 = 1.6;
/// The gun's frames in gun.tex (its body), barrel.tex (its left barrel) and
/// gun-glow.tex (that barrel's light): turned right by 0°, 3° … 81°, flipped
/// for the left.
const GUN_STEP: f32 = 3.0;
const GUN_FRAMES: u32 = 28;
const GUN_COLS: u32 = 5;
/// An atlas's frame size, the trunnion's place in a frame (from the left, and
/// from the top) and its texels to a world unit, as tools/cutout.mjs prints them.
struct GunAtlas {
    frame: [u16; 2],
    pivot: [f32; 2],
    ppu: f32,
}
const GUN: GunAtlas = GunAtlas { frame: [341, 337], pivot: [98.0, 244.0], ppu: 140.0 };
const BARREL: GunAtlas = GunAtlas { frame: [271, 247], pivot: [36.0, 244.0], ppu: 140.0 };
const GLOW: GunAtlas = GunAtlas { frame: [136, 124], pivot: [18.0, 122.0], ppu: 70.0 };
/// The barrels' axes either side of the trunnion (axesPx over GUN.ppu);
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
/// The spring that swings the drawn gun onto its aim: its rate, and its damping,
/// just under critical, so a wide swing overshoots a little.
const SWING_RATE: f32 = 60.0;
const SWING_DAMPING: f32 = 0.75;
/// Each barrel's sprite, glow and flash, by name.
const BARRELS: [[&str; 3]; 2] = [["barrel-0", "glow-0", "muzzle-0"], ["barrel-1", "glow-1", "muzzle-1"]];
/// One day and night, and where a Run starts in it: before dawn.
pub const DAY_S: f32 = 180.0;
const DAY_START: f32 = 0.08;
/// The barrel's pivot, which aim and shots start from.
pub const PIVOT: Vec3 = Vec3::new(0.0, GROUND_Y + 1.25, 0.0);

const SHOT_SPEED: f32 = 22.0;
const SHOTS_PER_S: u32 = 4;
/// Rapid Fire's rate, and how long it lasts.
const RAPID_PER_S: u32 = 8;
const RAPID_S: f32 = 8.0;
const HELI_SPEED: f32 = 2.4;
/// How fast Troopers come down: quicker each Wave, up to a limit. Speed, more
/// than numbers, is what makes a Wave harder, so the sky stays readable.
const FALL_SPEED: f32 = 1.8;
const FALL_GROWTH: f32 = 0.38;
const FALL_GROWTH_MAX: f32 = 2.0;
pub fn fall_speed(wave: u32) -> f32 {
    FALL_SPEED * (1.0 + (FALL_GROWTH * wave.saturating_sub(1) as f32).min(FALL_GROWTH_MAX))
}
/// Helicopters enter and leave out of sight on the widest phone.
const OFFSCREEN_X: f32 = 8.0;
/// Where Troopers may drop: clear of the Turret, and visible on a 21:9 phone.
/// One helicopter's drops each take a lane of their own.
const LANES: [f32; 6] = [-3.5, -2.55, -1.6, 1.6, 2.55, 3.5];
const LANE_SWAY: f32 = 0.2;
/// Seconds between helicopters as the first Wave opens, how each Wave shortens
/// them, and the shortest.
const HELI_GAP_S: f32 = 1.9;
const HELI_GAP_SHRINK: f32 = 0.85;
const HELI_GAP_MIN_S: f32 = 1.3;
/// Troopers a helicopter carries: one in the first Wave, this many more on
/// average each Wave, up to `LOAD_MAX`.
const LOAD_GROWTH: f32 = 0.3;
pub const LOAD_MAX: usize = 3;
/// Armoured helicopters come from this Wave on, this often and this much
/// oftener each Wave, and take this many hits.
const ARMOUR_FROM_WAVE: u32 = 3;
const ARMOUR_CHANCE: f32 = 0.15;
const ARMOUR_GROWTH: f32 = 0.1;
const ARMOUR_CHANCE_MAX: f32 = 0.6;
pub const ARMOUR_HITS: u32 = 3;
/// A round it stops lights an armoured helicopter up this long, and bounces it
/// up to about this far.
const DENT_FLASH_S: f32 = 0.09;
const KNOCK_Y: f32 = 0.22;
/// A Trooper's centre when standing.
const STAND: f32 = 0.425;

/// How long one killed on the ground takes to go down, and lies before he fades.
const TOPPLE_S: f32 = 0.42;
const LIE_S: f32 = 1.6;
const LIE_FADE_S: f32 = 0.5;
/// How long a canopy takes to sink to the grass, and lies there before it fades.
const SINK_S: f32 = 0.55;
const SPREAD_S: f32 = 1.4;
const SPREAD_FADE_S: f32 = 0.6;
/// The canopy without its lines, in the texels of the parachute's art.
const CANOPY: [u16; 4] = [0, 0, 640, 252];
const CHUTE_U: f32 = 1.3 / 640.0;

/// What leaves a helicopter keeps its speed and loses it to the air over this
/// long. It is let go early by the distance that takes, to land in its lane.
const DRIFT_S: f32 = 0.35;
/// How fast a canopy's jerk dies away, and how fast it bounces.
const JERK_FADE: f32 = 2.5;
const JERK_RATE: f32 = 9.0;
/// From the door to a canopy that has caught the air, and until nothing is left of the jerk.
const OPEN_S: f32 = 0.55;
const JUMP_S: f32 = 2.5;

/// A downed helicopter's fall: its pull, and the least distance from the Turret
/// it hits the ground at, so that no wreck looks like the end of the Run.
const WRECK_PULL: f32 = 7.0;
const WRECK_CLEAR: f32 = 2.4;
/// Its art, nose down 0°, 6° … 48°, three square cells a row.
const WRECK_CELL: u16 = 332;
const WRECK_CELLS: u16 = 9;
/// A Trooper without a parachute drops like a stone.
const STONE_SPEED: f32 = 9.0;
/// How far a falling Trooper reaches to crush a Landed one below.
const CRUSH_X: f32 = 0.5;
/// Consecutive hits per Combo level, and the top level.
const COMBO_STEP: u32 = 3;
const COMBO_MAX: u32 = 8;
/// A Wave of rising attack, then a calm with no new helicopters.
pub const WAVE_S: f32 = 35.0;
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
/// How far either side of them the sky glows about the sun.
const GLOW_SPAN: f32 = 0.08;
/// Every this many Waves, a fighter crosses with a bomb for the Turret.
pub const BOMBER_EVERY: u32 = 3;
/// Into the Wave: the warning light, then the bomber.
const WARN_S: f32 = 8.0;
const BOMBER_S: f32 = 10.0;
const BOMBER_Y: f32 = 18.4;
const BOMBER_SPEED: f32 = 4.0;
/// A bomb's mean speed, which times its fall, and the speed it is let go at.
const BOMB_SPEED: f32 = 2.6;
const BOMB_START: f32 = 1.0;
/// Missiles cross the sky from this Wave on, at random heights and gaps.
const MISSILE_FROM_WAVE: u32 = 2;
const MISSILE_GAP_S: std::ops::Range<f32> = 6.0..11.0;
const MISSILE_Y: std::ops::Range<f32> = 9.0..15.0;
/// What crosses the sky: a cruise missile, a faster rocket that is worth more,
/// and a slow Shahed drone on a buzzing piston engine.
struct MissileKind {
    foe: Foe,
    art: &'static str,
    /// Width and height in world units, from the pictures' proportions. In
    /// scale with the jet (18 m) and the helicopter (16 m), only the smallest
    /// are drawn larger than life, so a phone can still hit them.
    size: [f32; 2],
    speed: f32,
    points: u32,
    /// A rocket motor: an afterburner flame and a smoke trail.
    jet: bool,
    sound: &'static str,
}
const MISSILES: [MissileKind; 3] = [
    MissileKind { foe: Foe::Cruise, art: "cruise.tex", size: [1.9, 0.39], speed: 4.6, points: 30, jet: true, sound: "jet" },
    MissileKind { foe: Foe::Rocket, art: "rocket.tex", size: [1.8, 0.33], speed: 6.4, points: 40, jet: true, sound: "jet" },
    MissileKind { foe: Foe::Shahed, art: "shahed.tex", size: [1.2, 0.59], speed: 2.6, points: 20, jet: false, sound: "moped" },
];
/// From this Wave a Shahed dives on the Turret instead of passing, from at
/// least this high, down this steep line at this speed.
const DIVE_FROM_WAVE: u32 = 4;
const DIVE_Y: f32 = 11.5;
const DIVE_DEG: f32 = 70.0;
const DIVE_SPEED: f32 = 3.4;
const DIVE_POINTS: u32 = 40;
/// shahed-dive.tex: the nose going down, a square cell a step, and its side in
/// texels and in world units.
const DIVE_CELLS: u32 = 3;
const DIVE_CELL: u16 = 336;
const DIVE_CELL_U: f32 = 1.2 * 336.0 / 320.0;
/// Quadcopters come from this Wave on: each flies over the
/// Turret, hovers, and drops a small bomb.
const QUAD_FROM_WAVE: u32 = 3;
const QUAD_GAP_S: std::ops::Range<f32> = 14.0..20.0;
const QUAD_Y: std::ops::Range<f32> = 9.5..11.5;
const QUAD_WIDTH: f32 = 1.0;
/// quad.tex and quad-empty.tex: the drone, 160 texels wide, leaning.
const QUAD_ART: Turned = Turned { step: 2.0, half: 8, cols: 6, cell: [176, 116] };
const QUAD_SPEED: f32 = 2.2;
const QUAD_HOVER_S: f32 = 2.5;
/// Bombs drawn at these scales of bomb.tex; both keep the same generous reach.
const BOMBER_BOMB: f32 = 0.75;
const QUAD_BOMB: f32 = 0.3;
/// Where a bomb strikes the Turret.
const BOMB_HIT_Y: f32 = PIVOT.y + 0.5;
/// bomb.tex: the bomb, 160 texels long, as it wobbles.
const BOMB_ART: Turned = Turned { step: 1.0, half: 4, cols: 9, cell: [60, 168] };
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
/// How long the fireball takes to burn out into smoke, once the flash has gone.
const BLAST_S: f32 = 1.15;
/// Shots fired up to this long after a hit cannot miss: holding fire
/// through a kill, then moving on, keeps Combo.
const GRACE_S: f32 = 0.35;
/// The night's cover: foes go dark, and only gunfire and blasts light them. It
/// starts with the second night, so nobody learns the game in the dark.
const COVER: f32 = 0.7;
const COVER_FROM_S: f32 = 60.0;
/// How far a tracer and a full-size fireball light the sky.
const SHOT_LIGHT: f32 = 2.4;
const FIRE_LIGHT: f32 = 3.0;
/// What a flash throws on the scenery: its colour, and how much of it still shows by day.
const FLASH_GLOW: [f32; 3] = [1.0, 0.55, 0.2];
const FLASH_BY_DAY: f32 = 0.25;
/// A score popup's life, its glyphs' size, and their cell in digits.tex.
const POPUP_S: f32 = 0.8;
const GLYPH: [f32; 2] = [0.28, 0.38];
const GLYPH_CELL: [u16; 2] = [44, 60];
/// The music's layers, and the Combo that brings each in.
const TRACKS: [(&str, u32); 4] = [("music-pulse", 1), ("music-arp", 2), ("music-pad", 4), ("music-lead", 6)];
/// Kills this close together make a Spree; its levels start at these counts.
const SPREE_GAP_S: f32 = 1.5;
const SPREE: [u32; 6] = [2, 3, 5, 7, 10, 15];
/// The announcer's lines from Multi up; a line waits this long after the last,
/// unless it names a higher level.
const VOICES: [&str; 5] = ["voice-multi", "voice-mega", "voice-ultra", "voice-monster", "voice-outstanding"];
const VOICE_GAP_S: f32 = 2.5;
/// How long a Spree's sticker shows.
const STICKER_S: f32 = 1.3;

#[derive(Default, Component)]
pub struct Shot {
    pub velocity: Vec3,
    pub fired: u64,
    /// The guard's, along the ground: it hits only stormers and never breaks Combo.
    pub low: bool,
}
#[derive(Default, Component)]
pub struct Heli {
    pub velocity_x: f32,
    /// Where it drops, in its order of flight; the first `load` are used.
    pub drops: [f32; LOAD_MAX],
    pub load: u32,
    pub dropped: u32,
    /// Its first drop is a Crate with this bonus.
    pub cargo: Option<Bonus>,
    pub armoured: bool,
    /// Hits its armour still takes before the one that downs it.
    pub armour: u32,
    /// When its armour last stopped a round, on the world's clock, and how far
    /// the blow has it off its line of flight now.
    pub dented: Option<f32>,
    pub knock: f32,
}
#[derive(Default, Component)]
pub struct Trooper {
    pub landed: bool,
    /// Its parachute was shot through.
    pub falling: bool,
    /// When, on the world's clock.
    pub falling_since: f32,
    /// When it touched down, for the landing's squash.
    pub landed_at: f32,
    /// The guard's rounds it has taken.
    pub wounds: u32,
    /// Offsets its swing under the canopy from its neighbours'.
    pub phase: f32,
}
/// Fresh out of a helicopter: it drifts on, and its canopy opens with a jerk.
#[derive(Default, Component)]
pub struct Jump {
    pub since: f32,
    pub velocity_x: f32,
    /// The speed it settles to under its canopy.
    pub fall: f32,
}
/// A downed helicopter on its way to the ground. Only for show: it hits nothing.
#[derive(Default, Component)]
pub struct Wreck {
    pub since: f32,
    pub velocity: Vec3,
}
/// Killed on the ground: a puppet going down on its back. It is no Trooper any more.
#[derive(Default, Component)]
pub struct Fallen {
    pub since: f32,
    /// Where his feet were.
    pub x: f32,
}
/// A canopy let go of on landing, sinking to the grass beside who hung on it.
#[derive(Default, Component)]
pub struct Canopy {
    pub since: f32,
    pub from: Vec2,
}
/// A figure on the ground drawn as a puppet (a Landed Trooper, a Courier): the
/// run cycle's phase, how far into a run it is (0 stands, 1 runs), which way
/// it faces (1 right), where it stood last tick, and its breathing's offset.
#[derive(Default, Component)]
pub struct Gait {
    pub cycle: f32,
    pub running: f32,
    pub facing: f32,
    pub last_x: f32,
    pub phase: f32,
    /// Standing, it faces away from the Turret, as the guard does.
    pub outward: bool,
}
/// One part of a Landed Trooper's puppet, posed every tick by `gait`.
#[derive(Default, Component)]
pub struct Limb {
    pub body: Entity,
    pub part: Part,
    pub near: bool,
    /// Where it hangs on its parent, facing right.
    pub at: [f32; 2],
    pub z: f32,
}
#[derive(Default, Clone, Copy, PartialEq, Debug, Data)]
pub enum Part {
    #[default]
    Torso,
    Head,
    Arm,
    Forearm,
    Rifle,
    Thigh,
    Shin,
}
/// A hanging or falling Trooper's figure, turned by picking a cell of its atlas.
#[derive(Default, Component)]
pub struct Figure;
/// A puppet part on the far side of the body, drawn in its shadow.
#[derive(Default, Component)]
pub struct Far;
#[derive(Default, Component)]
pub struct Chute {
    /// When a shot tore it; it stays on, fluttering, as the Trooper falls.
    pub torn: Option<f32>,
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
/// The gunner's mate, who holds the stormed side with his rifle.
#[derive(Default, Component)]
pub struct Guard;
/// A foe's picture, dark in the night's cover until something lights it.
#[derive(Default, Component)]
pub struct Cover;
/// A blinking light on a foe, so it can be found in the dark.
#[derive(Default, Component)]
pub struct Beacon {
    pub color: [f32; 3],
    pub phase: f32,
}
/// A glyph of a score popup, rising and fading.
#[derive(Default, Component)]
pub struct Popup {
    pub born: u64,
    pub y: f32,
}
/// A layer of the music, by its place in `TRACKS`.
#[derive(Default, Component)]
pub struct Track(pub u32);
/// The gauge of a bonus that runs out: its icon, or its bar.
#[derive(Default, Component)]
pub struct Timer {
    pub bonus: Bonus,
    pub bar: bool,
}
/// The red glow on a side one Landed short of a storm.
#[derive(Default, Component)]
pub struct Danger(pub f32);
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
pub struct Bomb {
    /// Its speed down now, and how much it gains a second.
    pub speed: f32,
    pub pull: f32,
}
/// What a Kill destroyed, in the order the menus list them.
#[derive(Default, Clone, Copy, PartialEq, Debug, Data)]
pub enum Foe {
    #[default]
    Trooper,
    Heli,
    Cruise,
    Rocket,
    Shahed,
    Quad,
    Bomb,
    Bomber,
}
pub const FOES: usize = 8;

/// A missile crossing the sky; shooting it scores its points.
#[derive(Default, Component)]
pub struct Missile {
    pub foe: Foe,
    pub velocity_x: f32,
    /// It dives on the Turret; when it nosed down.
    pub dives: bool,
    pub diving: Option<f32>,
    pub points: u32,
    /// Half its width and height, where a shot hits it.
    pub reach: [f32; 2],
}
/// A quadcopter on its way to hover over the Turret, then away.
#[derive(Default, Component)]
pub struct Quad {
    /// The side it came from, -1 left, 1 right.
    pub from: f32,
    pub hover_x: f32,
    /// Its height, under the bob.
    pub y: f32,
    pub velocity_x: f32,
    /// Seconds it has hovered.
    pub hovered: f32,
    pub dropped: bool,
}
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
    Rapid,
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

/// What brought the Turret down.
#[derive(Default, Clone, Copy, PartialEq, Debug, Data)]
pub enum Cause {
    #[default]
    Storm,
    Bomb,
    Shahed,
}

#[derive(Default, Resource)]
pub struct Run {
    pub score: u32,
    /// Kills so far, by `Foe`.
    pub kills: [u32; FOES],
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
    /// The side of a stand just won, until the finger leaves its ground: the gun
    /// holds its fire, or its rounds along the horizon would break Combo.
    held: Option<f32>,
    /// Storms so far: each comes on quicker.
    pub stands: u32,
    /// When the Turret fell, and to what; the Run ends `DOWN_S` later.
    pub down: Option<u64>,
    pub cause: Cause,
    /// Seconds at the world's pace: slow-mo slows it and a freeze stops it, so
    /// whatever moves by it does too.
    pub clock: f32,
    freeze_until: u64,
    /// The last blast that shook the view, and how hard.
    shaken_at: u64,
    shaken: f32,
    /// The player has crushed a Landed Trooper.
    crushed: bool,
    /// The gun's turn in radians, anticlockwise from straight up.
    turn: f32,
    /// The turn it is drawn at, which springs after that one, and how fast it moves.
    shown: f32,
    swing: f32,
    /// The device's tilt from where the player held it at first, -1 to 1 a side,
    /// and its eased follower that the scenery shifts by.
    tilt: Vec2,
    sway: Vec2,
    last_hit: Option<u64>,
    slow_until: u64,
    triple_until: u64,
    rapid_until: u64,
    /// Kills in the current Spree, and when the last was.
    spree_kills: u32,
    last_kill: Option<u64>,
    /// The level shown (1 Double … 6 Outstanding), when, and how many shown so far.
    spree: u32,
    spree_at: u64,
    spree_shown: u32,
    /// The announcer's last line: its level and when.
    voiced: u32,
    voiced_at: Option<u64>,
    bomber_from: f32,
    next_shot: u64,
    /// The barrel to fire next, and when each last fired.
    barrel: u32,
    fired: [Option<u64>; 2],
    next_heli: u64,
    /// When the next missile is due.
    next_missile: u64,
    next_quad: u64,
}

#[derive(Default, Clone, Copy, PartialEq, Debug, Data)]
pub struct Storm {
    /// -1 left of the Turret, 1 right.
    pub side: f32,
    /// Seconds since it began, at the world's pace: slow-mo slows the fuse too.
    pub age: f32,
    /// The age at which the charge was planted.
    pub planted: Option<f32>,
}

pub struct Parashooter;
impl Game for Parashooter {
    const ID: &'static str = "parashooter";
    const HZ: u32 = 120;
    // Sprites carry their own soft edges, so 4x MSAA only multiplied fill on phones.
    const SAMPLES: SceneSamples = SceneSamples::One;
    const ASSETS: &'static [&'static str] = &[
        "rig-head.tex",
        "rig-torso.tex",
        "rig-arm.tex",
        "rig-forearm.tex",
        "rig-thigh.tex",
        "rig-shin.tex",
        "rig-rifle.tex",
        "sky.tex",
        "stars.tex",
        "sun.tex",
        "moon.tex",
        "mountains.tex",
        "forest.tex",
        "ground.tex",
        "cloud.tex",
        "cloud-bank.tex",
        "cloud-heap.tex",
        "mist.tex",
        "halo.tex",
        "heli.tex",
        "rotor.tex",
        "trooper-swing.tex",
        "chute.tex",
        "chute-rim.tex",
        "chute-torn.tex",
        "chute-rim-torn.tex",
        "jet.tex",
        "bar.tex",
        "ammo-panel.tex",
        "mount.tex",
        "gun.tex",
        "barrel.tex",
        "gun-glow.tex",
        "muzzle.tex",
        "crate.tex",
        "bomb.tex",
        "blast-0.tex",
        "blast-1.tex",
        "puff.tex",
        "cruise.tex",
        "rocket.tex",
        "shahed.tex",
        "shahed-dive.tex",
        "heli-armoured.tex",
        "heli-wreck.tex",
        "digits.tex",
        "quad.tex",
        "quad-empty.tex",
        "icon-slow.tex",
        "icon-triple.tex",
        "icon-shock.tex",
        "icon-rapid.tex",
        "voice-multi.sound",
        "voice-mega.sound",
        "voice-ultra.sound",
        "voice-monster.sound",
        "voice-outstanding.sound",
        "blast.sound",
        "boom.sound",
        "shot.sound",
        "tear.sound",
        "hit.sound",
        "pickup.sound",
        "bonus-off.sound",
        "rotor.sound",
        "jet.sound",
        "moped.sound",
        "whine.sound",
        "dive.sound",
        "alarm.sound",
        "music-pulse.sound",
        "music-arp.sound",
        "music-pad.sound",
        "music-lead.sound",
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
        w.register::<Spatial>();
        w.register::<Heli>();
        w.register::<Trooper>();
        w.register::<Jump>();
        w.register::<Wreck>();
        w.register::<Fallen>();
        w.register::<Canopy>();
        w.register::<Limb>();
        w.register::<Figure>();
        w.register::<Cell>();
        w.register::<Gait>();
        w.register::<Far>();
        w.register::<Chute>();
        w.register::<Rim>();
        w.register::<Daylit>();
        w.register::<Parallax>();
        w.register::<Afterburner>();
        w.register::<Charge>();
        w.register::<Guard>();
        w.register::<Cover>();
        w.register::<Beacon>();
        w.register::<Popup>();
        w.register::<Track>();
        w.register::<Timer>();
        w.register::<Danger>();
        w.register::<Bomber>();
        w.register::<Bomb>();
        w.register::<Missile>();
        w.register::<Quad>();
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
        w.insert_resource(Mix {
            sfx: args.sfx as f32,
            voice: args.voice as f32,
            music: args.music as f32,
        });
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
            bloom: Some(BLOOM),
            ..Environment::default()
        });
        graphics(w, args.lite);
        w.spawn_named(
            "camera",
            (
                Transform::at(0.0, VIEW_HEIGHT / 2.0, 30.0),
                Camera::orthographic(VIEW_HEIGHT),
                AudioListener,
            ),
        );
        sounds(w);
        w.spawn_named(
            "sunlight",
            (
                Transform::at(3.0, 20.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
                // Nothing in a side-on sprite world receives a shadow.
                DirectionalLight { shadows: false, ..DirectionalLight::default() },
            ),
        );
        scenery(w);
        warm_up(w);
        let turret = w.spawn_named("turret", Transform::at(PIVOT.x, PIVOT.y, 0.0));
        // The gun's frames, each a sprite about the trunnion: the body over its
        // two barrels, which recoil into it; the glow is a barrel's faint light
        // again, so the aim reads in the dark.
        let mut layers = vec![("gun", "gun.tex", -0.3, &GUN)];
        for [barrel, glow, _] in BARRELS {
            layers.extend([(barrel, "barrel.tex", -0.32, &BARREL), (glow, "gun-glow.tex", -0.31, &GLOW)]);
        }
        for (name, texture, z, atlas) in layers {
            let [fw, fh] = atlas.frame.map(f32::from);
            let anchor = Vec2::new(atlas.pivot[0] / fw, 1.0 - atlas.pivot[1] / fh);
            w.spawn_named(
                name,
                (
                    Parent(turret),
                    Transform::at(0.0, 0.0, z),
                    Sprite {
                        anchor,
                        frame: [0, 0, atlas.frame[0], atlas.frame[1]],
                        ..Sprite::new(texture, [fw / atlas.ppu, fh / atlas.ppu])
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
        // The ammo gauge: a panel on the emplacement's foot, its cells lit
        // left to right.
        w.spawn((
            Transform::at(0.0, GAUGE_Y, GAUGE_Z),
            Sprite::new("ammo-panel.tex", [GAUGE_PANEL, GAUGE_PANEL * 288.0 / 1178.0]),
            Daylit { strength: 0.8, haze: 0.0 },
        ));
        let pitch = GAUGE_W / GAUGE_CELLS as f32;
        for i in 0..GAUGE_CELLS {
            let x = -GAUGE_W / 2.0 + pitch * (i as f32 + 0.5);
            w.spawn((
                Transform::at(x, GAUGE_Y, GAUGE_Z + 0.01),
                Sprite::new("bar.tex", [pitch * 0.68, 0.13]),
                Cell(i),
            ));
        }
        timers(w);
        for side in [-1.0, 1.0] {
            w.spawn((
                Transform::at(side * 3.4, GROUND_Y + 0.2, 0.2),
                Sprite {
                    color: Color([0.0; 4]),
                    ..Sprite::new("muzzle.tex", [4.6, 2.2])
                },
                Danger(side),
            ));
        }
        for (i, (name, _)) in TRACKS.into_iter().enumerate() {
            w.spawn((AudioSource::new(name).gain(0.0), Track(i as u32)));
        }
        // The title shows the world paused, so its first frame is already lit.
        daylight(w);
        publish(w);
    }
    fn paused(args: &Options) -> bool {
        args.paused
    }
    /// Paused, the picture cannot change, so the canvas stops drawing.
    fn render_idle(_: &World, args: &Options) -> bool {
        args.paused
    }
    /// Lite frames cost about a third of full ones, so they can afford more
    /// pixels than the low rung's half.
    fn render_scale(args: &Options) -> f32 {
        if args.lite { 0.75 } else { AUTO_RENDER_SCALE }
    }
    fn tick(w: &mut World, input: &Input, args: &Options) {
        graphics(w, args.lite);
        w.resource_mut::<audio::Audio>().master = args.master as f32;
        w.insert_resource(Mix {
            sfx: args.sfx as f32,
            voice: args.voice as f32,
            music: args.music as f32,
        });
        if w.resource::<Run>().over {
            // The sky falls silent: no rotor or jet goes on over the end.
            for (_, source) in w.query::<&mut AudioSource>().iter() {
                source.gain = 0.0;
            }
            audio::step(w);
            return;
        }
        w.busy("a Run is on");
        w.resource_mut::<Run>().tilt = input.stick("tilt");
        let passed = w.dt() * pace(w);
        w.resource_mut::<Run>().clock += passed;
        waves(w);
        turret(w, input);
        shots(w);
        helis(w);
        jumps(w);
        wrecks(w);
        missiles(w);
        quads(w);
        troopers(w);
        poses(w);
        queue(w);
        storm(w);
        fallen(w);
        gait(w);
        canopies(w);
        bombers(w);
        fall(w);
        crates(w);
        couriers(w);
        rings(w);
        daylight(w);
        motion(w);
        shake(w, args.shake);
        muzzle(w);
        fireballs(w);
        cover(w);
        glints(w);
        dents(w);
        popups(w);
        danger(w);
        gauge(w);
        bonuses(w);
        loops(w);
        publish(w);
        audio::step(w);
    }
}

fn ticks(seconds: f32) -> u64 {
    (seconds * Parashooter::HZ as f32) as u64
}

/// Only HDR light blooms: neon, flashes, the sun.
const BLOOM: Bloom = Bloom {
    threshold: 1.0,
    intensity: 0.5,
    radius: 2.0,
};

/// Lite graphics leave out the bloom and the tone pass, so the renderer draws
/// each frame straight to the screen, with no HDR image: a third of the GPU
/// time. `daylight` then tones the sky itself, so it keeps its colour.
fn graphics(w: &mut World, lite: bool) {
    let (bloom, tone_mapping) = if lite { (None, ToneMapping::None) } else { (Some(BLOOM), ToneMapping::Aces) };
    let env = w.resource::<Environment>();
    if env.bloom != bloom || env.tone_mapping != tone_mapping {
        drop(env);
        let mut env = w.resource_mut::<Environment>();
        env.bloom = bloom;
        env.tone_mapping = tone_mapping;
    }
}

/// The renderer's ACES curve (render/src/shaders/tone.wgsl) on a linear colour.
fn aces(c: [f32; 3]) -> [f32; 3] {
    c.map(|x| (x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0))
}

fn heli_points(armoured: bool) -> u32 {
    if armoured { 60 } else { 20 }
}

impl Run {
    /// The score multiplier.
    pub fn combo(&self) -> u32 {
        (1 + self.streak / COMBO_STEP).min(COMBO_MAX)
    }

    /// Count a Kill of this kind; the points come from `hit`.
    fn tally(&mut self, foe: Foe) {
        self.kills[foe as usize] += 1;
    }

    /// One Landed fewer on the side `x` is on.
    fn off_the_ground(&mut self, x: f32) {
        let side = if x < 0.0 { &mut self.left } else { &mut self.right };
        *side = side.saturating_sub(1);
    }

    fn hit(&mut self, tick: u64, points: u32) {
        self.last_hit = Some(tick);
        self.streak += 1;
        self.score += points * self.combo();
    }
}

/// The player's volumes for this tick, from the canvas's arguments.
#[derive(Default, Resource)]
pub struct Mix {
    pub sfx: f32,
    pub voice: f32,
    pub music: f32,
}

fn sounds(w: &mut World) {
    // Synthesized ahead of time by tools/sounds: a synth's PCM would be
    // rendered again on the frame thread each time it starts after silence.
    w.sounds(
        ["shot", "tear", "hit", "pickup", "bonus-off", "blast", "boom", "dive", "alarm"]
            .map(|name| (name, Sample::new(format!("{name}.sound")))),
    );
    w.sounds(["rotor", "jet", "moped", "whine"].map(|name| (name, Sample::new(format!("{name}.sound")).looped())));
    w.sounds(TRACKS.map(|(name, _)| (name, Sample::new(format!("{name}.sound")).looped())));
    w.sounds(VOICES.map(|name| (name, Sample::new(format!("{name}.sound")))));
}

/// Play an effect at the player's effects volume.
fn sfx(w: &World, name: &str, gain: f32) {
    let gain = gain * w.resource::<Mix>().sfx;
    if gain > 0.0 {
        let _ = w.play(name).ui().gain(gain).start();
    }
}

/// Count a kill toward the Spree; a new level shows its sticker and,
/// from Multi up, the announcer names it.
fn kill(w: &mut World) {
    let tick = w.tick();
    let mut run = w.resource_mut::<Run>();
    let chained = run.last_kill.is_some_and(|at| tick - at <= ticks(SPREE_GAP_S));
    run.last_kill = Some(tick);
    run.spree_kills = if chained { run.spree_kills + 1 } else { 1 };
    if !chained {
        run.voiced = 0;
    }
    let Some(level) = SPREE.iter().position(|&n| n == run.spree_kills).map(|i| i as u32 + 1) else {
        return;
    };
    run.spree = level;
    run.spree_at = tick;
    run.spree_shown += 1;
    let rested = run.voiced_at.is_none_or(|at| tick - at >= ticks(VOICE_GAP_S));
    let speak = level >= 2 && (rested || level > run.voiced);
    if speak {
        run.voiced = level;
        run.voiced_at = Some(tick);
    }
    drop(run);
    if level >= 3 {
        w.emit("haptic:medium");
    }
    let gain = w.resource::<Mix>().voice;
    if speak && gain > 0.0 {
        let _ = w.play(VOICES[level as usize - 2]).ui().gain(gain).start();
    }
}

/// A bonus's gauge: its icon and bar, in the soil left of the ammo count.
fn timers(w: &mut World) {
    for (bonus, icon, x) in
        [(Bonus::Slow, "icon-slow.tex", -1.5), (Bonus::Triple, "icon-triple.tex", -0.65), (Bonus::Rapid, "icon-rapid.tex", 0.2)]
    {
        let clear = Color([1.0, 1.0, 1.0, 0.0]);
        w.spawn((
            Transform::at(x, 0.82, GAUGE_Z),
            Sprite { color: clear, ..Sprite::new(icon, [0.55, 0.55]) },
            Timer { bonus, bar: false },
        ));
        w.spawn((
            Transform::at(x - TIMER_W / 2.0, 0.42, GAUGE_Z),
            Sprite { color: clear, anchor: Vec2::new(0.0, 0.5), ..Sprite::new("bar.tex", [TIMER_W, 0.09]) },
            Timer { bonus, bar: true },
        ));
    }
}
const TIMER_W: f32 = 0.75;

/// Show how long each bonus still runs, blinking through its last second, and
/// sound it wearing off.
fn bonuses(w: &mut World) {
    let tick = w.tick();
    let run = w.resource::<Run>();
    let spans = [(run.slow_until, SLOW_S), (run.triple_until, TRIPLE_S), (run.rapid_until, RAPID_S)];
    drop(run);
    if tick > 0 && spans.iter().any(|&(until, _)| until == tick) {
        sfx(w, "bonus-off", 1.0);
    }
    for (_, (sprite, timer)) in w.query::<(&mut Sprite, &Timer)>().iter() {
        let (until, span) = match timer.bonus {
            Bonus::Slow => spans[0],
            Bonus::Triple => spans[1],
            _ => spans[2],
        };
        let left = until.saturating_sub(tick) as f32 / Parashooter::HZ as f32;
        let dim = left < 1.0 && (left * 6.0) as u32 % 2 == 1;
        let alpha = if left <= 0.0 { 0.0 } else if dim { 0.35 } else { 1.0 };
        if timer.bar {
            // Never zero: a sprite of no width is refused.
            sprite.size.x = TIMER_W * (left / span).clamp(0.01, 1.0);
            sprite.color = Color([0.6, 3.0, 3.4, alpha]);
        } else {
            sprite.color = Color([1.0, 1.0, 1.0, alpha]);
        }
    }
}

/// Engines follow the effects volume; the music's layers fade in and out with
/// Combo, all of them playing on so they stay in step.
fn loops(w: &mut World) {
    let mix = w.resource::<Mix>();
    let (sfx, music) = (mix.sfx, mix.music);
    drop(mix);
    for (_, (source, _)) in w.query::<(&mut AudioSource, &Spatial)>().iter() {
        source.gain = sfx;
    }
    // In steps of a sixteenth of a second: each new gain is journalled.
    if w.tick() % ticks(1.0 / 16.0) != 0 {
        return;
    }
    let run = w.resource::<Run>();
    let combo = if run.down.is_some() { 0 } else { run.combo() };
    drop(run);
    for (_, (source, track)) in w.query::<(&mut AudioSource, &Track)>().iter() {
        let goal = if combo >= TRACKS[track.0 as usize].1 { music } else { 0.0 };
        source.gain += (goal - source.gain).clamp(-0.08, 0.05);
    }
}

fn publish(w: &World) {
    let run = w.resource::<Run>();
    w.publish("score", run.score);
    w.publish("kills", Value::List(run.kills.iter().map(|&n| Value::Number(n as f64)).collect()));
    w.publish("combo", run.combo());
    w.publish("wave", run.wave);
    w.publish("over", run.over);
    w.publish("ammo", run.ammo);
    w.publish("reload", reloaded(w).unwrap_or(0.0));
    w.publish("storm", run.storm.filter(|_| run.down.is_none()).map_or(0.0, |s| s.side));
    w.publish("down", run.down.is_some());
    w.publish("left", run.left);
    w.publish("right", run.right);
    w.publish("cause", match run.cause { Cause::Storm => "storm", Cause::Bomb => "bomb", Cause::Shahed => "shahed" });
    let showing = run.spree > 0 && w.tick() - run.spree_at < ticks(STICKER_S);
    w.publish("spree", if showing { run.spree } else { 0 });
    w.publish("spreeId", run.spree_shown);
    w.publish("bonus", w.tick() < run.slow_until.max(run.triple_until).max(run.rapid_until));
}

/// 0 to 1 through a reload, or None with rounds in the magazine.
fn reloaded(w: &World) -> Option<f32> {
    let from = w.resource::<Run>().reload_from?;
    Some(((w.tick() - from) as f32 / ticks(RELOAD_S) as f32).min(1.0))
}

/// The gauge panel's middle height and width, the cells' run (inside its
/// window, 76% of the panel), its depth and its cells: two rounds a cell.
const GAUGE_Y: f32 = GROUND_Y - 0.1;
const GAUGE_PANEL: f32 = 1.7;
const GAUGE_W: f32 = GAUGE_PANEL * 0.761 - 0.07;
const GAUGE_Z: f32 = 0.4;
const GAUGE_CELLS: u32 = AMMO / 2;
/// A cell of the ammo gauge, numbered from the left.
#[derive(Default, Component)]
pub struct Cell(pub u32);

/// Light the gauge's cells for the rounds left, or for the reload's progress,
/// pulsing amber; the last lit cell shows its share. Spent cells stay dark.
fn gauge(w: &mut World) {
    let ammo = w.resource::<Run>().ammo;
    let (fill, color) = match reloaded(w) {
        Some(t) => {
            let pulse = 0.7 + 0.3 * math::sin(w.tick() as f32 * 0.25);
            (t, [3.2 * pulse, 1.7 * pulse, 0.3 * pulse, 1.0])
        }
        None if ammo <= AMMO / 5 => (ammo as f32 / AMMO as f32, [3.4, 0.5, 0.4, 1.0]),
        None => (ammo as f32 / AMMO as f32, [1.3, 2.3, 0.35, 1.0]),
    };
    let lit = fill * GAUGE_CELLS as f32;
    for (_, (sprite, cell)) in w.query::<(&mut Sprite, &Cell)>().iter() {
        let on = (lit - cell.0 as f32).clamp(0.0, 1.0);
        let off = [0.1, 0.14, 0.1, 1.0];
        sprite.color = Color(std::array::from_fn(|k| math::lerp(off[k], color[k], on)));
    }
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
    let untoned = w.resource::<Environment>().tone_mapping == ToneMapping::None;
    w.resource_mut::<Environment>().background = Some(Color(if untoned { aces(zenith) } else { zenith }));
    w.require_mut::<Sprite>("horizon").color = Color([horizon[0], horizon[1], horizon[2], 1.0]);
    w.require_mut::<Sprite>("stars").color.0[3] = stars;
    let sun = (phase - SUNRISE) / (SUNSET - SUNRISE);
    let moon = (phase - SUNSET).rem_euclid(1.0) / (1.0 - SUNSET + SUNRISE);
    w.require_mut::<Transform>("sun").position = arc(sun, sway);
    w.require_mut::<Transform>("moon").position = arc(moon, sway);
    // Low, the sun reddens; high, it whitens. Either way it blooms.
    let high = math::sin(std::f32::consts::PI * sun.clamp(0.0, 1.0));
    w.require_mut::<Sprite>("sun").color = Color(mix([3.4, 1.4, 0.5, 1.0], [2.6, 2.4, 2.0, 1.0], high));
    // The sky burns about the sun as it rises and sets, a little before and after too.
    let off = (phase - SUNRISE).abs().min((phase - SUNSET).abs());
    let low = (1.0 - off / GLOW_SPAN).max(0.0);
    let mut glow = arc(sun.clamp(0.0, 1.0), sway);
    glow.z = -9.7;
    w.require_mut::<Transform>("sun-glow").position = glow;
    w.require_mut::<Sprite>("sun-glow").color = Color([1.35, 0.46, 0.2, 0.7 * low * low * (3.0 - 2.0 * low)]);
    // The mist is thick at night and burns off toward noon.
    w.require_mut::<Sprite>("mist").color.0[3] = math::lerp(0.75, 0.3, high);
    for (_, (sprite, lit)) in w.query::<(&mut Sprite, &Daylit)>().iter() {
        let shade = mix(mix([1.0; 3], light, lit.strength), horizon, lit.haze);
        sprite.color = Color([shade[0], shade[1], shade[2], sprite.color.0[3]]);
    }
    for (_, (sprite, _)) in w.query::<(&mut Sprite, &Far)>().iter() {
        for c in &mut sprite.color.0[..3] {
            *c *= 0.62;
        }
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
    if w.resource::<Run>().down.is_some() {
        for name in std::iter::once("gun").chain(BARRELS.into_iter().flatten()) {
            w.require_mut::<Sprite>(name).color.0[3] = 0.0;
        }
        return;
    }
    // The turret's turn, anticlockwise from straight up, picks the frame;
    // a sprite always faces the camera, so the turn is drawn, not rotated.
    // Offsets are laid out in the drawn frame, then turned into the turret's.
    let turn = {
        let dt = w.dt();
        let mut run = w.resource_mut::<Run>();
        let pull = (run.turn - run.shown) * SWING_RATE - 2.0 * SWING_DAMPING * run.swing;
        run.swing += pull * SWING_RATE * dt;
        let step = run.swing * dt;
        run.shown += step;
        run.shown
    };
    w.require_mut::<Transform>("turret").rotation = Quat::from_rotation_z(turn);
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
    let layers = std::iter::once(("gun", &GUN)).chain(BARRELS.iter().flat_map(|b| [(b[0], &BARREL), (b[1], &GLOW)]));
    for (name, atlas) in layers {
        let [fw, fh] = atlas.frame;
        let mut sprite = w.require_mut::<Sprite>(name);
        sprite.frame = [(step % GUN_COLS) as u16 * fw, (step / GUN_COLS) as u16 * fh, fw, fh];
        sprite.flip = [flip, false];
        // Mirrored, the trunnion is as far from the right as it was from the left.
        let from_left = atlas.pivot[0] / f32::from(fw);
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
    if w.resource::<Run>().down.is_some() {
        return;
    }
    let Some(finger) = input.pointer().filter(|p| p.down) else {
        w.resource_mut::<Run>().held = None;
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
    w.resource_mut::<Run>().turn = turn;

    let on_ground = |side: f32| at.x * side > 0.0 && at.y < LOW_Y;
    let held = w.resource::<Run>().held;
    if let Some(side) = held {
        if on_ground(side) {
            return;
        }
        w.resource_mut::<Run>().held = None;
    }
    // The guard has rounds of his own, so an empty magazine never loses a stand.
    let low = w.resource::<Run>().storm.map(|s| s.side).filter(|&side| on_ground(side));
    let ready = {
        let run = w.resource::<Run>();
        tick >= run.next_shot && (run.ammo > 0 || low.is_some())
    };
    if !ready {
        return;
    }
    let mut run = w.resource_mut::<Run>();
    let rate = if tick < run.rapid_until { RAPID_PER_S } else { SHOTS_PER_S };
    run.next_shot = tick + u64::from(Parashooter::HZ / rate);
    if let Some(side) = low {
        drop(run);
        let gain = 0.5 * w.resource::<Mix>().sfx;
        if gain > 0.0 {
            let _ = w.play("shot").ui().gain(gain).pitch(1.4).pan(side * 0.3).start();
        }
        let muzzle = Vec3::new(side * RIFLE_X, RIFLE_Y, 0.2);
        spawn_round(w, muzzle, Vec3::X * side, true);
        w.spawn((
            Transform::at(muzzle.x, muzzle.y, 0.3),
            Sprite::new("muzzle.tex", [1.0, 1.0]),
            Fireball { born: tick, size: 0.6 },
            Fx { until: tick + ticks(0.08) },
        ));
        return;
    }
    run.ammo -= 1;
    if run.ammo == 0 {
        run.reload_from = Some(tick);
    }
    let barrel = run.barrel as usize;
    run.barrel ^= 1;
    run.fired[barrel] = Some(tick);
    let triple = tick < run.triple_until;
    drop(run);
    let gain = 0.5 * w.resource::<Mix>().sfx;
    if gain > 0.0 {
        let _ = w.play("shot").ui().gain(gain).pitch([1.0, 0.93][barrel]).pan(barrel_x(barrel, false).signum() * 0.2).start();
    }
    // The round leaves the firing barrel's muzzle, where the gun's swing will
    // bring it, toward where the barrels' lines cross.
    let (drawn, _, flip) = gun_frame(turn);
    let muzzle = PIVOT + Quat::from_rotation_z(drawn) * Vec3::new(barrel_x(barrel, flip), MUZZLE, 0.0);
    let aim = (PIVOT + aim * CONVERGE - muzzle).normalize_or(aim);
    let fan: &[f32] = if triple {
        &[-FAN, 0.0, FAN]
    } else {
        &[0.0]
    };
    for &turn in fan {
        spawn_round(w, muzzle, Quat::from_rotation_z(turn) * aim, false);
    }
}

fn spawn_round(w: &mut World, at: Vec3, dir: Vec3, low: bool) {
    let fired = w.tick();
    w.spawn((
        Transform {
            rotation: Quat::from_rotation_z(math::atan2(-dir.x, dir.y)),
            ..Transform::at(at.x, at.y, 0.1)
        },
        // A slim white-hot core. Its trail is born where the shot was, a streak a
        // tick, each long enough to run into the next.
        Mesh::capsule(0.028, 0.34),
        Material::hex("#fff2d0").emissive(9.0, 6.0, 2.6),
        WorldSpace::default(),
        Emitter {
            shape: Shape::Point,
            rate: Parashooter::HZ as f32,
            lifetime: 0.16,
            speed: 1.0,
            spread: 0.0,
            gravity: Vec3::ZERO,
            size: [0.13, 0.0],
            color: [[6.0, 2.8, 0.6, 0.8], [2.6, 0.3, 0.05, 0.0]],
            bound: [-0.5, -3.5, -0.5, 0.5, 0.5, 0.5],
            ..Emitter::sparks()
        },
        streaks(0.42),
        Shot {
            velocity: dir * SHOT_SPEED,
            fired,
            low,
        },
    ));
}

/// Slow-mo slows everything but the Turret and its shots. A big kill holds the
/// world still for a moment, and the Turret's fall plays out slowly.
fn pace(w: &World) -> f32 {
    let tick = w.tick();
    let run = w.resource::<Run>();
    if tick < run.freeze_until {
        0.0
    } else if run.down.is_some() {
        DOWN_PACE
    } else if tick < run.slow_until {
        SLOW_PACE
    } else {
        1.0
    }
}

/// Seconds on the world's clock.
fn clock(w: &World) -> f32 {
    w.resource::<Run>().clock
}

/// Hold the world still for a moment, and shake the view this hard.
fn jolt(w: &World, hard: f32) {
    let tick = w.tick();
    let mut run = w.resource_mut::<Run>();
    run.freeze_until = tick + ticks(FREEZE_S);
    run.shaken_at = tick;
    run.shaken = hard;
}

/// Score a hit and show its points; the first ever teaches the hint to go.
fn score(w: &mut World, at: Vec3, points: u32) {
    let tick = w.tick();
    let mut run = w.resource_mut::<Run>();
    if run.last_hit.is_none() {
        w.emit("learned:fire");
    }
    run.hit(tick, points);
    let combo = run.combo();
    drop(run);
    popup(w, at, points * combo, combo);
}

/// Score and count a Kill of this kind.
fn down(w: &mut World, foe: Foe, at: Vec3, points: u32) {
    score(w, at, points);
    w.resource_mut::<Run>().tally(foe);
    kill(w);
}

/// Move shots; each destroys the first target it touches.
fn shots(w: &mut World) {
    let tick = w.tick();
    let run = w.resource::<Run>();
    let dt = if tick < run.freeze_until { 0.0 } else { w.dt() };
    let forgiven = run.last_hit.map(|t| t + ticks(GRACE_S));
    drop(run);
    let mut gone = Vec::new();
    let mut hits = Vec::new();
    let mut missed = false;
    for (shot, (pose, s)) in w.query::<(&mut Transform, &Shot)>().iter() {
        pose.position += s.velocity * dt;
        let at = pose.position;
        if at.x.abs() > OFFSCREEN_X || at.y > VIEW_HEIGHT + 1.0 {
            gone.push(shot);
            missed |= !s.low && forgiven.is_none_or(|until| s.fired >= until);
        } else {
            hits.push((shot, at, s.low));
        }
    }
    if missed {
        w.resource_mut::<Run>().streak = 0;
    }
    for e in gone {
        w.despawn(e);
    }
    for (shot, at, low) in hits {
        if low {
            if let Some(stormer) = stormer_at(w, at) {
                w.despawn(shot);
                wound(w, stormer, at);
            }
            continue;
        }
        let Some(hit) = target_at(w, at) else {
            continue;
        };
        w.despawn(shot);
        match hit {
            Hit::Heli(e) => {
                let (armoured, armour) = w.get::<Heli>(e).map_or((false, 0), |h| (h.armoured, h.armour));
                if armour > 0 {
                    dent(w, e, armour, at);
                    continue;
                }
                wreck(w, e);
                down(w, Foe::Heli, at, heli_points(armoured));
                explode(w, at, 1.0);
            }
            Hit::Body(e) => {
                // One whose parachute was shot through already counted.
                let counted = w.get::<Trooper>(e).is_some_and(|t| t.falling);
                w.despawn(e);
                if counted {
                    score(w, at, 10);
                    kill(w);
                } else {
                    down(w, Foe::Trooper, at, 10);
                }
                sfx(w, "hit", 1.0);
                burst(w, at, [4.0, 2.0, 0.6], SMOKE, 16);
            }
            Hit::Chute(e) => {
                burst(w, at, [1.2, 4.0, 3.6], [0.6, 0.55, 0.9], 14);
                tear_chute(w, e);
                down(w, Foe::Trooper, at, 10);
                sfx(w, "tear", 1.0);
            }
            Hit::Bomber(e) => {
                w.despawn(e);
                down(w, Foe::Bomber, at, 50);
                explode(w, at, 1.4);
                jolt(w, 0.6);
                w.emit("haptic:medium");
            }
            Hit::Bomb(e) => {
                w.despawn(e);
                down(w, Foe::Bomb, at, 40);
                explode(w, at, 0.9);
                jolt(w, 0.5);
                w.emit("haptic:heavy");
            }
            Hit::Missile(e, foe, points) => {
                w.despawn(e);
                down(w, foe, at, points);
                explode(w, at, 0.8);
            }
            Hit::Quad(e) => {
                w.despawn(e);
                down(w, Foe::Quad, at, 25);
                explode(w, at, 0.6);
            }
            Hit::Crate(e, bonus) => {
                w.despawn(e);
                burst(w, at, [4.0, 4.0, 4.0], SMOKE, 24);
                score(w, at, 5);
                open_crate(w, bonus);
            }
        }
    }
}

/// A round that armour stops: sparks, and smoke from the first on. It is a hit,
/// so it cannot break Combo, but it scores nothing.
fn dent(w: &mut World, heli: Entity, armour: u32, at: Vec3) {
    let tick = w.tick();
    let now = clock(w);
    {
        let mut hit = w.get_mut::<Heli>(heli).unwrap();
        hit.armour = armour - 1;
        hit.dented = Some(now);
    }
    w.resource_mut::<Run>().last_hit = Some(tick);
    burst(w, at, [6.0, 4.4, 2.0], SMOKE, 10);
    sfx(w, "hit", 0.8);
    if armour + 1 == ARMOUR_HITS {
        w.spawn((
            Parent(heli),
            Transform::at(0.0, 0.2, -0.05),
            WorldSpace::default(),
            Emitter {
                shape: Shape::Point,
                rate: 26.0,
                lifetime: 1.1,
                speed: 0.4,
                spread: 0.6,
                drag: 1.0,
                gravity: Vec3::new(0.0, 0.6, 0.0),
                size: [0.3, 1.0],
                color: [[0.12, 0.11, 0.1, 0.8], [0.3, 0.3, 0.3, 0.0]],
                additive: false,
                bound: [-4.0, -1.0, -1.0, 4.0, 3.0, 1.0],
                ..Emitter::sparks()
            },
            puffs(),
        ));
    }
}

/// The stormer a round along the ground has reached.
fn stormer_at(w: &World, at: Vec3) -> Option<Entity> {
    let side = w.resource::<Run>().storm?.side;
    w.query::<(&Transform, &Trooper)>()
        .iter()
        .find(|(_, (pose, t))| t.landed && pose.position.x * side > 0.0 && (pose.position.x - at.x).abs() < 0.25)
        .map(|(e, _)| e)
}

/// The guard's round staggers a stormer; enough of them stop him.
fn wound(w: &mut World, stormer: Entity, at: Vec3) {
    burst(w, at, [4.0, 2.0, 0.6], SMOKE, 10);
    sfx(w, "hit", 1.0);
    let mut trooper = w.get_mut::<Trooper>(stormer).unwrap();
    trooper.wounds += 1;
    let dead = trooper.wounds >= STORMER_HITS;
    drop(trooper);
    if dead {
        slay(w, stormer, 0.0);
        w.resource_mut::<Run>().off_the_ground(at.x);
        // Less than in the air, or letting a side fill would be the way to score.
        down(w, Foe::Trooper, at, 5);
    } else {
        w.get_mut::<Transform>(stormer).unwrap().position.x += at.x.signum() * KNOCK_X;
    }
}

enum Hit {
    Heli(Entity),
    Body(Entity),
    /// The Trooper whose parachute was hit.
    Chute(Entity),
    Bomber(Entity),
    Bomb(Entity),
    Missile(Entity, Foe, u32),
    Quad(Entity),
    Crate(Entity, Bonus),
}

fn target_at(w: &World, at: Vec3) -> Option<Hit> {
    for (e, (pose, _)) in w.query::<(&Transform, &Bomb)>().iter() {
        let d = at - pose.position;
        if d.x.abs() < 0.4 && d.y.abs() < 0.7 {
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
    for (e, (pose, missile)) in w.query::<(&Transform, &Missile)>().iter() {
        let d = at - pose.position;
        if d.x.abs() < missile.reach[0] && d.y.abs() < missile.reach[1] {
            return Some(Hit::Missile(e, missile.foe, missile.points));
        }
    }
    for (e, (pose, _)) in w.query::<(&Transform, &Quad)>().iter() {
        let d = at - pose.position;
        if d.x.abs() < 0.55 && d.y.abs() < 0.3 {
            return Some(Hit::Quad(e));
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
        let open = w.get::<Jump>(e).is_none_or(|jump| clock(w) - jump.since >= OPEN_S);
        if open && !trooper.falling && d.x.abs() < 0.7 && (0.4..1.5).contains(&d.y) {
            return Some(Hit::Chute(e));
        }
    }
    None
}

const RIM: [f32; 4] = [1.2, 4.0, 3.6, 1.0];

/// Swap in the holed canopy; it stays on the Trooper, who starts to fall.
fn tear_chute(w: &mut World, trooper: Entity) {
    let now = clock(w);
    let chute = w
        .query::<(&Parent, &Chute)>()
        .iter()
        .find(|(_, (parent, _))| parent.0 == trooper)
        .map(|(e, _)| e);
    if let Some(chute) = chute {
        w.get_mut::<Chute>(chute).unwrap().torn = Some(now);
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
    t.falling_since = now;
}

/// A paper canopy with a neon rim, the skill shot's target.
fn spawn_chute(w: &mut World, under: Entity, y: f32) {
    let chute = w.spawn((
        Parent(under),
        Transform::at(0.0, y, -0.05),
        Sprite::new("chute.tex", [1.3, 1.15]),
        Chute::default(),
        Daylit { strength: 0.6, haze: 0.0 },
    ));
    w.spawn((
        Parent(chute),
        Transform::at(0.0, 0.0, 0.02),
        Sprite {
            color: Color(RIM),
            ..Sprite::new("chute-rim.tex", [1.3, 1.15])
        },
        Rim,
    ));
}

/// Let go of the canopy, which sinks to the grass on its own.
fn drop_chute(w: &mut World, under: Entity) {
    let since = clock(w);
    let at = w.get::<Transform>(under).unwrap().position;
    let chutes: Vec<(Entity, f32, bool)> = w
        .query::<(&Parent, &Transform, &Chute)>()
        .iter()
        .filter(|(_, (parent, _, _))| parent.0 == under)
        .map(|(e, (_, pose, chute))| (e, pose.position.y, chute.torn.is_some()))
        .collect();
    let size = [CANOPY[2], CANOPY[3]].map(|n| f32::from(n) * CHUTE_U);
    for (chute, y, torn) in chutes {
        w.despawn(chute);
        let (canopy, rim) = if torn { ("chute-torn.tex", "chute-rim-torn.tex") } else { ("chute.tex", "chute-rim.tex") };
        // The canopy is the top of the parachute's picture.
        let from = Vec2::new(at.x, at.y + y + (1.15 - size[1]) / 2.0);
        let canopy = w.spawn((
            Transform::at(from.x, from.y, -0.1),
            Sprite { frame: CANOPY, ..Sprite::new(canopy, size) },
            Canopy { since, from },
            Daylit { strength: 0.6, haze: 0.0 },
        ));
        w.spawn((
            Parent(canopy),
            Transform::at(0.0, 0.0, 0.02),
            Sprite { frame: CANOPY, color: Color(RIM), ..Sprite::new(rim, size) },
            Rim,
        ));
    }
}

/// Sink each loose canopy to the grass, away from the Turret, its rim going out;
/// it settles in a heap and fades.
fn canopies(w: &mut World) {
    let now = clock(w);
    let mut rims = std::collections::BTreeMap::new();
    let mut gone = Vec::new();
    for (e, (pose, sprite, canopy)) in w.query::<(&mut Transform, &mut Sprite, &Canopy)>().iter() {
        let age = now - canopy.since;
        let u = (age / SINK_S).min(1.0);
        let slump = math::lerp(1.0, 0.65, u) + 0.12 * u * math::exp(-age * 3.0) * math::sin(age * 15.0);
        pose.scale = Vec3::new(1.0 - 0.22 * u, slump, 1.0);
        let lying = GROUND_Y - 0.1 + sprite.size[1] * slump / 2.0;
        pose.position.x = canopy.from.x + canopy.from.x.signum() * 0.7 * (1.0 - (1.0 - u) * (1.0 - u));
        pose.position.y = math::lerp(canopy.from.y, lying, u * u);
        let left = 1.0 - ((age - SPREAD_S) / SPREAD_FADE_S).clamp(0.0, 1.0);
        sprite.color.0[3] = left;
        rims.insert(e, 1.0 - u);
        if left <= 0.0 {
            gone.push(e);
        }
    }
    for (_, (parent, sprite, _)) in w.query::<(&Parent, &mut Sprite, &Rim)>().iter() {
        if let Some(glow) = rims.get(&parent.0) {
            sprite.color = Color(RIM.map(|c| c * glow));
        }
    }
    for e in gone {
        w.despawn(e);
    }
}

/// Dust kicked up where something lands.
fn dust(w: &mut World, x: f32, count: u32) {
    let seed = w.tick();
    throw(
        w,
        Vec3::new(x, GROUND_Y + 0.08, 0.2),
        Emitter {
            shape: Shape::Sphere(0.12),
            spread: 1.4,
            speed: 0.9,
            drag: 2.5,
            gravity: Vec3::new(0.0, 0.2, 0.0),
            size: [0.18, 0.6],
            color: [[0.36, 0.31, 0.22, 0.55], [0.4, 0.36, 0.28, 0.0]],
            additive: false,
            bound: [-2.0, -1.0, -1.0, 2.0, 2.0, 1.0],
            ..Emitter::sparks().rate(0.0).lifetime(0.7).seed(seed).burst(count)
        },
        puffs(),
    );
}

/// One on the ground is killed: his puppet goes down, `ahead` seconds into it.
fn slay(w: &mut World, trooper: Entity, ahead: f32) {
    let since = clock(w) - ahead;
    let x = w.get::<Transform>(trooper).unwrap().position.x;
    w.remove::<Trooper>(trooper);
    w.insert(trooper, Fallen { since, x });
}

/// How far over a killed one is, 0 on his feet to 1 on his back, with a small bounce.
fn toppled(age: f32) -> f32 {
    let t = age / TOPPLE_S;
    if t < 1.0 { t * t } else { 1.0 - 0.09 * math::sin(((t - 1.0) * 1.8).min(1.0) * std::f32::consts::PI) }
}
/// On his back, his body's turn.
const LYING: f32 = 1.5;

/// Turn those killed on the ground about their feet, and clear them away.
fn fallen(w: &mut World) {
    let now = clock(w);
    let mut left = std::collections::BTreeMap::new();
    for (e, (pose, gait, body)) in w.query::<(&mut Transform, &Gait, &Fallen)>().iter() {
        let age = now - body.since;
        let turn = LYING * toppled(age);
        let (s, c) = (math::sin(turn), math::cos(turn));
        // His back, not his spine, lies on the grass.
        pose.position = Vec3::new(body.x - gait.facing * STAND * s, GROUND_Y + STAND * c + 0.09 * s, -0.05);
        pose.rotation = Quat::from_rotation_z(gait.facing * turn);
        pose.scale = Vec3::ONE;
        left.insert(e, 1.0 - ((age - LIE_S) / LIE_FADE_S).clamp(0.0, 1.0));
    }
    for (_, (limb, sprite)) in w.query::<(&Limb, &mut Sprite)>().iter() {
        if let Some(&left) = left.get(&limb.body) {
            sprite.color.0[3] = left;
        }
    }
    for (e, left) in left {
        if left <= 0.0 {
            w.despawn(e);
        }
    }
}

/// Send helicopters across, each dropping its load on the way.
fn helis(w: &mut World) {
    let tick = w.tick();
    let (wave, into) = wave_at(tick);
    if into < WAVE_S && tick >= w.resource::<Run>().next_heli {
        // Each Wave starts faster than the last, and speeds up by a quarter.
        let start = (HELI_GAP_S * math::powf(HELI_GAP_SHRINK, (wave - 1) as f32)).max(HELI_GAP_MIN_S);
        let every = start * (1.0 - 0.25 * into / WAVE_S);
        w.resource_mut::<Run>().next_heli = tick + ticks(every);
        // Every roll is made here, whatever becomes of the helicopter, so a
        // seed's attack is the same for every player: the daily Run needs it.
        let from = if w.rand(0.0..1.0) < 0.5 { -1.0 } else { 1.0 };
        let y = w.rand(15.0..17.5);
        let mean = 1.0 + LOAD_GROWTH * (wave - 1) as f32;
        let load = ((mean + w.rand(0.0..1.0)) as u32).min(LOAD_MAX as u32);
        let mut lanes = LANES;
        let mut drops: [f32; LOAD_MAX] = std::array::from_fn(|i| {
            let k = i + (w.rand(0.0..1.0) * (lanes.len() - i) as f32) as usize;
            lanes.swap(i, k.min(LANES.len() - 1));
            lanes[i] + w.rand(-LANE_SWAY..LANE_SWAY)
        });
        drops[..load as usize].sort_by(|a, b| (a * from).total_cmp(&(b * from)).reverse());
        let cargo = roll_cargo(w);
        let chance = (ARMOUR_CHANCE + ARMOUR_GROWTH * wave.saturating_sub(ARMOUR_FROM_WAVE) as f32).min(ARMOUR_CHANCE_MAX);
        let armoured = w.rand(0.0..1.0) < chance && wave >= ARMOUR_FROM_WAVE;
        let heli = w.spawn((
            Transform::at(from * OFFSCREEN_X, y, 0.0),
            Heli {
                velocity_x: -from * HELI_SPEED,
                drops,
                load,
                dropped: 0,
                cargo,
                armoured,
                armour: if armoured { ARMOUR_HITS - 1 } else { 0 },
                ..Heli::default()
            },
            AudioSource::new("rotor").gain(0.0),
            Spatial { rolloff_factor: 0.0, ..Spatial::default() },
        ));
        // The art faces left; flip it to fly right.
        let flip = [from < 0.0, false];
        w.spawn((
            Parent(heli),
            Transform::default(),
            Sprite {
                flip,
                ..Sprite::new(if armoured { "heli-armoured.tex" } else { "heli.tex" }, [2.7, 1.06])
            },
            Daylit { strength: 0.6, haze: 0.0 },
            Cover,
        ));
        beacon(w, heli, [from * 1.1, 0.12], if armoured { RED } else { GREEN });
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
    let now = clock(w);
    let mut gone = Vec::new();
    let mut drops = Vec::new();
    for (e, (pose, heli)) in w.query::<(&mut Transform, &mut Heli)>().iter() {
        pose.position.x += heli.velocity_x * dt;
        // A round its armour stops bounces it up, and it settles again.
        let knock = heli.dented.map_or(0.0, |at| {
            let age = now - at;
            KNOCK_Y * math::exp(-age * 7.0) * math::sin(age * 22.0)
        });
        pose.position.y += knock - heli.knock;
        heli.knock = knock;
        let x = pose.position.x;
        if heli.dropped < heli.load {
            let drop_x = heli.drops[heli.dropped as usize] - heli.velocity_x * DRIFT_S;
            if (x - drop_x) * heli.velocity_x >= 0.0 {
                let cargo = heli.cargo.filter(|_| heli.dropped == 0);
                heli.dropped += 1;
                // Level, whatever hit it: a seed's attack is the same for all.
                drops.push((Vec3::new(drop_x, pose.position.y - knock - 0.35, 0.0), heli.velocity_x, cargo));
            }
        }
        if x * heli.velocity_x > 0.0 && x.abs() > OFFSCREEN_X {
            gone.push(e);
        }
    }
    for e in gone {
        w.despawn(e);
    }
    let wave = w.resource::<Run>().wave;
    for (at, velocity_x, cargo) in drops {
        let (e, fall) = match cargo {
            Some(bonus) => (spawn_crate(w, at, bonus), CRATE_FALL),
            None => (spawn_trooper(w, at), fall_speed(wave)),
        };
        // Out from behind the hull.
        w.get_mut::<Transform>(e).unwrap().position.z = -0.2;
        w.insert(e, Jump { since: now, velocity_x, fall });
    }
}

/// How far open a canopy is this long after the jump: past full, then back.
fn opening(age: f32) -> f32 {
    let t = age / OPEN_S;
    if t < 1.0 { 0.1 + 0.9 * t * t * t } else { 1.0 + 0.16 * math::exp(-(age - OPEN_S) * 6.0) * math::sin((age - OPEN_S) * 14.0) }
}

/// Carry what has just left a helicopter: it slows from the flight's speed, and
/// drops faster than it will under its canopy until that jerks it back.
fn jumps(w: &mut World) {
    let dt = w.dt() * pace(w);
    let now = clock(w);
    let mut open = std::collections::BTreeMap::new();
    let mut done = Vec::new();
    for (e, (pose, jump)) in w.query::<(&mut Transform, &mut Jump)>().iter() {
        let age = now - jump.since;
        let left = math::exp(-dt / DRIFT_S);
        pose.position.x += jump.velocity_x * DRIFT_S * (1.0 - left);
        jump.velocity_x *= left;
        // On top of the steady fall: from a standstill to past it, and back.
        pose.position.y += jump.fall * math::exp(-age * JERK_FADE) * math::cos(age * JERK_RATE) * dt;
        let wide = if age < JUMP_S { opening(age) } else { 1.0 };
        open.insert(e, wide);
        if age >= JUMP_S {
            pose.position.z = 0.0;
            done.push(e);
        }
    }
    // The canopy streams out first, then fills, from where its straps meet.
    for (_, (parent, pose, sprite, chute)) in w.query::<(&Parent, &mut Transform, &Sprite, &Chute)>().iter() {
        if let Some(&wide) = open.get(&parent.0).filter(|_| chute.torn.is_none()) {
            let foot = pose.position.y - sprite.size[1] * 0.5 * pose.scale.y;
            pose.scale = Vec3::new(wide, math::sqrt(wide), 1.0);
            pose.position.y = foot + sprite.size[1] * 0.5 * pose.scale.y;
        }
    }
    for e in done {
        w.remove::<Jump>(e);
    }
}

/// Swap a downed helicopter for its burning hull, falling on along its flight.
fn wreck(w: &mut World, heli: Entity) {
    let at = w.get::<Transform>(heli).unwrap().position;
    let velocity_x = w.get::<Heli>(heli).unwrap().velocity_x;
    w.despawn(heli);
    // It lands beside the Turret, never on it.
    let falls = math::sqrt(2.0 * (at.y - GROUND_Y).max(0.1) / WRECK_PULL);
    let mut goal = at.x + velocity_x * 0.7 * falls;
    if goal.abs() < WRECK_CLEAR {
        goal = WRECK_CLEAR.copysign(goal);
    }
    let since = clock(w);
    let wreck = w.spawn((
        Transform::at(at.x, at.y, -0.25),
        Wreck { since, velocity: Vec3::new((goal - at.x) / falls, 0.0, 0.0) },
    ));
    // The art faces left; flip it to fly right.
    let size = 2.7 / 320.0 * f32::from(WRECK_CELL);
    w.spawn((
        Parent(wreck),
        Transform::default(),
        Sprite {
            flip: [velocity_x > 0.0, false],
            frame: [0, 0, WRECK_CELL, WRECK_CELL],
            ..Sprite::new("heli-wreck.tex", [size, size])
        },
        Daylit { strength: 0.7, haze: 0.0 },
        Cover,
    ));
    let trail = Emitter { shape: Shape::Sphere(0.25), bound: [-6.0, -3.0, -1.0, 6.0, 18.0, 1.0], ..Emitter::sparks() };
    w.spawn((
        Parent(wreck),
        Transform::at(0.0, 0.1, -0.1),
        WorldSpace::default(),
        Emitter {
            rate: 55.0,
            lifetime: 1.6,
            speed: 0.5,
            spread: 0.8,
            drag: 1.0,
            gravity: Vec3::new(0.0, 0.7, 0.0),
            size: [0.45, 1.5],
            color: [[0.1, 0.095, 0.09, 0.8], [0.28, 0.28, 0.28, 0.0]],
            additive: false,
            ..trail.clone()
        },
        puffs(),
    ));
    w.spawn((
        Parent(wreck),
        Transform::at(0.0, 0.1, 0.1),
        WorldSpace::default(),
        Emitter {
            rate: 90.0,
            lifetime: 0.35,
            speed: 0.8,
            gravity: Vec3::new(0.0, 1.5, 0.0),
            size: [0.75, 0.2],
            color: [[5.0, 1.8, 0.35, 0.7], [2.4, 0.3, 0.05, 0.0]],
            seed: 1,
            ..trail
        },
        puffs(),
    ));
}

/// Drop the wrecks, noses going down, to blow up on the ground.
fn wrecks(w: &mut World) {
    let dt = w.dt() * pace(w);
    let now = clock(w);
    let mut cells = std::collections::BTreeMap::new();
    let mut crashed = Vec::new();
    for (e, (pose, wreck)) in w.query::<(&mut Transform, &mut Wreck)>().iter() {
        wreck.velocity.y -= WRECK_PULL * dt;
        pose.position += wreck.velocity * dt;
        let cell = ((now - wreck.since) * 6.0) as u16;
        cells.insert(e, cell.min(WRECK_CELLS - 1));
        if pose.position.y <= GROUND_Y + 0.3 {
            crashed.push((e, pose.position));
        }
    }
    for (_, (parent, sprite)) in w.query::<(&Parent, &mut Sprite)>().iter() {
        if let Some(cell) = cells.get(&parent.0) {
            sprite.frame = [cell % 3 * WRECK_CELL, cell / 3 * WRECK_CELL, WRECK_CELL, WRECK_CELL];
        }
    }
    let tick = w.tick();
    for (e, at) in crashed {
        // The hull is gone, but the smoke it left behind thins out in its own time.
        for (_, (parent, trail)) in w.query::<(&Parent, &mut Emitter)>().iter() {
            if parent.0 == e {
                trail.running = false;
            }
        }
        let hull = w.query::<(&Parent, &Sprite)>().iter().find(|(_, (parent, _))| parent.0 == e).map(|(e, _)| e);
        w.despawn(hull.unwrap());
        w.remove::<Wreck>(e);
        w.insert(e, Fx { until: tick + ticks(1.7) });
        if at.x.abs() < OFFSCREEN_X {
            explode(w, at, 0.8);
        }
    }
}

/// What a helicopter's first drop is, if not a Trooper.
fn roll_cargo(w: &World) -> Option<Bonus> {
    let (carries, roll) = (w.rand(0.0..1.0) < CRATE_CHANCE, w.rand(0.0..1.0));
    // Shockwave can play the game for the player, so it is the rarest.
    let bonus = if roll < 0.32 {
        Bonus::Slow
    } else if roll < 0.62 {
        Bonus::Triple
    } else if roll < 0.87 {
        Bonus::Rapid
    } else {
        Bonus::Shock
    };
    carries.then_some(bonus)
}

const RED: [f32; 3] = [6.0, 0.5, 0.4];
const GREEN: [f32; 3] = [0.6, 4.0, 1.4];

/// A blinking light at this place on a foe; red marks what can end the Run, or
/// is armoured.
fn beacon(w: &mut World, on: Entity, at: [f32; 2], color: [f32; 3]) {
    w.spawn((
        Parent(on),
        Transform::at(at[0], at[1], 0.06),
        Sprite::new("muzzle.tex", Vec2::splat(if color == RED { 0.32 } else { 0.18 })),
        Beacon { color, phase: at[0] },
    ));
}

/// Send missiles across the sky from Wave 2: each a random kind, height and gap.
/// Later a Shahed dives on the Turret when it reaches the line down to it.
fn missiles(w: &mut World) {
    let tick = w.tick();
    let (wave, into) = wave_at(tick);
    if wave >= MISSILE_FROM_WAVE && into < WAVE_S && tick >= w.resource::<Run>().next_missile {
        let gap = w.rand(MISSILE_GAP_S);
        w.resource_mut::<Run>().next_missile = tick + ticks(gap);
        let from = if w.rand(0.0..1.0) < 0.5 { -1.0 } else { 1.0 };
        let kind = &MISSILES[(w.rand(0.0..MISSILES.len() as f32) as usize).min(MISSILES.len() - 1)];
        let y = w.rand(MISSILE_Y);
        let dives = wave >= DIVE_FROM_WAVE && kind.foe == Foe::Shahed;
        spawn_missile(w, from, if dives { y.max(DIVE_Y) } else { y }, kind, dives);
    }

    let dt = w.dt() * pace(w);
    let mut gone = Vec::new();
    let now = clock(w);
    let tan = math::tan(DIVE_DEG.to_radians());
    let mut struck = false;
    let mut nosed = Vec::new();
    for (e, (pose, missile)) in w.query::<(&mut Transform, &mut Missile)>().iter() {
        let x = pose.position.x;
        let height = pose.position.y - PIVOT.y;
        if missile.diving.is_some() {
            let way = Vec3::new(-x, -height, 0.0).normalize_or(Vec3::NEG_Y);
            pose.position += way * DIVE_SPEED * dt;
            struck |= height < 0.6;
            if height < 0.6 {
                gone.push(e);
            }
            continue;
        }
        pose.position.x += missile.velocity_x * dt;
        if missile.dives && x * missile.velocity_x < 0.0 && x.abs() * tan <= height {
            missile.diving = Some(now);
            missile.reach = [0.45, 0.6];
            nosed.push(e);
        } else if x * missile.velocity_x > 0.0 && x.abs() > OFFSCREEN_X {
            gone.push(e);
        }
    }
    for e in nosed {
        sfx(w, "dive", 1.0);
        for (_, (parent, sprite, _)) in w.query::<(&Parent, &mut Sprite, &Cover)>().iter() {
            if parent.0 == e {
                sprite.texture = "shahed-dive.tex".into();
                sprite.size = Vec2::splat(DIVE_CELL_U);
            }
        }
    }
    // The nose comes down over a third of a second.
    let diving: Vec<(Entity, u32)> = w
        .query::<&Missile>()
        .iter()
        .filter_map(|(e, m)| Some((e, ((now - m.diving?) / 0.12) as u32)))
        .collect();
    for (_, (parent, sprite, _)) in w.query::<(&Parent, &mut Sprite, &Cover)>().iter() {
        if let Some(&(_, step)) = diving.iter().find(|(e, _)| *e == parent.0) {
            sprite.frame = [step.min(DIVE_CELLS - 1) as u16 * DIVE_CELL, 0, DIVE_CELL, DIVE_CELL];
        }
    }
    for e in gone {
        w.despawn(e);
    }
    if struck {
        bring_down(w, Cause::Shahed);
    }
}

fn spawn_missile(w: &mut World, from: f32, y: f32, kind: &MissileKind, dives: bool) -> Entity {
    let missile = w.spawn((
        Transform::at(from * OFFSCREEN_X, y, 0.0),
        Missile {
            foe: kind.foe,
            velocity_x: -from * kind.speed,
            dives,
            diving: None,
            points: if dives { DIVE_POINTS } else { kind.points },
            // A thin body is hard to hit on a phone, so its reach is never thinner.
            reach: [kind.size[0] * 0.45, (kind.size[1] * 0.55).max(0.3)],
        },
        AudioSource::new(kind.sound).gain(0.0),
        Spatial { rolloff_factor: 0.0, ..Spatial::default() },
    ));
    // The art faces left; flip it to fly right. The tail is on the far side.
    let tail = from * kind.size[0] * 0.48;
    w.spawn((
        Parent(missile),
        Transform::default(),
        Sprite {
            flip: [from < 0.0, false],
            ..Sprite::new(kind.art, kind.size)
        },
        Daylit { strength: 0.6, haze: 0.0 },
        Cover,
    ));
    if !kind.jet {
        beacon(w, missile, [0.0, 0.0], if dives { RED } else { GREEN });
    }
    if !kind.jet {
        return missile;
    }
    w.spawn((
        Parent(missile),
        Transform::at(tail, 0.0, 0.05),
        Sprite {
            color: Color([4.0, 2.0, 0.8, 1.0]),
            ..Sprite::new("muzzle.tex", [kind.size[1] * 1.2, kind.size[1] * 0.6])
        },
        Afterburner,
    ));
    // Smoke stays where it was left, so the trail hangs behind the flight.
    w.spawn((
        Parent(missile),
        Transform::at(tail, 0.0, -0.05),
        WorldSpace::default(),
        Emitter {
            shape: Shape::Point,
            rate: 30.0,
            lifetime: 1.0,
            speed: 0.2,
            spread: 0.5,
            drag: 1.0,
            gravity: Vec3::new(0.0, 0.3, 0.0),
            size: [0.22, 0.75],
            color: [[0.85, 0.85, 0.82, 0.5], [0.4, 0.4, 0.4, 0.0]],
            additive: false,
            bound: [-6.0, -1.0, -1.0, 6.0, 1.0, 1.0],
            ..Emitter::sparks()
        },
        puffs(),
    ));
    missile
}

/// Send a quadcopter from Wave 3, clear of the bomber's run:
/// it flies over the Turret, hovers, drops its bomb and turns back.
fn quads(w: &mut World) {
    let tick = w.tick();
    let (wave, into) = wave_at(tick);
    let bomber_near = wave % BOMBER_EVERY == 0 && into < BOMBER_S + 10.0;
    let due = wave >= QUAD_FROM_WAVE && into < WAVE_S && !bomber_near && tick >= w.resource::<Run>().next_quad;
    if due {
        let gap = w.rand(QUAD_GAP_S);
        w.resource_mut::<Run>().next_quad = tick + ticks(gap);
        let from = if w.rand(0.0..1.0) < 0.5 { -1.0 } else { 1.0 };
        let y = w.rand(QUAD_Y);
        let hover_x = w.rand(-0.8..0.8);
        spawn_quad(w, from, y, hover_x);
    }

    let dt = w.dt() * pace(w);
    let t = clock(w);
    let mut gone = Vec::new();
    let mut drops = Vec::new();
    for (e, (pose, quad, sprite)) in w.query::<(&mut Transform, &mut Quad, &mut Sprite)>().iter() {
        let x = pose.position.x;
        // It brakes into the hover, and once the bomb is gone heads home.
        let target = if quad.dropped {
            quad.from * QUAD_SPEED
        } else {
            ((quad.hover_x - x) * 1.2).clamp(-QUAD_SPEED, QUAD_SPEED)
        };
        quad.velocity_x += (target - quad.velocity_x) * (3.0 * dt).min(1.0);
        pose.position.x += quad.velocity_x * dt;
        if quad.dropped {
            quad.y += 0.6 * dt;
        } else if (quad.hover_x - x).abs() < 0.08 {
            quad.hovered += dt;
            if quad.hovered >= QUAD_HOVER_S {
                quad.dropped = true;
                sprite.texture = "quad-empty.tex".into();
                drops.push(Vec3::new(x, quad.y - 0.3, 0.0));
            }
        }
        // It leans into its flight and bobs on the air it pushes down.
        pose.position.y = quad.y + 0.06 * math::sin(t * 2.3 + quad.from);
        sprite.frame = QUAD_ART.frame(-0.12 * quad.velocity_x);
        if quad.dropped && pose.position.x.abs() > OFFSCREEN_X {
            gone.push(e);
        }
    }
    for e in gone {
        w.despawn(e);
    }
    for at in drops {
        spawn_bomb(w, at, QUAD_BOMB);
    }
}

pub fn spawn_quad(w: &mut World, from: f32, y: f32, hover_x: f32) -> Entity {
    let quad = w.spawn((
        Transform::at(from * OFFSCREEN_X, y, 0.0),
        Quad {
            from,
            hover_x,
            y,
            ..Quad::default()
        },
        QUAD_ART.sprite("quad.tex", QUAD_WIDTH / 160.0),
        Daylit { strength: 0.6, haze: 0.0 },
        Cover,
        AudioSource::new("whine").gain(0.0),
        Spatial { rolloff_factor: 0.0, ..Spatial::default() },
    ));
    beacon(w, quad, [0.0, 0.1], RED);
    quad
}

pub fn spawn_trooper(w: &mut World, at: Vec3) -> Entity {
    let trooper = w.spawn((
        Transform::at(at.x, at.y, 0.0),
        Trooper {
            phase: at.x * 1.7 + at.y,
            ..Trooper::default()
        },
    ));
    w.spawn((
        Parent(trooper),
        Transform::at(0.0, STRAPS, 0.0),
        Sprite {
            frame: SWING.frame(0.0),
            ..Sprite::new("trooper-swing.tex", [SWING_CELL_U, SWING_CELL_U])
        },
        Figure,
        Daylit { strength: 0.6, haze: 0.0 },
        Cover,
    ));
    spawn_chute(w, trooper, 0.93);
    trooper
}

/// Lower Troopers to the ground.
/// A Trooper without a parachute dies on impact and crushes a Landed one below.
fn troopers(w: &mut World) {
    let dt = w.dt() * pace(w);
    let fall = fall_speed(w.resource::<Run>().wave);
    let now = clock(w);
    let mut landed = Vec::new();
    let mut crashed = Vec::new();
    for (e, (pose, trooper)) in w.query::<(&mut Transform, &mut Trooper)>().iter() {
        if trooper.landed {
            continue;
        }
        // A holed canopy still drags a little: the fall builds up over half a second.
        let speed = if trooper.falling {
            let t = (now - trooper.falling_since) / 0.5;
            math::lerp(fall, STONE_SPEED, t.min(1.0))
        } else {
            fall
        };
        pose.position.y -= speed * dt;
        if pose.position.y <= GROUND_Y + STAND {
            pose.position.y = GROUND_Y + STAND;
            if trooper.falling {
                crashed.push((e, pose.position.x));
            } else {
                trooper.landed = true;
                trooper.landed_at = now;
                landed.push((e, pose.position.x));
            }
        }
    }
    // Landings first: one that touches down under a falling Trooper is crushed too.
    for (trooper, x) in landed {
        drop_chute(w, trooper);
        rig(w, trooper);
        dust(w, x, 6);
        let mut run = w.resource_mut::<Run>();
        if x < 0.0 {
            run.left += 1;
        } else {
            run.right += 1;
        }
    }
    for (trooper, x) in crashed {
        drop_chute(w, trooper);
        rig(w, trooper);
        // He hits the ground too fast to topple: he is most of the way down.
        slay(w, trooper, 0.8 * TOPPLE_S);
        dust(w, x, 12);
        let below = w
            .query::<(&Transform, &Trooper)>()
            .iter()
            .find(|(_, (pose, t))| t.landed && (pose.position.x - x).abs() < CRUSH_X)
            .map(|(e, (pose, _))| (e, pose.position.x));
        if let Some((victim, at)) = below {
            slay(w, victim, 0.0);
            burst(w, Vec3::new(at, GROUND_Y + STAND, 0.0), [4.0, 2.0, 0.6], SMOKE, 20);
            let mut run = w.resource_mut::<Run>();
            run.off_the_ground(at);
            let first = !std::mem::replace(&mut run.crushed, true);
            drop(run);
            if first {
                w.emit("learned:crush");
            }
            down(w, Foe::Trooper, Vec3::new(at, GROUND_Y + 1.0, 0.0), 30);
            sfx(w, "hit", 1.0);
        }
    }
}

/// Troopers' poses: a slow pendulum under the canopy, while the canopy leans
/// back against it; a tumble once it is holed; and a springy squash on landing.
fn poses(w: &mut World) {
    let t = clock(w);
    let thrown: std::collections::BTreeMap<_, _> =
        w.query::<&Jump>().iter().map(|(e, jump)| (e, (t - jump.since, jump.velocity_x.signum()))).collect();
    // Each figure's turn, and the point it turns about, from the body's middle.
    let mut turns = Vec::new();
    for (e, (pose, trooper)) in w.query::<(&mut Transform, &Trooper)>().iter() {
        if trooper.landed {
            let since = t - trooper.landed_at;
            let k = math::exp(-since * 9.0) * math::cos(since * 24.0);
            let squash = 0.2 * k;
            pose.scale = Vec3::new(1.0 + 0.6 * squash, 1.0 - squash, 1.0);
            pose.position.y = GROUND_Y + STAND * (1.0 - squash);
        } else if trooper.falling {
            // Tumbling about its middle.
            let age = t - trooper.falling_since;
            let flail = (age * 2.0).min(1.0);
            turns.push((e, flail * 0.45 * math::sin(age * 11.0 + trooper.phase), 0.0));
        } else {
            // Swinging under the canopy from where its straps meet.
            let mut swing = 0.16 * math::sin(t * 1.7 + trooper.phase) + 0.03 * math::sin(t * 4.3 + trooper.phase);
            if let Some(&(age, along)) = thrown.get(&e) {
                // The canopy brakes first, so the body swings on ahead of it.
                swing += along * 0.5 * math::exp(-age * 1.6) * math::sin(age * 4.5);
            }
            turns.push((e, swing, STRAPS));
        }
    }
    let turns: std::collections::BTreeMap<_, _> = turns.into_iter().map(|(e, angle, about)| (e, (angle, about))).collect();
    for (_, (parent, pose, sprite, _)) in w.query::<(&Parent, &mut Transform, &mut Sprite, &Figure)>().iter() {
        if let Some(&(angle, about)) = turns.get(&parent.0) {
            let arm = STRAPS - about;
            pose.position = Vec3::new(-arm * math::sin(angle), about + arm * math::cos(angle), 0.0);
            sprite.frame = SWING.frame(angle);
        }
    }
}

/// The figure's atlas (`tools/cutout.mjs trooper`): it turned -36° … 36° by 2°,
/// seven square cells a row, the straps' top at each cell's centre. A cell's
/// side in texels and in world units, and the straps' height over the middle.
const SWING: Turned = Turned { step: 2.0, half: 18, cols: 7, cell: [SWING_CELL; 2] };
const SWING_CELL: u16 = 280;
const SWING_CELL_U: f32 = SWING_CELL as f32 / 0.28 * (0.85 / 480.0);
const STRAPS: f32 = 0.425;

/// An atlas of a picture turned -`half` … `half` steps of `step` degrees
/// (counter-clockwise), `cols` cells a row: a sprite is never turned when drawn,
/// whatever its Transform says, so what leans picks a cell.
struct Turned {
    step: f32,
    half: i32,
    cols: u16,
    cell: [u16; 2],
}
impl Turned {
    fn frame(&self, angle: f32) -> [u16; 4] {
        let k = (math::round(angle.to_degrees() / self.step) as i32 + self.half).clamp(0, 2 * self.half) as u16;
        let [w, h] = self.cell;
        [k % self.cols * w, k / self.cols * h, w, h]
    }
    /// The picture upright, at this many world units a texel.
    fn sprite(&self, texture: &str, unit: f32) -> Sprite {
        Sprite {
            frame: self.frame(0.0),
            ..Sprite::new(texture, self.cell.map(|n| f32::from(n) * unit))
        }
    }
}

/// World units per texel of the puppet sheet as cut (`tools/cutout.mjs rig`).
/// Each part's atlas holds it turned 0°, 5° … 355° counter-clockwise about its
/// pivot, nine square cells a row at RIG_CELL times that scale, the pivot at their centre:
/// sprites are never turned when drawn, so a part picks the cell for its angle.
const RIG_U: f32 = 0.002;
const RIG_CELL: f32 = 0.27;
const RIG_STEP: f32 = 5.0;
const fn rig_part(part: Part) -> (&'static str, u16) {
    match part {
        Part::Torso => ("rig-torso.tex", 96),
        Part::Head => ("rig-head.tex", 52),
        Part::Arm => ("rig-arm.tex", 50),
        Part::Forearm => ("rig-forearm.tex", 66),
        Part::Rifle => ("rig-rifle.tex", 62),
        Part::Thigh => ("rig-thigh.tex", 70),
        Part::Shin => ("rig-shin.tex", 82),
    }
}
/// The atlas cell of a part turned `angle` radians counter-clockwise.
fn rig_frame(cell: u16, angle: f32) -> [u16; 4] {
    let n = (360.0 / RIG_STEP) as i32;
    let k = (math::round(angle.to_degrees() / RIG_STEP) as i32).rem_euclid(n) as u16;
    [k % 9 * cell, k / 9 * cell, cell, cell]
}
/// Joints, in texels from the parent's pivot: the hip above the soles, and
/// the knee, shoulder, neck, grip and elbow.
const HIP_PX: f32 = 232.;
const KNEE: [f32; 2] = [0., 100.];
const SHOULDER: [f32; 2] = [-10., -115.];
const NECK: [f32; 2] = [9., -140.];
const GRIP: [f32; 2] = [52., -44.];
const ELBOW: [f32; 2] = [-6., 62.];
/// The arm's bones in texels: the shoulder-to-elbow and elbow-to-fist vectors
/// as they hang (y down), and the rifle's fore-grip from its pistol grip, along
/// the barrel and up.
const UPPER_ARM: [f32; 2] = [-6., 62.];
const LOWER_ARM: [f32; 2] = [13., 94.];
const FORE_GRIP: [f32; 2] = [53., 26.];
/// Run-cycle length in world units: one left and one right step.
const STRIDE: f32 = 1.2;

/// Give a figure on the ground its side-on puppet, in place of any hanging one.
fn rig(w: &mut World, body: Entity) {
    let hanging: Vec<Entity> = w
        .query::<(&Parent, &Figure)>()
        .iter()
        .filter(|(_, (parent, _))| parent.0 == body)
        .map(|(e, _)| e)
        .collect();
    for e in hanging {
        w.despawn(e);
    }
    let x = w.get::<Transform>(body).unwrap().position.x;
    w.insert(body, Gait { facing: -x.signum(), last_x: x, phase: x * 1.7, ..Gait::default() });
    let add = |w: &mut World, parent: Entity, part: Part, near: bool, at: [f32; 2], z: f32| {
        let (tex, cell) = rig_part(part);
        let side = cell as f32 / RIG_CELL * RIG_U;
        let e = w.spawn((
            Parent(parent),
            Transform::at(0.0, 0.0, z),
            Sprite {
                frame: rig_frame(cell, 0.0),
                ..Sprite::new(tex, [side, side])
            },
            Limb {
                body,
                part,
                near,
                at: [at[0] * RIG_U, -at[1] * RIG_U],
                z,
            },
            Daylit { strength: 0.6, haze: 0.0 },
        ));
        if !near {
            w.insert(e, Far);
        }
        e
    };
    let far_thigh = add(w, body, Part::Thigh, false, [0.0, 0.0], -0.02);
    add(w, far_thigh, Part::Shin, false, KNEE, 0.001);
    let torso = add(w, body, Part::Torso, true, [0.0, 0.0], 0.0);
    let far_arm = add(w, torso, Part::Arm, false, [SHOULDER[0] + 6.0, SHOULDER[1]], -0.03);
    add(w, far_arm, Part::Forearm, false, ELBOW, 0.001);
    add(w, torso, Part::Head, true, NECK, 0.005);
    let near_thigh = add(w, body, Part::Thigh, true, [0.0, 0.0], 0.01);
    add(w, near_thigh, Part::Shin, true, KNEE, 0.001);
    add(w, torso, Part::Rifle, true, GRIP, 0.02);
    let near_arm = add(w, torso, Part::Arm, true, SHOULDER, 0.03);
    add(w, near_arm, Part::Forearm, true, ELBOW, 0.001);
}

/// A puppet's angles, facing right; positive swings a hanging part forward.
#[derive(Clone, Copy)]
struct Stance {
    lean: f32,
    bob: f32,
    thigh: [f32; 2],
    knee: [f32; 2],
    rifle: f32,
}

impl Stance {
    /// This far gone from it to a body's sprawl: arched, knees up, rifle loose.
    fn limp(self, over: f32) -> Self {
        let m = |a: f32, b: f32| math::lerp(a, b, over);
        Stance {
            lean: m(self.lean, -0.08),
            bob: m(self.bob, 0.0),
            thigh: [m(self.thigh[0], 0.55), m(self.thigh[1], 0.1)],
            knee: [m(self.knee[0], -0.95), m(self.knee[1], -0.15)],
            rifle: m(self.rifle, 0.75),
        }
    }
}

fn stance(gait: f32, running: f32, t: f32) -> Stance {
    use std::f32::consts::PI;
    let knee = |p: f32| -(0.25 + 1.35 * math::powf(math::cos(p).max(0.0), 1.4));
    let s2 = math::sin(2.0 * gait);
    let run = Stance {
        lean: 0.2,
        bob: 7.0 * (1.0 - math::cos(gait).abs()),
        thigh: [0.65 * math::sin(gait), 0.65 * math::sin(gait + PI)],
        knee: [knee(gait), knee(gait + PI)],
        rifle: 0.28 + 0.05 * s2,
    };
    // At rest: feet apart, rifle at the ready, breathing.
    let breath = math::sin(t * 2.2);
    let rest = Stance {
        lean: 0.03 + 0.01 * breath,
        bob: 1.2 * breath,
        thigh: [0.07, -0.05],
        knee: [-0.08, -0.05],
        rifle: 0.3 + 0.015 * breath,
    };
    let m = |a: f32, b: f32| math::lerp(a, b, running);
    Stance {
        lean: m(rest.lean, run.lean),
        bob: m(rest.bob, run.bob),
        thigh: [m(rest.thigh[0], run.thigh[0]), m(rest.thigh[1], run.thigh[1])],
        knee: [m(rest.knee[0], run.knee[0]), m(rest.knee[1], run.knee[1])],
        rifle: m(rest.rifle, run.rifle),
    }
}

/// Both hands on the rifle: the turns, on the torso, of the upper arm and the
/// forearm that bring a fist from `shoulder` to `target` (texels, y up), the
/// elbow bent down and back.
fn reach(shoulder: [f32; 2], target: [f32; 2]) -> (f32, f32) {
    let len = |v: [f32; 2]| math::sqrt(v[0] * v[0] + v[1] * v[1]);
    // A bone's own lean as it hangs at no turn.
    let hang = |v: [f32; 2]| math::atan2(-v[1], v[0]);
    let (l1, l2) = (len(UPPER_ARM), len(LOWER_ARM));
    let d = [target[0] - shoulder[0], target[1] - shoulder[1]];
    let dist = len(d).clamp((l1 - l2).abs() + 0.01, l1 + l2 - 0.01);
    let bend = math::acos(((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist)).clamp(-1.0, 1.0));
    let upper = math::atan2(d[1], d[0]) - bend;
    let elbow = [shoulder[0] + l1 * math::cos(upper), shoulder[1] + l1 * math::sin(upper)];
    let lower = math::atan2(target[1] - elbow[1], target[0] - elbow[0]);
    (upper - hang(UPPER_ARM), lower - hang(LOWER_ARM))
}

/// Pose every puppet from how far it moved this tick: the cycle advances with
/// the ground covered, so feet do not skate. Standing, it faces the Turret.
fn gait(w: &mut World) {
    let dt = w.dt() * pace(w);
    let t = clock(w);
    let mut stances = std::collections::BTreeMap::new();
    for (e, (pose, g)) in w.query::<(&Transform, &mut Gait)>().iter() {
        if let Some(body) = w.get::<Fallen>(e) {
            let over = toppled(t - body.since);
            stances.insert(e, (stance(g.cycle, g.running, t + g.phase).limp(over), g.facing, LYING * over));
            continue;
        }
        let dx = pose.position.x - g.last_x;
        g.last_x = pose.position.x;
        let moving = dx.abs() > 1e-5;
        if dt == 0.0 {
            // Held still, it keeps its stride and the way it faces.
        } else if moving {
            g.cycle += dx.abs() / STRIDE * std::f32::consts::TAU;
            g.facing = dx.signum();
        } else {
            g.facing = pose.position.x.signum() * if g.outward { 1.0 } else { -1.0 };
        }
        let goal = if moving { 1.0 } else { 0.0 };
        g.running += (goal - g.running).clamp(-dt * 6.0, dt * 6.0);
        stances.insert(e, (stance(g.cycle, g.running, t + g.phase), g.facing, 0.0));
    }
    let hip = HIP_PX * RIG_U - STAND;
    for (_, (limb, pose, sprite)) in w.query::<(&Limb, &mut Transform, &mut Sprite)>().iter() {
        let Some(&(s, f, over)) = stances.get(&limb.body) else {
            continue;
        };
        let i = if limb.near { 0 } else { 1 };
        // The near fist on the pistol grip, the far one on the fore-grip.
        let (c, sn) = (math::cos(s.rifle), math::sin(s.rifle));
        let grip = [GRIP[0], -GRIP[1]];
        let target = if limb.near {
            grip
        } else {
            [grip[0] + FORE_GRIP[0] * c - FORE_GRIP[1] * sn, grip[1] + FORE_GRIP[0] * sn + FORE_GRIP[1] * c]
        };
        let shoulder = [SHOULDER[0] + if limb.near { 0.0 } else { 6.0 }, -SHOULDER[1]];
        let (arm, forearm) = reach(shoulder, target);
        // Each part's turn on its parent, which places its children, and its
        // whole turn, which picks its cell.
        let (at, angle, whole) = match limb.part {
            Part::Torso => ([0.0, hip + s.bob * RIG_U], -s.lean, -s.lean),
            Part::Thigh => ([0.0, hip + s.bob * RIG_U], s.thigh[i], s.thigh[i]),
            Part::Shin => (limb.at, s.knee[i], s.thigh[i] + s.knee[i]),
            Part::Head => (limb.at, 0.6 * s.lean, -0.4 * s.lean),
            Part::Arm => (limb.at, arm, arm - s.lean),
            Part::Forearm => (limb.at, forearm - arm, forearm - s.lean),
            Part::Rifle => (limb.at, s.rifle, s.rifle - s.lean),
        };
        pose.position = Vec3::new(f * at[0], at[1], limb.z);
        pose.rotation = Quat::from_rotation_z(f * angle);
        sprite.flip = [f < 0.0, false];
        sprite.frame = rig_frame(rig_part(limb.part).1, whole + over);
    }
}

/// Landed Troopers get up and run to the line beside the Turret, nearest
/// first; whoever is killed leaves a gap the ones behind close up.
fn queue(w: &mut World) {
    let now = clock(w);
    let dt = w.dt() * pace(w);
    let storming = w.resource::<Run>().storm.map(|s| s.side);
    for side in [-1.0f32, 1.0] {
        if storming == Some(side) {
            continue;
        }
        let mut line: Vec<(Entity, f32)> = w
            .query::<(&Transform, &Trooper)>()
            .iter()
            .filter(|(_, (pose, t))| t.landed && pose.position.x * side > 0.0)
            .map(|(e, (pose, _))| (e, pose.position.x.abs()))
            .collect();
        line.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (slot, (e, _)) in line.into_iter().enumerate() {
            let goal = side * (QUEUE_X + QUEUE_GAP * slot as f32);
            let trooper = w.get::<Trooper>(e).unwrap();
            if now - trooper.landed_at < GET_UP_S {
                continue;
            }
            let mut pose = w.get_mut::<Transform>(e).unwrap();
            let step = (goal - pose.position.x).clamp(-RUN_SPEED * dt, RUN_SPEED * dt);
            pose.position.x += step;
        }
    }
}

/// A full side storms: its Landed Troopers advance on the Turret, and the first
/// there plants a charge. The gunner's mate holds them off with his rifle while
/// the finger is on them; stop them all before it blows, and the side is clear.
fn storm(w: &mut World) {
    let tick = w.tick();
    let run = w.resource::<Run>();
    if run.down.is_some() {
        return;
    }
    let (storm, stands, left, right) = (run.storm, run.stands, run.left, run.right);
    drop(run);
    let Some(storm) = storm else {
        if left >= STORM || right >= STORM {
            let side = if left >= STORM { -1.0 } else { 1.0 };
            let mut run = w.resource_mut::<Run>();
            run.storm = Some(Storm { side, ..Storm::default() });
            run.stands += 1;
            drop(run);
            let guard = w.spawn((Transform::at(side * DOOR_X, GROUND_Y + STAND, 0.15), Guard));
            rig(w, guard);
            let mut gait = w.get_mut::<Gait>(guard).unwrap();
            gait.outward = true;
            gait.facing = side;
            drop(gait);
            sfx(w, "alarm", 1.0);
            w.emit("haptic:medium");
        }
        return;
    };
    let haste = 1.0 + STORM_HASTE * (stands - 1) as f32;
    let rally = RALLY_S / haste;
    let speed = if storm.age < rally { 0.0 } else { STORM_SPEED * haste };
    let dt = w.dt() * pace(w);
    w.resource_mut::<Run>().storm.as_mut().unwrap().age += dt;
    let goal = storm.side * STORM_X;
    let (mut stormers, mut arrived) = (0, false);
    for (_, (pose, trooper)) in w.query::<(&mut Transform, &Trooper)>().iter() {
        let x = pose.position.x;
        if !trooper.landed || x * storm.side <= 0.0 {
            continue;
        }
        stormers += 1;
        pose.position.x += (goal - x).clamp(-speed * dt, speed * dt);
        arrived |= (pose.position.x - goal).abs() < 0.01;
    }
    let charges: Vec<Entity> = w.query::<&Charge>().iter().map(|(e, _)| e).collect();
    if stormers == 0 {
        for e in charges.into_iter().chain(guards(w)) {
            w.despawn(e);
        }
        let mut run = w.resource_mut::<Run>();
        run.storm = None;
        run.held = Some(storm.side);
        drop(run);
        sfx(w, "pickup", 1.0);
        jolt(w, 0.3);
        w.emit("haptic:heavy");
        return;
    }
    // One who landed close waits as long as the line needs, so every stand of a
    // Run gives the same time wherever its fourth came down.
    let due = rally + (QUEUE_X - STORM_X) / (STORM_SPEED * haste);
    if arrived && storm.age >= due && storm.planted.is_none() {
        w.resource_mut::<Run>().storm.as_mut().unwrap().planted = Some(storm.age);
        w.spawn((
            Transform::at(storm.side * (STORM_X - 0.22), GROUND_Y + 0.12, 0.5),
            Mesh::sphere(0.08),
            Material::hex("#ff3b3b").emissive(5.0, 0.3, 0.3),
            Charge,
        ));
    }
    for &e in &charges {
        let on = (tick / ticks(0.15)) % 2 == 0;
        w.get_mut::<Material>(e).unwrap().emissive = if on { [5.0, 0.3, 0.3] } else { [0.4, 0.0, 0.0] };
    }
    if storm.planted.is_some_and(|planted| storm.age >= planted + PLANT_S) {
        for e in charges.into_iter().chain(guards(w)) {
            w.despawn(e);
        }
        explode(w, Vec3::new(storm.side * 0.9, GROUND_Y + 0.4, 0.0), 1.1);
        bring_down(w, Cause::Storm);
    }
}

fn guards(w: &World) -> Vec<Entity> {
    w.query::<&Guard>().iter().map(|(e, _)| e).collect()
}

/// Blow the Turret up. The Run ends once the blast has played out; whatever
/// strikes meanwhile changes nothing.
fn bring_down(w: &mut World, cause: Cause) {
    let tick = w.tick();
    let mut run = w.resource_mut::<Run>();
    if run.down.is_some() {
        return;
    }
    run.down = Some(tick);
    run.cause = cause;
    drop(run);
    jolt(w, 1.0);
    explode(w, PIVOT, 1.8);
    sfx(w, "blast", BOOM_HEADROOM);
    w.emit("haptic:heavy");
}

/// End the Run once the Turret's fall has played out.
fn fall(w: &mut World) {
    let tick = w.tick();
    if w.resource::<Run>().down.is_some_and(|at| tick >= at + ticks(DOWN_S)) {
        end_run(w);
    }
}

pub fn spawn_bomber(w: &mut World, from: f32) -> Entity {
    let bomber = w.spawn((
        Transform::at(from * OFFSCREEN_X, BOMBER_Y, 0.0),
        Bomber {
            velocity_x: -from * BOMBER_SPEED,
            dropped: false,
        },
        AudioSource::new("jet").gain(0.0),
        Spatial { rolloff_factor: 0.0, ..Spatial::default() },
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
        Cover,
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

/// A painted bomb falling nose down, trailing smoke from its tail fin:
/// at scale 1 it is 1.4 long.
pub fn spawn_bomb(w: &mut World, at: Vec3, scale: f32) -> Entity {
    // It gathers speed, yet strikes when a steady BOMB_SPEED would have it strike.
    let falls = (at.y - BOMB_HIT_Y).max(0.1) / BOMB_SPEED;
    let bomb = w.spawn((
        Transform::at(at.x, at.y, 0.0),
        Bomb { speed: BOMB_START, pull: 2.0 * (BOMB_SPEED - BOMB_START) / falls },
    ));
    w.spawn((
        Parent(bomb),
        Transform::default(),
        BOMB_ART.sprite("bomb.tex", 1.4 * scale / 160.0),
        Daylit { strength: 0.7, haze: 0.0 },
        Cover,
    ));
    beacon(w, bomb, [0.0, 0.6 * scale], RED);
    w.spawn((
        Parent(bomb),
        Transform::at(0.0, 0.7 * scale, -0.05),
        WorldSpace::default(),
        Emitter {
            shape: Shape::Point,
            rate: 40.0,
            lifetime: 1.2,
            speed: 0.3,
            spread: 0.6,
            drag: 1.0,
            gravity: Vec3::new(0.0, 0.5, 0.0),
            size: [0.24, 0.8],
            color: [[0.55, 0.55, 0.52, 0.5], [0.3, 0.3, 0.3, 0.0]],
            additive: false,
            bound: [-1.5, -1.0, -0.5, 1.5, 4.0, 0.5],
            ..Emitter::sparks()
        },
        puffs(),
    ));
    bomb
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
        spawn_bomb(w, at, BOMBER_BOMB);
    }

    // The fins steady it with a slow, shallow wobble.
    let wobble = Quat::from_rotation_z(0.06 * math::sin(clock(w) * 3.1));
    let frame = BOMB_ART.frame(0.06 * math::sin(clock(w) * 3.1));
    let mut falling = Vec::new();
    for (e, (pose, bomb)) in w.query::<(&mut Transform, &mut Bomb)>().iter() {
        bomb.speed += bomb.pull * dt;
        pose.position.y -= bomb.speed * dt;
        // Turns what hangs on it: the light and the smoke at its tail.
        pose.rotation = wobble;
        falling.push(e);
    }
    for (_, (parent, sprite, _)) in w.query::<(&Parent, &mut Sprite, &Cover)>().iter() {
        if falling.contains(&parent.0) {
            sprite.frame = frame;
        }
    }
    let hit: Vec<Entity> = w
        .query::<(&Transform, &Bomb)>()
        .iter()
        .filter(|(_, (pose, _))| pose.position.y <= BOMB_HIT_Y)
        .map(|(e, _)| e)
        .collect();
    gone.extend(hit.iter().copied());
    for e in gone {
        w.despawn(e);
    }
    if !hit.is_empty() {
        bring_down(w, Cause::Bomb);
    }
}

/// The Turret is down: the Run ends, and the menus hear it to keep the score.
fn end_run(w: &mut World) {
    w.resource_mut::<Run>().over = true;
    w.emit("over");
}

pub fn spawn_crate(w: &mut World, at: Vec3, bonus: Bonus) -> Entity {
    let icon = match bonus {
        Bonus::Slow => "icon-slow.tex",
        Bonus::Triple => "icon-triple.tex",
        Bonus::Shock => "icon-shock.tex",
        Bonus::Rapid => "icon-rapid.tex",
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
        dust(w, x, 9);
        let courier = w.spawn((
            Transform::at(x.signum() * DOOR_X, GROUND_Y + STAND, 0.15),
            Courier { cargo: Some(e), carrying: false },
        ));
        rig(w, courier);
    }
}

/// A Courier runs to its Crate, then drags it back; at the Turret it opens.
fn couriers(w: &mut World) {
    let dt = w.dt() * pace(w);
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
        pose.position.x += (goal - x).clamp(-speed * dt, speed * dt);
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
    sfx(w, "pickup", 1.0);
    w.emit("haptic:light");
    match bonus {
        Bonus::Slow => w.resource_mut::<Run>().slow_until = tick + ticks(SLOW_S),
        Bonus::Triple => w.resource_mut::<Run>().triple_until = tick + ticks(TRIPLE_S),
        Bonus::Shock => shockwave(w),
        Bonus::Rapid => w.resource_mut::<Run>().rapid_until = tick + ticks(RAPID_S),
    }
}

/// Send out a ring that clears everything in the air as it passes.
fn shockwave(w: &mut World) {
    let born = w.tick();
    w.spawn((
        Transform {
            rotation: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            ..Transform::at(PIVOT.x, PIVOT.y, 0.5)
        },
        Mesh::ring(0.85, 1.0),
        Material::hex("#ff6bd6").emissive(4.0, 0.8, 3.4),
        Ring { born },
    ));
}

/// Clear what the Shockwave's ring has reached, missiles and drones too;
/// Landed Troopers stay.
fn sweep(w: &mut World, radius: f32) {
    let tick = w.tick();
    let mut cleared: Vec<(Entity, Option<Foe>, u32, f32)> = Vec::new();
    cleared.extend(w.query::<&Heli>().iter().map(|(e, h)| (e, Some(Foe::Heli), heli_points(h.armoured), 0.8)));
    cleared.extend(w.query::<&Bomber>().iter().map(|(e, _)| (e, Some(Foe::Bomber), 50, 1.1)));
    cleared.extend(w.query::<&Bomb>().iter().map(|(e, _)| (e, Some(Foe::Bomb), 40, 0.0)));
    cleared.extend(w.query::<&Missile>().iter().map(|(e, m)| (e, Some(m.foe), m.points, 0.8)));
    cleared.extend(w.query::<&Quad>().iter().map(|(e, _)| (e, Some(Foe::Quad), 25, 0.6)));
    cleared.extend(w.query::<&Crate>().iter().filter(|(_, c)| !c.landed).map(|(e, _)| (e, None, 0, 0.0)));
    // A Trooper whose parachute was shot through counted already.
    cleared.extend(
        w.query::<&Trooper>()
            .iter()
            .filter(|(_, t)| !t.landed)
            .map(|(e, t)| (e, (!t.falling).then_some(Foe::Trooper), 10, 0.0)),
    );
    // A Shockwave scores and counts its Kills but leaves the Spree alone.
    for (e, foe, points, blast) in cleared {
        let at = w.get::<Transform>(e).unwrap().position;
        if (at - PIVOT).truncate().length() > radius {
            continue;
        }
        if foe == Some(Foe::Heli) {
            wreck(w, e);
        } else {
            w.despawn(e);
        }
        if blast > 0.0 {
            explode(w, at, blast);
        } else {
            burst(w, at, [4.0, 0.8, 3.4], SMOKE, 8);
        }
        let mut run = w.resource_mut::<Run>();
        if points > 0 {
            run.hit(tick, points);
        }
        if let Some(foe) = foe {
            run.tally(foe);
        }
    }
}

/// Grow the Shockwave's ring past the screen, clearing the sky, then remove it.
fn rings(w: &mut World) {
    let tick = w.tick();
    let mut gone = Vec::new();
    let mut reached = None;
    for (e, (pose, ring)) in w.query::<(&mut Transform, &Ring)>().iter() {
        let t = (tick - ring.born) as f32 / ticks(SHOCK_S) as f32;
        pose.scale = Vec3::splat(1.0 + t * 24.0);
        reached = Some(pose.scale.x.max(reached.unwrap_or(0.0)));
        if t >= 1.0 {
            gone.push(e);
        }
    }
    if let Some(radius) = reached {
        sweep(w, radius);
    }
    for e in gone {
        w.despawn(e);
    }
}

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
    w.spawn_named("sun-glow", (Transform::at(0.0, -10.0, -9.7), Sprite::new("halo.tex", [20.0, 9.0])));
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
    let layers: [(&str, &str, [f32; 2], [f32; 3], [f32; 2], f32); 5] = [
        ("mountains", "mountains.tex", [12.0, 2.69], [0.0, GROUND_Y + 2.55, -8.0], [1.0, 0.25], 0.35),
        ("mist", "mist.tex", [14.0, 2.6], [0.0, GROUND_Y + 3.2, -7.0], [1.0, 0.75], 0.45),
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
    // What a flash throws on the grass: `glints` places and lights it.
    w.spawn_named(
        "ground-flash",
        (
            Transform::at(0.0, GROUND_Y, -0.9),
            Sprite { color: Color([0.0; 4]), ..Sprite::new("halo.tex", [6.0, 1.5]) },
        ),
    );
    let clouds = [
        ("cloud.tex", [4.0, 1.62], -2.5, 12.5, 0.12),
        ("cloud-bank.tex", [4.6, 1.18], 2.8, 9.2, -0.08),
        ("cloud-heap.tex", [2.1, 1.15], 0.5, 15.2, 0.05),
    ];
    for (i, (texture, size, x, y, speed)) in clouds.into_iter().enumerate() {
        w.spawn((
            Transform::at(x, y, -4.0 - i as f32 * 0.5),
            Sprite::new(texture, size),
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
    let t = clock(w);
    let dt = w.dt() * pace(w);
    for (_, (pose, rotor)) in w.query::<(&mut Transform, &Rotor)>().iter() {
        pose.scale.x = math::cos(t * 28.0 + rotor.phase).abs().max(0.15);
    }
    for (_, (pose, _)) in w.query::<(&mut Transform, &Afterburner)>().iter() {
        pose.scale = Vec3::new(1.0 + 0.25 * math::sin(t * 61.0), 1.0 + 0.1 * math::sin(t * 47.0), 1.0);
    }
    // A torn canopy flaps, sways and sags; its neon rim stutters.
    let tick = w.tick();
    let mut torn = std::collections::BTreeMap::new();
    for (e, (pose, chute)) in w.query::<(&mut Transform, &Chute)>().iter() {
        let Some(at) = chute.torn else { continue };
        let age = t - at;
        let sag = (age / 0.6).min(1.0);
        pose.scale = Vec3::new(1.0 + 0.1 * math::sin(age * 38.0), 1.0 - 0.3 * sag, 1.0);
        pose.position.x = 0.07 * math::sin(age * 21.0);
        torn.insert(e, age);
    }
    for (_, (parent, sprite, _)) in w.query::<(&Parent, &mut Sprite, &Rim)>().iter() {
        if let Some(&age) = torn.get(&parent.0) {
            let flicker = 0.25 + 0.75 * math::sin(age * 47.0).abs() * (1.0 - (age / 1.2).min(0.8));
            sprite.color = Color(RIM.map(|c| c * flicker));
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
    w.require_mut::<Transform>("mist").position.x += 0.7 * math::sin(t * 0.07);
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

/// Particles drawn as streaks along their flight: this many seconds of it long.
fn streaks(stretch: f32) -> ParticleLook {
    ParticleLook { stretch, ..ParticleLook::default() }
}

/// Particles drawn as billowing smoke, thinning over their lives.
fn puffs() -> ParticleLook {
    ParticleLook { texture: "puff.tex".into(), atlas: [4, 4], ..ParticleLook::default() }
}

/// A burst at the world's pace. The engine ages particles by the tick, so one
/// born in slow-mo is thrown slower and lives longer instead: the same flight,
/// drawn out. It keeps that pace to its end.
fn throw(w: &mut World, at: Vec3, burst: Emitter, look: ParticleLook) {
    let tick = w.tick();
    let k = if tick < w.resource::<Run>().slow_until { SLOW_PACE } else { 1.0 };
    let lifetime = burst.lifetime / k;
    w.spawn((
        Transform::at(at.x, at.y, at.z),
        Emitter {
            speed: burst.speed * k,
            gravity: burst.gravity * k * k,
            drag: burst.drag * k,
            lifetime,
            ..burst
        },
        ParticleLook { stretch: look.stretch / k, ..look },
        Fx { until: tick + ticks(lifetime + 0.1) },
    ));
}

/// A vehicle's death: a flash, a fireball rolling up into smoke, streaking
/// sparks and splinters, and smoke left hanging. `scale` 1 is a helicopter's.
fn explode(w: &mut World, at: Vec3, scale: f32) {
    sfx(w, "boom", (0.45 * scale).min(0.8) * BOOM_HEADROOM);
    let tick = w.tick();
    w.spawn((
        Transform::at(at.x, at.y, 0.6),
        Sprite::new("muzzle.tex", [1.0, 1.0]),
        Fireball { born: tick, size: 3.2 * scale },
        Fx { until: tick + ticks(FIREBALL_S) },
    ));
    let n = |count: f32| (count * scale) as u32;
    let spread = std::f32::consts::PI;
    let bound = [-6.0, -8.0, -1.0, 6.0, 6.0, 1.0];
    let burst = |seed: u64, count: u32, lifetime: f32| Emitter {
        spread,
        bound,
        ..Emitter::sparks().rate(0.0).lifetime(lifetime).seed(seed).burst(count)
    };
    // The fireball: one particle that plays the whole flipbook.
    throw(
        w,
        Vec3::new(at.x, at.y, 0.45),
        Emitter {
            speed: 0.0,
            gravity: Vec3::new(0.0, 0.5, 0.0),
            size: [3.3 * scale, 3.9 * scale],
            color: [[3.6, 3.0, 2.6, 1.0], [0.7, 0.7, 0.7, 1.0]],
            additive: false,
            ..burst(tick, 1, BLAST_S)
        },
        ParticleLook {
            texture: ["blast-0.tex", "blast-1.tex"][(tick % 2) as usize].into(),
            atlas: [6, 5],
            ..ParticleLook::default()
        },
    );
    throw(
        w,
        Vec3::new(at.x, at.y, 0.5),
        Emitter {
            speed: 9.0 * scale,
            drag: 2.4,
            gravity: Vec3::new(0.0, -4.0, 0.0),
            size: [0.11 * scale, 0.0],
            color: [[8.0, 3.6, 0.9, 1.0], [5.0, 0.8, 0.1, 0.0]],
            ..burst(tick + 1, n(46.0), 0.7)
        },
        streaks(0.06),
    );
    throw(
        w,
        // Far enough back that no puff, thrown in depth too, covers the fire.
        Vec3::new(at.x, at.y, 0.4 - 1.2 * scale),
        Emitter {
            shape: Shape::Sphere(0.5 * scale),
            speed: 0.9 * scale,
            drag: 1.5,
            gravity: Vec3::new(0.0, 0.9, 0.0),
            size: [0.8 * scale, 1.9 * scale],
            color: [[0.13, 0.12, 0.12, 0.7], [0.3, 0.29, 0.28, 0.0]],
            additive: false,
            ..burst(tick + 2, n(7.0), 1.9)
        },
        puffs(),
    );
    throw(
        w,
        Vec3::new(at.x, at.y, 0.42),
        Emitter {
            speed: 6.0 * scale,
            drag: 0.4,
            gravity: Vec3::new(0.0, -9.0, 0.0),
            size: [0.1, 0.06],
            color: [[0.1, 0.1, 0.09, 1.0], [0.05, 0.05, 0.05, 1.0]],
            additive: false,
            ..burst(tick + 3, n(18.0), 1.4)
        },
        streaks(0.03),
    );
}

/// One invisible burst of each kind of particle, so the renderer makes its
/// particle pipelines while the title shows, not at the first explosion
/// (a stall of hundreds of milliseconds on a phone).
fn warm_up(w: &mut World) {
    let looks = [(true, ParticleLook::default()), (false, ParticleLook::default()), (false, puffs()), (true, puffs())];
    for (seed, (additive, look)) in (0..).zip(looks) {
        w.spawn((
            Transform::at(0.0, VIEW_HEIGHT / 2.0, 0.5),
            Emitter {
                size: [0.01, 0.01],
                color: [[0.0, 0.0, 0.0, 0.004], [0.0, 0.0, 0.0, 0.0]],
                additive,
                bound: [-1.0, -1.0, -1.0, 1.0, 1.0, 1.0],
                ..Emitter::sparks().rate(0.0).lifetime(1.0).seed(seed).burst(1)
            },
            look,
            Fx { until: ticks(1.0) },
        ));
    }
}

/// Shake the view after a blast, dying away.
fn shake(w: &mut World, on: bool) {
    let run = w.resource::<Run>();
    let age = (w.tick() - run.shaken_at) as f32 / Parashooter::HZ as f32;
    let hard = if on { run.shaken * (1.0 - age / SHAKE_S).max(0.0) } else { 0.0 };
    drop(run);
    let shift = Vec2::new(math::sin(age * 71.0), math::sin(age * 97.0 + 1.0)) * (0.022 * hard * hard);
    if w.require::<Camera>("camera").shift != shift {
        w.require_mut::<Camera>("camera").shift = shift;
    }
}

/// How dark the night's cover is at this tick, 0 to 1.
pub fn darkness(tick: u64) -> f32 {
    if tick < ticks(COVER_FROM_S) { 0.0 } else { day_at(tick).3 }
}

/// At night foes go dark, and a tracer or a blast near one lights it up. Their
/// beacons and the parachutes' rims never go out.
fn cover(w: &mut World) {
    let t = clock(w);
    for (_, (sprite, beacon)) in w.query::<(&mut Sprite, &Beacon)>().iter() {
        // Danger blinks twice as fast and is larger, for eyes that cannot tell the colours.
        let rate = if beacon.color == RED { 3.2 } else { 1.6 };
        let on = (t * rate + beacon.phase * 0.3).fract() < 0.4;
        let glow = if on { 1.0 } else { 0.12 };
        sprite.color = Color([beacon.color[0] * glow, beacon.color[1] * glow, beacon.color[2] * glow, glow]);
    }
    let stars = darkness(w.tick());
    if stars <= 0.0 {
        return;
    }
    let mut lights: Vec<(Vec3, f32)> = w.query::<(&Transform, &Shot)>().iter().map(|(_, (p, _))| (p.position, SHOT_LIGHT)).collect();
    lights.extend(w.query::<(&Transform, &Fireball)>().iter().map(|(_, (p, ball))| (p.position, FIRE_LIGHT * ball.size)));
    let place = |e: Entity, parent: Option<Entity>| w.get::<Transform>(parent.unwrap_or(e)).map(|p| p.position);
    let lit: Vec<(Entity, f32)> = w
        .query::<&Cover>()
        .iter()
        .filter_map(|(e, _)| {
            let at = place(e, w.get::<Parent>(e).map(|p| p.0))?;
            let light = lights.iter().map(|(from, reach)| {
                let near = (1.0 - (*from - at).truncate().length() / reach).max(0.0);
                near * near
            });
            Some((e, light.sum::<f32>().min(1.0)))
        })
        .collect();
    for (e, light) in lit {
        let mut sprite = w.get_mut::<Sprite>(e).unwrap();
        let dark = 1.0 - COVER * stars * (1.0 - light);
        let warm = [0.9, 0.55, 0.2].map(|c| c * light * stars);
        for (c, warm) in sprite.color.0.iter_mut().zip(warm) {
            *c = *c * dark + warm;
        }
    }
}

/// Tracers and blasts light the clouds they pass, blasts light the grass under
/// them, and the gun's flash lights the gun and the ground about it. It shows
/// most in the dark.
fn glints(w: &mut World) {
    let tick = w.tick();
    let light = day_at(tick).2;
    let dark = math::lerp(1.0, FLASH_BY_DAY, ((light[1] - NIGHT[1]) / (1.0 - NIGHT[1])).clamp(0.0, 1.0));
    let blasts: Vec<(Vec3, f32, f32)> = w
        .query::<(&Transform, &Fireball)>()
        .iter()
        .map(|(_, (p, ball))| (p.position, ball.size, 1.0 - ((tick - ball.born) as f32 / ticks(FIREBALL_S) as f32).min(1.0)))
        .collect();
    // Where each light is, how far it reaches and how bright it is.
    let mut lights: Vec<(Vec3, f32, f32)> = blasts.iter().map(|&(at, size, left)| (at, FIRE_LIGHT * size * 0.5, 1.1 * left)).collect();
    lights.extend(w.query::<(&Transform, &Shot)>().iter().map(|(_, (p, _))| (p.position, SHOT_LIGHT * 0.7, 0.3)));
    for (_, (pose, sprite, _)) in w.query::<(&Transform, &mut Sprite, &Cloud)>().iter() {
        let half = sprite.size[0] * 0.35;
        let lit: f32 = lights
            .iter()
            .map(|&(at, reach, bright)| {
                let d = at - pose.position;
                let near = (1.0 - Vec2::new((d.x.abs() - half).max(0.0), d.y).length() / reach).max(0.0);
                bright * near * near
            })
            .sum();
        glint(sprite, lit.min(1.0) * dark);
    }
    let flash = if w.resource::<Run>().down.is_some() {
        0.0
    } else {
        (0..BARRELS.len()).filter_map(|i| since_fired(w, i)).map(|t| (1.0 - t / FLASH_S).max(0.0)).fold(0.0, f32::max)
    };
    for name in ["gun", BARRELS[0][0], BARRELS[1][0], "mount"] {
        glint(&mut w.require_mut::<Sprite>(name), 0.35 * flash * dark);
    }
    // One pool of light on the grass: the brightest there is.
    let (x, bright) = blasts
        .iter()
        .map(|&(at, size, left)| (at.x, 0.8 * left * (1.0 - (at.y - GROUND_Y) / (2.0 * size)).clamp(0.0, 1.0)))
        .fold((0.0, 0.3 * flash), |a, b| if b.1 > a.1 { b } else { a });
    w.require_mut::<Transform>("ground-flash").position.x = x;
    let [r, g, b] = FLASH_GLOW;
    w.require_mut::<Sprite>("ground-flash").color = Color([1.6 * r, 1.6 * g, 1.6 * b, bright * dark]);
}

/// Add a flash's light to a sprite whose colour `daylight` has set.
fn glint(sprite: &mut Sprite, bright: f32) {
    for (c, glow) in sprite.color.0.iter_mut().zip(FLASH_GLOW) {
        *c += glow * bright;
    }
}

/// Light up a helicopter whose armour has just stopped a round, day or night.
fn dents(w: &mut World) {
    let now = clock(w);
    let lit: Vec<(Entity, f32)> = w
        .query::<&Heli>()
        .iter()
        .filter_map(|(e, heli)| Some((e, 1.0 - (now - heli.dented?) / DENT_FLASH_S)))
        .filter(|&(_, left)| left > 0.0)
        .collect();
    for (_, (parent, sprite, _)) in w.query::<(&Parent, &mut Sprite, &Cover)>().iter() {
        if let Some((_, left)) = lit.iter().find(|(e, _)| *e == parent.0) {
            for (c, flash) in sprite.color.0.iter_mut().zip([26.0, 22.0, 17.0]) {
                *c += flash * left;
            }
        }
    }
}

/// Points rising from what was hit, warmer and larger as Combo grows.
fn popup(w: &mut World, at: Vec3, points: u32, combo: u32) {
    let tick = w.tick();
    let text = format!("+{points}");
    let grow = 1.0 + 0.07 * (combo - 1) as f32;
    let heat = (combo - 1) as f32 / (COMBO_MAX - 1) as f32;
    let color = mix([1.0, 1.0, 1.0, 1.0], [2.6, 1.3, 0.35, 1.0], heat);
    let step = GLYPH[0] * 0.8 * grow;
    // Whole on the narrowest phone, wherever the hit was.
    let half = step * (text.len() - 1) as f32 / 2.0;
    let x = at.x.clamp(-4.0 + half, 4.0 - half);
    let y = (at.y + 0.5).min(VIEW_HEIGHT - 3.0);
    for (i, glyph) in text.bytes().enumerate() {
        let cell = if glyph == b'+' { 0 } else { u16::from(glyph - b'0') + 1 };
        w.spawn((
            Transform::at(x - half + step * i as f32, y, 0.8),
            Sprite {
                frame: [cell * GLYPH_CELL[0], 0, GLYPH_CELL[0], GLYPH_CELL[1]],
                color: Color(color),
                ..Sprite::new("digits.tex", [GLYPH[0] * grow, GLYPH[1] * grow])
            },
            Popup { born: tick, y },
            Fx { until: tick + ticks(POPUP_S) },
        ));
    }
}

fn popups(w: &mut World) {
    let tick = w.tick();
    for (_, (pose, sprite, popup)) in w.query::<(&mut Transform, &mut Sprite, &Popup)>().iter() {
        let t = (tick - popup.born) as f32 / ticks(POPUP_S) as f32;
        pose.position.y = popup.y + 0.9 * (1.0 - (1.0 - t) * (1.0 - t));
        sprite.color.0[3] = ((1.0 - t) * 2.5).min(1.0);
    }
}

/// The ground glows red on a side one Landed short of a storm, and through it.
fn danger(w: &mut World) {
    let run = w.resource::<Run>();
    let (left, right) = (run.left, run.right);
    drop(run);
    let pulse = 0.5 + 0.5 * math::sin(w.tick() as f32 * std::f32::consts::TAU / ticks(0.8) as f32);
    for (_, (sprite, danger)) in w.query::<(&mut Sprite, &Danger)>().iter() {
        let landed = if danger.0 < 0.0 { left } else { right };
        let alpha = if landed + 1 >= STORM { 0.1 + 0.14 * pulse } else { 0.0 };
        sprite.color = Color([1.6, 0.12, 0.1, alpha]);
    }
}

/// Swell each fireball and fade it from white-hot to dark red.
fn fireballs(w: &mut World) {
    let tick = w.tick();
    for (_, (pose, sprite, ball)) in w.query::<(&mut Transform, &mut Sprite, &Fireball)>().iter() {
        let t = ((tick - ball.born) as f32 / ticks(FIREBALL_S) as f32).min(1.0);
        pose.scale = Vec3::splat(ball.size * (0.3 + 0.7 * (1.0 - (1.0 - t) * (1.0 - t))));
        let heat = 1.0 - t;
        // Gone early, to show the fireball inside; its light lasts on for `cover`.
        sprite.color = Color([9.0 * heat + 0.4, 4.0 * heat * heat, 1.2 * heat * heat * heat, heat * heat * heat]);
    }
}

/// A burst of sparks and debris where something was shot down.
fn burst(w: &mut World, at: Vec3, neon: [f32; 3], scraps: [f32; 3], count: u32) {
    let seed = w.tick();
    throw(
        w,
        Vec3::new(at.x, at.y, 0.3),
        Emitter {
            spread: std::f32::consts::PI,
            speed: 5.0,
            drag: 2.5,
            gravity: Vec3::new(0.0, -3.0, 0.0),
            size: [0.1, 0.0],
            color: [[neon[0], neon[1], neon[2], 1.0], [neon[0], neon[1] * 0.3, 0.0, 0.0]],
            bound: [-4.0, -4.0, -1.0, 4.0, 4.0, 1.0],
            ..Emitter::sparks().rate(0.0).lifetime(0.6).seed(seed).burst(count)
        },
        streaks(0.06),
    );
    throw(
        w,
        Vec3::new(at.x, at.y, 0.25),
        Emitter {
            spread: std::f32::consts::PI,
            speed: 2.2,
            drag: 1.2,
            gravity: Vec3::new(0.0, -2.5, 0.0),
            size: [0.12, 0.08],
            color: [[scraps[0], scraps[1], scraps[2], 1.0], [scraps[0], scraps[1], scraps[2], 0.0]],
            additive: false,
            bound: [-4.0, -6.0, -1.0, 4.0, 4.0, 1.0],
            ..Emitter::sparks().rate(0.0).lifetime(1.1).seed(seed + 1).burst(count / 2)
        },
        streaks(0.03),
    );
}
