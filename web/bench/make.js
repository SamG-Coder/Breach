// The antechamber, without a game behind it: `make …` is answered as the core will answer it, and whoever stands in the black room is drawn.
// What is written here for the receipt (every pair of trade and origin, and what Addie has to say to it) is meant to move over to the core.
import { look as lookOf } from '../ui/make/sitter.js';
import { Mirror } from './looks.js';
import { Stage } from './stage.js';

const picks = () => [
  { k: 'discipline', t: 'Discipline', at: 'longblade', rows: [
    { k: 'longblade', t: 'Longblade', plus: 'The widest parry', minus: 'Nothing special without it', x: 'One edge, one answer.' },
    { k: 'twins', t: 'Twins', plus: 'The fastest hands', minus: 'Guard lets half through', x: 'Two of everything, except patience.' },
    { k: 'gavel', t: 'Gavel', plus: 'Cannot be stopped mid-swing', minus: 'Slow, and hungry for breath', x: 'Order, order.' },
    { k: 'pike', t: 'Pike', plus: 'The longest reach', minus: 'Helpless up close', x: 'Keep your distance.' },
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
const OWN = { longblade: 'one dented longblade', twins: 'two short blades, one sheath', gavel: 'one gavel, not yours', pike: 'one pike, longer than the room' };
const WORN = { "Courier's cape": 'a cape that has seen post', "Debtor's coat": 'a coat with a history', "Gambler's waistcoat": 'a waistcoat, won', "Clerk's sleeves": 'sleeves over your sleeves', "Warden's collar": 'a collar, turned up', "Nobody's shirt": 'what the scan had on', 'Layered robes': 'robes, several', 'Half plate': 'half a suit of armour', 'Light leathers': 'leathers that creak', 'Desert wraps': 'one very long cloth' };
const PAST = {
  courier: { carry: 'four draughts', know: '-', owe: '-', lack: 'a tenth of your health' },
  debtor: { carry: '-', know: 'what interest is', owe: '1000 crowns, to somebody called the Lender', lack: '-' },
  gambler: { carry: 'one coin, two opinions', know: '-', owe: '-', lack: 'patience' },
  clerk: { carry: '-', know: 'every first clause', owe: '-', lack: 'a tenth of your attack' },
  warden: { carry: 'a lantern, for others', know: 'who is still awake', owe: '-', lack: 'mornings' },
  nobody: { carry: '-', know: '-', owe: '-', lack: '-' },
};
/** To the emptiest line, ten words at most. It is the paperwork she has opinions about, never the person. */
const ADDIE = {
  longblade: { courier: 'Four draughts and no debts. Enjoy the next ten minutes.', debtor: 'You carry nothing. It is the only thing paid for.', gambler: 'One blade, one coin. The coin has won more.', clerk: 'You know the first clause. People die of the second.', warden: 'Nothing owed. I would frame that, before morning.', nobody: 'Four dashes. I have seen fuller envelopes.' },
  twins: { courier: 'Two blades, no free hand. Who holds the post?', debtor: 'Two blades on credit. Mind which half you own.', gambler: 'Heads for the left, tails for the right. Wonderful.', clerk: 'In duplicate, naturally. Line four is blank in both copies.', warden: 'You see in the dark. Nobody has asked what.', nobody: 'Nothing in either hand, once you drop those.' },
  gavel: { courier: 'You mean to run. With that. I\u2019ll watch.', debtor: 'The gavel is worth more than you. On paper.', gambler: 'Going once. Going twice. That line is still empty.', clerk: 'Order, order. You carry neither, according to line four.', warden: 'Heavy sleeper, heavy hammer. No breath listed for either.', nobody: 'Big hammer, empty form. It usually ends that way.' },
  pike: { courier: 'Three metres of pike. The letterbox is at knee height.', debtor: 'Long reach. The Lender\u2019s is longer. I have read it.', gambler: 'Nothing up your sleeve. It wouldn\u2019t fit beside the pike.', clerk: 'You may point at clauses from a distance now.', warden: 'Nothing owed, it says. The night keeps its own books.', nobody: 'Reach, and nothing to reach for yet. I noticed.' },
};
const NAMES = ['SoftDeadline', 'Unmuted', 'Notwithstanding', 'OutOfOffice'];

/** One of the two mirrors, with somebody in front of it. */
export class Glass {
  constructor(slot, you) {
    Object.assign(this, { slot, you, m: new Mirror(slot), shot: slot === 'you' ? 'bust' : 'whole', light: 'noon', pose: 'stand', they: 'they/them', name: slot === 'you' ? 'Sam' : 'OutOfOffice', seed: 1 });
    if (slot === 'avatar') { this.m.scan(you); this.m.past = []; this.m.arrive('nobody'); }
    this.picks = slot === 'avatar' ? picks() : null;
    this.stage = new Stage(slot === 'avatar');
    this.was = this.m.code;
  }
  get state() {
    const { m, slot } = this;
    const origin = this.picks?.[1].at;
    return {
      slot, code: m.code, pages: m.pages(), undo: m.past.length > 0, redo: m.ahead.length > 0, shot: this.shot, light: this.light, lights: ['noon', 'lamplight', 'storm', 'crack'], pose: this.pose, poses: ['stand', 'turn', 'shout', 'walk', 'fight'],
      name: this.name, names: NAMES, they: this.they, theys: ['she/her', 'he/him', 'they/them'], ...(this.picks ? { picks: this.picks, ok: !!origin, ...(origin ? {} : { why: 'Choose an origin' }) } : { ok: true }),
    };
  }
  /** One line, as from the page. */
  say(line, b) {
    const [, word, ...rest] = line.split(' ');
    const arg = rest.join(' ');
    const { m, stage: s } = this;
    const row = () => m.rows.find((r) => r.k === rest[0]);
    switch (word) {
      case 'open': s.shot = this.shot; break;
      case 'set': if (!m.set(rest[0], +rest[1])) return false; this.look(row().shot); break;
      case 'dice': m.dice(arg || null); break;
      case 'keep': m.kept.has(arg) ? m.kept.delete(arg) : m.kept.add(arg); break;
      case 'undo': if (!m.back()) return false; break;
      case 'redo': if (!m.forth()) return false; break;
      case 'scan': m.scan(this.you); break;
      case 'code': return { code: m.code };
      case 'read': { const at = m.read(arg); if (!at) return false; m.step(); m.at = at; break; }
      case 'relatives': { const all = Array.from({ length: 6 }, (_, i) => m.kin(this.seed * 17 + i)); this.seed++; return { codes: all.map((k) => k.code), looks: all.map((k) => k.at) }; }
      case 'shot': this.look(arg); break;
      case 'spin': s.spin += +arg; return true;
      case 'zoom': s.zoom = Math.max(-9, Math.min(5, s.zoom + +arg)); return true;
      case 'light': this.light = s.light = arg; break;
      case 'pose': this.pose = s.pose = arg; s.move = null; break;
      case 'name': if (!arg.trim()) return false; this.name = [...arg.trim()].slice(0, 16).join(''); return true;
      case 'they': this.they = arg; break;
      case 'sheet': s.pass(+arg, b.t); s.spin = 0; s.zoom = 0; if (+arg === 4) this.look('alone'); return true;
      case 'pick': {
        const p = this.picks.find((x) => x.k === rest[0]);
        if (!p?.rows.some((r) => r.k === rest[1])) return false;
        p.at = rest[1];
        if (p.k === 'discipline') s.trade = p.at;
        else m.arrive(p.at);
        s.show(p.k, p.at, b.t);
        break;
      }
      case 'receipt': { const [d, o] = this.picks.map((p) => p.at); const x = PAST[o]; s.move = null; this.look('alone'); return { lines: [['You own', OWN[d]], ['You wear', WORN[lookOf(m.pages()).outfit] ?? '-'], ['You carry', x.carry], ['You know', x.know], ['You owe', x.owe], ['You lack', x.lack]], where: 'Landfall, in the grass', addie: ADDIE[d][o] }; }
      case 'done':
        if (this.slot === 'you') { this.look('photo'); s.cam = null; b.flash = b.t; b.emit({ e: 'shutter' }); return true; }
        b.up = null;
        return true;
      default: break;
    }
    if (m.code !== this.was) { this.was = m.code; b.emit({ e: 'looks', slot: this.slot, code: m.code }); }
    return this.state;
  }
  look(shot) {
    if (shot && shot !== this.shot) { this.stage.spin = 0; this.stage.zoom = 0; }
    // Nobody runs through a portrait.
    if (shot && !['whole', 'alone'].includes(shot)) this.stage.move = null;
    this.shot = this.stage.shot = shot ?? this.shot;
  }
  /** Somebody has baked a body: it takes a moment until it is put on. */
  dressed(code, t) {
    const at = this.m.read(code);
    if (at) this.next = { at, t: t + 0.14 };
  }
  paint(g, w, h, t) {
    if (this.next && t >= this.next.t) { this.stage.body = lookOf(this.m.pages(this.next.at)); this.next = null; }
    this.stage.paint(g, w, h, t, lookOf(this.m.pages()));
  }
}

export const you = new Glass('you');
const avatar = new Glass('avatar', you.m);
if (typeof window !== 'undefined') window.mirrors = { you, avatar };
export default {
  skin: 'night',
  up: true,
  hud: { part: 'create', time: '21:52', goal: undefined, boss: undefined, oath: undefined, party: undefined, danger: false, say: undefined },
  answers: { make: (line, b) => avatar.say(line, b) },
  paint: (g, w, h, t) => avatar.paint(g, w, h, t),
  dressed: (slot, code, b) => avatar.dressed(code, b.t),
};
