// Renders Parashooter's hand-built art from SVG to PNG: the sky, stars, sun,
// parachutes, rotor, crate, flash and gauge. The rest is painted: tools/cutout.mjs.
// Run: bun tools/art.mjs [name …]   → writes art/textures/*.png (all, or those named)
// Scenery is painted in daylight colours; the game tints it for the time of day.
// Neon parts are white masks that the game tints with HDR colours so they bloom.
import { mkdirSync, rmSync, existsSync } from 'node:fs';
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

const CANOPY = 'M14 70 C14 24 56 6 100 6 C144 6 186 24 186 70 C170 62 156 62 142 70 C128 62 114 62 100 70 C86 62 72 62 58 70 C44 62 30 62 14 70 Z';
const LINES = 'M14 68 L100 146 M36 64 L100 146 M58 70 L100 146 M79 64 L100 146 M100 70 L100 146 M121 64 L100 146 M142 70 L100 146 M164 64 L100 146 M186 68 L100 146';
const HOLE = 'M64 26 L78 18 L86 30 L100 22 L98 40 L108 50 L90 52 L82 62 L72 48 L58 46 L66 36 Z';
// The canopy's gores: seams from the apex to the rim, each panel puffed out.
const SEAMS = [14, 36, 58, 79, 100, 121, 142, 164, 186];
const canopy = (hole) => `
  <defs>
    <radialGradient id="silk" cx="0.42" cy="0.12" r="0.95"><stop offset="0" stop-color="#b4ba8c"/><stop offset="0.55" stop-color="#7f875d"/><stop offset="1" stop-color="#4a5034"/></radialGradient>
    <clipPath id="dome"><path d="${CANOPY}"/></clipPath>
    ${hole ? `<mask id="hole"><rect width="200" height="150" fill="#fff"/><path fill="#000" d="${HOLE}"/></mask>` : ''}
  </defs>
  <path fill="none" stroke="#2e3224" stroke-width="1.1" opacity="0.85" d="${LINES}"/>
  <g ${hole ? 'mask="url(#hole)"' : ''}>
    <g filter="url(#canvas)">
      <path fill="url(#silk)" d="${CANOPY}"/>
      <g clip-path="url(#dome)">
        ${SEAMS.slice(0, -1).map((x, i) => {
          const m = (x + SEAMS[i + 1]) / 2, bend = (m - 100) * 0.5;
          return `<path fill="none" stroke="#e6ecc6" stroke-opacity="0.22" stroke-width="8" filter="url(#blur4)" d="M${100 + bend * 0.1} 10 C${100 + bend} 14 ${m} 34 ${m} 66"/>`;
        }).join('')}
        ${SEAMS.map(x => {
          const bend = (x - 100) * 0.62;
          return `<path fill="none" stroke="#2f3521" stroke-opacity="0.7" stroke-width="1.6" d="M100 6 C${100 + bend} 8 ${x} 30 ${x} 72"/>`;
        }).join('')}
        <path fill="none" stroke="#3a4029" stroke-width="5" opacity="0.6" d="M14 70 C30 62 44 62 58 70 C72 62 86 62 100 70 C114 62 128 62 142 70 C156 62 170 62 186 70"/>
        <path fill="none" stroke="#2a2f1e" stroke-width="2" opacity="0.4" d="M30 36 C60 30 80 40 96 34 M110 26 C130 34 150 28 170 40"/>
        <ellipse cx="100" cy="9" rx="9" ry="4" fill="#3d4330"/>
      </g>
    </g>
  </g>
  ${hole ? `
    <path fill="none" stroke="#24281a" stroke-width="2.4" d="${HOLE}"/>
    <path fill="none" stroke="#c9cfa8" stroke-width="1" opacity="0.6" d="M66 36 L62 40 M78 18 L76 12 M98 40 L104 42 M82 62 L80 68 M72 48 L68 54"/>
    <path fill="#6b7350" filter="url(#canvas)" d="M78 58 L90 52 L95 90 L86 84 Z"/>
    <path fill="#565d3f" d="M120 30 L131 45 L128 57 L122 44 Z"/>` : ''}`;

