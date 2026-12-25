// The land of the Marches, roughly: enough of it to draw a map without the engine. The numbers are those of
// crates/core/src/terrain.rs, and the hand that draws is that of game/chart.rs.
import { luck } from '../crack.js';

const SEA = -31;
const COUNTRY = [-330, 360, 57, -420, 330, 59, -470, 430, 62, -380, 470, 58, -280, 450, 54, -225, 370, 47, -240, 480, 44, -130, 430, 26, -110, 520, 26, -390, 215, 38, -336, 165, 28, -262, 178, 18, -196, 214, 9, -146, 231, 3, -90, 330, 7, -20, 400, 8, 40, 480, 8, -60, 480, 12, -100, 190, 3, -50, 215, 3.2, 20, 250, 3.6, 80, 250, 4.2, 130, 200, 5, 130, 120, 6, -60, 130, 4, 0, 120, 3.8, 60, 140, 4, -130, 110, 8, -190, 70, 15, 0, 20, 9, 95, 40, 8, 200, 0, 3.5, 200, 130, 3, 320, 10, 3, 320, 150, 2.4, 440, 20, 3.2, 450, 150, 2.8, 530, 60, 6, 585, 112, 8.4, 210, 330, 3, 270, 270, 2.6, 160, 400, 4, 0, -75, 14, -120, -80, 17, 130, -70, 12.5, 0, -150, 15, -100, -160, 19, 120, -150, 13, 250, -120, 9, 400, -120, 8, 480, -60, 7, -20, -215, 17, 200, -200, 15, 420, -200, 13, 0, -520, 31, 130, -520, 31, -120, -500, 33, -220, -420, 37, 260, -520, 30, 400, -520, 27, 500, -540, 26, -200, -70, 22, -250, -20, 27, -200, -180, 28, -340, -230, 30, -490, -230, 52, -420, -90, 43, -330, -60, 36, -470, -10, 48, -420, -400, 50, -300, -430, 44, -470, 150, 52, -620, -100, 64, -620, -350, 68, -580, 250, 66, -580, 420, 68, -600, 560, 64, 130, -640, 40, -60, -660, 44, 300, -660, 38, 500, -680, 36, -900, -300, 96, -900, 200, 88, -900, 600, 84];
const COAST = [900, -2300, 700, -1250, 735, -900, 650, -700, 575, -560, 600, -420, 560, -290, 520, -180, 505, -60, 532, 18, 576, 62, 612, 86, 623, 112, 612, 139, 578, 162, 528, 182, 466, 212, 415, 264, 372, 330, 300, 372, 236, 420, 206, 470, 190, 520, 146, 546, 96, 524, 40, 530, -40, 560, -130, 552, -230, 528, -330, 530, -430, 560, -540, 650, -700, 760, -1000, 1010];
const RIVER = [-1000, -90, -720, 10, -545, 56, -420, 70, -320, 80, -240, 113, -176, 169, -130, 215, -84, 261, -38, 304, 14, 340, 62, 380, 104, 432, 142, 492, 172, 600];
const STEP = [-545, 900, -505, 560, -498, 420, -522, 300, -506, 210, -522, 120, -552, 50, -572, -30, -560, -130, -552, -250, -506, -372, -420, -466, -306, -530, -190, -574, -70, -592, 40, -574, 130, -560, 218, -572, 330, -592, 450, -600, 560, -612, 720, -640, 900, -660];
const TABLE = [-168, -300, -134, -246, -60, -224, 30, -234, 96, -216, 170, -240, 262, -232, 330, -258, 410, -222, 500, -254, 640, -262, 680, -330, 640, -420, 480, -450, 400, -424, 300, -456, 210, -428, 120, -452, 40, -454, -60, -440, -140, -410, -178, -360, -168, -300];
const CUT = [-14, -190, -20, -230, -8, -262, -14, -300, 0, -340, 16, -376, 10, -412, 40, -450, 56, -474];
const ROADS = [
  [-330, 360, -317, 322, -336, 281, -383, 251, -401, 204, -371, 157, -316, 137, -258, 157, -207, 194, -170, 230, -152, 237],
  [-140, 225, -120, 205, -100, 193, -74, 200, -44, 227, -6, 258, 38, 284, 84, 278, 114, 240, 126, 184, 121, 126, 106, 82, 88, 56, 54, 34],
  [-52, 20, -78, 12, -108, -10, -152, -60, -196, -112, -248, -158, -300, -206, -340, -230],
  [-340, -230, -362, -286, -334, -350, -266, -394, -192, -436, -110, -474, -30, -484, 50, -466],
  [5, -56, 5, -86, -4, -118, -22, -152, -14, -190, -20, -230, -8, -262, -14, -300, 0, -340, 16, -376, 10, -412, 40, -450, 88, -498, 130, -520],
  [-46, 152, 18, 120, 64, 86, 86, 53, 91, 18, 120, -12, 166, -34],
  [95, 40, 560, 110],
];
const pairs = (a) => Array.from({ length: a.length / 2 }, (_, i) => [a[i * 2], a[i * 2 + 1]]);
/** The same way with its corners rounded off. */
export function smooth(pts, n = 6) {
  const at = (i) => pts[Math.min(pts.length - 1, Math.max(0, i))];
  const out = [];
  for (let i = 0; i < pts.length - 1; i++)
    for (let k = 0; k < n; k++) {
      const t = k / n;
      const [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
      out.push([0, 1].map((j) => 0.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3)));
    }
  return [...out, pts.at(-1)];
}
export const roads = ROADS.map((r) => smooth(pairs(r)));
/** A line as a flat row of numbers, for going along it a hundred thousand times. */
const flat = (line) => Float64Array.from(line.flat());
const near = (l, x, z) => {
  let best = 1e18;
  for (let i = 0; i < l.length - 2; i += 2) {
    const dx = l[i + 2] - l[i];
    const dz = l[i + 3] - l[i + 1];
    let t = ((x - l[i]) * dx + (z - l[i + 1]) * dz) / (dx * dx + dz * dz || 1);
    t = t < 0 ? 0 : t > 1 ? 1 : t;
    const u = l[i] + dx * t - x;
    const v = l[i + 1] + dz * t - z;
    const d = u * u + v * v;
    if (d < best) best = d;
  }
  return Math.sqrt(best);
};
const inside = (l, x, z) => {
  let odd = false;
  for (let i = 0, j = l.length - 2; i < l.length; j = i, i += 2) if (l[i + 1] > z !== l[j + 1] > z && x < ((l[j] - l[i]) * (z - l[i + 1])) / (l[j + 1] - l[i + 1]) + l[i]) odd = !odd;
  return odd;
};
const ss = (a, b, x) => {
  const t = Math.min(1, Math.max(0, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const hash = (x, y, s) => {
  let h = (x * 374761393 + y * 668265263 + s * 982451653) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const noise = (x, y, s) => {
  const [i, j] = [Math.floor(x), Math.floor(y)];
  const [u, v] = [ss(0, 1, x - i), ss(0, 1, y - j)];
  const a = hash(i, j, s) * (1 - u) + hash(i + 1, j, s) * u;
  const b = hash(i, j + 1, s) * (1 - u) + hash(i + 1, j + 1, s) * u;
  return (a * (1 - v) + b * v) * 2 - 1;
};
const fbm = (x, y, s) => noise(x, y, s) + 0.5 * noise(x * 2, y * 2, s + 1) + 0.25 * noise(x * 4, y * 4, s + 2);
const L = { coast: flat(smooth(pairs(COAST), 3)), river: flat(smooth(pairs(RIVER), 4)), step: flat(smooth(pairs(STEP), 3)), table: flat(smooth(pairs(TABLE), 3)), cut: flat(smooth(pairs(CUT), 4)) };
const LAND = Float64Array.from([...L.coast, -3000, 1010, -3000, -3000, 900, -3000]);
const BACK = Float64Array.from([...L.step, 3000, -660, 3000, -3000, -3000, -3000, -3000, 900]);
const forest = (x, z) => Math.max(ss(175, 120, Math.hypot(x + 340, z + 230)), ss(26, 12, Math.hypot(x - 330, z + 60)) * 0.9, ss(30, 14, Math.hypot(x - 170, z - 380)) * 0.8, ss(60, 20, Math.hypot(x + 540, z - 480)) * 0.7);

function height(x, z) {
  let sum = 0;
  let all = 0;
  for (let i = 0; i < COUNTRY.length; i += 3) {
    const q = (x - COUNTRY[i]) ** 2 + (z - COUNTRY[i + 1]) ** 2 + 900;
    const w = 1 / (q * Math.sqrt(q));
    sum += COUNTRY[i + 2] * w;
    all += w;
  }
  let h = sum / all;
  h += fbm(x / 230, z / 230, 5) * Math.min(20, Math.max(0.5, (h - 2) * 0.12));
  const wob = fbm(x / 70, z / 70, 9) * 12;
  const t = near(L.table, x, z) * (inside(L.table, x, z) ? 1 : -1) + wob;
  h += (Math.max(h, 47 + 3 * noise(x / 90, z / 90, 4)) - h) * ss(-7, 7, t);
  h += (Math.min(h, 23) - h) * ss(17, 11, near(L.cut, x, z) + wob * 0.2);
  h += 17 * ss(-6, 6, near(L.step, x, z) * (inside(BACK, x, z) ? 1 : -1) + wob * 0.7);
  if (x > -552) h += (SEA - 4 - h) * ss(24, 9, near(L.river, x, z) - ss(20, 90, Math.hypot(x + 130, z - 215)) * 8 + wob * 0.4);
  h += (SEA - 7 - h) * ss(8, -8, near(L.coast, x, z) * (inside(LAND, x, z) ? 1 : -1) + wob * 0.6 + (Math.hypot(x - 585, z - 112) < 60 ? 10 : 0));
  return h;
}

/** `n` by `n` pixels of RGBA, like `chart(n)` of the module. */
export function chart(n, x0 = -680, z0 = -680, side = 1360) {
  // Heights on a coarse net; nobody will walk on them. Then one for every pixel, and a row more on each side.
  const m = 300;
  const net = new Float32Array((m + 1) * (m + 1));
  for (let j = 0; j <= m; j++) for (let i = 0; i <= m; i++) net[j * (m + 1) + i] = height(x0 + (i / m) * side, z0 + (j / m) * side) - SEA;
  const w = n + 2;
  const hs = new Float32Array(w * w);
  for (let j = 0; j < w; j++)
    for (let i = 0; i < w; i++) {
      const u = Math.min(m - 0.001, Math.max(0, ((i - 1) / n) * m));
      const v = Math.min(m - 0.001, Math.max(0, ((j - 1) / n) * m));
      const [a, b] = [u | 0, v | 0];
      const [s, t] = [u - a, v - b];
      const k = b * (m + 1) + a;
      hs[j * w + i] = (net[k] * (1 - s) + net[k + 1] * s) * (1 - t) + (net[k + m + 1] * (1 - s) + net[k + m + 2] * s) * t;
    }
  const px = side / n;
  const img = new Float32Array(n * n * 3);
  const c = [0, 0, 0];
  const mix = (r, g, b, k) => {
    c[0] += (r - c[0]) * k;
    c[1] += (g - c[1]) * k;
    c[2] += (b - c[2]) * k;
  };
  const INK = [0.27, 0.21, 0.17];
  for (let j = 0; j < n; j++)
    for (let i = 0; i < n; i++) {
      const k = (j + 1) * w + i + 1;
      const x = x0 + i * px;
      const z = z0 + j * px;
      const y = hs[k];
      const gx = (hs[k + 1] - hs[k - 1]) / (2 * px);
      const gz = (hs[k + w] - hs[k - w]) / (2 * px);
      const grain = 1 + 0.018 * noise(x * 0.21, z * 0.21, 5);
      c[0] = 0.925 * grain;
      c[1] = 0.895 * grain;
      c[2] = 0.835 * grain;
      if (y < 0) {
        mix(0.6, 0.7, 0.72, 0.72 + 0.12 * Math.min(1, -y / 9));
        mix(0.33, 0.44, 0.48, 0.38 * ss(3.2, 0, -y) * ss(0.16, 0.05, (-y * 2.1) % 1));
      } else {
        const shade = Math.max(-0.9, Math.min(0.9, (gx * 0.7 + gz * 0.71) * 1.25));
        const much = Math.min(0.5, Math.abs(shade) * 0.42);
        if (shade > 0) mix(0.99, 0.99, 0.99, much);
        else mix(0.42, 0.34, 0.27, much);
        mix(0.74, 0.76, 0.6, 0.32 * ss(0.15, 0.6, forest(x, z)));
        const off = (Math.abs(y / 8 - Math.round(y / 8)) * 8) / Math.max(0.02, Math.hypot(gx, gz));
        const every = Math.round(y / 8) % 5 === 0;
        mix(...INK, ss(every ? 1.5 : 1, 0.2, off / px) * (every ? 0.34 : 0.17));
      }
      if (y < 0 !== hs[k + 1] < 0 || y < 0 !== hs[k + w] < 0) mix(...INK, 0.62);
      img[(j * n + i) * 3] = c[0];
      img[(j * n + i) * 3 + 1] = c[1];
      img[(j * n + i) * 3 + 2] = c[2];
    }
  const dot = (x, z, r, c, a) => {
    const [u, v, k] = [(x - x0) / px, (z - z0) / px, r / px];
    for (let j = Math.max(0, Math.floor(v - k - 1)); j < Math.min(n, v + k + 2); j++)
      for (let i = Math.max(0, Math.floor(u - k - 1)); i < Math.min(n, u + k + 2); i++) {
        const w = Math.min(1, Math.max(0, k - Math.hypot(i - u, j - v) + 0.5)) * a;
        const o = (j * n + i) * 3;
        for (let q = 0; q < 3; q++) img[o + q] += (c[q] - img[o + q]) * w;
      }
  };
  const die = luck(31);
  for (let a = 0; a < side / 15; a++)
    for (let b = 0; b < side / 15; b++) {
      const [x, z] = [x0 + (b + die()) * 15, z0 + (a + die()) * 15];
      if (forest(x, z) <= 0.28 + 0.3 * die()) continue;
      const s = 3 + 1.4 * die();
      for (let k = 0; k < 7; k++) dot(x, z + (k / 6 - 0.7) * s * 1.9, 0.5 + (k / 6) * s * 0.42, [0.34, 0.38, 0.27], 0.42);
      dot(x, z + s * 0.95, 0.9, INK, 0.5);
    }
  for (const r of roads) {
    let run = 0;
    for (let i = 0; i < r.length - 1; i++) {
      const l = Math.hypot(r[i + 1][0] - r[i][0], r[i + 1][1] - r[i][1]);
      for (let d = 0; d < l; d += 0.9) if ((run + d) % 13 < 8.5) dot(r[i][0] + ((r[i + 1][0] - r[i][0]) * d) / l, r[i][1] + ((r[i + 1][1] - r[i][1]) * d) / l, 1.7, INK, 0.55);
      run += l;
    }
  }
  const out = new Uint8ClampedArray(n * n * 4);
  for (let k = 0; k < n * n; k++) {
    for (let q = 0; q < 3; q++) c[q] = img[k * 3 + q];
    mix(0.7, 0.6, 0.48, 0.55 * ss(0.82, 1.05, Math.max(Math.abs(((k % n) / n) * 2 - 1), Math.abs((Math.floor(k / n) / n) * 2 - 1))));
    for (let q = 0; q < 3; q++) out[k * 4 + q] = c[q] * 255;
    out[k * 4 + 3] = 255;
  }
  return out;
}
