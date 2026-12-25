// Whatever moves with the world goes onto one canvas over the picture: the compass, whom one has an eye on,
// notes in the margin, words out of blows, the way. Panels that stay where they are are elements; see
// night.js and day.js. No bar over a small enemy, and no number out of a hit, unless somebody asks for them.
import { touched } from './keys.js';
import { length, write } from './letters.js';
import { GONE, clamp, ease, face, tone } from './parts.js';
import { closing } from './ring.js';

const TAU = Math.PI * 2;
/** Danger, in the colour the player has chosen for it. */
const PERIL = [null, '90 170 255', '255 214 60'];
/** Words out of blows: how high, in hundredths of the picture, what colour, and how long they stand. */
const POPS = {
  letter: [5.4, 'paper', 0.62],
  clean: [4.4, 'paper', 0.55],
  weak: [5, 'paper', 0.55],
  word: [4.6, 'paper', 0.6],
  entry: [9, 'paper', 0.8],
  alert: [5, 'stamp', 0.8],
  shout: [5.4, 'paper', 0.7],
  block: [3.2, 'paper', 0.45],
};
/** Only for whoever has asked for numbers. */
const NUMBERS = { hit: [1.35, 'paper'], crit: [2.1, 'amber'], faint: [1, 'paper'], hurt: [1.6, 'stamp'], heal: [1.5, 'paper'] };

export class Over {
  constructor(app) {
    this.app = app;
    this.el = document.createElement('canvas');
    this.el.id = 'over';
    this.el.setAttribute('aria-hidden', 'true');
    document.body.append(this.el);
    this.g = this.el.getContext('2d');
    this.stale = true;
    this.clear();
  }
  clear() {
    /** The note in the margin: which one, and how long it has been there. */
    this.note = { n: -1, t: 0 };
    this.struck = 0;
    this.lock = { id: null, t: 9 };
    this.eye = 0;
    this.lost = 0;
  }
  /** `u` is a rem. `room` is what the panels at the edges need. */
  resize(u, room) {
    const r = Math.min(devicePixelRatio || 1, 2);
    [this.w, this.h, this.u, this.room] = [innerWidth, innerHeight, u, room];
    this.el.width = Math.round(this.w * r);
    this.el.height = Math.round(this.h * r);
    this.g.setTransform(r, 0, 0, r, 0, 0);
    this.stale = true;
  }
  wipe() {
    if (this.stale) this.g.clearRect(0, 0, this.w, this.h);
    this.stale = false;
  }
  get peril() {
    const c = PERIL[this.app.settings.peril];
    return c ? (a = 1) => `rgb(${c} / ${a})` : (a = 1) => tone('stamp', a);
  }

  /** The system's letters. `thick` is the edge that lets them stand on anything. */
  words(t, x, y, size, color, { weight = 700, family = 'cond', align = 'center', edge = tone('ink', 0.85), thick = 0.2, slant = false } = {}) {
    const { g } = this;
    g.font = `${slant ? 'italic ' : ''}${weight} ${size.toFixed(1)}px ${face(family)}`;
    if ('fontStretch' in g) g.fontStretch = family === 'cond' ? 'condensed' : 'normal';
    g.textBaseline = 'middle';
    g.lineJoin = 'round';
    // A missing letter takes the room of one, and is rubbed out.
    const parts = t.split(GONE);
    const hole = size * 0.5;
    const wide = parts.map((p) => g.measureText(p).width);
    const all = wide.reduce((a, b) => a + b, 0) + hole * (parts.length - 1);
    let at = x - (align === 'center' ? all / 2 : align === 'right' ? all : 0);
    g.textAlign = 'left';
    parts.forEach((p, i) => {
      if (i) {
        g.strokeStyle = color;
        g.lineWidth = size * 0.13;
        g.save();
        g.globalAlpha *= 0.5;
        for (const [k, w] of [[-0.24, 0.8], [0, 1], [0.24, 0.7]]) {
          g.beginPath();
          g.moveTo(at + hole * (0.5 - w / 2), y + size * (k + 0.05));
          g.lineTo(at + hole * (0.5 + w / 2), y + size * (k - 0.07));
          g.stroke();
        }
        g.restore();
        at += hole;
      }
      if (edge) {
        g.lineWidth = Math.max(2, size * thick);
        g.strokeStyle = edge;
        g.strokeText(p, at, y);
      }
      g.fillStyle = color;
      g.fillText(p, at, y);
      at += wide[i];
    });
    return all;
  }

