// Small pieces that several windows are made of. The larger ones, everything that is paper, are in paper.js.
import { icon } from './icons.js';
import { caps, fixed } from './keys.js';

export const $ = (id) => document.getElementById(id);
export const pick = (list) => list[Math.floor(Math.random() * list.length)];
export const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
/** Slow at both ends: 0 at `a`, 1 at `b`. */
export const ease = (a, b, x) => {
  const t = clamp((x - a) / (b - a));
  return t * t * (3 - 2 * t);
};
/**
 * From Thursday night on a letter of the player's handle is gone. The core writes U+E000 in its place, into
 * every text, and wherever anything is shown there is a rubbed-out smudge instead of it.
 */
export const GONE = '\uE000';
const ESCAPES = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', [GONE]: '<i class="smudge" role="img" aria-label="a letter is missing"></i>' };
/** Any text, as a piece of the page. */
export const esc = (s) => String(s ?? '').replace(/[&<>"\uE000]/g, (c) => ESCAPES[c]);
/** The same inside of a tag, where nothing can be drawn. */
export const attr = (s) => String(s ?? '').replace(/[&<>"\uE000]/g, (c) => (c === GONE ? '_' : ESCAPES[c]));
/** A text of the core: words between asterisks lean. */
export const lean = (s) => esc(s).replace(/\*([^*]+)\*/g, '<em>$1</em>');
/** The same with the keys it mentions drawn into it. */
export const rich = (s) => caps(lean(s));
export const make = (cls, html = '', tag = 'div') => {
  const el = document.createElement(tag);
  el.className = cls;
  el.innerHTML = html;
  return el;
};
export const upper = (t) => t.charAt(0).toUpperCase() + t.slice(1);
export const roman = (n) => ['', 'I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X'][n] ?? String(n);
const quietly = matchMedia('(prefers-reduced-motion: reduce)');
/** Less motion, whether the system asks for it or the settings do. */
export const calm = {
  get matches() {
    return quietly.matches || document.documentElement.classList.contains('still');
  },
};
/**
 * Every style sheet says what it does for people whose system asks for less motion. Whoever asks in the settings gets
 * the very same rules, so nobody has to write them twice.
 */
export function settle(on) {
  document.getElementById('settled')?.remove();
  if (!on || quietly.matches) return;
  const el = document.createElement('style');
  el.id = 'settled';
  for (const s of document.styleSheets) {
    try {
      for (const r of s.cssRules) if (r instanceof CSSMediaRule && /prefers-reduced-motion/.test(r.conditionText)) el.append([...r.cssRules].map((x) => x.cssText).join('\n'));
    } catch {
      // A sheet from somewhere else keeps its rules to itself.
    }
  }
  document.head.append(el);
}

/** What the keys do in a window, for its last line: [key, button, word]. */
export const feet = (...list) => `<span class="feet">${list.map(([k, p, t]) => (t ? `<span>${fixed(k, p)} ${t}</span>` : `<span class="one">${fixed(k, p)}</span>`)).join('')}</span>`;
/** The way out of a window, for fingers. */
export const shut = `<button class="shut" data-shut tabindex="-1" aria-label="Close">${icon('cross')}</button>`;

/** Everything the cursor can stand on. */
export const STOPS = 'button:not(:disabled):not([tabindex="-1"]), input:not([tabindex="-1"]), textarea:not([tabindex="-1"]), [tabindex="0"]';
export const stops = (el) => [...el.querySelectorAll(STOPS)].filter((e) => e.offsetParent);
/** Draws a page again and leaves the cursor where it was, or close by. */
export function again(el, draw) {
  const now = document.activeElement;
  const at = stops(el).indexOf(now);
  const name = (b) => JSON.stringify(b.dataset);
  const id = at >= 0 && name(now);
  draw();
  if (at < 0) return;
  const all = stops(el);
  (all.find((b) => name(b) === id) ?? all[Math.min(at, all.length - 1)])?.focus({ preventScroll: true });
}

/** A number that runs to its new value. */
export function run(el, to, show = (v) => v, secs = 0.5) {
  const from = el.now ?? to;
  el.now = to;
  cancelAnimationFrame(el.runs);
  if (from === to || calm.matches) return void (el.textContent = show(to));
  const t0 = performance.now();
  const go = (t) => {
    const k = clamp((t - t0) / (1000 * secs));
    el.textContent = show(Math.round(from + (to - from) * (1 - (1 - k) ** 3)));
    if (k < 1) el.runs = requestAnimationFrame(go);
  };
  el.runs = requestAnimationFrame(go);
}
/** Plays an element's animation from the start. */
export const replay = (el, name) => {
  el.classList.remove(name);
  void el.offsetWidth;
  el.classList.add(name);
};
/** Lets something fade, and then it is gone. */
export const away = (el, ms = 420) => {
  if (!el || el.classList.contains('leave')) return;
  el.classList.add('leave');
  setTimeout(() => el.remove(), ms);
};

// ------------------------------------------------------------ For whatever changes sixty times a second

/** These touch the page only when there is something new to say. */
export const text = (el, v) => {
  v = String(v ?? '');
  if (el.t === v) return;
  el.t = v;
  if (v.includes(GONE)) el.innerHTML = esc(v);
  else el.textContent = v;
};
export const vary = (el, name, v) => {
  const s = typeof v === 'number' ? v.toFixed(3) : v;
  el.v ??= {};
  if (el.v[name] !== s) el.style.setProperty(name, (el.v[name] = s));
};
export const show = (el, on) => {
  if (el.hidden === !!on) el.hidden = !on;
};
export const mark = (el, name, on) => {
  el.c ??= {};
  if (el.c[name] !== !!on) el.classList.toggle(name, (el.c[name] = !!on));
};
export const data = (el, name, v) => {
  if (el.dataset[name] !== v) el.dataset[name] = v;
};
/** Only draws again if what it is drawn from has changed. */
export const once = (el, key, draw) => {
  if (el.key === key) return false;
  el.key = key;
  draw();
  return true;
};

// ------------------------------------------------------------ Colours and faces for canvases

let sheet = null;
/** A colour of style.css: `tone('stamp', 0.5)`. */
export function tone(name, a = 1) {
  sheet ??= getComputedStyle(document.documentElement);
  tone.kept ??= {};
  tone.kept[name] ??= sheet.getPropertyValue(`--${name}`).trim();
  return a === 1 ? `rgb(${tone.kept[name]})` : `rgb(${tone.kept[name]} / ${a})`;
}
/** And a face: `face('cond')`. */
export function face(name) {
  sheet ??= getComputedStyle(document.documentElement);
  face.kept ??= {};
  return (face.kept[name] ??= sheet.getPropertyValue(`--f-${name}`).trim());
}
