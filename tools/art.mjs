// Renders Parashooter's Lightbox art (cut paper at night) from SVG to PNG.
// Run: bun tools/art.mjs   → writes art/textures/*.png
// Paper pieces carry a baked soft shadow and grain; neon parts are white
// masks that the game tints with HDR colours so they bloom.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..');
const require = createRequire(resolve(root, '.exact/checkout/package.json'));
const { chromium } = require('playwright-core');
const out = resolve(root, 'art/textures');
mkdirSync(out, { recursive: true });

// Paper: grain, a lit top edge and a shadow cast down onto the layer behind.
const defs = (shadow = 10) => `
<defs>
  <filter color-interpolation-filters="sRGB" id="paper" x="-10%" y="-10%" width="120%" height="140%">
    <feTurbulence type="fractalNoise" baseFrequency="0.85" numOctaves="2" seed="4" result="noise"/>
    <feColorMatrix in="noise" type="matrix" values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 0.07 0" result="grain"/>
    <feComposite in="grain" in2="SourceGraphic" operator="in" result="grained"/>
    <feMerge result="sheet"><feMergeNode in="SourceGraphic"/><feMergeNode in="grained"/></feMerge>
    <feDropShadow in="sheet" dx="0" dy="${shadow * 0.6}" stdDeviation="${shadow}" flood-color="#050212" flood-opacity="0.6"/>
  </filter>
  <filter color-interpolation-filters="sRGB" id="flat" x="-10%" y="-10%" width="120%" height="140%">
    <feTurbulence type="fractalNoise" baseFrequency="0.85" numOctaves="2" seed="9" result="noise"/>
    <feColorMatrix in="noise" type="matrix" values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 0.06 0" result="grain"/>
    <feComposite in="grain" in2="SourceGraphic" operator="in" result="grained"/>
    <feMerge><feMergeNode in="SourceGraphic"/><feMergeNode in="grained"/></feMerge>
  </filter>
  <filter color-interpolation-filters="sRGB" id="soft"><feGaussianBlur stdDeviation="2"/></filter>
</defs>`;

