//! Renders the game's synthesized sounds to art/audio/*.wav with the engine's own
//! synthesizer. They ship as samples because the engine drops a synth's PCM once
//! no voice plays it and renders it again on the next start, on the frame thread:
//! a 2-second engine loop costs milliseconds, a visible hitch in the browser.
//! Run: cargo run --release --manifest-path tools/sounds/Cargo.toml
use exact_game::audio::Synth;
use std::path::Path;

const RATE: u32 = 24_000;

fn main() {
    let sounds: [(&str, Synth); 9] = [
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
    ];
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../art/audio");
    for (name, synth) in &sounds {
        let pcm = exact_game_audio::render(synth, RATE);
        let peak = pcm.iter().fold(0f32, |m, x| m.max(x.abs()));
        assert!(peak <= 1.0, "{name} peaks at {peak}: it would clip");
        let mut wav = Vec::with_capacity(44 + pcm.len() * 2);
        let data = (pcm.len() * 2) as u32;
        for chunk in [&b"RIFF"[..], &(36 + data).to_le_bytes(), b"WAVEfmt ", &16u32.to_le_bytes()] {
            wav.extend_from_slice(chunk);
        }
        // PCM, mono, 16-bit.
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&RATE.to_le_bytes());
        wav.extend_from_slice(&(RATE * 2).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data.to_le_bytes());
        for x in &pcm {
            wav.extend_from_slice(&((x * 32767.0).round() as i16).to_le_bytes());
        }
        std::fs::write(out.join(format!("{name}.wav")), &wav).unwrap();
        println!("{name}: peak {peak:.2}, {} bytes", wav.len());
    }
}
