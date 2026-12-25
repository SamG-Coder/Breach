# Dual-life loops: pacing rules for Breach

[1] and [2] reached me through a page summariser, (K) is my own knowledge, unmarked lines are proposals. Story details are placeholders.

**First rule:** every half ends on a question only the other half can answer.

## 1. An office worth going back to

What makes it wanted:

- **Answers.** Last night gets explained at the office. If one colleague is the masked stranger, small talk becomes evidence.
- **Absurd seriousness.** Film the printer like a boss. Potionomics turns haggling into a card duel, Like a Dragon a shareholders' meeting into a battle (K).
- **Effects tonight.** Each choice carries a "Tonight:" label and pays off within five minutes of login.
- **Brevity.** Four to six minutes, over while still funny.

What makes it drag: errands on foot, talk without replies, stat points as wages, being the toll before the fun, solved puzzles. Moonlighter's shop fades once the right prices are known (K).

**Feeding.** Attention is the reason to keep the halves apart: Dave the Diver only clicked once diving and serving stopped happening together [1]. Dinner there depends on the dive [1], and the takings buy better gear (K). Breach should tie them tightly in story and loosely in numbers:

- Day to night, *means*: one perk, hint or ally. Worth 10 to 15 percent in a fight, never required.
- Night to day, *consequences*: new lines, running jokes, glitches. No numbers.

Friends should pay twice, in story and in battle, as in Persona 5 [2].

## 2. Slots, deadlines, energy

Pressure is pleasant when the limit is small, visible and honest. Two free slots a day are enough to make time precious; Persona 5 runs on that number [2].

- **Three labelled offers per slot.** What you leave returns later in another form.
- **Slots:** Monday 1, Tuesday 2, Wednesday 2 promised but 1 given, Thursday 1, Friday none, weekend all.
- **One deadline, three meanings.** Friday 18:00 is the office launch from Monday, the rematch from Tuesday, and from Thursday the hour the night world gets switched off.
- **No running clock.** The morning alarm rings when the night's story is done. Planners full of dates belong in free play.
- **Timers** only in mini-tasks of 45 to 90 seconds, where failure is funny, never final.
- **No energy bar.** It charges twice for one scarcity. Tiredness is a look, a joke and a plot point.

Anxiety comes from hidden results, permanent loss and being overruled. What players remember with irritation is Persona 5's cat sending them to bed [2]. The essay defends that as meaning; ninety minutes cannot earn it, so overrule the player once, on Wednesday. A flawless run there is out of reach without a guide [2], which turns choosing into homework. In Breach every route gets all story facts; only scenes and perks differ. Paralysis starts beyond three options, or with a second currency.

## 3. The curve

Schell's shape: hook, drop, rising peaks with valleys, climax, short release, repeated at every scale (K).

- **Share:** 30 percent day, 70 percent night. Nights run 7 to 15 minutes.
- **Peaks** about every 17 minutes: 7, 8, 6, 9, 10.
- **Ladder:** one enemy, three times. Lose in the opening, outlast it on Tuesday, beat it on Friday.
- **Low:** Wednesday evening, at half-time. The mistake at work is yours, and the one place where you shine is down for maintenance. Keep that day the shortest.
- **Finale:** minute 72 to 87, then five of calm.
- **Rest:** 60 to 90 seconds without enemies after each peak; 30 to 45 inside long fights, Left 4 Dead's range (K).
- **Hands:** never over eight minutes without something that uses combat timing.

**Each day breaks one rule of the loop.** Monday sets it, Tuesday lets you use it, Wednesday takes the night away, Thursday reverses the order, Friday removes the border, Saturday lifts the limits. One new verb per half: teach, test, twist.

## 4. The first ten minutes

