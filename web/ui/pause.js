// Pause: where one is, what was said, the settings, the keys, the hints. By day it is a folder with tabs along its
// upper edge, by night a slab with a list to the left of the crack. The pages in it are the same.
import { slab } from '../crack.js';
import { ACTIONS, barred, bind, cap, handheld, keyed, keysOf, padded, relabel, touched, useKeys } from '../keys.js';
import { DEFAULTS, OPTIONS, rows, says } from '../options.js';
import { gamepad } from '../pad.js';
import { hand } from '../hand.js';
import { sticky } from '../paper.js';
import { attr, esc, feet, make, shut } from '../parts.js';
import { face } from '../faces.js';
import { ago, lasted } from '../saves.js';
import { lesson } from '../touch.js';

/** The three ways to play. */
const WAYS = [['keys', 'Keyboard and mouse'], ['pad', 'Gamepad'], ['glass', 'Fingers']];
const PARTS = { rest: ['A break', 'The world waits'], settings: ['Settings', 'Settings'], controls: ['Controls', 'Controls'], hints: ['Hints', 'Hints'] };

export default (ui) => board(ui, 'rest');

/** `alone`: opened from the title, where there is nothing to pause. */
export function board(ui, part, alone = false) {
  const { app } = ui;
  const day = app.skin === 'day';
  const el = make(`board ${alone ? 'alone' : ''}`, `<div class="body">${document.body.classList.contains('low') ? slab(14, 19.5, 16, { twigs: 4 }) : slab(14, 27, 22, { twigs: 4 })}<nav class="tabs"></nav><div class="leaf"><header><h2></h2>${shut}</header><div class="page scroll"></div><footer></footer></div><nav class="exits"></nav></div>`);
  const $ = (s) => el.querySelector(s);
  const [nav, title, page, foot, exits] = [$('.tabs'), $('h2'), $('.page'), $('footer'), $('.exits')];
  let tab = Object.keys(OPTIONS)[0];
  let way = touched() ? 'glass' : padded() ? 'pad' : 'keys';
  let listen = null;

  // ---------------------------------------------------------- The pages

  /** By day one is a badge on a lanyard, by night a face and a level. */
  const me = () => {
    const { h } = app;
    const when = `${esc(h.day ?? '')}${h.time ? `, ${esc(h.time)}` : ''}`;
    if (day) return `<div class="me card"><i class="slot"></i>${face('you', h.name ?? '')}<div><small>Breach Notices</small><h3>${esc(h.name ?? '')}</h3><p>${when}</p></div><i class="bars"></i></div>`;
    return `<div class="me">${face('you', h.name ?? '')}<div><h3>${esc(h.name ?? '')}</h3><p>${h.lvl ? `Level ${h.lvl}. ` : ''}${when}</p></div></div>`;
  };
  const rest = () => {
    const { h } = app;
    const s = app.saves.get(app.saves.slot);
    const lines = ui.talk.lines.slice(-5);
    const task = h.goal ? keyed(h.goal.t).replaceAll('*', '') : '';
    return `<div class="rest"><div class="left">${me()}
      ${day && task ? sticky('you', hand(task), 'jot').outerHTML : ''}
      <dl><dt>Where</dt><dd>${esc(h.place ?? '')}</dd>${!day && task ? `<dt>To do</dt><dd>${esc(task)}</dd>` : ''}<dt>Played</dt><dd>${lasted(app.secs)}</dd><dt>Kept</dt><dd>${s?.when ? esc(ago(s.when)) : 'not yet'}</dd></dl></div>
      <div class="lately"><h4>Said lately</h4>${lines.length ? lines.map((l) => `<div class="line">${face(l.who, l.name)}<p>${l.name ? `<b>${esc(l.name)}</b>` : ''}${esc(l.text)}</p></div>`).join('') : '<p>Nobody has said anything yet.</p>'}</div></div>`;
  };
  /** What a setting does. The screen cannot always be filled. */
  const what = (o) => (o.key === 'full' && !document.fullscreenEnabled ? (handheld ? 'This browser has no such mode. From the home screen, the game has the whole screen to itself.' : 'This page may not fill the screen. F11 may help.') : says(o, app.settings[o.key]));
  const row = (o) => {
    const v = o.key === 'full' ? +!!document.fullscreenElement : app.settings[o.key];
    const off = o.key === 'full' && !document.fullscreenEnabled;
    const how = o.choices
      ? `<div class="pick">${o.choices.map((n, i) => `<button tabindex="-1" data-v="${i}" class="${+v === i ? 'sel' : ''}" ${off ? 'disabled' : ''}><i></i>${n}</button>`).join('')}</div>`
      : `<div class="slide"><input type="range" tabindex="-1" min="${o.min}" max="${o.max}" step="${o.step}" value="${v}" style="--p:${(v - o.min) / (o.max - o.min)}" aria-label="${attr(o.name)}"><output>${o.show(v)}</output></div>`;
    return `<div class="set" tabindex="0" role="group" aria-label="${attr(o.name)}" data-key="${o.key}"><span class="what">${o.name}<small>${what(o)}</small></span>${how}</div>`;
  };
  const settings = () => `<div class="sub">${Object.keys(OPTIONS).map((k) => `<button tabindex="-1" data-tab="${k}" class="${k === tab ? 'sel' : ''}">${k}</button>`).join('')}</div><div class="rows">${rows(tab).map(row).join('')}</div><button class="btn small" data-reset>As it was meant</button>`;
  const controls = () => {
    const tabs = `<div class="sub">${WAYS.map(([k, n]) => `<button tabindex="-1" data-way="${k}" class="${k === way ? 'sel' : ''}">${n}</button>`).join('')}</div>`;
    if (way === 'pad') return tabs + gamepad();
    if (way === 'glass') return tabs + lesson();
    const groups = [...new Set(ACTIONS.map((a) => a.group))];
    const line = (a) => {
      const two = keysOf(a.id);
      return `<div class="bind"><span>${a.name}</span>${[0, 1].map((i) => (a.id === 'pause' && i === 0 ? `<b>${cap('Escape')}</b>` : `<button data-bind="${a.id} ${i}" aria-label="${attr(a.name)}, ${i ? 'second' : 'first'} key">${two[i] ? cap(two[i]) : '<i>+</i>'}</button>`)).join('')}</div>`;
    };
    return `${tabs}<div class="binds">${groups.map((g) => `<div><h4>${g}</h4>${ACTIONS.filter((a) => a.group === g).map(line).join('')}</div>`).join('')}</div><p class="word"></p><button class="btn small" data-reset>As it was meant</button>`;
  };

  const explain = (r) => {
    const o = r && OPTIONS[tab].find((x) => x.key === r.dataset.key);
    const t = part === 'settings' && o ? what(o) : part === 'controls' && way === 'keys' ? 'Choose a place, then press a key. Backspace leaves it empty.' : part === 'rest' ? 'It keeps itself: after every step of the week, and when you leave.' : '';
    foot.innerHTML = `<span>${t}</span>${feet(...(part === 'settings' || part === 'controls' ? [['Q', 'LB', ''], ['E', 'RB', 'Page']] : []), ['Enter', 'A', 'Choose'], ['Esc', 'B', alone ? 'Back' : 'Go on'])}`;
  };
  const draw = () => {
    el.dataset.part = part;
    title.textContent = PARTS[part][day ? 0 : 1];
    const all = Object.keys(PARTS).filter((k) => !alone || k !== 'rest');
    nav.innerHTML = all.map((k) => `<button data-part="${k}" class="${k === part ? 'sel' : ''}">${PARTS[k][day ? 0 : 1]}</button>`).join('');
    if (!day && !alone) nav.querySelector('[data-part="rest"]').textContent = 'Now';
    exits.innerHTML = alone ? '<button data-go="back">Back</button>' : `<button data-go="back">${day ? 'Back to work' : 'Go on'}</button><button data-go="leave">Keep and leave</button>`;
    page.innerHTML = part === 'settings' ? settings() : part === 'controls' ? controls() : part === 'hints' ? `<div class="tips">${app.hints.list()}</div>` : rest();
    page.querySelector('.sub .sel')?.scrollIntoView({ block: 'nearest', inline: 'center' });
    explain(null);
  };
  draw();

  // ---------------------------------------------------------- What one can do in them

  const change = (r, v) => {
    const o = OPTIONS[tab].find((x) => x.key === r.dataset.key);
    if (o.choices) {
      const n = o.choices.length;
      v = ((v % n) + n) % n;
      if (o.key === 'full') app.full(!!v);
      else app.set(o.key, v);
      r.querySelectorAll('[data-v]').forEach((b) => b.classList.toggle('sel', +b.dataset.v === v));
    } else {
      v = Math.min(o.max, Math.max(o.min, Math.round(v / o.step) * o.step));
      v = +v.toFixed(3);
      if (v === app.settings[o.key]) return;
      app.set(o.key, v);
      const i = r.querySelector('input');
      i.value = v;
      i.style.setProperty('--p', (v - o.min) / (o.max - o.min));
      r.querySelector('output').textContent = o.show(v);
    }
    r.querySelector('small').textContent = what(o);
    explain(r);
  };
  const flip = (step) => {
    app.sound.play('paper', 0.4);
    const all = part === 'settings' ? Object.keys(OPTIONS) : WAYS.map(([k]) => k);
    const at = (all.indexOf(part === 'settings' ? tab : way) + step + all.length) % all.length;
    if (part === 'settings') tab = all[at];
    else way = all[at];
    draw();
    page.scrollTop = 0;
    ui.first(page);
  };
  /** Waits for the next key and makes it this one. */
  const ask = (b) => {
    const [id, slot] = b.dataset.bind.split(' ');
    listen = (codeOf, e) => {
      e?.preventDefault();
      e?.stopImmediatePropagation();
      if (codeOf !== 'Escape' && codeOf !== 'Backspace' && barred(codeOf)) return void (el.querySelector('.word').textContent = 'The browser keeps that key for itself. Another one, please.');
      removeEventListener('keydown', onKey, true);
      removeEventListener('mousedown', onMouse, true);
      setTimeout(() => (listen = null), 60);
      let other = null;
      if (codeOf !== 'Escape') other = bind(id, +slot, codeOf === 'Backspace' ? null : codeOf);
      app.keepKeys();
      draw();
      el.querySelector(`[data-bind="${id} ${slot}"]`)?.focus();
      el.querySelector('.word').textContent = other ? `That key was \u201c${other.name}\u201d. The two have changed places.` : '';
      app.sound.play(codeOf === 'Escape' ? 'next' : 'pick');
    };
    const onKey = (e) => listen?.(e.code, e);
    // A finger that taps somewhere is no mouse button.
    const onMouse = (e) => listen?.(touched() ? 'Escape' : `Mouse${e.button}`, e);
    b.classList.add('listen');
    b.innerHTML = '<i>any key</i>';
    setTimeout(() => {
      addEventListener('keydown', onKey, true);
      addEventListener('mousedown', onMouse, true);
    }, 0);
  };
  const turn = (to) => {
    part = to;
    draw();
    page.scrollTop = 0;
    if (part === 'settings' || part === 'controls') ui.first(page);
    else if (!touched()) nav.querySelector('.sel')?.focus();
  };

  el.addEventListener('click', (e) => {
    if (listen) return;
    const b = e.target.closest('button');
    if (!b) return;
    const d = b.dataset;
    if (d.v !== undefined) {
      app.sound.play('pick', 0.6);
      b.closest('.set').focus({ preventScroll: true });
      return change(b.closest('.set'), +d.v);
    }
    app.sound.play('pick', 0.6);
    if (d.go === 'back') ui.close();
    else if (d.go === 'leave') app.leave();
    else if (d.part) turn(d.part);
    else if (d.tab || d.way) {
      if (d.tab) tab = d.tab;
      else way = d.way;
      draw();
      ui.first(page);
    } else if (d.bind) ask(b);
    else if ('reset' in d) {
      if (part === 'settings') for (const o of OPTIONS[tab]) o.key in DEFAULTS && app.set(o.key, DEFAULTS[o.key]);
      else {
        useKeys(null);
        relabel();
        app.keepKeys();
      }
      draw();
      el.querySelector('[data-reset]')?.focus();
    }
  });
  el.addEventListener('input', (e) => e.target.type === 'range' && change(e.target.closest('.set'), +e.target.value));
  el.addEventListener('focusin', (e) => part === 'settings' && explain(e.target.closest('.set')));
  const full = () => part === 'settings' && tab === 'Picture' && draw();
  document.addEventListener('fullscreenchange', full);
  return {
    el,
    focus: () => (alone ? ui.first(page) : exits.firstElementChild.focus()),
    close: () => document.removeEventListener('fullscreenchange', full),
    key: (e) => {
      if (listen) return true;
      const r = document.activeElement?.closest?.('.set');
      const step = { ArrowRight: 1, ArrowLeft: -1 }[e.code];
      if (r && (step || ['Enter', 'Space', 'NumpadEnter'].includes(e.code))) {
        e.preventDefault();
        const o = OPTIONS[tab].find((x) => x.key === r.dataset.key);
        const now = o.key === 'full' ? +!!document.fullscreenElement : +app.settings[o.key];
        if (o.choices) {
          app.sound.play('pick', 0.5);
          change(r, now + (step ?? 1));
        } else if (step) change(r, now + step * o.step);
        return true;
      }
      const way2 = { KeyQ: -1, KeyE: 1 }[e.code];
      if (way2 && (part === 'settings' || part === 'controls')) {
        flip(way2);
        return true;
      }
      return false;
    },
  };
}
