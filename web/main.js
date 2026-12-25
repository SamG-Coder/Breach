// Ties everything together: loading, the loop, keys, mouse, fingers, gamepad, saving.
import { Curtain } from './curtain.js';
import { photo } from './faces.js';
import { Hints } from './hints.js';
import { Hud } from './hud.js';
import { icon } from './icons.js';
import { doing, device, handheld, onNames, ownKeys, padded, touched, useKeys } from './keys.js';
import { Looks } from './looks.js';
import { CORE, DEFAULTS, TEXT } from './options.js';
import { buttons, rumble, scroll, steer } from './pad.js';
import { inkwell } from './paper.js';
import { $, attr, clamp, make, replay, settle } from './parts.js';
import { Saves } from './saves.js';
import { Sound } from './sound.js';
import { eye, glass, stay } from './touch.js';
import { Ui } from './ui.js';

// The bench brings an engine of its own, made of cardboard; see bench.js.
const { boot, NoWebGPU } = await import(document.documentElement.dataset.engine ?? './boot.js');

// ------------------------------------------------------------ What stays between visits

const box = {
  get(k) {
    try {
      return JSON.parse(localStorage.getItem(`breach.${k}`));
    } catch {
      return null;
    }
  },
  set(k, v) {
    try {
      localStorage.setItem(`breach.${k}`, JSON.stringify(v));
      return true;
    } catch {
      return false;
    }
  },
  drop(k) {
    try {
      localStorage.removeItem(`breach.${k}`);
    } catch {
      // Then there was nothing.
    }
  },
};
const settings = { ...DEFAULTS, ...box.get('settings') };
useKeys(box.get('keys'));

// ------------------------------------------------------------ The app

/** Who wants to know what. While a window is being made, whatever it listens to belongs to it. */
const ears = new Map();
let nursery = null;

