// An engine made of cardboard. It says what the real one would say (the examples of docs/PROTOCOL.md) and paints
// something flat behind it, so that the page can be looked at, tested and photographed without a graphics card.
//
//   bench.html                          a list of everything there is to see
//   bench.html?show=play                a mode: title walk play talk scene dead
//   bench.html?show=record              a window, by its name
//   bench.html?show=breach              something loud, by the name of its event
//
//   &skin=day|night     which half of the week; otherwise the one where the thing belongs
//   &pic=office|avenue|meadow|dark|white, or the address of a picture
//   &h={"hp":20}        changes anything the HUD says
//   &touch=1            played with fingers
//   &text=0|1|2         how large everything is written
//   &still=1            less motion
//   &boot=0.6           stays in the middle of loading
//
// Whoever builds a window puts an example beside the others, `bench/<name>.js`:
//
//   export default {
//     skin: 'day',                                 // where it belongs
//     up: true,                                    // the game wants it open; without this the player opens it
//     hud: { …keys that differ… } or (t) => ({…}), // t: seconds since it was opened
//     answers: { desk: {…}, 'desk stamp': (line, a) => ({…}) },   // by the whole line, or by its beginning
//     events: [[0.5, { e: 'stamp', ok: true }]],   // when, and what
//   };
import { device } from './keys.js';
import { luck } from './crack.js';

const q = new URLSearchParams(location.search);
const show = q.get('show');
/** Where people have put their examples. */
const load = async (name) => (await import(`./bench/${name}.js`).catch(() => null))?.default ?? null;

const BUTTONS = 'attack guard dodge jump lock use call addie art1 art2 art3 art4 draught overtime walk run';
const parse = (s) => {
  try {
    return s ? JSON.parse(s) : {};
  } catch {
    return {};
  }
};

class Cardboard {
  constructor(canvas, all) {
    Object.assign(this, { canvas, all, t: 0, out: [], sent: 0, n: 1 });
    this.g = canvas.getContext('2d');
    this.what = null;
    this.title = true;
    this.state = {};
    this.log = [];
  }
  /** Puts something on the bench. */
  put(name) {
    const { all } = this;
    this.name = name;
    const one = all[name] ?? {};
    this.what = one;
    this.t = 0;
    this.sent = 0;
    this.title = name === 'title' || (one.alone ?? false);
    this.real = q.get('skin') ? q.get('skin') === 'day' : one.skin === 'day';
    this.pic = q.get('pic') ?? one.pic ?? (this.real ? 'office' : 'avenue');
    this.up = one.up ? (one.window ?? name) : null;
    if (/[./]/.test(this.pic)) {
      this.img = new Image();
      this.img.src = this.pic;
    }
    this.painted = null;
  }
  button() {}
  look() {}
  zoom() {}
  walk() {}
  release() {}
  scale() {}
  rest() {}
  renew() {}
  lost() {
    return false;
  }
  resize() {
    this.painted = null;
  }
  reshape(slot, bytes) {
    this.log.push(`reshape ${slot} ${bytes?.length ?? 0}`);
  }
  chart(n) {
    const c = scene('chart', n, n);
    return c.getContext('2d').getImageData(0, 0, n, n).data;
  }
  update(dt) {
    this.t += dt;
  }
  draw() {
    const { width: w, height: h } = this.canvas;
    if (this.img) {
      if (!this.img.complete || !this.img.naturalWidth) return;
      const k = Math.max(w / this.img.naturalWidth, h / this.img.naturalHeight);
      const [iw, ih] = [this.img.naturalWidth * k, this.img.naturalHeight * k];
      this.g.drawImage(this.img, (w - iw) / 2, (h - ih) / 2, iw, ih);
    } else {
      this.painted ??= scene(this.pic, w, h);
      this.g.drawImage(this.painted, 0, 0);
    }
    if (this.still === undefined) return;
    // Drawn anew in ink, once for each of them.
    if (this.inked?.n !== this.still) {
      const c = document.createElement('canvas');
      [c.width, c.height] = [w, h];
      const one = this.what?.answers?.page?.panels?.find((p) => p.i === this.still);
      const g = c.getContext('2d', { willReadFrequently: true });
      if (one?.pair) scene('nobody', w, h, g);
      else g.drawImage(this.canvas, 0, 0);
      ink(g, w, h, one?.ink);
      this.inked = { n: this.still, c };
    }
    this.g.drawImage(this.inked.c, 0, 0);
  }
  hud(w, h) {
    if (this.title) return JSON.stringify({ m: 'title', mood: 'title', hum: {}, relieved: +(q.get('relieved') ?? 0), ...parse(q.get('h')) });
    const { what, all } = this;
    const mode = what.mode ?? (this.name in all && ['walk', 'play', 'talk', 'scene', 'dead'].includes(this.name) ? this.name : this.real ? 'walk' : 'play');
    const base = all[mode]?.hud ?? {};
    const get = (x) => (typeof x === 'function' ? x(this.t, w, h) : (x ?? {}));
    const o = { ...get(base), ...get(what.hud), m: mode, real: this.real, ...this.state };
    if (this.up) Object.assign(o, { up: this.up, upn: this.n });
    if (this.still !== undefined) o.ink = true;
    return JSON.stringify({ ...o, ...parse(q.get('h')) });
  }
  events() {
    const list = this.what?.events ?? [];
    while (this.sent < list.length && this.t >= list[this.sent][0]) this.out.push(list[this.sent++][1]);
    const all = this.out;
    this.out = [];
    return JSON.stringify(all);
  }
  /** For examples that want something to happen. */
  emit(e) {
    this.out.push(e);
  }
  command(line) {
    this.log.push(line);
    const [k, a] = line.split(' ');
    if (k === 'title') this.title = a === '1';
    if (k === 'page' && a === 'still') return (this.still = +line.split(' ')[2]), 'true';
    const mine = this.what?.answers ?? {};
    const book = { ...Object.assign({}, ...Object.values(this.all).map((x) => x.answers ?? {})), ...mine };
    // The whole line, or as much of its beginning as anybody has an answer to.
    const words = line.split(' ');
    for (let n = words.length; n > 0; n--) {
      const key = words.slice(0, n).join(' ');
      // `desk done` puts the desk away; it does not ask what is on it.
      if (!(key in book) || (n === 1 && words[1] === 'done')) continue;
      const x = book[key];
      const r = typeof x === 'function' ? x(line, this) : x;
      if (r === undefined) break;
      return JSON.stringify(r);
    }
    if (words[1] === 'done') {
      this.up = null;
      this.still = undefined;
      return 'true';
    }
    return ['pause', 'set', 'lull', 'next', 'choose', 'skip', 'dead', 'new', 'load'].includes(k) ? 'true' : k === 'store' ? '"v=1\\nname=Sam\\n"' : 'null';
  }
}

