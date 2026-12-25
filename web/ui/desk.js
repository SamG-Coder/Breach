// The desk. Somebody else builds this one; what stands here only keeps the story going until then.
//
// The law is docs/research/05-office-games.md, the data are `desk` in docs/PROTOCOL.md. What the frame has for it:
//
//   deed({ kind: 'contract', no, title, sub, clauses, pick: true })   from paper.js: the contract. It is the very sheet
//       that hangs in the air by night (ui/oath.js), so please leave its size and place alone: put it first into a
//       `<div class="table">`, the letter second. Clauses are buttons with `data-clause`, and `why` is printed under
//       the one that has bounced off.
//   stamp('Breach'), stamp('Kept', 'green')   the print; give its box the class `lands` when it comes down
//   sticky('nell', html), tape('Dom'), clip(), signature('Mrs. Abara'), class `ruled` for Nell's ruler and for notes
//   face('dom', 'Dom')   from faces.js: whoever has a view on it
//   loop   from paper.js: inside of anything that can have the cursor, the red pencil draws round it by itself
//   key(e, act)   `act === 'call'` is the stamp: the same key as in a fight. On a gamepad it is the right shoulder, as
//       long as something in the window has the attribute `data-stamps`
//   ui.app.on('stamp', f)   comes before the answer to `desk stamp 2`, so that sound and shake do not wait
//   Nothing leans by day. Rules of the office are typed labels; people speak in balloons (balloon.js).
//
// Look at it with `bench.html?show=desk`; the example is bench/desk.js.
import { stub } from './stub.js';

export default (ui) => stub(ui, 'desk', 'The desk', ['desk cover', 'desk next']);