  /** `rubbed` says how far each thing has been rubbed out while the Unmaker passes, 0 to 1. */
  night(h, on, dt, rubbed) {
    this.wipe();
    if (!on) return;
    this.stale = true;
    const { g, u } = this;
    // While he holds his breath, so does everything that is written over the picture.
    const ink = h.held === undefined ? 1 : 1 - ease(0, 0.12, h.held);
    const faint = (k, go) => {
      const a = ink * (1 - (rubbed?.[k] ?? 0));
      if (a <= 0.01) return;
      g.save();
      g.globalAlpha = a;
      // What is being rubbed out shakes under the eraser.
      if (rubbed?.[k]) g.translate(Math.sin(performance.now() / 23) * u * 0.14, 0);
      go();
      g.restore();
    };
    if (!h.boss) faint('compass', () => this.compass(h));
    faint('names', () => {
      const base = g.globalAlpha;
      for (const [x, y, a, name] of h.tags ?? []) {
        g.globalAlpha = a * base;
        this.words(name, x, y, u * 1.02, tone('paper'), { weight: 600 });
      }
    });
    if (h.goal?.at && !h.boss) faint('compass', () => this.goal(h.goal.at, h.near));
    faint('lock', () => {
      this.mine(h, dt);
      if (h.lock) this.reticle(h.lock);
    });
    if (h.eye?.line) this.watched(h.eye, dt);
    else this.eye = 0;
    if (ink > 0.02) for (const b of h.behind ?? []) this.behind(b);
    if (h.use && touched()) this.spot(h.use);
    for (const p of h.pops ?? []) this.pop(p);
    this.margin(h.margin, dt, ink);
    if (h.held !== undefined && h.ring && h.held > 0.72) {
      const k = clamp((1 - h.held) / 0.25);
      closing(g, h.ring[0], h.ring[1], u * 2.2, k, { gold: k < 0.6, ink: tone('ink'), paper: tone('paper'), amber: tone('amber') });
    }
  }

  /** By day there are only names, thoughts, and the way for whoever has lost it. */
  day(h, on, dt) {
    this.wipe();
    if (!on) return;
    this.stale = true;
    const { u } = this;
    for (const [x, y, a, name] of h.tags ?? []) {
      this.g.globalAlpha = a;
      this.label(name, x, y, u);
    }
    this.g.globalAlpha = 1;
    const at = h.goal?.at;
    if (!this.far || !at || Math.abs(at[2] - this.far) > 1.5) [this.far, this.lost] = [at?.[2], 0];
    this.lost += dt;
    if (at && this.lost > 6 && !h.use) this.arrow(at);
    if (h.use && touched()) this.spot(h.use);
    this.margin(h.margin, dt, 1);
  }

  /** A strip of paper with a name on it. */
  label(t, x, y, u) {
    const { g } = this;
    g.font = `700 ${(u * 0.98).toFixed(1)}px ${face('book')}`;
    const w = g.measureText(t).width + u * 1.1;
    const hh = u * 1.55;
    g.fillStyle = tone('ink', 0.25);
    g.fillRect(x - w / 2 + u * 0.1, y - hh / 2 + u * 0.13, w, hh);
    g.fillStyle = tone('paper');
    g.fillRect(x - w / 2, y - hh / 2, w, hh);
    this.words(t, x, y + u * 0.06, u * 0.98, tone('ink'), { family: 'book', edge: null });
  }

