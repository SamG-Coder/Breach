// The stack of windows: which one is in front, where the cursor stands, and the keys that every window
// understands. What a window looks like is its own business: one file each in ui/, with a style sheet of
// the same name beside it.
import { doing, touched } from './keys.js';
import { $, STOPS, stops } from './parts.js';
import { Talk } from './talk.js';

/**
 * Every window there is. A new one takes one word here and two files, `ui/<name>.js` and `ui/<name>.css`.
 *
 *     export default function desk(ui, arg) {
 *       const el = make('desk', '…');
 *       return { el, step(dt, h) {}, key(e, act) { return false; }, close() {}, stay: true };
 *     }
 *
 * What it gives back:
 *   el                its element; it fills the screen
 *   step(dt, h)       every frame while it is in front; `h` is what the core says about this picture
 *   key(e, act)       a key; `act` is what the player has bound it to (`call`, `use`, `guard` …) or nothing.
 *                     True if it meant something here
 *   pad(i)            a button of the gamepad, by its number, before it is turned into a key. True if used
 *   focus()           where the cursor begins; otherwise it is the first thing one can stand on
 *   renew(arg)        the game wants the same window again, say for a second letter. Without this it is
 *                     closed and opened anew
 *   close()           it is going
 *   stay              Esc does not close it
 *   over              what is below it stays visible
 *   live              the player opened it and the game goes on behind it all the same
 *   bare              the HUD stays where it is
 *   writes            there is something to type
 *
 * If it gives back nothing it cannot be opened now, and the player hears a small no.
 *
 * What it can use: `ui.ask('desk stamp 2')` talks to the core and gives back what it answers.
 * `ui.app.on('stamp', f)` listens to events, and stops by itself when the window goes. `ui.done()` tells the game
 * that the player wants to put this window away; the game then takes its name out of `h.up`, and it closes.
 * `ui.app.sound.play('paper')`, `ui.app.settings`, `ui.app.skin` ('day' or 'night'). Focus follows the mouse,
 * the arrow keys and the stick by itself: buttons are enough, and `:focus` is the only highlight there is.
 */
const NAMES = ['title', 'saves', 'sure', 'code', 'pause', 'settings', 'credits', 'badge', 'make', 'desk', 'meet', 'slots', 'phone', 'read', 'oath', 'smith', 'bind', 'record', 'page', 'book', 'map'];

const WAYS = { ArrowDown: [0, 1], ArrowUp: [0, -1], ArrowRight: [1, 0], ArrowLeft: [-1, 0] };
const STEPS = { back: [0, 1], forward: [0, -1], right: [1, 0], left: [-1, 0] };
const typing = (e) => e instanceof HTMLTextAreaElement || (e instanceof HTMLInputElement && e.type !== 'range' && e.type !== 'checkbox');

export class Ui {
  /** `app` brings the game, settings and sound together; see main.js. */
  constructor(app) {
    this.app = app;
    this.stack = [];
    this.made = new Map();
    this.talk = new Talk(app);
    this.root = document.createElement('div');
    this.root.id = 'screens';
    document.body.append(this.root);
    // One cursor for everything: the mouse carries it along.
    this.root.addEventListener('pointermove', (e) => {
      if (e.pointerType === 'touch' || (!e.movementX && !e.movementY)) return;
      const b = e.target.closest?.(STOPS);
      if (!b || b === document.activeElement || typing(document.activeElement)) return;
      b.focus({ preventScroll: true });
      app.sound.play('point', 0.12);
    });
    // The cross in the corner of a window, for people without an Esc key.
    this.root.addEventListener(
      'click',
      (e) => {
        if (!e.target.closest?.('[data-shut]')) return;
        e.stopPropagation();
        this.back();
      },
      true
    );
    /** Fetches all of them, while everybody waits for the engine anyway. */
    this.ready = Promise.all(
      NAMES.map(async (name) => {
        const css = document.createElement('link');
        css.rel = 'stylesheet';
        css.href = new URL(`./ui/${name}.css`, import.meta.url);
        const there = new Promise((ok) => (css.onload = css.onerror = ok));
        document.head.append(css);
        try {
          this.made.set(name, (await import(`./ui/${name}.js`)).default);
        } catch (e) {
          // One broken window must not keep the others shut.
          console.error(`The window "${name}" is not there:`, e);
        }
        await there;
      })
    );
  }

  /** One step back, as if by Esc. */
  back() {
    this.key({ code: 'Escape', key: 'Escape', target: document.body, preventDefault() {} });
  }
  get top() {
    return this.stack.at(-1);
  }
  get open() {
    return this.top?.name ?? null;
  }
  has(name) {
    return this.stack.some((s) => s.name === name);
  }
  ask(line) {
    return this.app.command(line);
  }
  /** Asks the game to put its window away. False if that cannot be yet. */
  done() {
    const s = this.stack.findLast((x) => x.game);
    if (!s) return false;
    return this.ask(`${s.name} done`) !== false;
  }

