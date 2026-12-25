// Everything the player can choose: what it is called, what it can be, and what it does.
import { handheld, touched } from './keys.js';

const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;

export const DEFAULTS = {
  ease: 1, relax: 0, hints: 1, eyes: 1, patience: 0, numbers: 0,
  quality: handheld ? 0 : 2, adapt: 1, fov: 1, light: 1, fps: 0,
  master: 0.8, music: 0.7, effects: 0.8, voices: 0.9,
  sense: 1, invert: 0, stick: 1, flip: 0, rumble: 1, sprint: 0, block: 0, glass: 1, reach: 1, hand: 0,
  text: 0, still: calm ? 1 : 0, shake: calm ? 0.3 : 1, flash: calm ? 0 : 1, peril: 0,
  ring: 0, marks: 0, slowly: 0, lag: 0,
};

/** Numbers behind the steps. */
export const PATIENCE = [1, 1.5, 2];
export const TEXT = [1, 1.15, 1.3];

const pct = (v) => `${Math.round(v * 100)}%`;
const times = (v) => `\u00d7${(+v).toFixed(2)}`;
const pick = (key, name, choices, text) => ({ key, name, choices, text });
const slide = (key, name, min, max, step, show, text) => ({ key, name, min, max, step, show, text });
/** Rows that only make sense with fingers, or only without. */
const glass = (row) => ({ ...row, glass: true });
const desk = (row) => ({ ...row, glass: false });
/** What to call the thing that is being played on. */
export const thing = handheld ? (Math.min(screen.width, screen.height) < 600 ? 'phone' : 'tablet') : 'computer';

