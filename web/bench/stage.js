// Two rooms made of cardboard, with somebody in them who is drawn: the lobby by day, the black room by night. It does what the engine
// will do there: goes closer, turns, changes the light, passes behind a sheet, and lets whoever stands there show what they can.
import { between, joints as jointsOf } from '../ui/make/body.js';
import { POSES, figure, frameOf, headY } from '../ui/make/sitter.js';
import { clamp, ease } from '../parts.js';

const mix = (a, b, t) => a + (b - a) * t;
const unit = (v) => { const l = Math.hypot(...v) || 1; return v.map((x) => x / l); };
const sub = (a, b) => a.map((v, i) => v - b[i]);
const add = (a, b, k = 1) => a.map((v, i) => v + b[i] * k);

// ------------------------------------------------------------ What the four trades do with their hands

const LEGS = [[[0.2, -0.88, 0.44], [0.08, -0.97, -0.2]], [[0.34, -0.9, -0.24], [0.2, -0.9, -0.4]]];
/** A key: where the right hand is, measured from the hips in metres, where the weapon points, how the trunk leans, how deep the knees are; `q`, `e`: the other hand, if it has a blade of its own. */
const K = (p, d, lean, drop = 60, q = null, e = null) => ({ p, d, lean, drop, q, e });
const MOVES = {
  longblade: { turn: -0.55, second: 0.17, keys: [[0, K([0.05, 0.17, 0.3], [-0.2, 0.92, 0.34], [0.05, 0, -0.25])], [0.34, K([0.2, 0.44, 0.02], [0.4, 0.74, -0.55], [-0.04, -0.05, -0.75], 40)], [0.46, K([0.2, 0.44, 0.02], [0.4, 0.74, -0.55], [-0.05, -0.05, -0.8], 40)], [0.58, K([-0.12, 0.1, 0.42], [-0.74, -0.3, 0.6], [0.24, 0.06, 0.5], 110)], [0.7, K([-0.26, 0.02, 0.24], [-0.9, -0.36, -0.24], [0.22, 0.08, 0.85], 120)], [1.02, K([-0.26, 0.03, 0.24], [-0.9, -0.33, -0.24], [0.2, 0.08, 0.85], 115)], [1.5, K([0.05, 0.17, 0.3], [-0.2, 0.92, 0.34], [0.05, 0, -0.25])]] },
  twins: { turn: -0.35, keys: [[0, K([0.23, 0.1, 0.3], [0.1, 0.5, 0.86], [0.14, 0, -0.1], 130, [-0.21, 0.03, 0.32], [-0.04, 0.3, 0.95])], [0.18, K([0.32, 0.26, 0.02], [0.6, 0.6, -0.5], [0.1, 0, -0.5], 130, [-0.25, 0.0, 0.2], [-0.3, 0.1, 0.9])], [0.3, K([-0.2, 0.14, 0.36], [-0.92, -0.05, 0.36], [0.2, 0, 0.45], 150, [-0.32, 0.12, 0.02], [-0.6, 0.45, -0.6])], [0.44, K([-0.1, 0.02, 0.3], [-0.6, -0.5, 0.5], [0.2, 0, -0.4], 150, [0.2, 0.12, 0.36], [0.92, -0.05, 0.36])], [0.62, K([-0.12, 0.2, 0.34], [-0.5, 0.8, 0.2], [0.24, 0, 0], 180, [0.14, 0.2, 0.34], [0.5, 0.8, 0.2])], [0.74, K([0.4, 0.2, 0.22], [0.9, 0.36, 0.1], [0.06, 0, 0], 110, [-0.4, 0.2, 0.22], [-0.9, 0.36, 0.1])], [1.05, K([0.4, 0.2, 0.22], [0.9, 0.3, 0.1], [0.06, 0, 0], 110, [-0.4, 0.2, 0.22], [-0.9, 0.3, 0.1])], [1.5, K([0.23, 0.1, 0.3], [0.1, 0.5, 0.86], [0.14, 0, -0.1], 130, [-0.21, 0.03, 0.32], [-0.04, 0.3, 0.95])]] },
  gavel: { turn: -0.6, second: 0.4, keys: [[0, K([0.14, -0.08, 0.24], [0.5, 0.82, 0.12], [0.04, 0, -0.2])], [0.5, K([0.12, 0.5, -0.02], [0.24, 0.6, -0.76], [-0.18, 0, -0.35], 30)], [0.66, K([0.12, 0.52, -0.03], [0.24, 0.55, -0.8], [-0.2, 0, -0.35], 30)], [0.8, K([-0.02, 0.06, 0.42], [-0.12, -0.52, 0.84], [0.44, 0, 0.15], 190)], [1.15, K([-0.02, 0.05, 0.42], [-0.12, -0.55, 0.83], [0.46, 0, 0.15], 200)], [1.5, K([0.14, -0.08, 0.24], [0.5, 0.82, 0.12], [0.04, 0, -0.2])]] },
  pike: { turn: -0.95, second: 0.52, keys: [[0, K([0.17, 0.02, -0.02], [-0.2, 0.1, 0.97], [0.05, 0, -0.55], 80)], [0.3, K([0.22, 0.08, -0.24], [-0.22, 0.03, 0.97], [0.0, 0, -0.8], 110)], [0.42, K([0.22, 0.08, -0.25], [-0.22, 0.03, 0.97], [0.0, 0, -0.85], 115)], [0.53, K([0.02, 0.18, 0.36], [-0.1, 0.02, 0.99], [0.3, 0, 0.35], 170)], [0.9, K([0.02, 0.18, 0.35], [-0.1, 0.03, 0.99], [0.29, 0, 0.35], 165)], [1.5, K([0.17, 0.02, -0.02], [-0.2, 0.1, 0.97], [0.05, 0, -0.55], 80)]] },
};
/** What they do in front of a mirror to show where they come from. */
const PAST = {
  courier: { ...POSES.walk, lean: [0.22, 0, 0], drop: 30, legs: [[[0.02, -0.72, 0.7], [0, -0.96, -0.3]], [[0.03, -0.86, -0.5], [0, -0.35, -0.94]]], arms: [[[0.14, -0.8, -0.6], [0, -0.2, 0.98]], [[0.14, -0.8, 0.55], [-0.1, 0.45, 0.9]]] },
  debtor: { ...POSES.stand, arms: [[[0.5, -0.84, 0.1], [0.55, -0.7, 0.44]], [[0.5, -0.84, 0.1], [0.55, -0.7, 0.44]]], mood: { brow: 0.5 }, head: [0, 0.06] },
  gambler: { ...POSES.stand, arms: [[[0.3, -0.86, 0.3], [0.1, 0.5, 0.86]], [[0.24, -0.96, -0.02], [-0.5, -0.5, 0.6]]], head: [0.15, 0.08], mood: { smile: 0.6 }, prop: 'coin' },
  clerk: { ...POSES.stand, arms: [[[0.16, -0.9, 0.36], [-0.3, 0.32, 0.9]], [[0.2, -0.9, 0.3], [-0.35, 0.2, 0.9]]], head: [0, -0.18], prop: 'paper' },
  warden: { ...POSES.stand, arms: [[[0.6, -0.2, 0.76], [0.1, 0.72, 0.68]], [[0.24, -0.96, -0.02], [0.02, -0.96, 0.22]]], head: [0.12, 0], mood: { brow: -0.3 }, prop: 'lamp' },
  nobody: { ...POSES.stand, arms: [[[0.42, -0.88, 0.16], [0.7, 0.3, 0.6]], [[0.42, -0.88, 0.16], [0.7, 0.3, 0.6]]], mood: { brow: 0.3 }, head: [0, 0.04] },
};