export class NoWebGPU extends Error {}
const NAMES = ['title', 'walk', 'play', 'talk', 'scene', 'dead', 'loud', 'badge', 'make', 'desk', 'meet', 'slots', 'phone', 'read', 'oath', 'smith', 'bind', 'record', 'page', 'book', 'map', 'pause', 'settings', 'saves', 'credits'];

export async function boot(canvas, quality, scale, progress) {
  const all = {};
  for (const n of NAMES) {
    const x = await load(n);
    if (!x) continue;
    // One file may hold several things, each with a name of its own.
    if (x.many) Object.assign(all, x.many);
    else all[n] = x;
  }
  const game = new Cardboard(canvas, all);
  if (q.get('boot')) {
    progress(+q.get('boot'));
    await new Promise(() => {});
  }
  progress(1);
  game.put('title');
  if (q.get('touch')) setTimeout(() => device('touch'));
  setTimeout(() => open(game, all));
  window.bench = game;
  return { game, buttons: BUTTONS.split(' '), module: null, core: { bake_looks: () => new Uint8Array(3) } };
}

/** Everything is there: now what was asked for can be put on the bench. */
async function open(game, all) {
  while (!document.documentElement.classList.contains('ready')) await new Promise((go) => setTimeout(go, 20));
  const { app, ui } = window.breach;
  if (q.get('text')) app.set('text', +q.get('text'));
  if (q.get('still')) app.set('still', +q.get('still'));
  if (!show) return list(all);
  const one = all[show];
  if (show === 'title') return;
  if (one?.saves) app.saves.box = { get: (k) => one.saves[k] ?? null, set: () => true, drop() {} };
  game.put(show);
  if (one?.alone) {
    app.title();
    return ui.show(one.window ?? show, one.arg);
  }
  app.start(() => (game.title = false));
  one?.before?.(app);
  // Two pictures, so that everybody knows which half of the week it is before anything is made.
  for (let i = 0; i < 2; i++) await new Promise(requestAnimationFrame);
  if (!one?.up && !one?.hud && !one?.events && !one?.mode) ui.show(show, one?.arg);
  else if (one.window && !one.up) ui.show(one.window, one.arg);
}

