# Old Hal, as a body

For whoever writes his fight (`game/hal.rs`), his evenings (`wed_night`, `clip`, `sat`) or his lamps. The
figure is `people/hal.rs`, his pole and his hat `people/hal_things.rs`, the moves `people/hal_moves.rs`, and
`people/hal_stage.rs` is the only thing one has to talk to.

**The idea.** He was drawn as a street lamp that has begun to walk: a thin post, a crossbar, light round the
head. Let him stand between two lamps as often as you can, and let him start walking late.

## Talking to him

```rust
let mut hal = Hal::new(&stage, false);             // true: after hours, no pole, coat over his arm
hal.play(Play::Walk(Gait::Walk, 1.7, Vec2::Y), 0.4);
hal.act(Act::Sweep);
// every frame
let (go, turn) = hal.step(yaw, dt);                // how far the move takes him, in the world
pos += go; yaw += turn;                            // through your own `walk`, if there are walls
hal.place(&stage, ground, pos, yaw, wind, time, dt);
hal.draw(&stage, key, &look, &mut list);
```

- `Act::Sweep.take().hits` has the instants below, `take().lands(t0, t1)` the blows that begin in between,
  `hal.done()` says when it is over. Until something else is asked of him he stays in the last picture.
- **His feet stay where they were put.** They only do that if he is moved by exactly what `step` returns.
  Turn him towards somebody before a blow lands, not after.
- `hal.dark` from 0 to 1 is the second phase: fires burn blue, eyes open and are lamps, the hem of the coat goes
  up in smoke. Take about 1.2 s for it. Turn the lamps of the Avenue off first, then he is seen by his own light.
- `hal.lit` is how brightly he burns; 0 in the morning. `hal.lamp = Some(wick)` makes the flame of the pole find
  a real lamp in `Light`, `Douse`, `Excuse`, `Excuse2`: anything between 4.8 and 7.5 m high, 2.5 to 5 m before
  him (behind him for the last two) works. Without it the score expects a wick 5.8 to 6.2 m high.
- `hal.draw` also puts his lights into the list: three, and one more while a flame stands on his palm.
- `hal.road(&stage)` is the pole as something to run on: from the stones, to the place before his nose, and his
  face. `hal.flame(&stage)` gives the flame and the heel, for sparks, trails and the ring of light.
- The clips alone: `Act::Sweep.take().clip()` is an ordinary `anim::Clip`. It leaves out his way, the open
  hand, the hat and the flame on the palm.

He is 5.0 m without the hat and 5.9 with it, eyes at 4.7 (4.4 as he stands, stooping). The pole has 7.0: 3.85
beyond the right hand, 3.15 behind it. A lamp of the Avenue looks right beside him at 5.5 to 6.5 m.

## The blows

Seconds are real time at speed 1. *Tell* is everything before the first hit. Angles are seen from above, 0 ahead,
his right positive. *Open* is where he can be hit afterwards, and for how long.

| Name | Length | Hits at | What it covers | Answer | Open afterwards |
|---|---|---|---|---|---|
| `sweep` | 2.20 | 0.98 to 1.16 | 5.1 m, from 120 right to 110 left, 0.3 to 0.8 m high | jump | his right side and back, 1.16 to 2.0 |
| `caught` | 5.00 | 1.30 to 1.42 | a lane 5.4 m long, 1 m wide, straight ahead | step aside, to either side | **the pole**: a road of 25 degrees from 1.45 to 3.95; he pulls at 1.9 and 2.5 and has it out at 4.15 |
| `thrusts` | 3.80 | 0.70, 1.25, 2.36 | a lane, 6.0, 6.9 and 8.4 m from where he began; he comes 3.4 m forward | parry, parry, *wait*, parry | after the third, all of him, 2.5 to 3.3 |
| `hook` | 2.25 | 0.98 to 1.22 | 5.3 m, a lane 1.2 m wide; it comes from *behind* one, back towards him | forward, under it | he is upright and has you before him: his front, 1.2 to 1.9 |
| `notch` | 1.80 | 0.62 to 0.72 | 5.2 m, a point at 1.5 to 2 m | a parry; it is meant for the blade | nothing. He was being exact |
| `heel` | 2.05 | 0.98 | the ring of light runs from the heel of the pole (1.1 m before him, a little to his right) | jump | both hands are on the pole, 1.05 to 1.7: his left |
| `spin` | 2.60 | 0.86 to 1.44 | all round, 5.4 m, 1.1 to 1.7 m high; one full turn to his left | back off, or guard | his back towards his right, 1.5 to 2.3 |
| `step` | 1.15 | none | he folds up and goes out at 0.35; be behind somebody with him by 0.55; he rises until 1.0 | turn round | nothing |
| `double` | 1.95 | 0.68 and 1.00 | 5.1 m; the first low (0.4 m), the second at 1.4 to 1.9 m | jump, then duck or parry | his left, 1.2 to 1.8 |
| `flurry` | 2.50 | 0.62, 0.92, 1.22, 1.52 | 5.3 to 6.6 m; left down, right up, straight, from above; one beat, 0.30 | four parries | all of him, 1.65 to 2.3 |
| `tired1` | 3.80 | 1.52 to 1.86 | the sweep, 4.8 m; it does not get all the way round | step back | nobody hits him now |
| `tired2` | 5.80 | 2.74 to 2.98 | the great blow, 5.3 m; it takes him two tries to lift it | step aside | |
| `tired3` | 5.20 | none | he points it at somebody, and it sinks by itself | stand | |
| `stop` | 5.20 | 1.40, and does not land | the flame stands still at 2.37 m, 5.1 m before him: a hand's breadth above an open hand | an open hand | he breathes in at 2.7, out at 3.7 |

