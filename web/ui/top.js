// The top of the desk, and the light that falls on it. The wood is drawn once for every size of the picture; the light
// lies over everything on it, paper included, and is multiplied with it, so that writing keeps its contrast.
import { luck } from '../crack.js';
import { Print } from '../ink.js';
import { rem } from './things.js';

const INK = '#14151f';
const canvas = (cls, w, h) => {
  const el = document.createElement('canvas');
  el.className = cls;
  el.setAttribute('aria-hidden', 'true');
  const px = rem() * Math.min(devicePixelRatio || 1, 2);
  [el.width, el.height] = [Math.round(w * px), Math.round(h * px)];
  const g = el.getContext('2d');
  g.scale(px, px);
  return [el, g];
};

/** Wood, and in the middle of it the blotter. All in rems, with the middle of the desk at 0, 0. */
export function wood(w, h, { blotter = [72, 41, 0.4], seed = 3 } = {}) {
  const [el, g] = canvas('wood', w, h);
  g.translate(w / 2, h / 2);
  const [a, b] = [w / 2, h / 2];
  const die = luck(seed);
  const l = g.createLinearGradient(-a, -b, a, b);
  l.addColorStop(0, '#ebc093');
  l.addColorStop(0.55, '#dfae7f');
  l.addColorStop(1, '#cf9a6d');
  g.fillStyle = l;
  g.fillRect(-a, -b, w, h);
  // Three boards, and in each the grain runs its own way.
  const boards = [-b - 1, -b + h * 0.31, -b + h * 0.68, b + 1];
  for (let k = 0; k < 3; k++) {
    const [y0, y1] = [boards[k], boards[k + 1]];
    g.save();
    g.beginPath();
    g.rect(-a, y0, w, y1 - y0);
    g.clip();
    g.fillStyle = ['rgb(255 236 200 / .16)', 'rgb(140 70 40 / .05)', 'rgb(255 226 180 / .1)'][k];
    g.fillRect(-a, y0, w, y1 - y0);
    const eye = [-a + w * (0.12 + 0.76 * die()), y0 + (y1 - y0) * (0.3 + 0.4 * die())];
    for (let y = y0 - 2; y < y1 + 2; y += 0.55 + die() * 1.1) {
      g.strokeStyle = `rgb(150 82 44 / ${(0.12 + 0.22 * die()).toFixed(3)})`;
      g.lineWidth = 0.05 + 0.13 * die() ** 2;
      g.beginPath();
      const [p, q] = [die() * 6, die() * 6];
      for (let x = -a; x <= a + 1; x += 1.5) {
        // The lines part around a knot and close again behind it.
        const far = Math.exp(-(((x - eye[0]) / 7) ** 2));
        const push = Math.sign(y - eye[1] || 1) * far * 1.7 * Math.exp(-(((y - eye[1]) / 3.4) ** 2));
        const v = y + push + 0.16 * Math.sin(x * 0.09 + p) + 0.07 * Math.sin(x * 0.31 + q);
        if (x === -a) g.moveTo(x, v);
        else g.lineTo(x, v);
      }
      g.stroke();
    }
    for (let i = 0; i < 4; i++) {
      g.strokeStyle = `rgb(128 66 36 / ${0.5 - i * 0.08})`;
      g.lineWidth = 0.1;
      g.beginPath();
      g.ellipse(eye[0], eye[1], 0.45 + i * 0.6, 0.2 + i * 0.32, 0, 0, 7);
      g.stroke();
    }
    g.restore();
    if (!k) continue;
    g.fillStyle = 'rgb(96 48 30 / .8)';
    g.fillRect(-a, y0 - 0.05, w, 0.1);
    g.fillStyle = 'rgb(255 238 208 / .5)';
    g.fillRect(-a, y0 + 0.05, w, 0.08);
  }
  mat(g, blotter);
  return el;
}