const app = {
  game: null,
  settings,
  sound: new Sound(settings),
  box,
  saves: new Saves(box),
  hints: null,
  hud: null,
  ui: null,
  /** What the core said about the last picture. */
  h: { m: 'title' },
  /** Which half of the week it is: `day` is stationery, `night` is glass. */
  skin: 'night',
  /** Is a week being played, or is this the title? */
  playing: false,
  busy: true,
  /** Is the picture being made anew? Then nothing may be drawn. */
  resting: false,
  /** How long this week has been played, in seconds. */
  secs: 0,

  /** Calls `f` whenever the core reports an event of this name. Gives back how to stop listening. */
  on(name, f) {
    if (!ears.has(name)) ears.set(name, new Set());
    ears.get(name).add(f);
    const off = () => ears.get(name).delete(f);
    nursery?.push(off);
    return off;
  },
  /** Runs `make` and gives back what it made, and everything it has begun to listen to. */
  gather(make) {
    const was = nursery;
    const mine = (nursery = []);
    try {
      return [make(), mine];
    } finally {
      nursery = was;
    }
  },
  tell(e) {
    for (const f of [...(ears.get(e.e) ?? [])]) f(e);
  },
  command: (line) => JSON.parse(app.game.command(line)),

  /** Puts a stored week away. `e` is the event of the core: the text, where it was, and what the stretch is called. */
  keep(e) {
    if (!app.playing || !e.d) return;
    if (app.saves.put(e.d, { quest: e.t ?? '', at: e.at || app.h.place || '', secs: app.secs, when: Date.now() })) return replay($('saved'), 'on');
    if (app.told) return;
    app.told = true;
    app.hud.cards.push('note', { t: 'This browser would not keep it', x: 'Private windows often refuse.' });
  },
  begin(slot) {
    app.wide();
    app.saves.use(slot);
    app.secs = 0;
    app.hints.forget();
    box.drop('hints');
    app.saves.dropPhoto();
    photo('you', null);
    app.start(() => app.command('new'));
  },
  resume(slot) {
    const s = app.saves.get(slot);
    if (!s) return;
    app.wide();
    app.saves.use(slot);
    app.secs = s.secs ?? 0;
    app.hints.forget(box.get('hints'));
    photo('you', app.saves.photo());
    app.start(() => app.command(`load ${s.text}`));
  },
  start(go) {
    ui.closeAll();
    app.busy = false;
    app.playing = true;
    hud.clear();
    ui.talk.clear();
    go();
    app.apply();
    curtain.to('gone');
    app.changed();
    if (handheld) stay(true);
    stepping();
  },
  leave() {
    if (app.h.m !== 'dead') app.store();
    ui.closeAll();
    app.title();
  },
  store() {
    const t = app.command('store');
    if (t) app.keep({ d: t, at: app.h.place, t: app.part?.x ? `${app.part.x}: ${app.part.t}` : app.h.day });
  },
  title() {
    app.playing = false;
    app.command('title 1');
    app.h = { m: 'title' };
    app.dress();
    app.hints.hush();
    hud.clear();
    ui.talk.draw(app.h);
    curtain.to('title');
    ui.show('title');
    stay(false);
  },
  /** Day or night? */
  dress() {
    const skin = app.h.m !== 'title' && app.h.real ? 'day' : 'night';
    if (skin === app.skin && app.dressed) return;
    app.skin = skin;
    app.dressed = true;
    document.body.classList.toggle('day', skin === 'day');
    document.body.classList.toggle('night', skin === 'night');
  },
  /** Tells the core everything it has to know about the settings. */
  apply() {
    for (const [k, say] of Object.entries(CORE)) app.command(`set ${say(settings[k])}`);
  },
  set(key, value) {
    settings[key] = value;
    box.set('settings', settings);
    if (CORE[key]) app.command(`set ${CORE[key](value)}`);
    if (['text', 'reach', 'hand', 'still'].includes(key)) letters();
    if (key === 'fps') $('fps').hidden = !value;
    if (key === 'adapt' && !value) pace.scale(1);
    if (key === 'sprint' || key === 'block') loose();
    if (['master', 'music', 'effects', 'voices'].includes(key)) {
      app.sound.volumes();
      if (key === 'voices') app.sound.voice?.say?.('Kind regards, Dominic.', { who: 'dom' });
      else if (key !== 'music') app.sound.play('stamp', 0.6);
    }
    if (key === 'quality') app.repaint();
  },
  keepKeys: () => box.set('keys', ownKeys()),
  full(on) {
    if (!on) return void document.exitFullscreen?.().catch(() => {});
    // With the whole screen, Esc belongs to the game, where the browser lets it, and a phone lies on its side.
    document.documentElement
      .requestFullscreen?.({ navigationUI: 'hide' })
      ?.then(() => (handheld ? screen.orientation?.lock?.('landscape') : navigator.keyboard?.lock?.(['Escape'])))
      .catch(() => {});
  },
  /** On a phone every line of the picture counts, so it plays without the browser around it, where that can be. */
  wide() {
    if (handheld && touched() && /Android/i.test(navigator.userAgent) && document.fullscreenEnabled && !document.fullscreenElement) app.full(true);
  },
  /** Another picture quality: what the graphics card holds is made anew, and the game goes on where it was. */
  async repaint() {
    if (app.resting) return;
    app.resting = app.busy = true;
    if (app.playing) app.store();
    let q;
    do {
      q = settings.quality;
      if (!(await raise(app.game))) return;
    } while (q !== settings.quality);
    app.resting = app.busy = false;
  },
  /** A window has opened or closed. */
  changed() {
    // Whatever the game has opened itself, it knows how to live with. Only the player's own windows stop it.
    const stop = app.playing && ui.stack.some((s) => !s.game && !s.live);
    app.command(`pause ${stop ? 1 : 0}`);
    app.paused = stop;
    release();
    lock(app.playing && !ui.top);
  },
};
const curtain = new Curtain();
app.curtain = curtain;
inkwell();
app.dress();
const hud = (app.hud = new Hud(app));
const ui = (app.ui = new Ui(app));
app.hints = new Hints(app);
app.on('part', (e) => (app.part = e));

// ------------------------------------------------------------ Keys

const WAYS = { forward: [0, 1], back: [0, -1], left: [-1, 0], right: [1, 0] };
let index = {};
/** Keys and mouse buttons that are down. */
const down = new Set();
let slow = false;
/** Buttons that stay down by themselves, for whoever likes it that way. */
const grip = { guard: false, run: false, since: 0 };
let struck = 0;