  // ------------------------------------------------------------ Pencil

  /** A line as a hand draws it: never quite straight, and drawn as far as `k`. */
  stroke(pts, k, color, w) {
    const { g } = this;
    const n = pts.length - 1;
    const to = n * clamp(k);
    if (to <= 0) return;
    g.lineCap = 'round';
    g.lineJoin = 'round';
    for (const [wide, c] of [[w * 2.6, tone('paper')], [w, color]]) {
      g.lineWidth = wide;
      g.strokeStyle = c;
      g.beginPath();
      g.moveTo(...pts[0]);
      for (let i = 1; i <= Math.floor(to); i++) g.lineTo(...pts[i]);
      const i = Math.floor(to);
      if (i < n) g.lineTo(pts[i][0] + (pts[i + 1][0] - pts[i][0]) * (to - i), pts[i][1] + (pts[i + 1][1] - pts[i][1]) * (to - i));
      g.stroke();
    }
    g.lineCap = 'butt';
  }
  /** What one thinks, written beside the thing itself: a circle, an arrow, an underline, and a few words. */
  margin(m, dt, ink) {
    if (!m || ink < 0.05) return void (this.note.n = m ? this.note.n : -1);
    const { g, u, note } = this;
    const struck = m.k === 'struck';
    if (m.n !== note.n) this.note = { n: m.n, t: struck ? 9 : 0, was: null };
    this.note.t += dt;
    if (struck && !this.note.red) this.note.red = 0.0001;
    if (struck) this.note.red += dt;
    const { t } = this.note;
    const pen = tone('ink');
    const w = Math.max(1.8, u * 0.14);
    const joy = m.k === 'joy';
    const size = u * (joy ? 1.9 : 1.55);
    g.save();
    g.globalAlpha = ink;
    // At most five words; more than three go onto two lines.
    const all = m.t.split(' ');
    const cut = m.t.length > 15 && all.length > 2 ? Math.ceil(all.length / 2) : all.length;
    const lines = [all.slice(0, cut), all.slice(cut)].filter((l) => l.length).map((l) => l.join(' '));
    g.font = `italic 700 ${size.toFixed(1)}px ${face('hand')}`;
    const wide = Math.max(...lines.map((l) => g.measureText(l).width));
    const x = clamp(m.x, wide / 2 + u, this.w - wide / 2 - u);
    const y = clamp(m.y, u * 3, this.h - u * 3);
    const to = m.to;
    if (to && m.d !== 'none') {
      const wob = (i, k) => Math.sin(i * 2.3 + m.n * 1.7) * u * k;
      if (m.d === 'circle' || m.d === 'arrow') {
        const away = Math.atan2(y - to[1], x - to[0]);
        const r = m.d === 'circle' ? u * 2.3 : u * 0.6;
        if (m.d === 'circle') {
          const ring = Array.from({ length: 27 }, (_, i) => {
            const a = away + 0.5 + (i / 24) * TAU;
            const rr = r * (1 + 0.05 * Math.sin(i * 1.3 + m.n)) + i * 0.06 * u * 0.4;
            return [to[0] + Math.cos(a) * rr * 1.15, to[1] + Math.sin(a) * rr * 0.92];
          });
          this.stroke(ring, t / 0.28, pen, w);
        }
        // From the words to the thing, a little bent.
        const [sx, sy] = [x - Math.cos(away) * Math.min(wide / 2 + u * 0.4, Math.abs(size * 1.2 / (Math.sin(away) || 0.001))), y - Math.sin(away) * size * (0.5 + lines.length * 0.55)];
        const [ex, ey] = [to[0] + Math.cos(away) * r * 1.25, to[1] + Math.sin(away) * r * 1.1];
        const far = Math.hypot(ex - sx, ey - sy);
        if (far > u * 1.2) {
          const [nx, ny] = [-(ey - sy) / far, (ex - sx) / far];
          const line = Array.from({ length: 12 }, (_, i) => {
            const k = i / 11;
            const b = Math.sin(k * Math.PI) * u * 0.9;
            return [sx + (ex - sx) * k + nx * b + wob(i, 0.03), sy + (ey - sy) * k + ny * b];
          });
          this.stroke(line, (t - 0.2) / 0.18, pen, w);
          if (m.d === 'arrow') {
            const a = Math.atan2(line[11][1] - line[8][1], line[11][0] - line[8][0]);
            const head = [2.55, 0, -2.5].map((d) => (d ? [ex + Math.cos(a + d) * u * 0.95, ey + Math.sin(a + d) * u * 0.95] : [ex, ey]));
            this.stroke(head, (t - 0.36) / 0.1, pen, w);
          }
        }
      }
      if (m.d === 'under') this.stroke([[to[0] - u * 2.4, to[1] + u * 0.25], [to[0] - u * 0.4, to[1] - u * 0.05], [to[0] + u * 2.3, to[1] + u * 0.12]], t / 0.2, pen, w * 1.2);
    }
    // Written from left to right, a word at a time.
    const words = m.t.split(' ').length;
    let left = struck ? words : Math.ceil(clamp((t - 0.16) / (0.09 * words)) * words);
    lines.forEach((l, i) => {
      const mine = l.split(' ');
      const some = mine.slice(0, Math.max(0, left)).join(' ');
      left -= mine.length;
      const yy = y + (i - (lines.length - 1) / 2) * size * 1.12;
      if (some) this.words(some, x - g.measureText(l).width / 2, yy, size, pen, { family: 'hand', align: 'left', edge: tone('paper'), thick: 0.34, slant: true });
      g.font = `italic 700 ${size.toFixed(1)}px ${face('hand')}`;
      // It was wrong, and the red pencil says so.
      if (struck) this.stroke([[x - wide / 2 - u * 0.4, yy + u * 0.35], [x, yy - u * 0.1], [x + wide / 2 + u * 0.5, yy + u * 0.1]], (this.note.red - i * 0.08) / 0.16, tone('dry'), w * 1.7);
    });
    if (joy && !struck) this.stroke([[x - wide / 2, y + size * 0.75], [x, y + size * 0.66], [x + wide / 2, y + size * 0.78]], (t - 0.5) / 0.15, tone('dry'), w * 1.2);
    g.restore();
  }
  /** Drawn with a red pencil: down there. */
  arrow([x, y]) {
    const { u } = this;
    const px = clamp(x, u * 3, this.w - u * 3);
    const py = clamp(y, u * 7, this.h - u * 7) - u * (1.2 + (this.app.settings.still ? 0 : 0.35 * Math.sin(performance.now() / 260)));
    const w = Math.max(2, u * 0.22);
    this.stroke([[px + u * 0.25, py - u * 2.3], [px - u * 0.05, py - u * 1.2], [px, py]], 1, tone('dry'), w);
    this.stroke([[px - u * 0.75, py - u * 0.85], [px, py], [px + u * 0.8, py - u * 0.75]], 1, tone('dry'), w);
  }

