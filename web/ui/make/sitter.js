// Whoever sits for the portrait. The mirrors speak of rows and numbers; here they become somebody, drawn with a pen: on every
// tile one's own head with that one thing changed, on the strip of what one has been, among one's relatives. It is the
// same person the engine makes, out of the same numbers, only that it takes a millisecond and not a third of a second.
import { POSES, body, frameOf } from './body.js';
import { extras, hides } from './extras.js';
import { brows, eyeing, face, faceOf } from './head.js';
import { cut, dress } from './hair.js';

const OF = { skin: ['Sand', '#f6d2ac', '#c58a5d'], 'hair.tint': ['Walnut', '#6b4a2c', '#31200f'], 'hair.streak': ['Tangerine', '#ffa13a', '#c2410f'], frame: 'Even', face: 'Easy', 'hair.cut': 'Crop', outfit: "Nobody's shirt" };

/** What a row says, in a form in which it can be drawn: a word, a colour `[name, light, dark]`, or a number from -1 to 1. */
export function said(row, at = row.at) {
  if (row.tiles) return row.tiles[at];
  if (row.swatch) return row.swatch[at];
  if (row.slide) return row.slide[2] > 1 ? (at / (row.slide[2] - 1)) * 2 - 1 : 0;
  return at;
}
/** A look: everything the pages say, by the name of the row. */
export function look(pages) {
  const l = { ...OF };
  for (const p of pages ?? []) for (const r of p.rows) l[r.k] = said(r);
  return l;
}
/** The same with other numbers, as they come with relatives and with what one has been. */
export function lookAt(pages, at) {
  const l = { ...OF };
  for (const p of pages ?? []) for (const r of p.rows) l[r.k] = said(r, at[r.k] ?? r.at);
  return l;
}

/** Draws the head at the place where it is, `scale` pixels per millimetre of the body. */
function parts(l, to, w, fine) {
  const f = faceOf(l);
  const s = cut(l['hair.cut'], l['hair.long'], l['hair.full'], l['hair.way']);
  if (hides(l.hat)) [s.locks, s.ropes, s.lumps] = [[], [], []];
  const d = dress(s, to, { tint: l['hair.tint'], other: l['hair.streak'], skin: l.skin, ribbon: l['dye.c']?.[1] ?? l.dye?.[1] ?? '#c5402a', fine });
  return { f, d };
}

/**
 * Somebody, standing on the origin. `turn` in radians, `px` how many pixels a millimetre of theirs will have: it decides how much is
 * drawn. `mood` is what the face does besides what the pose does to it.
 */
export function figure(g, l, { turn = 0, pose = POSES.stand, px = 1, mood = {}, hold, line = 1 } = {}) {
  const to = eyeing(turn);
  const w = Math.max(1.5, 1.05 / px) * line * (px > 0.6 ? 1.25 : 1);
  const b = frameOf(l);
  const hs = b.head * b.scale;
  const headTo = eyeing(turn + pose.head[0] + pose.lean[2] * 0.6, pose.head[1]);
  const k = w / hs;
  const { f, d } = parts(l, headTo, k, px * hs > 1.5);
  const x = extras(g, f, l, headTo, k);
  const inHead = (J, go) => { const [u, v] = to(...J.head); g.save(); g.translate(u, v); g.scale(hs, hs); go(); g.restore(); };
  const rear = Math.cos(headTo.turn) < 0;
  return body(g, l, {
    to, pose, w, hold,
    behind: (_, J) => inHead(J, () => (rear ? (d.before(g, k), x.over()) : d.behind(g, k))),
    head: (_, J) => inHead(J, () => head(g, l, { f, d, x, to: headTo, w: k, mood: { ...pose.mood, ...mood }, rear })),
  });
}
function head(g, l, { f, d, x, to, w, mood, rear }) {
  if (rear) {
    d.behind(g, w);
    d.line(g, w);
    x.ears();
    face(g, f, to, mood, null, w);
    d.on(g, w);
    return;
  }
  d.line(g, w);
  x.ears();
  const p = face(g, f, to, mood, d.shadow(), w);
  x.face();
  d.before(g, w);
  // In a drawing one sees the brows through the hair, or nobody would know what anybody thinks.
  g.save();
  g.globalAlpha = 0.34;
  g.clip(p);
  const on = (u, v) => to(u, v, Math.sqrt(Math.max(0, 1 - (u / 80) ** 2)) * 72);
  brows(g, f, on, mood);
  g.restore();
  x.over();
  x.neck();
}

