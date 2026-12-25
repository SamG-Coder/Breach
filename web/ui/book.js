// Everything about oneself. By day it is a file like the one the firm keeps of everybody: manila, the badge clipped to
// the flap, five sheets with tabs. By night it is two panes of dark glass that have come apart, and between them, in the
// middle of the world, stands whoever all this is about.
//
// The five leaves lie in a ring, so from any of them every other one is two presses away.
import { fracture, luck, points } from '../crack.js';
import { face, photoOf } from '../faces.js';
import { icon } from '../icons.js';
import { kbd, touched } from '../keys.js';
import { lay, word } from '../letters.js';
import { deed, sticky } from '../paper.js';
import { again, attr, calm, clamp, ease, esc, feet, lean, make, replay, run, shut, upper } from '../parts.js';
import { thing } from './things.js';
import { weapon } from './weapons.js';

/** Each with its name by night, and what the firm calls the same thing. */
const LEAVES = [
  ['you', 'You', 'Particulars'],
  ['hands', 'Hands', 'Equipment'],
  ['habits', 'Habits', 'Appraisal'],
  ['oaths', 'Oaths', 'Enclosures'],
  ['people', 'People', 'Contacts'],
];
/** What a stat looks like. */
const PICS = { vigour: 'heart', breath: 'slipstream', strength: 'blade', swiftness: 'boot', craft: 'star', luck: 'coin' };
const SPOKEN = ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine'];
const some = (n, one, more = `${one}s`) => `${SPOKEN[n] ?? n} ${n === 1 ? one : more}`;
/** Fives, the way one counts on the back of an envelope. */
const tally = (n) =>
  `<svg class="fives" viewBox="0 0 ${Math.max(1, Math.ceil(n / 5)) * 34} 26" aria-hidden="true">${Array.from({ length: n }, (_, i) => {
    const x = Math.floor(i / 5) * 34 + 4;
    return i % 5 === 4 ? `<path d="M${x - 4} 20 ${x + 24} 5"/>` : `<path d="M${x + (i % 5) * 6} ${3 + ((i * 7) % 3)}l${((i * 5) % 3) - 1} 19"/>`;
  }).join('')}</svg>`;

/** Where one was last. The book falls open there. */
let last = 0;