  // ------------------------------------------------------------ The way

  /** A hairline with a nick in the middle, which is where one is looking. */
  compass(h) {
    const { g, u } = this;
    const base = g.globalAlpha;
    const cx = this.w / 2;
    const y = u * (touched() ? 1.15 : 1.5);
    const half = Math.min(u * 14, cx - this.room.dial);
    if (half < u * 5) return;
    const span = 1.35;
    const at = (a) => cx + (a / span) * half;
    const seen = (a) => 1 - ease(0.7, 1, Math.abs(a) / span);
    const turn = (a) => ((((a + Math.PI) % TAU) + TAU) % TAU) - Math.PI;
    const thread = (c, w) => {
      const l = g.createLinearGradient(cx - half, 0, cx + half, 0);
      const full = c === 'ink' ? 0.5 : 0.9;
      l.addColorStop(0, tone(c, 0));
      l.addColorStop(0.25, tone(c, full));
      l.addColorStop(0.75, tone(c, full));
      l.addColorStop(1, tone(c, 0));
      g.strokeStyle = l;
      g.lineWidth = w;
      g.beginPath();
      g.moveTo(cx - half, y);
      g.lineTo(cx - u * 0.7, y);
      g.lineTo(cx - u * 0.16, y + u * 0.52);
      g.lineTo(cx + u * 0.2, y - u * 0.2);
      g.lineTo(cx + u * 0.62, y);
      g.lineTo(cx + half, y);
      g.stroke();
    };
    g.lineJoin = 'miter';
    thread('ink', Math.max(3, u * 0.26));
    thread('paper', Math.max(1, u * 0.075));
    const way = (h.dial ?? []).find((s) => s[0] === 'goal');
    const lit = way ? at(clamp(way[1], -span * 0.9, span * 0.9)) : -1e9;
    for (let k = 0; k < 24; k++) {
      const a = turn((k / 24) * TAU - h.head);
      const s = seen(a);
      // The nick in the middle and the light keep their places.
      if (s <= 0 || Math.abs(a) < 0.07 || Math.abs(at(a) - lit) < u * 1.7) continue;
      g.globalAlpha = s * base;
      if (k % 3 === 0) {
        const big = k % 6 === 0;
        this.words(['N', 'NE', 'E', 'SE', 'S', 'SW', 'W', 'NW'][k / 3], at(a), y + u * 1.02, u * (big ? 1.1 : 0.9), tone('paper', big ? 1 : 0.72), { weight: big ? 700 : 500 });
      } else {
        g.fillStyle = tone('paper', 0.7);
        g.fillRect(at(a) - 0.5, y, Math.max(1, u * 0.07), u * 0.4);
      }
    }
    // The way last, so that nothing covers it.
    const signs = [...(h.dial ?? [])].sort((a, b) => (a[0] === 'goal') - (b[0] === 'goal'));
    for (const [kind, a, d] of signs) {
      const x = at(clamp(a, -span * 0.9, span * 0.9));
      g.globalAlpha = (kind === 'goal' ? 1 : seen(a)) * base;
      if (g.globalAlpha <= 0.01) continue;
      g.strokeStyle = tone('ink', 0.85);
      g.lineWidth = u * 0.22;
      g.lineJoin = 'round';
      g.beginPath();
      if (kind === 'goal') {
        this.flame(x, y - u * 0.12, u * 0.6);
        this.words(d < 1000 ? `${Math.round(d)} m` : `${(d / 1000).toFixed(1)} km`, x, y + u * 1.25, u * 0.95, tone('amber'), { weight: 600 });
        continue;
      }
      if (kind === 'foe') {
        // Teeth, from above.
        g.moveTo(x - u * 0.34, y - u * 0.62);
        g.lineTo(x + u * 0.34, y - u * 0.62);
        g.lineTo(x, y + u * 0.12);
        g.fillStyle = this.peril();
      } else if (kind === 'tear') {
        g.moveTo(x + u * 0.1, y - u * 0.85);
        g.lineTo(x + u * 0.26, y - u * 0.1);
        g.lineTo(x - u * 0.06, y + u * 0.5);
        g.lineTo(x - u * 0.26, y - u * 0.25);
        g.fillStyle = tone('cyan');
      } else if (kind === 'inn') {
        g.rect(x - u * 0.38, y - u * 0.3, u * 0.76, u * 0.5);
        g.moveTo(x - u * 0.55, y - u * 0.3);
        g.lineTo(x, y - u * 0.78);
        g.lineTo(x + u * 0.55, y - u * 0.3);
        g.fillStyle = tone('paper');
      } else if (kind === 'crowd') {
        // Many small lights.
        for (const [dx, dy] of [[-0.4, 0], [0, -0.28], [0.4, 0.02], [0, 0.2]]) {
          g.moveTo(x + u * (dx + 0.13), y + u * dy);
          g.arc(x + u * dx, y + u * dy, u * 0.13, 0, TAU);
        }
        g.fillStyle = tone('amber');
      } else {
        g.arc(x, y, u * (kind === 'friend' ? 0.28 : 0.2), 0, TAU);
        g.fillStyle = kind === 'friend' ? tone('amber') : tone('paper');
      }
      g.closePath();
      g.stroke();
      g.fill();
    }
    g.globalAlpha = base;
  }

