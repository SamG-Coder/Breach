// The bindery. One's habits stand on a shelf as books, and Oona makes one out of two: with a needle, thread, a press that
// was built for heavier things, and a typewriter. There is no way back, and she says so, twice. What comes of it gets its
// name last, letter by letter, because somebody who has been at the office all day has to type it.
import { fit, frame } from '../balloon.js';
import { luck } from '../crack.js';
import { face } from '../faces.js';
import { hand } from '../hand.js';
import { icon } from '../icons.js';
import { touched } from '../keys.js';
import { attr, calm, clamp, ease, esc, feet, lean, make, replay, shut } from '../parts.js';

const INK = '#14151f';
/** Bookbinder's cloth. The same habit always gets the same. */
const CLOTH = ['#a8462c', '#2f6f73', '#c4912c', '#5b4a86', '#51703f', '#8b3d5a', '#35507f', '#7d5a36'];
const cloth = (k) => CLOTH[[...k].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 11) % CLOTH.length];
/** She has never been to an office. This is what she makes of the names, unless the core has something better. */
const REMARKS = {
  replyall: 'I don\u2019t know what it means. I would keep it away from the others.',
  permylast: 'It says that it has said so before.',
  outofoffice: 'There is nobody in this one. I looked.',
  carboncopy: 'I have bound one. There are two.',
  harddeadline: 'Open it at the end. And stand back.',
  longweekend: 'The only book I ever bound that yawned.',
};
const SURE = ['Two into one. It can\u2019t be undone. I say that to everybody.', 'Nobody ever listens. Well?'];

const line = (w = 3) => `stroke="${INK}" stroke-width="${w}" stroke-linejoin="round" stroke-linecap="round"`;
const pic = (k, x, y, s, fill) => `<g transform="translate(${x} ${y}) scale(${s / 24})" fill="${fill}" class="gilt">${icon(k).replace(/^<svg[^>]*>|<\/svg>$/g, '')}</g>`;
/** Darker, for the side that lies in the shade. */
const shade = (d, a = 0.22) => `<path d="${d}" fill="${INK}" opacity="${a}"/>`;

