# What the core and the page say to each other

One line of text goes in, JSON comes out. This file is the contract: what is written here is what the core sends,
and a test (`game::hud::tests::the_protocol_is_true`) reads the examples below and compares their keys with the
real thing. Whoever changes one side changes this file with it.

```js
game.update(dt); game.draw(dt);          // time passes, the picture is drawn
h = JSON.parse(game.hud(w, h));          // everything about this very picture
for (e of JSON.parse(game.events())) …   // everything that has happened since the last call
a = JSON.parse(game.command('desk stamp 2'));   // anything the page wants
```

Rules for all of it:

- Coordinates are in units of the page (`w` by `h`, as given to `hud`), distances in metres, times in seconds,
  shares from 0 to 1. Numbers have two decimals at most.
- A key that has nothing to say is left out. `h.up`, `h.boss`, `h.say` and all others marked *maybe* below are
  simply not there.
- Texts are ready to be shown: names and pronouns are filled in. Words between `*asterisks*` lean.
- People are named by their key in the cast (`k`: `nell`, `addie`, `regards`) for colours, portraits and voices,
  and by what the player may call them at this moment (`w` or `n`: "Nell", "A man in a grey coat").
- A command answers with an object, with `null` if it does not exist or has nothing to show, or with `true` or
  `false`: whether it did anything. Nothing the page sends can break a story.

## The loop of a window

`h.up` names the window the game wants open, `h.upn` counts openings (so that a second letter right after the first
is noticed). As long as `h.up` is there, nobody walks and nobody fights; the world itself goes on, except where a window
says otherwise. The page shows the window, asks it for its data by its name (`ui.ask('desk')`), acts with
`ui.ask('desk stamp 2')`, and asks again whenever something has changed. Every window understands `done`
(`desk done`, `read done`): put it away. If it may not be put away yet, the answer is `false`. When the game wants no
window any more, `h.up` disappears, and the page closes it.

Windows the *player* opens (`pause`, `map`, `book`) are opened by the page, which sends `pause 1` and `pause 0` around
them. Their data is asked for the same way. `book` and `map` may also be wanted by the game.

## `hud(w, h)`

`m` is the mode: `title`, `walk`, `play`, `talk`, `scene`, `dead`.

### Always

| Key | |
| --- | --- |
| `m` | the mode |
| `mood` | the music, one of the words in ARCHITECTURE, or `none` |
| `hum` | how loud the surroundings are, by name: `wind birds crickets water fire hall leaves rain office tram city sea`. What is silent is left out |
| `fade`, `white` | *maybe*: how much of the picture is covered, and whether in white |
| `ink` | *maybe*: `true` while a still for the page of a manga is being drawn; show nothing over it |

In the mode `title` there is one more: `relieved`, how many of the six have been relieved.

### While a week is being played (every mode but `title`)

| Key | |
| --- | --- |
| `part`, `step` | the stretch of the week and the step in it, for tests and for the curious |
| `day` | `Monday` … `Saturday`, `Next week` |
| `real` | one of the places by day: stationery, no glass |
| `place` | where we are, in words |
| `time`, `dark` | the clock on the wall (by night: the hour of the Marches), and whether the sun is down |
| `name` | the name on the badge by day, the handle by night |
| `sh` | how hard the picture shakes, for gamepads |
| `up`, `upn`, `uparg` | *maybe*: see above. `uparg` is there if the window needs a word to know what it is about |
| `goal` | *maybe*: `h` the heading, `t` the task, `n` how far (`"2/3"`, or empty), `at` *maybe* `[x, y, metres, ground x, ground y]` if it is in the picture |
| `use` | *maybe*: the thing to press E for: `[x, y, verb, what]` |
| `tags` | *maybe*: names over heads, `[[x, y, alpha, name], …]` |
| `say` | *maybe*: somebody says something in passing, over the game and not in a box: `n` counts, `k`, `w`, `t`, and `c` if it is called out in a fight |
| `pops` | *maybe*: numbers and words that jump out of hits: `[[x, y, metres, text, kind, age, seed], …]`; kinds `hit crit weak faint hurt heal block word alert shout entry` |
| `timer` | *maybe*: something with an end: `t` what, `left`, `of` |
| `tally` | *maybe*: something that is counted: `t` what, `n`, `of` |
| `perks` | *maybe*: what was brought along for tonight, `[[key, name, how many are left], …]` |