  /** Where the way goes, somebody has left a light on. */
  flame(x, y, r) {
    const { g } = this;
    g.beginPath();
    g.moveTo(x + r * 0.05, y - r * 1.5);
    g.bezierCurveTo(x + r * 0.1, y - r * 0.8, x + r, y - r * 0.5, x + r * 0.92, y + r * 0.35);
    g.bezierCurveTo(x + r * 0.85, y + r * 1.15, x - r * 0.85, y + r * 1.15, x - r * 0.92, y + r * 0.35);
    g.bezierCurveTo(x - r, y - r * 0.4, x - r * 0.25, y - r * 0.6, x + r * 0.05, y - r * 1.5);
    g.closePath();
    g.lineWidth = Math.max(3, r * 0.5);
    g.strokeStyle = tone('ink', 0.9);
    g.lineJoin = 'round';
    g.stroke();
    g.fillStyle = tone('amber');
    g.fill();
    g.fillStyle = tone('paper');
    g.beginPath();
    g.ellipse(x, y + r * 0.35, r * 0.34, r * 0.46, 0, 0, TAU);
    g.fill();
  }
  /** The light over the place itself, on a thread. */
  goal([x, y, d, gx, gy], near) {
    const { g, u, room } = this;
    const mid = Math.hypot(x - this.w / 2, y - this.h / 2) / u;
    // Not in the way of whoever is being fought, and not over what one is looking at.
    const a = (0.45 + 0.55 * ease(3, 12, mid)) * (near ? 0.35 : 1) * g.globalAlpha;
    const px = clamp(x, u * 3, this.w - u * 3);
    const py = clamp(y, room.top, this.h - room.bottom);
    if (px === x && py === y && gy > y) {
      const l = g.createLinearGradient(x, y, gx, gy);
      l.addColorStop(0, tone('amber', 0.75 * a));
      l.addColorStop(1, tone('amber', 0));
      g.strokeStyle = l;
      g.lineWidth = Math.max(1.5, u * 0.09);
      g.beginPath();
      g.moveTo(x, y + u);
      g.lineTo(gx, gy);
      g.stroke();
    }
    g.globalAlpha = a;
    this.flame(px, py, u * 0.7);
    if (d > 6) this.words(d < 1000 ? `${Math.round(d)} m` : `${(d / 1000).toFixed(1)} km`, px, py - u * 1.8, u * 0.95, tone('paper'), { weight: 600 });
  }

