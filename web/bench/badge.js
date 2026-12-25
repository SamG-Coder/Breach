import { state } from './make.js';
export default { skin: 'day', up: true, hud: { goal: undefined, use: undefined, tags: undefined }, answers: { make: () => state('you'), 'make done': (line, b) => (b.emit({ e: 'shutter' }), (b.up = null), true) } };
