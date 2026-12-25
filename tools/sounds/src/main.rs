//! Renders the game's synthesized sounds to art/audio/*.wav with the engine's own
//! synthesizer. They ship as samples because the engine drops a synth's PCM once
//! no voice plays it and renders it again on the next start, on the frame thread:
//! a 2-second engine loop costs milliseconds, a visible hitch in the browser.
//! Run: cargo run --release --manifest-path tools/sounds/Cargo.toml
use exact_game::audio::Synth;
use std::path::Path;

const RATE: u32 = 24_000;

fn main() {
    let sounds: [(&str, Synth); 11] = [
            // Each barrel's report: a dull thump, low-passed so a long burst does not tire.
            (
                "shot",
                Synth::noise()
                    .lowpass_hz(650.)
                    .decay(0.09)
                    .seconds(0.12)
                    .gain(0.6)
                    .layer(Synth::sine(140.).slide(-190.).decay(0.09).seconds(0.11).gain(0.5)),
            ),
            // The rotor's beat: one slap per blade pass, a sub thud under it, a
            // little rush and the engine's growl, kept low so it does not tire.
            (
                "rotor",
                Synth::saw(9.5)
                    .highpass_hz(60.)
                    .lowpass_hz(450.)
                    .sustain(1.)
                    .seconds(2.)
                    .gain(0.6)
                    .layer(Synth::square(19.).lowpass_hz(200.).sustain(1.).seconds(2.).gain(0.15))
                    .layer(Synth::noise().lowpass_hz(400.).sustain(1.).seconds(2.).gain(0.025))
                    .layer(Synth::saw(380.).lowpass_hz(700.).sustain(1.).seconds(2.).gain(0.01))
                    .looped(),
            ),
            (
                "jet",
                Synth::noise()
                    .lowpass_hz(1600.)
                    .sustain(1.)
                    .seconds(2.)
                    .gain(0.35)
                    .layer(Synth::saw(160.).lowpass_hz(500.).sustain(1.).seconds(2.).gain(0.05))
                    .looped(),
            ),
            // The Shahed's two-stroke: a coarse low buzz, two saws beating a little apart.
            (
                "moped",
                Synth::saw(92.)
                    .lowpass_hz(900.)
                    .sustain(1.)
                    .seconds(2.)
                    .gain(0.22)
                    .layer(Synth::saw(95.5).lowpass_hz(900.).sustain(1.).seconds(2.).gain(0.18))
                    .layer(Synth::square(46.).lowpass_hz(250.).sustain(1.).seconds(2.).gain(0.08))
                    .looped(),
            ),
            // A quadcopter's four small props: a thin, high whine.
            (
                "whine",
                Synth::saw(212.)
                    .highpass_hz(150.)
                    .lowpass_hz(1800.)
                    .sustain(1.)
                    .seconds(2.)
                    .gain(0.06)
                    .layer(Synth::saw(217.).highpass_hz(150.).lowpass_hz(1800.).sustain(1.).seconds(2.).gain(0.05))
                    .layer(Synth::noise().highpass_hz(900.).lowpass_hz(1600.).sustain(1.).seconds(2.).gain(0.02))
                    .looped(),
            ),
            // A canopy ripping: a buzzing low saw, high-passed to its edges, rising.
            (
                "tear",
                Synth::saw(38.)
                    .slide(14.)
                    .highpass_hz(1800.)
                    .lowpass_hz(7000.)
                    .attack(0.01)
                    .decay(0.24)
                    .seconds(0.26)
                    .gain(0.5)
                    .layer(Synth::noise().highpass_hz(3500.).decay(0.08).seconds(0.1).gain(0.15)),
            ),
            // A helmet struck: two off-ratio tones and a tick, for a short metal ring.
            (
                "hit",
                Synth::square(620.)
                    .lowpass_hz(2400.)
                    .decay(0.06)
                    .seconds(0.08)
                    .gain(0.22)
                    .layer(Synth::triangle(1430.).decay(0.14).seconds(0.16).gain(0.25))
                    .layer(Synth::noise().highpass_hz(3000.).decay(0.02).seconds(0.03).gain(0.3)),
            ),
            // A radio chirp: a squelch and a trill inside the radio's band.
            (
                "pickup",
                Synth::square(1150.)
                    .vibrato_hz(16.)
                    .vibrato_depth(4.)
                    .highpass_hz(700.)
                    .lowpass_hz(3000.)
                    .sustain(1.)
                    .seconds(0.24)
                    .gain(0.16)
                    .layer(Synth::noise().highpass_hz(1800.).lowpass_hz(4500.).decay(0.05).seconds(0.06).gain(0.18)),
            ),
            // The radio keyed off: a falling beep, then the hiss of an open channel.
            (
                "bonus-off",
                Synth::square(900.)
                    .slide(-30.)
                    .highpass_hz(600.)
                    .lowpass_hz(2600.)
                    .sustain(1.)
                    .release(0.04)
                    .seconds(0.16)
                    .gain(0.14)
                    .layer(
                        Synth::noise()
                            .highpass_hz(1500.)
                            .lowpass_hz(5000.)
                            .attack(0.12)
                            .decay(0.14)
                            .seconds(0.26)
                            .gain(0.14),
                    ),
            ),
            // A Shahed going into its dive: the engine screams, falling.
            (
                "dive",
                Synth::saw(560.)
                    .slide(-170.)
                    .lowpass_hz(2200.)
                    .attack(0.05)
                    .sustain(1.)
                    .release(0.3)
                    .seconds(1.6)
                    .gain(0.2)
                    .layer(Synth::saw(571.).slide(-176.).lowpass_hz(2200.).attack(0.05).sustain(1.).release(0.3).seconds(1.6).gain(0.16)),
            ),
            // The storm's alarm: a falling klaxon.
            (
                "alarm",
                Synth::square(520.)
                    .slide(-260.)
                    .lowpass_hz(1500.)
                    .vibrato_hz(9.)
                    .vibrato_depth(24.)
                    .sustain(1.)
                    .release(0.12)
                    .seconds(0.7)
                    .gain(0.24)
                    .layer(Synth::saw(130.).lowpass_hz(500.).sustain(1.).release(0.12).seconds(0.7).gain(0.16)),
            ),
    ];
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../art/audio");
    for (name, synth) in &sounds {
        let pcm = exact_game_audio::render(synth, RATE);
        let peak = pcm.iter().fold(0f32, |m, x| m.max(x.abs()));
        assert!(peak <= 1.0, "{name} peaks at {peak}: it would clip");
        let bytes = write(&out.join(format!("{name}.wav")), &pcm, RATE);
        println!("{name}: peak {peak:.2}, {bytes} bytes");
    }
    for (name, pcm) in music() {
        let bytes = write(&out.join(format!("{name}.wav")), &pcm, MUSIC_RATE);
        println!("{name}: {bytes} bytes");
    }
}

