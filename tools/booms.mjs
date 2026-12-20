// Renders the explosion sounds to art/audio/*.wav. They ship as samples because
// the engine drops a synth's PCM once it has played and renders it again on the
// next start, on the frame thread: milliseconds of stall for sounds this long.
// Run: bun tools/booms.mjs
import { writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const out = resolve(dirname(fileURLToPath(import.meta.url)), '../art/audio');
const RATE = 24000;
// The layers peak past full scale; the game plays them back this much louder.
const HEADROOM = 2;

// Each layer: lowpassed noise or a sine, fading linearly to silence over `decay`.
const sounds = {
  // The Turret's end: a long low roar, a crack on top and a sub thump.
  blast: [
    { lowpass: 500, decay: 2.2, seconds: 2.4, gain: 1.0 },
    { lowpass: 4000, decay: 0.4, seconds: 0.5, gain: 0.5 },
    { hz: 70, slide: -16, decay: 1.5, seconds: 1.6, gain: 1.0 },
  ],
  // Anything else blown up: the blast, shorter.
  boom: [
    { lowpass: 600, decay: 0.9, seconds: 1.0, gain: 0.9 },
    { lowpass: 3500, decay: 0.2, seconds: 0.25, gain: 0.4 },
    { hz: 80, slide: -20, decay: 0.6, seconds: 0.7, gain: 0.8 },
  ],
};

function render(layers) {
  const pcm = new Float64Array(Math.ceil(Math.max(...layers.map((l) => l.seconds)) * RATE));
  for (const { hz, slide = 0, lowpass, decay, seconds, gain } of layers) {
    const alpha = lowpass ? 1 - Math.exp((-2 * Math.PI * lowpass) / RATE) : 1;
    let low = 0;
    let phase = 0;
    let noise = 0x12345678;
    for (let i = 0; i < Math.ceil(seconds * RATE); i++) {
      const t = i / RATE;
      let x;
      if (hz) {
        x = Math.sin(2 * Math.PI * phase);
        phase = (phase + (hz * 2 ** ((slide * t) / 12)) / RATE) % 1;
      } else {
        noise ^= noise << 13;
        noise ^= noise >>> 17;
        noise ^= noise << 5;
        x = (noise >>> 8) / 8388608 - 1;
      }
      low += alpha * (x - low);
      pcm[i] += low * Math.max(0, 1 - t / decay) * gain;
    }
  }
  return pcm;
}

for (const [name, layers] of Object.entries(sounds)) {
  const pcm = render(layers).map((x) => x / HEADROOM);
  const peak = pcm.reduce((m, x) => Math.max(m, Math.abs(x)), 0);
  const wav = Buffer.alloc(44 + pcm.length * 2);
  wav.write('RIFF', 0);
  wav.writeUInt32LE(wav.length - 8, 4);
  wav.write('WAVEfmt ', 8);
  wav.writeUInt32LE(16, 16);
  wav.writeUInt16LE(1, 20); // PCM
  wav.writeUInt16LE(1, 22); // mono
  wav.writeUInt32LE(RATE, 24);
  wav.writeUInt32LE(RATE * 2, 28);
  wav.writeUInt16LE(2, 32);
  wav.writeUInt16LE(16, 34);
  wav.write('data', 36);
  wav.writeUInt32LE(pcm.length * 2, 40);
  pcm.forEach((x, i) => wav.writeInt16LE(Math.round(Math.max(-1, Math.min(1, x)) * 32767), 44 + i * 2));
  writeFileSync(resolve(out, `${name}.wav`), wav);
  console.log(name, `peak ${peak.toFixed(2)}`, `${wav.length} bytes`);
}
