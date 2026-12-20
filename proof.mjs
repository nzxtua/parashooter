#!/usr/bin/env bun
// Eight operations, each answers a different question:
// tree: find UI controls and named world entities.
// screenshot: inspect pixels, or capture a complete world save.
// tap: press a visible control through real hit testing.
// type: hold/release physical keys (world().hold is this operation).
// state: inspect components, pending assets, held input and busy reasons.
// layout: see world/placed boxes, camera visibility and line-of-sight picks.
// logs: read gameplay events and refusals, including reload/carry failures.
// clock: advance deterministic ticks; settle reports what keeps moving.
// The proof ends with the look: the world drawn offscreen (look(), and at each
// session's close), its tells (a near-black or clipped frame, particles that
// cover nothing, a shadowed sun with no caster) failing the look result, and a
// picture to open once before reporting, which the tells cannot replace.
import {resolve} from 'node:path';
import {readFileSync} from 'node:fs';
import { proof, axNames, completedWorldFrame, worldPixels } from "./.exact/checkout/game/proof.mjs";

// How a fresh session reaches the running world: change it with the title screen.
const play = async session => {
  await session.tap('play');
  return session.world('world');
};

if (import.meta.main) await proof(import.meta, async ({open, check, out, host, pin, pinSave, look, say}) => {
  if (process.argv.includes('--screenshot-only')) {
    check('screenshot uses web', host === 'web');
    const shot = await open();
    await play(shot);
    await shot.screenshot(resolve(out, 'game.png'));
    await shot.close();
    return;
  }

  // Engine facts: they hold for any game, so keep them as they are.
  const first = await open();
  const world = await play(first);
  pin(0, await world.snapshot());
  await world.run(500);
  // The GPU-less Linux host draws no world; every other host's renderer must report
  // itself ready and its canvas, outside the HUD, must not be one cleared colour.
  let shown;
  if (host !== 'linux') {
    const shot = await first.screenshot(resolve(out, 'game.png'));
    shown = worldPixels(readFileSync(resolve(out, 'game.png')), shot, await first.layout(), await first.tree());
    const frame = completedWorldFrame(shown, (await first.state()).world?.[0]);
    if (frame.fallback) say('NOTE the HUD covers the whole canvas: the frame fact rests on ready and the first-draw report');
    check('the GPU host presents a completed frame of the world', frame.ok, frame);
  }
  await world.save(resolve(out, 'checkpoint.world'));
  const checkpoint = await world.snapshot();
  await world.run(500);
  const continued = await world.snapshot();
  await world.save(resolve(out, 'continued.world'));
  pinSave('continuation', resolve(out, 'continued.world'));
  await first.close();
  const restored = await open({fresh:true, world:resolve(out, 'checkpoint.world')});
  const loaded = await play(restored);
  // The hash also covers the tilt sensor, which Play restarts with a fresh first
  // sample: compare the world itself; the continuation below compares hashes too.
  const still = ({tick, entities}) => JSON.stringify({tick, entities});
  check('a fresh process restores the save', still(await loaded.snapshot()) === still(checkpoint));
  await loaded.run(500);
  check('a fresh process continues identically', JSON.stringify(await loaded.snapshot()) === JSON.stringify(continued));
  await loaded.save(resolve(out, 'restored.world'));
  check('continuation saves are byte-identical', readFileSync(resolve(out, 'continued.world')).equals(readFileSync(resolve(out, 'restored.world'))));
  await restored.close();

  // Parashooter's checks.
  if (shown) check('the scene covers most of the canvas', shown.share > 0.1, shown);
  const node = (tree, id) => tree.nodes.find(n => n.props?.testId === id);
  const text = (tree, id) => node(tree, id)?.props?.text;
  const count = async (game, component) => (await game.snapshot()).entities.filter(e => e.components?.[component]).length;
  // A finger in the sky straight above the Turret.
  const sky = async session => {
    const tree = await session.tree(), box = (await session.layout()).nodes.find(n => n.id === node(tree, 'world').id);
    return [box.x + box.w / 2, box.y + box.h * 0.2];
  };

  const s = await open();
  await s.clock('settle');
  const title = await s.tree(), titleAx = await axNames(s);
  check('Touch to play is focused and named', node(title, 'play')?.focused === true && (titleAx.unavailable || titleAx.name('play') === 'Touch to play'));
  check('the title offers Records and Settings, and no HUD', !!node(title, 'title-records') && !!node(title, 'title-settings') && !node(title, 'score'));
  const game = await play(s);
  await game.run(300);
  let hud = await s.tree();
  check('a Run starts at score 0, wave 1, a full magazine', text(hud, 'score') === '0' && text(hud, 'wave') === '1' && text(hud, 'ammo') === '50', [text(hud, 'score'), text(hud, 'wave'), text(hud, 'ammo')]);
  await game.run(1000);
  check('no finger, no fire', text(await s.tree(), 'ammo') === '50' && await count(game, 'Shot') === 0);
  // Four rounds a second while the finger is down, the first at once.
  await s.tap('world', {down:true, at:await sky(s)});
  await game.run(1000);
  const flying = await count(game, 'Shot');
  await s.pointer('up');
  await game.run(100);
  const left = Number(text(await s.tree(), 'ammo'));
  check('a held finger fires about four rounds a second', left >= 45 && left <= 46 && flying > 0, {left, flying});
  await game.run(1000);
  check('a lifted finger stops the fire', Number(text(await s.tree(), 'ammo')) === left);
  const fired = await game.snapshot();
  pin(fired.tick, fired);

  await s.tap('pause');
  check('Pause opens its menu', !!node(await s.tree(), 'pause-menu'));
  // Pause stops the tilt sensor too: compare the world itself.
  const held = still(await game.snapshot());
  await game.run(1000);
  check('a paused Run stands still', still(await game.snapshot()) === held);
  await s.tap('resume');
  check('Resume closes the menu and returns focus to the world', !node(await s.tree(), 'pause-menu') && node(await s.tree(), 'world')?.focused === true);

  // Hold through the magazine: it runs dry, reloads, and the fire goes on.
  await s.tap('world', {down:true, at:await sky(s)});
  let reloading = false;
  for (let i = 0; i < 40 && !reloading; i++) { await game.run(500); reloading = !!node(await s.tree(), 'reloading'); }
  check('an emptied magazine shows RELOADING', reloading);
  await s.pointer('up');
  await game.run(1800);
  check('the reload refills fifty rounds', text(await s.tree(), 'ammo') === '50', text(await s.tree(), 'ammo'));

  // Left alone, the troopers land, storm and blow up the Turret.
  let stormed = false, over = false;
  for (let i = 0; i < 120 && !over; i++) {
    await game.run(2000);
    const tree = await s.tree();
    stormed ||= !!node(tree, 'storm');
    over = !!node(tree, 'again');
  }
  check('an undefended Turret is stormed', stormed);
  const end = await s.tree();
  check('the storm ends the Run with TURRET DOWN', over && !node(end, 'score'), {over});
  const scored = Number(text(end, 'final-score'));
  say(`the undefended Run scored ${scored}`);
  if (host === 'web') await s.screenshot(resolve(out, 'over.png'));
  await s.tap('again');
  await game.run(300);
  hud = await s.tree();
  check('Play again starts a fresh Run', !node(hud, 'again') && text(hud, 'score') === '0' && text(hud, 'wave') === '1' && text(hud, 'ammo') === '50');
  check('Play again returns keyboard focus to the world', node(hud, 'world')?.focused === true);
  await s.tap('pause');
  await s.tap('quit');
  await s.tap('title-records');
  const table = await s.tree();
  check(scored > 0 ? 'the scored Run tops the Records' : 'a scoreless Run leaves the Records empty',
    scored > 0 ? !!node(table, 'record-0') : !!node(table, 'records-empty'));
  await s.tap('close-records');

  // In portrait the HUD keeps to the edges: nothing over the middle third of the sky.
  const tall = await open({fresh:true});
  await tall.resize(420, 900);
  const tallWorld = await play(tall);
  await tall.tap('world', {down:true, at:await sky(tall)});
  await tallWorld.run(3000);
  await tall.pointer('up');
  const tree = await tall.tree(), boxes = await tall.layout(), owner = node(tree, 'world');
  const box = boxes.nodes.find(n => n.id === owner.id), parents = new Map(tree.nodes.map(n => [n.id, n.parent]));
  const inside = id => { for (let p = parents.get(id); p != null; p = parents.get(p)) if (p === owner.id) return true; return false; };
  const third = {x: box.x + box.w / 3, y: box.y + box.h / 3, w: box.w / 3, h: box.h / 3};
  const crossing = boxes.nodes.filter(n => inside(n.id) && n.w > 0 && n.h > 0 && n.x < third.x + third.w && third.x < n.x + n.w && n.y < third.y + third.h && third.y < n.y + n.h)
    .map(n => tree.nodes.find(t => t.id === n.id)?.props?.testId ?? n.id);
  check('portrait: no HUD node crosses the middle third of the world', crossing.length === 0, crossing);
  const plan = await look(tall, {top: 30}, 'plan').catch(error => ({unavailable: error.unavailable ?? error.message}));
  say(plan.picture ? `LOOK plan ${plan.picture}: open it once, with the frames below, before you report` : `look: ${plan.unavailable}`);
  await tall.close();
  await s.close();
});
