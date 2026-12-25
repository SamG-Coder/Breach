// A clerk made of cardboard: he knows the answers to all the cases of docs/research/05-office-games.md and behaves as
// the core will. `&case=12` puts that one on the desk, `&fast=1` lets the coffee cool and Nell's ruler come ten times as fast.
import { CASES } from './cases.js';

const q = new URLSearchParams(location.search);
const NAMES = { dom: 'Dom', nell: 'Nell', tam: 'Tam', halvard: 'Halvard', gwen: 'Gwen', osman: 'Osman', bea: 'Bea', addie: 'Addie' };
/** The file under the desk; see docs/DESIGN.md, 7. */
const FILE = {
  title: 'Lindqvist v. Tallowgate', deed: 'Engagement of one writer for one avenue. The studio and H. Lindqvist.',
  clauses: [[1, 'The writer delivers the Avenue complete, with its ending.'], [2, 'The studio pays him on delivery.'], [3, 'What no player has ever reached may be withdrawn.'], [4, 'The studio withdraws nothing without asking him first.'], [5, 'A notice of breach stays any withdrawal until morning.']],
  letter: ['Dear Mr. Lindqvist, the Avenue came complete, and your fee has been paid.', 'It is our best-loved street.', 'The ending has been withdrawn as unused: since launch no player has stayed until morning, and clause 3 permits it.', 'We know what it meant to you, so we didn\u2019t like to ask.', 'Everything else remains as you wrote it.'],
  from: 'Tallowgate, Player Happiness', answer: 4, why: 'They knew what it meant to him. They didn\u2019t ask.', proof: ['we didn\u2019t like to ask'],
  wrong: { 1: 'It came complete. They say so themselves.', 2: 'The fee has been paid.', 3: 'Clause 3 only gives permission. Permission can\u2019t be broken.', 5: 'There has been no notice of breach. Not yet.', 0: 'Read the last three sentences again, slowly.' },
  said: ['addie', 'I\u2019ve been stamped. I\u2019m evidence.'],
};
const DAYS = {
  mon: { list: ['1', '2', '3'], motto: 'A complaint is not a clause.', time: ['9:40', '10:05', '10:30'] },
  tue: { list: ['4', '5', '6'], motto: 'Count again. Then ask what is being counted.', new: { k: 'halvard', t: 'Behind the radiator. Hardly used.' }, time: ['10:20', '10:45', '11:15'] },
  wed: { list: ['8', '9', '4b'], motto: 'A clause that only explains a word can\u2019t be broken.', new: { k: 'bea', t: 'Show me where.' }, time: ['15:10', '15:30', '15:50'] },
  thu: { list: ['12', '10'], motto: 'One clause can send another home. And ask who promised.', new: { k: 'tam', t: '' }, time: ['14:00', '14:25'] },
  fri: { list: ['13', '14', '15'], motto: 'Look for what isn\u2019t there.', new: { k: 'dom', t: 'With the compliments of Captain Moss.' }, time: ['17:05', '17:20', '17:35', '17:50'] },
  free: { list: ['16', '7', '11'], motto: '', time: ['19:30', '19:45', '20:00'] },
  file: { list: ['file'], day: 'fri', motto: 'Look for what isn\u2019t there.', time: ['17:50', '17:58'] },
};

