# How Breach is put together

Rust for the game and the picture, plain JavaScript for the page, JSON between them. No assets are loaded
except sound: everything one sees is made by code.

| Part | What it holds |
| --- | --- |
| `crates/core` | The game without any graphics API: people, places, fights, the week |
| `crates/render` | The renderer (wgpu and WGSL) |
| `crates/web` | The thin layer between the two and the page |
| `crates/shot` | Pictures without a window: characters, places, scripted play |
| `crates/serve` | A local server |
| `web` | The page: every window, the HUD, keys, touch, gamepad, sound |
| `docs` | The design (the law), this file (the contracts), the research |

Space is right-handed, y up, metres. People and beasts are modelled facing -Z, props and houses with their
front at +Z, weapons point up around the grip. Yaw 0 looks along -Z (`math::yaw_dir`).

## Who owns what

One file, one owner at a time. Whoever does not own a file reads it and leaves it alone. These registries are
shared, one line at a time: `lib.rs`, `cast.rs` (`Who`, `ALL`, `dress`), `Gear`, `shot/src/main.rs` (one line
in `main`, the rest in a file of your own).

```
crates/core/src/
  math mesh sdf rig body head tailor anim gesture kit scene fx doll    the engine: change it only additively
  looks/      what one looks like: rows, codes, the maker of bodies
  people/     everybody by name; things.rs is what they carry
  monsters/   blots, creases, folk (two legs), giants (two buildings)
  sets/       places off the map, one file each
  marches/    the world of the night: land, landfall, toll, threshold, paperwood, cut, avenue
  game/       the rules
    mod.rs flow.rs week.rs     the loop, the stretches, the calendar and the save file
    stretch/*.rs               one stretch of the week each, with its script beside it (*.txt)
    hero.rs foe.rs data.rs shots.rs cam.rs       fighting
    oath.rs                    clauses, composure, breach, the call
    skills.rs overtime.rs      habits, arts, binding; the clock face
    party.rs addie.rs hal.rs   friends at one's side, the crane, the Lamplighter
    desk.rs meeting.rs         the two games of the day
    make.rs                    both mirrors: badge and avatar
    record.rs                  the end of a night
    pace.rs                    a player with a stopwatch (tests)
web/
  main.js boot.js ui.js keys.js pad.js touch.js parts.js      the frame
  ui/<name>.js + ui/<name>.css                                 one window each
  hud.js sound.js music.js voice.js
```

## Places

A place off the map is a file in `sets/` with `AT`, `floor(l)`, `env(eye, air)` and `build(p)`; inside of it
everything is measured from `AT`. `sets::zone(p)` says where a point is, `Zone::real()` whether it is one of
the day. `World::only(zone)` builds one place alone, which takes milliseconds.

**Named spots** are the contract between those who build a place and those who tell a story in it:
`p.w.spots.insert("desk you", Spot { pos, yaw })`, position in the world, yaw as a person would stand or sit
there. Everything a story needs is a spot; a place must have all of these and may have more.

| Place | Spots |
| --- | --- |
| tram | `tram you` (seat), `tram stand 1..4`, `tram seat 1..4`, `tram door`, `tram poster`, `tram window` |
| office | `lift`, `reception`, `badge mark`, `badge camera`, `desk you`, `desk nell`, `desk dom`, `desk tam`, `desk 5..8`, `folder` (under your desk), `meeting you`, `meeting 1..6`, `meeting screen`, `kitchen`, `kettle`, `sill`, `printer`, `cabinet`, `trolley`, `cupboard`, `calendar`, `stairs` |
| roof | `roof door`, `roof you`, `roof 1..4`, `roof edge`, `roof chair`, `roof lamp` |
| flat | `flat door`, `flat you`, `flat bed`, `flat dive` (the chair with the visor), `flat kitchen`, `flat window`, `flat parcel`, `flat cat`, `flat mirror`, `up chair`, `up curtains`, `up kettle`, `up tree`, `up lamp` |
| street | `street you`, `street stop`, `noodle door`, `noodle you`, `noodle 1..3`, `noodle sol` |
| ante | `ante you` (the avatar), `ante eye`, `ante terms`, `ante gate`, `ante shadow` |
| archive | `archive in`, `archive hall`, `archive aisle 1..3`, `drawer 1..5`, `archive court`, `registrar`, `oath`, `archive out` |
| marches | `landfall`, `landfall view`, `blots 1..3`, `toll board`, `toll keeper`, `toll bell`, `toll far`, `avenue head`, `avenue mid`, `worlds end`, `last lamp`, `hal`, `west gate`, `east gate`, `north gate`, `square`, `inn bed`, `inn door`, `oona`, `joss`, `quince`, `pym`, `board`, `paperwood edge`, `paperwood deep`, `cut south`, `cut duel`, `cut north`, `archive mouth`, `crowd 1..60` |

