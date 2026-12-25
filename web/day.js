// By day there is a sticky note with the task, the clock on the wall, and what is in reach. Nothing else, and
// nothing leans.
import { hand } from './hand.js';
import { keyed } from './keys.js';
import { make, once, replay, show, text, vary } from './parts.js';

/** The clock on the wall. It hangs in the interface because it hangs in every office one has ever been in. */
export const wallclock = () =>
  `<svg class="wallclock" viewBox="-60 -60 120 120" aria-hidden="true"><circle class="case" r="57"/><circle class="dial" r="50"/>${Array.from({ length: 60 }, (_, i) => `<path class="${i % 5 ? 'min' : 'five'}" d="M0-${i % 5 ? 45.5 : i % 15 ? 41 : 38}V-48" transform="rotate(${i * 6})"/>`).join('')}<path class="hour" d="M0 9V-26"/><path class="minute" d="M0 11V-39"/><path class="second" d="M0 14V-43"/><circle class="pin" r="3.400"/></svg>`;

export class Day {
  constructor(app) {
    this.app = app;
    this.el = make('days', `<section class="todo" aria-live="polite"><h3></h3><p></p><b></b></section><section class="wall"><span class="sr"></span>${wallclock()}</section><section class="tally" hidden><span></span><b></b></section>`);
    [this.todo, this.wall, this.tally] = this.el.children;
    this.clear();
  }
  clear() {
    this.secs = 0;
    this.was = null;
  }
  draw(h, dt) {
    const g = h.goal;
    show(this.todo, g);
    if (g) {
      once(this.todo, `${g.h}|${g.t}`, () => {
        const [head, p] = this.todo.children;
        text(head, g.h);
        p.innerHTML = hand(keyed(g.t).replaceAll('*', ''));
        // Somebody has torn off the last one.
        replay(this.todo, 'fresh');
      });
      once(this.todo.children[2], g.n ?? '', () => (this.todo.children[2].innerHTML = g.n ? hand(g.n) : ''));
    }
    const [hh, mm] = String(h.time ?? '9:00').split(':').map(Number);
    if (this.was !== h.time) [this.was, this.secs] = [h.time, 0];
    this.secs += dt;
    show(this.wall, h.time);
    text(this.wall.firstElementChild, h.time ?? '');
    vary(this.wall, '--h', (hh % 12) * 30 + mm * 0.5);
    vary(this.wall, '--m', mm * 6);
    // It ticks. Everything else about it stands still until the story moves on.
    vary(this.wall, '--s', this.app.settings.still ? 0 : Math.floor(this.secs % 60) * 6);
    const t = h.timer ?? h.tally;
    show(this.tally, t);
    if (t) {
      text(this.tally.children[0], t.t);
      text(this.tally.children[1], h.timer ? Math.ceil(t.left) : `${t.n} / ${t.of}`);
    }
  }
  relabel() {}
}
