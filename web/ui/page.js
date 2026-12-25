// The turn of the page. Between two days everything that happened becomes one page of a manga: three or four frames,
// made of pictures that the engine draws anew in ink, one after the other. The law is docs/PICTURE.md, 6:
//
//   calm frames are square, a row with a fight leans three degrees, the greatest blow of the night seven, and never
//   more than two gaps on a page lean. The greatest blow takes nearly half of the page, the last frame an eighth.
//   Air is time: rows stand well apart, neighbours close together. It ends small. And then the page turns in a third
//   of a second, and behind it the new day is alive.
//
// The credits use the same paper and the same ink, with names beside the pictures.
import { luck } from '../crack.js';
import { write } from '../letters.js';
import { clamp, face, feet, lean, make, tone } from '../parts.js';

/** How many pictures the engine needs until its edges have settled. */
const SETTLE = 12;
/** Whoever hands out no picture at all for so long gets no page. */
const PATIENCE = 2.6;
const rad = (d) => (d * Math.PI) / 180;

/** A shape drawn smaller by so much at each of its sides. The corners go round clockwise. */
function inset(p, by) {
  const n = p.length;
  const lines = p.map(([x, y], i) => {
    const [u, v] = p[(i + 1) % n];
    const l = Math.hypot(u - x, v - y) || 1;
    const [nx, ny] = [-(v - y) / l, (u - x) / l];
    return [x + nx * by[i], y + ny * by[i], (u - x) / l, (v - y) / l];
  });
  return lines.map(([x, y, dx, dy], i) => {
    const [u, v, ex, ey] = lines[(i + n - 1) % n];
    const k = ((u - x) * ey - (v - y) * ex) / (dx * ey - dy * ex || 1e-6);
    return [x + dx * k, y + dy * k];
  });
}

/**
 * Where the frames go on a page `w` by `h`. The last one stands alone at the lower right with air before it; whatever
 * is not the greatest is stacked beside the greatest. Gives back a shape for each.
 */
