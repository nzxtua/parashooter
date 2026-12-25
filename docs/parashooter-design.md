# Parashooter: design

Parashooter is a small portrait Android arcade shooter built on Expo's Exact framework and its optional game engine (Rust gameplay, GPU rendering, Contract UI). It takes the rules of the old fixed-turret paratrooper arcade genre and adds a Combo multiplier, four instant bonuses, and an original look called Lightbox: a night scene made of cut-paper layers, lit by neon. One finger plays the whole game, there is no main menu, and v1 is an APK on a real phone. All art, sound, code, and the name are original; nothing is copied from the 1982 game or any other game.

## Terms

| Term | Definition | Avoid |
|---|---|---|
| **Run** | One play, from the first touch until the Turret is destroyed. | match, session |
| **Wave** | About 35 seconds of rising attack inside a Run, followed by 5 seconds of calm. | level, stage |
| **Turret** | The fixed gun at the bottom centre, controlled by the player. | tank, player |
| **Trooper** | A parachutist dropped by a helicopter. | soldier, enemy |
| **Landed** | A Trooper who reached the ground alive and stays left or right of the Turret. | leaked, passed |
| **Last Stand** | The seconds from a storm's start to its charge going off, in which the gunner's mate can still stop it. | final battle, revive |
| **Combo** | The score multiplier. It grows with consecutive hits and resets on a miss. | streak, chain |
| **Kill** | An enemy destroyed by the player, whether by a shot, a falling Trooper or a Shockwave. Each enemy is at most one Kill; a Crate is not an enemy. | frag, destroyed |
| **Crate** | A box on a parachute. Shooting it triggers its bonus at once. | power-up box, loot |
| **Lightbox** | The visual style: layered cut paper at night, lit by neon. Paper is the world, neon is the action. | neon theme, paper theme |

## Why

The request: an Android app on the Exact framework, based on the old-school game Paratrooper. Lightweight and simple, but with modern graphics, effects, and features. It must not overwhelm the player.

Two tests follow for every feature:

1. Can the player understand it without reading?
2. Does it work without another button or screen?

## Locked decisions

### 1. Rendering: the Exact game engine (Q1)

Create the project with `exact new --game`. Gameplay is Rust, rendering is on the GPU, menus and HUD are Contract.

| Option | User experience | Technical correctness | Risk | Cost |
|---|---|---|---|---|
| **A. Exact game engine (Rust + GPU)** | **good** | **good** | **mixed** | **good** |
| B. Canvas 2D + TypeScript | poor | mixed | good | poor |
| C. Custom GPU module in WGSL, no engine | good | mixed | poor | good |

Sprites, particles, sound, haptics, and touch already exist in the engine. The weakest axis is risk: the engine is pre-1.0 and changes daily, and leaving it later means a rewrite. Pin one Exact commit to contain this.

- **B lost** because Exact's 2D canvas on Android rasterizes on the CPU. Cost grows with pixel count, so full-screen glow and particles would drop frames.
- **C lost** because sprites, particles, collisions, and sound would all be written from scratch.

### 2. Scope: the classic core, Combo, and three bonuses (Q2)

| Option | User experience | Technical correctness | Risk | Cost |
|---|---|---|---|---|
| A. Pure classic rules | mixed | good | good | – |
| **B. Classic + Combo + 3 Crate bonuses** | **good** | **good** | **mixed** | **–** |
| C. Roguelite upgrades and currency | poor | mixed | poor | – |

Combo rewards accuracy, and a Crate explains itself: shoot it, get the effect. The weakest axis is risk: bonuses can break balance and need tuning.

- **A lost** because it gets repetitive quickly.
- **C lost** because upgrade menus and currency contradict "do not overwhelm".

### 3. Controls: portrait, one finger (Q4)

Touch anywhere and slide. The Turret aims and fires while the finger is down. Lift the finger and it stops.

| Option | User experience | Technical correctness | Risk | Cost |
|---|---|---|---|---|
| **A. Portrait, one finger** | **good** | **good** | **mixed** | **–** |
| B. Landscape, two thumbs | mixed | good | good | – |
| C. Landscape, tap the target | mixed | mixed | mixed | – |

One hand, no on-screen buttons, and a tall sky that gives time to see a Trooper. The weakest axis is risk: the screen is narrow, so helicopters cross it fast and speeds need tuning. It can break balance, not technology.