Things that move or change are models kept in `World::movers` (or a map by name, `World::moving["drawer"]`) and
drawn by the stretch. The lamps of the Avenue are `World::avenue: Vec<Post>`; how brightly each burns is in
`Game::wicks: Vec<f32>`, so that a fight can put them out.

## The week

```rust
pub enum Day { Mon, Tue, Wed, Thu, Fri, Sat, Free }

/// One stretch of the week. The game takes it out of its place while it calls it, so it may do
/// anything to the game.
pub trait Stretch {
    /// Puts everybody in their places. Called when it begins and after loading a save inside of it.
    fn begin(&mut self, g: &mut Game);
    fn step(&mut self, g: &mut Game, dt: f32, real: f32);
    /// Things to press E for, besides talking to people and what the world offers anyway.
    fn offers(&self, g: &Game, o: &mut Offers) {}
    fn used(&mut self, g: &mut Game, what: &'static str) {}
    /// Something happened in the world.
    fn note(&mut self, g: &mut Game, n: Note) {}
    /// A `! do ...` in a script or an answer from the page. True if it was meant for this.
    fn cue(&mut self, g: &mut Game, words: &str) -> bool { false }
    /// What to do now: the heading, the task, and where.
    fn goal(&self, g: &Game) -> Goal;
    fn draw(&self, g: &Game, list: &mut DrawList) {}
    /// The last word on light and weather.
    fn light(&self, g: &Game, e: &mut Env) {}
    /// More for the page: extra keys in the HUD.
    fn hud(&self, g: &Game, j: &mut J) {}
    /// Where one is inside of it, for the save file.
    fn keep(&self) -> String { String::new() }
    fn recall(&mut self, s: &str) {}
}
```

The order is a table in `flow.rs`: `clip, mon_day, mon_home, create, mon_night, tue_day, tue_night, wed_day,
wed_supper, wed_night, thu_dawn, thu_day, thu_night, fri_day, fri_night, sat, free`. `g.turn_page()` ends a
stretch: fade, the nightly record if it was a night, the manga page if a new day begins, the next stretch.
A stretch is a chain of *steps* (an enum with a number), each knowing its goal and what ends it; it must be
able to begin at any of its steps, because that is how it is loaded and tested.

`Week` holds what outlives a stretch: day, flags (`g.week.flag("fine print")`), slots spent and with whom,
perks for tonight, pay, right and wrong cases, things bought for the flat, the photo and both looks, habits
and skills, notes. It saves as plain lines `key=value`.

**Talk** is written in `stretch/<name>.txt`, in the format at the top of `script.txt`; labels begin with the
name of the stretch (`= mon_day dom hello`). Speakers are the keys in `cast::ALL`; `{name}` is the badge,
`{handle}` the avatar, `{they} {them} {their} {They}` the pronouns. Effects: `flag x`, `perk x`, `pay n`,
`slot nell`, `cue words`, `give item`, `show`/`hide`, `desk n`, `meet`, `turn`. A line is at most 20 words.

## The page

Every frame the page asks `hud(w, h)` and gets one JSON object; `m` is the mode, `up` the name of the window
the game wants open, if any.

| `m` | |
| --- | --- |
| `title` | the camera flies about |
| `walk` | by day: a goal, a prompt, the clock on the wall |
| `play` | by night: health, breath, focus, arts, composure, lock, compass, party |
| `talk`, `scene` | bars, a box, perhaps choices |
| `dead` | ten seconds |