/** What a picture shows: how it is turned, the middle of the picture on the head in millimetres of it, and how wide it is. */
const SHOTS = {
  bust: { turn: -0.32, x: 0, y: 52, wide: 330 },
  hat: { turn: -0.32, x: 0, y: -26, wide: 330 },
  head: { turn: -0.32, x: 0, y: 8, wide: 262 },
  tall: { turn: -0.32, x: 0, y: 14, wide: 344 },
  face: { turn: -0.2, x: 0, y: 34, wide: 176 },
  profile: { turn: -1.18, x: 46, y: 36, wide: 122 },
  mouth: { turn: -0.16, x: 11, y: 66, wide: 84 },
  eye: { turn: 0, x: -36, y: 5, wide: 74 },
  brow: { turn: 0, x: -36, y: -2, wide: 76 },
  eyes: { turn: 0, x: 0, y: 4, wide: 150 },
  back: { turn: 2.75, x: 0, y: 60, wide: 380 },
  whole: { turn: -0.3, whole: true },
  id: { turn: 0, x: 0, y: 44, wide: 270 },
};
/** Which of them shows best what a row changes. */
export const shotOf = (k) => ({ eyes: 'eye', lashes: 'eye', pupil: 'eye', 'eyes.size': 'eyes', 'eyes.tilt': 'eyes', 'eyes.soft': 'eyes', 'eyes.glow': 'eye', brows: 'brow', 'brows.weight': 'brow', iris: 'eye', 'iris.other': 'eyes', nose: 'profile', 'nose.size': 'profile', mouth: 'mouth', jaw: 'face', long: 'face', cheeks: 'face', lines: 'face', age: 'face', blush: 'face', mark: 'face', 'mark.more': 'face', beard: 'face', face: 'head', 'hair.long': 'back', 'hair.full': 'head', 'hair.way': 'head', 'hair.cut': 'tall', ears: 'head', horns: 'hat', hat: 'hat', 'wear.eyes': 'face', 'wear.face': 'face', 'wear.ears': 'face', 'wear.neck': 'bust', glasses: 'face', aid: 'profile', frame: 'whole', figure: 'whole', outfit: 'whole', bottoms: 'whole', shoes: 'whole' })[k] ?? (/^build/.test(k) ? 'whole' : 'bust');

/** A picture of somebody on a canvas of its own size. */
export function portrait(canvas, l, shot = 'bust', { turn, back, mood } = {}) {
  const [w, h] = [canvas.width, canvas.height];
  const g = canvas.getContext('2d');
  g.setTransform(1, 0, 0, 1, 0, 0);
  g.clearRect(0, 0, w, h);
  if (back) { g.fillStyle = back; g.fillRect(0, 0, w, h); }
  const s = SHOTS[shot];
  const b = frameOf(l);
  const a = turn ?? s.turn;
  if (s.whole) {
    const px = (h * 0.93) / 2060;
    g.translate(w / 2, h * 0.965);
    g.scale(px, px);
    figure(g, l, { turn: a, px, mood });
    return;
  }
  const hs = b.head * b.scale;
  const px = w / (s.wide * hs);
  const neck = { ...POSES.stand, head: [0, 0], shift: 0, lean: [0, 0, 0] };
  const y = headY(b);
  g.translate(w / 2, h / 2);
  g.scale(px, px);
  g.translate(-s.x * hs, y - s.y * hs);
  figure(g, l, { turn: a, pose: neck, px, mood });
}
/** How high the middle of the head is over the floor. */
export function headY(b) {
  const hip = 0.088 + 0.837 * b.leg;
  return 1000 * b.scale * (hip + 0.03 * b.torso + 0.505 * b.torso + 0.035 * Math.sqrt(b.head) * Math.min(1, b.torso) - b.low * b.head + 0.128 * b.head);
}
export { POSES, frameOf };