- **B lost** because it needs two hands.
- **C lost** because the finger covers the target.

### 4. Defeat: four Landed on one side (Q7)

When four Troopers are Landed on the same side, they storm the Turret and the Run ends.

| Option | User experience | Technical correctness | Risk | Cost |
|---|---|---|---|---|
| **A. 4 Landed on one side** | **good** | **good** | **mixed** | **–** |
| B. 5 Landed in total | mixed | good | good | – |
| C. Three lives | poor | good | good | – |

The player sees which side is in danger and picks targets accordingly, with no lives display. The weakest axis is risk: on a narrow screen a side may fill too fast, in which case the first Waves slow down.

The storm is not the end by itself. During the Last Stand a finger on the ground of the stormed side has the gunner's mate fire along it; stopping all four clears the side. Each storm in a Run is quicker than the one before, so it saves a mistake, not a Run.

- **B lost** because it removes the left-or-right choice.
- **C lost** because it needs a lives HUD and drops the side-based tension.

### 5. Recovery: the skill shot (Q10)

A Trooper has two hit zones. A body hit destroys the Trooper. A parachute hit makes the Trooper drop like a stone and take out a Landed Trooper directly below.

| Option | User experience | Technical correctness | Risk | Cost |
|---|---|---|---|---|
| **A. Skill shot through the parachute** | **good** | **good** | **mixed** | **–** |
| B. Landed is permanent | mixed | good | good | – |
| C. One Landed per side leaves after each Wave | mixed | good | mixed | – |

The player can recover, but only through skill, with no new UI. The weakest axis is risk: two hit zones can confuse on a small screen, so the parachute is large with a bright edge.

- **B lost** because an early mistake would punish the whole Run.
- **C lost** because recovery would be automatic, not earned.

## Routine choices

- **Visual style (Q3): Lightbox**, a blend of neon night and paper cut-out. Mountains, clouds, helicopters, and Troopers are dark blue and violet paper with soft shadows. Only tracers, Crates, explosions, and parachute edges glow. Bake shadows into the sprites so the GPU does not compute them per frame.
- **Miss penalty (Q5):** shots are free, but a miss resets Combo. The barrel glows brighter as Combo grows. If the reset frustrates players, soften it to "lose one level".
- **Bonuses (Q6):** each triggers at once, with no button and no inventory.
  - *Slow-mo*: for 4 seconds everything except the Turret slows down.
  - *Triple shot*: for 6 seconds the Turret fires a fan of three.
  - *Rapid fire*: for 8 seconds the Turret fires twice as fast.
  - *Shockwave*: a neon ring clears everything in the air. It was rated poor on risk because it can play the game for the player, so make it the rarest drop.
- **Auto-pause:** putting the game away during a Run opens the pause menu. The Run waits for the player's touch.
- **Opening (Q8):** the app opens on the live scene with the title, the best score, and "Touch to play". Settings live only in pause. After defeat, one touch restarts.
  - The first Wave teaches: one slow helicopter and a "slide your finger" hint that disappears after the first hit.
  - The third Landed on a side makes that side blink.
- **HUD (Q9):** the score is large, low-contrast digits behind the clouds. `×N` sits by the barrel. A small pause button sits in a corner.
- **Difficulty (Q11):** Waves of 35 seconds plus 5 seconds of calm, with no banners. Each Wave Troopers fall faster; numbers grow more slowly, so the sky stays readable: a typical Run peaks at about 14 Troopers in the air. `logic/tests/balance.rs` holds this: bots of three skills play whole Runs. The night costs them aim, but they never tire or panic, so a real player lasts less; confirm on a phone. Every third Wave brings a plane with a bomb that must be shot down. A missed bomb ends the Run, so a sound and a light marker warn first. Target Run length: 2 to 4 minutes.
- **Sound (Q12):** a quiet original night pulse. It has four layers: one always plays, and Combo ×2, ×4 and ×6 bring in the others. A miss fades them out. Hits trigger haptics. If the synthesis sounds cheap, fall back to effects and ambience only.
- **Daily Run:** the date is the seed. Every roll of the attack is made when its helicopter or missile appears, never on what the player did, so the day's attack is the same for all.
- **Night:** from the second night on foes fly dark, with blinking lights: green for ordinary, red for armoured or able to end the Run.
- **Records (Q13):** one best score, on the phone only. No account, network, or permission.
- **Name (Q14):** Parashooter.
- **Definition of v1 (Q15):** an APK on a physical phone, with balance and frame rate checked there. Google Play comes later.

