// The map: one sheet of paper that has been in a pocket for a week. The engine draws the land; what is done here is
// what somebody has made of it with a pen. Where one has been it is drawn, elsewhere the sheet is blank, with a question
// mark in pencil. The sky's crack goes through the paper as well. From Thursday on somebody has rubbed a piece of it out.
import { fracture, luck, points } from '../crack.js';
import { face } from '../faces.js';
import { hand } from '../hand.js';
import { icon } from '../icons.js';
import { keyed, touched } from '../keys.js';
import { ragged } from '../paper.js';
import { GONE, attr, calm, clamp, ease, esc, feet, make, shut } from '../parts.js';
import { PLACES, cypress, post, rose } from './places.js';

/** How fine the drawing is, and the net on which it is decided how much of it there is. */
const FINE = 1280;
const NET = 340;
/** What one thinks of a place, if nobody has anything better to say. */
const SAID = {
  Landfall: 'Where everybody falls out.', Tollbridge: 'None shall pass who has not paid. Some have.', Threshold: 'Bed, breakfast, and a very small hammer.', Paperwood: 'Some of it is still legible.',
  'The Cut': 'No witnesses, they say. Who says?', 'The Archive': 'Every oath ever sworn. It closes on time.', 'The Long Avenue': 'He is on duty.', "World's End": 'The land stops here. So does he.',
};
/** The piece that is missing, if the core does not say which. */
const RUBBED = [212, -330, 96];

/** The land as the engine draws it, once for all. */
let raw = null;
const land = (game) => (raw ??= game.chart(FINE));
/** What was on the sheet the last time it was opened. Whatever is new is drawn while one looks. */
let known = null;

/** A small picture in the coordinates of the land, for deciding things. */
function net(m, draw) {
  const c = document.createElement('canvas');
  c.width = c.height = NET;
  const g = c.getContext('2d', { willReadFrequently: true });
  g.fillStyle = '#000';
  g.fillRect(0, 0, NET, NET);
  g.scale(NET / m.side, NET / m.side);
  g.translate(-m.x0, -m.z0);
  g.lineCap = g.lineJoin = 'round';
  draw(g);
  const { data } = g.getImageData(0, 0, NET, NET);
  return Float32Array.from({ length: NET * NET }, (_, i) => data[i * 4] / 255);
}
const track = (g, pts) => {
  g.beginPath();
  pts.forEach(([x, z], i) => (i ? g.lineTo(x, z) : g.moveTo(x, z)));
  if (pts.length === 1) g.lineTo(pts[0][0] + 0.1, pts[0][1]);
};
/** From white in the middle to nothing at `r`, along a way. */
const soft = (g, pts, r) => {
  g.globalCompositeOperation = 'lighten';
  for (let i = 1; i <= 12; i++) {
    const v = Math.round((i / 12) * 255);
    g.strokeStyle = `rgb(${v} ${v} ${v})`;
    g.lineWidth = r * 2.5 * (1 - (i / 12) * 0.62);
    track(g, pts);
    g.stroke();
  }
};
/** The way an eraser goes: there and back, there and back. */
const zigzag = ([x, z, r]) => Array.from({ length: 15 }, (_, i) => [x + (i % 2 ? 1 : -1) * r * (0.62 + 0.3 * Math.sin(i * 2.1)) * Math.sin(((i + 1.5) / 17) * Math.PI) ** 0.5, z + r * (-0.78 + (i / 14) * 1.56) + (i % 2 ? -0.13 : 0.13) * r]);