/** Where an elbow is if a shoulder and a hand are given. */
function bend(S, W, a, b, pole) {
  let v = sub(W, S);
  const d = Math.min(a + b - 1, Math.hypot(...v));
  v = unit(v);
  const x = (a * a + d * d - b * b) / (2 * a * d);
  const p = unit(add(pole, v, -(pole[0] * v[0] + pole[1] * v[1] + pole[2] * v[2])));
  return [add(add(S, v, a * x), p, a * Math.sqrt(Math.max(0, 1 - x * x))), add(S, v, d)];
}
const keyAt = (keys, t) => {
  const i = Math.max(0, keys.findLastIndex((k) => k[0] <= t));
  if (i >= keys.length - 1) return keys.at(-1)[1];
  const [a, b] = [keys[i], keys[i + 1]];
  const u = (t - a[0]) / (b[0] - a[0]);
  const e = b[0] - a[0] < 0.2 ? u * u * (1.6 - 0.6 * u) : u * u * (3 - 2 * u);
  const go = (x, y) => (Array.isArray(x) ? x.map((v, j) => go(v, y[j])) : typeof x === 'number' ? mix(x, y, e) : x);
  return Object.fromEntries(Object.keys(a[1]).map((k) => [k, go(a[1][k], b[1][k])]));
};
/** Somebody with something in their hands, `t` seconds after they have begun to show it. */
function armed(k, t) {
  const m = MOVES[k];
  const key = keyAt(m.keys, t);
  const pose = { ...POSES.fight, legs: LEGS, lean: key.lean, drop: key.drop, head: [-key.lean[2] * 0.5, 0], grips: true, mood: { brow: -0.5, open: t > 0.45 && t < 0.95 ? 0.35 : 0 } };
  const room = (J, v, dir) => { const p = J.up(...v.map((x) => x * J.k)); return dir ? unit(sub(p, J.up(0, 0, 0))) : [p[0], p[1] - J.low, p[2]]; };
  pose.fix = (J) => {
    const [a, b] = [0.275 * J.b.arm * J.k, 0.255 * J.b.arm * J.k];
    J.tools = [];
    const put = (i, W0, dir) => {
      const s = J.side[i];
      const [E, W] = bend(s.S, W0, a, b, [s.s * 0.7, -0.9, -0.25]);
      Object.assign(s, { E, W, grip: unit(sub(W, E)) });
      if (dir) J.tools.push({ at: W, dir });
      return W;
    };
    const d = room(J, key.d, true);
    const W = put(0, room(J, key.p), d);
    if (key.q) put(1, room(J, key.q), room(J, key.e, true));
    else put(1, add(W, d, m.second * J.k * (k === 'longblade' ? -1 : 1)));
  };
  return pose;
}
const STEEL = ['#dfe6ee', '#8f9bb0'];
/** Draws what is in the hands. `far` is how far a weapon reaches in the room, for its trail. */
const REACH = { longblade: [0.12, 1.12], twins: [0.07, 0.56], gavel: [0.2, 1.05], pike: [0, 1.62] };
function weapon(k, J, to, { piece, seam }, skin) {
  const px = J.k;
  for (const tool of J.tools ?? []) {
    const at = (u, side = 0) => { const p = to(...add(tool.at, tool.dir, u * px)); const q = to(...add(tool.at, tool.dir, (u + 0.05) * px)); const l = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1; const n = side * px; return [p[0] - ((q[1] - p[1]) / l) * n, p[1] + ((q[0] - p[0]) / l) * n]; };
    const poly = (pts) => { const p = new Path2D(); pts.forEach((q, i) => (i ? p.lineTo(...q) : p.moveTo(...q))); p.closePath(); return p; };
    if (k === 'longblade' || k === 'twins') {
      const [from, far] = REACH[k];
      const wide = k === 'twins' ? 0.026 : 0.024;
      const back = k === 'twins' ? -0.09 : -0.26;
      piece(poly([at(back, 0.014), at(from, 0.014), at(from, -0.014), at(back, -0.014)]), '#3a2c40', null);
      const blade = poly([at(from, wide), at(far * 0.92, wide * 0.92), at(far, -wide * 0.6), at(far * 0.9, -wide), at(from, -wide)]);
      piece(blade, STEEL[0], poly([at(from, -wide * 2), at(far, -wide * 2), at(far, -wide * 0.1), at(from, -wide * 0.1)]), { dark: STEEL[1] });
      piece(poly([at(from - 0.02, 0.07), at(from + 0.014, 0.07), at(from + 0.014, -0.07), at(from - 0.02, -0.07)]), '#c99a3e', null);
    } else if (k === 'gavel') {
      piece(poly([at(-0.18, 0.018), at(0.9, 0.018), at(0.9, -0.018), at(-0.18, -0.018)]), '#7a4a2c', null);
      piece(poly([at(0.84, 0.23), at(1.1, 0.23), at(1.1, -0.23), at(0.84, -0.23)]), '#8f5a34', poly([at(0.84, -0.03), at(1.2, -0.03), at(1.2, -0.4), at(0.84, -0.4)]));
      for (const u of [0.17, -0.17]) piece(poly([at(0.82, u + 0.03), at(1.12, u + 0.03), at(1.12, u - 0.03), at(0.82, u - 0.03)]), '#d2a548', null, { line: 0.7 });
    } else {
      piece(poly([at(-0.62, 0.015), at(1.32, 0.015), at(1.32, -0.015), at(-0.62, -0.015)]), '#6b4630', null);
      piece(poly([at(1.3, 0.03), at(1.38, 0.062), at(1.64, 0), at(1.38, -0.062), at(1.3, -0.03)]), STEEL[0], poly([at(1.2, 0), at(1.7, 0), at(1.7, -0.2), at(1.2, -0.2)]), { dark: STEEL[1] });
      const f = [at(1.24, 0.014), at(1.02, 0.014)];
      piece(poly([f[0], [f[0][0] - 10, f[0][1] + 190], [mix(f[0][0], f[1][0], 0.5), f[0][1] + 150], [f[1][0] - 6, f[1][1] + 200], f[1]]), '#c5402a', null);
      seam('#c99a3e', 5, at(1.28, 0.02), at(1.28, -0.02));
    }
  }
  // The fingers close round it.
  for (const s of J.side) {
    const [x, y] = to(...s.W);
    const p = new Path2D();
    p.ellipse(x, y, px * 0.04, px * 0.036, 0.3, 0, 7);
    piece(p, skin, null, { line: 0.8 });
  }
}

