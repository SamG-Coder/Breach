// The credits one can read from the title. They give nothing away: whoever is two people is in here twice.
import { face } from '../faces.js';
import { esc, feet, make, shut } from '../parts.js';

const DAY = [['dom', 'Dominic Varga', 'signs everything'], ['nell', 'Nell Adeyemi', 'the next desk'], ['tam', 'Tam L.', 'intern, snacks'], ['halvard', 'Halvard Lindqvist', 'lights'], ['gwen', 'Gwen', 'slides'], ['osman', 'Osman', 'Claims'], ['bea', 'Bea', 'Legal, sadly'], ['sol', 'Sol', 'noodles'], ['memo', 'Memo', 'a cat'], ['bartleby', 'Bartleby', 'would have preferred not to']];
const NIGHT = [['addie', 'Addie', 'an Addendum'], ['quiet', 'Big Quiet', 'IS VERY PLEASED'], ['regards', 'Kind Regards', 'sends them'], ['wick', 'wickwatcher', 'keeps the wiki'], ['quince', 'Mother Quince', 'keeps the inn'], ['joss', 'Joss Ferrow', 'keeps the fire'], ['pym', 'Corporal Pym', 'keeps count'], ['oona', 'Oona', 'keeps two things in one'], ['vantage', 'Vantage', 'keeps winning'], ['hal', 'The Last Lamplighter', 'on duty']];
const MADE = [['Made of', 'Rust, WebAssembly, WebGPU and paper'], ['Seen', 'Every face, lamp and leaf is worked out by the program while you look at it. The letters are your own computer\u2019s, or drawn'], ['Heard', 'No actor spoke any of this. The voices are artificial, and so is the weather'], ['Signed', 'Everybody in it is made up. So are the contracts, but do read yours']];

export default function credits(ui) {
  const row = ([k, n, x]) => `<li>${face(k, n)}<div><b>${esc(n)}</b><span>${esc(x)}</span></div></li>`;
  const el = make('names', `<header><h2>With</h2>${shut}</header><div class="page scroll" tabindex="0"><section><h3>By day</h3><ul>${DAY.map(row).join('')}</ul></section><section><h3>By night</h3><ul>${NIGHT.map(row).join('')}</ul></section><dl>${MADE.map(([a, b]) => `<div><dt>${a}</dt><dd>${esc(b)}.</dd></div>`).join('')}</dl></div>
    <footer><span>Some people work two jobs.</span>${feet(['Esc', 'B', 'Back'])}</footer>`);
  return {
    el,
    key: (e) => {
      const by = { ArrowDown: 1, ArrowUp: -1, PageDown: 5, PageUp: -5, Space: 5 }[e.code];
      if (by) el.querySelector('.page').scrollBy({ top: by * 90, behavior: 'smooth' });
      return !!by;
    },
  };
}
