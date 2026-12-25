// What a rubber stamp leaves on paper. For a second and a half the ink is wet: it creeps along the fibres, fills
// what the rubber has missed, and dries from a loud colour to a quiet one. Every pixel knows how close it is to
// the rubber and how thirsty the paper is there; drawing is then only a matter of how much time has passed.
import { luck } from './crack.js';
import { lay, write } from './letters.js';
import { clamp, ease } from './parts.js';

/** Wet and dry, as numbers, because they are mixed pixel by pixel. The dry ones are `--dry` and `--kept` of style.css. */
const INKS = { red: [[242, 50, 24], [186, 42, 20]], green: [[24, 142, 88], [34, 108, 73]], grey: [[70, 72, 84], [74, 74, 84]] };
/** The room around it, in rems, for what creeps out. */
const EDGE = 0.55;
const SECS = 1.7;

/** Noise that has been thrown once and is read ever after. */
const SIDE = 256;
let sand = null;
function grains() {
  if (sand) return sand;
  const die = luck(77);
  sand = Float32Array.from({ length: SIDE * SIDE }, die);
  return sand;
}
/** A smooth value between 0 and 1 for any place. */
function noise(s, x, y) {
  const [i, j] = [Math.floor(x), Math.floor(y)];
  let [u, v] = [x - i, y - j];
  u *= u * (3 - 2 * u);
  v *= v * (3 - 2 * v);
  const at = (a, b) => s[((b & 255) << 8) | (a & 255)];
  const top = at(i, j) + (at(i + 1, j) - at(i, j)) * u;
  return top + (at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * u - top) * v;
}
/** Runs a mean over every row and every column. Twice of that looks like any other blur. */
function soften(a, w, h, r) {
  const b = new Float32Array(a.length);
  const run = (from, to, n, m, step, jump) => {
    for (let k = 0; k < m; k++) {
      let sum = 0;
      const at = (i) => from[k * jump + clamp(i, 0, n - 1) * step];
      for (let i = -r; i <= r; i++) sum += at(i);
      for (let i = 0; i < n; i++) {
        to[k * jump + i * step] = sum / (2 * r + 1);
        sum += at(i + r + 1) - at(i - r);
      }
    }
  };
  for (let i = 0; i < 2; i++) {
    run(a, b, w, h, 1, w);
    run(b, a, h, w, w, 1);
  }
}

