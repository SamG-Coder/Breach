// The kiosk in the lobby, without a game behind it; see make.js.
import { you } from './make.js';

export default {
  skin: 'day',
  up: true,
  hud: { goal: undefined, use: undefined, tags: undefined, say: undefined, time: '8:31' },
  answers: { make: (line, b) => you.say(line, b), 'badge done': (line, b) => ((b.up = null), (you.stage.shot = 'bust'), true) },
  paint: (g, w, h, t) => you.paint(g, w, h, t),
  dressed: (slot, code, b) => you.dressed(code, b.t),
};
