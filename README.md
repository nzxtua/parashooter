# Parashooter

A portrait Android arcade shooter about one turret, one finger and a sky full of paratroopers.
Hold the line, shoot down the helicopters, and never let four soldiers land on the same side.

<p align="center">
  <img src="docs/screenshots/night.png" width="23%" alt="Night: a helicopter blown out of the sky">
  <img src="docs/screenshots/sunrise.png" width="23%" alt="Sunrise over the Alps">
  <img src="docs/screenshots/day.png" width="23%" alt="Midday, with a Ka-50 and a Combo going">
  <img src="docs/screenshots/sunset.png" width="23%" alt="Sunset">
</p>

Built on Expo's Exact game engine: gameplay in Rust, the HUD in Contract, the world on the GPU.

## Kudos

Parashooter is a love letter to **Paratrooper** (1982), the classic fixed-turret arcade shooter by
**Greg Kuperberg**. Its rules are the heart of this game: a gun that cannot move, only turn;
helicopters that drop soldiers; and the dread of the pile that grows beside you. Thank you for
one of the purest ideas in early arcade games.

Everything here is newly written: the code, the art, the effects and the name. Nothing is copied from the original.

## How to play

Touch anywhere and slide. The turret aims at your finger and fires while it is down.

| | |
|---|---|
| **Helicopter** | 20 points. It drops one to three troopers, or now and then a Crate. |
| **Armoured helicopter** | From Wave 3, dark steel with a red light. It takes three hits and is worth 60. |
| **Trooper** | 10 points. Shoot him before he lands. |
| **Skill shot** | Shoot a parachute: it tears, the trooper plummets, and if he hits a landed trooper he crushes him for 30. |
| **Landed troopers** | Four on one side and they storm the turret. The pips at the edge count them. |
| **Last Stand** | In a storm, move your finger to the ground on that side: your gunner's mate fires along it. Stop all four before their charge blows and the side is clear. Each storm in a Run is quicker than the last. |
| **Combo** | Consecutive hits multiply your score, up to ×8. A miss resets it. Holding fire through a kill does not. |
| **Ammo** | 50 rounds. Empty, and the gun reloads while a gauge fills beside it. |
| **Missiles** | From Wave 2 cruise missiles, rockets and Shahed drones cross the sky for points. From Wave 4 the Shahed dives on you: shoot it down. |
| **Quadcopter** | From Wave 3. It hovers over the turret and drops a bomb. |
| **Waves** | 35 seconds of rising attack, then 5 of calm. Troopers fall faster each Wave. Every third Wave a fighter jet crosses the sky with a bomb for you. Shoot the bomb. |
| **Night** | From the second night on, foes fly dark. Their lights blink, and your tracers and explosions light them up. |
| **Daily Run** | One sky a day, the same attack for everyone who plays it. |

### Crates

A Crate falls on a parachute. Shoot it open, or let it land: a soldier runs out of the turret, drags it home and it opens there.

| Icon | Bonus |
|---|---|
| Hourglass | **Slow-mo**: the sky slows to 40% for 4 seconds. |
| Three arrows | **Triple shot**: a fan of three for 6 seconds. |
| Chevrons | **Rapid fire**: twice the rate for 8 seconds. |
| Radar | **Shockwave**: a ring that clears everything in the air as it passes. The rarest. |

## What it looks like

A semi-realistic painted world with a full day and night. One cycle lasts three minutes, and a Run starts before dawn.

<p align="center">
  <img src="docs/screenshots/title.png" width="30%" alt="Title screen">
  <img src="docs/screenshots/last-stand.png" width="30%" alt="Last Stand: the gunner's mate holds the stormed side">
  <img src="docs/screenshots/game-over.png" width="30%" alt="The end of a Run: what brought the turret down, the score and the kills">
</p>

- **Sky**: zenith and horizon colours blend between night, dawn, day and dusk. The sun and moon cross on arcs, the horizon burns where the sun rises and sets, and the stars fade in and out.
- **Scenery**: snowy peaks, a spruce forest, grass over soil, mist in the valley and volumetric clouds. Everything is lit by the time of day, and in the dark by your tracers, muzzle flashes and explosions.
- **Parallax**: the layers shift against the **tilt of the phone**, deeper layers more.
- **Machines**: a Ka-50 style helicopter with coaxial rotors and a twin-tail fighter with a flickering afterburner.
- **Effects**: slim tracers with glowing trails, fireballs with smoke and falling debris, burning helicopters that nose down and crash, canopies that jerk open and sink to the grass, torn canopies that flutter, and neon bloom.
- **HUD**: Chakra Petch type, glass panels with neon edges, a rolling score, a pop on every Combo level, a live reload gauge, and a bar for each bonus that is running.
- **Music**: a night pulse that gains a layer as Combo grows and loses them on a miss.

## Build and run

You need [Bun](https://bun.sh), a Rust toolchain and the Android SDK. The first run fetches the Exact checkout.

```sh
bun exact.mjs test-rust        # gameplay tests and determinism lints
bun exact.mjs test web         # the menus, HUD and auto-pause, in a browser
bun exact.mjs web              # play it in a browser
bun exact.mjs android --release --run   # build the APK and install it on a connected phone
```

The Android build needs JDK 17 or newer: set `JAVA_HOME`, for example to the `jbr` folder of Android Studio.

Two fixes in the Exact checkout are not upstream yet. Without the first, the web game crashes when its tab is hidden, and the auto-pause test fails. Without the second, the APK is 20 MB larger.

Drive the game as a player would and take a screenshot:

```sh
bun exact.mjs agent web "tap play" "clock +3000" "tap world down" "clock +1100" "screenshot out.png"
```

## Project layout

| Path | What it holds |
|---|---|
| `logic/src/lib.rs` | All gameplay: the turret, shots, Waves, Combo, bonuses, the storm, the day and night |
| `logic/tests/sim.rs` | Hostless simulation tests |
| `logic/tests/balance.rs` | Bots of different skill that hold the difficulty to its target |
| `app.contract` | The title, HUD, pause and game-over screens (Contract) |
| `data/`, `strings/` | The device-motion grant that tilt needs |
| `art/source/` | The painted sprites, on flat magenta |
| `art/textures/` | The baked game textures |
| `tools/cutout.mjs` | Cuts the sprites out of their magenta, builds the gun's frames, the ground and the moon |
| `tools/art.mjs` | Draws the hand-built art: sky, stars, sun, parachutes, rotor, crate, gauge, score glyphs, two of the clouds, the mist, the explosion and smoke flipbooks, the armoured helicopter, the falling wreck and the Shahed's dive |
| `tools/sounds` | Synthesizes the effects and the four layers of the music |
| `docs/parashooter-design.md` | The design and the decisions behind it |

Regenerate the art with `bun tools/cutout.mjs` and `bun tools/art.mjs`.

## Credits

- **Paratrooper** (1982) by Greg Kuperberg, the game this one is named after in spirit.
- **Chakra Petch** by The Chakra Petch Project Authors, under the SIL Open Font License (`assets/fonts/OFL.txt`).
- Painted sprites generated with Gemini and cut out by `tools/cutout.mjs`.