class Clerk {
  constructor(name) {
    this.day = DAYS[name];
    this.name = this.day.day ?? name;
    if (q.get('case')) this.day = { ...this.day, list: [q.get('case'), ...this.day.list.filter((x) => x !== q.get('case'))] };
    this.i = 0;
    this.open();
  }
  open() {
    const id = this.day.list[this.i];
    Object.assign(this, { id, c: id === 'file' ? FILE : CASES[id], tries: 0, whys: {}, marked: [], state: 'open', since: null, step: 0, struck: false, seals: null, unkept: null });
  }
  secs(b) {
    this.since ??= b.t;
    return (b.t - this.since) * (q.get('fast') ? 10 : 1);
  }
  coffee(b) {
    if (this.name === 'wed' || this.name === 'free' || this.id === 'file') return 'none';
    const t = this.secs(b);
    return ['steaming', 'warm', 'cold'][Math.min(2, (t > 50 ? 2 : t > 30 ? 1 : 0) + this.step)];
  }
  spans() {
    return (this.c.proof ?? []).map((p) => {
      const i = this.c.letter.findIndex((s) => s.includes(p));
      return [i, this.c.letter[i].indexOf(p), this.c.letter[i].indexOf(p) + p.length];
    });
  }
  say(b) {
    const { c, id, day } = this;
    const mine = id === '4b';
    const late = this.name === 'thu' || this.name === 'fri' || this.name === 'free';
    const open = this.state === 'open';
    const o = {
      day: this.name, i: this.i, of: day.list.length, motto: day.motto, new: day.new, id, kind: mine ? 'mine' : id === 'file' ? 'file' : 'case', title: c.title, deed: c.deed,
      clauses: c.clauses.map(([n, t]) => ({ n, t, ...(this.whys[n] ? { why: this.whys[n] } : {}) })), letter: c.letter, from: c.from,
      can: { kept: this.name !== 'mon', mark: (this.name === 'wed' || late) && !mine, cover: this.name !== 'mon' && !mine && id !== 'file' },
      t: +this.secs(b).toFixed(1), coffee: this.held ?? this.coffee(b), marked: this.marked, ruler: open && this.secs(b) > 60 && !mine ? this.spans()[0][0] : null, tries: this.tries, state: this.state, time: day.time[Math.min(this.i + (open ? 0 : 1), day.time.length - 1)],
    };
    if (this.unkept) o.unkept = this.unkept;
    if (mine) {
      const f = CASES[4];
      Object.assign(o, { struck: this.struck, first: { title: f.title, deed: f.deed, clauses: f.clauses.map(([n, t]) => ({ n, t })), letter: f.letter, from: f.from, stamped: 2 } });
    }
    if (!open) Object.assign(o, { answer: c.answer, why: c.why, proof: this.spans(), said: this.word(), last: this.i + 1 >= day.list.length }, this.seals ? { seals: this.seals } : {}, this.paid ? { paid: this.paid } : {});
    return o;
  }
  word() {
    if (this.state === 'shown') return { k: 'dom', w: 'Dom', t: 'My turn. It was the other one. It usually is.' };
    if (this.state === 'covered') return { k: 'nell', w: 'Nell', t: 'Done. You owe me a biscuit.' };
    const [k, t] = this.c.said;
    return { k, w: NAMES[k], t };
  }
  stamp(n, b) {
    if (this.state !== 'open') return this.say(b);
    const right = n === this.c.answer;
    this.tries++;
    b.emit({ e: 'stamp', ok: right, n, red: n > 0 });
    b.emit({ e: 'sfx', n: right ? (n ? 'stamp' : 'stamp_kept') : 'bounce', g: 0.9, p: 0, r: 1 });
    if (right) {
      this.held = this.coffee(b);
      const [i] = this.spans().map((s) => s[0]);
      if (this.id !== '4b' && this.id !== 'file') this.seals = [this.tries === 1, this.held === 'steaming', this.spans().some((s) => this.marked.includes(s[0])) && i !== undefined];
      this.paid = this.id === '4b' || this.id === 'file' ? 0 : 8 + 2 * this.seals.filter(Boolean).length;
      this.state = 'solved';
    } else {
      this.step++;
      if (n) this.whys[n] = this.c.wrong?.[n];
      else this.unkept = this.c.wrong?.[0];
      if (this.tries > 1) {
        this.held = this.coffee(b);
        this.paid = 4;
        this.state = 'shown';
      }
    }
    return this.say(b);
  }
  answers() {
    return {
      desk: (l, b) => this.say(b),
      'desk stamp': (l, b) => this.stamp(+l.split(' ')[2], b),
      'desk mark': (l, b) => {
        const i = +l.split(' ')[2];
        this.marked = this.marked.includes(i) ? this.marked.filter((x) => x !== i) : [...this.marked, i];
        b.emit({ e: 'sfx', n: 'marker', g: 0.8, p: 0, r: 1 });
        return this.say(b);
      },
      'desk strike': (l, b) => {
        this.struck = true;
        b.emit({ e: 'sfx', n: 'pen_stroke', g: 0.9, p: 0, r: 1 });
        return this.say(b);
      },
      'desk cover': (l, b) => {
        this.held = this.coffee(b);
        this.state = 'covered';
        return this.say(b);
      },
      'desk next': (l, b) => {
        if (this.i + 1 >= this.day.list.length) {
          this.shut = true;
          return true;
        }
        this.i++;
        this.held = null;
        this.paid = 0;
        this.open();
        return this.say(b);
      },
      'desk done': () => (this.shut = true),
    };
  }
}

const sitting = (name) => {
  const clerk = new Clerk(name);
  return { skin: 'day', hud: () => (clerk.shut ? {} : { up: 'desk', upn: 1 }), answers: clerk.answers(), clerk };
};
export default {
  many: {
    desk: sitting('mon'),
    'desk tue': sitting('tue'),
    'desk wed': sitting('wed'),
    'desk thu': sitting('thu'),
    'desk fri': sitting('fri'),
    'desk file': sitting('file'),
    'desk free': sitting('free'),
  },
};