const button = (name, on) => index[name] !== undefined && app.game?.button(index[name], on);
const moving = () => stick || !!touch.push || [...down].some((c) => WAYS[doing(c)]);
function walk() {
  let x = 0;
  let y = 0;
  for (const c of down) {
    const w = WAYS[doing(c)];
    if (w) {
      x += w[0];
      y += w[1];
    }
  }
  app.game?.walk(clamp(x, -1, 1), clamp(y, -1, 1));
}
function loose() {
  if (grip.guard) button('guard', false);
  if (grip.run) button('dodge', false);
  grip.guard = grip.run = false;
}
function release(gone) {
  down.clear();
  touch.drop(gone);
  grip.guard = grip.run = false;
  app.game?.release();
  if (slow) button('walk', true);
}
/** Is anybody out there listening to keys right now? */
const hands = () => app.playing && !ui.open && !app.busy;
/** Can one walk about? */
const free = () => app.h.m === 'play' || app.h.m === 'walk';

/** An action begins, whatever was pressed for it. */
function begin(id) {
  app.hints.press(id);
  if (id === 'attack') struck = performance.now();
  if (id === 'guard' && settings.block) {
    grip.guard = !grip.guard;
    return button('guard', grip.guard);
  }
  if (id !== 'guard' && id !== 'use') loose();
  if (id === 'dodge') grip.since = performance.now();
  button(id, true);
}
function end(id) {
  if (id === 'attack' && performance.now() - struck > 350) app.hints.heavy++;
  if (id === 'guard' && settings.block) return;
  if (id === 'dodge' && settings.sprint && moving() && performance.now() - grip.since > 220) grip.run = true;
  else button(id, false);
}
/** One of the windows that the player may open. */
function page(id) {
  if (id === 'pause') return pause();
  if (!free()) return;
  app.hints.press(id);
  if (!ui.show(id)) app.sound.play('deny', 0.6);
}
/** A key or a mouse button went down. */
function press(code, repeat) {
  const id = doing(code);
  if (!id) return;
  const { m } = app.h;
  if (WAYS[id]) {
    down.add(code);
    return walk();
  }
  if (repeat) return;
  if (id === 'pause') return esc.spent(600) ? undefined : pause();
  if (m === 'dead') return ['use', 'jump', 'attack'].includes(id) ? app.command('dead go') : id === 'addie' ? app.command('dead help') : undefined;
  if (m === 'talk') return;
  if (['phone', 'book', 'map'].includes(id)) return page(id);
  if (id === 'walk') return free() ? button('walk', (slow = !slow)) : undefined;
  down.add(code);
  begin(id);
}
function lift(code) {
  if (!down.delete(code)) return;
  const id = doing(code);
  if (WAYS[id]) walk();
  // Two keys may stand for the same thing.
  else if (![...down].some((c) => doing(c) === id)) end(id);
}

/**
 * Esc closes a window, and that is all it does. The same press must not count twice: browsers also let go of the
 * mouse with it.
 */
const esc = {
  at: -1e9,
  held: false,
  /** The mouse is wanted back as soon as the key is up. */
  then: false,
  up() {
    this.held = false;
    if (this.then && hands()) lock(true);
    this.then = false;
  },
  /** Whether it has closed something just now. */
  spent: (ms) => performance.now() - esc.at < ms,
};
addEventListener('keydown', (e) => {
  app.sound.wake();
  // The keyboard a phone draws for typing is no reason to put the buttons away.
  if (e.isTrusted && !(touched() && (!e.code || /^(INPUT|TEXTAREA)$/.test(e.target.tagName)))) using(null);
  if (app.busy || !app.game) return;
  if (e.code === 'Escape') esc.held = true;
  if (ui.open) {
    ui.key(e);
    if (e.code === 'Escape' && !ui.open) esc.at = performance.now();
    return;
  }
  if (!app.playing || e.ctrlKey || e.metaKey || e.altKey) return;
  if (!/^F\d+$/.test(e.code)) e.preventDefault();
  if (!$('again').hidden) return again(false);
  const { m } = app.h;
  if (m === 'talk' && ui.talk.key(e)) return;
  if (m === 'scene' && !e.repeat && (['Space', 'Enter', 'NumpadEnter'].includes(e.code) || ['jump', 'use'].includes(doing(e.code)))) return app.command('skip');
  press(e.code, e.repeat);
});
addEventListener('keyup', (e) => {
  if (e.code === 'Escape') esc.up();
  lift(e.code);
});
function pause() {
  if (app.h.m === 'dead' || ui.open) return;
  ui.show('pause');
}

// ------------------------------------------------------------ Mouse

const view = $('view');
let locked = false;
let refused = 0;
let mine = false;
/** When the player let go of the mouse with Esc. Chrome then says no for a second and a quarter. */
let left = -1e9;
let soon = 0;
/** Some browsers answer with an event instead of a promise. */
let unanswered = null;

