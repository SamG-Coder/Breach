// Broken glass. Every fracture in the game comes from here: the one across the title, the one in each slab
// of the night, the ones in a seal and in a word. The same number always breaks the same way.

/** A row of numbers between 0 and 1 that only looks like chance. */
export function luck(seed) {
  let a = (seed * 2654435761) >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/**
 * A line from `a` to `b` the way glass breaks: straight for a while, a sudden turn, straight again.
 * `jag` is how far it strays to the side, `bits` into how many pieces it falls, `twigs` how many small
 * ones leave it, and `reach` how long those get.
 */
export function fracture(seed, a, b, { jag = 8, bits = 7, twigs = 0, reach = 24 } = {}) {
  const die = luck(seed);
  const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
  const l = Math.hypot(dx, dy) || 1;
  const [nx, ny] = [-dy / l, dx / l];
  const main = [a];
  let side = die() < 0.5 ? 1 : -1;
  for (let i = 1; i < bits; i++) {
    const t = (i + (die() - 0.5) * 0.75) / bits;
    // Mostly from one side to the other, now and then twice to the same.
    if (die() < 0.8) side = -side;
    const off = side * jag * (0.25 + 0.75 * die());
    main.push([a[0] + dx * t + nx * off, a[1] + dy * t + ny * off]);
  }
  main.push(b);
  const small = [];
  for (let k = 0; k < twigs; k++) {
    const i = 1 + Math.floor(((k + die() * 0.8) / twigs) * (main.length - 2));
    const [x, y] = main[Math.min(i, main.length - 2)];
    // They leave at a sharp angle and never look back.
    const way = Math.atan2(dy, dx) + (die() < 0.5 ? 1 : -1) * (0.45 + 0.6 * die());
    const far = reach * (0.45 + 0.55 * die());
    const bend = way + (die() - 0.5) * 0.7;
    const knee = [x + Math.cos(way) * far * 0.45, y + Math.sin(way) * far * 0.45];
    small.push([[x, y], knee, [knee[0] + Math.cos(bend) * far * 0.55, knee[1] + Math.sin(bend) * far * 0.55]]);
  }
  return { main, twigs: small };
}

export const points = (line) => line.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join(' ');
const trace = (line) => `M${line.map(([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`).join('L')}`;

/**
 * The two edges of a line that has opened: `wide(t)` is how far apart they stand at `t`, from 0 to 1 along
 * the way. The edges are not quite the same, or it would look like a ribbon.
 */
export function open(line, wide, seed = 1) {
  const die = luck(seed + 99);
  const n = line.length - 1;
  const one = line.map(([x, y], i) => [x - (wide(i / n) / 2) * (0.75 + 0.5 * die()), y]);
  const two = line.map(([x, y], i) => [x + (wide(i / n) / 2) * (0.75 + 0.5 * die()), y]);
  return [one, two];
}

let used = 0;
/**
 * The sheet of glass behind a window of the night, with the one line that runs through it. `at` and `to`
 * say where it begins at the top and ends at the bottom, in hundredths of the width; with `flat` it runs
 * from the left edge to the right one instead, and they are hundredths of the height.
 */
export function slab(seed, at = 62, to = at - 9, { flat = false, twigs = 3, jag = 2.4, bits = 8 } = {}) {
  const [a, b] = flat ? [[0, at], [100, to]] : [[at, 0], [to, 100]];
  const { main, twigs: small } = fracture(seed, a, b, { jag, bits, twigs, reach: 16 });
  const side = flat ? `${points(main)} 100,100 0,100` : `${points(main)} 100,100 100,0`;
  const n = ++used;
  return `<svg class="slab" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    <defs><linearGradient id="sl${n}" x1="0" y1="0" x2="${flat ? 1 : 0}" y2="${flat ? 0 : 1}"><stop offset=".08" stop-color="rgb(var(--cyan))" stop-opacity="0"/><stop offset=".3" stop-color="rgb(var(--cyan))"/><stop offset=".62" stop-color="rgb(var(--violet))"/><stop offset=".94" stop-color="rgb(var(--violet))" stop-opacity="0"/></linearGradient></defs>
    <polygon class="far" points="${side}"/><path class="glow" stroke="url(#sl${n})" d="${trace(main)}"/>
    ${small.map((s) => `<path class="twig" d="${trace(s)}"/>`).join('')}<path class="line" d="${trace(main)}"/></svg>`;
}

/** Lines that run out from a blow, for a screen that has just been hit: `w` by `h`, from `x, y` on. */
export function shatter(seed, w, h, x, y, { rays = 11, rings = 2 } = {}) {
  const die = luck(seed);
  const out = [];
  const ends = [];
  for (let i = 0; i < rays; i++) {
    const a = ((i + (die() - 0.5) * 0.7) / rays) * Math.PI * 2;
    const far = Math.hypot(w, h) * (0.55 + 0.35 * die());
    const ray = fracture(seed * 31 + i, [x, y], [x + Math.cos(a) * far, y + Math.sin(a) * far], { jag: far * 0.018, bits: 7, twigs: 1, reach: far * 0.16 });
    out.push(ray.main, ...ray.twigs);
    ends.push(ray.main);
  }
  // Between the rays it breaks across.
  for (let r = 0; r < rings; r++)
    for (let i = 0; i < rays; i++) {
      if (die() < 0.35) continue;
      const k = 1 + r * 2;
      out.push([ends[i][k], ends[(i + 1) % rays][k]]);
    }
  return out.map((l) => `<path d="${trace(l)}"/>`).join('');
}
