# 04 Character creation

**[1] [2]** source read. **[K]** own knowledge, unchecked. **[R]** checked in Otherwake's code. Unmarked: proposal.

## Findings

- **Guesswork is the enemy.** Unfamiliar part names turn tuning into trial and error, and a face built feature by feature often fails as a whole; people then doubt themselves, not the tool [1]. Cheap experiments cure that: two depths of editing, mood words, undo, before-and-after, codes [1].
- **Neither extreme works.** Larian shipped finished heads without sliders, since tiny shifts spoil a good face, and was criticised for the missing choice [2]. Offer finished parts first, then few, bounded sliders.
- **Loved** [K]: Dragon's Dogma 2 (pick a face, then its relatives), Code Vein (accessories), Street Fighter 6 (absurd bodies), The Sims (walk, voice), Monster Hunter Wilds (any armour, any body).
- **Hated** [K]: flattering light the game never repeats, "Nose 14", helmets over an hour's hair, no undo, paid re-edits, origins that matter ten hours later.
- **Deep skin needs work first** [R]. Nose lines and blush are skin colour times a fixed tint, so line contrast falls from 3:1 on Otherwake's hero to 1.3:1 on the deepest tones. Give every tone five hand-set colours: lit, shade, blush, lips, line.
- **Coils need their own builder** [R]: ours makes pointed locks, manes and braids. Larian needed outside specialists [2].
- **Face lines cost nothing** [R]: eyes, brows, lashes, mouth, blush and age are per-actor data and follow a slider live. Nose, jaw, hair, body and all skin, hair and cloth colours are baked into the mesh; with palette slots, colours become live too.

## Flow

||Hurry|Love|
|---|---|---|
|Badge, minute 2:30|20 s, 2 presses: "That's me", shutter|2–4 min|
|Avatar, minute 7|40 s, 4 presses: keep scan, discipline, origin, handle|20–60 min, autosaved|

Minutes follow note 03. A complete person stands there from the first second. The exit is always lit and insists only on discipline and origin. The kiosk is beige, the antechamber black and endless; that contrast is the premise, so layouts differ.

## Shaping

Three depths: whole person; parts, as tiles showing your own head; a "Fine-tune" drawer of nine-step sliders, named by effect ("gentle – sharp"), ending where faces stop looking good.

- **Relatives:** six near variants of the current face, or steer by word: gentler, sharper, older, wilder.
- **Dice** per category or for everything, from matched palettes; padlocks protect what you like.
- **Undo** without limit, as a strip of passport photos. Hold to compare; pin three looks. Cache eight bodies, so undo is instant; while one builds, the old one stays.

## Camera, light, motion

|Category|Shot and motion|Light|
|---|---|---|
|Frame, outfit|whole figure walks, turns|noon|
|Skin, face|bust, three-quarter; three expressions|soft white|
|Eyes|both eyes fill the shot, gaze follows pointer|catchlight|
|Hair, extras|from behind, head shake, gust|rim|
|Bearing|waist up, stance, one shout|dusk|
|Discipline|combat camera, three-hit chain|torch|

Four light buttons (noon, dusk, torch, neon rain) use the game's own settings and exposure. Before the gate, "last look" plays all four in motion, plus a dialogue close-up.

## Choices with consequences

Say once: looks never change strength, reach or hitbox. Cards show name and verb; a four-second loop of *your* avatar; **+ you get**; **− you pay** (eight words each, sign and icon, never colour alone); what differs tonight; when it can change. Numbers hide behind "More"; "Try it" gives 20 s with a dummy. Test: after five seconds, four of five people name gain and price.

## Controls

||Mouse, keys|Touch|Gamepad|
|---|---|---|---|
|Turn, zoom|drag, wheel|drag, pinch|right stick|
|Preview, keep|hover, click|tap does both|focus, A|
|Category|Q, E|swipe|LB, RB|
|Undo, redo|Ctrl+Z, Ctrl+Y|buttons|Y, hold Y|
|Compare|hold C|hold button|hold LT|
|Dice, light|R, L|buttons|X, RT|
|Dive|Enter|button|Menu|

## Inclusion [K]

- No gender label. Frame, lashes, beard, voice, clothes and pronouns are independent.
- The scan copies glasses, hearing aids and prostheses and never "repairs" anyone.
- Every tile and swatch has a word, for screen readers and colour-blind players. No timers. Reduced motion stops turning and gusts.