/** Asks for the mouse or gives it back. */
function lock(on) {
  again(false, true);
  if (!on) {
    document.body.classList.remove('play');
    if (document.pointerLockElement) {
      mine = true;
      document.exitPointerLock();
    }
    return;
  }
  document.body.classList.add('play');
  if (esc.held) {
    esc.then = true;
    return;
  }
  // Whoever plays with a gamepad or with fingers needs no mouse, and the browser would want a click first.
  if (document.pointerLockElement || refused > 2 || padded() || touched()) return;
  clearTimeout(soon);
  soon = 0;
  const failed = (e) => {
    if (!hands() || document.pointerLockElement) return;
    // Too early after Esc: ask again in a moment. The click that closed the menu still counts then.
    const rest = left + 1350 - performance.now();
    if (rest > 0 && (e?.name !== 'NotAllowedError' || navigator.userActivation?.isActive)) {
      soon = setTimeout(() => {
        soon = 0;
        if (hands()) lock(true);
      }, rest);
      return;
    }
    // Without a click there is no mouse: ask for one. Anything else is a no for good.
    refused = e?.name === 'NotAllowedError' ? refused + (rest > 0 ? 0 : 1) : 3;
    if (refused > 2) console.info('The mouse cannot be held here, so it steers by moving:', e?.message);
    else again(true);
  };
  try {
    const p = view.requestPointerLock({ unadjustedMovement: true });
    unanswered = p ? null : failed;
    p?.catch((e) => {
      if (e.name !== 'NotSupportedError') return failed(e);
      view.requestPointerLock()?.catch?.(failed);
    });
  } catch (e) {
    failed(e);
  }
}
document.addEventListener('pointerlockerror', () => {
  unanswered?.({ name: 'NotAllowedError' });
  unanswered = null;
});
document.addEventListener('pointerlockchange', () => {
  unanswered = null;
  locked = document.pointerLockElement === view;
  if (locked) {
    refused = 0;
    again(false, true);
    if (!hands()) lock(false);
  } else if (!mine) {
    left = performance.now();
    if (app.playing && !ui.open) {
      if (esc.spent(1500)) lock(true);
      else pause();
    }
  }
  mine = false;
});
/** "Click to go on", for when the browser insists. */
function again(on, quiet) {
  const el = $('again');
  if (!el || el.hidden === !on) return;
  el.hidden = !on;
  if (quiet || !app.playing) return;
  app.command(`pause ${on ? 1 : 0}`);
  app.paused = on;
  if (!on) lock(true);
}

const turn = (x, y, k, flip) => app.game?.look(x * k, y * k * (flip ? -1 : 1));
/** After a touch, browsers play the mouse as well, for pages that know no better. */
const echoed = () => performance.now() - touch.last < 900;
addEventListener('mousemove', (e) => {
  if (!hands() || echoed()) return;
  if (app.h.m === 'talk') {
    if (locked) ui.talk.mouse(e.movementY);
    return;
  }
  // Some mice and some systems report a leap now and then.
  if (Math.abs(e.movementX) > 700 || Math.abs(e.movementY) > 700) return;
  if (locked || soon || refused > 2) {
    turn(e.movementX, e.movementY, 0.0022 * settings.sense, settings.invert);
    app.hints.looked += (Math.abs(e.movementX) + Math.abs(e.movementY)) * 0.0022;
  }
  app.edge = locked || refused < 3 ? 0 : e.clientX < 30 ? -1 : e.clientX > innerWidth - 30 ? 1 : 0;
});
addEventListener('mousedown', (e) => {
  app.sound.wake();
  if (echoed()) return;
  using(null);
  if (!hands() || e.target.closest?.('#talk, #again, #screens')) return;
  e.preventDefault();
  if (!document.pointerLockElement && refused < 3) return lock(true);
  if (app.h.m === 'talk') return e.button === 0 && ui.talk.next();
  if (app.h.m === 'scene') return app.command('skip');
  press(`Mouse${e.button}`);
});
addEventListener('mouseup', (e) => lift(`Mouse${e.button}`));
addEventListener('contextmenu', (e) => e.preventDefault());
// Safari counts only the end of a touch as a wish to hear something.
for (const t of ['pointerdown', 'pointerup', 'touchend', 'click']) addEventListener(t, () => app.sound.wake(), true);
addEventListener(
  'wheel',
  (e) => {
    if (!hands()) return;
    if (app.h.m === 'talk') ui.talk.select(ui.talk.sel + Math.sign(e.deltaY));
    else app.game.zoom(Math.sign(e.deltaY) * Math.min(2, Math.abs(e.deltaY) / 100 || 1));
  },
  { passive: true }
);
addEventListener('blur', () => {
  esc.up();
  release(true);
});
document.addEventListener('visibilitychange', () => {
  app.sound.sleep(document.hidden);
  if (handheld && !document.hidden && app.playing) stay(true);
  if (document.hidden && app.playing && !ui.open && free()) pause();
});
addEventListener('pagehide', () => {
  if (app.playing && free() && !app.h.danger && !app.h.boss) app.store();
});