const art = {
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
  // A lens-flared sun: a hot core, a wide horizontal streak, four short rays.
  'sun': svg(320, 320, `
    <defs>
      <radialGradient id="corona"><stop offset="0" stop-color="#fff"/><stop offset="0.1" stop-color="#fff"/>
        <stop offset="0.16" stop-color="#fff" stop-opacity="0.5"/><stop offset="0.45" stop-color="#fff" stop-opacity="0.1"/>
        <stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>
      <radialGradient id="streak"><stop offset="0" stop-color="#fff" stop-opacity="0.9"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>
    </defs>
    <circle cx="160" cy="160" r="160" fill="url(#corona)"/>
    <ellipse cx="160" cy="160" rx="158" ry="3.5" fill="url(#streak)"/>
    <ellipse cx="160" cy="160" rx="2.5" ry="46" fill="url(#streak)"/>
    <ellipse cx="160" cy="160" rx="2" ry="34" fill="url(#streak)" transform="rotate(45 160 160)"/>
    <ellipse cx="160" cy="160" rx="2" ry="34" fill="url(#streak)" transform="rotate(-45 160 160)"/>
    <circle cx="160" cy="160" r="15" fill="#fff"/>`),
  // One rotor's blur disc and blade; the game squeezes it to spin.
  'rotor': svg(700, 40, `
    <defs><linearGradient id="blade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8a8d86"/><stop offset="0.45" stop-color="#3a3c37"/><stop offset="1" stop-color="#151613"/></linearGradient></defs>
    <ellipse cx="350" cy="20" rx="344" ry="8" fill="#d4d8d0" opacity="0.18"/>
    <g filter="url(#solid)">
      <path fill="url(#blade)" d="M8 18 L340 16 L360 16 L692 18 L692 23 L360 24 L340 24 L8 23 Z"/>
      <rect x="332" y="11" width="36" height="18" rx="5" fill="#4a4c46"/>
    </g>`),
  'chute': svg(200, 150, canopy(false)),
  'chute-rim': svg(200, 150, `
    <path fill="none" stroke="#ffffff" stroke-width="5" stroke-linejoin="round" d="${CANOPY}"/>`),
  // Shot through: a ragged hole and a hanging flap.
  'chute-torn': svg(200, 150, canopy(true)),
  'chute-rim-torn': svg(200, 150, `
    <defs><mask id="hole"><rect width="200" height="150" fill="#fff"/><path fill="#000" stroke="#000" stroke-width="10" d="${HOLE}"/></mask></defs>
    <path mask="url(#hole)" fill="none" stroke="#ffffff" stroke-width="5" stroke-linejoin="round" d="${CANOPY}"/>
    <path fill="none" stroke="#ffffff" stroke-width="3" stroke-linejoin="round" d="${HOLE}"/>`),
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
  // The ammo gauge beside the Turret: a white bar the game tints and scales,
  // under a brushed-steel frame of ten cells.
  'bar': svg(32, 128, `<rect width="32" height="128" fill="#fff"/>`),
  'gauge': svg(48, 200, `
    <defs><linearGradient id="steelv" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#5a6068"/><stop offset="0.35" stop-color="#e4e8ec"/><stop offset="0.6" stop-color="#8a9098"/><stop offset="1" stop-color="#3a3f46"/></linearGradient></defs>
    <g filter="url(#chrome)">
      <path fill="url(#steelv)" fill-rule="evenodd" d="M0 8 Q0 0 8 0 L40 0 Q48 0 48 8 L48 192 Q48 200 40 200 L8 200 Q0 200 0 192 Z M8 8 L40 8 L40 192 L8 192 Z"/>
      ${range(9).map(i => `<rect x="8" y="${f1(8 + (i + 1) * 18.4 - 1.5)}" width="32" height="3" fill="#6a7078"/>`).join('')}
    </g>`),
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
  await page.screenshot({ path: resolve(out, `${name}.png`), omitBackground: true, clip: { x: 0, y: 0, width: +w, height: +h } });
}
await browser.close();
console.log(`${names.length} textures in ${out}`);