function list(all) {
  const { ui } = window.breach;
  ui.closeAll();
  const el = document.createElement('div');
  el.style.cssText = 'position:fixed;inset:0;z-index:99;overflow:auto;background:#fbf7ee;color:#14151f;font:16px/1.7 serif;padding:2rem 3rem;columns:4';
  el.innerHTML = `<h1 style="column-span:all;font-size:26px">On the bench</h1>${['title', ...Object.keys(all).filter((n) => n !== 'title')].map((n) => `<div><a style="color:#c02d16" href="?show=${n}">${n}</a></div>`).join('')}`;
  document.body.append(el);
}

// ------------------------------------------------------------ Something flat to stand behind it

/** What the real engine does with ink and paper, roughly: black, dots, and paper. A memory is only lines. */
function ink(g, w, h, how = 'now') {
  const d = g.getImageData(0, 0, w, h);
  const px = d.data;
  const light = new Float32Array(w * h);
  for (let i = 0; i < w * h; i++) light[i] = (px[i * 4] * 0.35 + px[i * 4 + 1] * 0.45 + px[i * 4 + 2] * 0.2) / 255;
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const i = y * w + x;
      const l = light[i];
      const edge = x > 0 && y > 0 && Math.abs(l - light[i - 1]) + Math.abs(l - light[i - w]) > 0.05;
      const [u, v] = [(x + y) % 7, (x - y + 7000) % 7];
      const dots = (u - 3) ** 2 + (v - 3) ** 2 < 15 * Math.max(0, 0.5 - l) * 1.9;
      const on = how === 'memory' ? edge : l < 0.17 || edge || (l < 0.5 && dots);
      const [a, b, c] = on ? [20, 21, 31] : [253, 250, 243];
      [px[i * 4], px[i * 4 + 1], px[i * 4 + 2]] = [a, b, c];
    }
  g.putImageData(d, 0, 0);
}