/** The drawing, as far as it has got: colour and line where one has been, lines alone at the edge, then nothing. */
function paint(game, m, gone, day) {
  const src = land(game);
  const die = luck(77);
  // Two sizes of chance, so that the edge of what is drawn is nobody's circle.
  const chance = (n) => {
    const t = Float32Array.from({ length: (n + 2) * (n + 2) }, () => die() * 2 - 1);
    return (i, j) => {
      const [u, v] = [(i / NET) * n, (j / NET) * n];
      const [a, b] = [u | 0, v | 0];
      const [s, w] = [ease(0, 1, u - a), ease(0, 1, v - b)];
      const k = b * (n + 2) + a;
      return (t[k] * (1 - s) + t[k + 1] * s) * (1 - w) + (t[k + n + 2] * (1 - s) + t[k + n + 3] * s) * w;
    };
  };
  const [coarse, fine] = [chance(44), chance(130)];
  const much = net(m, (g) => {
    for (const k of m.marks) {
      if (k.k !== 'name' || !k.on) continue;
      const p = PLACES[k.t];
      soft(g, p?.along ?? [[k.x, k.z]], p?.r ?? 115);
    }
    if (m.trail.length) soft(g, m.trail, 62);
    if (!m.inside) soft(g, [[m.x, m.z]], 95);
    if (gone) soft(g, [[gone[0], gone[1]]], gone[2] * 1.9);
  });
  for (let j = 0; j < NET; j++)
    for (let i = 0; i < NET; i++) {
      const o = j * NET + i;
      // The engine's land has an edge, and nobody should see it.
      const rim = ease(0, 9, Math.min(i, j, NET - 1 - i, NET - 1 - j));
      much[o] = much[o] > 0.02 ? (much[o] + coarse(i, j) * 0.17 + fine(i, j) * 0.09) * rim : 0;
    }
  const rubbed = gone && net(m, (g) => {
    const way = zigzag(gone);
    for (const [w, v] of [[0.34, 130], [0.27, 220], [0.2, 255]]) {
      g.strokeStyle = `rgb(${v} ${v} ${v})`;
      g.lineWidth = gone[2] * w;
      track(g, way);
      g.stroke();
    }
  });
  const c = document.createElement('canvas');
  c.width = c.height = FINE;
  const g = c.getContext('2d');
  const img = g.createImageData(FINE, FINE);
  const out = img.data;
  const at = (f, u, v) => {
    const [a, b] = [Math.min(NET - 2, u | 0), Math.min(NET - 2, v | 0)];
    const [s, w] = [u - a, v - b];
    const k = b * NET + a;
    return (f[k] * (1 - s) + f[k + 1] * s) * (1 - w) + (f[k + NET] * (1 - s) + f[k + NET + 1] * s) * w;
  };
  // The engine's paper is taken out of it again, because it lies on ours.
  const paper = [236, 228, 213];
  for (let j = 0; j < FINE; j++)
    for (let i = 0; i < FINE; i++) {
      const o = (j * FINE + i) * 4;
      const [u, v] = [(i / FINE) * NET, (j / FINE) * NET];
      const f = at(much, u, v);
      out[o + 3] = 255;
      if (f < 0.3) {
        out[o] = out[o + 1] = out[o + 2] = 255;
        continue;
      }
      const r = Math.min(1, src[o] / paper[0]);
      const e = Math.min(1, src[o + 1] / paper[1]);
      const b = Math.min(1, src[o + 2] / paper[2]);
      const line = ease(0.07, 0.3, 1 - (r * 0.3 + e * 0.6 + b * 0.1)) * 0.5;
      const come = ease(0.3, 0.42, f);
      const full = ease(0.46, 0.62, f);
      const q = rubbed ? at(rubbed, u, v) : 0;
      // What an eraser leaves is paper, a little grey, and all of it in one direction.
      const grey = q ? 1 - q * (0.05 + 0.13 * ease(-0.2, 0.7, fine((i * 0.03 + j * 0.004) % NET, (j * 0.42) % NET))) : 1;
      const put = (x, pencil) => {
        const y = 1 + (pencil + (x - pencil) * full - 1) * come;
        return 255 * (y + (1 - y) * q * 0.9) * grey;
      };
      if (day) {
        // A ballpoint knows one colour, and presses harder where it is dark.
        const dark = Math.min(1, (1 - (r * 0.3 + e * 0.6 + b * 0.1)) * 1.5);
        out[o] = put(1 - dark * 0.86, 1 - line * 1.2);
        out[o + 1] = put(1 - dark * 0.74, 1 - line);
        out[o + 2] = put(1 - dark * 0.42, 1 - line * 0.5);
        continue;
      }
      out[o] = put(r, 1 - line * 0.86);
      out[o + 1] = put(e, 1 - line * 0.92);
      out[o + 2] = put(b, 1 - line);
    }
  g.putImageData(img, 0, 0);
  return c;
}