  // ------------------------------------------------------------ Whoever is out there

  /** Only whoever one has an eye on shows how they are doing: white is composure, and it gives way from both sides. */
  mine(h, dt) {
    const f = (h.foes ?? []).find((x) => x.t);
    if (f?.i !== this.lock.id) this.lock = { id: f?.i ?? null, t: 0 };
    this.lock.t += dt;
    if (!f || h.boss) return;
    const { g, u } = this;
    const base = g.globalAlpha;
    const s = clamp(9 / f.d, 0.65, 1.2);
    const w = u * 5.6 * s;
    const { x } = f;
    const y = Math.max(u * 3.2, f.y - u * 1.3 * s);
    const ch = Math.max(3, u * 0.26 * s);
    if (f.open) {
      // Wide open: the bar has broken in two.
      const k = this.app.settings.still ? 1 : 0.6 + 0.4 * Math.sin(performance.now() / 55);
      for (const [c, b] of [[tone('ink', 0.85), 2], [tone('amber', k), 0]])
        for (const side of [-1, 1]) {
          g.fillStyle = c;
          g.beginPath();
          g.moveTo(x + side * (w * 0.5 + b), y - ch / 2 - b);
          g.lineTo(x + side * (u * 0.55 - b), y - ch / 2 - b - side * ch * 0.6);
          g.lineTo(x + side * (u * 0.2 - b), y + ch / 2 + b - side * ch * 0.6);
          g.lineTo(x + side * (w * 0.5 + b), y + ch / 2 + b);
          g.closePath();
          g.fill();
        }
    } else {
      g.fillStyle = tone('ink', 0.78);
      g.fillRect(x - w / 2 - 2, y - ch / 2 - 2, w + 4, ch + 4);
      g.fillStyle = tone('paper');
      g.fillRect(x - (w / 2) * f.co, y - ch / 2, w * f.co, ch);
      if (h.numbers || this.app.settings.numbers) {
        g.fillStyle = tone('stamp');
        g.fillRect(x - w / 2, y + ch / 2 + 3, w * f.hp, Math.max(2, ch * 0.5));
      }
    }
    // A name is only news when it is new.
    const a = 1 - ease(1.1, 1.6, this.lock.t);
    if (a > 0) {
      g.globalAlpha = a * base;
      this.words(f.n, x, y - u * 1.05, u * 1.02, tone('paper'), { weight: 700 });
      g.globalAlpha = base;
    }
  }

