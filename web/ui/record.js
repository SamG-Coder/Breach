// The end of a night, in under forty seconds: what one did, which habits somebody has noticed, one of three skills to
// keep, and what the Boards say about it. It is one pane of glass. It breaks into the record and the three skills;
// the one that is kept is stamped, the other two fall out of the frame, and through the gap one hears the world.
import { fracture, luck } from '../crack.js';
import { hand } from '../hand.js';
import { icon, known } from '../icons.js';
import { fixed, touched } from '../keys.js';
import { length, word } from '../letters.js';
import { stamp } from '../paper.js';
import { attr, esc, lean, make, run } from '../parts.js';

/** Fives, the way one counts anything at the edge of a page. */
function tally(n) {
  const die = luck(n * 7 + 3);
  const wob = () => ((die() - 0.5) * 3).toFixed(1);
  const all = Math.min(n, 25);
  let d = '';
  for (let i = 0; i < all; i++) {
    const x = 5 + (i % 5) * 7 + Math.floor(i / 5) * 40;
    d += i % 5 === 4 ? `M${x - 33} ${(25 + +wob()).toFixed(1)}L${x - 1} ${(8 + +wob()).toFixed(1)}` : `M${(x + +wob()).toFixed(1)} 4L${(x + +wob()).toFixed(1)} 30`;
  }
  const w = Math.max(1, Math.ceil(all / 5)) * 40;
  return `<span class="count"><svg class="tallies" viewBox="0 0 ${w} 34" style="width:${(w / 34).toFixed(2)}em" aria-label="${n}"><path pathLength="1" d="${d}"/></svg>${n > 25 ? `<b>${n}</b>` : ''}</span>`;
}

/** Where the pane breaks, in hundredths of its width: the record on the left, and the offers. */
function breaks(n) {
  const first = n ? 31 : 100;
  const at = [0, ...Array.from({ length: n }, (_, i) => first + ((100 - first) * i) / n), 100];
  const lines = at.map((x, i) => (i === 0 || i === at.length - 1 ? [[x, 0], [x, 100]] : fracture(47 + i, [x + 1.1, 0], [x - 1.1, 100], { jag: 1.15, bits: 6 }).main));
  return at.slice(0, -1).map((x, i) => ({ x, w: at[i + 1] - x, line: [...lines[i], ...[...lines[i + 1]].reverse()] }));
}
/** One piece of it: its own edge, and what is written on it. */
const piece = ({ x, w, line }, cls, html, more = '', tag = 'div') =>
  `<${tag} class="piece ${cls}" style="left:${x.toFixed(2)}%;width:${w.toFixed(2)}%" ${more}><svg class="edge" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true"><polygon points="${line.map(([a, b]) => `${(((a - x) / w) * 100).toFixed(2)},${b.toFixed(2)}`).join(' ')}"/></svg>${html}</${tag}>`;

