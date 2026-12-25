# Additions to PROTOCOL.md (25 December, after the studies of the manga)

Law behind it: `docs/DESIGN.md` (new version on main), `docs/PICTURE.md`, `docs/FIGHTING.md` (both new on main).
The core agent copies this into `PROTOCOL.md` in its own words; the page agent may already build on it.

## In `hud()`, mode `play`

| Key | |
| --- | --- |
| `answer` | *maybe*, for 0.6 s: how the last answer came: `{"t":-0.35,"g":"time","x":640,"y":380}`. `t` from -1 (much too early) through 0 (dead centre) to 1 (too late), `g` is `early time clean letter late`; `x`, `y` beside the figure. The page draws the **ring** with a stamp mark in it. The meeting uses the same drawing (`nod` events carry the same `t`) |
| `luck` | the coin that fills, 0 to 1 (Tuesday on); `flip` *maybe* while it is in the air |
| `margin` | *maybe*: a pencil note: `{"n":7,"t":"Two swings, then a breath.","x":700,"y":210,"to":[655,260],"d":"circle","k":"know"}`. `to` what it speaks of, `d` one of `circle arrow under none`, `k` one of `ask know joy struck` (`struck`: the note `n` that is already there is crossed out in red) |
| `vow` | *maybe*: a vow of one's own: `{"k":"after","n":"After you","left":0.6,"of":40,"broken":false}`; `left` a share, `of` seconds or 0 |
| `swear` | *maybe*: guard and use are being held together: how far, 0 to 1, and `rows` the vows one can choose from (left and right of the stick, wheel, 1 to 5) |
| `hush` | *maybe*, `true`: no interface at all (the silence before a great enemy, the first 1.5 s of a new day) |
| `held` | *maybe*, 0 to 1: the held breath: the interface loses its ink; in the last quarter the ring closes at `ring:[x,y]` |
| `eye` | *maybe* (Friday): whom the great one is looking at: `{"k":"you"}` or a key of the cast, and the line `[x0,y0,x1,y1]` |
| `mode` of a dial entry | the new kind `crowd` |

`pops` never holds numbers unless `set numbers 1`. Kinds that matter now: `letter clean weak word entry alert heal`; at most one
every 1.2 s. In `play` the core sends `hp` always; the page decides when bars are news (`PICTURE.md`, 2).

**The missing letter.** From Thursday night on the character U+E000 stands in `{handle}` where a letter is missing. The page has one
function that turns a text into HTML and draws a rubbed-out smudge for it, everywhere. The core writes it into every text.

## New events

| `e` | |
| --- | --- |
| `case` | `{"e":"case","a":"OutOfOffice","b":"The Toll Keeper"}`: the caption *a v. b*, 1.2 s, while one is already moving |
| `finding` | `{"e":"finding","t":"settled"}`, also `adjourned`, `breached`, `removed` |
| `seal` | a promise was given: a small wax seal clicks in the corner, no word about it: `{"e":"seal","n":1}`; later `{"e":"seal","n":1,"how":"kept"}` or `broken`, just as silent |
| `card` | what teaches: `{"e":"card","k":"rule","t":"To the letter","x":"The later you parry, the more it costs him."}`, `k` is `level thing rule`. The page keeps them in a queue until nobody is after us, then shows one after the other |
| `sentence` | arts linked: `{"e":"sentence","words":["Dash Cut","Crescent"],"end":false}` |
| `day` | after the page has turned: `{"e":"day","t":"TUESDAY"}`: stamped onto the living picture |
| `state` | a bad state: `{"e":"state","k":"papercut","t":"Paper cut","x":"It drips until you sit by a light.","first":true}`, and `"off":true` |
| `erase` | the Unmaker passes: for 8 s names, compass, lock and bars are rubbed out from the picture, one after another: `{"e":"erase","d":8}`; then the handle comes back with its gap |

`boss` gets `odds`: one fact of up to eight words, bottom right, old serif ("Relieved so far: nobody."). `world` goes to **eleven million**.

## Windows

- **`make`**, order: `picks` first (discipline, origin), then the looks, the handle, and last `make receipt` →
  `{"lines":[["You own","one dented longblade"],["You wear","what the scan had on"],["You owe","1000 crowns, to somebody called the Lender"],["You carry","-"]],"where":"Landfall, in the grass","addie":"Nothing in the fourth line. Brave."}`;
  empty things are a dash. Two buttons of the same size: *Sign*, *Go back*. (`PICTURE.md`, 7: the sheet with two sides, the staging.)
- **`phone`**, app `post`: `{"app":"post","title":"What he said to me","offers":[["a stranger","500"],["Vantage","5,000"],["Vantage","Name your price"]],"free":true}`; `phone post free`,
  `phone post keep`. On Friday there is one button: POST IT. TO EVERYONE. FREE.
- **`page`**: panels get `tilt` (degrees, already decided by the core), `ink` `now` or `memory`, `share` (of the page's height), and *maybe* `pair`
  (`nell regards wick …`: the standing cut-out at the left edge). The weekday is no longer on the page: event `day`.
- **`read`**, skin `register`: `rows` `[["The key","kept"],["I'll be there","kept"],["I'll be early","broken"], …]`, `signed` or `bound by conduct`.
- **`smith`** with `k` `flat`: the five things for the flat, paid with `pay`.

## In the Week

`week.promise(k)`, `week.keep(k)`, `week.break_(k)` for `quince quiet hal regards addie`; `week.offers` (how often the secret was refused), `week.helped`
(strangers helped), `week.number` 4113, `week.lastout` (how often one was the last one out), `week.gap` (which letter is gone: never the first, never
the only vowel), `week.owes`, `week.heart` (blows known by heart), `week.fines` (thirds touched: a list of the threads in design, section 8, that `pace.rs` checks).