// ------------------------------------------------------------ Fingers

const touch = glass(app, {
  begin,
  end,
  page,
  walk: (x, y) => app.game?.walk(x, y),
  run: (on) => button('run', on),
  zoom: (by) => app.game?.zoom(by),
  drift: (x) => app.game?.look(x * 0.9, 0),
  turn(dx, dy) {
    const k = 0.0056 * settings.glass;
    turn(dx, dy * 0.8, k, settings.invert);
    app.hints.looked += (Math.abs(dx) + Math.abs(dy)) * k;
  },
});
/** What answers fingers by itself, like any page. Everything else is the game. */
const PAGE = '#screens, #talk, #skip, #again, #turn, .sorry';
const finger = (e) => e.pointerType === 'touch' || e.pointerType === 'pen';
addEventListener('pointerdown', (e) => {
  if (!finger(e)) return;
  touch.last = performance.now();
  using('touch');
  if (!app.game || !hands() || e.target.closest?.(PAGE)) return;
  if (free()) touch.down(e);
  else if (app.h.m === 'talk' && !ui.talk.picks) ui.talk.next();
  else if (app.h.m === 'dead') app.command(e.target.closest?.('.strip') ? 'dead help' : 'dead go');
});
addEventListener('pointermove', (e) => finger(e) && touch.move(e));
for (const t of ['pointerup', 'pointercancel'])
  addEventListener(t, (e) => {
    if (!finger(e)) return;
    touch.last = performance.now();
    touch.up(e);
  });
// No scrolling, no magnifying glass, no going back a page while somebody runs for their life.
for (const t of ['touchstart', 'touchmove']) document.addEventListener(t, (e) => e.cancelable && !e.target.closest?.(PAGE) && e.preventDefault(), { passive: false });
document.addEventListener('gesturestart', (e) => e.preventDefault());
// The mouse has skipped already when it went down.
$('skip').addEventListener('click', () => touched() && app.h.m === 'scene' && app.command('skip'));

/**
 * A thumb that comes in from the edge means "back" to a phone, and that would close the page in the middle
 * of a fight. So there is always one step to go back to: out of a window, or into the pause menu.
 */
function stepping() {
  try {
    if (handheld && history.state !== 'week') history.pushState('week', '');
  } catch {
    // Not in this frame.
  }
}
addEventListener('popstate', () => {
  if (!handheld || !app.playing || app.busy) return;
  if (ui.open) ui.back();
  else pause();
  stepping();
});

/** A phone that is held upright has no room for an avenue. Whoever cannot turn it plays that way all the same. */
let stands = false;
function upright() {
  const el = $('turn');
  const up = !stands && touched() && innerHeight > innerWidth && innerWidth < 560;
  if (!el || el.hidden === !up) return;
  el.hidden = !up;
  if (up && app.playing && !app.busy) pause();
}

// ------------------------------------------------------------ Gamepad

