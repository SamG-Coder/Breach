// The mirrors of a core made of cardboard. The rows and their words are those of crates/core/src/looks/rows.rs, the codes are
// made the same way, and undo, dice and relatives do what they will do there, so that the whole creation can be played without an engine.
import { luck } from '../crack.js';
import { partsOf } from '../ui/make/head.js';

const SKINS = [['Chalk', '#fce8e0', '#cb9189'], ['Linen', '#fde7cf', '#cc9672'], ['Shell', '#f8d5c6', '#c88877'], ['Sand', '#f6d2ac', '#c58a5d'], ['Fawn', '#e8bb9d', '#b2725a'], ['Wheat', '#eabf8b', '#b4773f'], ['Clay', '#cb9476', '#90543f'], ['Ochre', '#ce985f', '#925829'], ['Russet', '#9d6a53', '#5f352a'], ['Bronze', '#a0703e', '#613a1b'], ['Umber', '#74492f', '#3d2213'], ['Ebony', '#5f413a', '#301c1b'], ['Delft', '#d3e2f3', '#8295bf'], ['Moss', '#a7bb83', '#687d4e'], ['Ash', '#aaaab4', '#6d6b7a'], ['Ember', '#c4583c', '#7a2a22'], ['Heather', '#b79edb', '#775fa4'], ['Ink', '#3c4c76', '#1d2747']];
const HAIRS = [['Soot', '#363845', '#14151c'], ['Peat', '#4b372c', '#1f1612'], ['Walnut', '#6b4a2c', '#31200f'], ['Chestnut', '#92552f', '#4a2614'], ['Rust', '#ac4a24', '#5c2010'], ['Copper', '#e58638', '#96400f'], ['Hazel', '#b39468', '#6a4f33'], ['Straw', '#f0d48e', '#a87e3e'], ['Slate', '#9da1ab', '#50535c'], ['Snow', '#f4f4f6', '#b3b4be'], ['Moonlight', '#eaf1ff', '#8f9fc4'], ['Lilac ash', '#cfc2de', '#7a6d90'], ['Blossom', '#ffc2d2', '#c0587c'], ['Cherry', '#df2f45', '#6c0f24'], ['Wine', '#8c2b56', '#35102a'], ['Tangerine', '#ffa13a', '#c2410f'], ['Mint', '#b6f3d8', '#3c9a88'], ['Bottle', '#2f8f6c', '#0c3a34'], ['Lagoon', '#3cc4d6', '#0f4a70'], ['Cobalt', '#4a82f0', '#142a78'], ['Violet', '#9a6cf0', '#3a1c7a'], ['Dusk', '#f08a8a', '#26265c'], ['Frost', '#74bcec', '#e6eaf2'], ['Wick', '#ffa63a', '#231a20']];
const IRISES = [['Coal', '#1a1210', '#6e4a36'], ['Walnut', '#36200f', '#9a6234'], ['Chestnut', '#5e2e10', '#cf8338'], ['Hazel', '#4a3a14', '#a9a24a'], ['Moss', '#24401c', '#86b858'], ['Leaf', '#0c5a34', '#6fe08a'], ['Sea', '#0c4a54', '#54c8c0'], ['Sky', '#124a8c', '#5cc0f8'], ['Steel', '#2c3a4c', '#92b0c8'], ['Rain', '#3c4452', '#b4bcc8'], ['Cobalt', '#10207c', '#4a72ff'], ['Violet', '#3a1c78', '#a884ff'], ['Lilac', '#6a4a8a', '#e0b8f4'], ['Rose', '#8a2450', '#ff92ae'], ['Ruby', '#5c0814', '#f0384a'], ['Rust', '#6a1c08', '#f0703a'], ['Amber', '#7a3a06', '#ffb43c'], ['Gold', '#8a5a04', '#ffe060'], ['Snow', '#7c8aa8', '#f2f6ff'], ['Mint', '#14685c', '#a4ffd8'], ['Dawn', '#3a2478', '#ffb070'], ['Tide', '#122a6c', '#8cffcc'], ['Ember', '#3c0a1c', '#ffa428'], ['Fracture', '#5638c4', '#7fe6ff']];
const PAINTS = [['Ink', '#14151f', '#2c2e3e'], ['Chalk', '#f6f2ea', '#d8d2c8'], ['Stamp red', '#e03522', '#a01f18'], ['Amber', '#ffb648', '#c97d1c'], ['Fracture', '#7fe6ff', '#a88cff'], ['Leaf', '#4f9a54', '#2c6238'], ['Slate blue', '#3f63a8', '#27406e'], ['Plum', '#7a3672', '#4c2148'], ['Gold', '#e2b24a', '#a87a26'], ['Plaster', '#e9c39c', '#c99c74']];
const CLOTHS = [['Ink', '#262a38', '#171a24'], ['Slate', '#5a6272', '#3c4250'], ['Paper', '#e9e1d0', '#c4b9a2'], ['Snow', '#f2f2f0', '#c9ccd4'], ['Clay', '#b5653f', '#7c4028'], ['Stamp red', '#b8322a', '#7a1c1c'], ['Rose', '#cc7f8e', '#93505f'], ['Mustard', '#d09c38', '#936620'], ['Straw', '#dcc288', '#a88c54'], ['Moss', '#6b7a44', '#444e2a'], ['Pine', '#2f5a48', '#1b382e'], ['Teal', '#2c7a80', '#1a4c54'], ['Sky', '#7aa6cc', '#4c7298'], ['Navy', '#2f4474', '#1c2a4c'], ['Plum', '#6a3f68', '#432646'], ['Umber', '#6b4a34', '#432c1e']];
const MUTED = [['Navy', '#33466e', '#202d4a'], ['Teal', '#3a767a', '#244c50'], ['Moss', '#6f7a4c', '#474f30'], ['Mustard', '#c9983e', '#8c6826'], ['Rust', '#a9583a', '#733825'], ['Plum', '#6e4a68', '#472e44'], ['Grey', '#747a86', '#4c515c'], ['Oatmeal', '#d3c6ad', '#9f9278']];
const FACES = ['Open', 'Easy', 'Boyish', 'Composed', 'Mild', 'Frank', 'Dry', 'Solid', 'Merry', 'Hawkish', 'Fine', 'Craggy', 'Steadfast', 'Dauntless', 'Sly', 'Dreaming', 'Wild', 'Solemn', 'Gentle', 'Regal', 'Battered', 'Serene', 'Ancient', 'Uncanny'];
const CUTS = ['Crop', 'Side part', 'Swept back', 'Curtains', 'Tousled', 'Spikes', 'Bob', 'Shag', 'Long, cut straight', 'Long waves', 'High tail', 'Low tail', 'Two tails', 'One braid', 'Topknot', 'Undercut', 'Bun and pencil', 'Shaved', 'Headscarf', 'Afro', 'Short coils', 'Twists', 'Locs', 'Cornrows and a puff', 'Two puffs', 'Long braids', 'Ringlets'];
const MARKS = ['None', 'Freckles', 'Beauty spot', 'Scar over the eye', 'Scar across the nose', 'Stitches', 'Plaster', 'Broad band', 'Two stripes', 'Three dots', 'Diamond', 'Tear lines', 'Half a face', 'Lines on the chin', 'Coal round the eyes', 'Crack', 'Stamp'];
const LOOKS = {
  frame: ['Even', 'Slight', 'Wiry', 'Athletic', 'Broad', 'Heavy', 'Stout', 'Small', 'Tall', 'Lanky', 'Giant', 'Round'],
  eyes: ['Level', 'Almond', 'Round', 'Bright', 'Narrow', 'Upswept', 'Drooping', 'Sleepy', 'Keen', 'Hooded', 'Small', 'Smooth', 'Laughing', 'Shut'],
  brows: ['Even', 'Soft', 'Arched', 'Fierce', 'Worried', 'Heavy', 'Pencilled', 'Short', 'Cut', 'Doubtful'],
  lashes: ['Plain', 'Firm', 'Winged', 'Full', 'Long', 'Doll'],
  mouth: ['Level', 'Friendly', 'Small', 'Wide', 'Full', 'Crooked', 'Toothy', 'Sullen'],
  nose: ['Small', 'Straight', 'Snub', 'Hooked', 'Broad', 'Long', 'Sharp', 'Broken'],
  ways: ['None', 'One strand', 'Both sides of the face', 'Tips', 'Underneath', 'One half', 'Streaks'],
  beard: ['None', 'Three days', 'Moustache', 'Chin tuft', 'Trimmed', 'Sideburns', 'Full', 'Long', 'Two plaits'],
  ears: ['Round', 'Pointed', 'Long', 'Drooping', 'Cat', 'Goat', 'Fins', 'Moth feelers'],
  horns: ['None', 'Nubs', 'Swept back', 'Ram', 'Antlers', 'Halo', 'Broken halo'],
  glasses: ['None', 'Round glasses', 'Square glasses', 'Goggles', 'Eye patch', 'Monocle'],
  masks: ['None', 'Neckerchief', 'Straw', 'Half mask'],
  rings: ['None', 'Studs', 'Rings', 'Long drops', 'Feather'],
  necks: ['None', 'Scarf', 'Collar with a bell', 'Goggles', 'Keys'],
  hats: ['None', 'Paper crown', 'Welding mask', 'Tea cosy', 'Lampshade', 'Diving helmet', 'Wreath of wheat', 'Traffic cone', 'Fur hat'],
  outfits: ["Courier's cape", "Debtor's coat", "Gambler's waistcoat", "Clerk's sleeves", "Warden's collar", "Nobody's shirt", 'Layered robes', 'Half plate', 'Light leathers', 'Desert wraps'],
  work: ['Shirt and loose tie', 'Cardigan', 'Blazer', 'Polo shirt', 'Turtleneck', 'Hoodie and jacket'],
};
/** Which of all the haircuts one can wear to a meeting. */
const OFFICE = [0, 1, 2, 3, 6, 9, 8, 11, 16, 17, 18, 20, 19, 21, 23, 22];
const PLAIN = ['Slight', 'Lean', 'Average', 'Sturdy', 'Broad', 'Heavy', 'Short', 'Tall'];

