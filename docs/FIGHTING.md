# The fighting, in numbers

The law for `hero.rs`, `foe.rs`, `oath.rs`, `skills.rs`, `overtime.rs`, `party.rs` and everybody who builds an
enemy. The reasons are in `research/07-slf-combat.md`. Numbers are starting points: the bot in `bout.rs` and the
stopwatch in `pace.rs` decide, and whoever changes one changes it here, too.

**The sentence everything follows from: answers break, blows only kill.** Before this file the engine let
one break a boss by swinging long enough. That must not be possible again (there is a test for it: a bot that
only swings and never answers does not break a great enemy once in five minutes).

## 1. Answers

Three grades, by how late the answer came. The grade decides what one earns, never whether one lives.

| | In time | Clean | To the letter |
|---|---|---|---|
| Parry, ms before contact | 190 to 120 | 120 to 50 | 50 before to 50 **after** |
| Late dodge | 260 to 170 | 170 to 80 | 80 before to 30 after |
| Breath back, parry / dodge | 10 / 5 | 18 / 9 | 26 / 14 |
| Focus and Overtime | 1 | 2 | 4 |

- The 50 ms after contact hide in the pause that is there anyway when one is hit: the outcome stays open for three
  frames, a guard pressed in that time is a parry.
- Only *to the letter* slows time (0.22 for 0.6 s real). A guard that is simply up costs Breath and is no answer.
- The press leaves a stamp mark in a **ring** (the page draws it from `answer: {t, grade}`: t from -1 early to +1
  late, 0 dead centre), 0.6 s, beside the figure, never over a face. It is the ring of the office meeting.
- Dodging *past* him, within 60 degrees of where he stands, opens his weak side for 0.9 s. Dodging away costs a
  grade.
- Early presses: 0.25 s before a guard can be raised as a parry again (Twins 0.09).
- Assist "Generous": all windows half as wide again. It is an option, not a shame.

## 2. Weapons

| | Reach, tempo | Its own answer | Pays |
|---|---|---|---|
| **Longblade** | 2.35 m, 1.0 | Parry opens 240 ms before; a light within 500 ms is the **riposte** | Riposte 2.2 times the damage |
| **Twins** | 1.9 m, 1.45 | Parry opens 130 ms before, again after 90 ms; **half-step** of 1.8 m in 200 ms instead of the 4.5 m dodge while locked | Each further parry in a string counts one grade higher. Guard lets half through |
| **Gavel** | 2.6 m, 0.7 | **Clash**: from 240 ms into the heavy nothing stops it and it takes 40 percent less; if his blow lands within the last 160 ms before yours they meet | His blow is void, 12 percent composure, three notches. Costs 25 Breath |
| **Pike** | 3.4 m, 0.9 | **Set point**: guard held for 400 ms against whoever charges or leaps 4 m or more. **Vault**: jump at most 200 ms before a low sweep | Set: 12 percent and triple damage. Vault: a free plunge, 8 percent |

Each has its own chain of four, heavy, plunge, stance and sounds. The Pike does half damage within 1.2 m.

## 3. The ledger of composure, in percent of the bar

| Blow | Takes |
|---|---|
| Light chain, one to four | 0.25, 0.25, 0.5, 1 |
| Heavy, fully charged | 4, 7 |
| Parry by grade | 3, 6, 10 |
| Late dodge **with the counter**, by grade | 2, 5, 8 |
| Clash, set point / vault | 12 / 8 |
| Into the weak side | double |
| The handle (section 7) | 50 |
| A clause called rightly | everything |

Times 4 for common enemies, 1.7 for strong ones, 1 for area bosses, 0.8 for great ones, 1 for people. It comes back
at 1.5 percent a second after 3 seconds without a loss.

**Breach**: at nothing. Cracks of light run over the body from the last wound, 3.0 s open, everything is weak
side, damage 1.5. The first strike into it is the *entry*: common 6 times the attack, great 16 times, with the four
shots from `PICTURE.md`. Common enemies die of it. Then the bar is full again and 10 percent longer.