const PAD = { 0: 'jump', 1: 'dodge', 2: 'use', 3: 'draught', 5: 'call', 6: 'guard', 7: 'attack', 10: 'overtime', 11: 'lock', 13: 'addie' };
let stick = false;
/** A page that shows the game in a frame may forbid gamepads; then there is none. */
let barred = false;
function plugged() {
  if (barred) return undefined;
  try {
    return [...(navigator.getGamepads?.() ?? [])].find((g) => g?.connected && g.mapping === 'standard');
  } catch {
    barred = true;
    return undefined;
  }
}
/** Mouse and keys, a gamepad, or fingers? The labels and the layout follow whatever was used last. */
function using(by) {
  const was = touched();
  if (!device(by) || was === touched()) return;
  touch.drop();
  letters();
  upright();
  if (was) return;
  // There is no pointer on glass, and nothing to click first.
  app.edge = 0;
  if (document.pointerLockElement) {
    mine = true;
    document.exitPointerLock();
  }
  if (!$('again').hidden) again(false);
}
function pad(dt) {
  const p = plugged();
  if (!p) return;
  const menu = app.busy || !!ui.open;
  const { now, fresh, gone, used } = buttons(p, dt, menu || app.h.m === 'talk');
  if (used) using(p);
  if (fresh.length) app.sound.wake();
  if (menu) {
    const { top } = ui;
    const key = (code) => dispatchEvent(new KeyboardEvent('keydown', { code, key: code, cancelable: true }));
    for (const i of fresh) if (!top?.pad?.(i)) steer(i, top?.el, key);
    return scroll(p.axes[3], top?.el, dt);
  }
  if (!app.playing) return;
  if (fresh.length && !$('again').hidden) return again(false);
  if (!hands()) return;
  const { m } = app.h;
  if (m === 'talk') {
    for (const i of fresh) {
      if (i === 0 || i === 2) ui.talk.next();
      if (i === 12 || i === 13) ui.talk.select(ui.talk.sel + (i === 12 ? -1 : 1));
      if (i === 9) return pause();
    }
    return;
  }
  if (m === 'scene') {
    if (fresh.includes(0)) app.command('skip');
    return fresh.includes(9) ? pause() : undefined;
  }
  if (m === 'dead') {
    if (fresh.includes(0) || fresh.includes(2)) app.command('dead go');
    if (fresh.includes(13)) app.command('dead help');
    return;
  }
  for (const i of fresh) {
    if (i === 9) return pause();
    const id = { 8: 'map', 12: 'phone', 14: 'book' }[i];
    if (id) return void page(id);
    // The left shoulder turns the four buttons into the four arts.
    if (now.has(4) && i < 4) begin(`art${i + 1}`);
    else if (PAD[i]) begin(PAD[i]);
  }
  for (const i of gone) {
    if (i < 4) button(`art${i + 1}`, false);
    if (PAD[i]) end(PAD[i]);
  }
  const dead = (v) => (Math.abs(v) < 0.14 ? 0 : ((Math.abs(v) - 0.14) / 0.86) * Math.sign(v));
  const [x, y, u, v] = p.axes.map(dead);
  if (x || y || stick) app.game.walk(x, -y);
  stick = !!(x || y);
  const curve = (a) => a * Math.abs(a) ** 0.7;
  if (u || v) {
    turn(curve(u) * 3.4 * dt, curve(v) * 2.4 * dt, settings.stick, settings.flip);
    app.hints.looked += (Math.abs(u) + Math.abs(v)) * dt;
  }
}

// ------------------------------------------------------------ Size and speed

