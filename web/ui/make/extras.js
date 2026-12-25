// What makes a head somebody's: ears that are not round, horns, beards, glasses, and things on heads. Drawn with the same pen, in
// the same millimetres as the head they belong to.
import { INK, blend, depth, mix, poly, round, stroke } from './head.js';

const swell = (w) => (t) => w * Math.sqrt(Math.max(0, 4 * t * (1 - t)));

/** `f` is the face, `l` the look, `to` where a point is seen, `w` the pen. */
export function extras(g, f, l, to, w) {
  const seen = Math.cos(to.turn);
  const rear = seen < -0.15;
  const k = f.skin;
  const on = (x, y, out = 0) => to(x, y, depth(f, x, y) + out);
  const hair = l['hair.tint'];
  const metal = '#e3b64c';
  const draw = (path, color, { line = 1, shade, dark } = {}) => {
    g.lineJoin = 'round';
    if (line) { g.strokeStyle = INK; g.lineWidth = w * 2 * line; g.stroke(path); }
    g.fillStyle = color;
    g.fill(path);
    if (shade) { g.save(); g.clip(path); g.fillStyle = dark ?? blend(color, '#1c1838', 0.3); g.fill(shade); g.restore(); }
  };
  const line = (color, wide, ...pts) => { g.strokeStyle = color; g.lineWidth = wide; g.lineCap = g.lineJoin = 'round'; g.beginPath(); pts.forEach((q, i) => (i ? g.lineTo(q[0], q[1]) : g.moveTo(q[0], q[1]))); g.stroke(); };
  /** Points in the room, as a shape on the paper. */
  const shape = (...pts) => poly(pts.map((q) => to(...q)));
  const soft = (...pts) => round(pts.map((q) => to(...q)));
  const sides = [1, -1].sort((a, b) => to(a * 76, 0, 0)[2] - to(b * 76, 0, 0)[2]);
  const near = (s) => to(s * 76, 0, 0)[2] > -30;

  const ears = {
    Round(s) {
      const e = soft([s * 71, 2, 0], [s * 80, 7, -8], [s * 87, 0, -12], [s * 85, -16, -10], [s * 79, -28, -4], [s * 71, -26, 2]);
      draw(e, k.lit);
      g.fillStyle = blend(k.lit, k.shade, 0.6);
      g.fill(soft([s * 76, -2, -2], [s * 82, 1, -9], [s * 82, -12, -9], [s * 76, -20, -3]));
    },
    Pointed: (s) => long(s, 1, 0), Long: (s) => long(s, 2.1, 0), Drooping: (s) => long(s, 1.5, -78),
    Cat: null, Goat: (s) => long(s, 1.25, -26, true), Fins(s) {
      const c = blend(k.lit, '#5cc8d8', 0.5);
      const p = shape([s * 72, 6, 0], [s * 104, 30, -14], [s * 98, 10, -14], [s * 118, 4, -16], [s * 102, -8, -14], [s * 108, -26, -12], [s * 74, -26, 0]);
      draw(p, c);
      for (const [x, y] of [[100, 27], [114, 3], [105, -23]]) line(blend(c, INK, 0.5), 1.2, to(s * 76, -8, 0), to(s * x, y, -14));
    },
    'Moth feelers': null,
  };
  function long(s, far, sink, fur = false) {
    const [x, y] = [74 + 40 * far, 16 + 14 * far + sink];
    const c = fur ? hair[1] : k.lit;
    draw(soft([s * 70, 4, 0], [s * mix(78, x, 0.3), mix(10, y + 14, 0.5), -10], [s * mix(78, x, 0.7), mix(10, y + 6, 0.8), -16], [s * x, y, -20], [s * x, y, -20], [s * mix(76, x, 0.62), mix(-14, y - 6, 0.6), -14], [s * mix(74, x, 0.3), -20 + sink * 0.25, -8], [s * 70, -24, 0]), c);
    g.fillStyle = fur ? blend(k.lit, k.blush, 0.4) : blend(k.lit, k.shade, 0.55);
    g.fill(soft([s * 75, -2, 0], [s * mix(78, x, 0.5), mix(2, y, 0.55), -12], [s * mix(78, x, 0.86), mix(0, y, 0.86), -17], [s * mix(76, x, 0.45), mix(-12, y - 4, 0.45), -10], [s * 75, -14, 0]));
  }

  // ------------------------------------------------ Beards

  const beards = {
    'Three days'() { const p = new Path2D(); for (let i = 0; i < 170; i++) { const a = -1.36 + ((i * 0.7548) % 1) * 2.72; const r = 0.62 + 0.36 * ((i * 0.5698) % 1); const [x, y] = [Math.sin(a) * 60 * r, f.mouth.y + 14 - Math.cos(a) * 40 * r]; if (Math.hypot(x / (f.mouth.w + 3), (y - f.mouth.y) / 7) < 1) continue; const [u, v] = on(x, y); p.rect(u, v, 1.1, 1.5); } g.fillStyle = blend(k.lit, hair[2], 0.62); g.globalAlpha = 0.85; g.fill(p); g.globalAlpha = 1; },
    Moustache: () => tufts([[-27, f.mouth.y + 2, 0], [-15, f.mouth.y + 12, 3], [0, f.mouth.y + 10, 4], [15, f.mouth.y + 12, 3], [27, f.mouth.y + 2, 0], [16, f.mouth.y + 3, 3], [0, f.mouth.y + 4, 4], [-16, f.mouth.y + 3, 3]]),
    'Chin tuft': () => tufts([[-13, f.mouth.y - 14, 2], [0, f.mouth.y - 11, 4], [13, f.mouth.y - 14, 2], [9, chin() - 6, 8], [0, chin() - 16, 10], [-9, chin() - 6, 8]]),
    Trimmed: () => full(0, true), Full: () => full(16, true), Long: () => full(86, true), Sideburns() { for (const s of sides) tufts([[s * 70, 6, 2], [s * 60, 2, 2], [s * 57, -34, 3], [s * 62, -44, 2], [s * 70, -26, 0]]); },
    'Two plaits'() { full(10, true); for (const s of sides) for (let i = 0; i < 4; i++) { const [x, y] = to(s * (14 + i * 2), chin() - 14 - i * 13, 52); const e = new Path2D(); e.ellipse(x, y, 9.5 - i, 8.4 - i, 0, 0, 7); draw(e, i === 3 ? metal : tone(0.55), { line: 0.8 }); } },
  };
  const chin = () => -12 - 97.5 * f.chin;
  const tone = (t) => blend(hair[2], hair[1], t);
  function tufts(pts) {
    const p = round(pts.map(([x, y, out]) => on(x, y, out)));
    draw(p, tone(0.42), { line: 0.8 });
    g.save();
    g.clip(p);
    g.strokeStyle = tone(0.05);
    g.lineWidth = 0.9;
    g.beginPath();
    for (let x = -72; x <= 72; x += 5) { const [u, v] = on(x, f.mouth.y + 14, 3); const [a, b] = on(x * 0.8, chin() - 30, 6); g.moveTo(u, v); g.lineTo(a, b); }
    g.globalAlpha = 0.6;
    g.stroke();
    g.restore();
  }
  function full(far) {
    const c = chin();
    const out = [];
    const edge = [[72, 2], [70, -22], [67, f.mouth.y + 14], [58, f.mouth.y - 14], [40, c - 2 - far * 0.5], [20, c - 8 - far * 0.86], [0, c - 10 - far]];
    const inner = [[64, 2], [61, -22], [52, f.mouth.y + 18], [34, f.mouth.y + 15], [16, f.mouth.y + 13], [0, f.mouth.y + 11]];
    const z = (x, y) => (y < c ? 60 - (c - y) * 0.1 : depth(f, x, y) + 6);
    for (const [x, y] of edge) out.push(to(x, y, z(x, y)));
    for (const [x, y] of edge.slice(0, -1).reverse()) out.push(to(-x, y, z(x, y)));
    const hole = [...inner.map(([x, y]) => on(-x, y, 4)), ...inner.slice(0, -1).reverse().map(([x, y]) => on(x, y, 4))];
    const p = round([...out, ...hole]);
    draw(p, tone(0.42), { line: 0.9 });
    // A mouth has to be somewhere.
    g.save();
    g.clip(p);
    g.strokeStyle = tone(0.02);
    g.lineWidth = 1.1;
    g.globalAlpha = 0.65;
    g.beginPath();
    for (let i = -7; i <= 7; i++) { const x = i * 9; const [u, v] = on(x, f.mouth.y + 16 - Math.abs(i), 5); const [a, b] = to(x * 0.62, c - 12 - far, 50); g.moveTo(u, v); g.quadraticCurveTo(mix(u, a, 0.4) + i * 1.6, mix(v, b, 0.5), a, b); }
    g.stroke();
    g.globalAlpha = 1;
    g.strokeStyle = tone(0.95);
    g.lineWidth = 1.6;
    g.beginPath();
    for (const i of [-3, -1, 2]) { const [u, v] = on(i * 9 + 3, f.mouth.y - 14, 6); const [a, b] = to(i * 6 + 2, c - far * 0.6, 54); g.moveTo(u, v); g.lineTo(a, b); }
    g.stroke();
    g.restore();
    const { w: mw, y } = f.mouth;
    const lips = poly([[-mw, y + 1], [0, y + 3.4], [mw, y + 1], [mw * 0.5, y - 4.6], [0, y - 6.4], [-mw * 0.5, y - 4.6]].map(([a, b]) => on(a, b, 6)));
    g.fillStyle = blend(k.lips, k.line, 0.2);
    g.fill(lips);
    line(k.line, 1.5, ...[-1, -0.5, 0, 0.5, 1].map((t) => on(t * mw, y + 0.6 + f.mouth.curve * mw * (t * t - 0.45), 6)));
  }

  // ------------------------------------------------ Horns, halos and other ears

  const bone = '#d9c9a4';
  /** Something that grows, thick at its foot and pointed at its end. */
  const grown = (pts, r, color, rings = 0) => {
    const at = (t) => { const f2 = t * (pts.length - 1); const i = Math.min(pts.length - 2, Math.floor(f2)); const u = f2 - i; const [a, b, c, d] = [pts[i - 1] ?? pts[i], pts[i], pts[i + 1], pts[i + 2] ?? pts[i + 1]]; return to(...b.map((v, j) => v + 0.5 * u * (c[j] - a[j] + u * (2 * a[j] - 5 * v + 4 * c[j] - d[j] + u * (3 * (v - c[j]) + d[j] - a[j])))));  };
    const p = stroke(at, (t) => 2 * r * (1 - t ** 1.6) + 0.6, 26);
    draw(p, color);
    for (let i = 1; i <= rings; i++) { const t = (i / (rings + 1)) * 0.8; const [a, b] = [at(t), at(t + 0.02)]; const l2 = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; const h = r * (1 - t ** 1.6); line(blend(color, INK, 0.45), 1.3, [a[0] - ((b[1] - a[1]) / l2) * h, a[1] + ((b[0] - a[0]) / l2) * h], [a[0] + ((b[1] - a[1]) / l2) * h, a[1] - ((b[0] - a[0]) / l2) * h]); }
  };
  const halo = (broken) => {
    const pts = Array.from({ length: 41 }, (_, i) => (i / 40) * Math.PI * 2);
    const at = (a, r) => to(Math.sin(a) * r, 152 + Math.cos(a) * 6, -16 + Math.cos(a) * r);
    const part = (from, upto, shift = [0, 0]) => { const list = pts.slice(from, upto + 1); const p = poly([...list.map((a) => at(a, 62)), ...list.toReversed().map((a) => at(a, 48))].map((q) => [q[0] + shift[0], q[1] + shift[1]])); draw(p, '#ffe08a', { line: 0.9 }); };
    if (!broken) { part(0, 40); return; }
    part(4, 21); part(25, 40, [-5, 7]);
  };
  const horns = {
    Nubs: () => { for (const s of sides) grown([[s * 34, 88, 34], [s * 38, 106, 38], [s * 40, 122, 38]], 9, bone, 1); },
    'Swept back': () => { for (const s of sides) grown([[s * 40, 86, 26], [s * 60, 118, 12], [s * 74, 146, -30], [s * 78, 158, -84]], 11, bone, 4); },
    Ram: () => { for (const s of sides) grown([[s * 48, 82, 18], [s * 84, 100, 0], [s * 116, 70, -18], [s * 112, 22, -8], [s * 88, 10, 16], [s * 84, 34, 30], [s * 98, 44, 28]], 15, bone, 9); },
    Antlers: () => { for (const s of sides) { const c = '#8a6a48'; for (const pts of [[[s * 60, 132, 10], [s * 52, 166, 26]], [[s * 88, 158, -2], [s * 76, 196, 6]], [[s * 104, 176, -8], [s * 132, 200, -10]]]) grown(pts, 5, c); grown([[s * 34, 90, 24], [s * 56, 126, 12], [s * 88, 158, -2], [s * 108, 214, -10]], 7.5, c); } },
    Halo: () => halo(false), 'Broken halo': () => halo(true),
  };
  const cat = () => { for (const s of sides) { const p = shape([s * 20, 98, 18], [s * 54, 158, 4], [s * 72, 66, 0]); draw(p, tone(0.55)); g.fillStyle = blend(k.blush, k.lit, 0.3); g.fill(shape([s * 34, 98, 22], [s * 53, 142, 10], [s * 64, 80, 8])); } };
  const moth = () => { for (const s of sides) { const p = [[s * 24, 96, 40], [s * 34, 134, 54], [s * 62, 168, 48], [s * 92, 176, 30]]; for (let i = 1; i < 9; i++) { const t = i / 9; const j = Math.min(2, Math.floor(t * 3)); const q = p[j].map((v, m) => mix(v, p[j + 1][m], t * 3 - j)); line(INK, 4.4, to(...q), to(q[0] - s * 5, q[1] + 17 * (1 - t * 0.5), q[2])); line('#efe2c0', 2, to(...q), to(q[0] - s * 5, q[1] + 17 * (1 - t * 0.5), q[2])); } line(INK, 6.4, ...p.map((q) => to(...q))); line('#d8c08c', 3.2, ...p.map((q) => to(...q))); } };

  // ------------------------------------------------ On the nose, on the face, in the ears

  const { x: ex, y: ey, hw, hh } = f.eye;
  const lens = (s, r, square) => round(Array.from({ length: 24 }, (_, i) => { const a = (i / 24) * Math.PI * 2; const [c, d] = [Math.cos(a), Math.sin(a)]; const q = square ? 1 / (Math.abs(c) ** 5 + Math.abs(d) ** 5) ** 0.2 : 1; return on(s * (ex + c * q * r[0]), ey - 1 + d * q * r[1], 9); }));
  const frames = (square) => {
    const r = square ? [hw * 1.22, hh * 1.36] : [hw * 1.16, hw * 1.12];
    for (const s of sides) if (near(s)) line('#22242e', 3, on(s * (ex + r[0]), ey + 2, 9), to(s * 76, ey + 6, 6));
    for (const s of sides) { const p = lens(s, r, square); g.fillStyle = 'rgb(210 235 255 / .2)'; g.fill(p); g.strokeStyle = '#22242e'; g.lineWidth = square ? 4.4 : 3.4; g.stroke(p); line('rgb(255 255 255 / .75)', 2.2, on(s * ex + 3 + r[0] * 0.5, ey + r[1] * 0.55, 10), on(s * ex + 8 + r[0] * 0.5, ey + r[1] * 0.2, 10)); }
    line('#22242e', 3.4, on(-(ex - r[0]), ey + 2, 10), on(0, ey + 5, 12), on(ex - r[0], ey + 2, 10));
  };
  const goggles = (y) => {
    const ring = [-1, 1].map((s) => round(Array.from({ length: 18 }, (_, i) => { const a = (i / 18) * Math.PI * 2; return to(s * 35 + Math.cos(a) * 29, y + Math.sin(a) * 23, 76 - Math.abs(Math.cos(a) * 29 * 0.2)); })));
    line(INK, 17, to(-78, y + 2, 4), to(-60, y, 56), to(60, y, 56), to(78, y + 2, 4));
    line('#6b4a34', 12, to(-78, y + 2, 4), to(-60, y, 56), to(60, y, 56), to(78, y + 2, 4));
    for (const p of ring) { draw(p, '#b8863c'); g.save(); g.clip(p); g.lineWidth = 11; g.strokeStyle = '#b8863c'; g.fillStyle = '#7fd0dc'; g.fill(p); g.stroke(p); g.restore(); }
    for (const s of [-1, 1]) line('rgb(255 255 255 / .8)', 3.4, to(s * 35 + 10, y + 9, 80), to(s * 35 + 15, y + 1, 80));
  };
  const nosed = {
    'Round glasses': () => frames(false), Round: () => frames(false), 'Square glasses': () => frames(true), Square: () => frames(true),
    Goggles: () => goggles(ey),
    'Eye patch'() { line(INK, 4.6, to(74, 44, 10), on(ex, ey + 14, 8), to(-60, -34, 34), to(-78, -44, 0)); const p = round([[-26, 13], [0, 17], [26, 12], [22, -12], [0, -22], [-20, -13]].map(([x, y]) => on(ex + x, ey + y, 9))); draw(p, '#26222c'); line('#4c4656', 1.6, on(ex - 14, ey + 7, 10), on(ex + 10, ey + 9, 10)); },
    Monocle() { const p = lens(-1, [hw * 1.14, hw * 1.12]); g.fillStyle = 'rgb(210 235 255 / .22)'; g.fill(p); g.strokeStyle = INK; g.lineWidth = 5; g.stroke(p); g.strokeStyle = metal; g.lineWidth = 2.8; g.stroke(p); line(metal, 1.8, on(-ex - hw, ey - 12, 9), to(-74, -70, 30), to(-66, -120, 34)); },
  };
  const masks = {
    Neckerchief() { const p = shape([-72, f.tip + 12, 34], [-40, f.tip + 13, 70], [0, f.tip + 15, 86], [40, f.tip + 13, 70], [72, f.tip + 12, 34], [54, -100, 40], [22, -126, 62], [0, -142, 66], [-22, -126, 62], [-54, -100, 40]); const c = l['dye.c']?.[1] ?? '#c5402a'; draw(p, c, { shade: shape([-24, f.tip + 20, 80], [-20, -150, 70], [-120, -150, 30], [-110, f.tip + 20, 30]) }); for (const s of [-1, 1]) line(blend(c, INK, 0.5), 1.4, to(s * 44, f.tip + 4, 68), to(s * 14, -96, 70)); },
    Straw() { const [a, b] = [on(-f.mouth.w * 0.5, f.mouth.y, 2), on(-f.mouth.w * 0.5 - 30, f.mouth.y - 14, 34)]; line(INK, 4.6, a, b); line('#e0c878', 2.2, a, b); },
    'Half mask'() { const c = '#e9e4da'; const p = round([[-66, 12], [-40, 22], [0, 14], [40, 22], [66, 12], [60, -20], [38, -34], [14, f.tip + 12], [0, f.tip + 6], [-14, f.tip + 12], [-38, -34], [-60, -20]].map(([x, y]) => on(x, y, 6))); draw(p, c, { shade: poly([on(-20, 40), on(-24, -60), on(-100, -60), on(-100, 40)]) }); for (const s of sides) { const e = round(Array.from({ length: 14 }, (_, i) => { const a = (i / 14) * 6.283; return on(s * (ex + Math.cos(a) * hw * 1.06), ey + Math.sin(a) * hh * 1.12 + Math.cos(a) * f.eye.tilt * hh, 7); })); g.fillStyle = '#2a2632'; g.fill(e); g.save(); g.clip(e); g.fillStyle = f.iris[2]; const [u, v] = on(s * ex, ey, 7); g.beginPath(); g.arc(u, v, hh * 0.7, 0, 7); g.fill(); g.fillStyle = '#0a0a12'; g.beginPath(); g.arc(u, v, hh * 0.32, 0, 7); g.fill(); g.fillStyle = '#fff'; g.beginPath(); g.arc(u - 4, v - 5, 2.6, 0, 7); g.fill(); g.restore(); } },
  };
  const rings = {
    Studs: (s) => bead(s * 83, -27, 3.4, metal), Rings: (s) => { const [x, y] = to(s * 84, -34, -4); g.strokeStyle = INK; g.lineWidth = 5.4; g.beginPath(); g.arc(x, y, 8, 0, 7); g.stroke(); g.strokeStyle = metal; g.lineWidth = 2.8; g.stroke(); },
    'Long drops': (s) => { line(INK, 3.6, to(s * 83, -28, -4), to(s * 84, -50, -4)); line(metal, 1.6, to(s * 83, -28, -4), to(s * 84, -50, -4)); draw(shape([s * 84, -46, -4], [s * 90, -60, -4], [s * 84, -76, -4], [s * 78, -60, -4]), '#4fc0c8', { line: 0.8 }); },
    Feather: (s) => { draw(soft([s * 84, -30, -4], [s * 96, -52, -4], [s * 92, -88, -4], [s * 86, -98, -4], [s * 78, -80, -4], [s * 78, -50, -4]), '#f2ead8', { line: 0.8 }); line('#b8a888', 1.2, to(s * 84, -32, -4), to(s * 87, -92, -4)); },
  };
  const bead = (x, y, r, c) => { const [u, v] = to(x, y, -4); const p = new Path2D(); p.arc(u, v, r, 0, 7); draw(p, c, { line: 0.7 }); };

  // ------------------------------------------------ On the head

  const rim = (y, rx, rz) => round(Array.from({ length: 24 }, (_, i) => { const a = (i / 24) * Math.PI * 2; return to(Math.sin(a) * rx, y, -14 + Math.cos(a) * rz); }));
  const hats = {
    'Paper crown'() { const c = '#f2c94a'; const pts = [[-86, 66], [-90, 122], [-62, 96], [-46, 136], [-22, 100], [0, 146], [22, 100], [46, 136], [62, 96], [90, 122], [86, 66], [0, 52]]; draw(poly(pts.map(([x, y]) => to(x, y, 30 + 46 * Math.sqrt(Math.max(0, 1 - (x / 95) ** 2))))), c, { shade: poly([to(-30, 160, 70), to(-34, 40, 70), to(-120, 40, 0), to(-120, 160, 0)]) }); for (const x of [-46, 0, 46]) { const [u, v] = to(x, 84, 76); g.fillStyle = '#d5402c'; g.beginPath(); g.arc(u, v, 5, 0, 7); g.fill(); } },
    'Welding mask'() { const p = round([[-80, 118], [0, 134], [80, 118], [88, 70], [80, 40], [0, 34], [-80, 40], [-88, 70]].map(([x, y]) => to(x, y, 40 + 46 * Math.sqrt(Math.max(0, 1 - (x / 96) ** 2))))); draw(p, '#566070', { shade: poly([to(-24, 160, 80), to(-30, 20, 80), to(-130, 20, 0), to(-130, 160, 0)]) }); const q = poly([[-44, 104], [44, 104], [44, 74], [-44, 74]].map(([x, y]) => to(x, y, 86))); draw(q, '#232833'); line('#8fd0c0', 4, to(30, 96, 88), to(10, 96, 88)); },
    'Tea cosy'() { const c = '#c8533f'; const p = round([[-92, 44], [-94, 84], [-66, 128], [0, 146], [66, 128], [94, 84], [92, 44], [0, 34]].map(([x, y]) => to(x, y, 34 * Math.sqrt(Math.max(0, 1 - (x / 100) ** 2))))); draw(p, c); g.save(); g.clip(p); g.strokeStyle = '#f0e2c2'; g.lineWidth = 9; for (const y of [66, 104]) { g.beginPath(); for (let x = -100; x <= 100; x += 10) { const [u, v] = to(x, y + ((x / 10) % 2 ? 5 : -5), 40); x === -100 ? g.moveTo(u, v) : g.lineTo(u, v); } g.stroke(); } g.restore(); const [u, v] = to(0, 152, -10); const b = new Path2D(); for (let i = 0; i < 9; i++) { const a = (i / 9) * 6.283; b.moveTo(u + Math.cos(a) * 10 + 8, v + Math.sin(a) * 9); b.arc(u + Math.cos(a) * 10, v + Math.sin(a) * 9, 8, 0, 7); } draw(b, '#f0e2c2'); },
    Lampshade() { const c = '#efdcae'; const p = poly([to(-58, 168, 10), to(58, 168, 10), to(112, 46, 20), to(-112, 46, 20)]); draw(p, c, { shade: poly([to(-14, 180, 10), to(-30, 30, 10), to(-140, 30, 10), to(-100, 180, 10)]) }); for (const t of [-0.6, -0.2, 0.2, 0.6]) line(blend(c, INK, 0.35), 1.4, to(58 * t, 167, 12), to(112 * t, 47, 22)); line('#b4392c', 5, to(-110, 52, 20), to(110, 52, 20)); line('#b4392c', 4, to(-59, 163, 10), to(59, 163, 10)); },
    'Diving helmet'() { const c = '#c78a3e'; const [u, v] = to(0, 14, 0); const [x, y] = to(0, -12, 96); g.strokeStyle = INK; g.lineWidth = w * 2; const ring = new Path2D(); ring.arc(u, v, 116, 0, 7); ring.moveTo(x + 66, y); ring.arc(x, y, 66, 0, 7, true); g.stroke(ring); g.fillStyle = c; g.fill(ring, 'evenodd'); g.save(); g.beginPath(); g.arc(x, y, 66, 0, 7); g.fillStyle = 'rgb(170 225 235 / .22)'; g.fill(); g.lineWidth = 11; g.strokeStyle = blend(c, INK, 0.35); g.stroke(); g.lineWidth = 6.5; g.strokeStyle = blend(c, '#ffffff', 0.25); g.stroke(); g.restore(); for (let i = 0; i < 8; i++) { const a = (i / 8) * 6.283 + 0.39; g.fillStyle = blend(c, INK, 0.5); g.beginPath(); g.arc(x + Math.cos(a) * 66, y + Math.sin(a) * 66, 3.4, 0, 7); g.fill(); } line('rgb(255 255 255 / .8)', 6, [x - 38, y - 22], [x - 22, y - 40]); },
    'Wreath of wheat'() { for (const s of sides) for (let i = 0; i < 9; i++) { const a = ((i + 0.6) / 9) * 2.5; const [x, y, z] = [s * Math.sin(a) * 82, 74 - 10 * Math.cos(a), -14 + Math.cos(a) * 96]; if (to(x, y, z)[2] < -20) continue; const [u, v] = to(x, y, z); const [u2, v2] = to(s * Math.sin(a + 0.24) * 92, 92, -14 + Math.cos(a + 0.24) * 104); const p = stroke((t) => [mix(u, u2, t), mix(v, v2, t)], swell(14), 10); draw(p, i % 2 ? '#e8c256' : '#d3a53e', { line: 0.8 }); } },
    'Traffic cone'() { const c = '#f26a24'; draw(rim(66, 104, 104), blend(c, INK, 0.15)); const p = poly([to(-80, 70, 0), to(-16, 210, -8), to(16, 210, -8), to(80, 70, 0)]); draw(p, c, { shade: poly([to(-6, 220, 0), to(-20, 60, 0), to(-120, 60, 0), to(-60, 220, 0)]) }); g.save(); g.clip(p); for (const [y, h] of [[104, 22], [152, 18]]) { g.fillStyle = '#f7f4ee'; const [u, v] = to(100, y + h, 0); const [u2, v2] = to(-100, y, 0); g.fillRect(Math.min(u, u2), v, Math.abs(u2 - u), v2 - v); } g.restore(); },
    'Fur hat'() { const c = '#7a5a42'; const n = 34; const p = poly(Array.from({ length: n * 2 }, (_, i) => { const a = (i / (n * 2)) * 6.283; const r = i % 2 ? 1 : 1.07; return to(Math.cos(a) * 98 * r, 92 + Math.sin(a) * (Math.sin(a) > 0 ? 58 : 34) * r, 20); })); draw(p, c); line(blend(c, INK, 0.4), 1.5, to(-70, 78, 40), to(0, 68, 80), to(70, 78, 40)); for (let i = 0; i < 26; i++) { const x = ((i * 37) % 170) - 85; const y = 70 + ((i * 53) % 66); const [u, v] = to(x, y, 40); line(blend(c, i % 2 ? '#ffffff' : INK, 0.25), 1.6, [u, v], [u + 3, v + 8]); } },
  };

  // ------------------------------------------------ Round the neck

  const necks = {
    Scarf() { const c = l['dye.c']?.[1] ?? '#c5402a'; const p = round([[-76, -112], [-40, -132], [0, -128], [44, -132], [78, -112], [84, -146], [40, -170], [-40, -170], [-84, -146]].map(([x, y]) => to(x, y, 30))); draw(shape([20, -160, 50], [62, -160, 46], [70, -262, 44], [30, -258, 46]), c); draw(p, c, { shade: poly([to(-20, -100, 30), to(-30, -190, 30), to(-120, -190, 30), to(-120, -100, 30)]) }); },
    'Collar with a bell'() { line(INK, 15, to(-52, -132, 10), to(0, -142, 52), to(52, -132, 10)); line('#b4392c', 10, to(-52, -132, 10), to(0, -142, 52), to(52, -132, 10)); const [x, y] = to(0, -154, 56); const p = new Path2D(); p.arc(x, y, 11, 0, 7); draw(p, metal); line(INK, 2.2, [x, y + 1], [x, y + 9]); },
    Goggles: () => goggles(-146), Keys() { line(INK, 5, to(-50, -124, 10), to(-20, -190, 50), to(0, -204, 54), to(20, -190, 50), to(50, -124, 10)); line('#a98a5a', 2.4, to(-50, -124, 10), to(-20, -190, 50), to(0, -204, 54), to(20, -190, 50), to(50, -124, 10)); for (const [x, r] of [[-7, 0.3], [6, -0.2]]) { const [u, v] = to(x, -206, 56); g.save(); g.translate(u, v); g.rotate(r); for (const [c, q] of [[INK, 7], [metal, 3.4]]) { g.strokeStyle = c; g.lineWidth = q; g.beginPath(); g.arc(0, 8, 7, 0, 7); g.moveTo(0, 15); g.lineTo(0, 36); g.moveTo(0, 30); g.lineTo(7, 30); g.moveTo(0, 36); g.lineTo(6, 36); g.stroke(); } g.restore(); } },
  };

  return {
    /** Before the face: what sticks out at its sides. */
    ears() { const e = ears[l.ears ?? 'Round']; if (e) for (const s of sides) if (near(s) || Math.abs(seen) < 0.6) e(s); },
    /** On the face, under the hair. */
    face() { if (rear) return; beards[l.beard]?.(); masks[l['wear.face']]?.(); nosed[l['wear.eyes'] ?? l.glasses]?.(); },
    /** Over the hair. */
    over() {
      if (l.aid === 'Behind the ear') for (const s of sides) if (near(s)) { draw(soft([s * 80, 8, -10], [s * 88, 4, -16], [s * 89, -10, -16], [s * 84, -20, -12], [s * 82, -6, -12]), '#e7dccb', { line: 0.8 }); line('#d8cdbb', 2, to(s * 80, 8, -8), to(s * 74, 0, 2), to(s * 74, -10, 4)); }
      const r = rings[l['wear.ears']];
      if (r) for (const s of sides) if (near(s)) r(s);
      horns[l.horns]?.();
      if (l.ears === 'Cat') cat();
      if (l.ears === 'Moth feelers') moth();
      hats[l.hat]?.();
    },
    neck() { if (!rear) necks[l['wear.neck']]?.(); },
  };
}
/** Under some hats there is no hair to be seen, only what hangs out of them. */
export const hides = (hat) => ['Diving helmet'].includes(hat);