const svg = (w, h, body, shadow) =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${defs(shadow)}${body}</svg>`;

// A ridge line through these peaks, closed to the bottom.
const ridge = (w, h, points) =>
  `M0 ${h} L${points.map(([x, y]) => `${x} ${y}`).join(' L')} L${w} ${h} Z`;

const CANOPY = 'M20 66 C20 22 60 6 100 6 C140 6 180 22 180 66 C164 56 150 56 140 66 C126 56 114 56 100 66 C86 56 74 56 60 66 C50 56 36 56 20 66 Z';
const GORES = 'M60 66 C60 30 80 8 100 6 C82 20 74 40 74 60 Z M140 66 C140 30 120 8 100 6 C118 20 126 40 126 60 Z';
const LINES = 'M24 64 L100 146 M176 64 L100 146 M62 66 L100 146 M138 66 L100 146';
const HOLE = 'M64 26 L78 18 L86 30 L100 22 L98 40 L108 50 L90 52 L82 62 L72 48 L58 46 L66 36 Z';

const art = {
  // Far range, lighter, with folded facets on the moonlit side.
  'mountains': svg(1536, 640, `
    <g filter="url(#paper)">
      <path fill="#2f2a72" d="${ridge(1536, 640, [[0, 330], [140, 210], [260, 300], [420, 120], [560, 280], [700, 200], [860, 330], [1010, 150], [1160, 290], [1300, 190], [1440, 300], [1536, 250]])}"/>
      <path fill="#3a3487" d="M420 120 L470 260 L380 330 L330 250 Z M1010 150 L1050 270 L960 330 L930 250 Z M140 210 L170 300 L90 330 Z M1300 190 L1330 300 L1240 320 Z"/>
    </g>`, 12),
  // Near hills with paper pines.
  'hills': svg(1536, 448, `
    <g filter="url(#paper)">
      <path fill="#221e58" d="M0 448 L0 200 C180 120 320 170 470 140 C640 100 760 190 930 150 C1110 110 1250 180 1400 130 C1470 110 1510 120 1536 130 L1536 448 Z"/>
      ${[[150, 150], [210, 162], [610, 128], [1180, 150], [1240, 140], [1290, 156]].map(([x, y]) =>
        `<path fill="#1a1748" d="M${x} ${y - 70} L${x + 26} ${y + 4} L${x - 26} ${y + 4} Z M${x} ${y - 40} L${x + 32} ${y + 20} L${x - 32} ${y + 20} Z"/>`).join('')}
    </g>`, 12),
  // The ground the Turret stands on: darkest, cut slightly unevenly.
  'ground': svg(1536, 420, `
    <g filter="url(#paper)">
      <path fill="#15123a" d="M0 420 L0 40 L180 34 L380 44 L560 36 L768 42 L980 34 L1180 44 L1360 36 L1536 42 L1536 420 Z"/>
      <path fill="#1c1848" d="M0 40 L180 34 L380 44 L560 36 L768 42 L980 34 L1180 44 L1360 36 L1536 42 L1536 54 L0 54 Z"/>
    </g>`, 8),
  'cloud': svg(512, 220, `
    <g filter="url(#paper)">
      <path fill="#2c2768" d="M40 170 C10 170 10 120 52 116 C50 70 110 56 140 84 C160 30 250 24 276 78 C310 40 390 52 392 104 C440 96 480 130 462 170 Z"/>
      <path fill="#36307c" d="M52 116 C50 70 110 56 140 84 C160 30 250 24 276 78 C310 40 390 52 392 104 C370 80 320 76 280 100 C250 56 180 56 150 104 C120 84 80 92 52 116 Z"/>
    </g>`, 10),
  'moon': svg(320, 320, `
    <circle cx="160" cy="160" r="120" fill="#f3e7c9" opacity="0.10" filter="url(#soft)"/>
    <g filter="url(#paper)">
      <circle cx="160" cy="150" r="84" fill="#efe3c4"/>
      <circle cx="132" cy="128" r="16" fill="#e2d4b0"/><circle cx="186" cy="176" r="11" fill="#e2d4b0"/><circle cx="176" cy="118" r="7" fill="#e2d4b0"/>
    </g>`, 8),
  // Volume within the paper: a lit top, a shaded belly.
  // A modern attack helicopter, facing left; the game flips it.
  'heli': svg(600, 340, `
    <defs>
      <linearGradient id="hull" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#6a62c8"/><stop offset="0.45" stop-color="#4a42a0"/><stop offset="1" stop-color="#2c2672"/></linearGradient>
      <linearGradient id="glass" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#3b78a8"/><stop offset="1" stop-color="#101a3c"/></linearGradient>
    </defs>
    <g filter="url(#paper)">
      <path fill="url(#hull)" d="M300 150 L556 136 L564 154 L300 188 Z"/>
      <path fill="#3d3690" d="M516 142 L546 80 L572 82 L566 152 Z"/>
      <path fill="#2c2672" d="M498 168 L562 158 L558 172 L498 178 Z"/>
      <path fill="url(#hull)" d="M40 200 C40 180 58 164 96 152 L150 130 C182 110 230 98 280 98 L360 100 C400 102 420 120 420 150 L420 196 C420 214 400 226 360 228 L110 230 C70 230 40 222 40 200 Z"/>
      <path fill="#3d3690" d="M232 100 C242 78 270 70 300 70 L380 72 C402 74 412 88 410 104 L240 106 Z"/>
      <rect x="400" y="82" width="22" height="16" rx="3" fill="#1d1950"/>
      <rect x="292" y="52" width="16" height="22" fill="#231e5c"/>
      <ellipse cx="300" cy="54" rx="28" ry="7" fill="#2a2468"/>
      <path fill="url(#glass)" d="M70 174 C82 152 108 140 140 136 L150 174 Z"/>
      <path fill="url(#glass)" d="M156 132 C170 114 196 104 224 104 L234 150 L158 160 Z"/>
      <path fill="none" stroke="#9fe9ff" stroke-width="3" stroke-linecap="round" opacity="0.75" d="M90 164 C102 154 116 148 130 146 M172 136 C184 124 198 118 212 116"/>
      <path fill="none" stroke="#2a2468" stroke-width="4" d="M150 136 L152 176 M156 132 L158 160"/>
      <path fill="none" stroke="#3a3388" stroke-width="2" d="M252 112 L252 222 M334 104 L334 226 M110 200 L400 200"/>
      ${[[270, 118], [270, 212], [350, 118], [350, 212], [120, 212]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="2.5" fill="#7a72d8"/>`).join('')}
      <path fill="#2c2672" d="M244 186 L352 188 L344 204 L240 202 Z"/>
      <rect x="252" y="204" width="80" height="24" rx="12" fill="#3d3690"/>
      <circle cx="262" cy="216" r="9" fill="#1d1950"/>
      ${[0, 1, 2].map(i => `<circle cx="${262 + (i - 1) * 5}" cy="${212 + (i % 2) * 7}" r="2" fill="#4a42a0"/>`).join('')}
      <path fill="#231e5c" d="M72 214 L54 226 L16 228 L16 234 L58 236 L84 226 Z"/>
      <circle cx="80" cy="222" r="13" fill="#2c2672"/>
      <path fill="none" stroke="#231e5c" stroke-width="7" stroke-linecap="round" d="M124 228 L118 260 M300 228 L308 260 M540 160 L544 176"/>
      <circle cx="118" cy="266" r="14" fill="#1d1950"/><circle cx="118" cy="266" r="5" fill="#4a42a0"/>
      <circle cx="308" cy="266" r="14" fill="#1d1950"/><circle cx="308" cy="266" r="5" fill="#4a42a0"/>
      <circle cx="544" cy="180" r="7" fill="#1d1950"/>
      <circle cx="568" cy="86" r="4" fill="#ff5d73"/>
    </g>`, 8),
  // The rotor's blur disc and a blade; the game squeezes it to spin.
  'rotor': svg(700, 60, `
    <ellipse cx="350" cy="30" rx="340" ry="7" fill="#cfc8ff" opacity="0.22"/>
    <rect x="12" y="26" width="676" height="8" rx="4" fill="#bdb5f2" filter="url(#flat)"/>`, 4),
  'tail-rotor': svg(120, 120, `
    <circle cx="60" cy="60" r="54" fill="#cfc8ff" opacity="0.16"/>
    <rect x="56" y="8" width="8" height="104" rx="4" fill="#bdb5f2"/>
    <circle cx="60" cy="60" r="7" fill="#2a2468"/>`, 4),
  'trooper': svg(72, 112, `
    <g filter="url(#paper)">
      <circle cx="36" cy="26" r="12" fill="#5249ac"/>
      <path fill="#5249ac" d="M22 40 L50 40 L54 76 L46 100 L38 100 L36 80 L34 100 L26 100 L18 76 Z"/>
      <path fill="none" stroke="#5249ac" stroke-width="7" stroke-linecap="round" d="M24 44 L14 18 M48 44 L58 18"/>
    </g>`, 6),
  // Canopy in pale paper with gores and lines; the rim is a separate neon mask.
  'chute': svg(200, 150, `
    <g filter="url(#paper)">
      <path fill="none" stroke="#8f88c9" stroke-width="2" d="${LINES}"/>
      <path fill="#c9c1f2" d="${CANOPY}"/>
      <path fill="#b2a9e6" d="${GORES}"/>
    </g>`, 6),
  'chute-rim': svg(200, 150, `
    <path fill="none" stroke="#ffffff" stroke-width="5" stroke-linejoin="round" d="${CANOPY}"/>`),
  // Shot through: a ragged hole and a hanging flap.
  'chute-torn': svg(200, 150, `
    <defs><mask id="hole"><rect width="200" height="150" fill="#fff"/><path fill="#000" d="${HOLE}"/></mask></defs>
    <g filter="url(#paper)">
      <path fill="none" stroke="#8f88c9" stroke-width="2" d="${LINES}"/>
      <g mask="url(#hole)">
        <path fill="#c9c1f2" d="${CANOPY}"/>
        <path fill="#b2a9e6" d="${GORES}"/>
      </g>
      <path fill="#a69de0" d="M78 60 L90 54 L94 84 L86 80 Z"/>
      <path fill="none" stroke="#a69de0" stroke-width="2" d="M120 30 L132 46 L128 58 M150 36 L156 50"/>
    </g>`, 6),
  'chute-rim-torn': svg(200, 150, `
    <defs><mask id="hole"><rect width="200" height="150" fill="#fff"/><path fill="#000" stroke="#000" stroke-width="10" d="${HOLE}"/></mask></defs>
    <path mask="url(#hole)" fill="none" stroke="#ffffff" stroke-width="5" stroke-linejoin="round" d="${CANOPY}"/>
    <path fill="none" stroke="#ffffff" stroke-width="3" stroke-linejoin="round" d="${HOLE}"/>`),
  // A modern swing-wing bomber, facing left; the game flips it.
  'bomber': svg(760, 260, `
    <defs>
      <linearGradient id="hull" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#6058bb"/><stop offset="0.5" stop-color="#3c3590"/><stop offset="1" stop-color="#262070"/></linearGradient>
      <linearGradient id="glass" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#3b78a8"/><stop offset="1" stop-color="#101a3c"/></linearGradient>
    </defs>
    <g filter="url(#paper)">
      <path fill="#2a2470" d="M400 150 L540 158 L610 214 L574 218 L470 170 Z"/>
      <path fill="#3c3590" d="M602 106 L664 26 L704 26 L694 114 Z"/>
      <path fill="#4a42a6" d="M624 104 L670 40 L688 40 L652 104 Z"/>
      <path fill="url(#hull)" d="M18 140 C40 120 90 110 150 108 L600 104 C642 104 682 112 702 120 L724 136 C692 150 642 156 600 156 L150 160 C90 160 40 152 18 140 Z"/>
      <path fill="#2e2878" d="M18 140 C40 120 70 113 100 111 L100 157 C60 155 34 149 18 140 Z"/>
      <path fill="url(#glass)" d="M116 110 C130 96 158 90 188 90 L204 108 Z"/>
      <path fill="none" stroke="#9fe9ff" stroke-width="3" stroke-linecap="round" opacity="0.75" d="M134 104 C146 98 160 95 174 95"/>
      <path fill="#2a2470" d="M622 122 L724 100 L734 112 L652 134 Z"/>
      <path fill="#332d82" d="M300 130 L470 138 L594 208 L546 214 L380 156 L300 150 Z"/>
      <rect x="402" y="150" width="120" height="30" rx="15" fill="#2e2878"/>
      <rect x="362" y="160" width="132" height="36" rx="18" fill="#3c3590"/>
      <ellipse cx="368" cy="178" rx="8" ry="16" fill="#151238"/>
      <rect x="488" y="164" width="16" height="28" rx="4" fill="#1d1950"/>
      <path fill="none" stroke="#2c2672" stroke-width="2" d="M240 108 L240 158 M440 106 L440 132 M150 132 L600 128"/>
      <rect x="250" y="150" width="100" height="9" rx="3" fill="#231e5c"/>
      ${[[200, 124], [300, 122], [520, 120]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="2.5" fill="#7a72d8"/>`).join('')}
    </g>`, 8),
  // The gun's mount: a steel pedestal in a sandbagged pit.
  'mount': svg(600, 350, `
    <defs><linearGradient id="steel" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#3c3590"/><stop offset="0.45" stop-color="#5a52b8"/><stop offset="1" stop-color="#2c2672"/></linearGradient></defs>
    <g filter="url(#paper)">
      ${[0, 1, 2].flatMap(row => [0, 1, 2].map(i => {
        const y = 300 - row * 38, x = 20 + i * 52 + (row % 2) * 24;
        return `<rect x="${x}" y="${y}" width="56" height="40" rx="18" fill="${row % 2 ? '#2f2a72' : '#3a3486'}"/><rect x="${560 - x}" y="${y}" width="56" height="40" rx="18" fill="${row % 2 ? '#2f2a72' : '#3a3486'}"/>`;
      })).join('')}
      <path fill="url(#steel)" d="M206 350 L234 128 L366 128 L394 350 Z"/>
      <path fill="#2c2672" d="M226 200 L374 200 L378 220 L222 220 Z"/>
      <rect x="196" y="110" width="208" height="24" rx="6" fill="#4b44a4"/>
      <rect x="196" y="110" width="208" height="6" rx="3" fill="#6a62c8"/>
      ${[0, 1, 2, 3, 4, 5].map(i => `<circle cx="${214 + i * 34}" cy="126" r="3" fill="#2a2468"/>`).join('')}
      ${[0, 1, 2, 3].map(i => `<circle cx="${250 + i * 33}" cy="240" r="3" fill="#2a2468"/>`).join('')}
    </g>`, 10),
  // Twin barrels pointing up, pivoting at the trunnion (anchor 0.5, 0.16).
  'gun': svg(250, 500, `
    <defs>
      <linearGradient id="tube" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#3a3388"/><stop offset="0.4" stop-color="#7068d0"/><stop offset="1" stop-color="#2c2672"/></linearGradient>
      <linearGradient id="armor" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#352f86"/><stop offset="0.5" stop-color="#5149ac"/><stop offset="1" stop-color="#2a2470"/></linearGradient>
    </defs>
    <g filter="url(#paper)">
      ${[98, 152].map(x => `
        <rect x="${x - 8}" y="30" width="16" height="300" fill="url(#tube)"/>
        <rect x="${x - 13}" y="200" width="26" height="140" rx="5" fill="url(#tube)"/>
        ${[214, 236, 258, 280].map(y => `<rect x="${x - 13}" y="${y}" width="26" height="4" fill="#2a2470"/>`).join('')}
        <rect x="${x - 12}" y="10" width="24" height="40" rx="4" fill="url(#tube)"/>
        ${[18, 28, 38].map(y => `<rect x="${x - 12}" y="${y}" width="24" height="4" fill="#1d1950"/>`).join('')}`).join('')}
      <rect x="66" y="300" width="118" height="130" rx="16" fill="url(#armor)"/>
      <rect x="182" y="330" width="56" height="74" rx="8" fill="#2c2672"/>
      <rect x="188" y="338" width="44" height="6" fill="#4b44a4"/>
      <path fill="url(#armor)" d="M26 450 L48 350 L202 350 L224 450 Z"/>
      <path fill="#6a62c8" d="M48 350 L202 350 L198 360 L52 360 Z"/>
      ${[0, 1, 2, 3, 4].map(i => `<circle cx="${62 + i * 32}" cy="436" r="3" fill="#2a2468"/>`).join('')}
      <rect x="92" y="372" width="66" height="10" rx="4" fill="#151238"/>
      <circle cx="125" cy="420" r="22" fill="#3c3590"/><circle cx="125" cy="420" r="9" fill="#231e5c"/>
    </g>`, 8),
  // The armoured ring in front of the gun's pivot.
  'ring': svg(330, 150, `
    <defs><linearGradient id="steel" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#5a52b8"/><stop offset="1" stop-color="#2c2672"/></linearGradient></defs>
    <g filter="url(#paper)">
      <path fill="url(#steel)" d="M20 146 C20 76 82 28 165 28 C248 28 310 76 310 146 Z"/>
      <path fill="none" stroke="#7a72d8" stroke-width="4" opacity="0.6" d="M44 120 C56 76 104 48 165 48"/>
      ${[0, 1, 2, 3, 4, 5, 6].map(i => { const a = Math.PI * (0.1 + i * 0.133); return `<circle cx="${165 - Math.cos(a) * 118}" cy="${142 - Math.sin(a) * 100}" r="3.5" fill="#231e5c"/>`; }).join('')}
    </g>`, 6),
  // A soft white dot, tinted by Combo and the shot's flash.
  'muzzle': svg(64, 64, `
    <defs><radialGradient id="dot"><stop offset="0" stop-color="#fff"/><stop offset="0.4" stop-color="#fff" stop-opacity="0.7"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient></defs>
    <circle cx="32" cy="32" r="32" fill="url(#dot)"/>`),
  'crate': svg(110, 110, `
    <g filter="url(#paper)">
      <rect x="12" y="10" width="86" height="86" rx="8" fill="#2d2870"/>
      <rect x="20" y="18" width="70" height="70" rx="6" fill="#221e58"/>
    </g>`, 6),
  // Neon symbols: white masks tinted by the game.
  'icon-slow': svg(96, 96, `<path fill="none" stroke="#fff" stroke-width="7" stroke-linejoin="round" d="M26 16 L70 16 L48 48 L70 80 L26 80 L48 48 Z"/>`),
  'icon-triple': svg(96, 96, `<path fill="none" stroke="#fff" stroke-width="7" stroke-linecap="round" d="M48 80 L48 18 M48 80 L22 26 M48 80 L74 26"/>`),
  'icon-shock': svg(96, 96, `<g fill="none" stroke="#fff" stroke-width="6"><circle cx="48" cy="48" r="12"/><circle cx="48" cy="48" r="26"/><circle cx="48" cy="48" r="40" opacity="0.6"/></g>`),
};

const browser = await chromium.launch();
const page = await browser.newPage();
for (const [name, source] of Object.entries(art)) {
  const [, w, h] = source.match(/width="(\d+)" height="(\d+)"/);
  await page.setViewportSize({ width: +w, height: +h });
  await page.setContent(`<html><body style="margin:0;background:transparent">${source}</body></html>`);
  await page.screenshot({ path: resolve(out, `${name}.png`), omitBackground: true, clip: { x: 0, y: 0, width: +w, height: +h } });
}
await browser.close();
console.log(`${Object.keys(art).length} textures in ${out}`);