// ------------------------------------------------------------ The room

const SHOT = {
  whole: (b) => ({ y: 0.5 * (headY(b) + 170), px: 0.8 / (headY(b) + 170) }),
  alone: (b) => ({ y: 0.5 * (headY(b) + 170) - 10, px: 0.88 / (headY(b) + 170) }),
  bust: (b) => ({ y: headY(b) - 130 * b.head * b.scale, px: 0.62 / (350 * b.head * b.scale) }),
  face: (b) => ({ y: headY(b) - 12, px: 0.6 / (232 * b.head * b.scale) }),
  eyes: (b) => ({ y: headY(b) - 14, px: 0.62 / (112 * b.head * b.scale) }),
  back: (b) => ({ y: headY(b) - 210 * b.head * b.scale, px: 0.62 / (560 * b.head * b.scale), turn: Math.PI }),
  photo: (b) => ({ y: headY(b) + 4, px: 0.6 / (250 * b.head * b.scale) }),
};
const TINT = {
  noon: null, dusk: ['#ff9a3c', 0.3, '#2a1a4a'], lamplight: ['#ff9a3c', 0.3, '#1a1440'], torch: ['#ff7a2c', 0.34, '#12102c'], storm: ['#5c7fb0', 0.4, '#101a30'], crack: ['#7fe6ff', 0.24, '#3a1c78'], neon: ['#ff4fa0', 0.25, '#1b2a78'],
};