```json hud walk
{"m":"walk","mood":"office","hum":{"office":0.5,"rain":0.2},"part":"mon_day","step":"desk","day":"Monday","real":true,
 "place":"Breach Notices","time":"9:40","dark":false,"name":"Sam","sh":0,"pay":12,"slots":[1,1],
 "goal":{"h":"Monday","t":"Sit down at your desk","n":"","at":[612.5,300,4.2,608,352]},
 "use":[640,420,"Sit down at","your desk"],
 "tags":[[410,220,1,"Nell"]]}
```

Only by day: `pay`, what is in the pocket; `slots` *maybe*, how many free slots are left today and how many there were.

### `play`

Everything above, and:

| Key | |
| --- | --- |
| `hp`, `hpm` | health and how much there can be |
| `br` | breath, 0 to 1 |
| `fo`, `fom` | focus, which arts cost, and how much there can be |
| `lvl`, `xp`, `points`, `coin` | level, the share of the way to the next, points to spend, money of the night |
| `disc` | the discipline: `longblade twins gavel pike` |
| `draughts`, `dcd` | how many, and seconds until the next can be drunk |
| `arts` | four places, `null` or `{k, n, c, cd, ok, lvl}`: key, name, what it costs, share of the wait that is left, whether there is focus enough, level |
| `ot`, `oton` | the clock face of Overtime, 0 to 1, and whether it is on |
| `addie` | how far away her help is: 0 it is there, 1 just used; *maybe*, from Monday night on |
| `danger` | somebody means harm |
| `head` | where the camera looks, for the compass |
| `dial` | the compass: `[[kind, bearing, metres], …]`; kinds `goal foe friend person tear inn` |
| `near`, `first` | how many are after us, and *maybe* how far away the nearest is |
| `coming`, `parry` | *maybe*: seconds until the next blow lands, and whether a blade can meet it |
| `behind` | *maybe*: blows from outside the picture, `[[bearing, how far wound up], …]` |
| `lock` | *maybe*: whom one has an eye on, `[x, y]` |
| `foes` | *maybe*: whoever has a bar over the head, see the example. `co` composure, `w` about to strike, `open` breached, `t` locked on to |
| `boss` | *maybe*: the great one: `n`, `s` what stands under the name, `hp`, `lag`, `co`, `open`, `w`, `lvl` as text |
| `oath` | *maybe*: the oath of the one we are fighting: `n` its name, `seals` one word for every clause (`unknown known broken cracked harmless torn`), and `call` *maybe* while a seal trembles: `left`, `of` |
| `party` | *maybe*: who fights at our side: `[{k, n, hp, up, x, y}, …]`, `x` and `y` only if they are in the picture |
| `steady` | *maybe*: steady hands that are left |
| `close` | *maybe*: a look into somebody's eyes: `k` how far it has got, `n` whose, `foe` |

```json hud play
{"m":"play","mood":"battle","hum":{"wind":0.4,"crickets":0.6},"part":"mon_night","step":"three","day":"Monday","real":false,
 "place":"Landfall","time":"18:20","dark":false,"name":"OutOfOffice","sh":0.1,
 "goal":{"h":"Landfall","t":"Turn back the Blots","n":"1/3","at":[700,340,9,702,390]},
 "hp":84,"hpm":118,"br":0.82,"fo":31,"fom":60,"lvl":2,"xp":0.4,"points":3,"coin":12,"disc":"longblade",
 "draughts":3,"dcd":0,"arts":[{"k":"dashcut","n":"Dash Cut","c":18,"cd":0.4,"ok":true,"lvl":1},null,null,null],
 "ot":0.35,"oton":false,"addie":0,"danger":true,"head":1.2,"dial":[["goal",0.4,9],["foe",0.35,8]],
 "near":2,"first":4.1,"coming":0.5,"parry":true,"behind":[[2.8,0.6]],"lock":[640,300],
 "foes":[{"i":7,"x":690,"y":250,"d":6.2,"hp":0.7,"lag":0.8,"co":0.5,"lvl":1,"n":"Blot","w":true,"open":false,"t":true}],
 "boss":{"n":"The Toll Keeper","s":"None shall pass","hp":0.8,"lag":0.85,"co":0.6,"open":false,"w":false,"lvl":"4"},
 "oath":{"n":"The terms of Tollbridge","seals":["known","known"],"call":{"left":2.6,"of":4}},
 "party":[{"k":"quiet","n":"Big Quiet","hp":0.9,"up":true,"x":500,"y":260}],"steady":2,
 "say":{"n":12,"k":"addie","w":"Addie","t":"It crouches first.","c":true},
 "pops":[[640,280,5,"24","hit",0.2,0.61]]}
```