export function compose(all, w, h) {
  const s = Math.min(w, h);
  const [m, row, near] = [s * 0.032, s * 0.034, s * 0.012];
  const wide = w > h * 1.15;
  const last = all.length > 1 ? all.length - 1 : -1;
  const main = all.map((_, i) => i).filter((i) => i !== last);
  const big = main.find((i) => all[i].big) ?? main[0];
  const fight = main.some((i) => Math.abs(all[i].tilt ?? 0) >= 2.5);
  const out = [];
  if (!wide) {
    // Held upright: one row under the other, the small ones side by side.
    const rows = [];
    for (const i of main) {
      const r = rows.at(-1);
      if (i !== big && r && !r.includes(big) && r.length < 2) r.push(i);
      else rows.push([i]);
    }
    const share = rows.map((r) => (r.includes(big) ? 0.48 : 0.24));
    const room = h - 2 * m - row * (rows.length - (last < 0 ? 1 : 0)) - (last < 0 ? 0 : h * 0.14);
    const sum = share.reduce((a, b) => a + b, 0);
    let y = m;
    let leans = 0;
    rows.forEach((r, k) => {
      const high = (room * share[k]) / sum;
      const t = fight && k < rows.length - 1 && leans < 1 ? Math.tan(rad(3)) * w * 0.5 : 0;
      const was = rows[k - 1]?.slope ?? 0;
      if (t) leans++;
      r.slope = t;
      const cell = [[m, y - was], [w - m, y + was], [w - m, y + high + t], [m, y + high - t]];
      if (r.length < 2) out[r[0]] = cell;
      else {
        const x = w * 0.52;
        const at = (yy, sl) => yy + (sl * (x - w / 2)) / (w / 2 - m);
        out[r[0]] = inset([cell[0], [x, at(y, was)], [x, at(y + high, t)], cell[3]], [0, near / 2, 0, 0]);
        out[r[1]] = inset([[x, at(y, was)], cell[1], cell[2], [x, at(y + high, t)]], [0, 0, 0, near / 2]);
      }
      y += high + row;
    });
    if (last >= 0) out[last] = [[w * 0.42, h - m - h * 0.14], [w - m, h - m - h * 0.14], [w - m, h - m], [w * 0.42, h - m]];
    return { out, big, last, air: [m, h - m - h * 0.14, w * 0.42 - m * 2, h * 0.14] };
  }
  const low = last < 0 ? h - m : m + (h - 2 * m - row) * 0.72;
  // Columns: what comes before the greatest, the greatest, what comes after it.
  const before = main.filter((i) => i < big);
  const after = main.filter((i) => i > big);
  const side = before.length && after.length ? 0.2 : 0.3;
  const cut = [];
  if (before.length) cut.push(m + (w - 2 * m) * side);
  if (after.length) cut.push(w - m - (w - 2 * m) * side);
  const tilt = Math.tan(rad(clamp(Math.abs(all[big].tilt ?? 0), 0, 7)));
  const mid = (m + low) / 2;
  const at = (x, y) => x - (y - mid) * tilt;
  const column = (list, x0, x1) => {
    // `x0` and `x1` are where its edges stand at half height, or nothing where the page ends.
    const [l, r] = [(y) => (x0 === null ? m : at(x0, y)), (y) => (x1 === null ? w - m : at(x1, y))];
    list.forEach((i, k) => {
      const y0 = m + ((low - m) * k) / list.length;
      const y1 = m + ((low - m) * (k + 1)) / list.length;
      // The two small ones lean against each other, if there was a fight and no more than one gap leans already.
      const lean3 = fight && list.length > 1 && cut.length < 2 && !all[list[0]].calm;
      const t = lean3 ? (Math.tan(rad(3)) * (r(mid) - l(mid))) / 2 : 0;
      const [a, b] = [k ? t : 0, k < list.length - 1 ? t : 0];
      const p = [[l(y0 - a), y0 - a], [r(y0 + a), y0 + a], [r(y1 + b), y1 + b], [l(y1 - b), y1 - b]];
      out[i] = inset(p, [k ? row / 2.6 : 0, x1 === null ? 0 : near / 2, k < list.length - 1 ? row / 2.6 : 0, x0 === null ? 0 : near / 2]);
    });
  };
  if (before.length) column(before, null, cut[0]);
  column([big], before.length ? cut[0] : null, after.length ? cut.at(-1) : null);
  if (after.length) column(after, cut.at(-1), null);
  const x = w * 0.54;
  if (last >= 0) out[last] = [[x, low + row], [w - m, low + row], [w - m, h - m], [x, h - m]];
  return { out, big, last, air: [m, low + row, x - 2 * m, h - m - low - row] };
}

/** The bounding box of a shape. */
const box = (p) => {
  const [xs, ys] = [p.map((q) => q[0]), p.map((q) => q[1])];
  const [x, y] = [Math.min(...xs), Math.min(...ys)];
  return { x, y, w: Math.max(...xs) - x, h: Math.max(...ys) - y };
};

/** Somebody, cut out: everything that is paper and touches the edge of the picture is not there. */
function cutout(view, at) {
  const high = 720;
  const c = document.createElement('canvas');
  c.height = high;
  c.width = Math.round(high * Math.min(0.62, view.width / view.height));
  const g = c.getContext('2d', { willReadFrequently: true });
  const sw = (view.height * c.width) / c.height;
  g.drawImage(view, clamp(view.width * (at?.[0] ?? 0.5) - sw / 2, 0, view.width - sw), 0, sw, view.height, 0, 0, c.width, c.height);
  const d = g.getImageData(0, 0, c.width, c.height);
  const { data: px, width: w, height: h } = d;
  const paper = [px[0], px[1], px[2]];
  const like = (i) => Math.abs(px[i] - paper[0]) + Math.abs(px[i + 1] - paper[1]) + Math.abs(px[i + 2] - paper[2]) < 54;
  const seen = new Uint8Array(w * h);
  const todo = [];
  const see = (x, y) => {
    const k = y * w + x;
    if (x < 0 || y < 0 || x >= w || y >= h || seen[k] || !like(k * 4)) return;
    seen[k] = 1;
    todo.push(k);
  };
  for (let x = 0; x < w; x++) see(x, 0);
  for (let y = 0; y < h; y++) (see(0, y), see(w - 1, y));
  while (todo.length) {
    const k = todo.pop();
    px[k * 4 + 3] = 0;
    const [x, y] = [k % w, (k / w) | 0];
    see(x + 1, y);
    see(x - 1, y);
    see(x, y + 1);
    see(x, y - 1);
  }
  g.putImageData(d, 0, 0);
  return c;
}