/** Tabs, each with its rows. */
export const OPTIONS = {
  Game: [
    pick('ease', 'Difficulty', ['Gentle', 'As meant', 'Sharp'], ['They hit half as hard and give you more time.', 'Losing is part of it. So is the next try.', 'They hit harder and wait for nobody.']),
    pick('relax', 'Timing', ['Exact', 'Generous'], ['Parries, dodges and nods have to be on time.', 'Every window is half as wide again, by night and in meetings. It is an option, not a shame.']),
    pick('hints', 'Hints', ['Off', 'On'], 'Eight words at most, at the moment you first need them.'),
    pick('eyes', 'Look at great enemies', ['Off', 'On'], 'Locks on by itself when one of them appears.'),
    pick('numbers', 'Numbers out of hits', ['Off', 'On'], 'Off, a hit is a spark, a sound and a stop.'),
    pick('patience', 'Time to read', ['\u00d71', '\u00d71.5', '\u00d72'], 'How long a line stays before it goes.'),
  ],
  Picture: [
    pick('quality', 'Quality', ['Low', 'Medium', 'High', 'Ultra'], 'Changing this takes a few seconds.'),
    pick('adapt', 'Dynamic resolution', ['Off', 'On'], 'Draws fewer pixels for a moment when the picture would stutter.'),
    { key: 'full', name: 'Full screen', choices: ['Off', 'On'], text: 'The game fills the whole screen.' },
    slide('fov', 'Field of view', 0.8, 1.25, 0.05, (v) => `${Math.round((2 * Math.atan(Math.tan(0.5) * v * (innerWidth / innerHeight)) * 180) / Math.PI)}\u00b0`, 'How much you see to the left and right.'),
    slide('light', 'Brightness', 0.7, 1.4, 0.05, pct, 'For dark rooms and bright windows.'),
    pick('fps', 'Frame counter', ['Off', 'On'], 'Frames per second, in small letters at the edge.'),
  ],
  Sound: [
    slide('master', 'Everything', 0, 1, 0.05, pct, 'All of it together.'),
    slide('music', 'Music', 0, 1, 0.05, pct, 'It changes with where you are and what is after you.'),
    slide('effects', 'Effects', 0, 1, 0.05, pct, 'Blades, stamps, steps, rain.'),
    slide('voices', 'Voices', 0, 1, 0.05, pct, 'Whoever has one.'),
    slide('lag', 'Late by', 0, 0.3, 0.01, (v) => `${Math.round(v * 1000)} ms`, 'Wireless headphones are late. Raise this if you nod on the beat and are told that you did not.'),
  ],
  Controls: [
    glass(slide('glass', 'Touch sensitivity', 0.4, 2, 0.05, times, 'How far the view turns when a finger drags it.')),
    glass(slide('reach', 'Button size', 0.8, 1.3, 0.05, pct, 'The stick and the buttons on the screen.')),
    glass(pick('hand', 'Stick', ['Left', 'Right'], 'Which thumb walks. The buttons are on the other side.')),
    desk(slide('sense', 'Mouse sensitivity', 0.2, 3, 0.05, times, 'How far the view turns when the mouse moves.')),
    pick('invert', 'Invert vertical look', ['Off', 'On'], () => (touched() ? 'Dragging up looks down.' : 'Mouse up looks down.')),
    desk(slide('stick', 'Stick sensitivity', 0.4, 2, 0.05, times, 'How fast the right stick turns the view.')),
    desk(pick('flip', 'Invert stick', ['Off', 'On'], 'Right stick up looks down.')),
    (navigator.vibrate ? (row) => row : desk)(pick('rumble', 'Vibration', ['Off', 'On'], () => `The ${touched() ? thing : 'gamepad'} shakes along with heavy blows.`)),
    pick('sprint', 'Sprint', ['Hold', 'Toggle'], (v) => (v ? `Hold the ${touched() ? 'button' : 'key'} for a moment and you keep running until you stop.` : `Runs as long as the ${touched() ? 'button' : 'key'} is held.`)),
    pick('block', 'Guard', ['Hold', 'Toggle'], (v) => (v ? `${touched() ? 'Tap' : 'Press'} once to guard, again to stop.` : 'Guards as long as the button is held.')),
  ],
  Comfort: [
    pick('text', 'Text size', ['100%', '115%', '130%'], 'Everything written on the screen, menus included.'),
    pick('still', 'Motion', ['Full', 'Less'], ['The picture leans and shakes where a page of a manga would.', 'Nothing rolls, cuts are short fades, and nobody sticks a note to your face.']),
    slide('shake', 'Camera shake', 0, 1, 0.1, pct, 'How much the picture trembles with heavy blows.'),
    pick('flash', 'Drawings at heavy blows', ['Off', 'On'], 'The world turns to paper for an instant when a great blow lands.'),
    pick('peril', 'Colour of danger', ['Red', 'Blue', 'Yellow'], 'The marks where it is about to hurt. They always have a shape of their own as well.'),
    pick('ring', 'Meetings: the ring', ['Goes', 'Stays'], ['It helps with the first few lines and then leaves you to it.', 'It closes round the pointer for every line.']),
    pick('marks', 'Meetings: star and cross', ['Goes', 'Stays'], ['In the end only the words say whether to nod.', 'A star for a nod and a cross for an offer, every time.']),
    pick('slowly', 'Meetings: time to read', ['Usual', 'More'], ['One line after the other.', 'A second and a half more between lines.']),
  ],
};
/** The rows of a tab, for whatever is being played with. */
export const rows = (tab) => OPTIONS[tab].filter((o) => o.glass === undefined || o.glass === touched());
/** The explanation of one row, for what it is set to. */
export const says = (o, v) => (typeof o.text === 'function' ? o.text(+v) : Array.isArray(o.text) ? o.text[+v] : o.text);
/** What the core has to know, in its own words. */
const same = (k) => (v) => `${k} ${+v}`;
export const CORE = {
  ...Object.fromEntries(['ease', 'relax', 'eyes', 'numbers', 'fov', 'light', 'still', 'shake', 'flash', 'peril', 'ring', 'marks', 'slowly', 'lag'].map((k) => [k, same(k)])),
  patience: (v) => `patience ${PATIENCE[v] ?? 1}`,
};