export class Stage {
  constructor(night) {
    Object.assign(this, { night, spin: 0, zoom: 0, shot: 'whole', light: 'noon', pose: 'stand', cam: null, move: null, body: null, sheet: null, still: false });
    this.off = document.createElement('canvas');
  }
  /** Shows what a trade or an origin is about. */
  show(kind, k, t) { this.move = { kind, k, t }; }
  pass(n, t) { this.sheet = { n, t }; }

  paint(g, w, h, t, look) {
    const l = this.body ?? look;
    const b = frameOf(l);
    const dt = Math.min(0.1, t - (this.last ?? t));
    this.last = t;
    const want = { turn: 0, ...SHOT[this.shot]?.(b) };
    const since = this.move ? t - this.move.t : 99;
    let pose = POSES[this.pose] ?? POSES.stand;
    let turn = want.turn + this.spin;
    let hold = null;
    const sway = Math.sin(t * 1.7) * 0.012;
    if (this.move?.kind === 'discipline') {
      const m = MOVES[this.move.k];
      pose = armed(this.move.k, Math.min(since, 1.5));
      if (since > 1.5) pose = { ...pose, lean: [pose.lean[0] + sway, pose.lean[1], pose.lean[2]] };
      if (this.shot === 'whole' || this.shot === 'alone') turn += m.turn;
      hold = (when, J, tool) => { if (when === 'front') weapon(this.move.k, J, this.to, tool, l.skin[1]); };
    } else if (this.move?.kind === 'origin' && since < 2.6) {
      const p = PAST[this.move.k];
      pose = between(POSES.stand, p, ease(0, 0.3, since) * (1 - ease(2.1, 2.6, since)));
      if (this.move.k === 'courier' && since > 0.2 && since < 2.2) { const u = Math.sin(since * 11); pose = between(PAST.courier, { ...PAST.courier, legs: [PAST.courier.legs[1], PAST.courier.legs[0]], arms: [PAST.courier.arms[1], PAST.courier.arms[0]], rise: 20 }, 0.5 + 0.5 * u); }
      turn -= this.move.k === 'courier' ? 0.8 : 0.2;
      hold = (when, J, tool) => when === 'front' && prop(p.prop, J, this.to, tool, since);
    } else if (this.pose === 'walk') { const u = 0.5 + 0.5 * Math.sin(t * 5.4); pose = between(POSES.walk, { ...POSES.walk, legs: [POSES.walk.legs[1], POSES.walk.legs[0]], arms: [POSES.walk.arms[1], POSES.walk.arms[0]] }, u); turn -= 0.5; } else if (this.pose === 'turn') turn += t * 0.9;
    else if (this.pose === 'fight') { pose = armed(this.trade ?? 'longblade', t % 1.9); hold = (when, J, tool) => { if (when === 'front') weapon(this.trade ?? 'longblade', J, this.to, tool, l.skin[1]); }; turn += MOVES[this.trade ?? 'longblade'].turn; } else turn += this.shot === 'back' || this.shot === 'photo' ? 0 : -0.18;
    pose = { ...pose, lean: [pose.lean[0] + sway * 0.6, pose.lean[1], pose.lean[2]], mood: { lids: Math.max(0, 1 - Math.abs(((t + 1.3) % 4.1) - 0.1) * 13), ...pose.mood } };
    if (this.shot === 'photo') pose = { ...POSES.stand, head: [0, 0], lean: [0, 0, 0], shift: 0, mood: { smile: 0.25 } };

    // The camera takes a third of a second to get anywhere.
    const c = (this.cam ??= { y: want.y, px: want.px, turn });
    const k = this.still ? 1 : 1 - Math.exp(-dt * 9);
    let far = turn - c.turn;
    if (this.pose !== 'turn') far = Math.atan2(Math.sin(far), Math.cos(far));
    c.y = mix(c.y, want.y, k);
    c.px = mix(c.px, want.px * 1.12 ** -this.zoom, k);
    c.turn += far * (this.pose === 'turn' ? 1 : k);
    const px = c.px * h;
    const cx = w / 2;
    const foot = h * 0.5 + c.y * px;
    this.to = null;

    if (this.night) black(g, w, h, t, this, foot, px);
    else lobby(g, w, h, foot, px);
    if (this.shot === 'photo') { g.fillStyle = '#fbf8f1'; g.fillRect(0, 0, w, h); }

    // Drawn on a sheet of its own first, so that the light can fall on them and not on the room.
    const o = this.off;
    if (o.width !== w || o.height !== h) [o.width, o.height] = [w, h];
    const f = o.getContext('2d');
    f.setTransform(1, 0, 0, 1, 0, 0);
    f.clearRect(0, 0, w, h);
    const stand = (look2, more) => { f.save(); f.translate(cx, foot); f.scale(px, px); figure(f, look2, { turn: c.turn, pose, px, hold: (when, J, tool) => { this.to = tool.to; hold?.(when, J, tool); }, ...more }); f.restore(); };
    stand(l);
    this.trail(f, l, since, cx, foot, px);
    const tint = TINT[this.light];
    if (tint && this.shot !== 'photo') {
      // What the light must not leave: the shape of whoever stands in it.
      const shape = (this.shape ??= document.createElement('canvas'));
      [shape.width, shape.height] = [w, h];
      shape.getContext('2d').drawImage(o, 0, 0);
      f.globalCompositeOperation = 'source-atop';
      f.fillStyle = tint[2]; f.globalAlpha = this.light === 'storm' ? 0.42 : 0.36; f.fillRect(0, 0, w, h);
      const s = f.createLinearGradient(cx - h * 0.34, 0, cx + h * 0.2, 0);
      s.addColorStop(0, tint[0]); s.addColorStop(0.55, `${tint[0]}00`);
      f.globalAlpha = 0.75; f.globalCompositeOperation = 'overlay'; f.fillStyle = s; f.fillRect(0, 0, w, h);
      f.globalCompositeOperation = 'source-atop'; f.globalAlpha = tint[1] * 0.6; f.fillRect(0, 0, w, h);
      f.globalCompositeOperation = 'destination-in'; f.globalAlpha = 1; f.drawImage(shape, 0, 0);
      f.globalCompositeOperation = 'source-over';
    }
    if (this.night && this.shot !== 'photo') {
      // In the black floor, upside down, stands whoever is lying on the bed at home.
      if (foot < h * 1.05) {
        g.save(); g.globalAlpha = 0.17; g.translate(0, foot * 2); g.scale(1, -1); g.drawImage(o, 0, 0); g.restore();
        const fade = g.createLinearGradient(0, foot, 0, Math.min(h, foot + h * 0.2)); fade.addColorStop(0, 'rgb(5 5 9 / .1)'); fade.addColorStop(1, 'rgb(5 5 9)'); g.fillStyle = fade; g.fillRect(0, foot, w, h - foot);
      }
    } else if (this.shot !== 'photo') { g.fillStyle = 'rgb(40 50 60 / .25)'; g.beginPath(); g.ellipse(cx, foot, 330 * px, 60 * px, 0, 0, 7); g.fill(); }
    g.drawImage(o, 0, 0);
    if (this.light === 'storm' && this.night) rain(g, w, h, t);
  }
  /** Where the weapon has just been, in white: the last tenth of a second. */
  trail(f, l, since, cx, foot, px) {
    if (this.move?.kind !== 'discipline' || since > 1.2 || !this.to) return;
    const k = this.move.k;
    const [a, b] = REACH[k];
    f.save(); f.translate(cx, foot); f.scale(px, px);
    const b2 = frameOf(l);
    const at = (t) => { const p = armed(k, Math.max(0, t)); const J = jointsOf(b2, p); p.fix(J); return J.tools.map((x) => [this.to(...add(x.at, x.dir, a * J.k + (b - a) * J.k * 0.45)), this.to(...add(x.at, x.dir, b * J.k))]); };
    const steps = Array.from({ length: 10 }, (_, i) => at(since - i * 0.013));
    for (let j = 0; j < steps[0].length; j++) {
      const long = steps.slice(1).reduce((s, q, i) => s + Math.hypot(q[j][1][0] - steps[i][j][1][0], q[j][1][1] - steps[i][j][1][1]), 0);
      if (long < 420) continue;
      f.fillStyle = '#ffffff'; f.globalAlpha = Math.min(0.85, long / 1500);
      f.beginPath(); steps.forEach((q, i) => (i ? f.lineTo(...q[j][1]) : f.moveTo(...q[j][1]))); steps.toReversed().forEach((q, i) => { const e = (steps.length - 1 - i) / (steps.length - 1); f.lineTo(mix(q[j][0][0], q[j][1][0], e), mix(q[j][0][1], q[j][1][1], e)); }); f.closePath(); f.fill();
    }
    f.restore();
  }
}

