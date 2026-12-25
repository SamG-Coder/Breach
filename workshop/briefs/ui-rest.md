# Brief: the book, the map, the shops, the bindery (web/ui/{book,map,smith,bind}.*)

Read DESIGN.md 5, 6, 10, PICTURE.md 1 to 3, PROTOCOL.md (those windows), and how the page is made (web/ui.js, parts.js, style.css, bench.html, one finished window).

- **The book** (key B): one's own file: by day a manila folder with the badge clipped on, by night dark glass with the fracture: who one is (figure beside it), stats with what each point does in plain words, weapon with its notch (it stays), arts on four keys, habits and skills, oaths learned (with the number of the case that taught each clause in one's own hand), notes, friends, titles. One page each, no
  scrolling on a wide screen, everything reachable in two presses.
- **The map** (key M): paper; the crack; places one has seen are drawn, others are blank with a pencil question mark; from Thursday on one piece is *rubbed out*. The way one has gone as a thin line.
- **The forge, the inn, Pym, the flat's catalogue** (`smith` with `k`): Joss (heavy hands, tiny tools: costs as things on her anvil), Quince (key hooks), Pym (tally sheet, one's number), the flat (a mail order catalogue by day).
- **The bindery** (`bind`): two books that become one: choose two skills, see what comes of it, no way back; needle, thread, press; the new name is typed on the spine. The funniest moment of Thursday: give it time.

Mouse, keys, gamepad, fingers; 844 x 390; reduced motion. Contact sheet with every page.

**How you work**: your checkout is /home/claude/wt/ui-rest (branch `ui-rest`, taken from `page`, where the frame stands: read the header of web/ui.js, web/paper.js, web/icons.js, web/faces.js, bench.html). You need no Rust. See your work with `node /tmp/pg/see.mjs`-like scripts (copy /tmp/pg to a folder of your own, e.g. /tmp/ui-rest, and point it at your checkout: it serves `web/` and photographs `bench.html?show=...`). Add `web/bench/book.js`, `map.js`, `smith.js`, `bind.js` with a small stand-in for the core each, so that every button does something on the bench. Protocol: /home/claude/wt/core/docs/PROTOCOL.md. The page agent owns the frame: if you need something there, make it additive and tell me.
