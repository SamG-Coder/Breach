# Brief: the Archive (sets/archive.rs)

You build one place of the night: the library under the Marches in which every oath ever sworn is filed. It is
Thursday's dungeon (DESIGN.md 4 `thu_night`; 5, the tables with the Registrar; PICTURE.md 5; ARCHITECTURE "Places").

**The picture people will remember:** shelves like streets: fifteen metres high, with ladders on rails, lamps on
brackets at every crossing, little bridges between the rows, bundles of paper with ribbons and wax seals in every
pigeon hole, drawers with brass labels, and dust in long shafts of light falling from slits very far up. Cold blue
stone and dark green lacquered wood, amber lamps, cream paper, one red carpet that leads the eye. Quiet, exact, a little
absurd: an office for eternity. It must not look like any known library of film or game.

**What happens there, in order** (fighting is made by others; you make the stage):
1. A stair down from the sunken gate into a hall with a counter ("Take a number").
2. Three aisles (`archive aisle 1..3`) through which Ushers patrol; one can see them a street away between the shelves.
   Cover, crossings, one ladder short cut across a bridge.
3. A cross with five great drawers `drawer 1..5` that must be opened in the right order: each a mover that slides out 1.2 m,
   each with its own emblem big enough to be read from 8 m (bell, folded page, lamp, footprint, torn edge).
4. The court of the Registrar: a round room 26 to 30 m across under a dome of drawers, his counter in the middle of the far
   side, a shutter over it, the closing bell; galleries at 3 and 6 m around it to run on (he shoots out drawers like steps:
   leave the wall behind him free of anything that would be in the way); six lamps.
5. The desk where the oath of the Avenue lies (`oath`), with one torn page under glass.
6. **Closing time:** on the way out the lights go off shelf by shelf behind the player. So: lamps in groups with an order
   (a list the game can switch), and a straight, long view back over what goes dark. Between the shelves something pale stands
   for a moment (`archive pale`, a spot 25 m away at a crossing).

**Spots**: all in the table of ARCHITECTURE for `archive`, plus `archive pale`, `archive counter`, `usher 1..8` (with the way they walk:
`usher 1 to`, ...), `archive bell`, `archive gallery 1..4`. Movers by name for drawers, shutter, bell, two ladders.
Collision: walls round every shelf, no place one can get stuck in, camera must not be buried in shelves (aisles at least 4.5 m
wide, court free of columns). Floor heights through `floor(l)`: stairs, galleries, bridges.
**Air**: `env`: cold haze with depth (the far end of a street is 60 m away and pale), shafts from the slits if the renderer allows.

**Yours**: `sets/archive.rs` (split it: `sets/archive/…` if it grows beyond 900 lines). Everything else is read only.
Name for checkout, sheet and pictures: `archive`. Views for the contact sheet: down one street; the cross with the drawers; the
court from the player's entrance (camera 1.6 m); the way back with half of the lights out; one lamp and one drawer close up.