## Verified facts

Checked on 2026-12-06 in `expo/exact` at commit `6ccf4752c139e2206053f09235e562a8748d6a10` (the candidate to pin), and on this machine. Nothing has been built yet.

**Exact**

- It is pre-1.0 with no packaged release and no stability guarantee. Apps build from a checkout of the repository.
- `bun scripts/exact.mjs new ../my-game --game` scaffolds a game. `logic/src/lib.rs` holds gameplay, `logic/tests/sim.rs` simulation tests, `app.contract` the UI, `app.test.contract` UI tests.
- `bun exact.mjs web` is the browser dev loop, `test-rust` runs simulation tests without a host, `android` builds for Android.
- `game.audio: true` in `app.json` enables sound (synthesized, WAV, or Ogg Vorbis). `game.assets: true` enables sprites. Source art goes in `art/`.
- The default Android ABI is `arm64-v8a`. An Intel emulator needs `--abis x86_64`. The Android libraries set a minimum of API 29 (Android 10).
- No Google Play Games package was seen among Exact's first-party packages.

**This machine (Windows 11)**

| Need | Found | Action |
|---|---|---|
| Rust 1.100.1 (pinned) | not found | install rustup |
| Bun 1.4.2 (pinned) | 1.4.5 | install 1.4.2 alongside |
| Android platform 37.2 | 37.0 | install through the SDK manager |
| NDK | 27.1.12297006 | none expected |
| JDK 17 or newer | 17.0.11 | none expected |
| Android device | AVD `Pixel_10_Pro`; no phone connected | connect a phone with USB debugging |
| Disk space | 37 GB free on D:, 67 GB on C: | watch Rust build output size |

## Build order

1. Install the missing tools, check out the pinned Exact commit, and scaffold the game.
2. **Prove the pipeline first:** build the untouched starter to an APK and run it. Exact's docs do not present Windows as a main Android build host, so learn this before writing gameplay.
3. Core loop with plain shapes: Turret, firing, helicopters, Troopers, Landed, defeat, restart. Cover the rules with simulation tests.
4. Combo, skill shot, Waves, the bomber, and Crates.
5. Lightbox art, particles, and sky colours.
6. Sound and haptics.
7. Opening scene, HUD, pause, and best score.
8. Tune speed, balance, and frame rate on the phone.

Simulation tests worth writing: the fourth Landed on one side ends the Run, while three left plus three right does not; a parachute hit removes a Landed Trooper below; a miss resets Combo.

## Risks

- **Framework churn.** Daily changes can break the game. Stay on the pinned commit and upgrade on purpose.
- **Android builds from Windows.** Exact's scripts contain Windows handling for Android, but this was read, not run. WSL is the fallback; no distribution is installed.
- **Engine weight.** The engine is built mainly for 3D, so the APK is larger than a 2D game needs: 31.9 MB on 2026-12-25, of which 19.7 MB is the engine's libraries and 6.5 MB textures. The APK holds each texture once, as ASTC; the rare Vulkan phone that cannot read ASTC would draw no sprites.
- **Firing and Combo conflict.** Holding a finger fires continuously and any miss resets Combo, so aiming costs Combo. Prototype this at step 3. Fallbacks: a slower fire rate, or a miss costs one level.
- **No easy recovery.** The skill shot and the Last Stand are the only ways back; no bonus clears Landed. If Runs end too soon, slow the early Waves.
- **Best-score storage.** Contract's `persist` documents web, Apple, and Linux storage. Android was not named in the part that was read, so confirm it.
- **Name availability.** "Parashooter" was not checked in Google Play or against trademarks. Check before any public release.

## Deferred

No question was deferred. Two options were set aside for after v1:

- **Google Play release:** reopen once the game is fun on a phone and the name is checked.
- **Online leaderboard:** reopen if players ask for it. It needs a server or a custom Kotlin module.

## Open threads

None. The one discussion, on combining neon with paper, ended in Lightbox.