/** Another sky behind the paper. It comes down over World's End. */
function tear() {
  const { main, twigs } = fracture(64, [452, -712], [596, 78], { jag: 19, bits: 12, twigs: 5, reach: 84 });
  const die = luck(12);
  const edge = (side, more) => main.map(([x, z], i) => [x + side * ((1 - i / 12) ** 0.7 * 25 * (0.8 + 0.4 * die()) + (i < 12 ? more : 0)), z]);
  const ring = (more) => {
    const [a, b] = [edge(-1, more), edge(1, more)];
    return points([...a, ...b.reverse()]);
  };
  const inner = ring(0);
  const stars = Array.from({ length: 70 }, () => `<circle cx="${(400 + 230 * die()).toFixed(1)}" cy="${(-690 + 700 * die()).toFixed(1)}" r="${(0.7 + 1.5 * die() ** 3).toFixed(2)}"/>`).join('');
  return `<defs><linearGradient id="mp-sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0f1030"/><stop offset=".6" stop-color="#2c2766"/><stop offset="1" stop-color="#7c6be0"/></linearGradient><linearGradient id="mp-rim" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="rgb(var(--cyan))"/><stop offset="1" stop-color="rgb(var(--violet))"/></linearGradient><clipPath id="mp-in"><polygon points="${inner}"/></clipPath></defs>
    <g class="tear"><polygon class="fibre" points="${ring(5)}"/>${twigs.map((t) => `<polyline class="rip" points="${points(t)}"/>`).join('')}<polygon points="${inner}" fill="url(#mp-sky)"/><g clip-path="url(#mp-in)" fill="#fff">${stars}</g><polygon class="rim" points="${inner}"/></g>`;
}
/** Two rows of lamps, and black cypresses between them. */
function avenue([[x0, z0], [x1, z1]], lit) {
  const l = Math.hypot(x1 - x0, z1 - z0);
  const [ux, uz] = [(x1 - x0) / l, (z1 - z0) / l];
  let out = `<path class="ln street" pathLength="1" d="M${x0 + uz * 9} ${z0 - ux * 9}L${x1 + uz * 9} ${z1 - ux * 9}M${x0 - uz * 9} ${z0 + ux * 9}L${x1 - uz * 9} ${z1 + ux * 9}"/>`;
  for (const side of [-1, 1])
    for (let d = 26, i = 0; d < l - 34; d += 27, i++) {
      const [x, z] = [x0 + ux * d - uz * side * 17, z0 + uz * d + ux * side * 17];
      out += i % 2 ? cypress(x, z + 3, 0.62) : post(x, z + 3, 0.78, lit);
    }
  return out;
}
/** What it has not quite got: three roofs, a well, and somebody's washing. */
const ghost = ([x, z, r]) => `<g class="ghost-of" transform="translate(${x} ${z}) scale(${(r / 62).toFixed(2)})"><path d="M-46 14V-4L-32-18-18-4V14ZM-12 24V2L6-15 24 2V24ZM30 12V-6L42-18 54-6V12ZM-36 14V4h7V14M2 24V11h8V24M39 12V3h6V12M-18-2C-14 4-8 4-4-2M26 18a7 4 0 1 0 14 0a7 4 0 1 0-14 0M27 18V8M39 18V8M25 8L33 1 41 8Z"/></g>`;
/** What an eraser drops. */
const crumbs = ([x, z, r]) => {
  const die = luck(5);
  return Array.from({ length: 16 }, () => {
    const [a, b] = [x + (die() - 0.35) * r * 1.9, z + r * (0.55 + 0.75 * die())];
    const [u, v] = [(die() - 0.5) * 13, (die() - 0.5) * 6];
    const d = `M${a.toFixed(1)} ${b.toFixed(1)}q${(u * 0.5 + v).toFixed(1)} ${(v - 3).toFixed(1)} ${u.toFixed(1)} ${v.toFixed(1)}`;
    return `<path class="under" d="${d}"/><path class="crumb" d="${d}"/>`;
  }).join('');
};

