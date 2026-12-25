// Renders Parashooter's hand-built art from SVG to PNG: the sky, stars, sun,
// rotor, crate, flash and gauge. The rest is painted: tools/cutout.mjs.
// Run: bun tools/art.mjs [name …]   → writes art/textures/*.png (all, or those named)
// Scenery is painted in daylight colours; the game tints it for the time of day.
// Neon parts are white masks that the game tints with HDR colours so they bloom.
import { mkdirSync, rmSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..');
const require = createRequire(resolve(root, '.exact/checkout/package.json'));
const { chromium } = require('playwright-core');
const out = resolve(root, 'art/textures');
mkdirSync(out, { recursive: true });
for (const gone of ['bomber', 'tail-rotor', 'hills', 'ring']) {
  const file = resolve(out, `${gone}.png`);
  if (existsSync(file)) rmSync(file);
}

// Seeded, so every run draws the same art.
const random = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const range = (n) => [...Array(n).keys()];
const f1 = (n) => n.toFixed(1);

// A solid body: darker toward its silhouette's edge, lit edges from the upper
// left, and fine surface grain. `soft` is the rounding's reach in pixels.
const solid = (id, soft, depth = 5, grain = 0.12, seed = 3) => `
  <filter id="${id}" color-interpolation-filters="sRGB" x="-2%" y="-2%" width="104%" height="104%">
    <feGaussianBlur in="SourceAlpha" stdDeviation="${soft}" result="b"/>
    <feColorMatrix in="b" type="matrix" values="0 0 0 0.5 0.5  0 0 0 0.5 0.5  0 0 0 0.5 0.5  0 0 0 0 1" result="round"/>
    <feBlend in="SourceGraphic" in2="round" mode="multiply" result="body"/>
    <feSpecularLighting in="b" surfaceScale="${depth}" specularConstant="0.85" specularExponent="24" lighting-color="#ffffff" result="spec">
      <feDistantLight azimuth="225" elevation="42"/>
    </feSpecularLighting>
    <feComposite in="body" in2="spec" operator="arithmetic" k2="1" k3="0.55" result="lit"/>
    <feTurbulence type="fractalNoise" baseFrequency="0.8" numOctaves="2" seed="${seed}" result="n"/>
    <feColorMatrix in="n" type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 ${grain} 0" result="specks"/>
    <feMerge result="all"><feMergeNode in="lit"/><feMergeNode in="specks"/></feMerge>
    <feComposite in="all" in2="SourceAlpha" operator="in"/>
  </filter>`;

const defs = `
<defs>
  ${solid('solid', 3)}
  ${solid('chrome', 2.5, 4, 0.04)}
  <filter color-interpolation-filters="sRGB" id="canvas" x="-2%" y="-2%" width="104%" height="104%">
    <feTurbulence type="fractalNoise" baseFrequency="1.4 0.5" numOctaves="2" seed="8" result="weave"/>
    <feColorMatrix in="weave" type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 0.22 0" result="specks"/>
    <feGaussianBlur in="SourceAlpha" stdDeviation="5" result="b"/>
    <feColorMatrix in="b" type="matrix" values="0 0 0 0.45 0.55  0 0 0 0.45 0.55  0 0 0 0.45 0.55  0 0 0 0 1" result="round"/>
    <feBlend in="SourceGraphic" in2="round" mode="multiply" result="body"/>
    <feMerge result="all"><feMergeNode in="body"/><feMergeNode in="specks"/></feMerge>
    <feComposite in="all" in2="SourceAlpha" operator="in"/>
  </filter>
  <filter color-interpolation-filters="sRGB" id="blur4" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="4"/></filter>
  <radialGradient id="rivet" cx="0.35" cy="0.3" r="0.8"><stop offset="0" stop-color="#ffffff" stop-opacity="0.9"/><stop offset="0.45" stop-color="#9a9a90" stop-opacity="0.6"/><stop offset="1" stop-color="#000" stop-opacity="0.55"/></radialGradient>
</defs>`;

const svg = (w, h, body) =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${defs}${body}</svg>`;

const rivets = (points, r = 2) => points.map(([x, y]) => `<circle cx="${f1(x)}" cy="${f1(y)}" r="${r}" fill="url(#rivet)"/>`).join('');
// A panel seam: a dark groove with a lit lower lip.
const seam = (d, w = 1.4) =>
  `<path fill="none" stroke="#000" stroke-opacity="0.45" stroke-width="${w}" d="${d}"/><path fill="none" stroke="#fff" stroke-opacity="0.18" stroke-width="${w * 0.8}" transform="translate(0.8 1)" d="${d}"/>`;

const inline = (path, type) => `data:${type};base64,${readFileSync(resolve(root, path)).toString('base64')}`;

const art = {
  // The score popups' glyphs, + then 0 … 9: white, one a cell, tinted by the game.
  'digits': svg(44 * 11, 60, `
    <defs><style>@font-face { font-family: Chakra; src: url(${inline('assets/fonts/ChakraPetch-Bold.ttf', 'font/ttf')}); }</style></defs>
    ${range(11).map((i) => `<text x="${44 * i + 22}" y="47" text-anchor="middle" font-family="Chakra" font-size="52" fill="#fff" stroke="#05101c" stroke-width="6" paint-order="stroke">${i ? i - 1 : '+'}</text>`).join('')}`),
  // The armoured helicopter: the painted one in dark steel.
  'heli-armoured': (() => {
    const [w, h] = [readFileSync(resolve(out, 'heli.png')).readUInt32BE(16), readFileSync(resolve(out, 'heli.png')).readUInt32BE(20)];
    return svg(w, h, `<image href="${inline('art/textures/heli.png', 'image/png')}" width="${w}" height="${h}" style="filter: grayscale(1) brightness(0.62) contrast(1.35) sepia(0.35) hue-rotate(-38deg) saturate(2.2)"/>`);
  })(),
  // A downed helicopter, charred, facing left: nose down 0°, 6° … 48°, three
  // square cells a row.
  'heli-wreck': svg(332 * 3, 332 * 3, range(9).map((i) => `
    <image href="${inline('art/textures/heli.png', 'image/png')}" x="${332 * (i % 3) + 6}" y="${332 * Math.floor(i / 3) + 102}" width="320" height="127" style="filter: grayscale(0.75) brightness(0.8) contrast(1.15)" transform="rotate(${-6 * i} ${332 * (i % 3) + 166} ${332 * Math.floor(i / 3) + 166})"/>`).join('')),
  // A diving Shahed, facing left: nose down 23°, 47° and 70°, one a square cell.
  'shahed-dive': svg(336 * 3, 336, range(3).map((i) => `
    <image href="${inline('art/textures/shahed.png', 'image/png')}" x="${336 * i + 8}" y="89" width="320" height="158" transform="rotate(${-[23, 47, 70][i]} ${336 * i + 168} 168)"/>`).join('')),
  // The horizon glow, a white ramp the game tints with the time of day. Its
  // foot, behind the ground, stays clear: the sampler wraps it onto the top.
  'sky': svg(64, 512, `
    <defs><linearGradient id="ramp" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="0.5" stop-color="#fff" stop-opacity="0.22"/>
      <stop offset="0.85" stop-color="#fff" stop-opacity="0.75"/><stop offset="1" stop-color="#fff" stop-opacity="1"/></linearGradient></defs>
    <rect width="64" height="508" fill="url(#ramp)"/>`),
  'stars': svg(768, 1152, (() => {
    const rnd = random(21);
    return range(460).map(() => {
      const x = rnd() * 768, y = rnd() * 1152 * Math.sqrt(rnd()), r = 0.35 + rnd() ** 5 * 1.3, o = 0.25 + rnd() * 0.75;
      const glow = r > 1.3 ? `<circle cx="${f1(x)}" cy="${f1(y)}" r="${r * 3}" fill="#cfe0ff" opacity="${o * 0.12}"/>` : '';
      return `${glow}<circle cx="${f1(x)}" cy="${f1(y)}" r="${r.toFixed(2)}" fill="#fff" opacity="${o.toFixed(2)}"/>`;
    }).join('');
  })()),
  // Two more clouds, pieced from the painted one: a long bank and a small heap.
  // Its foot is at 0.88 of its height; the pieces share that line.
  ...Object.fromEntries(Object.entries({
    'cloud-bank': [860, 220, [[20, 0.62, 0.5, 1], [420, 0.66, 0.58, -1], [190, 0.78, 0.74, 1]]],
    'cloud-heap': [400, 220, [[12, 0.42, 0.5, -1], [110, 0.42, 0.62, 1], [40, 0.46, 0.76, -1]]],
  }).map(([name, [w, h, pieces]]) => [name, svg(w, h, pieces.map(([x, sx, sy, flip]) => `
    <image href="${inline('art/textures/cloud.png', 'image/png')}" width="640" height="260" transform="translate(${flip < 0 ? x + 640 * sx : x} ${f1(h - 30 - 230 * sy)}) scale(${sx * flip} ${sy})"/>`).join(''))])),
  // One rotor's blur disc and blade; the game squeezes it to spin.
  'rotor': svg(700, 40, `
    <defs><linearGradient id="blade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8a8d86"/><stop offset="0.45" stop-color="#3a3c37"/><stop offset="1" stop-color="#151613"/></linearGradient></defs>
    <ellipse cx="350" cy="20" rx="344" ry="8" fill="#d4d8d0" opacity="0.18"/>
    <g filter="url(#solid)">
      <path fill="url(#blade)" d="M8 18 L340 16 L360 16 L692 18 L692 23 L360 24 L340 24 L8 23 Z"/>
      <rect x="332" y="11" width="36" height="18" rx="5" fill="#4a4c46"/>
    </g>`),
  // A soft white dot, tinted by Combo, the shot's flash and the afterburner.
  'muzzle': svg(64, 64, `
    <defs><radialGradient id="dot"><stop offset="0" stop-color="#fff"/><stop offset="0.4" stop-color="#fff" stop-opacity="0.7"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient></defs>
    <circle cx="32" cy="32" r="32" fill="url(#dot)"/>`),
  // A dark green steel supply crate with a latch.
  'crate': svg(110, 110, `
    <defs><linearGradient id="box" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#4e5a44"/><stop offset="1" stop-color="#262d22"/></linearGradient></defs>
    <g filter="url(#solid)">
      <rect x="8" y="8" width="94" height="94" rx="4" fill="url(#box)"/>
      <rect x="20" y="20" width="70" height="70" rx="3" fill="#2a3226"/>
    </g>
    ${seam('M8 30 L102 30 M55 30 L55 102')}
    ${rivets([[14, 14], [96, 14], [14, 96], [96, 96], [14, 55], [96, 55]], 2.4)}
    <rect x="48" y="12" width="14" height="14" rx="2" fill="#8a8f86" filter="url(#chrome)"/>`),
  // A white bar the game tints and scales.
  'bar': svg(32, 128, `<rect width="32" height="128" fill="#fff"/>`),
};

const only = process.argv.slice(2);
const browser = await chromium.launch();
const page = await browser.newPage();
const names = Object.keys(art).filter(n => !only.length || only.includes(n));
for (const name of names) {
  const source = art[name];
  const [, w, h] = source.match(/width="(\d+)" height="(\d+)"/);
  await page.setViewportSize({ width: +w, height: +h });
  await page.setContent(`<html><body style="margin:0;background:transparent">${source}</body></html>`);
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: resolve(out, `${name}.png`), omitBackground: true, clip: { x: 0, y: 0, width: +w, height: +h } });
}

// Flipbooks for the particles, read left to right then top to bottom, computed a
// pixel at a time: billowing noise in a swelling ball, lit from the upper left.
// `heat` is how much of it burns, from its birth to its end.
const flipbooks = {
  // An explosion: a fireball that rolls up into smoke. Two, so a pair side by
  // side do not look stamped.
  'blast-0': { seed: 11, cell: 160, cols: 6, rows: 5, heat: 1 },
  'blast-1': { seed: 47, cell: 160, cols: 6, rows: 5, heat: 1 },
  // A puff of pale smoke that thins away; the game tints it.
  'puff': { seed: 83, cell: 96, cols: 4, rows: 4, heat: 0 },
};
const drawn = Object.keys(flipbooks).filter(n => !only.length || only.includes(n));
for (const name of drawn) {
  const url = await page.evaluate(({ seed, cell, cols, rows, heat }) => {
    const hash = (x, y, z) => {
      let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(z, 1440662683) ^ Math.imul(seed, 1274126177);
      h = Math.imul(h ^ (h >>> 13), 1274126177);
      return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
    };
    const mix = (a, b, t) => a + (b - a) * t;
    const step = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
    const noise = (x, y, z) => {
      const [i, j, k] = [x, y, z].map(Math.floor);
      const [u, v, w] = [x - i, y - j, z - k].map(t => t * t * (3 - 2 * t));
      const row = (b, c) => mix(hash(i, j + b, k + c), hash(i + 1, j + b, k + c), u);
      return mix(mix(row(0, 0), row(1, 0), v), mix(row(0, 1), row(1, 1), v), w);
    };
    // Rounded lumps with creases between them, as billowing smoke has.
    const billow = (x, y, z) => {
      let sum = 0, gain = 0.55, f = 1;
      for (let o = 0; o < 4; o++, gain *= 0.5, f *= 2.1) {
        // Each octave is turned, or the noise's square grid shows through.
        const [s, k] = [Math.sin(o * 1.1 + 0.6), Math.cos(o * 1.1 + 0.6)];
        sum += gain * (1 - Math.abs(2 * noise((x * k - y * s) * f, (x * s + y * k) * f, z * f + o * 9) - 1));
      }
      return sum;
    };
    const c = document.createElement('canvas');
    c.width = cell * cols;
    c.height = cell * rows;
    const g = c.getContext('2d');
    const n = cols * rows;
    for (let f = 0; f < n; f++) {
      const t = f / (n - 1), im = g.createImageData(cell, cell);
      const swell = 1 - (1 - t) ** 3;
      const radius = heat ? mix(0.42, 0.8, swell) : mix(0.62, 0.85, t);
      // How thick the smoke is here: its height toward us, 0 at its edge.
      const thick = (x, y) => {
        const lumps = billow(x * 2.2 + 20, y * 2.2 + 20 + t * 0.9, t * 1.3 + 5);
        return radius * (0.6 + 0.6 * lumps) - Math.hypot(x, y * 1.05);
      };
      for (let py = 0; py < cell; py++) for (let px = 0; px < cell; px++) {
        const x = (px + 0.5) / cell * 2 - 1, y = (py + 0.5) / cell * 2 - 1;
        const d = thick(x, y);
        // Clear at the cell's border, so no frame bleeds into its neighbour.
        const inside = 1 - step(0.86, 0.97, Math.max(Math.abs(x), Math.abs(y)));
        const fade = heat ? 1 - step(0.5, 1, t) : 1 - step(0.15, 1, t);
        const wisps = billow(x * 3.5 + 40, y * 3.5 + 40, t * 2 + 30);
        const alpha = step(0, heat ? 0.16 : 0.4, d - (1 - fade) * 0.75 * (1 - wisps)) * inside * mix(0.35, 1, fade) * (t === 1 ? 0 : 1);
        const e = 0.03;
        const light = Math.min(1, Math.max(0, 0.5 + 1.1 * ((thick(x + e, y) - thick(x - e, y)) + (thick(x, y + e) - thick(x, y - e))) / (4 * e) * 0.5));
        const smoke = heat ? mix(26, 104, light) : mix(120, 245, light);
        // Fire shows in the thick middle, and dies from the outside in.
        const burn = heat * step(0, 0.6, d * 0.9 + 0.9 * (wisps - 0.6) + 0.62 - 1.55 * t);
        const flame = [255, mix(70, 235, step(0.35, 1, burn)), mix(12, 150, step(0.7, 1, burn))];
        const k = (py * cell + px) * 4;
        for (let i = 0; i < 3; i++) im.data[k + i] = mix(smoke * (heat ? [1, 0.94, 0.9][i] : 1), flame[i], burn);
        im.data[k + 3] = 255 * alpha;
      }
      g.putImageData(im, (f % cols) * cell, Math.floor(f / cols) * cell);
    }
    return c.toDataURL('image/png');
  }, flipbooks[name]);
  writeFileSync(resolve(out, `${name}.png`), Buffer.from(url.split(',')[1], 'base64'));
}
// Soft white light and vapour, tinted by the game. The game lights them past 1.0,
// which would show an 8-bit ramp's steps, so each pixel is dithered.
const veils = {
  // The sun: a small disc in a glare that falls away without an edge, a wide
  // horizontal streak and four short rays.
  'sun': [320, 320, (x, y) => {
    const r = Math.hypot(x, y);
    const ray = (along, across, reach) => 0.7 * Math.exp(-((across / 0.009) ** 2)) * Math.max(0, 1 - Math.abs(along) / reach) ** 2;
    const [p, q] = [(x + y) * Math.SQRT1_2, (x - y) * Math.SQRT1_2];
    const glare = step(0.125, 0.09, r) + 0.5 * Math.exp(-r * 11) + 0.3 * Math.exp(-r * 4.5);
    return glare * step(1, 0.35, r) + ray(x, y, 0.95) + ray(y, x, 0.3) + ray(p, q, 0.22) + ray(q, p, 0.22);
  }],
  // A round glow with no core: the sky about a low sun, light thrown on the grass.
  'halo': [128, 128, (x, y) => Math.exp(-5 * (x * x + y * y)) * step(1, 0.4, Math.hypot(x, y))],
  // Mist lying in the valley: drawn-out wisps, clear along its top and foot.
  'mist': [1024, 160, (x, y) => 0.8 * step(-0.95, 0.3, y) * step(0.95, 0.1, y) * (0.35 + 0.65 * step(0.2, 0.85, wisps(x * 4 + 9, y * 1.6 + 5)))],
};
const veiled = Object.keys(veils).filter(n => !only.length || only.includes(n));
for (const name of veiled) {
  const [w, h, alpha] = veils[name];
  const url = await page.evaluate(({ w, h, alpha }) => {
    const hash = (x, y) => {
      let k = Math.imul(x, 374761393) ^ Math.imul(y, 668265263);
      k = Math.imul(k ^ (k >>> 13), 1274126177);
      return ((k ^ (k >>> 16)) >>> 0) / 4294967296;
    };
    const mix = (a, b, t) => a + (b - a) * t;
    const step = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
    const noise = (x, y) => {
      const [i, j] = [Math.floor(x), Math.floor(y)];
      const [u, v] = [x - i, y - j].map(t => t * t * (3 - 2 * t));
      return mix(mix(hash(i, j), hash(i + 1, j), u), mix(hash(i, j + 1), hash(i + 1, j + 1), u), v);
    };
    const wisps = (x, y) => [0, 1, 2, 3].reduce((sum, o) => sum + noise(x * 2 ** o + o * 17, y * 2 ** o + o * 31) * 0.53 / 2 ** o, 0);
    const at = eval(`(${alpha})`);
    const c = document.createElement('canvas');
    c.width = w;
    c.height = h;
    const g = c.getContext('2d'), im = g.createImageData(w, h);
    for (let py = 0; py < h; py++) for (let px = 0; px < w; px++) {
      const a = Math.min(1, at((px + 0.5) / w * 2 - 1, (py + 0.5) / h * 2 - 1));
      im.data.set([255, 255, 255, a <= 0.001 ? 0 : a * 255 + hash(px + 7, py + 3) - 0.5], (py * w + px) * 4);
    }
    g.putImageData(im, 0, 0);
    return c.toDataURL('image/png');
  }, { w, h, alpha: String(alpha) });
  writeFileSync(resolve(out, `${name}.png`), Buffer.from(url.split(',')[1], 'base64'));
}
await browser.close();
console.log(`${names.length + drawn.length + veiled.length} textures in ${out}`);
