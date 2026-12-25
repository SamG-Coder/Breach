# Brief: The Long Avenue and World's End (marches/avenue.rs)

The most important place of the game: the clip, Tuesday's queue, Wednesday's walk, Thursday's glance, all of Friday. DESIGN.md 3, 4 (clip, tue_night, wed_night, thu_night,
fri_night), 7 in full; FIGHTING 7; PICTURE 5. The land agent has laid the causeway and the round place; you make it unforgettable.

**The Avenue** (95,40) to (560,110): 470 m, dead straight, paved with worn pale stones, a clear *kerb* on both sides that reads by night (he can never step over it),
beyond it black cypresses, old gardens gone wild, low walls, a dry canal, benches, a letter box, two gatehouses, milestones that count down to "0". Lamps every 14 m on both
sides: tall, wrought iron, a glass head, a ladder hook, each a little different (somebody has mended them for a hundred years: `World::avenue`, brightness from
`Game::wicks`). It should feel like a street somebody wrote for his wife: domestic, not heroic. Small loving things on close look: a pair of gloves on a wall, a chair by a door that leads
nowhere, a saucer for a cat, her initials E. L. on one bench and nobody ever says so.
**World's End** (585,112): the land stops. A round place 44 m across, paved in rings, eight lamps on the ring and the *last lamp* at the edge (bigger, older, `last lamp`), a broken bridge into
the sea, below it cloud and water, above it the crack in the sky, huge. A bench. One place in the kerb where the ground beyond drops 60 cm (the shabby ending).
It is an arena for ten minutes: flat, free of snags, readable at every light: all lamps lit; two lit; none (moon and the crack only: he must be findable by his own light);
sixty lanterns; ink, grey, gold: sunrise over the sea with long shadows down the whole Avenue. This last picture is the best one of the game.
**By day** the queue at the head of the Avenue (rope, folding chairs, soup, NOW SERVING board: agree with what the land agent has made; if it is only spots, build it): spots `queue 1..20`,
`queue board`, `soup`.
**The crowd**: 60 places for people with faces around the place and along the Avenue (`crowd 1..60`, standing free of the fight, in loose groups, facing the middle), and beyond
them points for hundreds of lights that are only lights (`World::far_lights`, 600 positions back to the town).
**Dark**: lamps can be put out one by one in any order; broken glass, a swinging hook, a lamp that comes back on.

**Yours**: `marches/avenue.rs`. Contact sheet: from the east gate by day with the queue; the walk by night, camera beside his knee; World's End with all lamps, with none, with sixty lanterns, at
sunrise; one lamp close up; the bench.

**Facts of the ground** (the land is made, constants in `terrain.rs`): forecourt x 53..95, z 17..59, level 9; Avenue and World's End at 9, ground beside the kerb 8.4 out to 17 m, then a bank down; 8 m from the middle to the kerb; the 60 cm drop runs along the whole kerb. World's End stands on a cliff 40 m over the sea (`terrain::SEA` = -31). `ground::on_avenue(p)` gives (along, off). `World::avenue` holds the lamps, `World::rows` { avenue, end, last, road }: the lamps of the road from Tollbridge come after the last one, left and right in turn from the bridge (dress them as well, humbler). Spots `queue 1..20`, `queue board`, `soup`, `cart in`, `cart out`, `crowd 1..60` exist; one you put down yourself wins. `marches/avenue.rs` exists with a first version: it is yours now. Your branch `avenue` was taken from `land`.
