# Brief: Threshold (marches/threshold.rs)

The town in the middle of the Marches, built into the wound of a colossal broken wall and arch: terraces, canvas sails between masts, rope bridges, a
water wheel, strings of lanterns, stairs, washing, cats, chimneys. DESIGN.md 2 (its people), 3, 4 (mon_night's inn, tue_night, thu_night, fri_night's gate),
ARCHITECTURE "Places". The land agent has laid the ground (terraces, roads, gates, spots); you build on it. The old engine's city (city.rs, town.rs,
market.rs, kit.rs) shows the technique.

**The picture:** from Landfall one sees the broken arch from two kilometres away with lamps in it. From inside: always three levels in view, always one string of
lanterns leading on, always a slice of sky with the crack in it. By day white stone, faded canvas in cream, brick red and indigo, flower pots, dust in the
sun. By night lamp amber against indigo. It must feel like people live here because the wall gives shelter and nobody can afford to move.

**What must be there**
1. *West gate* (arrival, chased by Blots, relief), *square* with well, board, lantern posts, benches; *east gate* with a view of the Avenue; *north gate* to the Cut.
2. *The Bent Nail* (Mother Quince's inn; find a better, original name with the design's humour): front, a room one wakes up in (`inn bed`), bed by the window, key hooks, stairs down.
   Its porch light is the one the Lamplighter once crossed the square for.
3. *Joss's forge*: huge woman, very small hammer: an open smithy under a sail, tiny tools on a huge anvil, notice "Bring it here. Gently."
4. *Oona's bindery*: a narrow house full of books pressed in vices, a window with one lamp. Closed until Thursday, and one sees that it is.
5. *The notice wall* with bounties; *Pym's post* with tally marks scratched into the stone, thousands of them.
6. The shortest way between any two of these is under 20 seconds on foot, never through a maze. The first walk (Tuesday) must take less than two minutes with
   everything seen. Landmarks at every corner: one never needs the map.
7. A window high in the wall, on the east side, that is dark all week and lights up on Friday morning (`far window`): visible from World's End, 480 m away.
8. 24 places where players and townspeople stand, sit, haggle, lean (`folk 1..24`, with yaw), 6 cats.

**Budget**: 900,000 triangles placed in view, instanced; lamps in groups. Collision tight, no snags on stairs; the camera must be free in every lane (3.5 m).
**Yours**: `marches/threshold.rs` (split into a folder beyond 900 lines). Contact sheet: arch from the west road by dusk; the square by day; the square by night; the forge; the
inn bed; the east gate looking out along the Avenue; the wall from World's End by night with one window lit.

**Facts of the ground** (the land is made, constants in `terrain.rs`): town: level box x -51..51, z -34..76; terraces at 5 / 9 / 13 m, edges at z = 44 (5 to 9) and z = -2 (9 to 13), ramps at x = -4 and x = 18, 6 m wide; you may move them (`TERRACE_EDGES`, `RAMPS`). Gates: west (-54, 19.5), east (55, 34), north (5, -62). The wall: a strip 20 m wide at height 13.4. Forecourt with the queue: x 53..95, z 17..59, level 9 (the avenue agent dresses it). All spots of ARCHITECTURE exist; one you put down yourself wins. `marches/mod.rs` is the land agent's: add `pub mod threshold;` and one line in `build`. Sea level is `terrain::SEA` = -31. Your branch `threshold` was taken from `land`.