function scene(name, w, h, on = null) {
  const c = on?.canvas ?? document.createElement('canvas');
  if (!on) [c.width, c.height] = [w, h];
  const g = on ?? c.getContext('2d');
  const die = luck(9);
  const wash = (stops, y0 = 0, y1 = h) => {
    const l = g.createLinearGradient(0, y0, 0, y1);
    stops.forEach(([k, col]) => l.addColorStop(k, col));
    g.fillStyle = l;
    g.fillRect(0, y0, w, y1 - y0);
  };
  const shape = (col, ...pts) => {
    g.fillStyle = col;
    g.beginPath();
    pts.forEach(([x, y], i) => (i ? g.lineTo(x * w, y * h) : g.moveTo(x * w, y * h)));
    g.closePath();
    g.fill();
  };
  const glow = (x, y, r, col, a = 1) => {
    const l = g.createRadialGradient(x * w, y * h, 0, x * w, y * h, r * h);
    l.addColorStop(0, `rgb(${col} / ${a})`);
    l.addColorStop(1, `rgb(${col} / 0)`);
    g.fillStyle = l;
    g.fillRect(0, 0, w, h);
  };
  /** Somebody, standing: x, y of the feet, how high. */
  const body = (x, y, s, col, more = {}) => {
    const k = s * h;
    const [X, Y] = [x * w, y * h];
    const p = (pts, cc) => {
      g.fillStyle = cc;
      g.beginPath();
      pts.forEach(([a, b], i) => (i ? g.lineTo(X + a * k, Y + b * k) : g.moveTo(X + a * k, Y + b * k)));
      g.closePath();
      g.fill();
    };
    p([[-0.1, 0], [-0.03, 0], [-0.01, -0.45], [0.02, -0.45], [0.05, 0], [0.12, 0], [0.13, -0.5], [-0.12, -0.5]], more.legs ?? col);
    p([[-0.17, -0.3], [0.18, -0.28], [0.13, -0.8], [-0.12, -0.8]], col);
    p([[-0.12, -0.78], [-0.26, -0.42], [-0.2, -0.4], [-0.06, -0.7]], col);
    p([[0.12, -0.78], [0.3, -0.5], [0.25, -0.45], [0.07, -0.68]], col);
    g.fillStyle = more.skin ?? '#d9a27e';
    g.beginPath();
    g.ellipse(X, Y - 0.89 * k, 0.062 * k, 0.078 * k, 0, 0, 7);
    g.fill();
    g.fillStyle = more.hair ?? '#1a1b26';
    g.beginPath();
    g.ellipse(X, Y - 0.93 * k, 0.078 * k, 0.066 * k, 0, 0, 7);
    g.fill();
  };
  if (name === 'nobody') {
    // Somebody standing before nothing at all, for the cut-out.
    wash([[0, '#fdfaf3'], [1, '#fdfaf3']]);
    body(0.5, 0.99, 0.97, '#4c6f86', { hair: '#17161f', skin: '#b98a68', legs: '#2c3140' });
  } else if (name === 'white') wash([[0, '#ffffff'], [1, '#e8eef2']]);
  else if (name === 'dark') wash([[0, '#05060c'], [1, '#0d0f1a']]);
  else if (name === 'chart') {
    wash([[0, '#e9d9b4'], [1, '#dcc695']]);
    for (let i = 0; i < 60; i++) shape(`rgb(120 90 40 / ${0.05 + die() * 0.08})`, [die(), die()], [die(), die()], [die(), die()]);
  } else if (name === 'office') {
    wash([[0, '#c9d6d4'], [0.55, '#b7c6c3'], [0.56, '#8f9a9b'], [1, '#6f797c']]);
    // Windows, and a city that has other things to do.
    for (let i = 0; i < 5; i++) {
      const x = 0.05 + i * 0.19;
      shape('#eef5f4', [x, 0.07], [x + 0.165, 0.07], [x + 0.165, 0.45], [x, 0.45]);
      shape('#cfe0e2', [x + 0.02, 0.45], [x + 0.02, 0.24 + die() * 0.12], [x + 0.06, 0.24], [x + 0.06, 0.3], [x + 0.11, 0.3 - die() * 0.1], [x + 0.14, 0.26], [x + 0.14, 0.45]);
      shape('#dfeaea', [x + 0.078, 0.07], [x + 0.087, 0.07], [x + 0.087, 0.45], [x + 0.078, 0.45]);
    }
    for (let i = 0; i < 5; i++) shape('rgb(255 246 220 / .16)', [0.02 + i * 0.19, 0.56], [0.18 + i * 0.19, 0.56], [0.3 + i * 0.19, 1], [0.05 + i * 0.19, 1]);
    // Desks.
    const desk = (x, y, s) => {
      shape('#5d8582', [x, y - 0.14 * s], [x + 0.26 * s, y - 0.14 * s], [x + 0.26 * s, y - 0.02 * s], [x, y - 0.02 * s]);
      shape('#d9c096', [x - 0.02 * s, y], [x + 0.3 * s, y], [x + 0.33 * s, y + 0.07 * s], [x - 0.05 * s, y + 0.07 * s]);
      shape('#a68d64', [x - 0.05 * s, y + 0.07 * s], [x + 0.33 * s, y + 0.07 * s], [x + 0.33 * s, y + 0.1 * s], [x - 0.05 * s, y + 0.1 * s]);
      shape('#4a5054', [x, y + 0.1 * s], [x + 0.02 * s, y + 0.1 * s], [x + 0.02 * s, y + 0.36 * s], [x, y + 0.36 * s]);
      shape('#4a5054', [x + 0.27 * s, y + 0.1 * s], [x + 0.29 * s, y + 0.1 * s], [x + 0.29 * s, y + 0.36 * s], [x + 0.27 * s, y + 0.36 * s]);
      shape('#2f3a40', [x + 0.09 * s, y - 0.13 * s], [x + 0.2 * s, y - 0.13 * s], [x + 0.2 * s, y - 0.01 * s], [x + 0.09 * s, y - 0.01 * s]);
      shape('#fbf4e2', [x + 0.02 * s, y + 0.02 * s], [x + 0.08 * s, y + 0.02 * s], [x + 0.07 * s, y + 0.055 * s], [x, y + 0.055 * s]);
    };
    desk(0.62, 0.55, 0.8);
    desk(0.1, 0.56, 0.8);
    body(0.27, 0.84, 0.44, '#4f8f88', { hair: '#17161f', skin: '#8a5a3c', legs: '#39404c' });
    body(0.79, 0.82, 0.45, '#dfe5e8', { hair: '#2a231f', legs: '#3b4250' });
    desk(0.38, 0.78, 1.15);
    glow(0.3, 0.2, 0.9, '255 244 214', 0.3);
  } else if (name === 'meadow') {
    wash([[0, '#58b4ea'], [0.42, '#c9ecf5'], [0.43, '#a5cf6c'], [1, '#6aa53f']]);
    shape('#8fb7c9', [0, 0.45], [0.12, 0.27], [0.24, 0.36], [0.38, 0.2], [0.52, 0.38], [0.7, 0.26], [0.85, 0.36], [1, 0.24], [1, 0.45]);
    shape('#e7f9ff', [0.6, 0.02], [0.66, 0.2], [0.63, 0.3], [0.69, 0.42], [0.7, 0.28], [0.72, 0.19], [0.67, 0.02]);
    for (let i = 0; i < 260; i++) {
      const y = 0.46 + die() ** 1.6 * 0.54;
      g.fillStyle = die() < 0.5 ? '#f2502f' : '#ffd95e';
      g.beginPath();
      g.arc(die() * w, y * h, h * (0.0015 + (y - 0.42) * 0.01), 0, 7);
      g.fill();
    }
    shape('#e6cf9a', [0.46, 0.44], [0.5, 0.44], [0.78, 1], [0.3, 1]);
    body(0.52, 0.92, 0.42, '#2b2c44', { hair: '#c6c9d6' });
    body(0.66, 0.66, 0.16, '#14151f', { skin: '#14151f' });
  } else {
    // The Long Avenue at night: two rows of lamps, black cypresses, the crack over the sea, and somebody tall.
    wash([[0, '#15153a'], [0.36, '#2e2a63'], [0.5, '#5b4a86'], [0.51, '#1c2146'], [1, '#0f1230']]);
    for (let i = 0; i < 170; i++) {
      g.fillStyle = `rgb(255 255 255 / ${0.2 + 0.7 * die()})`;
      g.fillRect(die() * w, die() * h * 0.46, 1.5, 1.5);
    }
    glow(0.6, 0.12, 0.7, '150 160 255', 0.35);
    shape('#bdf1ff', [0.57, 0], [0.6, 0.12], [0.588, 0.2], [0.622, 0.36], [0.616, 0.2], [0.632, 0.11], [0.6, 0]);
    shape('#a88cff', [0.585, 0], [0.606, 0.12], [0.598, 0.19], [0.62, 0.32], [0.612, 0.2], [0.62, 0.11], [0.596, 0]);
    shape('#3a3a63', [0.42, 0.5], [0.58, 0.5], [1.2, 1], [-0.2, 1]);
    for (let i = 0; i < 9; i++) shape(`rgb(20 22 52 / ${0.5 - i * 0.04})`, [0.42 - i * 0.055, 0.52 + i * i * 0.0062], [0.58 + i * 0.055, 0.52 + i * i * 0.0062], [0.585 + i * 0.055, 0.525 + i * i * 0.0066], [0.415 - i * 0.055, 0.525 + i * i * 0.0066]);
    for (let i = 7; i >= 0; i--) {
      const k = 0.16 + (7 - i) * 0.012 + (7 - i) ** 2 * 0.012;
      for (const s of [-1, 1]) {
        const x = 0.5 + s * (0.09 + (7 - i) ** 1.75 * 0.0165);
        const y = 0.51 + (7 - i) ** 2 * 0.0092;
        const tree = x + s * k * 0.16;
        shape('#0d1026', [tree - k * 0.05, y], [tree - k * 0.075, y - k * 0.7], [tree, y - k * 1.5], [tree + k * 0.075, y - k * 0.7], [tree + k * 0.05, y]);
        shape('#0a0c1c', [x - k * 0.008, y], [x - k * 0.008, y - k], [x + k * 0.008, y - k], [x + k * 0.008, y]);
        glow(x, y - k * 1.05, k * 0.75, '255 182 72', 0.5);
        shape('#ffdf9a', [x - k * 0.03, y - k * 1.0], [x - k * 0.04, y - k * 1.13], [x + k * 0.04, y - k * 1.13], [x + k * 0.03, y - k * 1.0]);
      }
    }
    body(0.56, 0.78, 0.56, '#1b2140', { hair: '#10132a', skin: '#c9b196' });
    shape('#10132a', [0.51, 0.2], [0.61, 0.2], [0.595, 0.215], [0.525, 0.215]);
    shape('#10132a', [0.53, 0.2], [0.535, 0.1], [0.585, 0.1], [0.59, 0.2]);
    shape('#0a0c1c', [0.655, 0.02], [0.66, 0.02], [0.665, 0.8], [0.66, 0.8]);
    glow(0.66, 0.03, 0.3, '255 200 110', 0.8);
    body(0.42, 0.98, 0.46, '#a93424', { hair: '#cfd3e2', legs: '#23243a' });
  }
  return c;
}
