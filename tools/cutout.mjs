// Cuts the Gemini-painted sprites in art/source/*.jpg out of their flat
// magenta (#FF00FF) background and writes game textures to art/textures/.
// Run: bun tools/cutout.mjs [name …]
// The gun becomes atlases of its body and a barrel turned right 0°, 3° … 81° about its
// trunnion; the printed numbers go into logic/src/lib.rs.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(resolve(root, '.exact/checkout/package.json'));
const { chromium } = require('playwright-core');
const out = resolve(root, 'art/textures');
mkdirSync(out, { recursive: true });
const only = process.argv.slice(2);

const browser = await chromium.launch();
const page = await browser.newPage();
await page.setContent('<body></body>');

// Helpers in the page: canvases, keying, trimming, resizing.
await page.evaluate(() => {
  const H = (window.H = {});
  H.load = async (url) => {
    const img = new Image();
    img.src = url;
    await img.decode();
    const c = document.createElement('canvas');
    c.width = img.naturalWidth;
    c.height = img.naturalHeight;
    c.getContext('2d').drawImage(img, 0, 0);
    return c;
  };
  H.make = (w, h) => {
    const c = document.createElement('canvas');
    c.width = w;
    c.height = h;
    return c;
  };
  // Key the flat background: how far a pixel leans magenta (red and blue over
  // green) says how much of it is background; edges are unmixed from it.
  H.key = (c, { k0 = 28, choke = 0.12, grey = false } = {}) => {
    const g = c.getContext('2d');
    const im = g.getImageData(0, 0, c.width, c.height);
    const d = im.data;
    const med = (ch) => {
      const v = [];
      for (let y = 0; y < 8; y++) for (let x = 0; x < c.width; x += 3) v.push(d[(y * c.width + x) * 4 + ch]);
      return v.sort((a, b) => a - b)[v.length >> 1];
    };
    const bg = [med(0), med(1), med(2)];
    const kbg = Math.min(bg[0], bg[2]) - bg[1];
    for (let i = 0; i < d.length; i += 4) {
      let r = d[i], gr = d[i + 1], b = d[i + 2];
      const k = Math.min(r, b) - gr;
      let a = Math.min(1, Math.max(0, 1 - (k - k0) / (kbg - k0)));
      a = Math.min(1, Math.max(0, (a - choke) / (1 - choke)));
      if (a < 0.03) { d[i + 3] = 0; continue; }
      if (a < 1) {
        r = (r - (1 - a) * bg[0]) / a;
        gr = (gr - (1 - a) * bg[1]) / a;
        b = (b - (1 - a) * bg[2]) / a;
        r = Math.max(0, Math.min(255, r));
        gr = Math.max(0, Math.min(255, gr));
        b = Math.max(0, Math.min(255, b));
        const s = Math.max(0, Math.min(r, b) - gr);
        r -= s; b -= s;
        if (grey) { const l = 0.3 * r + 0.59 * gr + 0.11 * b; r = gr = b = l; }
        d[i] = r; d[i + 1] = gr; d[i + 2] = b;
      }
      d[i + 3] = Math.round(a * 255);
    }
    g.putImageData(im, 0, 0);
    return c;
  };
  // The bounds of what is solid: rows and columns holding a few opaque pixels,
  // so stray specks of JPEG noise do not stretch the box.
  H.bbox = (c, alpha = 96) => {
    const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data;
    const rows = new Uint32Array(c.height), cols = new Uint32Array(c.width);
    for (let y = 0; y < c.height; y++) for (let x = 0; x < c.width; x++) {
      if (d[(y * c.width + x) * 4 + 3] > alpha) { rows[y]++; cols[x]++; }
    }
    const first = (v) => v.findIndex(n => n >= 4);
    const last = (v) => v.length - 1 - [...v].reverse().findIndex(n => n >= 4);
    const x0 = first(cols), x1 = last(cols) + 1, y0 = first(rows), y1 = last(rows) + 1;
    return { x0, y0, x1, y1, w: x1 - x0, h: y1 - y0 };
  };
  // A copy of a box, with a clear margin: the sampler wraps, so a sprite that
  // touched its edge would bleed a line onto the opposite side.
  H.crop = (c, b, pad = 2) => {
    const o = H.make(b.w + pad * 2, b.h + pad * 2);
    o.getContext('2d').drawImage(c, b.x0, b.y0, b.w, b.h, pad, pad, b.w, b.h);
    return o;
  };
  H.resize = (c, w, h) => {
    let cur = c;
    while (cur.width * 0.5 > w * 1.01 || cur.height * 0.5 > h * 1.01) {
      const n = H.make(Math.max(1, Math.ceil(cur.width / 2)), Math.max(1, Math.ceil(cur.height / 2)));
      const g = n.getContext('2d');
      g.imageSmoothingQuality = 'high';
      g.drawImage(cur, 0, 0, n.width, n.height);
      cur = n;
    }
    const o = H.make(Math.round(w), Math.round(h));
    const g = o.getContext('2d');
    g.imageSmoothingQuality = 'high';
    g.drawImage(cur, 0, 0, o.width, o.height);
    return o;
  };
  // An atlas of a picture turned -half … half steps (counter-clockwise) about its
  // middle, `cols` cells a row: the renderer never turns a sprite.
  H.turned = (c, scale, step, half, cols, cw, ch) => {
    const n = 2 * half + 1;
    const o = H.make(cols * cw, Math.ceil(n / cols) * ch);
    const g = o.getContext('2d');
    g.imageSmoothingQuality = 'high';
    for (let k = 0; k < n; k++) {
      g.save();
      g.translate((k % cols) * cw + cw / 2, Math.floor(k / cols) * ch + ch / 2);
      g.rotate(-(k - half) * step * Math.PI / 180);
      g.scale(scale, scale);
      g.drawImage(c, -c.width / 2, -c.height / 2);
      g.restore();
    }
    return o;
  };
  H.png = (c) => c.toDataURL('image/png');
  // Alpha-premultiplied scratch for rendering; returns the canvas's bounds.
});