  /** A great one watches one person at a time: a thin line of ink says whom. */
  watched(eye, dt) {
    const { g, u } = this;
    this.eye = Math.min(1, this.eye + dt * 5);
    const [x0, y0, x1, y1] = eye.line;
    const you = eye.k === 'you';
    const [ex, ey] = [x0 + (x1 - x0) * this.eye, y0 + (y1 - y0) * this.eye];
    const [mx, my] = [(x0 + ex) / 2, (y0 + ey) / 2 - u * 1.4];
    for (const [w, c] of [[u * 0.32, tone('paper', 0.4)], [u * (you ? 0.14 : 0.08), tone('ink')]]) {
      g.lineWidth = w;
      g.strokeStyle = c;
      g.beginPath();
      g.moveTo(x0, y0);
      g.quadraticCurveTo(mx, my, ex, ey);
      g.stroke();
    }
    g.fillStyle = you ? this.peril() : tone('ink');
    g.strokeStyle = tone('paper');
    g.lineWidth = u * 0.12;
    g.beginPath();
    g.arc(ex, ey, u * (you ? 0.34 : 0.24), 0, TAU);
    g.stroke();
    g.fill();
  }

  /** A blow from outside the picture: a splinter at the edge of one's eye, longer as it comes. */
  behind([a, k]) {
    const { g, u } = this;
    const r = Math.min(this.w, this.h) * 0.3;
    const s = u * (0.9 + 1.1 * k);
    g.save();
    g.translate(this.w / 2 + Math.sin(a) * r * 1.3, this.h / 2 - Math.cos(a) * r);
    g.rotate(a);
    g.globalAlpha = 0.4 + 0.6 * k;
    g.beginPath();
    g.moveTo(-s * 0.95, s * 0.35);
    g.lineTo(-s * 0.1, -s * 0.15);
    g.lineTo(s * 0.12, -s * 1.15);
    g.lineTo(s * 0.3, -s * 0.05);
    g.lineTo(s * 0.95, s * 0.3);
    g.lineTo(s * 0.05, s * 0.32);
    g.closePath();
    g.lineJoin = 'miter';
    g.lineWidth = u * 0.3;
    g.strokeStyle = tone('ink', 0.8);
    g.stroke();
    g.fillStyle = this.peril();
    g.fill();
    g.restore();
  }