### `talk`

```json hud talk
{"m":"talk","mood":"office","hum":{"office":0.5},"part":"mon_day","step":"floor","day":"Monday","real":true,
 "place":"Breach Notices","time":"9:20","dark":false,"name":"Sam","sh":0,
 "talk":{"n":4,"k":"dom","w":"Dom","t":"Leave that. It's load-bearing.","c":18,"d":false,"p":["It's a folder.","Of course."],"wait":false}}
```

`n` counts lines, `c` how many letters have been said, `d` all of them, `p` the answers (shown once `d`), `wait` something
else is happening before it goes on: hide the box. `next` goes on, `choose 0` takes the first answer. Speakers that nobody
sees have keys as well: `tallowgate` (announcements), `phone`, `terms`, `memo`, `bartleby`.

### `scene`

Bars, no HUD. `skip` leaves it. *Maybe* `card`: `{t, x, k}`, words over the picture (`k`: `place black title day`).

### `dead`

```json hud dead
{"m":"dead","mood":"none","hum":{"wind":0.3},"part":"mon_night","step":"three","day":"Monday","real":false,
 "place":"Landfall","time":"18:20","dark":false,"name":"OutOfOffice","sh":0,
 "dead":{"why":"Sat on by a Blot","left":7.5,"of":10,"help":false}}
```

`dead go` shortens the wait. If `help` is true, Addie has offered hers: `dead help` takes it.

## Buttons

`buttons()` gives their names in the order `button(i, down)` counts them:

`attack guard dodge jump lock use call addie art1 art2 art3 art4 draught overtime walk run`

| | Usual key | |
| --- | --- | --- |
| `attack` | left mouse | strike, hold for a heavy blow |
| `guard` | right mouse | guard, parry; in the meeting: nod |
| `dodge` | Shift | dodge, hold to sprint; by day: a brisk walk |
| `call` | F | call a breach while a seal trembles; on the desk: the stamp |
| `addie` | Q | she helps in a fight, and shows the way outside of one |
| `overtime` | V | when the clock face is full |
| `run` | the edge of a stick | faster, without the leap that `dodge` begins with |

## Windows

### `badge` and `make`: both mirrors

`badge` is the kiosk in the lobby (slot `you`), `make` the antechamber (slot `avatar`). Both speak through `make …`; the page
sends `make open you` or `make open avatar` first, and gets the whole state, as it does after every other word below.

```json make
{"slot":"avatar","code":"4a0b11","pages":[{"name":"Hair","kept":false,"rows":[
  {"k":"hair.cut","t":"Cut","shot":"bust","live":false,"at":3,"tiles":["Crop","Bob","Coils","Braids"]},
  {"k":"hair.tint","t":"Colour","shot":"bust","live":false,"at":0,"swatch":[["Ink","#191d2a","#384056"],["Chestnut","#4a2c18","#8a5a34"]]},
  {"k":"hair.long","t":"Length","shot":"back","live":false,"at":4,"slide":["short","long",9]}]}],
 "undo":true,"redo":false,"shot":"bust","light":"noon","lights":["noon","dusk","torch","neon"],"pose":"stand",
 "poses":["stand","turn","shout","walk","fight"],
 "name":"OutOfOffice","names":["SoftDeadline","Unmuted","Notwithstanding"],"they":"they/them","theys":["she/her","he/him","they/them"],
 "picks":[{"k":"discipline","t":"Discipline","at":"longblade","rows":[
   {"k":"longblade","t":"Longblade","plus":"The widest parry","minus":"Nothing special without it","x":"One edge, one answer."}]}],
 "ok":false,"why":"Choose an origin"}
```

`picks` is there for the avatar only. `ok` says whether `make done` would be taken, `why` what is still missing.