/** Blotting paper in leather. It has seen a few stamps, all of them the wrong way round. */
function mat(g, [w, h, y]) {
  const [a, b] = [w / 2, h / 2];
  g.save();
  g.translate(0, y);
  g.save();
  g.shadowColor = 'rgb(50 24 10 / .5)';
  g.shadowBlur = 14;
  g.shadowOffsetX = 6;
  g.shadowOffsetY = 9;
  g.fillStyle = '#2e4f52';
  g.beginPath();
  g.roundRect(-a, -b, w, h, 1.1);
  g.fill();
  g.restore();
  g.strokeStyle = INK;
  g.lineWidth = 0.15;
  g.beginPath();
  g.roundRect(-a, -b, w, h, 1.1);
  g.stroke();
  const l = g.createLinearGradient(-a, -b, a, b);
  l.addColorStop(0, '#6a9896');
  l.addColorStop(1, '#4f7d7f');
  g.fillStyle = l;
  g.beginPath();
  g.rect(-a + 0.95, -b + 0.95, w - 1.9, h - 1.9);
  g.fill();
  g.lineWidth = 0.09;
  g.stroke();
  // The first light catches the upper edge of the leather.
  g.strokeStyle = 'rgb(255 255 255 / .2)';
  g.lineWidth = 0.12;
  g.beginPath();
  g.moveTo(-a + 1.2, -b + 0.24);
  g.lineTo(a - 1.2, -b + 0.24);
  g.stroke();
  const die = luck(8);
  g.fillStyle = 'rgb(20 44 48 / .1)';
  for (let i = 0; i < 1500; i++) g.fillRect(-a + 1 + die() * (w - 2), -b + 1 + die() * (h - 2), 0.09, 0.09);
  // What earlier cases have left on it.
  g.save();
  g.beginPath();
  g.rect(-a + 1, -b + 1, w - 2, h - 2);
  g.clip();
  g.globalCompositeOperation = 'multiply';
  for (const [word, kind, x, v, turn, seed] of [['Breach', 'red', -a + 9, b - 5, 0.05, 3], ['Breach', 'red', a - 10, -b + 5.2, -0.04, 9], ['Breach', 'red', 1.5, b - 3.6, 0.02, 5], ['Kept', 'green', a - 8, b - 6, -0.03, 4]]) {
    const p = new Print(word, kind, { seed, press: 0.62, high: 4.6 }).dry();
    g.save();
    g.translate(x, v);
    g.rotate(turn);
    g.scale(-1, 1);
    g.globalAlpha = 0.24;
    g.drawImage(p.el, -(p.wide + 1.1) / 2, -(p.high + 1.1) / 2, p.wide + 1.1, p.high + 1.1);
    g.restore();
  }
  g.strokeStyle = 'rgb(60 30 16 / .2)';
  g.lineWidth = 0.26;
  g.beginPath();
  g.arc(a - 3.5, -b + 11, 2.3, 0.4, 5.9);
  g.stroke();
  g.restore();
  // Leather corners, sewn on.
  for (const [i, j] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) {
    g.save();
    g.scale(i, j);
    g.beginPath();
    g.moveTo(a - 6.2, b);
    g.lineTo(a, b - 6.2);
    g.lineTo(a, b - 1.1);
    g.arcTo(a, b, a - 1.1, b, 1.1);
    g.closePath();
    g.fillStyle = i + j < 0 ? '#3f6769' : '#34595c';
    g.fill();
    g.strokeStyle = INK;
    g.lineWidth = 0.13;
    g.stroke();
    g.strokeStyle = 'rgb(236 220 184 / .75)';
    g.lineWidth = 0.1;
    g.setLineDash([0.45, 0.32]);
    g.beginPath();
    g.moveTo(a - 5.2, b - 0.5);
    g.lineTo(a - 0.5, b - 5.2);
    g.stroke();
    g.restore();
  }
  g.restore();
}

// ------------------------------------------------------------ Light