function prop(k, J, to, { g, piece, seam }, t) {
  const [x, y] = to(...add(J.side[0].W, [0, 70, 40]));
  const m = J.k;
  if (k === 'coin') { const up = Math.sin(clamp((t - 0.4) / 1.3) * Math.PI) * m * 0.55; const p = new Path2D(); p.ellipse(x, y - up, m * 0.034 * Math.abs(Math.cos(t * 17)) + 3, m * 0.034, 0, 0, 7); piece(p, '#ffc83d', null); }
  if (k === 'lamp') { seam('#17161f', 3, [x, y - m * 0.02], [x, y + m * 0.07]); const p = new Path2D(); p.rect(x - m * 0.05, y + m * 0.07, m * 0.1, m * 0.14); piece(p, '#ffd67a', null); g.fillStyle = 'rgb(255 190 90 / .16)'; g.beginPath(); g.arc(x, y + m * 0.14, m * 0.42, 0, 7); g.fill(); g.beginPath(); g.arc(x, y + m * 0.14, m * 0.2, 0, 7); g.fill(); }
  if (k === 'paper') { const [u, v] = to(...add(J.side[1].W, [0, 60, 50])); const p = new Path2D(); p.moveTo(x - 10, y - m * 0.12); p.lineTo(u + 10, v - m * 0.12); p.lineTo(u + 14, v + m * 0.1); p.lineTo(x - 14, y + m * 0.1); p.closePath(); piece(p, '#f6f1e4', null); for (let i = 0; i < 5; i++) seam('#9a927f', 1, [x + 10, y - m * 0.08 + i * m * 0.035], [u - (i === 4 ? 60 : 14), v - m * 0.08 + i * m * 0.035]); }
}

