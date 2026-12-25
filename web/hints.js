// How it is done, one thing at a time, at the moment it is needed: eight words at most, and gone once obeyed.
// The core knows when the moment has come (`learn`); the first few the page notices by itself.
import { kbd, onNames, padded, touched } from './keys.js';
import { esc, make, rich } from './parts.js';

export const WASD = () => (padded() || touched() ? kbd('W') : ['W', 'A', 'S', 'D'].map((k) => kbd(k)).join(''));
/**
 * keys: what is drawn. text: what it does, in eight words. more: a second line, for the list in the menu.
 * glass, pad: the same for fingers and for a gamepad, where it is another one.
 * did: has it been done? secs: goes by itself after so long, and counts as known. slow: the world waits for it.
 */
const H = (id, keys, text, more, o = {}) => ({ id, keys: typeof keys === 'function' ? keys : () => keys.map((k) => kbd(k)).join('<i>or</i>'), text, more, ...o });
export const HINTS = [
  H('move', () => `${WASD()}<b>walk</b>${kbd('Mouse')}`, 'look', 'The wheel brings the view closer. A stick pushed a little walks, pushed all the way it runs.', { glass: 'The stick comes to wherever your thumb lands. Drag on the other side to look, with two fingers to come closer.', did: (m) => m.walked > 1.1 && m.looked > 0.4 }),
  H('use', ['E'], 'talk, take, sit down', 'Whatever is in reach says what can be done with it.', { did: (m) => m.did.use }),
  H('strike', ['LMB'], 'strike', 'Again and again for a chain of four.', { did: (m) => m.did.attack >= 3 }),
  H('heavy', () => `<b>hold</b>${kbd('LMB')}`, 'strike hard', 'Slow, and it wears composure down like nothing else. In the air it comes down point first.', { did: (m) => m.heavy > 0, secs: 14 }),
  H('dodge', ['Shift'], 'dodge, as late as you dare', 'Late, and with a blow right after it, that is a counter. Held down, it is a sprint.', { slow: true, did: (m) => m.did.dodge }),
  H('guard', ['RMB'], 'guard just before it lands: a parry', 'Gold can be parried. Red cannot, whatever you do.', { slow: true, did: (m) => m.did.guard }),
  H('lock', ['X'], 'keep an eye on one of them', 'The same key lets go again.', { did: (m) => m.did.lock, secs: 14 }),
  H('jump', ['Space'], 'jump', 'Over low blows, and off low walls.', { did: (m) => m.did.jump, secs: 14 }),
  H('draught', ['H'], 'drink. It takes a moment', 'Not while something is on its way to you.', { did: (m) => m.did.draught, secs: 14 }),
  H('arts', ['1'], 'an art. It costs focus', 'Four of them, on the keys 1 to 4. Focus comes back with every blow that lands.', { did: (m) => m.did.art1 || m.did.art2 || m.did.art3 || m.did.art4, secs: 16 }),
  H('call', ['F'], 'a word was broken. Say so', 'While a seal trembles, call it. Then pick the clause that was broken, as on the desk.', { slow: true, did: (m) => m.did.call }),
  H('overtime', ['V'], 'the clock is full: Overtime', 'Twelve seconds in which you and Addie move as one. The same key ends it with one last cut.', { did: (m) => m.did.overtime, secs: 18 }),
  H('addie', ['Q'], 'Addie helps, or shows the way', 'A shield, a kite, a hundred small cranes: whatever is needed most.', { did: (m) => m.did.addie, secs: 14 }),
  H('stamp', ['F'], 'stamp the clause that was broken', 'Point at a clause, then stamp. Or drag the stamp there.', { did: (m) => m.did.call, secs: 12, desk: true }),
  H('mark', () => '', 'underline the sentence that proves it', 'Click a sentence of the letter. The right one is worth a seal.', { secs: 10, desk: true }),
  H('nod', ['RMB'], 'nod as the pointer hits the board', 'Never at an offer. In this building a nod is a signature.', { did: (m) => m.did.guard, secs: 10, desk: true }),
];
const more = (x) => (touched() && x.glass) || (padded() && x.pad) || x.more;

export class Hints {
  constructor(app) {
    this.app = app;
    this.el = make('', '');
    this.el.id = 'hint';
    this.el.setAttribute('aria-live', 'polite');
    document.body.append(this.el);
    this.forget(app.box.get('hints'));
    app.on('learn', (e) => this.tell(e.k));
    onNames(() => this.now && this.write(this.now));
  }
  /** Begins with what is already known. */
  forget(known = null) {
    this.known = known ?? {};
    this.did = {};
    this.walked = this.looked = this.sprinted = this.heavy = 0;
    this.want = [];
    this.hush();
  }
  learn(id) {
    if (this.known[id]) return;
    this.known[id] = 1;
    this.app.box.set('hints', this.known);
  }
  /** The core says that now is the moment. */
  tell(id) {
    if (!this.known[id] && !this.want.includes(id) && this.now?.id !== id && HINTS.some((x) => x.id === id)) this.want.push(id);
  }
  /** Something was pressed. */
  press(id) {
    this.did[id] = (this.did[id] ?? 0) + 1;
  }
  write(x) {
    const keys = x.keys();
    this.el.innerHTML = `<span class="keys">${keys}</span><b>${esc(x.text)}</b>`;
  }
  put(x) {
    this.now = x;
    this.t = 0;
    this.write(x);
    this.el.className = 'on';
    this.el.hidden = false;
    this.app.sound.play('point', 0.5);
    // What counts is what is done from now on.
    this.did = {};
    if (x.id === 'heavy') this.heavy = 0;
    if (x.slow) this.lull(true);
  }
  lull(on) {
    if (on === !!this.slow) return;
    this.slow = on;
    this.app.command(`lull ${on ? 1 : 0}`);
  }
  /** Takes it away without calling it known. */
  hush() {
    this.now = null;
    this.gone = 0;
    this.lull(false);
    this.el.className = '';
    this.el.hidden = true;
  }
  end(done) {
    if (!this.now) return;
    this.learn(this.now.id);
    this.now = null;
    this.gone = done ? 0.7 : 0.3;
    this.lull(false);
    this.el.className = done ? 'on done' : 'leave';
    if (done) this.app.sound.play('tick', 0.7);
  }
  step(h, dt, quiet) {
    if (this.gone > 0 && (this.gone -= dt) <= 0) {
      if (this.el.className === 'on done') {
        this.el.className = 'leave';
        this.gone = 0.3;
      } else this.el.hidden = true;
    }
    const on = (h.m === 'play' || h.m === 'walk' || this.now?.desk) && !quiet && this.app.settings.hints;
    this.el.classList.toggle('away', !on);
    if (!on) return this.lull(false);
    if (this.now) {
      this.t += dt;
      if (this.now.did?.(this)) return this.end(true);
      if (this.now.secs && this.t > this.now.secs) return this.end(false);
      if (this.slow && this.t > 4.5) this.lull(false);
      return;
    }
    if (this.gone > 0 || !this.want.length) return;
    const id = this.want.shift();
    this.put(HINTS.find((x) => x.id === id));
  }
  /** All of them, for the menu. */
  list() {
    return HINTS.filter((x) => x.id !== 'mark').map((x) => `<div class="tip${this.known[x.id] ? ' known' : ''}"><span class="keys">${x.keys()}</span><div><h3>${x.id === 'move' ? 'Walk and look' : esc(x.text.charAt(0).toUpperCase() + x.text.slice(1))}</h3><p>${rich(more(x))}</p></div></div>`).join('');
  }
}
