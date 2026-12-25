// The antechamber, where one becomes somebody. Somebody else builds this one; what stands here only keeps the story
// going until then.
//
// docs/PICTURE.md, part 7, says how it is staged: the trade before the face, the sheet with two sides, the receipt.
// `make` in docs/PROTOCOL.md says what it says and hears. What the frame has for it:
//
//   Here, and in the title, black is allowed. Glass and fracture: `slab(seed, from, to)` in crack.js, styles in voice.css
//   word('Longblade') from letters.js for the great names, `--shard` for anything that has been broken off
//   The dark hands over by itself: `ui.app.curtain.to('shut')` and `.to('gone')`, should the dive want it
//   Rows arrive with `tiles`, `swatch` or `slide`; range inputs, buttons and the arrow keys work together already
//   A handle may have a missing letter one day: everything shown goes through esc() in parts.js
//
// Look at it with `bench.html?show=make`; the example is bench/make.js.
import { stub } from './stub.js';

export default (ui) => stub(ui, 'make', 'The antechamber', ['make open avatar', 'make done']);