export default function page(ui) {
  const { app } = ui;
  const d = ui.ask('page');
  if (!d?.panels?.length) return null;
  const roll = d.kind === 'credits';
  const calm = !!app.settings.still;
  const el = make(`leaf-page ${roll ? 'roll' : ''}`, `<div class="sheet"><canvas></canvas>${roll ? `<div class="list"><ul>${(d.rows ?? []).map(([a, b]) => `<li>${b ? `<span>${lean(a)}</span><b>${lean(b)}</b>` : `<b class="one">${lean(a)}</b>`}</li>`).join('')}</ul></div>` : ''}${feet(['Esc', 'B', roll ? 'Enough' : 'Turn'])}</div>`);
  const canvas = el.querySelector('canvas');
  const g = canvas.getContext('2d');
  const [ink, white] = [tone('ink'), 'rgb(253 250 243)'];

  // The pictures, and which of them is somebody standing at the edge.
  const all = d.panels.map((p) => ({ ...p, pic: null, came: null }));
  const pair = all.find((p) => p.pair && !roll) ?? null;
  const frames = all.filter((p) => p !== pair);
  let plan = null;
  const size = () => {
    const r = Math.min(devicePixelRatio || 1, 2);
    const [w, h] = [Math.round(innerWidth * r), Math.round(innerHeight * r)];
    if (canvas.width === w && canvas.height === h) return;
    [canvas.width, canvas.height] = [w, h];
    if (roll) {
      const m = Math.min(w, h) * 0.05;
      const room = w > h * 1.15 ? [[m, m], [w * 0.6, m], [w * 0.6, h - m], [m, h - m]] : [[m, m], [w - m, m], [w - m, h * 0.44], [m, h * 0.44]];
      plan = { out: frames.map(() => room), big: -1, last: -1 };
    } else plan = compose(frames, w, h);
    frames.forEach((f, i) => {
      f.p = plan.out[i];
      f.at_ = box(f.p);
    });
    dirty = true;
  };

  // ---------------------------------------------------------- One picture after the other

  let asked = -1;
  let n = 0;
  let waited = 0;
  let dirty = true;
  const next = () => {
    n = waited = 0;
    while (++asked < all.length) if (ui.ask(`page still ${all[asked].i ?? asked}`) !== false) return;
  };
  /** Cuts the drawing out of the picture the engine has just made. */
  const take = (view) => {
    const p = all[asked];
    if (!p) return;
    try {
      if (p === pair) p.pic = cutout(view, p.at);
      else {
        const { w, h } = p.at_;
        const c = document.createElement('canvas');
        // A little more than the frame shows, so that it can come closer.
        [c.width, c.height] = [Math.ceil(w * 1.05), Math.ceil(h * 1.05)];
        const [vw, vh] = [view.width, view.height];
        let [sw, sh] = [vw, (vw * h) / w];
        if (sh > vh) [sw, sh] = [(vh * w) / h, vh];
        const [x, y] = p.at ?? [0.5, 0.5];
        const q = c.getContext('2d');
        q.imageSmoothingQuality = 'high';
        q.drawImage(view, clamp(x * vw - sw / 2, 0, vw - sw), clamp(y * vh - sh / 2, 0, vh - sh), sw, sh, 0, 0, c.width, c.height);
        p.pic = c;
      }
    } catch (e) {
      console.warn('This picture could not be copied:', e.message);
      p.gone = true;
    }
    p.pic ??= null;
    next();
  };

  // ---------------------------------------------------------- What stands when

  let t = 0;
  let due = 0.05;
  let shown = 0;
  let hasty = false;
  let over = false;
  let spoke = false;
  const count = (s) => (s ? s.trim().split(/\s+/).length : 0);
  /** Order of appearance: the frames as they were lived, and whoever stands at the edge before the last one. */
  const order = [...frames];
  if (pair) order.splice(Math.max(0, order.length - 1), 0, pair);
  const hold = (p, i) => (hasty ? 0.16 : p === pair ? 0.55 : p.ink === 'memory' ? 1.2 : (p.big ? 1.35 : i === order.length - 1 ? 1.5 : 0.85) + 0.16 * count(p.t));
  const arrive = () => {
    if (roll) return;
    while (shown < order.length && t >= due) {
      const p = order[shown];
      if (p.gone) {
        shown++;
        continue;
      }
      if (!p.pic) return;
      p.came = t;
      due = t + hold(p, shown);
      shown++;
      dirty = true;
      app.sound.play(p.big ? 'thud' : 'paper', p.big ? 0.9 : 0.55, 0, 0.92 + 0.05 * shown);
      if (p.big && p.sfx) app.sound.play('boom', 0.4);
    }
    if (shown >= order.length && t >= due) turn();
  };
  const turn = () => {
    if (over) return;
    over = true;
    app.sound.play('leaf', 0.8);
    ui.done();
  };

  // ---------------------------------------------------------- Drawing

  const path = (p) => {
    g.beginPath();
    p.forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y)));
    g.closePath();
  };
  const frame = (f, i) => {
    const age = t - f.came;
    const k = calm ? 1 : 1 - (1 - clamp(age / 0.16)) ** 3;
    const { x, y, w, h } = f.at_;
    const s = Math.min(canvas.width, canvas.height);
    g.save();
    if (calm) g.globalAlpha = clamp(age / 0.12);
    // It is put down from a little above.
    if (k < 1) {
      g.translate(x + w / 2, y + h / 2);
      g.scale(1 + 0.07 * (1 - k), 1 + 0.07 * (1 - k));
      g.translate(-x - w / 2, -y - h / 2);
    }
    path(f.p);
    g.fillStyle = white;
    g.fill();
    g.save();
    g.clip();
    const near = 1.05 + (calm ? 0 : 0.05 * (1 - k) + (f.big ? 0.006 : 0.003) * Math.min(age, 4));
    if (f.ink === 'memory') g.globalAlpha *= 0.5;
    g.drawImage(f.pic, x + (w - w * near) / 2, y + (h - h * near) / 2, w * near, h * near);
    g.restore();
    path(f.p);
    g.lineJoin = 'miter';
    g.lineWidth = Math.max(2, s * (f.ink === 'memory' ? 0.0024 : 0.0046));
    g.strokeStyle = f.ink === 'memory' ? tone('ink', 0.5) : ink;
    g.stroke();
    if (f.t) caption(f, i, age);
    g.restore();
    return k < 1 || age < 4;
  };
  /** A voice without a mouth, in the corner that has the least in it. */
  const caption = (f, i, age) => {
    const s = Math.min(canvas.width, canvas.height);
    const size = Math.max(s * 0.031, 15 * Math.min(devicePixelRatio || 1, 2));
    const { x, y, w, h } = f.at_;
    g.save();
    g.globalAlpha *= calm ? 1 : clamp((age - 0.18) / 0.12);
    g.font = `italic 600 ${size.toFixed(1)}px ${face('book')}`;
    g.textBaseline = 'alphabetic';
    const words = f.t.replaceAll('*', '').split(' ');
    const lines = [''];
    for (const v of words) {
      const longer = `${lines.at(-1)} ${v}`.trim();
      if (g.measureText(longer).width > w * 0.55 && lines.at(-1)) lines.push(v);
      else lines[lines.length - 1] = longer;
    }
    const wide = Math.max(...lines.map((l) => g.measureText(l).width)) + size * 1.5;
    const high = lines.length * size * 1.28 + size * 0.8;
    const [ax, ay] = f.at ?? [0.5, 0.4];
    const gap = s * 0.018;
    // The frame may lean, so the box keeps to the inside of its narrower end.
    const [l, r] = [Math.max(f.p[0][0], f.p[3][0]), Math.min(f.p[1][0], f.p[2][0])];
    const bx = i === plan.last || ax > 0.5 ? l + gap : r - gap - wide;
    const by = ay > 0.45 ? Math.max(f.p[0][1], f.p[1][1]) + gap : Math.min(f.p[2][1], f.p[3][1]) - gap - high;
    g.fillStyle = white;
    g.strokeStyle = ink;
    g.lineWidth = Math.max(1.5, s * 0.0026);
    g.beginPath();
    g.rect(bx, by, wide, high);
    g.fill();
    g.stroke();
    g.fillStyle = ink;
    lines.forEach((v, k) => g.fillText(v, bx + size * 0.75, by + size * (1.25 + k * 1.28)));
    g.restore();
    void (x + y + h);
  };
  /** The one sound of the page. It stands across the edge of its frame, because that is where sounds are. */
  const noise = (f) => {
    const age = t - f.came - 0.06;
    if (age < 0) return true;
    const { x, y, w, h } = f.at_;
    const [ax, ay] = f.at ?? [0.5, 0.4];
    const die = luck(f.sfx.length * 13 + 5);
    const letters = f.sfx.length;
    const big = f.big ? 1 : 0.8;
    const k = calm ? 1 : 1 - (1 - clamp(age / 0.13)) ** 2;
    const high = Math.min(h * 0.34 * big, (w * 0.62) / (letters * 0.56));
    const grow = letters > 1 ? 1.07 : 1;
    const turn_ = rad(f.tilt ? 4 + 3 * die() : 2.5);
    // Its last letter stands highest, and still on the page.
    const up = Math.max(y - high * 0.16, high * 0.06) + high * grow ** letters + Math.sin(turn_) * high * 0.6 * letters;
    g.save();
    g.globalAlpha = clamp(age / 0.05);
    const left = ax > 0.46;
    g.translate(left ? x + w * 0.035 : x + w * 0.985, ay > 0.42 ? (left ? up : up - Math.sin(turn_) * high * 0.6 * letters) : y + h - high * 0.16);
    g.rotate(-turn_);
    const s = 1 + 0.5 * (1 - k);
    g.scale(s, s);
    // A sound that breaks off is cut by the edge of the page, not by a dash.
    write(g, f.sfx, 0, 0, high, { fill: tone('stamp'), line: white, thick: 9, align: left ? 'left' : 'right', gap: 5, lean: 9, grow });
    write(g, f.sfx, 0, 0, high, { fill: tone('stamp'), line: ink, thick: 3, align: left ? 'left' : 'right', gap: 5, lean: 9, grow });
    g.restore();
    return k < 1;
  };
  /** One and the same place for one and the same person, by day and by night. Nobody ever mentions it. */
  const stand = (p) => {
    const age = t - p.came;
    const k = calm ? 1 : 1 - (1 - clamp(age / 0.2)) ** 3;
    // Three quarters of the page, unless the page is a narrow one.
    const h = Math.min(canvas.height * 0.74, (canvas.width * 0.5 * p.pic.height) / p.pic.width);
    const w = (h * p.pic.width) / p.pic.height;
    const s = canvas.height * 0.007;
    g.save();
    g.globalAlpha = calm ? clamp(age / 0.12) : clamp(age / 0.08);
    g.translate(-w * 0.12 - w * 0.1 * (1 - k), canvas.height - h);
    // A hem of paper all the way round, as if somebody had used scissors.
    g.shadowColor = white;
    for (let i = 0; i < 12; i++) {
      const a = (i / 12) * Math.PI * 2;
      g.shadowOffsetX = Math.cos(a) * s;
      g.shadowOffsetY = Math.sin(a) * s;
      g.shadowBlur = 0;
      if (i % 2 === 0) g.drawImage(p.pic, 0, 0, w, h);
    }
    g.shadowColor = 'transparent';
    g.drawImage(p.pic, 0, 0, w, h);
    g.restore();
    return k < 1;
  };
  /** The one sentence of the morning, in the air before the last frame. */
  const morning = () => {
    const f = frames[plan.last];
    if (!d.x || !f || f.came === null) return false;
    const age = t - f.came - 0.35;
    if (age < 0) return true;
    const s = Math.min(canvas.width, canvas.height);
    const size = Math.max(s * 0.038, 17 * Math.min(devicePixelRatio || 1, 2));
    const [x, y, w, h] = plan.air;
    g.save();
    g.globalAlpha = clamp(age / 0.3);
    g.fillStyle = ink;
    g.font = `italic ${size.toFixed(1)}px ${face('book')}`;
    g.textAlign = 'right';
    const lines = [''];
    for (const v of d.x.replaceAll('*', '').split(' ')) {
      const longer = `${lines.at(-1)} ${v}`.trim();
      if (g.measureText(longer).width > w * 0.62 && lines.at(-1)) lines.push(v);
      else lines[lines.length - 1] = longer;
    }
    lines.forEach((l, i) => g.fillText(l, x + w, y + h / 2 + size * (0.35 + (i - (lines.length - 1) / 2) * 1.3)));
    g.restore();
    return age < 0.4;
  };
  const draw = () => {
    if (!dirty) return;
    dirty = false;
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.clearRect(0, 0, canvas.width, canvas.height);
    frames.forEach((f, i) => {
      if (f.came !== null && f.pic) dirty = frame(f, i) || dirty;
    });
    if (pair?.pic && pair.came !== null) dirty = stand(pair) || dirty;
    for (const f of frames) if (f.sfx && f.came !== null && f.pic && !spoke) dirty = noise(f) || dirty;
    if (!roll) dirty = morning() || dirty;
  };

  // ---------------------------------------------------------- The credits: pictures on the left, names on the right

  const list = el.querySelector('.list ul');
  let was = -1;
  const reel = (dt) => {
    const each = 4.6;
    const have = frames.filter((f) => f.pic);
    if (!have.length) return;
    const k = Math.min(Math.floor(t / each), have.length - 1);
    if (k !== was) {
      was = k;
      frames.forEach((f) => (f.came = null));
      have[k].came = t;
      app.sound.play('paper', 0.35);
    }
    dirty = true;
    void dt;
  };
  let at = 0;
  const climb = (dt) => {
    if (!list) return;
    const long = list.scrollHeight - list.parentElement.clientHeight * 0.35;
    const secs = Math.max(16, (d.rows?.length ?? 0) * 1.7);
    at += ((long + list.parentElement.clientHeight) / secs) * dt * (hasty ? 6 : 1);
    list.style.transform = `translateY(${(list.parentElement.clientHeight - at).toFixed(1)}px)`;
    if (at > long + list.parentElement.clientHeight * 0.62) turn();
  };

  size();
  next();
  const go = () => {
    if (roll) return void (hasty = !hasty);
    // The first press hurries, the second one turns.
    if (hasty || shown >= order.length) return turn();
    hasty = true;
    due = Math.min(due, t + 0.05);
  };
  el.addEventListener('click', go);
  return {
    el,
    slow: calm ? 140 : 380,
    focus() {},
    look(view) {
      if (asked >= all.length || !app.h.ink) return;
      if (++n >= SETTLE) take(view);
    },
    step(dt) {
      size();
      t += dt;
      waited += dt;
      if (waited > PATIENCE && asked < all.length) {
        // No picture: then there is no page of it either.
        all[asked].gone = true;
        next();
      }
      if (all.every((p) => p.gone)) return turn();
      if (roll) {
        reel(dt);
        climb(dt);
      } else arrive();
      draw();
    },
    key(e) {
      if (!['Enter', 'NumpadEnter', 'Space', 'KeyE'].includes(e.code) || e.repeat) return false;
      e.preventDefault();
      go();
      return true;
    },
    pad(i) {
      if (i !== 0) return false;
      go();
      return true;
    },
  };
}
