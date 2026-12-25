# Light in rooms, by day

For whoever builds the tram, the office, the flat, the roof. Everything is a field of `Env`, so it is set in the
`env(eye, air)` of a place and may change from frame to frame (`crates/core/src/scene.rs`). Nothing has to be baked.

A room by day is lit by four things, in this order:

| | Field | What it does |
| --- | --- | --- |
| 1 | `windows` | Up to four `Window`s: rectangles of sky that shine *softly* into the room. They make the long slope from bright to deep over walls, ceiling and floor, give everybody a light and a dark side with a clean border, and show as streaks in anything polished |
| 2 | `ambient`, `bounce` | What comes down from the ceiling (cool) and what comes back up from the floor (warm). Floors get the first, ceilings the second, walls half of each. Without `bounce`, `ambient` comes from everywhere, as it always did |
| 3 | `key`, `key_color` | The sun: the way towards it, and its colour. It throws real shadows, so it falls in through the holes your walls leave and draws the frames of the window onto the floor. Black on a grey day |
| 4 | `lamps` | As always. By day they hardly matter; let them burn anyway |

```rust
pub fn env(_eye: Vec3, air: &Air) -> Env {
    let sun = Vec3::new(-0.80, 0.62, 0.34);
    let glass = Vec3::new(0.90, 0.98, 1.04);
    Env {
        indoor: true,
        // The middle of the glass, the way INTO the room, width, height, and how bright the sky is there.
        windows: [
            Window::new(AT + v(-6.0, 1.7, 0.0), Vec3::X, 8.4, 1.75, glass * 3.2).panes(5),
            Window::default(),
            Window::default(),
            Window::default(),
        ],
        ambient: Vec3::new(0.36, 0.42, 0.47),
        bounce: Vec3::new(0.50, 0.44, 0.36),
        sun,
        key: sun,
        key_color: Vec3::new(1.00, 0.88, 0.70) * 7.0 * (1.0 - air.storm),
        // Behind the glass there is a sky with clouds, not a colour. Houses are up to you.
        sky: 1.0,
        // Clean air: no beams, no halo round the lamps, only a little haze over the town outside.
        shafts: 0.0,
        dust: 0.0,
        fog_density: 0.006,
        fog_falloff: 0.0,
        fog_color: Vec3::new(0.98, 1.08, 1.14),
        ..Env::default()
    }
}
```

`shot fx out%.png what=room fast=1` draws exactly this room (`crates/shot/src/fx.rs`); `storm=1` is the same room on
Wednesday, with the power out. In a draft (`fast=1`) large walls show a fine weave: that is noise, and gone after forty frames.

**Numbers.** A white wall comes out a little darker than the light that falls on it, and 1 is paper white. So `ambient` and
`bounce` of 0.35 to 0.5 are the shade of a bright room, 0.1 a room without power, 0.03 a cellar. The glass is brighter than
white: about 3 on a clear day, 0.8 in rain, 0.15 at dusk. `key_color` 6 to 8 makes a patch of sun that is nearly white, 3 an
evening. Indoors the exposure stays put, so what you set is what you get.

**Rules that save you an hour**

- A long row of windows is *one* `Window` with `.panes(n)`: the bars appear in what the floor shows. Two sides with windows
  are two. A skylight looks `Vec3::NEG_Y`.
- The glass lies in the plane of the wall. Nothing behind it is lit by it. It shines through inner walls, though, so a room
  without windows needs an `env` of its own (you get `eye`), or a little less of everything.
- For the sun, a room must be closed: walls, floor and ceiling as ordinary models, holes where the windows are, no pane
  of glass in them (or one in a `shell` model, which throws no shadow). Bars from 4 cm up throw clean shadows.
- `window` (the old round hole) can stay away now.
- **Something polished** is a material with `rough` below 0.42 (0.30 is a waxed floor, 0.12 a black screen): it shows the
  windows as soft streaks. Carpet and paper have 0.9.
- **A floor in the sun colours the room**: make `bounce` the colour of the floor (oak is warm, lino green) and a little
  brighter than `ambient` when the sun lies on it.
- **Lightning** is one frame of `windows[0].color * 6.0`, then three frames of nothing, then two of half.
- **Under the open sky, but not on the Marches** (the roof, a street by day): `indoor: false, land: false`. One gets the
  sun, the sky, the clouds and the haze, and no meadow.
- By day nothing is black (PICTURE.md 6): if a corner goes under 0.03, raise `ambient`, not a lamp.

**What it costs.** One window is about 40 multiplications for a pixel: nothing next to the shadow of the sun. No pass, no
texture, no difference on a phone.