## Names, codes, later

- **Handle:** 3–16 characters, any script, digits, space, `. _ -`. Never prefilled with the real name. Three suggestions per roll: OutOfOffice, SoftDeadline, Unmuted. Draw names with browser text; Otherwake's 3D letters drop J, Q and Z [R].
- **Code:** looks only, no names. Base 32 without I, L, O, U; version first, checksum last. The spec below fits in 35 characters (40 with free colours); a preset with new hair needs 12. Also as link and QR.
- **Later:** bathroom mirror (hair, clothes) and reception (everything) for the real you; any inn mirror for the avatar, never sold. Discipline changes at training halls. Origin locks when night one ends.

## Spec for Breach

### Badge photo: 6 rows, prefilled

1. **Frame** (8): slight, lean, average, sturdy, broad, heavy, short, tall.
2. **Skin** (12): six depths, cool and warm.
3. **Face** (12): whole faces, ages 20 to 65.
4. **Hair** (16, 10 natural colours): 5 coiled, loc'd or braided; shaved; headscarf.
5. **Work look** (6 outfits): switches for glasses, beard, hearing aid.
6. **Name and pronouns:** surname optional; she, he, they, own words.

### Avatar: 10 categories, 16 sliders

Doors: keep scan, 12 presets, surprise me, enter code.

1. **Frame:** 12; sliders height, legs, shoulders, hips, bulk.
2. **Skin:** 18 tones (6 unreal), 16 marks, two at once; slider depth.
3. **Face:** 12, 6 mouths; sliders jaw, length, nose, age.
4. **Eyes:** 14 shapes, 24 two-tone irises per eye, 4 pupils, 10 brows, 6 lashes; sliders size, tilt, softness, brow weight.
5. **Hair:** 24 cuts (8 textured) or 12 fringes × 12 backs; 24 colour pairs plus free wheel; streaks in 6 places; 8 beards; sliders length, fullness.
6. **Extras:** 8 ears, 6 horns or halos, 12 wearables (three at once).
7. **Outfit:** 8 sets, 3 dyes from 16; helmet can hide.
8. **Bearing:** 8 stances, 8 resting faces, 8 voices, 5 pitches.
9. **Discipline** (6 working names, gain / price): Longsword, widest parry / plain without it. Twin blades, fastest / thin guard. Greatblade, breaks guards / slow. Spear, reach / helpless up close. Gauntlets, stagger / no reach. Focus, range / fragile casting.
10. **Origin** (6): Courier, long sprint / small bag. Debtor, fine weapon / lender takes a tenth. Exile, free camps / dear towns. Archivist, reads old script / less health. Deserter, strong guard / hunted. Blank, perk at level ten / nothing before.

Gate: handle, pronouns, last look.

### Layout

- **Kiosk:** live person framed left, six arrow rows right, shutter below. Same on phones.
- **Desktop:** category rail left; figure in the middle 55%, lens shifted so nothing covers it; right panel (26 rem) with tiles four across, relatives, fine-tune. Under the figure: lights, expression, walk. Bottom: undo, compare, dice left; Dive right.
- **Phone, 844 × 390:** figure left 45%. Right, downwards (px): chips 44, two tile rows of 84 (one if under 360 high), one slider 48, toolbar 48. Only sideways scrolling. Text fields on top, clear of the keyboard.

### Ten details

1. New body: the avatar studies its hands and closes them.
2. In the black floor, upside down, the office self copies every move.
3. The shutter keeps the exact frame, blink included; that photo stays on lanyard, doors and save slot.
4. Eyes follow the pointer; left alone, the avatar sits down.
5. New hair settles after a head shake.
6. People arrive as ink drawings and take colour when confirmed.
7. "Shadow: taken 48,211 times. Keep it?"
8. No passer-by shares your hair and colours.
9. Two-sided share card: badge and avatar.
10. Change your real hair: a colleague notices next morning.

## Sources

1. Yongcheng Liu, "How to help non-professional players better customize their character faces?", 2023: https://www.gamedeveloper.com/design/how-to-help-non-professional-players-better-customize-their-character-faces-
2. Chris Kerr, "How the Baldur's Gate 3 character creator brings modern flair to old school fantasy", 2023: https://gamedeveloper.com/art/building-an-inclusive-character-creator-for-the-fantasy-world-of-baldur-s-gate-3