export default function record(ui) {
  const { app } = ui;
  const d = ui.ask('record');
  if (!d) return null;
  const offers = d.offers ?? [];
  const parts = breaks(offers.length);
  const fell = (d.lvl ?? [0, 0])[1] > (d.lvl ?? [0, 0])[0];
  const log = `<div class="in"><dl>${(d.rows ?? []).map(([k, v]) => `<div><dt>${esc(k)}</dt><dd data-to="${attr(v)}">${esc(v)}</dd></div>`).join('')}</dl>
    ${d.habits?.length ? `<h4>Noticed</h4><ul>${d.habits.map(([k, n]) => `<li><span>${esc(k)}</span>${tally(n)}</li>`).join('')}</ul>` : ''}
    <p class="gain">${d.lvl ? `Level <b>${d.lvl[0]}</b>${fell ? `${icon('arrow')}<b>${d.lvl[1]}</b>` : ''}` : ''}${d.coin ? `<span>${icon('coin')}<b>${d.coin}</b></span>` : ''}</p></div>`;
  const offer = (o, i) =>
    `<div class="in"><small>${fixed(String(i + 1))}<span>${o.art ? 'An art, for one of four keys' : 'Works by itself'}</span></small>${icon(known(o.k) ? o.k : 'star')}
      <h3 style="--size:min(var(--high), var(--room) / ${length(o.n, 1).toFixed(2)})">${word(o.n)}</h3><p>${lean(o.x)}</p>${o.why ? `<p class="why">${hand(o.why)}</p>` : ''}<em>Keep it</em></div>`;
  const el = make('record', `<header><h2>${esc(d.night)} night</h2><p class="ask-for">${offers.length ? 'Keep one' : ''}</p></header>
    <div class="glass">${piece(parts[0], 'log', log)}${offers.map((o, i) => piece(parts[i + 1], 'offer', offer(o, i), `data-keep="${attr(o.k)}" aria-label="${attr(`${o.n}. ${o.x}`)}"`, 'button')).join('')}
    <section class="boards" aria-live="polite"><h4>The Boards</h4></section></div>
    <footer><button class="on">Go on</button></footer>`);
  const $ = (s) => el.querySelector(s);
  const [boards, on] = [$('.boards'), $('footer .on')];
  const rows = [...el.querySelectorAll('.log dl > div')];
  const all = [...el.querySelectorAll('.offer')];
  all.forEach((b) => (b.disabled = true));
  on.disabled = true;

  // ---------------------------------------------------------- What comes when

  let t = 0;
  let cues = [];
  let stage = 'log';
  const plan = (list) => {
    t = 0;
    cues = list;
  };
  /** Everything that was still to come, now. */
  const hurry = () => {
    for (const [, go] of cues.splice(0)) go(true);
  };
  const post = (p) => (quick) => {
    const official = p.by === 'tallowgate';
    const line = make(`post${official ? ' official' : ''}${quick ? '' : ' fresh'}`, `<p><b>${official ? 'Tallowgate' : esc(p.by)}</b>${lean(p.t)}</p>${p.n ? `<span>${icon('heart')}<i>0</i></span>` : ''}`);
    boards.append(line);
    const likes = line.querySelector('i');
    if (likes) {
      likes.now = 0;
      run(likes, p.n, (v) => v.toLocaleString('en-GB'), quick ? 0 : 1.1);
    }
    if (!quick) app.sound.play('message', 0.6);
  };
  const after = (from = 0) => [
    ...(d.posts ?? []).map((p, i) => [from + 0.55 + i * 0.75, post(p)]),
    [from + 0.9 + (d.posts ?? []).length * 0.75, () => {
      stage = 'end';
      on.disabled = false;
      el.classList.add('over');
      if (!touched()) on.focus();
    }],
  ];
  plan([
    [0.32, () => {
      el.classList.add('broken');
      app.sound.play('seal_crack', 0.5);
    }],
    ...rows.map((r, i) => [0.45 + i * 0.13, (quick) => {
      r.classList.add('in-');
      const v = r.lastElementChild;
      if (/^\d+$/.test(v.dataset.to)) {
        v.now = 0;
        run(v, +v.dataset.to, (n) => n.toLocaleString('en-GB'), quick ? 0 : 0.35);
      }
      if (!quick) app.sound.play('tick', 0.35);
    }]),
    [0.6 + rows.length * 0.13, () => el.classList.add('noticed')],
    [1.15 + rows.length * 0.13, () => {
      if (!offers.length || d.kept) {
        stage = 'posts';
        if (d.kept) keep(all.find((b) => b.dataset.keep === d.kept), true);
        else plan(after());
        return;
      }
      stage = 'choose';
      el.classList.add('choose');
      all.forEach((b) => (b.disabled = false));
      if (!touched()) all[0].focus();
    }],
  ]);

  /** One of them is kept: a green stamp, and the others fall out of the frame. */
  function keep(b, known_ = false) {
    if (!b || (stage !== 'choose' && !known_)) return;
    if (!known_ && ui.ask(`record keep ${b.dataset.keep}`) === false) return app.sound.play('deny');
    stage = 'posts';
    el.classList.add('kept');
    b.classList.add('mine');
    b.querySelector('em').outerHTML = `<div class="lands">${stamp('Kept', 'green')}</div>`;
    all.forEach((x) => (x.disabled = true));
    app.sound.play('stamp_kept', 0.9);
    // It moves up beside the record. What is behind it is on the air now.
    b.style.setProperty('--slide', `${parts[1].x - parts[1 + all.indexOf(b)].x}`);
    plan(after(0.5));
  }
  const go = () => {
    if (stage === 'log' || stage === 'posts') return hurry();
    if (stage === 'end') {
      app.sound.play('paper', 0.6);
      ui.done();
    }
  };
  el.addEventListener('click', (e) => {
    const b = e.target.closest('.offer');
    if (b && stage === 'choose') {
      // A finger covers what it touches: the first tap turns it over, the second one keeps it.
      if (touched() && document.activeElement !== b) return b.focus();
      return keep(b);
    }
    go();
  });
  // For fingers the click comes after the focus, so what was in front before counts.
  el.addEventListener('pointerdown', (e) => {
    const b = e.target.closest('.offer');
    if (b && touched() && document.activeElement !== b) {
      e.preventDefault();
      b.addEventListener('click', (x) => (x.stopPropagation(), b.focus()), { once: true, capture: true });
    }
  });
  return {
    el,
    focus() {},
    step(dt) {
      t += dt;
      while (cues.length && cues[0][0] <= t) cues.shift()[1](false);
    },
    key(e) {
      if (e.code === 'Escape' && stage !== 'end') {
        ui.show('pause');
        return true;
      }
      const n = /^(Digit|Numpad)([1-3])$/.exec(e.code)?.[2];
      if (n && stage === 'choose' && all[n - 1]) {
        all[n - 1].focus();
        keep(all[n - 1]);
        return true;
      }
      if (stage !== 'choose' && ['Enter', 'NumpadEnter', 'Space', 'KeyE'].includes(e.code) && !e.repeat) {
        e.preventDefault();
        go();
        return true;
      }
      return false;
    },
    pad(i) {
      if (stage === 'choose' || i !== 0) return false;
      go();
      return true;
    },
  };
}