| | |
| --- | --- |
| `make set hair.cut 5` | |
| `make dice` / `make dice Hair` | all pages, or one. Kept pages stay as they are |
| `make keep Hair` | the padlock of a page, on and off |
| `make undo` / `make redo` | without limit |
| `make code` | `{"code":"…"}`; `make read 4a0b11` takes one, `false` if it is none |
| `make scan` | the avatar becomes what the badge shows |
| `make relatives` | `{"codes":[six codes of near relatives]}`, for `make read` |
| `make shot face` | `whole bust face eyes back`; otherwise the camera follows the row that was touched last |
| `make spin 0.4`, `make zoom -1` | radians, steps |
| `make light dusk`, `make pose shout` | |
| `make name …`, `make they she/her` | names are cut to 16 characters; `false` if nothing is left |
| `make pick discipline twins`, `make pick origin clerk` | |
| `make done` | the shutter, or the dive |

Whenever the body has to be made anew the core sends `{"e":"looks","slot":"avatar","code":"…"}`. The page lets a worker bake it
(`bake_looks(1, code, rough)`; slot 0 is `you`, 1 is `avatar`) and hands the bytes to `game.reshape(1, bytes)`. Until then the old
body stays; if another event has come meanwhile, the older bytes are thrown away. Rows with `live` change the face alone, at
once, and send nothing.

### `desk`

The law is `docs/research/05-office-games.md`; the core keeps all of it.

```json desk
{"day":"tue","i":0,"of":3,"motto":"Count again. Then ask what is being counted.",
 "new":{"k":"halvard","t":"Behind the radiator. Hardly used."},
 "id":"4","kind":"case","title":"Thirteen on the Ferry","deed":"Harbour licence. The town and Captain Moss.",
 "clauses":[{"n":1,"t":"The ferry carries at most twelve passengers.","why":"Twelve passengers. The captain isn't one of them. He works there."}],
 "letter":["I counted thirteen people on board: twelve passengers and the captain, with his cap on.","We left at 14:04, because a man was running along the pier with a birthday cake."],
 "from":"A passenger","can":{"kept":true,"mark":false,"cover":true},
 "t":12.4,"coffee":"steaming","marked":[],"ruler":null,"tries":1,"state":"open","time":"10:20"}
```

| Key | |
| --- | --- |
| `i`, `of` | the case and how many there are in this sitting |
| `new` | *maybe*: what is new on the desk today, with whose note. No tutorial, a thing |
| `kind` | `case`; `mine` for the notice that comes back (4b, with `first`: the case as it was, `clauses`, `letter`, `stamped`); `file` for the last one |
| `clauses[].why` | *maybe*: this one was stamped and bounced off; why it was kept |
| `letter` | in sentences, which are what one underlines |
| `can` | the green stamp KEPT; the marker; asking Nell to cover |
| `coffee` | `steaming warm cold`, `none` when there is no clock |
| `marked` | sentences that are underlined |
| `ruler` | the sentence Nell has slid her ruler under, or `null` |
| `state` | `open`; `solved`; `shown` (Dom has solved it aloud); `covered` (Nell has) |

After `solved`, `shown` or `covered` there is more:

```json desk solved
{"answer":2,"why":"14:04 isn't on the hour, not even for cake.","proof":[[1,0,16]],"seals":[true,true,false],"paid":14,
 "said":{"k":"dom","w":"Dom","t":"Breach, by four minutes. Add a note that we would have raised our hands too."},"last":false}
```

`answer` is a clause or 0 for KEPT. `proof` lists `[sentence, from, to]`: the letters that light up. `seals`: first try, coffee,
proof. `last`: `desk next` ends the sitting.

| | |
| --- | --- |
| `desk stamp 2` | clause 2; `desk stamp 0` is KEPT. The answer is the state again |
| `desk mark 1` | underlines sentence 1, and again takes it back |
| `desk strike` | the pen goes through one's own red stamp (`kind` `mine` only) |
| `desk cover` | Nell does it, without seals or penalty |
| `desk next` | the next case |
| `desk done` | gets up; what is left stays on the desk. `false` while the story needs it |

The stamp itself is an event (see below), so that sound and shake do not wait for the answer.

### `meet`

The meeting is performed in the world: the page draws the sentence, the ring, and one word per nod. `meet` gives the agenda once;
what changes from picture to picture is in the HUD, which also stays there while `up` is `meet`.

```json meet
{"day":"tue","title":"The Budget","by":"gwen","len":60,"early":0.4,"late":0.1,"parry":0.19,"rule":"A nod counts as a signature. If it would promise something, don't.",
 "lines":[{"i":0,"t":5,"text":"Good morning. I've brought slides.","taps":[[27,33]],"kind":"single","offer":false,"arm":1.05,"ring":true,"glow":true}]}
```