export class Print {
  /**
   * `word` in the ink of `kind` (`red green grey`), as high as `high` rems. `seed` decides where it has not
   * taken, `lean` which side was pressed harder: -1 the left, 1 the right. `press` is how hard: with 0.3 only a
   * few specks stay.
   */
  constructor(word, kind = 'red', { high = 4.6, seed = 1, lean = 0, press = 1 } = {}) {
    Object.assign(this, { word, kind, high, seed, lean, press, t: 0 });
    this.wide = ((lay(word, 9).long + 62) / 160) * high;
    this.el = document.createElement('canvas');
    this.el.className = `print ${kind}`;
    this.el.setAttribute('role', 'img');
    this.el.setAttribute('aria-label', word);
    this.el.style.width = `${(this.wide + 2 * EDGE).toFixed(3)}rem`;
    this.el.style.height = `${(high + 2 * EDGE).toFixed(3)}rem`;
    this.make();
  }
  /** Works out where the ink will go. A few milliseconds, so it is done before anybody lifts the stamp. */
  make() {
    const px = (parseFloat(getComputedStyle(document.documentElement).fontSize) || 16) * Math.min(devicePixelRatio || 1, 2);
    const [w, h] = [this.wide + 2 * EDGE, this.high + 2 * EDGE].map((v) => Math.round(v * px));
    [this.el.width, this.el.height] = [w, h];
    const g = (this.g = this.el.getContext('2d', { willReadFrequently: true }));
    // The rubber: the word, a thick frame and a thin one.
    const k = this.high / 160;
    g.setTransform(px * k, 0, 0, px * k, EDGE * px, EDGE * px);
    g.strokeStyle = '#000';
    const W = this.wide / k;
    g.lineWidth = 9;
    g.strokeRect(5, 5, W - 10, 150);
    g.lineWidth = 3;
    g.strokeRect(15, 15, W - 30, 130);
    write(g, this.word, W / 2, 130, 100, { fill: '#000', align: 'center', gap: 9 });
    // Drops that were thrown when it came down.
    const die = luck(this.seed * 7 + 3);
    if (this.press > 0.6)
      for (let i = 0; i < 9; i++) {
        const a = die() * 6.283;
        const r = 1 + 2.4 * die() ** 3;
        g.beginPath();
        g.arc(clamp(W / 2 + Math.cos(a) * W * (0.53 + 0.05 * die()), -9, W + 9), clamp(80 + Math.sin(a) * 100 * (0.9 + 0.12 * die()), -9, 169), r, 0, 7);
        g.fill();
      }
    g.setTransform(1, 0, 0, 1, 0, 0);
    const img = g.getImageData(0, 0, w, h);
    const near = new Float32Array(w * h);
    for (let i = 0; i < near.length; i++) near[i] = img.data[i * 4 + 3] / 255;
    soften(near, w, h, Math.max(1, Math.round(px * 0.045)));
    const thirst = new Float32Array(w * h);
    const s = grains();
    const [ox, oy] = [this.seed * 13.7, this.seed * 7.3];
    for (let y = 0; y < h; y++)
      for (let x = 0; x < w; x++) {
        const i = y * w + x;
        if (near[i] < 0.02) continue;
        const [u, v] = [x / px, y / px];
        // Fibres are longer than they are wide, and lie mostly along the sheet.
        const fibre = noise(s, u * 9 + ox + 2 * noise(s, u * 3, v * 5 + oy), v * 26 + oy) * 0.6 + noise(s, u * 31 + oy, v * 47 + ox) * 0.4;
        near[i] += (fibre - 0.5) * 0.24;
        // How badly it was pressed here: large patches, small holes, and one side more than the other.
        const patch = noise(s, u * 0.55 + ox, v * 0.8 + oy) * 0.62 + noise(s, u * 2.1 + oy, v * 2.7 + ox) * 0.38;
        const hole = noise(s, u * 17 + ox * 2, v * 19 + oy);
        const side = (x / w - 0.5) * this.lean * 0.5;
        thirst[i] = patch * 0.75 + hole * 0.5 - side + (1 - this.press) * 0.62;
      }
    Object.assign(this, { w, h, near, thirst, img });
    g.clearRect(0, 0, w, h);
    this.drawn = -1;
  }
  /** Lets it soak for `dt` seconds. True as long as there is something to see. */
  step(dt) {
    if (this.t >= SECS && this.drawn >= SECS) return false;
    this.t = Math.min(SECS, this.t + dt);
    // Nobody sees ink creep sixty times a second.
    if (this.drawn >= 0 && this.t < SECS && this.t - this.drawn < 0.03) return true;
    this.draw();
    return true;
  }
  /** It has been there since yesterday. */
  dry() {
    this.t = SECS;
    this.draw();
    return this;
  }
  draw() {
    const { near, thirst, img, t } = this;
    const out = img.data;
    this.drawn = t;
    const soak = 1 - Math.exp(-t / 0.38);
    const edge = 0.6 - 0.2 * soak;
    const gap = 0.8 + 0.09 * soak;
    const old = ease(0.15, SECS, t);
    const [wet, dry] = INKS[this.kind] ?? INKS.red;
    const [r, gr, b] = wet.map((v, i) => v + (dry[i] - v) * old);
    for (let i = 0, j = 0; i < near.length; i++, j += 4) {
      const f = near[i];
      if (f < edge - 0.1) {
        out[j + 3] = 0;
        continue;
      }
      const a = clamp((f - edge + 0.07) / 0.14);
      const c = clamp((gap - thirst[i]) / 0.1);
      // It dries from the edge, and that is where the colour stays.
      const rim = 1 - 0.2 * clamp(1 - Math.abs(f - edge - 0.1) / 0.13) * soak;
      out[j] = r * rim;
      out[j + 1] = gr * rim;
      out[j + 2] = b * rim;
      out[j + 3] = 255 * a * c * (0.9 - 0.14 * thirst[i]);
    }
    this.g.putImageData(img, 0, 0);
  }
}