const row = (page, k, t, shot, more, at = 0, live = false) => ({ page, k, t, shot, ...more, at, live });
const live = (...a) => row(...a.slice(0, 5), a[5] ?? 0, true);
const tiles = (tiles) => ({ tiles });
const swatch = (swatch) => ({ swatch });
const slide = (a, b, n = 9) => ({ slide: [a, b, n] });
const AVATAR = [
  row('Frame', 'frame', 'Build', 'whole', tiles(LOOKS.frame)), row('Frame', 'build.height', 'Height', 'whole', slide('shorter', 'taller'), 4), row('Frame', 'build.legs', 'Legs', 'whole', slide('short', 'long'), 4), row('Frame', 'build.shoulders', 'Shoulders', 'whole', slide('narrow', 'wide'), 4), row('Frame', 'build.hips', 'Hips', 'whole', slide('narrow', 'wide'), 4), row('Frame', 'build.bulk', 'Weight', 'whole', slide('light', 'solid'), 4), row('Frame', 'build.curve', 'Figure', 'whole', slide('straight', 'curved', 5)),
  row('Skin', 'skin', 'Skin', 'bust', swatch(SKINS), 3), live('Skin', 'mark', 'Mark', 'face', tiles(MARKS)), live('Skin', 'mark.more', 'Another', 'face', tiles(MARKS)), live('Skin', 'mark.tint', 'Paint', 'face', swatch(PAINTS), 2), live('Skin', 'blush', 'Blush', 'face', slide('none', 'rosy', 5)),
  row('Face', 'face', 'Whole face', 'face', tiles(FACES), 12), row('Face', 'nose', 'Nose', 'face', tiles(LOOKS.nose), 1), row('Face', 'nose.size', 'Size of the nose', 'face', slide('small', 'big'), 4), live('Face', 'mouth', 'Mouth', 'face', tiles(LOOKS.mouth)), row('Face', 'jaw', 'Jaw', 'face', slide('gentle', 'square'), 4), row('Face', 'long', 'Length', 'face', slide('short', 'long'), 5), row('Face', 'cheeks', 'Cheeks', 'face', slide('hollow', 'round'), 4), row('Face', 'lines', 'Lines', 'face', slide('hard', 'soft', 5)), live('Face', 'age', 'Years', 'face', slide('few', 'many')),
  live('Eyes', 'eyes', 'Eyes', 'eyes', tiles(LOOKS.eyes), 1), live('Eyes', 'iris', 'Colour', 'eyes', swatch(IRISES), 7), live('Eyes', 'iris.other', 'The left one', 'eyes', swatch([['Both alike', '#8a8f99', '#8a8f99'], ...IRISES])), live('Eyes', 'pupil', 'Pupils', 'eyes', tiles(['Round', 'Slit', 'Star', 'None'])), live('Eyes', 'brows', 'Brows', 'eyes', tiles(LOOKS.brows)), live('Eyes', 'lashes', 'Lashes', 'eyes', tiles(LOOKS.lashes), 1), live('Eyes', 'eyes.size', 'Size', 'eyes', slide('small', 'large'), 4), live('Eyes', 'eyes.tilt', 'Slant', 'eyes', slide('down', 'up'), 4), live('Eyes', 'eyes.soft', 'Shape', 'eyes', slide('sharp', 'round'), 4), live('Eyes', 'brows.weight', 'Weight of the brows', 'eyes', slide('fine', 'heavy'), 4), live('Eyes', 'eyes.glow', 'Light', 'eyes', slide('none', 'burning', 5)),
  row('Hair', 'hair.cut', 'Cut', 'bust', tiles(CUTS)), row('Hair', 'hair.tint', 'Colour', 'bust', swatch(HAIRS), 2), row('Hair', 'hair.way', 'Second colour', 'bust', tiles(LOOKS.ways)), row('Hair', 'hair.streak', 'Which one', 'bust', swatch(HAIRS), 15), row('Hair', 'hair.long', 'Length', 'back', slide('shorter', 'longer'), 4), row('Hair', 'hair.full', 'Fullness', 'back', slide('flat', 'full'), 4), row('Hair', 'beard', 'Beard', 'face', tiles(LOOKS.beard)),
  row('Extras', 'ears', 'Ears', 'bust', tiles(LOOKS.ears)), row('Extras', 'horns', 'Horns and halos', 'bust', tiles(LOOKS.horns)), row('Extras', 'wear.eyes', 'On the nose', 'face', tiles(LOOKS.glasses)), row('Extras', 'wear.face', 'On the face', 'face', tiles(LOOKS.masks)), row('Extras', 'wear.ears', 'In the ears', 'face', tiles(LOOKS.rings)), row('Extras', 'wear.neck', 'Round the neck', 'bust', tiles(LOOKS.necks)),
  row('Headpiece', 'hat', 'On the head', 'bust', tiles(LOOKS.hats)),
  row('Clothes', 'outfit', 'Clothes', 'whole', tiles(LOOKS.outfits)), row('Clothes', 'dye.a', 'First dye', 'whole', swatch(CLOTHS)), row('Clothes', 'dye.b', 'Second dye', 'whole', swatch(CLOTHS), 2), row('Clothes', 'dye.c', 'Third dye', 'whole', swatch(CLOTHS), 7),
];
const YOU = [
  row('Frame', 'frame', 'Build', 'whole', tiles(PLAIN), 2), row('Frame', 'figure', 'Figure', 'whole', tiles(['Straight', 'Soft', 'Curved'])),
  row('Skin', 'skin', 'Skin', 'bust', swatch(SKINS.slice(0, 12)), 3),
  row('Face', 'face', 'Face', 'face', tiles(FACES.slice(0, 12)), 1), row('Face', 'beard', 'Beard', 'face', tiles(['None', 'Three days', 'Moustache', 'Trimmed', 'Full'])), row('Face', 'glasses', 'Glasses', 'face', tiles(['None', 'Round', 'Square'])), row('Face', 'aid', 'Hearing aid', 'face', tiles(['None', 'Behind the ear'])),
  row('Hair', 'hair.cut', 'Hair', 'bust', tiles(OFFICE.map((i) => CUTS[i])), 4), row('Hair', 'hair.tint', 'Colour', 'bust', swatch(HAIRS.slice(0, 10)), 2),
  row('Work', 'outfit', 'Clothes', 'whole', tiles(LOOKS.work)), row('Work', 'bottoms', 'Below', 'whole', tiles(['Trousers', 'Skirt'])), row('Work', 'dye', 'Colour', 'whole', swatch(MUTED)), row('Work', 'shoes', 'Shoes', 'whole', tiles(['Leather', 'Trainers'])),
];
const ROWS = { you: YOU, avatar: AVATAR };
const count = (r) => (r.tiles ?? r.swatch)?.length ?? r.slide[2];
/** What somebody of an origin arrives in, and the dyes that go with it. */
const ARRIVE = { courier: [0, 11, 8, 5], debtor: [1, 15, 2, 9], gambler: [2, 14, 3, 7], clerk: [3, 1, 3, 13], warden: [4, 0, 1, 7], nobody: [5, 12, 1, 0] };
const SIGNS = '0123456789ABCDEFGHJKMNPQRSTVWXYZ';

