// The kiosk in the lobby. Somebody else builds this one; what stands here only keeps the story going until then.
//
// docs/PICTURE.md, part 7, says how it is staged, `make` in docs/PROTOCOL.md what it says and hears. It shares its rows
// with ui/make.js and nothing else: this is beige, square and in daylight. What the frame has for it:
//
//   ui.ask('make open you') and everything else that begins with `make`
//   Bodies are baked by looks.js as soon as the core asks for it; there is nothing to do here. The old one stays until
//       the new one is there
//   `shutter`   an event. The page takes the photo by itself, from the middle of the picture, and from then on
//       face('you') is that photo: on the badge, on doors, on the shelf of saved weeks
//   The middle 45 percent of the width belong to the figure
//
// Look at it with `bench.html?show=badge`; the example is bench/badge.js.
import { stub } from './stub.js';

export default (ui) => stub(ui, 'badge', 'The kiosk', ['make open you', 'make done']);
