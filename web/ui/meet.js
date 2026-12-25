// The meeting. Somebody else builds this one; what stands here only keeps the story going until then.
//
// The law is docs/research/05-office-games.md, part 4; the data are `meet` in docs/PROTOCOL.md. What the frame has for it:
//
//   step(dt, h)   `h.meet` has what changes from picture to picture. The room itself is drawn by the engine, so this
//       window is `bare` (the HUD stays) and covers nothing in the middle
//   ring({ t, g, word })   from ring.js: the mark a nod leaves. It is the ring of a parry; `nod` events carry `t` and `g`
//   closing(g, x, y, r, k, { gold })   the same ring on a canvas, closing round the tip
//   key(e, act)   `act === 'guard'` is the nod, on the same button as at night. Take `e.timeStamp`, not the moment in which
//       this is called: `meet nod 14.98`
//   ui.app.settings.lag   how late the loudspeakers are, in seconds
//   sticky(), tape(), stamp('Signed') from paper.js; face('gwen') from faces.js; voices in balloon.js
//
// Look at it with `bench.html?show=meet`; the example is bench/meet.js.
import { stub } from './stub.js';

export default (ui) => stub(ui, 'meet', 'The meeting', ['meet skip', 'meet done']);