`t` is the second of the (first) tap, `taps` the letters it falls on (two of them for a `double`, 0.6 s apart; `held` is a single
with a pause in it), `arm` how long before the tap the arm begins to move. The page schedules its sounds by `t` and `meet.t`.

In the HUD, as long as the meeting is on: `meet`:

```json hud meet
{"t":14.62,"i":2,"said":0.66,"in":0.38,"arm":0.8,"ring":0.4,"mark":"star","glint":false,"streak":2,"steady":0.5}
```

`said`: how much of the sentence has been read out; `in`: seconds to the tap; `arm`: 0 at rest, 1 drawn back; `ring` *maybe*: 1
closing to 0, gold in the last 0.19 s; `mark` *maybe*: `star` nod, `cross` an offer; `steady`: the share of the points so far.

`meet nod` is a nod now; `meet nod 14.98` one at that second of the meeting: judge by the time stamp of the press, corrected by
the page. The button `guard` nods as well. After the last line `up` stays `meet` and there are minutes, until `meet done`:

```json meet minutes
{"over":true,"share":0.86,"steady":2,"minutes":"Decisions reached: none. You looked interested.","signed":["The weekend shift"],"asleep":false}
```

`meet skip` lets the day run: half the points, no jokes.

### `slots`

```json slots
{"title":"Lunch","x":"Half an hour. One thing.","rows":[{"k":"nell","who":"nell","n":"Nell","t":"I have two sandwiches and a drawing of a bridge.","tonight":"The Toll Keeper's first clause is known."}]}
```

`slots pick nell`. `slots done` leaves it (whatever is left comes back in another form).

### `phone`

```json phone
{"app":"chat","title":"Tam L.","at":"8:12","rows":[{"k":"tam","w":"Tam","me":false,"t":"did you SEE the clip"}],"answers":["Which clip?"],"more":true}
```

`app` is `chat boards clip news`. On `boards` a row has `n` (likes) instead of `me`. `phone next` brings the next message,
`phone answer 0` writes one, `phone done` puts it away.

### `read`

```json read
{"skin":"file","title":"Lindqvist v. Tallowgate","body":["Filed three years ago.","Nobody has signed for it."],"sign":"H. Lindqvist","tick":{"t":"I have actually read this.","on":false},"more":false}
```

`skin` is `letter file terms board card note poster oath`. `tick` *maybe*: `read tick 1`. `more` *maybe*: there is another page,
`read next`. `read done` puts it down.

### `oath`

Opened by F while a seal trembles: the world runs at a tenth, and the oath hangs in the air exactly as a contract lies on the
desk. `call` counts down how long one may think.

```json oath
{"n":"The terms of Tollbridge","who":"toll","by":"The Toll Keeper","clauses":[{"n":1,"t":"None shall pass who has not paid.","s":"known"},{"n":2,"t":"","s":"unknown"}],
 "call":{"left":9.5,"of":12},"hint":"Something has just rung."}
```

`s` is `unknown known broken cracked harmless torn`; the text of an unknown clause is empty (black it out). `oath call 2` stamps it,
`oath done` lets the moment pass. What comes of it is an event: `breach` or `overruled`.

### `smith`

Joss, the inn and whoever else sells something; `k` says who: `joss quince pym`.

```json smith
{"k":"joss","w":"Joss Ferrow","t":"The Forge","x":"Bring it here. Gently.","coin":120,"rows":[
 {"id":"edge","p":"blade","t":"Longblade +1","x":"Attack 14 to 17","cost":[["coin","Coin",40,120],["ash","Lamp ash",1,3]],"own":0,"done":false,"ok":true}]}
```

`cost`: icon, name, price, what one has. `smith buy edge`, `smith done`.

### `bind`

```json bind
{"skills":[{"k":"countersign","n":"Countersign","lvl":3,"use":1,"art":false,"x":"A late parry answers by itself."}],
 "pairs":[{"a":"countersign","b":"crescent","k":"replyall","n":"Reply All","x":"A parry answers everybody around you.","ok":true,"known":true}],"said":"Two into one. It can't be undone."}
```

`bind make replyall`, `bind done`. A pair nobody has heard of has `known` false and an empty name.

### `record`

The end of a night, under forty seconds.