`up` is one of `badge`, `make`, `desk`, `meet`, `slots`, `phone`, `read`, `oath`, `bind`, `smith`, `record`,
`page`, `pause`, `map`, `book`. A window is a file `web/ui/<name>.js`:

```js
/** What a window may bring along; see ui.js for all of it. */
export default function desk(ui, arg) {
  const el = ...;                       // its element
  return { el, step(dt, h) {}, key(e) { return false }, close() {}, stay: true };
}
```

It asks for its data with `ui.ask('desk')` and acts with `ui.ask('desk stamp 2')`; the first word of a command
is the name of the window, the rest belongs to its owner in the core, who answers in JSON. Things that happen
come as events (`{"e":"stamp","ok":true}`), which every window may listen to: `app.on('stamp', f)`.

**Both mirrors** speak the same language, so the page does not have to know what a row means:

```
make open avatar        {slot, code, pages:[{name, rows:[{k,t,shot,live,at, tiles:[...]|swatch:[[name,a,b]...]|slide:[lo,hi,n]}]}], undo, redo}
make set hair.cut 5     the same, new
make dice [page]   make keep page   make undo   make redo   make code   make read CODE
make shot face     make spin 0.4    make zoom -1   make light dusk   make pose shout
make name OutOfOffice   make they she/her   make pick discipline twins   make pick origin clerk
make done
event {"e":"looks","slot":"avatar","code":"..."}   the page has a worker bake it (`bake_looks`) and hands the bytes to `reshape`
```

A body is swapped without a hitch: the renderer keeps room for two bodies that may change
(`Renderer::reshape(slot, &SkinMesh)`), and changes of a face alone go through `Renderer::reface`.

**Look.** Two skins that never share a layout: `day.css` (paper, ink, sticky notes) and `night.css` (dark
glass, a fracture, stamp red). Colours and fonts are custom properties at the top of `style.css`; nobody
writes a colour of the brand twice. One rem is a fiftieth of the height of the picture. Nothing is smaller
than 0.9 rem. Everything can be reached with keys, gamepad and fingers, and there is no state that only a
colour tells.

**Sound.** The core names it (`g.fx.sound("stamp", pos, 1.0)`, `g.fx.ui("nod")`), the page plays it. The mood
of the music is a word in the HUD (`mood`): `title clip tram office meeting outage flat ante landfall battle
toll hal town wood cut duel supper empty dawnfight roof archive registrar rush raid1 raid2 raid3 dawn credits`.
A name nobody has recorded yet is silent, never an error.

## Looking at things

A machine without a graphics card can draw with a software driver (Mesa's lavapipe, through
`VK_ICD_FILENAMES`). It is slow and honest.

```sh
shot() { cargo build -q --profile quick -p breach-shot && target/quick/breach-shot "$@"; }
shot who out%.png who=nell,dom at=0.4,3.2,1.2,1.0 size=960,540 fast=1      # people; at = yaw, distance, height, where to look
shot who out%.png who=gear18,gear19                                         # things, by their number in GEAR
shot reel out%.png who=hal move=slash1 n=8 fast=1                           # a move as a film strip
shot place out%.png at=office eye=0,1.7,5 look=0,1.2,0 "who=dom:0,0,0,3.1"  # a place off the map, alone (seconds)
shot place x at=office list=1                                               # its spots
shot land out%.png view=-300,330,-0.8,-0.05 hour=9.5 fast=1                 # the Marches (half a minute)
shot play out%.png do="part=tue_day wait=1 snap" fast=1                     # the real game, scripted
```

`fast=1` is a draft: small shadows, eight frames. Leave it out for the last look.

## Tests

`cargo test` holds the game to its promises: every script can be read and every face in it exists, every spot
is there and can be stood on, every stretch can begin at each of its steps, every case has exactly one answer,
every shader compiles, and `pace.rs` plays the whole week and measures it against section 7 of the design.

## The hand

The code has a voice: whole sentences, plain words, no jargon where a word will do, a dry remark where it
helps. A comment says why, or what the reader cannot see. No banners, no history ("now uses"), no mention of
who wrote it or with what. `cargo clippy --all-targets -- -D warnings` is clean. JavaScript is plain modules,
JSDoc where a type is not obvious, no libraries. British spelling. Commit messages are one plain sentence
about what is different for whoever plays.