export class Mirror {
  constructor(slot) {
    this.slot = slot;
    this.rows = ROWS[slot];
    this.at = Object.fromEntries(this.rows.map((r) => [r.k, r.at]));
    this.kept = new Set();
    this.past = [];
    this.ahead = [];
    this.die = luck(slot === 'you' ? 5 : 11);
  }
  index(k, name) { const r = this.rows.find((x) => x.k === k); return Math.max(0, (r.tiles ?? r.swatch.map((s) => s[0])).indexOf(name)); }
  put(k, v) {
    const r = this.rows.find((x) => x.k === k);
    if (!r || !(v >= 0) || v >= count(r)) return false;
    this.at[k] = v;
    // A whole face brings all its parts along, and every one of them can be changed afterwards.
    if (k === 'face' && this.slot === 'avatar') for (const [part, x] of Object.entries(partsOf(r.tiles[v]))) if (part in this.at) this.at[part] = typeof x === 'number' ? x : this.index(part, x);
    return true;
  }
  /** Something is about to change. The same row again and again is one step. */
  step(why = '') {
    this.ahead = [];
    if (why && why === this.why) return;
    this.why = why;
    this.past.push({ ...this.at });
  }
  set(k, v) { if (this.at[k] === v) return true; this.step(k); return this.put(k, v); }
  back() { if (!this.past.length) return false; this.ahead.push(this.at); this.at = this.past.pop(); this.why = ''; return true; }
  forth() { if (!this.ahead.length) return false; this.past.push(this.at); this.at = this.ahead.pop(); this.why = ''; return true; }
  /** Dice with taste: odd things are rare, and what goes together falls together. */
  dice(page) {
    this.step();
    const d = this.die;
    const rare = { mark: 0.35, 'mark.more': 0.08, horns: 0.22, hat: 0.14, 'wear.eyes': 0.24, 'wear.face': 0.12, 'wear.ears': 0.3, 'wear.neck': 0.24, beard: 0.26, 'iris.other': 0.12, pupil: 0.16, ears: 0.34, 'hair.way': 0.3, glasses: 0.3, aid: 0.1, 'eyes.glow': 0.12, bottoms: 0.4 };
    for (const r of this.rows) {
      if ((page && r.page !== page) || this.kept.has(r.page)) continue;
      const n = count(r);
      let v = Math.floor(d() * n);
      if (r.k in rare && d() > rare[r.k]) v = 0;
      if (r.slide) v = Math.round((n - 1) * (0.5 + (d() - 0.5) * (r.k === 'age' ? 0 : 0.8)));
      if (r.k === 'age' || r.k === 'blush' || r.k === 'eyes.glow') v = d() < 0.7 ? 0 : Math.floor(d() * n * 0.6);
      if (r.k === 'skin' && this.slot === 'avatar' && d() > 0.22) v = Math.floor(d() * 12);
      if (r.k === 'hair.tint' && d() < 0.4) v = Math.floor(d() * 10);
      this.put(r.k, v);
    }
  }
  /** The same family, another nose. */
  kin(seed) {
    const d = luck(seed);
    const m = new Mirror(this.slot);
    m.at = { ...this.at };
    const near = (k, by, chance = 0.6) => { const r = this.rows.find((x) => x.k === k); if (r && !this.kept.has(r.page) && d() < chance) m.at[k] = Math.max(0, Math.min(count(r) - 1, this.at[k] + (Math.round((d() * 2 - 1) * by) || (d() < 0.5 ? 1 : -1)))); };
    if (this.slot === 'you') { near('face', 5, 1); near('hair.cut', 3, 0.7); near('hair.tint', 1, 0.6); near('skin', 1, 0.3); near('frame', 1, 0.4); return m; }
    for (const [k, by, c] of [['eyes', 2, 0.8], ['brows', 2, 0.6], ['nose', 2, 0.8], ['mouth', 2, 0.6], ['jaw', 2, 0.8], ['cheeks', 2, 0.6], ['long', 1, 0.6], ['age', 3, 0.4], ['hair.cut', 2, 0.7], ['hair.tint', 1, 0.5], ['hair.long', 2, 0.6], ['iris', 1, 0.5], ['eyes.tilt', 2, 0.6], ['build.height', 2, 0.6], ['build.bulk', 2, 0.6], ['skin', 1, 0.25], ['lashes', 1, 0.4]]) near(k, by, c);
    return m;
  }
  arrive(origin) { const [o, a, b, c] = ARRIVE[origin]; Object.assign(this.at, { outfit: o, 'dye.a': a, 'dye.b': b, 'dye.c': c }); }
  /** The one on the badge, dressed for another world. */
  scan(you) {
    this.step();
    const [a, y] = [this.at, you.at];
    a.frame = this.index('frame', { Lean: 'Wiry', Average: 'Even', Sturdy: 'Athletic', Short: 'Small' }[PLAIN[y.frame]] ?? PLAIN[y.frame]);
    a['build.curve'] = y.figure * 2;
    for (const k of ['skin', 'hair.tint']) a[k] = y[k];
    this.put('face', y.face);
    a.beard = [0, 1, 2, 4, 6][y.beard];
    a['wear.eyes'] = y.glasses;
    a['hair.cut'] = OFFICE[y['hair.cut']];
    for (const k of ['ears', 'horns', 'hat', 'mark', 'mark.more', 'hair.way', 'pupil', 'iris.other']) a[k] = 0;
  }
  // ---------------------------------------------------------- Codes: all picks as one long number, a kind before it, a sign after it
  get digits() { return Math.ceil(this.rows.reduce((s, r) => s + Math.log2(count(r) + (r.k === 'outfit' && this.slot === 'avatar')), 0) / 5); }
  get code() {
    const n = Array(this.digits).fill(0);
    for (const r of this.rows.toReversed()) {
      let carry = this.at[r.k];
      for (let i = n.length - 1; i >= 0; i--) { const v = n[i] * (count(r) + (r.k === 'outfit' && this.slot === 'avatar')) + carry; n[i] = v & 31; carry = v >> 5; }
    }
    const all = [2 + (this.slot === 'avatar'), ...n].map(Number);
    return [...all, check(all)].map((d) => SIGNS[d]).join('');
  }
  read(code) {
    const all = [...code.toUpperCase().replace(/[\s-]/g, '')].map((c) => SIGNS.indexOf({ O: '0', I: '1', L: '1' }[c] ?? c));
    const last = all.pop();
    if (all.length !== this.digits + 1 || all.some((d) => d < 0) || all[0] !== 2 + (this.slot === 'avatar') || last !== check(all)) return null;
    const n = all.slice(1);
    const at = {};
    for (const r of this.rows) {
      const by = count(r) + (r.k === 'outfit' && this.slot === 'avatar');
      let rest = 0;
      for (let i = 0; i < n.length; i++) { const v = rest * 32 + n[i]; n[i] = Math.floor(v / by); rest = v % by; }
      at[r.k] = rest;
    }
    return n.every((d) => !d) ? at : null;
  }
  pages(at = this.at) {
    const out = [];
    for (const { page, ...r } of this.rows) {
      if (out.at(-1)?.name !== page) out.push({ name: page, kept: this.kept.has(page), rows: [] });
      out.at(-1).rows.push({ ...r, at: at[r.k] });
    }
    return out;
  }
}
const check = (all) => all.reduce((s, d, i) => s + d * (2 * i + 3), 0) & 31;
