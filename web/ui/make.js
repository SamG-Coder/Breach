// The antechamber: a black room, white sheets, and whoever one is about to be. The terms of service have stopped at section 41.3; these
// are the five sheets that come after it. What somebody does comes before what they look like, because whoever knows that draws
// a better face: discipline, origin, looks, handle, and a receipt for all of it.
//
// The middle of the picture belongs to the figure. On its left stands what there is to choose from, on its right hangs the sheet one
// reads, flat; the others lean about in the room and belong to the engine. Between two steps one passes behind the next sheet: for
// 0.4 s one sees oneself through the paper, with the writing the wrong way round, and then it comes round (`make sheet n`).
//
// In a hurry it takes four presses, all of them on the same key or on the same spot: a trade, an origin, keep the scan, sign. For
// everybody else the clock has stopped. How one talks to the core, and the pictures on the tiles: make/mirror.js.
import { icon } from '../icons.js';
import { touched } from '../keys.js';
import { word } from '../letters.js';
import { signature, stamp } from '../paper.js';
import { again, attr, calm, esc, lean, make, stops, upper } from '../parts.js';
import { dials } from './make/dial.js';
import { handles } from './make/handles.js';
import { Mirror, handle, marked, options, pictures, sheetlet, sit, stage } from './make/mirror.js';
import { sign } from './make/signs.js';

const SHEETS = ['Discipline', 'Origin', 'Looks', 'Handle', 'Receipt'];
const [TRADE, HOME, LOOKS, NAME, RECEIPT] = [0, 1, 2, 3, 4];
const PAPER = '#ece9e2';
/** What a few strangers look like, on the door that leads to them. */
const STRANGERS = [
  { 'hair.cut': 'Long waves', 'hair.tint': ['', '#eaf1ff', '#8f9fc4'], face: 'Regal', skin: ['', '#74492f', '#3d2213'], horns: 'Swept back' },
  { 'hair.cut': 'Spikes', 'hair.tint': ['', '#df2f45', '#6c0f24'], face: 'Wild', skin: ['', '#f6d2ac', '#c58a5d'], 'wear.neck': 'Goggles' },
  { 'hair.cut': 'Afro', 'hair.tint': ['', '#ffa13a', '#c2410f'], face: 'Dauntless', skin: ['', '#a0703e', '#613a1b'], mark: 'Two stripes', 'mark.tint': ['', '#f6f2ea', '#d8d2c8'] },
  { 'hair.cut': 'Swept back', 'hair.tint': ['', '#9da1ab', '#50535c'], face: 'Ancient', skin: ['', '#d3e2f3', '#8295bf'], beard: 'Long', ears: 'Pointed' },
  { 'hair.cut': 'Headscarf', face: 'Composed', skin: ['', '#ce985f', '#925829'], 'dye.c': ['', '#2c7a80', '#1a4c54'], 'wear.eyes': 'Round glasses' },
  { 'hair.cut': 'Two puffs', 'hair.tint': ['', '#363845', '#14151c'], face: 'Merry', skin: ['', '#5f413a', '#301c1b'], 'wear.ears': 'Rings' },
  { 'hair.cut': 'Curtains', 'hair.tint': ['', '#ffc2d2', '#c0587c'], face: 'Sly', skin: ['', '#fce8e0', '#cb9189'], ears: 'Cat', 'wear.face': 'Straw' },
  { 'hair.cut': 'Shaved', 'hair.tint': ['', '#4b372c', '#1f1612'], face: 'Battered', skin: ['', '#c4583c', '#7a2a22'], hat: 'Traffic cone' },
];