Health in multiples of the hero's attack: common 12 to 20, strong 150, area boss 240, one phase of a great enemy 330.
Length for a middling player: 5 s, 85 s, 150 s, 215 s, first breach after 22, 36 and 44 s.
Ordinary blows take 8 to 18 percent of the hero's health, heavies 25 to 35. No blow with less than 0.45 s of warning.
Follow-ups in a string 270 to 330 ms, and one string always keeps the same beat.

## 4. Aim and luck

No dice in damage. A blow into the **weak side** is critical: 1.5 times. The weak side is an arc behind whoever fights,
70 degrees and 0.6 more per point of Luck, 110 at most. Marked by nothing but a thin red edge on the outline.
Each critical fills the **coin** beside the health bar by 3 percent times (1 + Luck / 40). A full coin turns the next
killing blow into 1 health and 0.9 s of safety, with the ring of a coin on stone, and is spent. The Gambler may
toss a coin that is only half full: heads it counts as full, and he sees it in the air.

## 5. Arts, sentences, habits

- **Arts** cost time and nothing else: Dash Cut 14 s, Crescent 18, Full Stop 24, Wickfire 30, Afterimage 30, Paper
  Storm 40. Every answer takes 1, 2 or 3.5 s off all of them, by grade. For 12 s after falling under a third of one's
  health it counts double, then not again for 45 s.
- **Sentences.** An art pressed up to 320 ms before or 180 ms after the end of a counter, an entry, a third light or
  another art is linked: it starts 120 ms into its wind-up and hits 15 percent harder, the second link 30. *Full Stop*
  closes the sentence and gains 35 percent for each word before it, three at most. A hit, or 2.5 s of nothing, breaks
  it off. The finished sentence stands in the picture for 1.5 s ("Dash Cut, Crescent, Full Stop.") and in the nightly
  record.
- **Habits**: counted all night, by good use (hit somebody who was open, saved one from a blow, was a word in a
  sentence; to the letter counts double): parry, late dodge, counter, sprint, height, heavy, from behind, patience
  (three seconds without a blow, then an answer), reading (clauses found and called), standing by somebody, light
  (lamps, lanterns), greed. At log-off the three skills that fit best, never one already owned.
- **Growing**: level two after 10 good uses, three after 25.
- **Binding**: two at level three. 80 percent of each, and something new when both conditions hold at once; the longer
  recast of the two. The parents are gone, their habit counts stay at half. A middling player can bind one by the end
  of Thursday (test).

## 6. What the enemy may do

- **Tells.** Four colours, never by colour alone: a glint for what can be parried, a red edge for what must be dodged,
  a mark on the ground for an area, a hand held out for a grab.
- **The held breath.** One blow a phase can kill outright, at most every 30 s, announced for 1200 ms: sound falls by
  18 dB within 100 ms, the interface loses its ink except for the edge of his weapon, and in the last 300 ms the ring
  closes. Three ways to live: a clean parry, his own clause, a full coin. The first one of each fight always leaves
  one at 1 health: he shows it once.
- **Let them sign for it.** Heavy blows and blows marked on the ground hit everybody in the area, his own people, too:
  full damage and 25 percent composure before the class factor. Whoever left the area less than 400 ms earlier has
  answered cleanly. Whoever is hit twice by the same friend turns on him for 6 s. Never explained.
- **Notches.** Wear exists only for him. A parry leaves one in his weapon, to the letter two, a clash three. At 16
  (strong), 30 (area boss), 40 (a phase of a great one) it chips: a fifth less reach, his longest blow is off the list,
  the splinter is yours, the one material of that fight.
- **The eye.** A great enemy watches one person at a time; a thin line of ink shows whom. A clean answer holds it for
  4 s; whoever calls him (guard and light, 600 ms) takes it over. While you have it, friends do everything twice as fast.
  While a friend has it, his whole back is weak side. After 12 s that friend goes down.
- **He reads you** (people only). He remembers your last ten answers. If six are of one kind (parry, left, right, back,
  guard, *early*), every third string holds a feint against it: the blow stops after 350 ms and comes 280 ms later; his
  open hand gives it away 200 ms before. Answer it and he loses 8 percent and says something polite. Vary, and
  feints fall to one string in ten.
- **Phases.** At each phase mark health stops until the change is over. After death one starts at the phase, with
  what one had when it began.

## 7. Oaths, the call, the handle