/// A mono 16-bit WAV; returns its size.
fn write(path: &Path, pcm: &[f32], rate: u32) -> usize {
    let mut wav = Vec::with_capacity(44 + pcm.len() * 2);
    let data = (pcm.len() * 2) as u32;
    for chunk in [&b"RIFF"[..], &(36 + data).to_le_bytes(), b"WAVEfmt ", &16u32.to_le_bytes()] {
        wav.extend_from_slice(chunk);
    }
    // PCM, mono, 16-bit.
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data.to_le_bytes());
    for x in pcm {
        wav.extend_from_slice(&((x * 32767.0).round() as i16).to_le_bytes());
    }
    std::fs::write(path, &wav).unwrap();
    wav.len()
}

const MUSIC_RATE: u32 = 16_000;
/// Four bars of four beats at 120 a minute.
const BEAT_S: f32 = 0.5;
const BEATS: usize = 16;

/// The night pulse: four loops of one length that play together, each a layer
/// the game fades in as Combo grows. A minor, a bar each of Am F C G.
fn music() -> [(&'static str, Vec<f32>); 4] {
    // Each bar's root (MIDI) and triad.
    let bars = [(33, [57, 60, 64]), (29, [57, 60, 65]), (36, [55, 60, 64]), (31, [55, 59, 62])];
    let hz = |note: i32| 440.0 * 2f32.powf((note - 69) as f32 / 12.0);

    let mut pulse = Loop::new();
    let mut arp = Loop::new();
    let mut pad = Loop::new();
    let mut lead = Loop::new();
    for (bar, (root, triad)) in bars.into_iter().enumerate() {
        let start = bar as f32 * 4.0;
        for eighth in 0..8 {
            let at = start + eighth as f32 * 0.5;
            let accent = if eighth % 2 == 0 { 0.5 } else { 0.32 };
            pulse.add(at, Synth::saw(hz(root)).lowpass_hz(320.).decay(0.2).seconds(0.24).gain(accent));
        }
        for beat in 0..4 {
            let at = start + beat as f32;
            pulse.add(at, Synth::sine(95.).slide(-420.).decay(0.14).seconds(0.12).gain(0.7));
            arp.add(at + 0.5, Synth::noise().highpass_hz(5000.).decay(0.04).seconds(0.05).gain(0.14));
            if beat % 2 == 1 {
                lead.add(at, Synth::noise().highpass_hz(1100.).lowpass_hz(4500.).decay(0.12).seconds(0.14).gain(0.35));
            }
        }
        for step in 0..16 {
            let note = triad[[0, 1, 2, 1][step % 4]] + if step % 8 >= 4 { 12 } else { 0 };
            arp.add(start + step as f32 * 0.25, Synth::triangle(hz(note)).decay(0.13).seconds(0.16).gain(0.3));
        }
        for note in triad {
            for detune in [0.997, 1.003] {
                pad.add(
                    start,
                    Synth::saw(hz(note) * detune).lowpass_hz(1000.).attack(0.35).sustain(1.).release(0.4).seconds(2.2).gain(0.12),
                );
            }
        }
    }
    // The tune, in beats: when, for how long, and the note.
    let tune = [
        (0.0, 1.5, 76), (1.5, 0.5, 74), (2.0, 2.0, 72), (4.0, 1.5, 72), (5.5, 0.5, 74), (6.0, 2.0, 69),
        (8.0, 1.5, 67), (9.5, 0.5, 72), (10.0, 2.0, 76), (12.0, 1.5, 74), (13.5, 0.5, 72), (14.0, 2.0, 71),
    ];
    for (at, beats, note) in tune {
        lead.add(
            at,
            Synth::square(hz(note))
                .lowpass_hz(1900.)
                .vibrato_hz(5.)
                .vibrato_depth(3.)
                .attack(0.02)
                .sustain(0.8)
                .release(0.12)
                .seconds(beats * BEAT_S)
                .gain(0.16),
        );
    }
    [("music-pulse", pulse.levelled()), ("music-arp", arp.levelled()), ("music-pad", pad.levelled()), ("music-lead", lead.levelled())]
}

/// A loop's samples; a note past its end rings on over its start.
struct Loop(Vec<f32>);
impl Loop {
    fn new() -> Self {
        Self(vec![0.0; (BEATS as f32 * BEAT_S * MUSIC_RATE as f32) as usize])
    }
    fn add(&mut self, beat: f32, synth: Synth) {
        let from = (beat * BEAT_S * MUSIC_RATE as f32) as usize;
        let len = self.0.len();
        for (i, x) in exact_game_audio::render(&synth, MUSIC_RATE).into_iter().enumerate() {
            self.0[(from + i) % len] += x;
        }
    }
    /// At half of full scale, so the four together never clip.
    fn levelled(self) -> Vec<f32> {
        let peak = self.0.iter().fold(0f32, |m, x| m.max(x.abs()));
        self.0.into_iter().map(|x| x * 0.5 / peak).collect()
    }
}