/** As it stands on the shelf: thicker with every level, and a gold band for each. Long names take two lines. */
const spine = (s, high) => {
  const w = [0, 44, 56, 70][s.lvl] ?? 70;
  const mid = w / 2 + 2;
  const foot = high - 10;
  const c = cloth(s.k);
  const two = s.of ? cloth(s.of[1]) : null;
  const words = s.n.split(' ');
  const cut = s.n.length > 9 && words.length > 1 ? words.reduce((best, _, i) => (i && Math.abs(words.slice(0, i).join(' ').length - s.n.length / 2) < Math.abs(words.slice(0, best).join(' ').length - s.n.length / 2) ? i : best), 1) : 0;
  const lines = cut ? [words.slice(0, cut).join(' '), words.slice(cut).join(' ')] : [s.n];
  const size = Math.min(18, (high - 88) / (0.53 * Math.max(...lines.map((x) => x.length))));
  const type = (t, i) => `<text transform="translate(${mid - 6 + (lines.length - 1) * (9 - i * 18)} 48) rotate(90)" style="font:700 ${size.toFixed(1)}px var(--f-cond)" fill="#fbf3de">${esc(t)}</text>`;
  const all = `M2 10Q${mid} 2 ${w + 2} 10V${foot}Q${mid} ${foot + 8} 2 ${foot}Z`;
  return `<svg class="spine" viewBox="0 0 ${w + 4} ${high}" style="--w:${((w + 4) / high).toFixed(4)}" aria-hidden="true"><path d="${all}" fill="${c}"/>${two ? `<path d="M${mid} 6L${mid - 6} ${high * 0.27} ${mid + 5} ${high * 0.5} ${mid - 5} ${high * 0.75} ${mid + 1} ${foot + 4}Q${w - 6} ${foot + 4} ${w + 2} ${foot}V10Q${w - 6} 5 ${mid} 6Z" fill="${two}"/>` : ''}${shade(`M${w * 0.72} 5Q${w - 4} 7 ${w + 2} 10V${foot}Q${w - 4} ${foot + 3} ${w * 0.72} ${foot + 5}Z`)}<path d="M8 14V${foot - 4}" stroke="#fff" stroke-width="3" opacity=".3"/>
    ${Array.from({ length: s.lvl }, (_, i) => `<path d="M3 ${foot - 14 - i * 9}Q${mid} ${foot - 8 - i * 9} ${w + 1} ${foot - 14 - i * 9}" fill="none" stroke="#e8bd55" stroke-width="4"/>`).join('')}${pic(s.k, mid - 13, 14, 26, '#f0d28a')}${lines.map(type).join('')}<path d="${all}" fill="none" ${line(3)}/></svg>`;
};
/** And as it lies on the table: a cover with corners, and the pages that somebody has filled. */
const cover = (s) => {
  const c = cloth(s.k);
  const words = s.n.split(' ');
  return `<svg class="cover" viewBox="0 0 176 226" aria-hidden="true"><path d="M20 16H164V218H20Z" fill="#efe4c8" ${line()}/><path d="M160 22V214M155 22V214M26 212H160" stroke="#b9aa86" stroke-width="2"/>
    <path d="M6 6H150Q158 6 158 14V204Q158 212 150 212H6Z" fill="${c}"/>${shade('M118 6H150Q158 6 158 14V204Q158 212 150 212H96Z', 0.16)}${shade('M6 6H26V212H6Z', 0.26)}<path d="M36 18H146V200H36Z" fill="none" stroke="#e8bd55" stroke-width="2.600"/>
    <path d="M158 40V14Q158 6 150 6H124ZM158 178V204Q158 212 150 212H124Z" fill="#e8bd55" ${line(2.4)}/>${pic(s.k, 91 - 32, 40, 64, '#f0d28a')}${words.map((w, i) => `<text x="91" y="${142 + i * 23}" text-anchor="middle" style="font:700 ${Math.min(22, 200 / Math.max(6, w.length))}px var(--f-cond)" fill="#fbf3de">${esc(w)}</text>`).join('')}<path d="M6 6H150Q158 6 158 14V204Q158 212 150 212H6Z" fill="none" ${line()}/></svg>`;
};
/** What was two: both cloths, and the seam between them. It lies with its back towards us, for the label. */
const back = (a, b) => {
  const [c, d] = [cloth(a), cloth(b)];
  return `<svg class="back" viewBox="0 0 800 190" aria-hidden="true"><path d="M14 26H786V176H14Z" fill="#efe4c8" ${line(4)}/><path d="M22 34H778M22 168H778" stroke="#b9aa86" stroke-width="3"/><path d="M6 14Q400 2 794 14V180Q400 192 6 180Z" fill="${c}"/><path d="M412 8L392 62 416 104 388 150 402 186Q620 187 794 180V14Q610 7 412 8Z" fill="${d}"/>${shade('M6 132Q400 146 794 132V180Q400 192 6 180Z', 0.24)}<path d="M20 26Q400 14 780 26" fill="none" stroke="#fff" stroke-width="5" opacity=".28"/>
    ${[52, 88, 712, 748].map((x) => `<path d="M${x} 11V183" stroke="#e8bd55" stroke-width="7"/>`).join('')}${pic(a, 98, 62, 64, '#f0d28a')}${pic(b, 638, 62, 64, '#f0d28a')}
    <path d="M412 8L392 62 416 104 388 150 402 186" fill="none" stroke="${INK}" stroke-width="3.400"/><path d="M399 26l18 8M389 52l18 8M396 82l20-4M404 112l18-8M386 140l20 4M389 166l18-6" stroke="#c22d1c" stroke-width="5" stroke-linecap="round"/><path d="M6 14Q400 2 794 14V180Q400 192 6 180Z" fill="none" ${line(4.4)}/></svg>`;
};
/** It used to press something else. Nobody asks what. */
const press = () => {
  const iron = '#3d4c4e';
  const lite = '#5d7072';
  const turns = Array.from({ length: 13 }, (_, i) => `M194 ${-66 + i * 28}L226 ${-54 + i * 28}`).join('');
  return `<svg class="press" viewBox="0 0 420 560" aria-hidden="true"><path d="M26 500H394V540H26Z" fill="${iron}" ${line(4)}/>${shade('M300 500H394V540H270Z')}<path d="M34 508H380" stroke="${lite}" stroke-width="6"/><path d="M52 540H92L84 560H44ZM328 540H368L376 560H336Z" fill="${iron}" ${line(4)}/>
    <path d="M46 500V130C46 70 120 34 210 34S374 70 374 130V500H334V140C334 104 280 78 210 78S86 104 86 140V500Z" fill="${iron}" ${line(4)}/>${shade('M334 500V140C334 104 280 78 210 78V34C300 34 374 70 374 130V500Z', 0.2)}<path d="M56 490V134C58 84 126 46 200 44" fill="none" stroke="${lite}" stroke-width="6"/><path d="M66 480V150M354 480V150" stroke="#d9a441" stroke-width="3"/><path d="M132 66q14 24 0 40M288 66q-14 24 0 40" fill="none" stroke="#d9a441" stroke-width="3"/>
    <g class="ram"><path d="M194-92H226V280H194Z" fill="#9aa3b4" ${line(3.6)}/><path d="${turns}" stroke="${INK}" stroke-width="3"/><path d="M212-92H226V280H212Z" fill="${INK}" opacity=".2"/>
      <g transform="translate(210 -72)"><ellipse rx="112" ry="20" fill="none" stroke="${INK}" stroke-width="20"/><ellipse rx="112" ry="20" fill="none" stroke="#d9a441" stroke-width="12"/><path d="M-106 0H106M0-18V18" stroke="${INK}" stroke-width="14"/><path d="M-106 0H106M0-18V18" stroke="#d9a441" stroke-width="7"/><circle r="16" fill="#d9a441" ${line(3.4)}/></g>
      <path d="M150 270H270L282 296H138Z" fill="${lite}" ${line(4)}/><path d="M92 296H328V334H92Z" fill="${iron}" ${line(4)}/>${shade('M250 296H328V334H250Z')}<path d="M100 304H318" stroke="${lite}" stroke-width="6"/></g>
    <path d="M168 34H252L240 86H180Z" fill="${iron}" ${line(4)}/><path d="M178 44H240" stroke="${lite}" stroke-width="5"/></svg>`;
};
/** Glue, thread, shears, and the crumbs of other people's sentences. */
const tools = () =>
  `<svg class="tools" viewBox="0 0 520 150" aria-hidden="true"><g transform="translate(16 20)"><path d="M10 40H90V112Q90 122 80 122H20Q10 122 10 112Z" fill="#8d8a90" ${line()}/><path d="M4 30H96V44H4Z" fill="#a9a6ac" ${line()}/><path d="M14 30C18 18 40 20 50 22S84 18 86 30Z" fill="#f1dfae" ${line(2.6)}/><path d="M58 24L86-28 96-22 72 28Z" fill="#c99a62" ${line()}/><path d="M24 66H76V92H24Z" fill="#fbf3de" ${line(2.4)}/><text x="50" y="85" text-anchor="middle" style="font:700 17px var(--f-type)" fill="${INK}">GLUE</text></g>
    <g transform="translate(150 62)"><ellipse cx="40" cy="74" rx="38" ry="10" fill="#b58a58" ${line()}/><path d="M12 18H68V70Q40 80 12 70Z" fill="#c22d1c" ${line()}/><path d="M12 28Q40 38 68 28M12 38Q40 48 68 38M12 48Q40 58 68 48M12 58Q40 68 68 58" fill="none" stroke="#8a1c10" stroke-width="2.600"/><ellipse cx="40" cy="16" rx="38" ry="10" fill="#d0a56c" ${line()}/><ellipse cx="40" cy="15" rx="9" ry="3" fill="${INK}"/></g>
    <g transform="translate(286 108) rotate(-7)"><path d="M56 6L196-18 200-12 60 16ZM56 18L198 22 198 28 56 26Z" fill="#b3bccd" ${line()}/><circle cx="66" cy="16" r="5" fill="${INK}"/><path d="M60 8C40-22 6-22 4 0S34 20 58 14ZM60 22C44 22 10 26 12 44S50 48 62 26Z" fill="none" stroke="${INK}" stroke-width="15"/><path d="M60 8C40-22 6-22 4 0S34 20 58 14ZM60 22C44 22 10 26 12 44S50 48 62 26Z" fill="none" stroke="#c22d1c" stroke-width="8"/></g></svg>`;

