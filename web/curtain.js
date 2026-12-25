// The dark in front of the game. While it loads a crack runs down through it, and with it through the word;
// when all is there the dark comes apart, and behind it is the world. The title is that same dark, only
// standing open. Black is for this and for nothing else: everywhere else pictures go away under paper.
import { fracture, open, points } from './crack.js';
import { paths } from './letters.js';
import { calm } from './parts.js';

const f = (v) => v.toFixed(1);

export class Curtain {
  constructor() {
    this.el = document.getElementById('boot');
    this.n = 0;
    this.state = 'shut';
    this.draw();
  }

  /** Where it breaks: from the upper right to the lower left, wide above, narrow where the word is, and a thread below. */
  draw() {
    const [w, h] = [innerWidth, innerHeight];
    const small = h < 520;
    const { long, html } = paths('BREACH', 8);
    const size = Math.min(h * (small ? 0.36 : 0.3), ((w * 0.62) / long) * 100);
    const base = h * (small ? 0.42 : 0.565);
    // It is wild above the word and below it. Through the letters it takes a bite out of the A and one out of the E,
    // and no more: a word has to stay one. In hundredths of its height, from its own upper left corner.
    const k = size / 100;
    const mid = w * 0.508;
    const x = mid - 166 * k;
    const bites = [[176, -9], [169, 20], [175, 42], [161, 61], [163, 82], [151, 109]].map(([u, v]) => [x + u * k, base - size + v * k]);
    const jag = Math.min(w, h) * 0.045;
    const [above, below] = [
      fracture(31, [w * 0.6, -10], bites[0], { jag, bits: 6, twigs: 3, reach: h * 0.2 }),
      fracture(12, bites.at(-1), [w * (small ? 0.45 : 0.415), h + 10], { jag, bits: 7, twigs: 4, reach: h * 0.2 }),
    ];
    const line = [...above.main, ...bites.slice(1), ...below.main.slice(1)];
    const twigs = [...above.twigs, ...below.twigs];
    // How far each of the two stands back when it is open, along the way down.
    const wide = (t) => w * (small ? 0.4 : 0.37) * (1 - t) ** 1.5 + w * 0.02 * (1 - t);
    const [one, two] = open(line, wide, 7);
    // Two splinters that have not made up their minds yet.
    const bits = [[0.09, 0.2, 0.05, 1.25], [0.2, 0.86, 0.032, 1.7]].map(([t, across, s, a]) => {
      const k = Math.max(1, Math.round(t * (line.length - 1)));
      const gap = two[k][0] - one[k][0];
      const [x, y, r] = [one[k][0] + gap * across, one[k][1], gap * s];
      return `<polygon points="${[[0, 2.6], [1.9, 0.75], [3.3, 1.5], [4.6, 0.6]].map(([d, l]) => `${f(x + Math.cos(a + d) * r * l)},${f(y + Math.sin(a + d) * r * l)}`).join(' ')}"/>`;
    });
    const left = (l) => `${points(l)} -40,${h + 10} -40,-10`;
    const right = (l) => `${points(l)} ${w + 40},${h + 10} ${w + 40},-10`;

    // The word lies across it, and is torn along the same line.
    const word = `<g transform="translate(${f(x)} ${f(base - size)}) scale(${k.toFixed(4)})">${html}</g>`;
    const slip = size * 0.085;
    this.key = `${w}x${h}`;
    // Everything on the title hangs from the word: its left end, its right end, and the line it stands on.
    const root = document.documentElement.style;
    root.setProperty('--title-x', `${f(x - slip)}px`);
    root.setProperty('--title-r', `${f(w - x - long * k - slip)}px`);
    root.setProperty('--title-y', `${f(base + slip * 0.4)}px`);
    this.el.innerHTML = `<svg class="dark" viewBox="0 0 ${w} ${h}" aria-hidden="true">
      <defs>
        <linearGradient id="cu-l" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="rgb(var(--cyan))"/><stop offset=".55" stop-color="rgb(var(--violet))"/><stop offset="1" stop-color="rgb(var(--violet))" stop-opacity="0"/></linearGradient>
        <clipPath id="cu-a"><polygon points="${left(line)}"/></clipPath><clipPath id="cu-b"><polygon points="${right(line)}"/></clipPath>
      </defs>
      <g class="side a"><polygon class="shut" points="${left(line)}"/><polygon class="wide" points="${left(one)}"/><polyline class="glow" points="${points(one)}"/><polyline class="rim" points="${points(one)}"/></g>
      <g class="side b"><polygon class="shut" points="${right(line)}"/><polygon class="wide" points="${right(two)}"/><polyline class="glow" points="${points(two)}"/><polyline class="rim" points="${points(two)}"/></g>
      <g class="bits">${bits.join('')}</g>
      <g class="word a"><g clip-path="url(#cu-a)">${word}</g></g><g class="word b"><g clip-path="url(#cu-b)">${word}</g></g>
      <g class="way">${twigs.map((t) => `<polyline class="twig" pathLength="1" style="--at:${Math.max(0, t[0][1] / h).toFixed(2)}" points="${points(t)}"/>`).join('')}<polyline class="lit" pathLength="1" points="${points(line)}"/><polyline class="thread" pathLength="1" points="${points(line)}"/></g>
    </svg><p id="boot-text"></p>`;
    this.el.style.setProperty('--slip', `${f(slip)}px`);
    this.to(this.state);
    this.go(this.n);
  }
  resize() {
    if (this.key !== `${innerWidth}x${innerHeight}`) this.draw();
  }

  /** How much of it has arrived, 0 to 1. */
  go(n) {
    this.n = n;
    this.el.style.setProperty('--n', n.toFixed(3));
  }
  say(t) {
    document.getElementById('boot-text').textContent = t;
  }
  /** `shut`: all dark. `title`: it stands open. `gone`: there is only the world. */
  to(state) {
    this.state = state;
    this.el.className = `is-${state}`;
    this.el.hidden = false;
    clearTimeout(this.timer);
    if (state === 'gone') this.timer = setTimeout(() => (this.el.hidden = true), calm.matches ? 300 : 1100);
  }
}