  /** Whom one has an eye on: three pieces of a ring that never quite closes. */
  reticle([x, y]) {
    const { g, u } = this;
    const t = this.app.settings.still ? 0 : performance.now() / 1400;
    const r = u * 1.1;
    for (const [w, c] of [[u * 0.28, tone('ink', 0.55)], [u * 0.12, tone('paper')]]) {
      g.lineWidth = w;
      g.strokeStyle = c;
      for (const [from, long] of [[0.2, 1.5], [2.1, 0.9], [3.5, 1.9]]) {
        g.beginPath();
        g.arc(x, y, r, t + from, t + from + long);
        g.stroke();
      }
    }
    g.fillStyle = tone('paper');
    g.beginPath();
    g.arc(x, y, u * 0.13, 0, TAU);
    g.fill();
  }

  /** On glass a button says what can be done. This shows with what. */
  spot([x, y]) {
    const { g, u } = this;
    const r = u * 0.55;
    g.lineWidth = u * 0.16;
    g.strokeStyle = tone('ink', 0.6);
    g.fillStyle = tone('paper');
    g.beginPath();
    g.arc(x, y, r, 0, TAU);
    g.stroke();
    g.fill();
    g.beginPath();
    g.arc(x, y, r * 1.9, 0, TAU);
    g.lineWidth = Math.max(1, u * 0.1);
    g.strokeStyle = tone('paper', 0.8);
    g.stroke();
  }

  /** One word for a clean answer, big and flat, leaning with the blow. Numbers only for whoever wants them. */
  pop([x, y, d, t, kind, age, seed]) {
    const { g, u } = this;
    const base = g.globalAlpha;
    const own = POPS[kind];
    if (!own) {
      const n = NUMBERS[kind];
      if (!n || !this.app.settings.numbers) return;
      const k = 1 - (1 - clamp(age / 0.9)) ** 2.2;
      const s = u * n[0] * clamp(12 / d, 0.62, 1.2) * (1 + 0.6 * (1 - clamp(age / 0.13)) ** 2);
      g.globalAlpha = 1 - ease(0.7, 1.05, age);
      this.words(kind === 'heal' ? `+${t.replace(/^\+/, '')}` : t, x + (seed - 0.5) * u * 5 * k, y - u * (1.6 + seed) * k, s, tone(n[1]), { weight: 700 });
      g.globalAlpha = base;
      return;
    }
    const [high, color, long] = own;
    if (age > long) return;
    const punch = this.app.settings.still ? 1 : 1 + 0.55 * (1 - clamp(age / 0.09)) ** 2;
    let s = (this.h * high * punch) / 100;
    const most = this.w * (kind === 'entry' ? 0.4 : 0.2) * punch;
    s = Math.min(s, (most / length(t, 1)) * 1);
    const slope = 4 + seed * 4;
    g.globalAlpha = 1 - ease(long * 0.72, long, age);
    const o = { fill: kind === 'alert' ? this.peril() : tone(color), line: tone('ink'), align: 'center', lean: 8, thick: 10 };
    g.save();
    g.translate(x, y);
    g.rotate((-slope * Math.PI) / 180);
    // It breaks apart with the blow it belongs to.
    const slip = u * (kind === 'entry' ? 0.7 : 0.35) * ease(long * 0.45, long, age);
    if (slip > 0.3) {
      const w = length(t, s) / 2 + u * 3;
      for (const side of [-1, 1]) {
        g.save();
        g.beginPath();
        g.moveTo(u * 0.9, -s * 1.2);
        g.lineTo(-u * 0.3, -s * 0.1);
        g.lineTo(u * 0.4, s * 0.1);
        g.lineTo(-u * 0.8, s * 1.2);
        g.lineTo(side * w * 1.4, s * 1.2);
        g.lineTo(side * w * 1.4, -s * 1.2);
        g.closePath();
        g.clip();
        write(g, t, side * slip, s / 2 - side * slip * 0.6, s, o);
        g.restore();
      }
    } else write(g, t, 0, s / 2, s, o);
    g.restore();
    g.globalAlpha = base;
  }
}