For `Area`: sweep `Cone { r: 5.3, half: 1.9 }`, caught `Lane { len: 5.6, half: 0.55 }`, spin `Circle { r: 5.6, ahead: 0.0 }`,
hook `Lane { len: 5.4, half: 0.6 }`, thrusts `Lane { len: 6.2, half: 0.5 }` from where he stands at that instant.

**The handle.** `caught` lets go by itself. If somebody has jumped on, go over to `Play::Idle(Stance::Ramp)` within 0.2 s:
the same picture, without an end. `road().from` lies at knee height above the stones, `road().to` is 60 to 70 cm before
his nose, and a figure of 1.8 m looks straight into his face there. One light is enough: the one in their hand.

**When he has been answered:** `met` (1.60, his blow was parried: the pole flies up), `stagger` (2.60, two steps back,
0.8 m), `knee` (2.20, and stays down), `breach` (3.90: open from 0.2 to 3.2, he holds on to the pole; the cracks are
yours to draw).

## His job, and the rest of him

| Name | Length | |
|---|---|---|
| `light` | 3.40 | flame at the wick from 1.15, the lamp takes at 2.15. Let it take its time |
| `douse` | 1.90 | the little door shuts at 0.86 |
| `excuse` | 3.90 | turns his back until 0.9, arms up from 1.2 to 2.55, the lamp takes at 2.3, faces you again at 3.6. **The whole back is open from 0.75 to 3.1** |
| `excuse2` | 2.40 | over his shoulder, eyes on you, the free hand out towards you; the lamp takes at 1.45. Not open |
| `turn` | 1.50 | half round to his left, to a lamp that has gone out behind him |
| `listen` | 3.80 | a hand up: quiet. There might be somebody |
| `look` | 5.80 | down to something at 1.5 m, 1.7 m before him, from 1.55 to 4.4; the head goes to one side at 3.2 |
| `wait`, `onward` | 2.40, 1.40 | 1.1 m to his right, heel of the pole down, head bent; stay in `Stance::Aside` as long as the carter needs; and back again |
| `kerb` | 3.50 | begin it **3.35 m before the edge** while he runs: his toes stop on the last stone at 0.62, he leans out over it until 1.4, hand out, and comes back |
| `sit`, `getup` | 3.80, 2.70 | on something 0.18 m high right behind him; then `Stance::Seated`, looking down to his left |
| `lower` | 3.40 | from the end of `stop`: up, aside, and down on its heel |
| `hat`, `bow`, `haton` | 4.20, 2.60, 2.50 | the hat is in his left hand from 1.0 on, and stays there |
| `gives` | 6.80 | the flame is on his palm from 0.9, at 1.5 m and 1.85 m before him from 2.6 to 4.6 |

Standing: `Stance::{Stand, Ready, Dark, Spent, Ramp, Aside, Seated, Home}`. Going: `Gait::Walk` (1.2 to 2.4 m/s, the pole is
a third leg), `Stalk` (sideways and backwards too), `Prowl` (2 to 7 m/s, no sound), and `Home` for `Hal::new(.., true)`, 1.3 to
1.6 m/s. `stride(speed)` is metres to a cycle: a foot comes down at each half, and with the left one the pole.

## Looking at him

`shot hal out%.png act=caught,sweep cam=player,side n=8 size=300,300 fast=1`; the head of `shot/src/hal.rs` has the rest.