const LEGEND = {
  me: ['me', 'You'],
  trail: ['way', 'The way you came'],
  goal: ['goal', 'Where to'],
  blank: ['ask', 'Not seen yet'],
  inn: ['inn', 'A bed'],
  tear: ['tear', 'A tear in the sky'],
  person: ['person', 'Somebody'],
};
const arrow = '<svg class="dart" viewBox="-14 -16 28 32" aria-hidden="true"><path d="M0-14 12 12 0 6-12 12Z"/><path class="fold" d="M0-14V6L12 12Z"/></svg>';
const circle = '<svg class="round-it" viewBox="0 0 100 70" aria-hidden="true"><path pathLength="1" d="M61 5C28-1 5 13 4 36S30 66 56 65 97 51 95 30 73 2 43 8"/></svg>';

export default function map(ui) {
  const { app } = ui;
  const m = ui.ask('map');
  if (!m) return null;
  const day = app.skin === 'day';
  const { h } = app;
  const still = () => calm.matches || !!app.settings.still;
  const gone = m.gone ?? ((h.name ?? '').includes(GONE) ? RUBBED : null);
  const names = m.marks.filter((k) => k.k === 'name');
  const fresh = (k) => known && k.on && !known.has(k.t);
  const at = (x, z) => [((x - m.x0) / m.side) * 100, ((z - m.z0) / m.side) * 100];
  const pos = (x, z) => {
    const [a, b] = at(x, z);
    return `left:${a.toFixed(2)}%;top:${b.toFixed(2)}%`;
  };
  const saidOf = (k) => k.s ?? SAID[k.t.replace('\u2019', "'")] ?? '';

  // ---------------------------------------------------------- What lies on the land

  const drawnAt = (k) => {
    const p = PLACES[k.t];
    if (!p || !k.on) return '';
    const cls = `drawing ${fresh(k) ? 'fresh' : ''}`;
    if (p.along) return `<g class="${cls}">${avenue(p.along, true)}</g>`;
    return `<g class="${cls}" transform="translate(${k.x - 60 * 1.12} ${k.z - 74 * 1.12}) scale(1.12)">${p.art()}</g>`;
  };
  const grid = Array.from({ length: 6 }, (_, i) => -500 + i * 200).map((v) => `M${v} ${m.z0}V${m.z0 + m.side}M${m.x0} ${v}H${m.x0 + m.side}`).join('');
  const overlay = `<svg class="over-land" viewBox="${m.x0} ${m.z0} ${m.side} ${m.side}" aria-hidden="true"><path class="grid" d="${grid}"/><g transform="translate(512 398) scale(.72)">${rose}</g>
    ${names.filter((k) => PLACES[k.t]?.along).map(drawnAt).join('')}${m.trail.length > 1 ? `<polyline class="trail ${still() ? '' : 'goes'}" pathLength="1" points="${points(m.trail)}"/>` : ''}
    ${names.filter((k) => !PLACES[k.t]?.along).sort((a, b) => a.z - b.z).map(drawnAt).join('')}${gone ? ghost(gone) + crumbs(gone) : ''}${tear()}</svg>`;
  const mark = (k, i) => {
    const p = PLACES[k.t];
    if (k.k === 'name') return k.on ? `<div class="spot placename ${p?.along ? 'street' : ''} ${fresh(k) ? 'fresh' : ''}" tabindex="0" data-i="${i}" style="${pos(k.x, k.z + (p?.along ? 46 : 24))}"><span>${day ? hand(k.t) : esc(k.t)}</span></div>` : `<div class="spot unseen" tabindex="0" data-i="${i}" role="img" aria-label="Not seen yet" style="${pos(k.x, k.z)}"><svg viewBox="0 0 40 56" aria-hidden="true"><path d="M8 17C7 4 33 1 33 15 33 27 19 25 19 38M18.500 49l.8 1"/></svg></div>`;
    if (k.k === 'goal') return `<div class="spot goal" tabindex="0" data-i="${i}" role="img" aria-label="${attr(k.t)}" style="${pos(k.x, k.z)}">${circle}</div>`;
    if (k.k === 'person') return `<div class="spot person" tabindex="0" data-i="${i}" style="${pos(k.x, k.z)}"><i class="pin"></i>${k.who ? face(k.who, k.t) : ''}<em>${esc(k.t)}</em></div>`;
    return `<div class="spot ${k.k === 'inn' ? 'inn' : 'torn-sky'}" tabindex="0" data-i="${i}" role="img" aria-label="${attr(k.t)}" style="${pos(k.x, k.z)}">${icon(k.k)}</div>`;
  };
  const kinds = new Set(m.marks.map((k) => (k.k === 'name' ? (k.on ? 'name' : 'blank') : k.k)));
  if (!m.inside) kinds.add('me');
  if (m.trail.length > 1) kinds.add('trail');
  const count = names.filter((k) => k.on).length;
  const goal = h.goal?.t;
  const el = make(
    'atlas',
    `<div class="sheet-of-land">${day ? `<div class="behind" aria-hidden="true"><b>Form 14b</b>${'<i></i>'.repeat(9)}</div>` : ''}<aside class="legend"><h1>${day ? hand('The Marches') : 'The Marches'}</h1><p class="by">${day ? 'From memory, on the back of form 14b.' : 'Drawn on foot, and mostly at a run.'}</p>
      <div class="told"></div>${day ? '' : `<div class="voice v-addie">${icon('crane')}<p>No relation.</p></div>`}
      <ul class="signs">${Object.entries(LEGEND).filter(([k]) => kinds.has(k)).map(([, [cls, t]]) => `<li><span class="sign s-${cls}">${cls === 'me' ? arrow : cls === 'goal' ? circle : cls === 'way' ? '<i></i>' : cls === 'ask' ? '?' : cls === 'person' ? '<i class="pin"></i>' : icon(cls)}</span>${t}</li>`).join('')}</ul>
      <p class="count"><b>${count}</b> of ${names.length} seen. ${gone ? 'You had counted one more.' : count === names.length ? 'So that is all of it.' : 'The rest is paper.'}</p>
      <div class="paces" aria-hidden="true"><i></i><i></i><i></i><i></i><span>0</span><span>200 paces</span></div>
      <footer>${feet(['Q', 'LB', ''], ['E', 'RB', 'Closer'], ['Esc', 'B', 'Fold it up'])}</footer></aside>
    <div class="neat"><div class="window"><div class="land"><canvas class="blank" width="8" height="8"></canvas>${overlay}${m.marks.map(mark).join('')}
      ${m.inside ? '' : `<div class="spot me" style="${pos(m.x, m.z)}"><span style="rotate:${((-m.yaw * 180) / Math.PI).toFixed(1)}deg">${arrow}</span></div>`}</div></div>
      <div class="closer"><button tabindex="-1" data-zoom="1.5" aria-label="Closer">${icon('plus')}</button><button tabindex="-1" data-zoom="0.66" aria-label="Further away">${icon('minus')}</button></div></div>${shut}</div>`
  );
  const $ = (s) => el.querySelector(s);
  const [box, ground, told] = [$('.window'), $('.land'), $('.told')];
  $('.sheet-of-land').style.clipPath = ragged(day ? 6 : 31, day ? 0.05 : 0.28, 'trbl', 34);

  // ---------------------------------------------------------- What stands beside it

  const tell = (i) => {
    const k = m.marks[i];
    if (k?.k === 'name' && !k.on) return void (told.innerHTML = '<h2>Paper</h2><p>There is something here. Nobody has told you what.</p>');
    if (k && k.k !== 'goal') return void (told.innerHTML = `<h2>${esc(k.t)}</h2><p>${esc(saidOf(k))}</p>`);
    told.innerHTML = `<h2>${esc(m.t)}</h2><p>${day ? 'It is not on here. Few people have noticed.' : m.inside ? 'Underneath this, somewhere.' : esc(m.sub || SAID[m.t] || '')}</p>${goal && !day ? `<h4>Now</h4><p class="to-do">${hand(keyed(goal).replaceAll('*', ''))}</p>` : ''}`;
  };

  // ---------------------------------------------------------- Closer, and moved about

  const start = document.body.classList.contains('low') ? 1.5 : 0;
  /** What is in the middle, in shares of the land, and how close one is: at 1 it is as wide as the window. `to` is where that is going. */
  const view = { z: 1, x: 0.5, y: 0.437 };
  const to = { ...view };
  /** From the gate of the Archive down to the meadow: everything there is can be seen at once. */
  const least = () => clamp((box.clientHeight / box.clientWidth) * 1.3, 0.7, 1);
  const limit = (v) => {
    const { clientWidth: w, clientHeight: ht } = box;
    const [rx, ry] = [0.5 / v.z, (0.5 * ht) / (w * v.z || 1)];
    v.x = clamp(v.x, Math.min(0.5, rx), Math.max(0.5, 1 - rx));
    v.y = clamp(v.y, Math.min(0.5, ry), Math.max(0.5, 1 - ry));
  };
  const place = () => {
    const { clientWidth: w, clientHeight: ht } = box;
    const side = w * view.z;
    Object.assign(ground.style, { width: `${side.toFixed(1)}px`, height: `${side.toFixed(1)}px`, left: `${(w / 2 - view.x * side).toFixed(1)}px`, top: `${(ht / 2 - view.y * side).toFixed(1)}px` });
    el.classList.toggle('near', view.z > 1.9);
  };
  const zoom = (by, x = 0.5, y = 0.5) => {
    const z = clamp(to.z * by, least(), 3.4);
    const k = box.clientHeight / box.clientWidth;
    // What is under the pointer stays there.
    to.x += (x - 0.5) * (1 / to.z - 1 / z);
    to.y += (y - 0.5) * k * (1 / to.z - 1 / z);
    to.z = z;
    limit(to);
    if (still()) Object.assign(view, to);
  };
  /** Moves it so that a point is in the picture. */
  const show = (x, z) => {
    const [a, b] = at(x, z).map((v) => v / 100);
    if (to.z > least() + 0.05) [to.x, to.y] = [a, b];
    limit(to);
  };
  if (start && !m.inside) [view.x, view.y] = at(m.x, m.z).map((v) => v / 100);

  box.addEventListener(
    'wheel',
    (e) => {
      const r = box.getBoundingClientRect();
      zoom(e.deltaY < 0 ? 1.25 : 0.8, (e.clientX - r.left) / r.width, (e.clientY - r.top) / r.height);
    },
    { passive: true }
  );
  /** Whoever holds the paper: one mouse, or a finger or two. */
  const holds = new Map();
  let moved = 0;
  box.addEventListener('pointerdown', (e) => {
    if (e.button) return;
    moved = 0;
    holds.set(e.pointerId, [e.clientX, e.clientY]);
  });
  el.addEventListener('pointermove', (e) => {
    const was = holds.get(e.pointerId);
    if (!was) return;
    if (!(e.buttons & 1)) return void holds.delete(e.pointerId);
    const now = [e.clientX, e.clientY];
    moved += Math.hypot(now[0] - was[0], now[1] - was[1]);
    holds.set(e.pointerId, now);
    const other = [...holds].find(([id]) => id !== e.pointerId)?.[1];
    if (other) {
      const r = box.getBoundingClientRect();
      const far = (p) => Math.max(24, Math.hypot(p[0] - other[0], p[1] - other[1]));
      zoom(far(now) / far(was), ((now[0] + other[0]) / 2 - r.left) / r.width, ((now[1] + other[1]) / 2 - r.top) / r.height);
    }
    // Two fingers carry half of it each. The paper sticks to the hand.
    const w = box.clientWidth * to.z * (other ? 2 : 1);
    to.x -= (now[0] - was[0]) / w;
    to.y -= (now[1] - was[1]) / w;
    limit(to);
    Object.assign(view, to);
    el.classList.add('held');
  });
  for (const t of ['pointerup', 'pointercancel'])
    el.addEventListener(t, (e) => {
      holds.delete(e.pointerId);
      if (!holds.size) el.classList.remove('held');
    });
  el.addEventListener('click', (e) => {
    if (e.target === el) return ui.close();
    const by = e.target.closest('[data-zoom]');
    if (by) {
      if (to.z < 1.01 && !m.inside) [to.x, to.y] = at(m.x, m.z).map((v) => v / 100);
      app.sound.play('point', 0.3);
      return zoom(+by.dataset.zoom);
    }
    // A finger has no cursor: a tap is what a look is otherwise.
    const s = moved < 8 && e.target.closest('[data-i]');
    if (touched()) {
      el.querySelector('.spot.sel')?.classList.remove('sel');
      if (s) s.classList.add('sel');
      tell(s ? +s.dataset.i : -1);
    }
  });
  el.addEventListener('focusin', (e) => {
    const i = e.target.dataset.i;
    tell(i === undefined ? -1 : +i);
    if (i !== undefined && !touched() && !e.target.matches(':hover')) show(m.marks[i].x, m.marks[i].z);
  });

  // ---------------------------------------------------------- And now it is drawn

  tell(-1);
  requestAnimationFrame(() => {
    view.z = start || least();
    limit(view);
    Object.assign(to, view);
    place();
  });
  // The sheet is there at once, and what is on it a moment later. The engine has to look at a lot of land.
  const ink = setTimeout(() => {
    try {
      const c = paint(app.game, m, gone, day);
      c.className = 'inked';
      $('.land canvas').replaceWith(c);
    } catch (e) {
      console.error('Nobody could draw the land:', e);
    }
  }, 30);
  known = new Set(names.filter((k) => k.on).map((k) => k.t));
  app.sound.play('paper', 0.7);
  if (names.some(fresh)) app.sound.play('pen_stroke', 0.5);

  return {
    el,
    also: ['map'],
    // There is nothing to choose on a map. The cursor comes with the first arrow key.
    focus() {},
    step(dt) {
      const k = 1 - Math.exp(-dt * 14);
      let far = 0;
      for (const a of ['z', 'x', 'y']) {
        far += Math.abs(to[a] - view[a]);
        view[a] += (to[a] - view[a]) * k;
      }
      if (far > 1e-5 || box.clientWidth !== place.was) place();
      place.was = box.clientWidth;
    },
    key(e) {
      const by = { KeyE: 1.35, KeyQ: 1 / 1.35, Equal: 1.35, NumpadAdd: 1.35, Minus: 1 / 1.35, NumpadSubtract: 1 / 1.35 }[e.code];
      if (!by) return false;
      const x = document.activeElement?.dataset?.i;
      if (to.z < 1.01 && by > 1) {
        const k = x !== undefined ? m.marks[x] : m.inside ? null : m;
        if (k) [to.x, to.y] = at(k.x, k.z).map((v) => v / 100);
      }
      zoom(by);
      return true;
    },
    close: () => clearTimeout(ink),
  };
}
