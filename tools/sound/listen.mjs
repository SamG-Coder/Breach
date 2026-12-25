// The real player in a real browser, faster than time: plays a little scene through web/sound.js into a file, so that it can be
// measured and drawn.   node tools/sound/listen.mjs scene.mjs out.f32
//
// A scene exports `secs`, perhaps `settings`, and `at(t, sound, state)`, which is called every fiftieth of a second and returns what
// the core would say (the object that `frame` gets).
import { createServer } from 'node:http';
import { readFile, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';

const [scene, out] = process.argv.slice(2);
const web = new URL('../../web/', import.meta.url).pathname;
const require = createRequire(process.env.PLAYWRIGHT ?? '/home/claude/.npm-global/lib/node_modules/playwright/index.js');
const { chromium } = require('playwright');
const TYPES = { js: 'text/javascript', mjs: 'text/javascript', json: 'application/json', mp3: 'audio/mpeg', html: 'text/html' };
const server = createServer(async (q, r) => {
  const path = decodeURIComponent(q.url.split('?')[0]);
  try {
    const data = path === '/' ? '<!doctype html>' : await readFile(path === '/scene.mjs' ? resolve(scene) : web + path.slice(1));
    r.writeHead(200, { 'content-type': TYPES[path === '/' ? 'html' : path.split('.').at(-1)] ?? 'application/octet-stream' });
    r.end(data);
  } catch {
    r.writeHead(404).end();
  }
}).listen(0);
await new Promise((ok) => server.once('listening', ok));
const browser = await chromium.launch({ executablePath: process.env.CHROME ?? '/usr/bin/google-chrome', args: ['--no-sandbox', '--disable-gpu', '--mute-audio', '--disable-background-networking', '--no-first-run'] });
try {
  const page = await browser.newPage();
  page.on('console', (m) => console.log('page:', m.text()));
  page.on('pageerror', (e) => console.log('page error:', e.message));
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
  const data = await page.evaluate(async () => {
    const { Sound } = await import('/sound.js');
    const s = await import('/scene.mjs');
    const RATE = 44100;
    const sound = new Sound({ master: 0.8, music: 0.7, effects: 0.8, voices: 0.9, ...s.settings });
    await sound.prepare();
    const ctx = new OfflineAudioContext(2, Math.ceil(s.secs * RATE), RATE);
    const stops = [];
    const state = {};
    const STEP = 0.02;
    for (let k = 0; k * STEP < s.secs - 0.03; k++) {
      stops.push(
        ctx.suspend(k * STEP).then(async () => {
          try {
            if (k === 0) sound.open(ctx);
            const h = s.at(ctx.currentTime, sound, state);
            sound.frame(h, STEP, {});
            // What has to be fetched and unpacked gets its time; the clock stands still meanwhile.
            await new Promise((ok) => setTimeout(ok, k < 5 ? 60 : 0));
            for (const p of sound.music.ready.values()) await p.catch(() => {});
          } catch (e) {
            console.log('scene:', e.stack);
          }
          ctx.resume();
        })
      );
    }
    const b = await ctx.startRendering();
    const x = new Float32Array(b.length * 2);
    for (let c = 0; c < 2; c++) {
      const d = b.getChannelData(c);
      for (let i = 0; i < d.length; i++) x[i * 2 + c] = d[i];
    }
    const bytes = new Uint8Array(x.buffer);
    let text = '';
    for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode(...bytes.subarray(i, i + 32768));
    return btoa(text);
  });
  await writeFile(out, Buffer.from(data, 'base64'));
} finally {
  await browser.close();
  server.close();
}