`Oath { of, clauses: Vec<Clause> }`, `Clause { text, gives: Gift, breaks: When, known, seal: Whole | Trembling | Broken }`.
Gifts: `CannotFall`, `Untouched`, `LosesNothing`, `Swift`, `Unseen`. A clause *trembles* for 4 s when its condition
happened. **F** within 6 s: time 0.1, the oath hangs in the air (window `call`, the same page as `desk`), he picks a
clause or lets go. Right: composure to nothing, the seal cracks, the ten metre stamp, everybody within 12 m is thrown
back. Wrong or too late: OVERRULED, he gets 25 percent back, and for 8 s nothing can be called. Unknown clauses are
black bars with their length; being hit by one shows two words of it.

**The handle**: after one named great blow has been avoided it glints for 1.4 s; E or light within 3 m. Then the
picture of section 5 of the design: camera of its own, one or two seconds, steered with the stick, one more press
at the end for the full worth. Half the composure bar, once per 40 s.

**Vows** (from Thursday): guard and use together for 800 ms, from 6 m away or during a breach. One at a time, once a phase.

| Vow | While it holds | Broken by |
|---|---|---|
| I give no ground | You take 25 percent more composure | Backing off more than 3 m |
| I drink nothing | Arts come back 30 percent faster | A draught |
| After you | Counters and ripostes 60 percent harder | Striking before he has |
| Not a scratch, 40 s | Then: a quarter of his composure and a full coin | Losing health |
| By the bell, 120 s | 20 percent more damage | Him still standing at the bell |

If it breaks, your own seal cracks: open for 1.2 s, 30 percent less Breath for 20 s. Kept to the end of a phase it pays
one stat point, once per vow and enemy.

## 8. Overtime, death, learning

- Grade points fill the clock face: 100 is full. V: twelve seconds, tempo 1.25, no Breath spent, every light throws a
  sheet of paper after it, composure times 1.5, Addie in one's shape. Ends with one last cut (F or the time running out).
- **Borrow from tomorrow**: once a night, clock at least half full, V held for 900 ms. Sets the flag `owes`; the next day
  one break is slept through. Where there is none to lose, Addie refuses and says why. On Friday it costs nothing.
- **Known by heart.** Three right answers to a blow and it is known for good, through death, too: its name is written
  as it begins, its outline shows 120 ms sooner, answers to it take a fifth more.
- **Death**: 10 s, a page in red pencil that names the blow and the answer in eight words. In a great fight the phase
  begins again. After the second death by the same blow Addie offers a **rehearsal**: that blow alone, drawn in ink, at
  70, 85 and 100 percent speed, until three answers in a row are right. At most a minute, one key leaves it.
- A first meeting with a great enemy pays 1, 2 or 3 stat points for lasting 30, 60 or 90 s. Relieving him pays 30.

## 9. When each arrives

*Slanted* ones get a card, once, after the last enemy has fallen (`DESIGN.md`, "The forty-five"). All others are never
announced: they happen, and at most a margin note wonders about them.

| | |
|---|---|
| **clip** | light and dodge, on two plates |
| **Monday** | *the parry and its grades*; *composure and breach*; *the oath and the call*; the held breath; enemies hitting each other |
| **Tuesday** | *the weapon's own answer*; *arts*; weak side and coin; feints |
| **Wednesday** | *Wickfire* |
| **Thursday** | *vows* (Kind Regards teaches them); *binding*; sentences; notches |
| **Friday** | the eye; borrowing (Addie offers it in the pause between one and two); *staying* |
| from the start | blows known by heart, luck |

## 10. Tests that must stand

1. A bot that only swings never breaks a great enemy. A bot that answers in time does so in 60 to 80 s, cleanly 40 to 50,
   to the letter 28 to 38.
2. The parry pressed 40 ms after contact works; 60 ms after does not.
3. Every discipline beats the Toll Keeper, Dogear and the Registrar at the level the week gives, within a factor of
   1.4 of each other's time.
4. The Lamplighter of Monday cannot lose more than a hundredth of his health to anybody, and a bot that only runs
   lasts at least 60 s.
5. No blow in any table has less than 0.45 s of warning; no string changes its beat.
6. The held breath leaves 1 health the first time.