const source = (name) => `data:image/jpeg;base64,${readFileSync(resolve(root, `art/source/${name}.jpg`)).toString('base64')}`;
// The bake block-compresses (BC7, ASTC) only a texture whose sides are whole
// 4×4 blocks; any other ships as RGBA8, four times the memory. An atlas grows
// clear texels right and below, so its cells stay put; a whole picture is
// stretched to the next block, by at most three texels.
const atlas = /^(gun|barrel|gun-glow|trooper-swing|rig-|bomb|quad)/;
const save = async (name, url) => {
  url = await page.evaluate(async ([url, pad]) => {
    const c = await H.load(url);
    const [w, h] = [Math.ceil(c.width / 4) * 4, Math.ceil(c.height / 4) * 4];
    if (w === c.width && h === c.height) return url;
    if (!pad) return H.png(H.resize(c, w, h));
    const o = H.make(w, h);
    o.getContext('2d').drawImage(c, 0, 0);
    return H.png(o);
  }, [url, atlas.test(name)]);
  writeFileSync(resolve(out, `${name}.png`), Buffer.from(url.split(',')[1], 'base64'));
};
const report = {};

// Each job returns the textures it makes, as [name, dataURL], and any numbers
// the game needs.
const jobs = {
  // Side views facing left, scaled to a width.
  heli: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const o = H.resize(H.crop(c, b), 768, Math.round(768 * b.h / b.w));
    return { tex: [['heli', H.png(o)]], meta: { bbox: b, size: [o.width, o.height] } };
  }, u),
  jet: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const o = H.resize(H.crop(c, b), 896, Math.round(896 * b.h / b.w));
    return { tex: [['jet', H.png(o)]], meta: { bbox: b, size: [o.width, o.height] } };
  }, u),
  // The bomb turned -4° … 4° by 1°, for its wobble.
  bomb: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const o = H.resize(H.crop(c, b), Math.round(320 * b.w / b.h), 320);
    return { tex: [['bomb', H.png(H.turned(o, 0.5, 1, 4, 9, 60, 168))]], meta: { bbox: b, size: [o.width, o.height] } };
  }, u),
  // Missiles and drones fly left, as the jet does; the quadcopter faces us.
  // Their sprites are cut to their box.
  ...Object.fromEntries([['cruise', 896], ['rocket', 896], ['shahed', 640]].map(([name, W]) => [name, (u) => page.evaluate(async ([u, name, W]) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const o = H.resize(H.crop(c, b), W, Math.round(W * b.h / b.w));
    return { tex: [[name, H.png(o)]], meta: { bbox: b, size: [o.width, o.height] } };
  }, [u, name, W])])),
  // The quadcopter, and a copy without the bomb it carries, for after the drop,
  // each turned -16° … 16° by 2°, for its lean.
  quad: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const W = 512, Hh = Math.round(W * b.h / b.w);
    const lean = () => H.png(H.turned(H.resize(H.crop(c, b), W, Hh), 160 / W, 2, 8, 6, 176, 116));
    const armed = lean();
    // The bomb and its rack, in the source's pixels.
    c.getContext('2d').clearRect(570, 465, 205, 78);
    return { tex: [['quad', armed], ['quad-empty', lean()]], meta: { bbox: b, size: [W, Hh] } };
  }, u),
  // The painted parachute, cut above its straps (the Trooper's figure carries
  // those). A neon rim traces the canopy's edge, and a torn copy has a star hole.
  chute: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const cut = 850;
    const t = H.make(b.w, cut - b.y0);
    t.getContext('2d').drawImage(c, b.x0, b.y0, b.w, cut - b.y0, 0, 0, b.w, cut - b.y0);
    const k = H.bbox(t);
    const o = H.resize(H.crop(t, k, 2), 640, Math.round(640 * (k.h + 4) / (k.w + 4)));
    const W = o.width, Hh = o.height;
    const holed = H.make(W, Hh);
    const hg = holed.getContext('2d');
    hg.drawImage(o, 0, 0);
    hg.globalCompositeOperation = 'destination-out';
    hg.beginPath();
    for (let i = 0; i < 10; i++) {
      const a = -Math.PI / 2 + i * Math.PI / 5, rad = i % 2 ? 0.045 * W : 0.1 * W;
      const x = W / 2 + Math.cos(a) * rad, y = 0.2 * Hh + Math.sin(a) * rad;
      if (i) hg.lineTo(x, y); else hg.moveTo(x, y);
    }
    hg.closePath();
    hg.fill();
    // Only the canopy glows: its solid interior, near where it is not solid.
    // Lines are too thin to be solid, so they stay plain.
    const disk = (r) => {
      const out = [];
      for (let dy = -r; dy <= r; dy++) for (let dx = -r; dx <= r; dx++) if (dx * dx + dy * dy <= r * r) out.push([dx, dy]);
      return out;
    };
    const rim = (src) => {
      const d = src.getContext('2d').getImageData(0, 0, W, Hh).data;
      const at = (x, y) => x >= 0 && y >= 0 && x < W && y < Hh && d[(y * W + x) * 4 + 3] >= 128;
      const inner = disk(4), near = disk(6);
      const solid = new Uint8Array(W * Hh);
      for (let y = 0; y < Hh; y++) for (let x = 0; x < W; x++) solid[y * W + x] = inner.every(([dx, dy]) => at(x + dx, y + dy)) ? 1 : 0;
      const out = H.make(W, Hh);
      const og = out.getContext('2d');
      const im = og.createImageData(W, Hh);
      const e = im.data;
      for (let y = 0; y < Hh; y++) for (let x = 0; x < W; x++) {
        if (!solid[y * W + x]) continue;
        if (near.some(([dx, dy]) => { const X = x + dx, Y = y + dy; return X < 0 || Y < 0 || X >= W || Y >= Hh || !solid[Y * W + X]; })) {
          const i = (y * W + x) * 4;
          e[i] = e[i + 1] = e[i + 2] = e[i + 3] = 255;
        }
      }
      og.putImageData(im, 0, 0);
      return out;
    };
    return {
      tex: [['chute', H.png(o)], ['chute-rim', H.png(rim(o))], ['chute-torn', H.png(holed)], ['chute-rim-torn', H.png(rim(holed))]],
      meta: { size: [W, Hh] },
    };
  }, u),
  // The ammo gauge's housing; the game lights cells in its dark window.
  'ammo-panel': (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const o = H.resize(H.crop(c, b), 640, Math.round(640 * b.h / b.w));
    return { tex: [['ammo-panel', H.png(o)]], meta: { bbox: b, size: [o.width, o.height] } };
  }, u),
  // Straps fade out at the top, where the picture cut them off.
  trooper: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const t = H.crop(c, b);
    const o = H.resize(t, Math.round(480 * t.width / t.height), 480);
    const g = o.getContext('2d');
    g.globalCompositeOperation = 'destination-out';
    const fade = g.createLinearGradient(0, 0, 0, 40);
    fade.addColorStop(0, 'rgba(0,0,0,1)');
    fade.addColorStop(1, 'rgba(0,0,0,0)');
    g.fillStyle = fade;
    g.fillRect(0, 0, o.width, 40);
    // The figure turned -36°, -34° … 36° (counter-clockwise) about where the
    // straps meet its top, that point at each cell's centre: the renderer
    // never turns a sprite, so the swing and the tumble pick a cell.
    const scale = 0.28, step = 2, n = 37, cols = 7, px = o.width / 2;
    const reach = Math.hypot(px, o.height);
    const cell = 2 * Math.ceil(reach * scale) + 4;
    const a = H.make(cols * cell, Math.ceil(n / cols) * cell);
    const ga = a.getContext('2d');
    ga.imageSmoothingQuality = 'high';
    for (let k = 0; k < n; k++) {
      ga.save();
      ga.translate((k % cols) * cell + cell / 2, Math.floor(k / cols) * cell + cell / 2);
      ga.rotate(-(k * step - 36) * Math.PI / 180);
      ga.scale(scale, scale);
      ga.drawImage(o, -px, 0);
      ga.restore();
    }
    return { tex: [['trooper-swing', H.png(a)]], meta: { size: [o.width, o.height], cell } };
  }, u),
  // The running Trooper's puppet. Each part is cut from its own region of the
  // sheet at one scale, then drawn turned 0°, 5° … 355° (counter-clockwise)
  // about its pivot into square cells at about the texels a unit it is drawn at, the pivot at each cell's centre: the
  // renderer never turns a sprite, so the game picks a cell instead.
  rig: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    // [x0, y0, x1, y1] on the sheet, and the pivot in texels at `cut` scale.
    const parts = {
      head: [[90, 50, 300, 290], [28, 78]], torso: [[322, 70, 610, 530], [58, 157]],
      arm: [[60, 300, 210, 570], [24, 18]], forearm: [[240, 440, 390, 780], [19, 16]],
      thigh: [[60, 610, 250, 990], [30, 22]], shin: [[390, 720, 600, 1120], [26, 14]],
      rifle: [[400, 520, 860, 710], [82, 48]],
    };
    // The forearm's top reaches into the torso's box; clear it first.
    const clear = { torso: [0, 440, 345, 530] };
    const cut = 0.4, cell = 0.27, step = 5, cols = 9, n = 360 / step;
    const tex = [], meta = {};
    for (const [name, [[x0, y0, x1, y1], [px, py]]] of Object.entries(parts)) {
      const r = H.make(x1 - x0, y1 - y0);
      r.getContext('2d').drawImage(c, x0, y0, x1 - x0, y1 - y0, 0, 0, x1 - x0, y1 - y0);
      if (clear[name]) {
        const [cx0, cy0, cx1, cy1] = clear[name];
        r.getContext('2d').clearRect(cx0 - x0, cy0 - y0, cx1 - cx0, cy1 - cy0);
      }
      const b = H.bbox(r);
      const t = H.resize(H.crop(r, b, 3), Math.round((b.w + 6) * cut), Math.round((b.h + 6) * cut));
      const reach = Math.max(...[[0, 0], [t.width, 0], [0, t.height], [t.width, t.height]]
        .map(([x, y]) => Math.hypot(x - px, y - py)));
      const size = 2 * Math.ceil(reach * cell) + 4;
      const o = H.make(cols * size, Math.ceil(n / cols) * size);
      const g = o.getContext('2d');
      g.imageSmoothingQuality = 'high';
      for (let k = 0; k < n; k++) {
        g.save();
        g.translate((k % cols) * size + size / 2, Math.floor(k / cols) * size + size / 2);
        g.rotate(-k * step * Math.PI / 180);
        g.scale(cell, cell);
        g.drawImage(t, -px, -py);
        g.restore();
      }
      tex.push([`rig-${name}`, H.png(o)]);
      meta[name] = { cell: size, atlas: [o.width, o.height] };
    }
    return { tex, meta };
  }, u),
  mountains: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    // Clear the straight foot's last rows: it must not bleed when sampled.
    const o = H.crop(c, b, 2);
    return { tex: [['mountains', H.png(o)]], meta: { size: [o.width, o.height] } };
  }, u),
  forest: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const o = H.crop(c, b, 2);
    return { tex: [['forest', H.png(o)]], meta: { size: [o.width, o.height] } };
  }, u),
  // The ground: squashed so its grass stands short, the soil carried on down
  // by a mirrored, darkening strip to run off the bottom of the screen.
  ground: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const squash = 0.6, extra = 220;
    const sh = Math.round(b.h * squash);
    const o = H.make(b.w, sh + extra);
    const g = o.getContext('2d');
    g.imageSmoothingQuality = 'high';
    g.drawImage(c, b.x0, b.y0, b.w, b.h, 0, 0, b.w, sh);
    // Soil first, so no row of the squash's soft edge or a seam is left clear.
    g.globalCompositeOperation = 'destination-over';
    g.fillStyle = '#3a281b';
    g.fillRect(0, sh - 12, b.w, extra + 12);
    g.globalCompositeOperation = 'source-over';
    const band = 70;
    for (let y = 0, flip = true; y < extra; y += band, flip = !flip) {
      const h = Math.min(band, extra - y);
      g.save();
      g.translate(0, sh + y + (flip ? h : 0));
      g.scale(1, flip ? -1 : 1);
      g.drawImage(o, 0, sh - h, b.w, h, 0, 0, b.w, h);
      g.restore();
    }
    const shade = g.createLinearGradient(0, sh, 0, sh + extra);
    shade.addColorStop(0, 'rgba(14,9,6,0)');
    shade.addColorStop(1, 'rgba(14,9,6,0.85)');
    g.fillStyle = shade;
    g.fillRect(0, sh, b.w, extra);
    return { tex: [['ground', H.png(o)]], meta: { size: [o.width, o.height], grassPx: Math.round(150 * squash) } };
  }, u),
  cloud: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u), { k0: 20, choke: 0.25, grey: true });
    const b = H.bbox(c, 48);
    const o = H.resize(H.crop(c, b, 4), 640, Math.round(640 * (b.h + 8) / (b.w + 8)));
    return { tex: [['cloud', H.png(o)]], meta: { size: [o.width, o.height] } };
  }, u),
  // The moon, round and clean-edged. The game lights it past 1.0, so bloom
  // gives it a smooth halo that a baked gradient would only band.
  moon: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const S = 256, disc = S - 8;
    const o = H.make(S, S);
    const g = o.getContext('2d');
    g.save();
    g.beginPath();
    g.arc(S / 2, S / 2, disc / 2 - 0.5, 0, Math.PI * 2);
    g.clip();
    g.imageSmoothingQuality = 'high';
    const m = H.resize(H.crop(c, b, 0), disc, disc);
    g.drawImage(m, S / 2 - disc / 2, S / 2 - disc / 2);
    g.restore();
    return { tex: [['moon', H.png(o)]], meta: {} };
  }, u),
  // The emplacement: the top of its pedestal plate is where the gun sits.
  mount: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const o = H.crop(c, b, 2);
    // The plate's top is the first opaque row near the middle.
    const d = o.getContext('2d').getImageData(0, 0, o.width, o.height).data;
    let top = 0;
    for (let y = 0; y < o.height; y++) if (d[(y * o.width + (o.width >> 1)) * 4 + 3] > 128) { top = y; break; }
    return { tex: [['mount', H.png(o)]], meta: { size: [o.width, o.height], plateTop: top } };
  }, u),
  // The gun, as atlas frames about its trunnion: the body without its barrels,
  // one barrel (the left; the game draws it twice) and that barrel's glow.
  // Split, each barrel can recoil on its own into the cradle.
  gun: (u) => page.evaluate(async (u) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const g = c.getContext('2d');
    const d = g.getImageData(0, 0, c.width, c.height).data;
    const a = (x, y) => d[(y * c.width + x) * 4 + 3];
    // The trunnion's hub: the wheel below the cradle. Going up from the
    // picture's bottom, its widest row (before the cradle's width) is its middle.
    let best = 0, py = 0, px = 0;
    for (let y = b.y1 - 1; y > b.y1 - 160; y--) {
      let x0 = c.width, x1 = 0;
      for (let x = 0; x < c.width; x++) if (a(x, y) > 128) { x0 = Math.min(x0, x); x1 = Math.max(x1, x); }
      const w = x1 - x0;
      if (w > 220) break;
      if (w > best) { best = w; py = y; px = (x0 + x1) / 2; }
    }
    const hubR = best / 2;
    // The barrels' axes: opaque runs on a row up the barrels.
    const row = b.y0 + Math.round((py - b.y0) * 0.45);
    const runs = [];
    for (let x = 0, s = -1; x <= c.width; x++) {
      const on = x < c.width && a(x, row) > 128;
      if (on && s < 0) s = x;
      if (!on && s >= 0) { if (x - s > 6) runs.push([s, x]); s = -1; }
    }
    const axes = runs.map(([s, e]) => (s + e) / 2);
    const tip = py - b.y0;
    // The opaque run through a column on a row.
    const run = (x, y) => {
      if (a(x, y) <= 128) return 0;
      let l = x, r = x;
      while (l > 0 && a(l - 1, y) > 128) l--;
      while (r < c.width - 1 && a(r + 1, y) > 128) r++;
      return r - l + 1;
    };
    // A barrel's widest row (its muzzle brake) sets the strip it is cut from;
    // where the run through its axis grows past that, the cradle begins.
    const ax = Math.round(axes[0]);
    let wide = 0, cut = row;
    for (let y = b.y0; y < row; y++) wide = Math.max(wide, run(ax, y));
    while (cut < py && run(ax, cut) <= wide + 4) cut++;
    const half = Math.ceil(wide / 2) + 3;
    const strip = (x) => [Math.floor(x - half), b.y0 - 4, half * 2 + 1, cut - b.y0 + 4];
    const body = H.make(c.width, c.height);
    {
      const bg = body.getContext('2d');
      bg.drawImage(c, 0, 0);
      for (const x of axes) bg.clearRect(...strip(x));
    }
    const barrel = H.make(c.width, c.height);
    barrel.getContext('2d').drawImage(c, ...strip(axes[0]), ...strip(axes[0]));
    const STEP = 3, FRAMES = 28;
    // Render every frame at scale s about a pivot, find the union of their bounds.
    const place = (ctx, s, ox, oy, deg, src) => {
      ctx.save();
      ctx.translate(ox, oy);
      ctx.rotate(deg * Math.PI / 180);
      ctx.scale(s, s);
      ctx.drawImage(src, -px, -py);
      ctx.restore();
    };
    // The glow runs down the barrel to just inside the cradle.
    const glow = H.make(c.width, c.height);
    {
      const gg = glow.getContext('2d');
      const top = b.y0 + tip * 0.12, len = cut - top + 10;
      gg.fillStyle = '#fff';
      gg.filter = 'blur(2px)';
      gg.fillRect(axes[0] - 5, top, 10, len);
      gg.filter = 'none';
      gg.fillRect(axes[0] - 2, top + tip * 0.02, 4, len - tip * 0.04);
    }
    const fit = (s, src = c) => {
      const R = Math.ceil(tip * s + 8), big = H.make(R * 2 + 200, R * 2 + 200);
      const bg = big.getContext('2d');
      let L = 0, Rr = 0, U = 0, D = 0;
      for (let i = 0; i < FRAMES; i++) {
        bg.clearRect(0, 0, big.width, big.height);
        place(bg, s, big.width / 2, big.height / 2, i * STEP, src);
        const bb = H.bbox(big, 40);
        L = Math.max(L, big.width / 2 - bb.x0); Rr = Math.max(Rr, bb.x1 - big.width / 2);
        U = Math.max(U, big.height / 2 - bb.y0); D = Math.max(D, bb.y1 - big.height / 2);
      }
      return { L: Math.ceil(L) + 3, R: Math.ceil(Rr) + 3, U: Math.ceil(U) + 3, D: Math.ceil(D) + 3 };
    };
    // The largest scale whose frames fit a 2048 px atlas of 5 × 6.
    let s = 0.42, ext = fit(s);
    while ((ext.L + ext.R) * 5 > 2048 || (ext.U + ext.D) * 6 > 2048) { s -= 0.01; ext = fit(s); }
    const COLS = 5, ROWS = 6;
    // Each atlas's frames are only as big as what they hold: the barrel's
    // sweep, not the body's. The glow is a blur, so half its texels do.
    const atlas = (src, k, e) => {
      const FW = e.L + e.R, FH = e.U + e.D;
      const o = H.make(FW * COLS, FH * ROWS);
      const og = o.getContext('2d');
      og.imageSmoothingQuality = 'high';
      for (let i = 0; i < FRAMES; i++) {
        place(og, k, (i % COLS) * FW + e.L, Math.floor(i / COLS) * FH + e.U, i * STEP, src);
      }
      return [o, { frame: [FW, FH], pivot: [e.L, e.U] }];
    };
    const be = fit(s, barrel);
    const ge = Object.fromEntries(Object.entries(be).map(([k, v]) => [k, Math.ceil(v / 2)]));
    const [gunA, gunM] = atlas(body, s, ext);
    const [barrelA, barrelM] = atlas(barrel, s, be);
    const [glowA, glowM] = atlas(glow, s / 2, ge);
    return {
      tex: [['gun', H.png(gunA)], ['barrel', H.png(barrelA)], ['gun-glow', H.png(glowA)]],
      meta: { scale: s, gun: gunM, barrel: barrelM, glow: glowM, cols: COLS, tipPx: tip * s, axesPx: axes.map(x => (x - px) * s), cutPx: (py - cut) * s, hubPx: hubR * s, bbox: b, src: { px, py, axes, cut, wide } },
    };
  }, u),
  // Icons, squared and centred.
  ...Object.fromEntries(['icon-shock', 'icon-slow', 'icon-triple', 'icon-rapid'].map(name => [name, (u) => page.evaluate(async ([u, name]) => {
    const c = H.key(await H.load(u));
    const b = H.bbox(c);
    const S = 192, fit = S - 8, k = Math.min(fit / b.w, fit / b.h);
    const o = H.make(S, S);
    const g = o.getContext('2d');
    g.imageSmoothingQuality = 'high';
    const m = H.resize(H.crop(c, b, 0), Math.round(b.w * k), Math.round(b.h * k));
    g.drawImage(m, (S - m.width) / 2, (S - m.height) / 2);
    return { tex: [[name, H.png(o)]], meta: {} };
  }, [u, name])])),
};

for (const [name, job] of Object.entries(jobs)) {
  if (only.length && !only.includes(name)) continue;
  const { tex, meta } = await job(source(name === 'forest' ? 'forest' : name));
  for (const [n, url] of tex) await save(n, url);
  report[name] = meta;
}
await browser.close();
console.log(JSON.stringify(report, null, 1));
