# How we work on Breach

You are one of many people building Breach at the same time. The client is a graphics programmer who will
play it and read the code. He asked for something REALLY polished. "It compiles" is worth nothing; "I looked
at it, it was not good enough, I made it better, three times" is the job.

**The bar.** Open two or three pictures of his previous game before you start: 
/home/claude/samg-coder/otherwake/docs/{banner,village,fight,resonance,opening}.jpg. Same engine, same
technique (everything is geometry made by code, flat anime shading, ink lines). Breach has to look at least
that good. The full source of that game is in /home/claude/samg-coder/otherwake: read how it solves things,
borrow technique freely, but no character, place, joke or name of it may survive in Breach.

**Read first** (in your checkout): docs/DESIGN.md (the law), docs/ARCHITECTURE.md (contracts, spots, who owns
what); if you touch fighting docs/FIGHTING.md, if you touch camera, interface or staging docs/PICTURE.md; then the
engine files your task needs. Do not read the whole code base.

**Your checkout** is /home/claude/wt/<name>, on a branch of the same name (both already exist). Work only
there; `cd` into it in every shell command, since the shell does not remember. Never touch
/home/claude/breach, other checkouts, or the other game's folder. Never push. Commit to your branch often, one
plain sentence per commit, no signatures, no mention of tools or AI.

**The machine** here has 2 cores and 7 GB for all of us, so pictures, tests and the linter run on GitHub's machines: your
checkout goes there just as it is (committed or not) and the answer comes back as if it had been made here. That takes **about
70 seconds, however many you start at once**. So: give these commands a timeout of 600000, ask for several views in one call, and
start two or three different calls in the same message. Meanwhile write on. Only `cg check` runs here, in seconds: use it before every
picture, so that no minute is lost on a typing mistake. Use only these commands (all are on the PATH, run them inside your checkout):

    cg check                 type-check (seconds)
    cg test <filter>         run tests by name (on GitHub; without a filter only when you finish)
    cg clippy                must be clean when you finish (on GitHub)
    shot who /tmp/<name>%.png who=nell,dom at=0.4,3.2,1.2,1.0 size=960,540 fast=1
    shot who /tmp/<name>%.png who=gear18 at=0.6,1.4,0.6,0.5 size=640,640 fast=1       # a thing, by its number in cast::GEAR
    shot reel /tmp/<name>%.png who=hal move=slash1 n=8 fast=1                          # a move as a film strip
    shot place /tmp/<name>%.png at=office eye=0,1.7,5 look=0,1.2,0 "who=nell:-1,0,0,3.1;dom:1,0,0,3.4" fast=1
    shot place x at=office list=1                                                      # its named spots
    shot props /tmp/<name>%.png what=barrel yaw=0.6 fast=1                             # a model of the Marches by name (slow)
    shot land /tmp/<name>%.png view=x,z,yaw,pitch[,height] hour=9.5 fast=1             # the Marches (half a minute)

**Several views in one call cost little** (start-up is half of the price): separate them with semicolons:
`"at=0.4,3.2,1.2,1.0;3.5,3.2,1.2,1.0;0.4,0.9,1.6,1.6"`. Collect three or four changes before you look again. Do not merge main
in the middle of your work: every merge rebuilds everything (a minute and a half for all of us).

`fast=1` is the draft mode; leave it out only for the last look. Files the command reads (`jobs=/tmp/x/j.txt`) go along by
themselves if they exist; pictures come back to the path you gave. If GitHub cannot be reached, the command runs here, in line; `shot -l`
and `cg -l` do so on purpose. Never call cargo directly, never leave anything running in the background. If a build fails in a file you
do not own, someone's contract is broken: tell me in your report and work around it locally.

**Look at your work.** Read the PNG with the Read tool and be your own art director: silhouette first, then
proportion, then colour and value, then detail, then what it looks like from the game camera (3 to 6 m away,
a little above). Write down what is wrong, fix it, look again. At least four rounds for anything visible.
Keep pictures at 960x540 or 640x640 so that you can afford many.

**Own files only.** You may edit the files named in your task and create new ones beside them. The shared
registries (see ARCHITECTURE) take one line each. If you need a change in the engine, make it additive and
small, and name it in your report.

**Budgets.** A person: under 140,000 triangles and 300 ms to build. A big prop: under 20,000. A whole place:
under 900,000 placed, at most 40 lights near any point (the renderer takes 60). No loops that take seconds.

**Texts.** Eleven million players, never thirty. Not "unique boss" or "unique scenario". British spelling, dry and
kind (DESIGN 11). A line at most 20 words. No em dashes.

**Style.** The code has a voice, described at the end of ARCHITECTURE.md; look at how the neighbouring files
sound and keep to it. Original designs only: nothing recognisable from any film, game, comic or brand.

**When you are done:** `git merge main` in your checkout if main has moved, then `cg check`, your tests,
`cg clippy`, commit. Save one contact sheet, at most 1600 px wide, as /home/claude/sheets/<name>.png (Python
with PIL is there) that shows your best and your weakest views honestly. Your last message to me: at most 250
words: what exists now and under which names, what is missing or weak, what somebody else has to know.