/** `shade`: whatever is not in the light. `sun`: whatever is. `panes`: how the window falls onto the desk, or nothing. */
export const MOODS = {
  mon: { shade: '#dfe3ea', sun: '#f3f6f8', panes: { x: -46, y: -30, w: 13, h: 23, gap: 2.4, n: 4, skew: 0.5, soft: 1.5 } },
  tue: { shade: '#d5d8ea', sun: '#ffffff', panes: { x: -52, y: -30, w: 12, h: 21, gap: 1.7, n: 5, skew: 0.62, soft: 0.2 } },
  wed: { shade: '#8690b4', torch: true },
  thu: { shade: '#d8d9ee', sun: '#fffdf4', panes: { x: -30, y: -32, w: 14, h: 24, gap: 1.6, n: 4, skew: 0.36, soft: 0.16 }, leaves: true },
  fri: { shade: '#cbb4c4', sun: '#ffebc6', panes: { x: -60, y: -19, w: 23, h: 14, gap: 2, n: 4, skew: 1.25, soft: 0.22 } },
  file: { shade: '#ae95b2', sun: '#ffd0a0', panes: { x: -64, y: -6, w: 27, h: 11, gap: 2, n: 4, skew: 1.7, soft: 0.3 } },
  free: { shade: '#7d7fa6', lamp: true },
};
/** Paints it for a picture `w` by `h` rems. */
export function light(mood, w, h) {
  const m = MOODS[mood] ?? MOODS.tue;
  const [el, g] = canvas('light', w, h);
  g.translate(w / 2, h / 2);
  g.fillStyle = m.shade;
  g.fillRect(-w / 2, -h / 2, w, h);
  if (m.lamp) {
    // One lamp, upper left, and nobody else on the floor.
    const l = g.createRadialGradient(-6, -5, 6, -4, -2, Math.max(w, h) * 0.62);
    l.addColorStop(0, '#fff4da');
    l.addColorStop(0.5, '#ffe3b4');
    l.addColorStop(0.62, '#e8bd97');
    l.addColorStop(1, 'rgb(125 127 166 / 0)');
    g.fillStyle = l;
    g.fillRect(-w / 2, -h / 2, w, h);
  }
  if (m.panes) panes(g, m, w, h);
  // It is always a little darker at the edges, or one would look at the edges.
  const v = g.createRadialGradient(0, 0, Math.min(w, h) * 0.42, 0, 0, Math.hypot(w, h) * 0.56);
  v.addColorStop(0, 'rgb(70 50 90 / 0)');
  v.addColorStop(1, 'rgb(70 50 90 / .34)');
  g.fillStyle = v;
  g.fillRect(-w / 2, -h / 2, w, h);
  return el;
}
/** A window with a cross in it, laid over on its side by the sun. */
function panes(g, { sun, panes: p, leaves }, w, h) {
  const k = g.getTransform().a;
  const far = 20000;
  g.save();
  g.beginPath();
  g.rect(-w / 2, -h / 2, w, h);
  g.clip();
  // Drawn far away, and only its soft shadow falls here. Not every browser can blur.
  g.shadowColor = sun;
  g.shadowBlur = p.soft * k * 2;
  g.shadowOffsetX = far;
  g.fillStyle = sun;
  g.translate(-far / k, 0);
  const quad = (x, y, a, b) => {
    g.beginPath();
    g.moveTo(x + y * p.skew, y);
    g.lineTo(x + a + y * p.skew, y);
    g.lineTo(x + a + (y + b) * p.skew, y + b);
    g.lineTo(x + (y + b) * p.skew, y + b);
    g.closePath();
    g.fill();
  };
  for (let i = 0; i < p.n; i++) {
    const x = p.x + i * (2 * p.w + 9);
    for (let c = 0; c < 2; c++) for (let r = 0; r < 3; r++) quad(x + c * (p.w + p.gap * 0.45), p.y + r * (p.h + p.gap * 0.5), p.w, p.h);
  }
  g.restore();
  if (!leaves) return;
  // Somebody has put a plant on the sill, and it is doing well.
  g.save();
  g.shadowColor = MOODS.thu.shade;
  g.shadowBlur = 0.5 * k;
  g.shadowOffsetX = far;
  g.fillStyle = '#000';
  g.translate(-far / k, 0);
  const die = luck(31);
  for (const [x, y, turn, long] of [[-20, -27, 0.5, 13], [-13, -29, 0.95, 11], [-25, -23, 0.15, 12], [-6, -28, 1.3, 9], [38, -29, 1.9, 12], [44, -24, 2.3, 13], [33, -30, 1.45, 9]]) {
    g.save();
    g.translate(x, y);
    g.rotate(turn);
    for (let i = 0; i < 9; i++) {
      const t = i / 8;
      const s = i % 2 ? 1 : -1;
      g.beginPath();
      g.ellipse(t * long, s * (0.95 - 0.4 * t), 1.7 - 0.8 * t, 0.62 - 0.22 * t, s * (0.75 - 0.3 * t) + die() * 0.2, 0, 7);
      g.fill();
    }
    g.fillRect(0, -0.09, long, 0.18);
    g.restore();
  }
  g.restore();
}