```json record
{"night":"Monday","n":1,"rows":[["Blots turned back","7"],["Blows met with steel","4"],["Lasted against the Lamplighter","0:47"]],
 "habits":[["Late dodges",9],["Parries",4]],
 "offers":[{"k":"slipstream","n":"Slipstream","art":false,"x":"A late dodge makes you faster for a while.","why":"You dodged late nine times."}],
 "kept":null,"posts":[{"by":"fourlamps","t":"somebody LASTED tonight. grey hair, two swords","n":212}],"lvl":[1,4],"coin":37}
```

`record keep slipstream`, `record done` (which keeps the first if none was chosen).

### `page`

A page of a manga between two days. `kind` is `morning` or `credits`.

```json page
{"kind":"morning","day":"TUESDAY","x":"The palm still tingles.","panels":[{"i":0,"sfx":"DONG","t":"","at":[0.5,0.4],"big":true}],"rows":[]}
```

Each panel is a picture from the night, drawn anew in ink. `page still 0` makes the game show panel 0 and nothing else; `h.ink` is
true from the first picture that shows it. Wait a dozen pictures for the edges to settle, copy the canvas around `at`, ask for the
next one. `page done` turns the page; the morning is behind it already. In the credits `rows` are `[[what, who], …]`.

### `book`

Everything about oneself, for the key that opens it.

```json book
{"name":"OutOfOffice","badge":"Sam","lvl":2,"xp":12,"need":60,"points":3,"coin":12,"pay":24,"hp":84,"hpm":118,"atk":14,"origin":"Clerk","disc":"longblade",
 "stats":[{"k":"vigour","t":"Vigour","x":"More health.","n":5}],"weapon":{"k":"long0","t":"Dented longblade","x":"Honest.","plus":0,"atk":10},
 "skills":[{"k":"slipstream","n":"Slipstream","lvl":1,"use":0.3,"art":false,"slot":null,"x":"A late dodge makes you faster for a while."}],"slots":4,
 "things":[{"k":"draught","t":"Draught","x":"Red, warm, not wine.","n":3}],
 "oaths":[{"n":"The terms of Tollbridge","by":"The Toll Keeper","clauses":[{"n":1,"t":"None shall pass who has not paid.","s":"known"}]}],
 "titles":["Fine Print"],"notes":[{"t":"Served","x":"World's End. Friday, midnight."}],"friends":[["nell","Nell",1]],"cases":[5,1]}
```

`book stat 2` spends a point, `book unstat 2` takes back one spent since the book was opened, `book art crescent 1` puts an art on key 1
(`book art crescent` takes it off). `cases`: right, wrong.

### `map`

```json map
{"x":-300,"z":320,"yaw":0.7,"x0":-680,"z0":-680,"side":1360,"inside":false,"marks":[{"k":"goal","x":-130,"z":215,"t":"Tollbridge","on":true}],"trail":[[-300,320]],"t":"Landfall","sub":"Where everybody falls out"}
```

`chart(n)` of the module draws the sheet underneath. Marks: `goal name inn person tear`.

## Events

Every event has `e`. All of them can be ignored.