export default function book(ui, arg) {
  const { app } = ui;
  let b = ui.ask('book');
  if (!b) return null;
  const day = app.skin === 'day';
  const asked = LEAVES.findIndex((l) => l[0] === arg);
  // Points that lie about are the best reason to open it.
  let at = asked >= 0 ? asked : b.points > 0 ? 0 : last;
  /** The oath on top, and the art that has been taken off its key and not yet been laid on another. */
  let top = 0;
  let held = null;
  const el = make(
    'volume',
    `<svg class="glass" aria-hidden="true"></svg>
    <div class="folder"><aside class="flap"></aside>
      <nav class="leaves" aria-label="Pages">${feet(['Q', 'LB', '']).replace('feet', 'feet turn')}${LEAVES.map(([k, night, name]) => `<button data-leaf="${k}" data-pick>${day ? name : night}</button>`).join('')}${feet(['E', 'RB', '']).replace('feet', 'feet turn')}</nav>
      <div class="paperwork"><header class="form"></header><div class="spread"><div class="across"></div><section class="half one"></section><section class="half two"></section></div><footer></footer></div></div>${shut}`
  );
  const $ = (s) => el.querySelector(s);
  const [glass, across, one, two, foot] = [$('.glass'), $('.across'), $('.half.one'), $('.half.two'), $('footer')];
  const buttons = [...el.querySelectorAll('[data-leaf]')];
  const still = () => calm.matches || !!app.settings.still;

  // ---------------------------------------------------------- The five leaves

  const pocket = () => {
    const all = b.things ?? [];
    return `<h4>${day ? 'Contents of pockets' : 'In your pockets'}</h4><ul class="pocket"><li tabindex="0" data-say="Crowns. They only count after dark.">${thing('coins', 'Coin')}<b>${b.coin}</b></li>${all.map((t) => `<li tabindex="0" data-say="${attr(`${t.t}. ${t.x}`)}">${thing(t.k, t.t)}${t.n > 1 ? `<b>${t.n}</b>` : ''}</li>`).join('')}</ul>`;
  };
  const trade = (t) => (t ? `<li><b>${esc(t[0])}</b><span><i class="gain">+</i> ${lean(t[1])}</span><span><i class="price">\u2212</i> ${lean(t[2])}</span></li>` : '');
  const you = () => {
    // As large as the pane has room for: sixteen letters are smaller than three.
    const size = Math.min(5.4, 3000 / Math.max(300, lay(b.name).long + 8));
    return [
      '',
      `<h1 style="--fit:${size.toFixed(2)}">${word(b.name, { crack: 0 })}</h1>
      <p class="grade"><b>${b.lvl}</b><span class="way"><i style="--v:${clamp(b.xp / b.need).toFixed(3)}"></i></span><small>${b.need - b.xp} to ${b.lvl + 1}</small></p>
      <ul class="trades">${trade(b.trades?.[0] ?? [upper(b.disc), '', ''])}${trade(b.trades?.[1] ?? [b.origin, '', ''])}</ul>
      ${b.titles?.length ? `<h4>Said of you</h4><p class="titles">${b.titles.map((t) => `<span>${esc(t)}</span>`).join('')}</p>` : ''}`,
      `<h4 class="points">${b.points ? `<b>${b.points}</b> ${b.points === 1 ? 'point' : 'points'} to spend` : day ? 'Abilities, as assessed by the bearer' : 'What you are made of'}</h4>
      <ol class="abilities">${b.stats.map((s, i) => `<li tabindex="0" data-stat="${i}" aria-label="${attr(`${s.t}, ${s.n}. ${s.x}`)}">${icon(PICS[s.k] ?? s.k)}<div><b>${esc(s.t)}</b><small>${lean(s.x)}</small></div>${day ? boxes(s, i) : ''}<span class="ends"><button tabindex="-1" data-less="${i}" ${fresh[i] ? '' : 'disabled'} aria-label="Take one back">${icon('minus')}</button><output>${s.n}</output><button tabindex="-1" data-more="${i}" ${b.points ? '' : 'disabled'} aria-label="One more">${icon('plus')}</button></span></li>`).join('')}</ol>
      <p class="sums"><span>Health <output data-sum="hpm">${b.hpm}</output></span><span>Attack <output data-sum="atk">${b.atk}</output></span></p>`,
    ];
  };
  /** By day every point is a box with a cross in it. */
  const boxes = (s, i) => `<span class="boxes" aria-hidden="true">${Array.from({ length: Math.max(12, Math.min(24, s.n)) }, (_, k) => `<i class="${k < s.n ? 'x' : ''}${k >= s.n - fresh[i] && k < s.n ? ' new' : ''}"></i>`).join('')}</span>`;

  const slots = () => Array.from({ length: b.slots ?? 4 }, (_, i) => b.skills.find((s) => s.art && s.slot === i) ?? null);
  const cell = (s, i) =>
    `<button class="artkey ${s ? '' : 'bare'} ${s && held === s.k ? 'lifted' : ''}" data-slot="${i}" ${s ? `data-art="${s.k}"` : ''}>${touched() ? `<em class="nr">${i + 1}</em>` : kbd(String(i + 1))}${s ? icon(s.k) : ''}<b>${s ? esc(s.n) : 'Nothing'}</b></button>`;
  const hands = () => {
    const w = b.weapon;
    const pic = weapon(w.k, `${w.t}, with a notch in it`);
    const rest = b.skills.filter((s) => s.art && s.slot == null);
    return [
      `<figure class="arm-lies" style="--r:${pic.ratio.toFixed(3)};--nx:${(pic.at[0] * 100).toFixed(1)}%;--ny:${(pic.at[1] * 100).toFixed(1)}%">${pic.svg}${b.weapon.notch === false ? '' : `<span class="notch"><svg viewBox="0 0 100 60" aria-hidden="true"><path pathLength="1" d="M62 5C30 0 6 12 5 31S28 56 55 55 97 44 95 26 76 3 46 8"/></svg></span><figcaption class="v-you">${lean(w.said ?? 'His. It stays.')}</figcaption>`}</figure>`,
      `<h2>${esc(w.t)}${w.plus ? ` <b>+${w.plus}</b>` : ''}</h2><p class="about">${lean(w.x)}</p>
      <p class="sums"><span>Attack <output>${w.atk}</output></span></p>
      ${w.own ? `<p class="own"><b>${esc(w.own[0])}</b> ${lean(w.own[1])}</p>` : ''}${pocket()}`,
      `<h4>Arts, and the keys they lie on</h4><div class="artkeys">${slots().map(cell).join('')}</div>
      <h4>${rest.length ? 'Learned, and on no key' : ''}</h4><div class="spare" data-spare>${rest.map((s) => `<button class="art ${held === s.k ? 'lifted' : ''}" data-art="${s.k}">${icon(s.k)}<b>${esc(s.n)}</b></button>`).join('')}</div>
      <p class="tell"></p>`,
    ];
  };

  const habits = () => {
    const all = b.skills;
    const line = (s) =>
      `<li tabindex="0" class="skill" data-skill="${s.k}" data-say="${attr(s.lvl > 2 ? 'As good as it gets. Oona could bind it.' : `Grows with good use. ${Math.round(s.use * 100)} per cent of the way.`)}">${icon(s.k)}<div><b>${esc(s.n)}</b><span class="lvl" aria-label="Level ${s.lvl}">${[1, 2, 3].map((n) => `<i class="${n <= s.lvl ? 'on' : ''}"${n === s.lvl + 1 ? ` style="--v:${s.use}"` : ''}></i>`).join('')}</span><small>${lean(s.x)}</small></div>${s.art && s.slot != null && !touched() ? kbd(String(s.slot + 1)) : ''}</li>`;
    const list = `<ul class="skills">${all.map(line).join('')}</ul>`;
    const none = `<p class="empty">${day ? 'Nothing to appraise yet.' : 'Nothing yet. Whatever you do often becomes one.'}</p>`;
    if (b.habits?.length)
      return ['', `<h4>${day ? 'Observed, this week' : 'What you do'}</h4><ul class="counted">${b.habits.map(([t, n]) => `<li><b>${esc(t)}</b>${tally(Math.min(n, 60))}<output>${n}</output></li>`).join('')}</ul>`, `<h4>${day ? 'What has come of it' : 'What it has made of you'}</h4>${all.length ? list : none}`];
    return ['', `<h4>${day ? 'What has come of your habits' : 'What you do often stays with you'}</h4>${all.length ? '' : none}<ul class="skills">${all.filter((_, i) => i % 2 === 0).map(line).join('')}</ul>`, `<h4>&nbsp;</h4><ul class="skills">${all.filter((_, i) => i % 2).map(line).join('')}</ul>`];
  };

  const seals = (o) => `<span class="dots" aria-hidden="true">${o.clauses.map((c) => `<i class="s-${c.s}"></i>`).join('')}</span>`;
  const oaths = () => {
    const all = b.oaths ?? [];
    if (!all.length) return ['', `<h4>${day ? 'Enclosures' : 'Oaths'}</h4><p class="empty">${day ? 'None enclosed.' : 'Nobody has sworn anything in your hearing yet.'}</p>`, ''];
    const o = all[(top = Math.min(top, all.length - 1))];
    const known = o.clauses.filter((c) => c.t).length;
    return [
      '',
      `<h4>${day ? 'Copies, as far as read' : 'Read so far'}</h4><ul class="index">${all.map((x, i) => `<li><button data-oath="${i}" data-pick class="${i === top ? 'sel' : ''}"><b>${esc(x.n)}</b><small>${esc(x.by)}</small>${seals(x)}</button></li>`).join('')}</ul>`,
      { deed: o, known },
    ];
  };

  const people = () => {
    const all = b.friends ?? [];
    const notes = b.notes ?? [];
    return [
      '',
      `<h4>${day ? 'To be informed in case of anything' : 'Whoever would come'}</h4>${all.length ? `<ul class="friends">${all.map(([k, n, times]) => `<li tabindex="0" data-say="${attr(times > 1 ? `${n} will be there on Friday, whatever it costs.` : `${n} remembers.`)}">${face(k, n)}<div><b>${esc(n)}</b><small>${upper(some(times, 'break'))} together</small></div></li>`).join('')}</ul>` : `<p class="empty">${day ? 'This field must not be left empty.' : 'Nobody yet. It is only Monday somewhere.'}</p>`}`,
      `<h4>${day ? 'Loose slips' : 'Notes'}</h4><div class="slips">${notes.map((n) => sticky('you', `<b>${esc(n.t)}</b>${lean(n.x)}`).outerHTML).join('') || '<p class="empty">No slips.</p>'}</div>`,
    ];
  };
  const DRAW = { you, hands, habits, oaths, people };

  /** Points that were spent since the book was opened. Those can be taken back. */
  const fresh = b.stats.map(() => 0);

  // ---------------------------------------------------------- The flap with the badge, by day

  const flap = () => {
    const [right = 0, wrong = 0] = b.cases ?? [];
    return `<div class="idcard"><span class="strap"></span><div class="plate"><header>Breach Notices</header>${face('you', b.badge)}<h2>${esc(b.badge)}</h2><p>Fourteenth floor</p><i class="bars"></i>${photoOf('you') ? '' : '<small>Photo to follow</small>'}</div></div>
      <dl class="slip"><dt>Cases</dt><dd>${right} right${wrong ? `, ${wrong} with help` : ''}</dd><dt>Pay</dt><dd>${b.pay} in the pocket</dd><dt>Goes by</dt><dd>${esc(b.name)}</dd><dt>After hours</dt><dd>${esc(upper(b.disc))}, level ${b.lvl}</dd></dl>
      ${b.titles?.length ? `<p class="hand said-of">${esc(b.titles.at(-1))}.</p>` : ''}`;
  };

  // ---------------------------------------------------------- Drawing them

  const explain = (t) => {
    const k = LEAVES[at][0];
    const more = k === 'you' && b.points ? [[touched() ? '+' : '\u2192', 'A', 'Spend'], ['\u2190', 'X', 'Take back']] : k === 'hands' && b.skills.some((s) => s.art) ? [['1', 'A', ''], ['4', 'A', 'Lay it on a key'], ['\u2190', 'X', 'Take it off']] : [];
    if (k === 'hands' && b.skills.some((s) => s.art)) more.splice(0, 2, ['1\u20134', 'A', 'Lay it on a key']);
    foot.innerHTML = `<span class="says">${t ? lean(t) : ''}</span>${feet(...more.map((m) => (m[0] === '\u2190' && k === 'hands' ? ['Backspace', 'X', m[2]] : m)), ['Esc', 'B', 'Close'])}`;
  };
  const draw = () => {
    const [k] = LEAVES[at];
    last = at;
    el.dataset.leaf = k;
    buttons.forEach((x, i) => {
      x.classList.toggle('sel', i === at);
      x.setAttribute('aria-current', i === at ? 'page' : 'false');
    });
    const [wide, left, right] = DRAW[k]();
    across.innerHTML = wide;
    one.innerHTML = left;
    if (typeof right === 'string') two.innerHTML = right;
    else two.replaceChildren(sheet(right.deed));
    if (day) {
      $('.flap').innerHTML = flap();
      $('.form').innerHTML = `<b>${LEAVES[at][2]}</b><span>Personnel, sheet ${at + 1} of ${LEAVES.length}</span>`;
    }
    explain('');
  };
  /** An oath, with the number of the case that has taught one each clause beside it, in one's own hand. */
  const sheet = (o) => {
    const d = deed({ kind: 'oath', title: o.n, sub: o.by, clauses: o.clauses });
    for (const c of o.clauses) {
      if (!c.case) continue;
      const li = d.querySelector(`li[data-n="${c.n}"]`);
      li.classList.add('taught');
      li.insertAdjacentHTML('beforeend', `<span class="hand by-you margin">case ${esc(c.case)}</span>`);
    }
    const box = make('hung scroll');
    box.append(d);
    return box;
  };

  // ---------------------------------------------------------- The two panes

  /** How far they stand apart: 1 where one sees oneself, 0 where there is something to read. */
  let gap = day ? 0 : at === 0 ? 1 : 0;
  let shown = -1;
  let line = null;
  const pane = () => {
    const [w, h] = [innerWidth, innerHeight];
    const key = `${w} ${h} ${gap.toFixed(3)}`;
    if (shown === key) return;
    shown = key;
    const mid = document.body.classList.contains('low') ? 0.45 : 0.468;
    if (line?.key !== `${w} ${h}`) line = { key: `${w} ${h}`, ...fracture(37, [w * (mid + 0.012), -12], [w * (mid - 0.012), h + 12], { jag: w * 0.017, bits: 9, twigs: 6, reach: h * 0.17 }) };
    // Narrow above, wide where one stands. Its edges are not quite alike, or it would look like a ribbon.
    const die = luck(8);
    const part = (side) => line.main.map(([x, y]) => [x + side * gap * w * (0.013 + 0.098 * ease(0.02, 0.6, y / h)) * (0.93 + 0.14 * die()), y]);
    const [a, c] = [part(-1), part(1)];
    const beam = (edge, off) => `${points(edge)} ${points([...edge].reverse().map(([x, y]) => [x + off, y]))}`;
    const twig = (t) => {
      const i = line.main.findIndex((p) => p[0] === t[0][0] && p[1] === t[0][1]);
      const left = t[2][0] < t[0][0];
      const by = i < 0 ? 0 : (left ? a : c)[i][0] - line.main[i][0];
      return `<polyline class="twig" points="${points(t.map(([x, y]) => [x + by, y]))}"/>`;
    };
    glass.setAttribute('viewBox', `0 0 ${w} ${h}`);
    glass.innerHTML = `<defs><linearGradient id="bk-l" x1="0" y1="0" x2="0" y2="${h}" gradientUnits="userSpaceOnUse"><stop offset=".05" stop-color="rgb(var(--cyan))" stop-opacity=".25"/><stop offset=".4" stop-color="rgb(var(--cyan))"/><stop offset=".8" stop-color="rgb(var(--violet))"/><stop offset="1" stop-color="rgb(var(--violet))" stop-opacity=".3"/></linearGradient></defs>
      <polygon class="left" points="-12,-12 ${points(a)} -12,${h + 12}"/><polygon class="right" points="${w + 12},-12 ${points(c)} ${w + 12},${h + 12}"/>
      ${line.twigs.map(twig).join('')}<polyline class="glow" points="${points(a)}"/><polyline class="glow" points="${points(c)}"/>
      ${gap > 0.02 ? `<polygon class="thick" points="${beam(a, w * 0.0042 * gap)}"/><polygon class="thick" points="${beam(c, w * -0.0042 * gap)}"/>` : ''}<polyline class="edge" points="${points(a)}"/><polyline class="edge" points="${points(c)}"/>`;
  };

  // ---------------------------------------------------------- Turning them

  const turn = (to, by = 0) => {
    if (to === at) return;
    at = to;
    held = null;
    app.sound.play(day ? 'paper' : 'glass', 0.5);
    draw();
    if (by && !still()) {
      el.style.setProperty('--by', by);
      for (const x of [one, two, across]) replay(x, 'turned');
    }
    if (!touched() && !el.querySelector('.leaves')?.contains(document.activeElement)) {
      const first = one.querySelector('[tabindex="0"], button') ?? two.querySelector('[tabindex="0"], button');
      (at === 0 ? two.querySelector('[data-stat]') : first)?.focus({ preventScroll: true });
      if (!first && at !== 0) buttons[at].focus({ preventScroll: true });
    }
  };
  const renew = () => {
    b = ui.ask('book') ?? b;
    again(el, draw);
  };
  /** Spends a point, or takes one back. The numbers it changes run to where they belong. */
  const spend = (i, more) => {
    if (!ui.ask(`book ${more ? 'stat' : 'unstat'} ${i}`)) return void app.sound.play('deny', 0.4);
    fresh[i] += more ? 1 : -1;
    const was = b;
    b = ui.ask('book') ?? b;
    again(el, draw);
    for (const out of el.querySelectorAll('[data-sum]')) {
      out.now = was[out.dataset.sum];
      run(out, b[out.dataset.sum]);
      if (was[out.dataset.sum] !== b[out.dataset.sum]) out.parentElement.classList.add('grew');
    }
    replay(el.querySelector(`[data-stat="${i}"] output`), 'hops');
    app.sound.play(more ? 'pick' : 'next', 0.7);
  };
  /** Lays an art on a key, or takes it off. */
  const lay_ = (k, slot) => {
    const ok = ui.ask(slot == null ? `book art ${k}` : `book art ${k} ${slot + 1}`);
    held = null;
    app.sound.play(ok ? (slot == null ? 'next' : 'lock') : 'deny', 0.6);
    renew();
    el.querySelector(slot == null ? `.art[data-art="${k}"]` : `[data-slot="${slot}"]`)?.focus({ preventScroll: true });
  };
  const lift = (k) => {
    held = held === k ? null : k;
    app.sound.play('pick', 0.5);
    again(el, draw);
    if (held) explain(touched() ? 'Now tap the place where it belongs.' : 'And where to? Choose a place, or press its number.');
  };

  el.addEventListener('click', (e) => {
    if (drag.done) return;
    const x = e.target.closest('button');
    if (!x) return;
    const d = x.dataset;
    if (d.leaf) turn(LEAVES.findIndex((l) => l[0] === d.leaf), 1);
    else if (d.more ?? d.less) {
      if (!touched()) x.closest('li').focus({ preventScroll: true });
      spend(+(d.more ?? d.less), d.more !== undefined);
    } else if (d.oath) {
      if (+d.oath === top) return;
      top = +d.oath;
      app.sound.play('paper', 0.4);
      again(el, draw);
      if (!still()) replay(two, 'turned');
    } else if (d.slot) {
      if (held) lay_(held, +d.slot);
      else if (d.art) lift(d.art);
      else app.sound.play('deny', 0.3);
    } else if (d.art) lift(d.art);
  });
  el.addEventListener('focusin', (e) => {
    const x = e.target;
    const s = x.dataset.art && b.skills.find((k) => k.k === x.dataset.art);
    const tell = el.querySelector('.tell');
    if (tell) tell.innerHTML = s ? `<b>${esc(s.n)}.</b> ${lean(s.x)}${s.wait ? ` <span>Back after ${s.wait} seconds.</span>` : ''}` : '';
    if (!held) explain(x.dataset.say ?? '');
  });

  // An art can also be carried there, with a mouse or a finger.
  const drag = { k: null, ghost: null, done: false, at: [0, 0] };
  const drop = () => {
    drag.ghost?.remove();
    drag.k = drag.ghost = null;
    el.querySelector('.artkey.over')?.classList.remove('over');
  };
  const over = (e) => document.elementsFromPoint(e.clientX, e.clientY).find((x) => x.closest?.('[data-slot]'))?.closest('[data-slot]');
  el.addEventListener('pointerdown', (e) => {
    drag.done = false;
    const x = e.target.closest?.('[data-art]');
    if (x && e.button === 0) Object.assign(drag, { k: x.dataset.art, at: [e.clientX, e.clientY], from: x.dataset.slot });
  });
  el.addEventListener('pointermove', (e) => {
    if (!drag.k) return;
    if (!drag.ghost) {
      if (Math.hypot(e.clientX - drag.at[0], e.clientY - drag.at[1]) < 9) return;
      drag.ghost = make('ghost', icon(drag.k));
      el.append(drag.ghost);
      el.setPointerCapture?.(e.pointerId);
      app.sound.play('pick', 0.4);
    }
    drag.ghost.style.translate = `${e.clientX}px ${e.clientY}px`;
    const to = over(e);
    el.querySelectorAll('.artkey').forEach((s) => s.classList.toggle('over', s === to));
  });
  for (const t of ['pointerup', 'pointercancel'])
    el.addEventListener(t, (e) => {
      if (!drag.ghost) return void (drag.k = null);
      const { k, from } = drag;
      const to = t === 'pointerup' && over(e);
      drop();
      drag.done = true;
      setTimeout(() => (drag.done = false), 60);
      if (to) lay_(k, +to.dataset.slot);
      // Whoever carries it off its key and lets go of it somewhere has taken it off.
      else if (from !== undefined && t === 'pointerup') lay_(k, null);
    });

  draw();
  if (!day) pane();
  app.sound.play(day ? 'paper' : 'book', 0.6);

  return {
    el,
    also: ['book'],
    focus: () => (at === 0 ? two.querySelector('[data-stat]') : buttons[at])?.focus({ preventScroll: true }),
    step(dt) {
      if (day) return;
      const to = at === 0 ? 1 : 0;
      if (gap !== to) gap = still() ? to : clamp(gap + Math.sign(to - gap) * dt * 3.6);
      pane();
    },
    // X, on a gamepad: the opposite of A.
    pad(i) {
      if (i !== 2) return false;
      const x = document.activeElement;
      if (x?.dataset.stat) spend(+x.dataset.stat, false);
      else if (x?.dataset.slot && x.dataset.art) lay_(x.dataset.art, null);
      else return false;
      return true;
    },
    key(e, act) {
      const x = document.activeElement;
      const by = { KeyQ: -1, KeyE: 1 }[e.code];
      if (by) {
        turn((at + by + LEAVES.length) % LEAVES.length, by);
        return true;
      }
      if (x?.dataset.stat) {
        const more = { ArrowRight: true, Enter: true, NumpadEnter: true, Space: true, ArrowLeft: false, Backspace: false }[e.code] ?? { right: true, left: false }[act];
        if (more === undefined) return false;
        e.preventDefault();
        spend(+x.dataset.stat, more);
        return true;
      }
      const n = /^(?:Digit|Numpad)([1-9])$/.exec(e.code)?.[1] ?? /^art([1-9])$/.exec(act ?? '')?.[1];
      const art = held ?? x?.dataset.art;
      if (n && art && +n <= (b.slots ?? 4)) {
        lay_(art, +n - 1);
        return true;
      }
      if (e.code === 'Backspace' && x?.dataset.slot && x.dataset.art) {
        lay_(x.dataset.art, null);
        return true;
      }
      if (e.code === 'Escape' && held) {
        lift(held);
        explain('');
        return true;
      }
      return false;
    },
    close() {
      drop();
      ui.ask('book done');
    },
  };
}