- **0:00 Hook.** Mid-fight, face hidden. No logo, no lore.
- **0:15 First agency.** You move.
- **0:40 First fight.** Borrowed power teaches strike and dodge.
- **1:50 First laugh.** The killing roar is the desk phone. You stand in a meeting, in fighting stance.
- **2:30 Real face.** The badge photo, two presses if you like it, small on purpose.
- **4:00 First choice.** Help a colleague or leave on time.
- **6:00 First mystery.** A sign from the fight is on an ordinary parcel.
- **7:00 Avatar.** Headset on. Keep the scan in 40 seconds or shape for an hour; the story clock stops.
- **8:00 Second hook.** The gate opens on a wide view.
- **8:30 First fair fight.** Level one, your own skill.
- **10:00 First companion.** Masked, oddly well informed.

Prompts: eight words at most (K, George Fan), gone once obeyed.

## 5. Less repetition, better endings

- **Show once, shorten once, then cut.** The commute takes 40 seconds on Monday, clue included, 8 on Tuesday, then 2.
- **Mornings are one manga page** that changes with last night.
- **No mini-task more than twice,** the second time with a twist.
- **Novelty sits on top of the loop, never in its way** [1]. Breach can borrow the timed special guest whose reward is something new to do [1].
- **"Clock out"** opens after the one scene that matters, two minutes in.
- **Skipping is free.** One line says what was missed; "Let the day run" picks defaults in 30 seconds.
- **Defeat costs eight seconds.** Restart at the phase; the second time, the companion offers help.

**Ending a session:** peak, a minute of calm, one answer, one new question, a reward for logging off, save, three seconds of tomorrow, "Continue" preselected. Stardew Valley saves at bedtime and wakes you to something grown (K).

**Test it:** the story bot in `crates/core/src/game/quest.rs` already times every beat. Add reading time, three words a second, and fail the build above 7 minutes of day, or 20 seconds without input outside three marked scenes.

## A minute-by-minute skeleton for Breach

|Day|Part|Minutes|Tension|New|Carries over|
|---|---|---|---|---|---|
|Mon|Cold open|0-2|7|Borrowed power, an enemy too strong|A sign|
|Mon|Day|2-7|2-3|Badge, desk, colleagues, first choice|One perk; the sign on a parcel|
|Mon|Night|7-18|3-7|Avatar, open land, fair fights, companion|Companion knows your office nickname|
|Tue|Day|18-23|3-4|Two slots, first mini-task, suspects|Ally or hint for the dungeon|
|Tue|Night|23-35|4-8|Town, party, dungeon; the opening's enemy, to be outlasted|It talks like an office e-mail; rematch on Friday|
|Wed|Day|35-41|4-6|Overtime; a meeting fought with parry timing|An invitation|
|Wed|Night|41-48|1-6|Servers down, supper in person; at 46 the headset starts itself|Someone is still inside|
|Thu|Dawn|48-51|6|Night comes first, alone in an empty world|A code that opens a door at work|
|Thu|Day|51-56|4-6|Night rules leak between the desks; whom do you tell?|That colleague joins the party|
|Thu|Night|56-68|5-9|Full-party raid, won at a price|What Friday 18:00 means|
|Fri|Day|68-72|3-7|Eerily calm, then one straight run without slots|Every favour returns as help|
|Fri|Night|72-87|7-10|Office and world in one place; three phases, calm between|Everything|
|Sat|Epilogue|87-92|2-3|Who turns up depends on you|All slots open|
|Sun|Free play|open|3-8|One-minute days, nights without limit|Fresh gossip, fresh rifts|

About 75 minutes with skipping, 100 for the curious, avatar editing excluded.

## Sources

Read:

1. Joel Couture, "Into the depths of genre-bending restaurant and fishing sim Dave the Diver", Game Developer, 2023: https://gamedeveloper.com/design/dave-the-diver
2. Melissa Jane Lewis, "Life Will Change: Ludonarrative Dissonance and Procedural Revolution in Persona 5", First Person Scholar, 2020: https://www.firstpersonscholar.com/life-will-change/

Found, not read:

- "Blending Humor and Gameplay: Insights from Dave the Diver's Session" (GDC 2024): https://labs.invenglobal.com/articles/18786/gdc24-blending-humor-and-gameplay-insights-from-dave-the-divers-session

From memory: Schell, *The Art of Game Design*; Booth, *The AI Systems of Left 4 Dead*; Fan, GDC 2012.