export default function avatar(ui) {
  const { app } = ui;
  const m = new Mirror(ui, 'avatar');
  // Without rows there is nobody to change. The story must not wait for that.
  if (!m.state?.pages) return null;
  const sound = (n, g = 0.5) => app.sound.play(n, g);
  const still = () => calm.matches || !!app.settings.still;
  const el = make('ante', `<div class="mid" aria-hidden="true"></div><nav class="five" aria-label="Five sheets"></nav><section class="near"></section><section class="far"><article class="leaf"></article><div class="do"></div></section><div class="props"></div><div class="aside" aria-live="polite"></div>`);
  const $ = (s) => el.querySelector(s);
  const [mid, five, near, leaf, act, props, aside] = ['.mid', '.five', '.near', '.leaf', '.do', '.props', '.aside'].map($);
  const figure = stage(m, mid);

  let step = TRADE;
  /** The sheet about looks begins with a door: keep what the visor has seen, or become anybody. */
  let door = true;
  /** Which of its leaves is open, and what lies on it instead, if anything: `relatives` or `code`. */
  let open = 0;
  let over = '';
  let roll = 0;
  let family = [];
  /** While something moves, a press does not start anything else. It ends the movement (`hurry`), and the next one counts again. */
  let busy = false;
  let hurry = null;
  const moving = (v) => {
    busy = v;
    hurry = null;
    el.classList.toggle('moving', v);
  };
  /** Waits, but not for somebody who is in a hurry. */
  const rest = (ms) =>
    new Promise((ok) => {
      const over = () => (clearTimeout(clock), ok());
      const clock = setTimeout(over, ms);
      hurry = over;
    });
  let receipt = null;
  /** The furthest one has been. */
  let seen = 0;

  // ------------------------------------------------------------ The way through the five

  const progress = () => {
    five.innerHTML = `${SHEETS.map((n, i) => `<button tabindex="-1" data-sheet="${i}" class="${i === step ? 'now' : i < step || i <= seen ? 'been' : ''}" aria-label="${n}" ${i > seen ? 'disabled' : ''}><svg viewBox="0 0 20 26" aria-hidden="true"><path class="s" d="M1 1H19V25H1Z"/><path class="l" d="M4 7H16M4 11H16M4 15H12"/></svg></button>`).join('')}<p><b>${SHEETS[step]}</b><span>\u00a7 41.${step + 4}</span></p>`;
  };
  const pick = (k) => m.state.picks?.find((p) => p.k === k);
  const chosen = (p) => p.rows.find((r) => r.k === p.at) ?? p.rows[0];
  const now = () => pick(step === TRADE ? 'discipline' : 'origin');

  // ------------------------------------------------------------ One and two: a trade, a past

  const names = () => {
    const p = now();
    near.className = `near names n${p.rows.length}`;
    near.innerHTML = p.rows.map((r) => `<button data-choice="${r.k}" class="${r.k === p.at ? 'sel' : ''}" aria-label="${attr(`${r.t}. You get: ${r.plus}. You pay: ${r.minus}.`)}">${word(r.t, { gap: 7 })}</button>`).join('');
  };
  const terms = () => {
    const r = chosen(now());
    leaf.className = 'leaf terms';
    leaf.innerHTML = `<header><small>\u00a7 41.${step + 4}</small><h2>${esc(r.t)}</h2></header>
      <dl><dt>${icon('plus')}You get</dt><dd>${esc(r.plus)}</dd><dt>${icon('minus')}You pay</dt><dd>${esc(r.minus)}</dd></dl>`;
    act.innerHTML = `<button class="big" data-take>${step === TRADE ? 'Take it' : 'That was me'}</button>`;
  };
  /** Standing on a name takes it, and the figure shows what it can do. Pressing it goes on. */
  const choose = (k) => {
    const p = now();
    if (p.at === k) return;
    m.ask(`pick ${p.k} ${k}`);
    near.querySelectorAll('[data-choice]').forEach((b) => b.classList.toggle('sel', b.dataset.choice === k));
    terms();
  };
  const take = async () => {
    if (busy) return;
    moving(true);
    const r = chosen(now());
    if (now().at !== r.k) m.ask(`pick ${now().k} ${r.k}`);
    leaf.insertAdjacentHTML('beforeend', `<div class="took">${stamp(r.t)}</div>`);
    leaf.lastElementChild.firstElementChild.classList.add('lands');
    sound('stamp', 0.8);
    await rest(still() ? 120 : 300);
    moving(false);
    go(step + 1);
  };

  // ------------------------------------------------------------ Three: looks

  const doors = () => {
    near.className = 'near scan';
    // What a machine makes of somebody.
    const w = (k) => m.rows.has(k) && m.word(k);
    const lines = [['Subjects', '1'], ['Build', w('frame')], ['Skin', w('skin')], ['Eyes', w('iris')], ['Hair', `${w('hair.cut')}, ${w('hair.tint')?.toLowerCase()}`], ['Glasses', w('wear.eyes') === 'None' ? '-' : w('wear.eyes')], ['Sleep', 'insufficient'], ['Objections', '-']];
    near.innerHTML = `<h3>Scan, ${esc(app.h.time ?? '21:40')}</h3><dl>${lines.map(([a, b], i) => `<div style="--i:${i}"><dt>${a}</dt><dd>${esc(b)}</dd></div>`).join('')}</dl>`;
    leaf.className = 'leaf doors';
    leaf.innerHTML = `<button data-door="any"><span class="many">${STRANGERS.map(() => sheetlet(5.1, 6.6)).join('')}</span><b>Become anybody</b><small>The clock has stopped. Take an hour.</small></button>
      <button data-door="keep" autofocus><span class="one">${sheetlet(7.4, 8)}</span><span><b>Keep the scan</b><small>You go as ${esc(m.state.name)}.</small></span></button>`;
    leaf.querySelectorAll('.many canvas').forEach((c, i) => sit(c, { ...m.look, ...STRANGERS[i], eyes: undefined }, 'hat', { back: PAPER, turn: i % 2 ? 0.32 : -0.32 }));
    sit(leaf.querySelector('.one canvas'), m.look, 'bust', { back: PAPER });
    act.innerHTML = '';
  };

  /** How much room a row takes on a sheet, in rem, and how its tiles are cut. */
  const cut = (r) => {
    if (r.slide) return { h: 3.3 };
    if (r.swatch) return { h: 1.9 + Math.ceil(r.swatch.length / 8) * 2.75, cols: 8 };
    const n = r.tiles.length;
    const whole = r.shot === 'whole';
    const [cols, w, h] = whole ? (n > 10 ? [6, 3.5, 6.4] : [5, 4.25, 7.6]) : r.shot === 'eyes' || ['mouth', 'nose', 'pupil'].includes(r.k) ? [n > 5 ? 5 : 4, n > 5 ? 4.25 : 5.4, n > 5 ? 3.7 : 4.4] : n > 16 ? [5, 4.25, 4.7] : [4, 5.4, 5.5];
    return { h: 1.9 + Math.ceil(n / cols) * (h + 0.35), cols, w, t: h };
  };
  /** The pages, cut into leaves that fit on the sheet. Slides that belong together stay together. */
  const leaves = () => {
    const u = parseFloat(getComputedStyle(document.documentElement).fontSize);
    const room = innerHeight / u - 15.4;
    return m.state.pages.flatMap((p) => {
      const parts = [];
      for (const r of p.rows) (r.slide && parts.at(-1)?.[0].slide ? parts.at(-1) : (parts.push([]), parts.at(-1))).push(r);
      const out = [];
      let left = 0;
      for (const part of parts) {
        const h = part.reduce((s, r) => s + cut(r).h, 0);
        if (!out.length || h > left) {
          out.push({ page: p.name, rows: [] });
          left = room;
        }
        out.at(-1).rows.push(...part);
        left -= h;
      }
      return out.map((l, i) => ({ ...l, i, of: out.length }));
    });
  };
  let all = [];
  const pages = () => {
    const page = all[open].page;
    near.className = 'near pages';
    near.innerHTML = `<ul>${m.state.pages.map((p) => `<li class="${p.name === page ? 'sel' : ''}${p.kept ? ' kept' : ''}"><button data-page="${attr(p.name)}">${esc(p.name)}</button><span class="own"><button data-dice="${attr(p.name)}" aria-label="Dice for ${attr(p.name)}" ${p.kept ? 'disabled' : ''}>${icon('dice')}</button><button data-keep="${attr(p.name)}" aria-label="${p.kept ? 'Dice may change it again' : 'Dice leave it alone'}" aria-pressed="${p.kept}">${icon(p.kept ? 'lock' : 'unlock')}</button></span></li>`).join('')}</ul>
      <div class="strip" aria-label="What you have been"></div>
      <div class="tools">${[['undo', 'undo', 'Undo'], ['redo', 'redo', 'Redo'], ['roll', 'dice', 'Dice'], ['kin', 'relatives', 'Relatives'], ['scan', 'scan', 'Scan'], ['code', 'code', 'Code']].map(([d, pic, t]) => `<button data-do="${d}">${sign(pic)}<span>${t}</span></button>`).join('')}</div>`;
    tools();
    strip();
  };
  const tools = () => {
    const off = (d, v) => { const b = near.querySelector(`[data-do="${d}"]`); if (b) b.disabled = v; };
    off('undo', !m.state.undo);
    off('redo', !m.state.redo);
  };
  /** What one has been so far, as passport photos. The newest is on the right. */
  const strip = () => {
    const s = near.querySelector('.strip');
    if (!s) return;
    const list = m.been.slice(-6);
    if (s.key === list.map((b) => b.key).join()) return;
    s.key = list.map((b) => b.key).join();
    s.innerHTML = list.map((b, i) => `<button data-been="${m.been.length - list.length + i}" class="${b.key === m.key ? 'sel' : ''}" aria-label="${b.key === m.key ? 'You, now' : `You, ${list.length - i - 1} changes ago`}">${sheetlet(3.1, 3.7)}</button>`).join('');
    [...s.children].forEach((b, i) => sit(b.firstElementChild, list[i].look, 'id', { back: PAPER }));
  };
  const sheet = () => {
    const { rows, page, i, of } = all[open];
    leaf.className = 'leaf rows';
    leaf.innerHTML = `<header><small>\u00a7 41.6 ${String.fromCharCode(97 + m.state.pages.findIndex((p) => p.name === page))}</small><h2>${esc(page)}</h2>${of > 1 ? `<nav><button tabindex="-1" data-leaf="-1" aria-label="The leaf before">${icon('back')}</button><span>${i + 1} of ${of}</span><button tabindex="-1" data-leaf="1" aria-label="The next leaf">${icon('arrow')}</button></nav>` : ''}</header>
      ${rows.map((r) => (r.slide ? `<div class="row slides">${options(m, r.k)}</div>` : `<div class="row ${r.tiles ? 'pics' : 'dyes'}" data-row="${attr(r.k)}" style="--cols:${cut(r).cols}"><h3>${esc(r.t)}<output>${esc(m.word(r.k))}</output></h3><div class="grid">${options(m, r.k, { w: cut(r).w, h: cut(r).t })}</div></div>`)).join('')}`;
    paint();
    act.innerHTML = `<button class="big" data-on>Go on<small>to a handle</small></button>`;
  };
  const paint = () => all[open]?.rows.forEach((r) => pictures(m, leaf, r.k, PAPER));
  /** Another leaf. `keys`: the cursor goes with it. */
  const turn = (to, keys) => {
    open = (to + all.length) % all.length;
    over = '';
    sound('paper', 0.4);
    pages();
    sheet();
    flutter();
    shoot(all[open].rows[0].shot);
    if (keys) focus();
  };
  const flutter = () => still() || leaf.animate([{ transform: 'perspective(60rem) rotateX(-14deg) translateY(1.4rem)', opacity: 0.2 }, { transform: 'none', opacity: 1 }], { duration: 170, easing: 'cubic-bezier(.2,.8,.3,1)' });
  const focus = () => {
    if (touched()) return;
    const list = stops(leaf);
    (leaf.querySelector('.sel') ?? list[0] ?? act.querySelector('button'))?.focus({ preventScroll: true });
  };

  const relatives = () => {
    if (!family.length) family = m.relatives();
    const who = ['A cousin', 'The one who moved away', 'Second cousin, removed', 'Nobody mentions this one', 'Named after you', 'Says they are the original'];
    leaf.className = 'leaf family';
    leaf.innerHTML = `<header><small>\u00a7 41.6</small><h2>Relatives</h2></header><div class="grid">${family.map((f, i) => `<button data-kin="${i}">${sheetlet(10.6, 9.4)}<span>${f.look ? who[(i + roll) % who.length] : esc(f.code)}</span></button>`).join('')}</div>`;
    leaf.querySelectorAll('canvas').forEach((c, i) => family[i].look && sit(c, family[i].look, 'bust', { back: PAPER }));
    act.innerHTML = `<button data-back>Back</button><button data-others>Six others</button>`;
  };
  const codes = () => {
    const code = m.ui.ask('make code')?.code ?? m.state.code;
    leaf.className = 'leaf codes';
    leaf.innerHTML = `<header><small>\u00a7 41.6</small><h2>Code</h2></header>
      <figure>${sheetlet(9.4, 10.4)}</figure><p class="code">${(code.match(/.{1,5}/g) ?? []).map((c) => `<b>${esc(c)}</b>`).join(' ')}</p>
      <button class="btn" data-copy>${sign('copy')}<span>Copy it</span></button>
      <label for="read-code">Somebody else\u2019s</label><div class="in"><input id="read-code" spellcheck="false" autocomplete="off" autocapitalize="characters" maxlength="60" placeholder="Letters and digits"><button class="btn" data-read>Wear it</button></div><p class="word" aria-live="polite"></p>`;
    sit(leaf.querySelector('canvas'), m.look, 'bust', { back: PAPER });
    act.innerHTML = '<button class="big" data-back>Back</button>';
  };
  const cover = (what) => {
    over = what;
    sound('paper', 0.4);
    ({ relatives, code: codes, '': sheet })[what]();
    dial.draw(!what);
    flutter();
    if (what === 'code') leaf.querySelector('[data-copy]').focus();
    else focus();
  };

  // ------------------------------------------------------------ Four: a handle

  let ideas = [];
  const label = () => {
    ideas = handles(m, roll, m.state.names);
    near.className = 'near filed';
    leaf.className = 'leaf handle';
    leaf.innerHTML = `<header><small>\u00a7 41.7</small><h2>Handle</h2></header>
      <div class="line"><input id="handle" autofocus maxlength="16" spellcheck="false" autocomplete="off" autocapitalize="words" aria-label="Handle" value="${attr(m.state.name)}"><i>${Math.min(16, m.state.name.length)}/16</i></div>
      <p class="small">Sixteen letters. Everybody will read it.</p>
      <ul class="ideas">${ideas.map((n) => `<li><button data-idea="${attr(n)}">${esc(n)}</button></li>`).join('')}</ul><button class="btn" data-ideas>${icon('dice')}<span>Three others</span></button>
      <fieldset class="they"><legend>Announced as</legend>${(m.state.theys ?? []).map((t) => `<button data-they="${attr(t)}" class="${t === m.state.they ? 'sel' : ''}" aria-pressed="${t === m.state.they}"><i></i>${esc(t)}</button>`).join('')}</fieldset>`;
    act.innerHTML = '<button class="big" data-named>That\u2019s the one</button>';
    filed();
  };
  /** Where it will stand: over one's head, and on every case. */
  const filed = () => {
    const n = m.state.name;
    near.innerHTML = `<h3>As it will be filed</h3><p class="case">${esc(n)} <i>v.</i> The Toll Keeper</p><h3>As they will shout it</h3><p class="cry">${esc(n)}, behind you!</p><h3>As it will be spelt</h3><p class="post"><b>fourlamps</b> has anyone seen ${esc(n.toLowerCase())}</p>`;
    aside.className = 'aside tagged';
    aside.innerHTML = `<b>${esc(n)}</b>`;
  };
  const call = (n) => {
    if (m.ui.ask(`make name ${n}`) === false) return false;
    m.ask('open avatar');
    return true;
  };
  const named = () => {
    const i = leaf.querySelector('#handle');
    const n = i.value.trim();
    if (n.length < 3) {
      sound('deny', 0.6);
      leaf.querySelector('.small').textContent = n ? 'Three letters at least. The labels are paid for.' : 'It has to say something.';
      return i.focus();
    }
    if (n !== m.state.name && !call(n)) return sound('deny', 0.6);
    go(RECEIPT);
  };

  // ------------------------------------------------------------ Five: the receipt

  const bill = async () => {
    near.className = 'near';
    near.innerHTML = '';
    act.innerHTML = '';
    aside.className = 'aside';
    aside.innerHTML = '';
    leaf.className = 'leaf slip';
    leaf.innerHTML = '';
    const mine = (receipt = { r: m.ui.ask('make receipt') ?? { lines: [] } });
    const { lines = [], where, addie } = mine.r;
    const rows = [['You are', m.state.name], ...lines, ...(where ? [['You land', where]] : [])];
    // One press, and all of it is there.
    let fast = still();
    const beat = async (ms) => {
      if (fast) return;
      const wait = rest(ms);
      const end = hurry;
      hurry = () => ((fast = true), end());
      await wait;
    };
    // Nothing at all. Then only the figure. Then what it comes to.
    el.classList.add('dark');
    await beat(600);
    el.classList.remove('dark');
    await beat(1100);
    if (receipt !== mine) return;
    leaf.innerHTML = `<header><h2>Receipt</h2><p>${esc(app.h.day ?? 'Monday')}, ${esc(app.h.time ?? '21:52')}<br>Terms accepted: all of them</p></header><dl></dl><footer></footer>`;
    leaf.classList.add('out');
    const list = leaf.querySelector('dl');
    for (const [a, b] of rows) {
      const none = b === '-' || !b;
      list.insertAdjacentHTML('beforeend', `<div class="${none ? 'none' : ''}"><dt>${esc(a)}</dt><dd>${none ? '<i role="img" aria-label="nothing"></i>' : lean(b)}</dd></div>`);
      if (!fast) sound('tally', 0.35);
      await beat(120);
      if (receipt !== mine) return;
    }
    await beat(120);
    leaf.querySelector('footer').innerHTML = `<p>Is that you?</p><div class="dots"></div>`;
    act.innerHTML = '<button data-again>Go back</button><button data-sign autofocus>Sign</button>';
    moving(false);
    if (!touched()) act.querySelector('[data-sign]').focus();
    if (!addie) return;
    await new Promise((ok) => setTimeout(ok, fast ? 120 : 500));
    if (receipt !== mine) return;
    // She has read it to the end, of course. What she says goes to a line with nothing in it, if there is one.
    const gap = [...list.children].findLast((d) => d.classList.contains('none')) ?? list.lastElementChild;
    gap.insertAdjacentHTML('beforeend', '<i class="nick"></i>');
    const at = gap.getBoundingClientRect();
    aside.className = 'aside addie';
    aside.innerHTML = `<div class="voice v-addie">${icon('crane')}<p>${lean(addie)}</p></div>`;
    aside.style.top = `${Math.min(innerHeight * 0.8, Math.max(innerHeight * 0.1, at.top + at.height / 2))}px`;
    sound('leaf', 0.4);
    app.sound.voice?.say?.(addie, { who: 'addie' });
    ui.talk.note('addie', 'Addie', addie);
  };
  const signed = async () => {
    if (busy || !receipt) return;
    moving(true);
    leaf.querySelector('.dots').innerHTML = signature(m.state.name);
    leaf.classList.add('signing');
    act.classList.add('gone');
    sound('sign', 0.8);
    await rest(still() ? 250 : 900);
    // The paper is the first thing that breaks tonight.
    el.classList.add('dive');
    sound('rift', 0.7);
    await rest(still() ? 120 : 520);
    ui.ask('make done');
  };

  // ------------------------------------------------------------ Below the figure

  const PROPS = [['shots', 'shot'], ['lights', 'light'], ['poses', 'pose']];
  const NAMED = { shot: { whole: 'All of you', bust: 'Head and shoulders', face: 'Face', eyes: 'Eyes', back: 'From behind' }, light: { noon: 'Noon', lamplight: 'Lamplight', dusk: 'Lamplight', storm: 'Storm', torch: 'Torchlight', crack: 'The crack', neon: 'The crack' }, pose: {} };
  const below = () => {
    const s = { shots: ['whole', 'bust', 'face', 'eyes', 'back'], ...m.state };
    props.innerHTML = PROPS.map(([list, k]) => `<div class="set" role="group" aria-label="${upper(k)}">${(s[list] ?? []).map((v) => `<button data-prop="${k} ${v}" class="${v === s[k] ? 'sel' : ''}" aria-pressed="${v === s[k]}" aria-label="${NAMED[k][v] ?? upper(v)}">${sign(v)}</button>`).join('')}</div>`).join('');
  };
  const shoot = (s) => {
    if (s && s !== m.state.shot) m.ask(`shot ${s}`);
  };

  // ------------------------------------------------------------ From sheet to sheet

  const draw = () => {
    progress();
    aside.className = 'aside';
    aside.innerHTML = '';
    act.classList.remove('gone');
    el.dataset.step = step;
    el.classList.toggle('editing', step === LOOKS && !door);
    if (step <= HOME) {
      // Nobody has been asked yet where they come from. The first in the list will do, until somebody says otherwise.
      // Asking for it once more makes the figure show it.
      m.ask(`pick ${now().k} ${now().at ?? now().rows[0].k}`);
      names();
      terms();
    } else if (step === LOOKS && door) doors();
    else if (step === LOOKS) {
      all = leaves();
      open = Math.min(open, all.length - 1);
      pages();
      sheet();
    } else if (step === NAME) label();
    else bill();
    below();
    dial.draw(step === LOOKS && !door && !over);
  };
  const place = () => {
    if (touched()) return;
    const own = (step <= HOME && near.querySelector('.sel')) || el.querySelector('[autofocus]');
    if (own) {
      own.focus({ preventScroll: true });
      own.select?.();
    } else focus();
  };
  /** Behind the next sheet, and round it. */
  const go = async (to, quick = false) => {
    if (busy) return;
    moving(true);
    receipt = null;
    const same = to === step;
    step = to;
    seen = Math.max(seen, to);
    if (!same) ui.ask(`make sheet ${to}`);
    const shots = { [TRADE]: 'whole', [HOME]: 'whole', [NAME]: 'bust', [RECEIPT]: 'whole' };
    if (step === LOOKS && door) shoot('bust');
    else if (step !== LOOKS) shoot(shots[to]);
    // Far enough away for a name to stand over one's head.
    if (step === NAME) m.ui.ask('make zoom 2');
    sound('paper', 0.6);
    draw();
    // The receipt has a time of its own.
    if (to === RECEIPT) return;
    if (still() || quick) el.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 120 });
    else await round();
    moving(false);
    place();
  };
  const round = async () => {
    const r = leaf.getBoundingClientRect();
    const k = Math.max(2, (innerHeight * 1.16) / r.height);
    const [dx, dy] = [innerWidth / 2 - r.left - r.width / 2, innerHeight / 2 - r.top - r.height / 2];
    const at = (x, turn, s, y = dy) => `perspective(150rem) translate(${x}px, ${y}px) rotateY(${turn}deg) scale(${s})`;
    el.classList.add('behind');
    const go1 = leaf.animate(
      [
        { transform: at(dx + innerWidth * 0.72, 180, k), offset: 0, easing: 'cubic-bezier(.1,.7,.3,1)' },
        { transform: at(dx + innerWidth * 0.02, 180, k), offset: 0.2, easing: 'linear' },
        { transform: at(dx - innerWidth * 0.03, 180, k), offset: 0.62, easing: 'cubic-bezier(.5,0,.2,1)' },
        { transform: at(0, 0, 1, 0), offset: 1 },
      ],
      { duration: 650 }
    );
    hurry = () => go1.finish();
    setTimeout(() => el.classList.remove('behind'), 430);
    await go1.finished.catch(() => {});
    hurry = null;
    el.classList.remove('behind');
  };

  // ------------------------------------------------------------ Hands

  const back = () => {
    if (over) return cover('');
    if (step === LOOKS && !door) {
      door = true;
      return go(LOOKS, true);
    }
    if (step > TRADE) return go(step - 1);
    ui.show('pause');
  };
  const after = () => {
    sound('dice', 0.6);
    sound('pick', 0.4);
  };
  const tool = {
    undo: () => m.ask('undo'),
    redo: () => m.ask('redo'),
    roll: () => (after(), m.ask('dice')),
    kin: () => { family = []; cover('relatives'); },
    scan: () => m.ask('scan'),
    code: () => cover('code'),
  };
  const on = {
    choice: (v, b) => {
      // The first touch only looks at it. Whoever already stands there means it.
      const was = now().at === v;
      choose(v);
      if (!touched() || was) take();
      else b.focus?.({ preventScroll: true });
    },
    take,
    door: (v) => {
      sound('pick', 0.6);
      if (v === 'keep') return go(RECEIPT);
      door = false;
      go(LOOKS, true);
    },
    page: (v) => turn(all.findIndex((l) => l.page === v)),
    leaf: (v) => turn(open + +v),
    dice: (v) => (after(), m.ask(`dice ${v}`)),
    keep: (v) => (sound('pick', 0.5), m.ask(`keep ${v}`)),
    do: (v) => tool[v](),
    been: (v) => m.been[v] && m.ask(`read ${m.been[v].code}`),
    kin: (v) => { sound('pick', 0.6); m.ask(`read ${family[v].code}`); family = []; cover(''); },
    others: () => { roll++; family = []; cover('relatives'); },
    back: () => cover(''),
    copy: (_, b) => { navigator.clipboard?.writeText?.(leaf.querySelector('.code').textContent.replace(/\s/g, '')).catch(() => {}); b.querySelector('span').textContent = 'Copied'; sound('pick', 0.6); },
    read: () => {
      const v = leaf.querySelector('#read-code').value.trim();
      if (v && m.ask(`read ${v}`)) return void (sound('pick', 0.6), cover(''));
      sound('deny', 0.6);
      leaf.querySelector('.word').textContent = v ? 'Nobody looks like that. One sign may be wrong.' : 'There is nothing in it yet.';
    },
    on: () => go(NAME),
    idea: (v) => { sound('pick', 0.5); call(v); leaf.querySelector('#handle').value = m.state.name; leaf.querySelector('.line i').textContent = `${m.state.name.length}/16`; filed(); },
    ideas: () => { roll++; sound('pick', 0.4); again(leaf, label); },
    they: (v) => { sound('pick', 0.5); m.ask(`they ${v}`); again(leaf, label); },
    named,
    sign: signed,
    again: () => go(NAME),
    prop: (v) => { sound('pick', 0.4); m.ask(v); below(); props.querySelector(`[data-prop="${v}"]`)?.focus({ preventScroll: true }); },
    /** The next light, or the next pose. */
    next: (k, b) => {
      const v = m.state[`${k}s`] ?? [];
      const to = v[(v.indexOf(m.state[k]) + 1) % v.length];
      on.prop(`${k} ${to}`);
      if (b) b.innerHTML = sign(to);
    },
    sheet: (v) => go(+v),
  };
  el.addEventListener('click', (e) => {
    const b = e.target.closest('button');
    if (busy) return hurry?.();
    if (!b || b.disabled || b.dataset.v !== undefined) return;
    const k = Object.keys(b.dataset).find((x) => on[x]);
    if (k) on[k](b.dataset[k], b);
  });
  el.addEventListener('focusin', (e) => {
    const c = e.target.closest('[data-choice]');
    if (c && !busy && !touched()) choose(c.dataset.choice);
    // What a picture is called stands over it while the cursor is there.
    const o = e.target.closest('.row')?.querySelector('output');
    if (o && e.target.dataset.v !== undefined) o.textContent = m.word(e.target.dataset.k, +e.target.dataset.v);
  });
  el.addEventListener('focusout', (e) => {
    const o = e.target.closest('.row')?.querySelector('output');
    if (o && e.target.dataset.v !== undefined) o.textContent = m.word(e.target.dataset.k);
  });
  el.addEventListener('input', (e) => {
    if (e.target.id !== 'handle') return;
    const n = e.target.value;
    leaf.querySelector('.line i').textContent = `${n.length}/16`;
    if (n.trim() && m.ui.ask(`make name ${n.trim()}`) !== false) {
      m.state.name = n.trim();
      filed();
    }
  });
  leaf.addEventListener('wheel', (e) => { if (el.classList.contains('editing') && !over && Math.abs(e.deltaY) > 30 && performance.now() - turn.at > 260) { turn.at = performance.now(); turn(open + Math.sign(e.deltaY)); } }, { passive: true });
  turn.at = 0;
  mid.addEventListener('dblclick', () => shoot(m.state.shot === 'face' ? 'whole' : 'face'));
  handle(m, leaf, { sound });

  /** Something has changed: first whatever answers the press, then the pictures. */
  m.hear((s, was) => {
    if (step !== LOOKS || door) return;
    if (!over) {
      marked(m, leaf);
      leaf.querySelectorAll('[data-row]').forEach((r) => (r.querySelector('output').textContent = m.word(r.dataset.row)));
    }
    if (JSON.stringify(s.pages.map((p) => p.kept)) !== JSON.stringify(was?.pages.map((p) => p.kept))) again(near, pages);
    tools();
    strip();
    if (!over) paint();
    if (s.shot !== was?.shot) below();
    dial.renew();
  });
  const dial = dials(m, el, { sound, back: PAPER, more: `${[['kin', 'relatives', 'Relatives'], ['code', 'code', 'Code'], ['scan', 'scan', 'Back to the scan']].map(([d, pic, t]) => `<button data-do="${d}" aria-label="${t}">${sign(pic)}</button>`).join('')}<button data-next="light" aria-label="Another light">${sign('noon')}</button>` });

  draw();
  return {
    el,
    writes: true,
    slow: 420,
    focus: place,
    step: (dt) => figure.step(dt),
    close: () => (receipt = null),
    /** Buttons of the gamepad that have no key of their own: X throws dice, Y takes back, the triggers change light and pose, Menu goes on. */
    pad(i) {
      if (step === LOOKS && !door && !over) {
        if (i === 2) return tool.roll(), true;
        if (i === 3) return tool.undo(), true;
        if (i === 9) return go(NAME), true;
      }
      if (i === 6 || i === 7) return on.next(i === 6 ? 'light' : 'pose'), true;
      return false;
    },
    key(e, doing) {
      if (busy) {
        if (!e.repeat) hurry?.();
        return true;
      }
      const typing = e.target.tagName === 'INPUT';
      if (e.code === 'Escape') {
        e.preventDefault();
        sound('next', 0.6);
        back();
        return true;
      }
      if (typing) {
        if (e.code !== 'Enter' && e.code !== 'NumpadEnter') return !['ArrowUp', 'ArrowDown'].includes(e.code);
        e.preventDefault();
        if (e.target.id === 'handle') named();
        else on.read();
        return true;
      }
      const cursor = document.activeElement;
      const slide = cursor?.dataset?.slide;
      const by = { ArrowLeft: -1, ArrowRight: 1 }[e.code];
      if (slide && by) {
        e.preventDefault();
        sound('point', 0.4);
        m.turn(slide, by);
        return true;
      }
      if (e.code === 'Enter' && cursor?.matches?.('.sel[data-v]')) return cursor.click(), true;
      if (el.classList.contains('editing') && !over) {
        const { ctrlKey, metaKey, shiftKey } = e;
        if ((ctrlKey || metaKey) && e.code === 'KeyZ') return e.preventDefault(), tool[shiftKey ? 'redo' : 'undo'](), true;
        if ((ctrlKey || metaKey) && e.code === 'KeyY') return e.preventDefault(), tool.redo(), true;
        if (ctrlKey || metaKey) return true;
        const does = { KeyQ: () => turn(open - 1, true), KeyE: () => turn(open + 1, true), KeyR: () => (shiftKey ? tool.roll() : on.dice(all[open].page)), KeyZ: tool.undo, KeyY: tool.redo, KeyK: () => on.keep(all[open].page), KeyF: () => go(NAME) }[e.code];
        if (does) return e.preventDefault(), does(), true;
      } else if (doing === 'call' && step <= HOME) return take(), true;
      const turning = { KeyA: -1, KeyD: 1 }[e.code];
      if (turning) return figure.spin(turning * 0.22), true;
      const closer = { KeyW: -1, KeyS: 1 }[e.code];
      if (closer) return figure.zoom(closer), true;
      if (e.code === 'KeyL') return on.next('light'), true;
      if (e.code === 'KeyP') return on.next('pose'), true;
      return false;
    },
  };
}