/** Black, and white sheets that hang in it. The ones in the room lean, and nobody can read them. */
function black(g, w, h, t, s, foot, px) {
  const l = g.createRadialGradient(w / 2, h * 0.46, 0, w / 2, h * 0.46, h * 0.95);
  const glow = { crack: '#1d1838', neon: '#201430', lamplight: '#261a16', dusk: '#261a16', torch: '#291713', storm: '#141b28' }[s.light] ?? '#1c1d26';
  l.addColorStop(0, glow); l.addColorStop(0.55, '#0b0b11'); l.addColorStop(1, '#040407');
  g.fillStyle = l; g.fillRect(0, 0, w, h);
  const near = clamp((px / h) * 1900 - 0.6, 0, 6);
  const turn = (s.cam?.turn ?? 0) * 0.1;
  const go = s.sheet ? ease(0, 0.65, t - s.sheet.t) : 1;
  const at = [[-0.40, 0.30, 0.30, -0.18, 0.5], [0.42, 0.24, 0.34, 0.16, 0.42], [-0.24, 0.2, 0.2, 0.12, 0.26], [0.25, 0.26, 0.19, -0.1, 0.24], [-0.56, 0.12, 0.42, 0.1, 0.32], [0.62, 0.1, 0.46, -0.14, 0.36]];
  at.forEach(([x, y, size, lean, lit], i) => {
    const X = w / 2 + (x + turn * (1 - size) + (1 - go) * 0.5 * size) * w * (1 + near * 0.35 * size);
    const Y = h * (y - near * 0.03) + Math.sin(t * 0.5 + i) * h * 0.004;
    const H = h * size * 1.9 * (1 + near * 0.3);
    const W = H * 0.52 * Math.abs(Math.cos(lean * 3 + turn * 3));
    g.save();
    g.translate(X, Y); g.transform(1, lean * 0.7, lean * 0.24, 1, 0, 0);
    g.strokeStyle = `rgb(236 233 226 / ${lit * 0.5})`; g.lineWidth = 1; g.beginPath(); g.moveTo(-W * 0.36, 0); g.lineTo(-W * 0.36, -h); g.moveTo(W * 0.36, 0); g.lineTo(W * 0.36, -h); g.stroke();
    const p = g.createLinearGradient(-W / 2, 0, W / 2, H); p.addColorStop(0, `rgb(236 233 226 / ${lit})`); p.addColorStop(1, `rgb(170 168 176 / ${lit * 0.55})`);
    g.fillStyle = p; g.fillRect(-W / 2, 0, W, H);
    g.fillStyle = `rgb(20 21 31 / ${0.62 * lit + 0.1})`;
    g.fillRect(-W * 0.38, H * 0.07, W * 0.4, H * 0.03);
    for (let j = 0; j < 17; j++) g.fillRect(-W * 0.38, H * (0.15 + j * 0.045), W * (0.76 - ((j * 7) % 5) * 0.09), H * 0.012);
    g.restore();
  });
  if (foot < h) { const f = g.createRadialGradient(w / 2, foot, 0, w / 2, foot, h * 0.5); f.addColorStop(0, s.light === 'noon' ? 'rgb(236 233 226 / .13)' : 'rgb(180 170 220 / .13)'); f.addColorStop(1, 'rgb(236 233 226 / 0)'); g.save(); g.translate(0, foot * 0.82); g.scale(1, 0.18); g.fillStyle = f; g.fillRect(0, -h * 3, w, h * 9); g.restore(); }
  if (s.light === 'crack') { g.save(); g.translate(w * 0.5, 0); for (const [c, wide] of [['rgb(168 140 255 / .25)', 26], ['rgb(127 230 255 / .8)', 5], ['#fff', 1.6]]) { g.strokeStyle = c; g.lineWidth = wide * (h / 900); g.beginPath(); [[-90, 0], [-40, 150], [-74, 250], [-10, 420], [-36, 520], [20, 700]].forEach(([x, y], i) => (i ? g.lineTo((x * h) / 900 + w * 0.16, (y * h) / 900) : g.moveTo((x * h) / 900 + w * 0.16, (y * h) / 900))); g.stroke(); } g.restore(); }
}
function rain(g, w, h, t) {
  g.strokeStyle = 'rgb(190 210 240 / .3)'; g.lineWidth = 1.2; g.beginPath();
  for (let i = 0; i < 130; i++) { const x = (i * 97.13) % w; const y = ((i * 53.7 + t * 1500) % (h * 1.2)) - h * 0.1; g.moveTo(x, y); g.lineTo(x - 7, y + h * 0.045); }
  g.stroke();
  if ((t % 5.2) < 0.12) { g.fillStyle = 'rgb(210 225 255 / .3)'; g.fillRect(0, 0, w, h); }
}
/** A lobby at half past eight: stone, a glass door with drizzle behind it, a plant that somebody waters. */
function lobby(g, w, h, foot, px) {
  const floor = clamp(foot - 130 * px, h * 0.5, h * 1.1);
  const z = clamp(px / h * 1500, 0.7, 4);
  const X = (x) => w / 2 + x * w * (0.7 + z * 0.3);
  const l = g.createLinearGradient(0, 0, 0, floor); l.addColorStop(0, '#d9dfd9'); l.addColorStop(1, '#c3ccc6'); g.fillStyle = l; g.fillRect(0, 0, w, h);
  for (let i = -5; i < 6; i++) { g.fillStyle = i % 2 ? 'rgb(255 255 255 / .16)' : 'rgb(120 135 130 / .1)'; g.fillRect(X(i * 0.16), 0, X((i + 1) * 0.16) - X(i * 0.16) - 2, floor); }
  const door = [X(-0.62), h * 0.02, X(-0.2) - X(-0.62), floor - h * 0.02]; g.fillStyle = '#eaf3f4'; g.fillRect(...door);
  const k = g.createLinearGradient(0, 0, 0, floor); k.addColorStop(0, '#cfdfe4'); k.addColorStop(1, '#a9c0c8'); g.fillStyle = k; g.fillRect(door[0] + 8, door[1] + 8, door[2] / 2 - 12, door[3] - 8); g.fillRect(door[0] + door[2] / 2 + 4, door[1] + 8, door[2] / 2 - 12, door[3] - 8);
  g.fillStyle = 'rgb(110 135 145 / .45)'; for (let i = 0; i < 7; i++) g.fillRect(door[0] + 12 + ((i * 61) % (door[2] - 40)), floor - h * (0.2 + ((i * 37) % 30) / 100), door[2] * 0.1, h * 0.5);
  g.fillStyle = '#5d7f7c'; g.fillRect(X(0.2), floor - h * 0.27, w * 0.6, h * 0.27); g.fillStyle = '#d8bd92'; g.fillRect(X(0.18), floor - h * 0.3, w * 0.64, h * 0.035);
  const f = g.createLinearGradient(0, floor, 0, h); f.addColorStop(0, '#9aa5a0'); f.addColorStop(1, '#808b87'); g.fillStyle = f; g.fillRect(0, floor, w, h - floor + 1);
  g.fillStyle = 'rgb(255 250 230 / .18)'; g.beginPath(); g.moveTo(X(-0.6), floor); g.lineTo(X(-0.22), floor); g.lineTo(X(0.1), h); g.lineTo(X(-0.6), h); g.fill();
  g.fillStyle = '#3f6b4a'; for (let i = 0; i < 9; i++) { g.save(); g.translate(X(0.56), floor - h * 0.3); g.rotate(-1.2 + i * 0.3); g.beginPath(); g.ellipse(0, -h * 0.1, h * 0.016, h * 0.1, 0, 0, 7); g.fill(); g.restore(); }
}