| `e` | | |
| --- | --- | --- |
| `sfx` | a sound of the world or the interface | `{"e":"sfx","n":"stamp","g":1,"p":-0.2,"r":1}` |
| `save` | keep this | `{"e":"save","d":"v=1\n…","at":"Threshold","t":"Tuesday night: Pages"}` |
| `looks` | a body has to be baked | `{"e":"looks","slot":"avatar","code":"…"}` |
| `part` | another stretch begins | `{"e":"part","k":"tue_night","t":"Pages","x":"Tuesday night"}` |
| `toast` | a small notice at the edge | `{"e":"toast","k":"perk","t":"Tonight","x":"The Keeper's first clause is known."}`; kinds `note goal perk slot title pay thing oath friend case` |
| `thing` | something for the pocket | `{"e":"thing","k":"ash","t":"Lamp ash","n":2}` |
| `coin`, `pay` | money of the night, money of the day | `{"e":"coin","n":12}`, `{"e":"pay","n":14}` |
| `xp`, `level` | | `{"e":"xp","n":20}`, `{"e":"level","n":3}` |
| `skill` | a skill was kept, has grown, was bound | `{"e":"skill","k":"slipstream","n":"Slipstream","lvl":2,"how":"grown"}`; `how` is `kept grown bound` |
| `learn` | now is the moment to teach this | `{"e":"learn","k":"call"}`; words: `move strike heavy dodge guard lock draught jump use arts overtime call addie nod stamp mark` |
| `boss` | the card of a great one | `{"e":"boss","n":"The Last Lamplighter","s":"First of the six","d":3.2}` |
| `region` | a banner | `{"e":"region","k":"paperwood","t":"Paperwood","x":"Some of it is still legible","new":true}` |
| `caption` | words over the picture | `{"e":"caption","k":"place","t":"Monday, 8:12","x":"Drizzle.","d":3}`; kinds `place black title day sfx` |
| `world` | an announcement to thirty million people | `{"e":"world","t":"THE LAST LAMPLIGHTER HAS BEEN RELIEVED OF HIS OATH","x":"By OutOfOffice and three others","d":8}` |
| `post` | somebody writes on the Boards, live | `{"e":"post","by":"wickwatcher","t":"bring a light"}` |
| `stamp` | on the desk | `{"e":"stamp","ok":true,"n":2,"red":true}`; `n` 0 is KEPT, `red` false the green stamp |
| `tap` | the pointer hits the board | `{"e":"tap","i":3}` |
| `nod` | how a nod was | `{"e":"nod","i":3,"how":"dot","word":"On the dot."}`; `how` is `dot polite late fidget signed sat missed` |
| `meeting` | something happens in the room | `{"e":"meeting","k":"biscuit"}`; `biscuit charts plant asleep` |
| `served` | the wick on the palm | `{"e":"served"}` |
| `tremble` | a seal trembles: call it! | `{"e":"tremble","secs":4}` |
| `breach` | called right: the stamp comes down out of the sky | `{"e":"breach","n":2,"t":"The Keeper shall strike no one before the bell.","by":"The Toll Keeper"}` |
| `overruled` | called wrong | `{"e":"overruled","n":1,"x":"Nobody has passed. Yet."}` |
| `clause` | a clause has come to light | `{"e":"clause","n":2,"t":"…","of":"The Toll Keeper"}` |
| `entry` | the first strike into a breach | `{"e":"entry"}` |
| `overtime` | | `{"e":"overtime","on":true}` |
| `phase` | the fight changes | `{"e":"phase","n":2}` |
| `shutter` | the badge photo is taken | `{"e":"shutter"}` |
| `credits` | the end | `{"e":"credits"}` |

## Commands that belong to no window

| | |
| --- | --- |
| `title 1`, `title 0` | the title picture behind the menu, on and off |
| `new` | a new week, from the clip on |
| `load <text>` | goes on from a stored one, `false` if it makes no sense |
| `store` | the present one as text, `""` if there is nothing worth keeping |
| `pause 1`, `pause 0` | |
| `next`, `choose 0`, `skip` | conversations and scenes |
| `dead go`, `dead help` | see above |
| `set ease 1` | 0 gentle, 1 as meant, 2 sharp |
| `set relax 1` | relaxed timing: all windows of parries and nods times 1.5 |
| `set ring 1`, `set marks 1`, `set slowly 1` | in the meeting: keep the ring, keep the colours, 1.5 s more between lines |
| `set lag 0.08` | seconds a press arrives late (loudspeakers, headphones), for the meeting |
| `set still 1` | reduced motion: no shake, no sticky note in the face |
| `set flash 1`, `set shake 0.6`, `set fov 1`, `set light 1`, `set eyes 1`, `set peril 0`, `set patience 1` | drawings at heavy blows, shake, field of view, brightness, locking on to great ones, the colour of danger (0 red, 1 blue, 2 yellow), how long lines stay |
| `lull 1` | the world holds back while somebody looks for a key |
| `part tue_night`, `part tue_night hunt` | jumps there with everything one would have by then |
| `parts` | `[{"k":"clip","day":"Monday","t":"The Clip","steps":["…"]}, …]` |

## Sounds the core asks for

Besides those of the engine: `stamp stamp_kept bounce paper marker pen_stroke ruler mug nod nod_early cough tap_board glint_soft sugar
biscuit forehead tram_bell tram_door lift shutter printer phone_buzz message visor_on dive crane fold unfold lamp_on lamp_off lamp_break
pole pole_swing served tremble call_open breach stamp_sky seal_crack overruled entry clock_full overtime_on overtime_end card blot hop
crease folded bell_toll drawer usher registrar lantern crowd_far crowd relieved`. A name nobody has recorded is silent.