  /** `by` is there if the game wants it: `{ n }`, the number of this opening. */
  show(name, arg, by = null) {
    const make = this.made.get(name);
    if (!make) return false;
    // Whatever it listens to belongs to it, and goes with it.
    const [s, ears] = this.app.gather(() => make(this, arg));
    if (!s) {
      ears.forEach((off) => off());
      return false;
    }
    Object.assign(s, { name, ears, game: !!by, n: by?.n });
    s.el.classList.add('screen', `w-${name}`);
    const below = this.top;
    if (below) {
      below.last = document.activeElement;
      // Another window on top hides the one below.
      if (s.over) s.el.classList.add('over');
      else below.el.hidden = true;
    }
    this.stack.push(s);
    this.root.append(s.el);
    const own = s.el.querySelector('[autofocus]');
    // Fingers need no cursor, and a keyboard that jumps up by itself is in the way.
    if (touched()) document.activeElement?.blur?.();
    else if (own) own.focus();
    else if (s.focus) s.focus();
    else this.first(s.el);
    this.app.changed();
    return true;
  }
  close() {
    const s = this.stack.pop();
    if (!s) return;
    s.close?.();
    s.ears.forEach((off) => off());
    s.el.classList.add('leave');
    s.el.inert = true;
    setTimeout(() => s.el.remove(), s.slow ?? 180);
    const below = this.top;
    document.activeElement?.blur?.();
    if (below) {
      below.el.hidden = false;
      if (!touched()) below.last?.focus?.({ preventScroll: true });
    }
    this.app.changed();
  }
  closeAll() {
    while (this.stack.length) this.close();
  }
  step(dt, h) {
    this.top?.step?.(dt, h);
  }

  /** `h.up` names the window the game wants open, `h.upn` counts openings. When the name goes, so does the window. */
  follow(h) {
    const at = this.stack.findIndex((s) => s.game);
    const s = this.stack[at];
    if (s && s.name === h.up) {
      if (s.n === h.upn) return;
      if (s.renew) {
        s.n = h.upn;
        return s.renew(h.uparg);
      }
    }
    if (s) while (this.stack.length > at) this.close();
    if (h.up && !this.show(h.up, h.uparg, { n: h.upn })) {
      // Nobody has built it, or it has nothing to show. The story must not wait for it.
      console.warn(`No window for "${h.up}"`);
      this.ask(`${h.up} done`);
    }
  }

  // ------------------------------------------------------------ The cursor

  first(el) {
    if (!touched()) stops(el)[0]?.focus({ preventScroll: true });
  }
  /** To the next thing in a direction, the way it looks. */
  go(dx, dy) {
    const s = this.top;
    if (!s) return;
    const all = stops(s.el);
    const el = document.activeElement;
    if (!all.includes(el)) return this.first(s.el);
    const a = el.getBoundingClientRect();
    let best = null;
    let least = Infinity;
    const look = (r) => {
      const along = dx > 0 ? r.left - a.right : dx < 0 ? a.left - r.right : dy > 0 ? r.top - a.bottom : a.top - r.bottom;
      const beside = dx ? Math.max(0, r.top - a.bottom, a.top - r.bottom) : Math.max(0, r.left - a.right, a.left - r.right);
      const off = dx ? Math.abs(r.top + r.height / 2 - a.top - a.height / 2) : Math.abs(r.left + r.width / 2 - a.left - a.width / 2);
      return { along, score: Math.max(0, along) + beside * 3 + off * 0.3 };
    };
    // Things that lie crooked overlap a little.
    const slack = Math.min(a.width, a.height) * 0.35 + 5;
    for (const b of all) {
      if (b === el) continue;
      const { along, score } = look(b.getBoundingClientRect());
      if (along >= -slack && score < least) [best, least] = [b, score];
    }
    // At the end of a list it begins again at the other end.
    if (!best && dy) {
      const col = all.filter((b) => {
        const r = b.getBoundingClientRect();
        return Math.min(r.right, a.right) - Math.max(r.left, a.left) > 0;
      });
      best = dy > 0 ? col[0] : col.at(-1);
    }
    if (!best || best === el) return;
    best.focus({ preventScroll: true });
    best.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    // In a list with a page beside it, standing on a line opens it.
    if ('pick' in best.dataset) return best.click();
    this.app.sound.play('point', 0.18);
  }

  /** A key while a window is open. */
  key(e) {
    const s = this.top;
    if (!s) return;
    const text = typing(e.target);
    // Holding a key down chooses once.
    if (e.repeat && !text && ['Enter', 'NumpadEnter', 'Space'].includes(e.code)) return e.preventDefault();
    const act = text ? null : doing(e.code);
    if (s.key?.(e, act)) return;
    if (e.code === 'Escape' || (act && s.also?.includes(act))) {
      e.preventDefault();
      if (s.stay) return;
      this.app.sound.play('next');
      if (!s.game) return this.close();
      // The game says whether its window may go. If not, there is still the way out of everything.
      if (!this.done()) this.show('pause');
      return;
    }
    const way = WAYS[e.code] ?? STEPS[act];
    if (way && !text) {
      e.preventDefault();
      this.go(...way);
    }
  }
}
