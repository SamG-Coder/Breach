# For everybody who writes and builds a stretch of the week

You are writer, director and programmer of your stretches. What you make is what the player lives through, minute by
minute. Read DESIGN.md from beginning to end (yes, all of it), PICTURE.md, ARCHITECTURE "The week" and "Talk", PROTOCOL.md,
and one stretch that exists already.

**What you own**: `game/stretch/<name>.rs` and `<name>.txt` for your stretches, nothing else. Everything you need from people,
places, fights, windows is there or being made; go by the contracts. If something is missing, write against the name it
should have, leave a stand-in that keeps the stretch playable, and tell me.

**How a stretch must feel**
- Every minute has one thing it is about. Something new, or something known that has changed, every two and a half minutes.
- The player always knows what to do now without being told twice: a goal in at most seven words, a thing in the picture that
  leads the eye, then a marker. Never a wall of text, never a quest log.
- Words are for people, not for rules. At most four lines in a row, at most 20 words each, then the player does something. Every
  line could only be said by the person who says it. Cut what a face can show: use looks, gestures, silence (`! ...` cues).
  Read your script aloud. Then cut a fifth.
- Dry, kind, exact. The joke comes out of character. Nobody explains a joke. No quips in sad moments.
- Answers the player can choose are always in character for *some* player: one warm, one dry, one brief. None is wrong. Two lines
  later somebody refers to what was chosen.
- Plant, then use, then decide: check section 8 of the design for the threads your stretch must touch, and mark them with
  `week.thread(...)`.
- Everything can be skipped, and skipping never loses a fact that is needed later.
- It must begin at any of its steps (loading, tests, `part <name> <step>`), and still make sense.

**Staging**: put people where the light is good. A talk has two or three shots, not one: use the camera helpers the core offers. Who
speaks looks at whom they speak to. Nobody stands in a row. People have something in their hands. By day nothing leans, nothing is
black. PICTURE.md 5 for every great enemy: silence, name, odds.

**Check it as a player would.** `shot play` runs your stretch from its beginning without a window: write a script of what a player does
(there is a bot for walking, talking, fighting; see PROTOCOL and `pace.rs`) and take a picture at every beat. Look at all of them.
Then write down the minute at which each beat comes and compare it with section 9 of the design. Then the questions: where was I bored?
where did I not know what to do? which line would I skip? Fix, and again. Three rounds at least.

**When done**: tests for your steps (`cg test <name>`): begins at every step, can be finished by the bot, no line longer than 20 words,
no more than four in a row, minutes within the design's range. A contact sheet with 12 to 16 beats in order.