/** The way of the needle: over the joint and under it, and once round at the end. */
const STITCH = 'M-70 34C-40 20-10 20 12 34S30 62 0 62-34 78-12 88 32 98 14 116-34 128-14 142 32 152 14 170-34 182-14 196 34 204 20 224-60 236-84 210';

export default function bind(ui) {
  const { app } = ui;
  let d = ui.ask('bind');
  if (!d) return null;
  const still = () => calm.matches || !!app.settings.still;
  /** Which two, and how far we are: `choose sure work done`. */
  let two = [];
  let stage = 'choose';
  let made = null;
  const el = make(
    'bindery',
    `<header><h1>The Bindery</h1></header><div class="speaks">${face('oona', 'Oona')}<div class="voice v-people">${frame('people')}<span class="who tag">Oona</span><p></p></div></div>
    <div class="about-it" aria-live="polite"></div>
    <div class="stage"><div class="shelf"><div class="row"></div><i class="plank-of"></i></div><div class="desk-of"></div>${tools()}<div class="behind-press"></div>
      <div class="press-box">${press()}</div><div class="place a"></div><div class="place b"></div>
      <svg class="sewing" viewBox="-100 0 200 250" aria-hidden="true"><path class="yarn" pathLength="1" d="${STITCH}"/><g class="needle"><path d="M-64 0L0-3.600 6 0 0 3.600Z" fill="#dfe5ef" stroke="${INK}" stroke-width="2"/><ellipse cx="-54" cy="0" rx="4" ry="1.300" fill="${INK}"/></g></svg>
      <div class="scraps" aria-hidden="true"></div>
      <div class="result"><div class="carriage"></div><i class="guide" aria-hidden="true"></i></div></div>${shut}`
  );
  const $ = (s) => el.querySelector(s);
  const [words, about, row, sewing, yarn, needle, carriage, scraps] = [$('.voice > p'), $('.about-it'), $('.shelf .row'), $('.sewing'), $('.yarn'), $('.needle'), $('.carriage'), $('.scraps')];
  const places = [$('.place.a'), $('.place.b')];
  const of = (k) => d.skills.find((s) => s.k === k);
  const pair = (a, b) => d.pairs.find((p) => (p.a === a && p.b === b) || (p.a === b && p.b === a));
  /** What would go with it, or with anything if nothing lies there yet. */
  const fitsWith = (k) => (two.length ? two[0] !== k && pair(two[0], k)?.ok : d.pairs.some((p) => p.ok && (p.a === k || p.b === k)));

  const say = (t) => {
    words.innerHTML = lean(t);
    const v = words.parentElement;
    fit(v, { to: [v.getBoundingClientRect().left - 60, v.getBoundingClientRect().top + v.offsetHeight * 0.55] });
    replay(v, 'speaks-up');
  };
  /** Why not. */
  const why = (s) => (s.lvl < 3 ? `Too thin. Level ${s.lvl}, and it takes three.` : two.length ? `It wouldn\u2019t get on with ${of(two[0]).n}.` : 'Nothing here goes with it. Yet.');

  // ---------------------------------------------------------- What there is

  const shelf = () => {
    const has = row.contains(document.activeElement) && document.activeElement.dataset.book;
    row.innerHTML = d.skills.map((s) => `<button class="book-of ${two.includes(s.k) ? 'gone-out' : fitsWith(s.k) ? 'fits' : 'thin'}" data-book="${s.k}" aria-label="${attr(`${s.n}, level ${s.lvl}`)}">${spine(s, document.body.classList.contains('low') ? 180 : 214)}</button>`).join('');
    if (has) row.querySelector(`[data-book="${has}"]`)?.focus({ preventScroll: true });
  };
  const tell = (s = null) => {
    const p = two.length === 2 ? pair(...two) : null;
    if (stage === 'done') {
      const m = made;
      about.innerHTML = `<h2>${icon(m.k)}${esc(m.n)}</h2><p class="does">${lean(m.x)}</p><p class="instead">Instead of ${esc(m.from[0])} and ${esc(m.from[1])}.</p><button class="deal" data-go="take">Take it</button>${feet(['Enter', 'A', 'Take it'])}`;
      return;
    }
    if (p) {
      about.innerHTML = `<h2>${p.known ? `${icon(p.k)}${esc(p.n)}` : 'Nobody knows'}</h2><p class="does">${p.known ? lean(p.x) : 'These two have never been in one cover. She is curious, too.'}</p>
        <button class="deal ${stage === 'sure' ? 'sure' : ''}" data-go="${stage === 'sure' ? 'yes' : 'bind'}">${stage === 'sure' ? 'Yes. Both of them.' : 'Bind them'}</button>${feet(['Enter', 'A', stage === 'sure' ? 'Yes' : 'Bind them'], ['Esc', 'B', stage === 'sure' ? 'No, wait' : 'Put it back'])}`;
      return;
    }
    const can = s && fitsWith(s.k);
    const with_ = s && two.length && can ? pair(two[0], s.k) : null;
    about.innerHTML = s
      ? `<h2>${icon(s.k)}${esc(s.n)}</h2><p class="does">${lean(s.x)}</p><p class="instead">${two.includes(s.k) ? 'It lies on the table.' : !can ? why(s) : with_ ? (with_.known ? `With ${esc(of(two[0]).n)}: ${esc(with_.n)}.` : `With ${esc(of(two[0]).n)}: nobody knows.`) : 'Worn enough to be bound.'}</p>${feet(['Enter', 'A', two.length ? 'And this one' : 'This one'], ['Esc', 'B', two.length ? 'Put it back' : 'Go'])}`
      : `<p class="does">${two.length ? 'And a second one.' : 'Take one from the shelf.'}</p>`;
  };
  const lay = () => {
    places.forEach((p, i) => {
      const s = two[i] && of(two[i]);
      if (p.of === (s?.k ?? '')) return;
      p.of = s?.k ?? '';
      p.innerHTML = s ? cover(s) : `<span class="empty-place">${hand(['one', 'and one more'][i])}</span>`;
      if (s) replay(p, 'laid-down');
    });
    el.classList.toggle('both', two.length === 2);
  };
  const go = (to) => {
    stage = to;
    el.dataset.stage = to;
  };

  const take = (k) => {
    const s = of(k);
    if (!s || stage !== 'choose') return;
    if (two.includes(k)) {
      two = two.filter((x) => x !== k);
      app.sound.play('paper', 0.5);
    } else if (two.length === 2 || !fitsWith(k)) {
      app.sound.play('deny', 0.5);
      replay(row.querySelector(`[data-book="${k}"]`), 'no-no');
      return;
    } else {
      two.push(k);
      app.sound.play(app.sound.sounds.has('book_down') ? 'book_down' : 'step_wood', 0.8);
    }
    lay();
    shelf();
    tell(s);
    if (two.length === 2 && !touched()) about.querySelector('.deal')?.focus({ preventScroll: true });
    else if (two.length === 1 && !touched()) row.querySelector('.fits')?.focus({ preventScroll: true });
  };
  /** One step back. False if there is none. */
  const undo = () => {
    if (stage === 'sure') {
      go('choose');
      say(d.said ?? SURE[0]);
      tell();
      about.querySelector('.deal')?.focus({ preventScroll: true });
    } else if (stage === 'choose' && two.length) {
      const k = two.pop();
      lay();
      shelf();
      tell(of(k));
      if (!touched()) row.querySelector(`[data-book="${k}"]`)?.focus({ preventScroll: true });
    } else return false;
    app.sound.play('paper', 0.4);
    return true;
  };

  // ---------------------------------------------------------- Needle, thread, press

  let t = 0;
  let cues = [];
  const after = (list) => {
    t = 0;
    cues = list;
  };
  /** Everything that was still to come, now. */
  const hurry = () => {
    for (const [, f] of cues.splice(0)) f(true);
  };
  /** How far the needle has got. */
  const sew = (k) => {
    const len = yarn.getTotalLength();
    const p = yarn.getPointAtLength(len * k);
    const q = yarn.getPointAtLength(Math.max(0, len * k - 5));
    needle.setAttribute('transform', `translate(${p.x.toFixed(1)} ${p.y.toFixed(1)}) rotate(${((Math.atan2(p.y - q.y, p.x - q.x) * 180) / Math.PI).toFixed(1)})`);
    yarn.style.strokeDashoffset = (1 - k).toFixed(4);
  };
  let stitch = -1;
  /** The letters of both old names, which nobody needs any more. */
  const crumble = (names) => {
    const die = luck(names.join('').length * 7);
    const all = [...names.join('').replace(/ /g, '')];
    scraps.innerHTML = all.map((c, i) => `<b style="--x:${((die() - 0.5) * 34).toFixed(1)}rem;--y:${(-3 - die() * 13).toFixed(1)}rem;--r:${((die() - 0.5) * 500).toFixed(0)}deg;--d:${(i * 0.012).toFixed(3)}s">${esc(c)}</b>`).join('');
  };
  const type = (quick, name) => {
    const out = [...name];
    const at = [];
    let when = 0.35;
    out.forEach((c, i) => {
      // Whoever types it stops where the joke is.
      if (c === ' ') when += name.lastIndexOf(' ') === i ? 1.05 : 0.34;
      else at.push([when, i]);
      when += 0.135 + (i % 3) * 0.02;
    });
    const label = carriage.querySelector('.label-of b');
    const push = (n) => carriage.style.setProperty('--n', n);
    const letters = [...label.children];
    const finish = () => {
      el.classList.add('home');
      push(out.length / 2);
      go('done');
      say(made.said ?? REMARKS[made.k] ?? 'There. Mind the glue.');
      tell();
      shelf();
      if (!touched()) about.querySelector('.deal')?.focus({ preventScroll: true });
    };
    if (quick) {
      letters.forEach((x) => x.classList.add('typed'));
      return finish();
    }
    after([
      ...at.map(([s, i]) => [s, (fast) => {
        letters[i].classList.add('typed');
        push(i + 1);
        if (!fast) replay($('.guide'), 'strikes');
        if (!fast) app.sound.play(app.sound.sounds.has('type') ? 'type' : 'tally', 0.7, 0, 0.94 + ((i * 7) % 5) * 0.03);
      }]),
      [when + 0.3, (fast) => {
        if (!fast) app.sound.play(app.sound.sounds.has('type_bell') ? 'type_bell' : 'ding', 0.6);
      }],
      [when + 0.6, (fast) => {
        // The bell has rung, and the carriage goes home.
        el.classList.add('home');
        push(out.length / 2);
        if (!fast) app.sound.play(app.sound.sounds.has('carriage') ? 'carriage' : 'lever', 0.6);
      }],
      [when + 1.25, finish],
    ]);
  };
  const work = () => {
    const p = pair(...two);
    const from = two.map((k) => of(k).n);
    const [a, b] = two;
    go('work');
    about.innerHTML = '<p class="does">\u2026</p>';
    say(two.length ? 'Hold still. Not you.' : '');
    stitch = -1;
    after([
      [0.05, () => el.classList.add('close-up')],
      [0.5, () => el.classList.add('sews')],
      [2.85, () => el.classList.remove('sews')],
      [2.95, (fast) => {
        el.classList.add('goes-in');
        if (!fast) app.sound.play('step_wood', 0.6);
      }],
      [3.55, (fast) => {
        const now = ui.ask(`bind make ${p.k}`);
        if (now === false || now === null) {
          // Somebody has changed their mind, and it was not us.
          el.classList.remove('close-up', 'sews', 'goes-in');
          cues = [];
          go('choose');
          app.sound.play('deny');
          say('It won\u2019t hold. Odd.');
          return tell();
        }
        d = now === true ? ui.ask('bind') ?? d : now;
        const s = of(p.k) ?? {};
        made = { k: p.k, n: s.n ?? p.n, x: s.x ?? p.x, said: d.made?.said, from, of: [a, b] };
        if (s.k) s.of = [a, b];
        crumble(from);
        el.classList.add('down');
        if (!fast) {
          app.sound.play(app.sound.sounds.has('press') ? 'press' : 'stomp', 1);
          app.sound.play('thud', 0.8);
          replay(el, 'jolts');
        }
      }],
      [4.6, (fast) => {
        el.classList.add('up-again');
        // The name is there from the beginning, only that nobody has hit the keys yet.
        carriage.innerHTML = `${back(a, b)}<span class="label-of"><b>${[...made.n].map((c) => `<i>${c === ' ' ? '&nbsp;' : esc(c)}</i>`).join('')}</b></span>`;
        carriage.style.setProperty('--n', 0);
        carriage.style.setProperty('--of', [...made.n].length);
        if (!fast) app.sound.play('lever', 0.5);
      }],
      // For a moment nobody says anything.
      [5.6, () => {
        two = [];
        el.classList.add('shows');
      }],
      [6.4, (fast) => type(fast, made.n)],
    ]);
  };

  el.addEventListener('click', (e) => {
    if (stage === 'work') return hurry();
    const x = e.target.closest('button');
    const at = e.target.closest('.place');
    if (x?.dataset.book) return take(x.dataset.book);
    if (at?.of && stage === 'choose') return take(at.of);
    const what = x?.dataset.go;
    if (what === 'bind') {
      go('sure');
      say(SURE[1]);
      tell();
      app.sound.play(app.sound.sounds.has('needle') ? 'needle' : 'glint', 0.6);
      if (!touched()) about.querySelector('.deal')?.focus({ preventScroll: true });
    } else if (what === 'yes') work();
    else if (what === 'take') {
      // There may be another pair. If not, that was it.
      if (!d.pairs.some((p) => p.ok)) return ui.done();
      el.classList.remove('close-up', 'sews', 'goes-in', 'down', 'up-again', 'shows', 'home');
      const { k } = made;
      made = null;
      go('choose');
      lay();
      shelf();
      tell();
      replay(row.querySelector(`[data-book="${k}"]`), 'joins');
      app.sound.play(app.sound.sounds.has('book_down') ? 'book_down' : 'step_wood', 0.7);
      say('Another? I still have thread.');
      if (!touched()) row.querySelector('.fits')?.focus({ preventScroll: true });
    }
  });
  el.addEventListener('focusin', (e) => {
    const k = e.target.dataset?.book;
    if (!k || stage !== 'choose' || two.length === 2) return;
    tell(of(k));
  });

  /** The table is as large as the room beside the words allows. */
  const size = () => {
    const u = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
    const [wide, high, beside] = document.body.classList.contains('low') ? [44, 30.8, 22.4] : [63, 54, 33];
    el.style.setProperty('--k', Math.min(1.05, (innerWidth / u - beside) / wide, innerHeight / u / high).toFixed(3));
    const v = words.parentElement.getBoundingClientRect();
    fit(words.parentElement, { to: [v.left - 60, v.top + v.height * 0.55] });
  };
  go('choose');
  lay();
  shelf();
  tell();
  requestAnimationFrame(() => {
    size();
    say(d.said ?? SURE[0]);
  });
  addEventListener('resize', size);
  sew(0);

  return {
    el,
    focus: () => (row.querySelector('.fits') ?? row.firstElementChild)?.focus({ preventScroll: true }),
    step(dt) {
      if (stage !== 'work') return;
      t += still() ? dt * 1.6 : dt;
      while (cues.length && cues[0][0] <= t) cues.shift()[1](false);
      if (!el.classList.contains('sews')) return;
      const k = ease(0.5, 2.75, t);
      sew(k);
      const n = Math.floor(k * 9);
      if (n !== stitch) {
        stitch = n;
        app.sound.play(app.sound.sounds.has('thread') ? 'thread' : n % 2 ? 'stab' : 'whoosh', 0.28, 0, 1.5);
      }
    },
    key(e) {
      if (stage === 'work') {
        if (!e.repeat && ['Enter', 'NumpadEnter', 'Space', 'Escape', 'KeyE'].includes(e.code)) hurry();
        e.preventDefault();
        return true;
      }
      if (e.code === 'Escape' || e.code === 'Backspace') return undo();
      return false;
    },
    pad(i) {
      if (stage !== 'work' || i > 3) return false;
      hurry();
      return true;
    },
    close: () => removeEventListener('resize', size),
  };
}