/** Draws fewer pixels when it gets slow, and more again when there is room. */
const pace = {
  now: 1,
  /** A phone begins with what any of them can fill, and takes more as soon as it can. */
  begin() {
    if (handheld && settings.adapt) this.now = clamp(Math.round(40 * Math.sqrt(9e5 / (view.width * view.height))) / 40, 0.5, 1);
  },
  sum: 0,
  n: 0,
  t: 0,
  calm: 0,
  need: 6,
  told: false,
  /** How many sixtieths of a second a picture may take. */
  beat: 1,
  scale(s) {
    s = clamp(Math.round(s * 40) / 40, 0.5, 1);
    if (s === this.now) return;
    this.now = s;
    app.game?.scale(s);
  },
  step(real) {
    if (real > 0.25) return;
    this.sum += real;
    this.n++;
    if (this.sum < 0.8) return;
    const ms = (1000 * this.sum) / this.n;
    this.sum = this.n = 0;
    if (settings.fps) $('fps').textContent = `${Math.round(1000 / ms)} fps, ${ms.toFixed(1)} ms${this.now < 1 ? `, ${Math.round(this.now * 100)} %` : ''}`;
    if (!settings.adapt || app.freeze) return;
    if (handheld) {
      // Phones that save their battery show every second picture, and then fewer pixels bring nothing.
      if (ms < 24) this.beat = 1;
      else if (this.now <= 0.5 && ms < 35.5) this.beat = 2;
    }
    if (ms > 19.5 * this.beat) {
      if (this.calm < 4 && this.rose) this.need = Math.min(60, this.need * 2);
      this.rose = false;
      this.calm = 0;
      if (this.now <= 0.5 && ms > 30 && !this.told && app.playing) {
        this.told = true;
        hud.cards.push('note', { t: `This is hard work for this ${handheld ? 'device' : 'computer'}`, x: settings.quality ? 'The settings have a lighter picture.' : 'Closing other windows may help.' });
      }
      this.scale(this.now * clamp(Math.sqrt((17 * this.beat) / ms), 0.75, 0.95));
    } else if (ms < 17.4 * this.beat && this.now < 1) {
      this.calm += 0.8;
      if (this.calm > this.need) {
        this.calm = 0;
        this.rose = true;
        this.scale(this.now + 0.05);
      }
    } else this.calm += 0.8;
  },
};
/** The size of everything written, and which hand holds the phone. */
function letters() {
  const root = document.documentElement;
  root.style.setProperty('--text', TEXT[settings.text] ?? 1);
  root.style.setProperty('--reach', settings.reach);
  root.classList.toggle('lefty', !!settings.hand);
  root.classList.toggle('still', !!settings.still);
  settle(!!settings.still);
  hud.resize();
}
function size() {
  const r = Math.min(devicePixelRatio || 1, 2);
  // Beyond this nobody sees a difference, but the graphics card does.
  const k = Math.min(r, Math.sqrt(8.4e6 / (innerWidth * innerHeight)));
  const w = Math.max(320, Math.round(innerWidth * k));
  const h = Math.max(200, Math.round(innerHeight * k));
  if (view.width !== w || view.height !== h) {
    view.width = w;
    view.height = h;
    if (!app.resting) app.game?.resize(w, h);
  }
  hud.resize();
  curtain.resize();
  upright();
}
let sizing = 0;
addEventListener('resize', () => {
  cancelAnimationFrame(sizing);
  sizing = requestAnimationFrame(size);
});
// Some phones tell their new size only a moment after they were turned.
screen.orientation?.addEventListener?.('change', () => setTimeout(size, 350));

// ------------------------------------------------------------ The loop

/** The visitor's camera has gone off. What it saw stays on the badge, on doors, and on the shelf of saved weeks. */
function shutter() {
  try {
    const pic = document.createElement('canvas');
    [pic.width, pic.height] = [240, 264];
    const high = view.height * 0.86;
    const wide = (high * pic.width) / pic.height;
    pic.getContext('2d').drawImage(view, (view.width - wide) / 2, view.height * 0.06, wide, high, 0, 0, pic.width, pic.height);
    const url = pic.toDataURL('image/jpeg', 0.82);
    app.saves.keepPhoto(url);
    photo('you', url);
  } catch (e) {
    console.warn('The photo did not come out:', e.message);
  }
}
function happen(e) {
  if (e.e === 'sfx') return app.sound.event(e);
  if (e.e === 'save') return app.keep(e);
  if (e.e === 'shutter') shutter();
  app.tell(e);
}

/** One picture. `dt` in seconds. */
function tick(dt) {
  const { game } = app;
  pad(dt);
  if (app.edge && hands()) game.look(app.edge * 2 * dt, 0);
  if (!app.freeze) {
    game.update(dt);
    game.draw(dt);
    // Right after the engine has drawn, its picture can still be copied.
    ui.top?.look?.(view);
    hud.loud.look(view);
    app.h = JSON.parse(game.hud(innerWidth, innerHeight));
    app.dress();
    for (const e of JSON.parse(game.events())) happen(e);
  }
  const { h, hints } = app;
  if (app.playing) ui.follow(h);
  if (app.playing && !app.paused && !app.freeze) app.secs += dt;
  if (grip.run && !moving()) loose();
  if (hands() && free() && moving()) hints.walked += dt;
  if (settings.rumble && (padded() || touched())) rumble(padded() && plugged(), app.paused ? 0 : (h.sh ?? 0));
  const quiet = !!ui.open && !ui.top.bare;
  hud.draw(h, dt, quiet);
  touch.draw(h, hands() && free() && !h.close && !h.ink && !h.hush, dt);
  if (app.playing) hints.step(h, dt, (quiet && !ui.top?.game) || !$('again').hidden || h.hush);
  ui.talk.draw(h);
  ui.step(dt, h);
  app.sound.frame(h, dt, { paused: app.paused, still: app.freeze });
}

