const picks = [
  { k: 'discipline', t: 'Discipline', at: 'longblade', rows: [
    { k: 'longblade', t: 'Longblade', plus: 'The widest parry', minus: 'Nothing special without it', x: 'One edge, one answer.' },
    { k: 'twins', t: 'Twins', plus: 'The fastest hands', minus: 'Guard lets half through', x: 'Two of everything, except patience.' },
    { k: 'gavel', t: 'Gavel', plus: 'Cannot be stopped mid-swing', minus: 'Slow, and hungry for breath', x: 'Order, order.' },
    { k: 'pike', t: 'Pike', plus: 'Reach', minus: 'Helpless up close', x: 'Keep your distance.' },
  ] },
  { k: 'origin', t: 'Origin', at: null, rows: [
    { k: 'courier', t: 'Courier', plus: 'Sprints a quarter longer', minus: 'A tenth less health', x: '' },
    { k: 'debtor', t: 'Debtor', plus: 'A weapon one step better', minus: 'A fifth of all coin', x: '' },
    { k: 'gambler', t: 'Gambler', plus: 'Twice the luck', minus: 'Draughts heal what they like', x: '' },
    { k: 'clerk', t: 'Clerk', plus: 'Reads every first clause', minus: 'A tenth less attack', x: '' },
    { k: 'warden', t: 'Night Warden', plus: 'Stronger after dark', minus: 'Weaker by day', x: '' },
    { k: 'nobody', t: 'Nobody', plus: 'A fifth art at level ten', minus: 'Nothing at all until then', x: '' },
  ] },
];
const pages = [{ name: 'Hair', kept: false, rows: [
  { k: 'hair.cut', t: 'Cut', shot: 'bust', live: false, at: 3, tiles: ['Crop', 'Bob', 'Coils', 'Braids', 'Locs', 'Shaved'] },
  { k: 'hair.tint', t: 'Colour', shot: 'bust', live: false, at: 0, swatch: [['Ink', '#191d2a', '#384056'], ['Chestnut', '#4a2c18', '#8a5a34'], ['Ash', '#a9adb8', '#d5d8e0']] },
  { k: 'hair.long', t: 'Length', shot: 'back', live: false, at: 4, slide: ['short', 'long', 9] },
] }, { name: 'Face', kept: true, rows: [{ k: 'face.shape', t: 'Face', shot: 'face', live: true, at: 1, tiles: ['Even', 'Round', 'Long', 'Sharp'] }] }];
export const state = (slot) => ({
  slot, code: '4a0b11', pages, undo: true, redo: false, shot: 'bust', light: 'noon', lights: ['noon', 'lamplight', 'storm', 'crack'], pose: 'stand', poses: ['stand', 'turn', 'shout', 'walk', 'fight'],
  name: slot === 'you' ? 'Sam' : 'OutOfOffice', names: ['SoftDeadline', 'Unmuted', 'Notwithstanding'], they: 'they/them', theys: ['she/her', 'he/him', 'they/them'], ...(slot === 'you' ? {} : { picks }), ok: false, why: 'Choose an origin',
});
export default {
  skin: 'night',
  pic: 'dark',
  up: true,
  hud: { part: 'create', goal: undefined, boss: undefined, oath: undefined, party: undefined, danger: false },
  answers: {
    make: (line, b) => state(/open you/.test(line) || b.name === 'badge' ? 'you' : 'avatar'),
    'make receipt': { lines: [['You own', 'one dented longblade'], ['You wear', 'what the scan had on'], ['You owe', '1000 crowns, to somebody called the Lender'], ['You carry', '-']], where: 'Landfall, in the grass', addie: 'Nothing in the fourth line. Brave.' },
    'make done': (line, b) => ((b.up = null), true),
  },
};