let last = 0;
let broken = 0;
function loop(now) {
  requestAnimationFrame(loop);
  // Some phones could show a hundred and twenty pictures a second. They would only get hot.
  if (handheld && now - last < 10.5) return;
  const real = (now - last) / 1000;
  last = now;
  if (app.resting) return;
  try {
    if (app.game.lost()) return sorry('The graphics card let go of the game', 'This can happen after a long sleep, or when a driver was updated. The week is saved.', true);
    tick(clamp(real, 0, 0.1));
    broken = 0;
  } catch (e) {
    if (!broken++) console.error(e);
    if (broken > 20) return sorry('Something broke', `The week is saved. The browser said: <code>${attr(e.message ?? e)}</code>`, true);
  }
  pace.step(real);
}

/** Even that comes on paper. */
function sorry(title, text, reload) {
  if (sorry.done) return;
  sorry.done = true;
  document.exitPointerLock?.();
  document.body.append(make('sorry', `<div class="in white"><h1>${title}</h1><p>${text}</p>${reload ? '<p><button class="btn" onclick="location.reload()">Load it again</button></p>' : ''}</div>`));
}

// ------------------------------------------------------------ Loading

const VERBS = ['Reading the small print', 'Lighting lamps', 'Folding paper', 'Sharpening pencils', 'Shelving oaths', 'Winding the wall clock', 'Pressing seals', 'Filling the printer', 'Feeding the cat', 'Hanging the sky', 'Counting folds'];

/** Loads the game behind the curtain, or gives the one that is running a new picture. False if it did not work. */
async function raise(game) {
  const was = curtain.state;
  if (was !== 'shut') {
    curtain.go(0);
    curtain.to('shut');
    await new Promise((go) => setTimeout(go, 500));
  }
  let k = Math.floor(Math.random() * VERBS.length);
  curtain.say(VERBS[k]);
  const words = setInterval(() => curtain.say(VERBS[++k % VERBS.length]), 1100);
  try {
    const made = await boot(view, settings.quality, pace.now, (f) => curtain.go(f), game);
    app.game = made.game;
    app.looks ??= new Looks(app, made);
    index = Object.fromEntries(made.buttons.map((b, i) => [b, i]));
    await ui.ready;
    // By now every window has brought its own sheet, and some of them move.
    settle(!!settings.still);
  } catch (e) {
    console.error(e);
    if (e instanceof NoWebGPU) sorry('This world needs WebGPU', handheld ? 'Breach draws with WebGPU. On an iPhone or iPad that takes iOS 26 or iPadOS 26, on Android a current Chrome and, for most devices, Android 12 or later.' : 'Breach draws with WebGPU. Current versions of Chrome and Edge have it, and so do Firefox on Windows and Safari 26. If yours is one of those, its graphics acceleration may be switched off in the settings.');
    else sorry('The other world did not answer', `Something went wrong while loading: <code>${attr(e.message ?? e)}</code>`, true);
    return false;
  } finally {
    clearInterval(words);
  }
  // The window may have changed its size meanwhile.
  app.game.resize(view.width, view.height);
  app.game.scale(pace.now);
  if (app.playing) app.apply();
  if (was !== 'shut') curtain.to(was);
  return true;
}

(async () => {
  document.body.insertAdjacentHTML('beforeend', '<div id="again" hidden><span>Click to go on</span></div><div id="turn" hidden></div><div id="fps" hidden></div>');
  $('again').onclick = () => again(false);
  const turns = !!(document.fullscreenEnabled && screen.orientation?.lock);
  $('turn').innerHTML = `${icon('turn')}<p>Turn your phone on its side<small>${turns ? 'Or tap here, and it turns by itself.' : 'Or tap here to play upright.'}</small></p>`;
  $('turn').onclick = () => {
    const as = () => {
      stands = true;
      upright();
    };
    if (!turns) return as();
    app.full(true);
    // A phone that will not turn is played as it stands.
    setTimeout(() => innerHeight > innerWidth && as(), 1500);
  };
  eye();
  onNames(() => upright());
  // Phones and tablets begin with fingers, everything else at the first touch.
  if (handheld) using('touch');
  $('fps').hidden = !settings.fps;
  letters();
  size();
  pace.begin();
  if (!(await raise())) return;
  app.sound.prepare();
  app.busy = false;
  app.apply();
  app.title();
  app.game.update(0.016);
  app.game.draw(0.016);
  last = performance.now();
  requestAnimationFrame(loop);
  document.documentElement.classList.add('ready');
})();

// For tests: the parts, and time by hand.
window.breach = {
  app, ui, hud, pace,
  step(sec, dt = 1 / 60) {
    for (let t = 0; t < sec; t += dt) tick(dt);
  },
};
