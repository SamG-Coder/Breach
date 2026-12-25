# Brief: the hero's hands (game/hero.rs, game/answer.rs, anim.rs additively)

Read `_fight.md`, then FIGHTING.md 1 to 4, 7 (vows, handle), 8, 10. You make everything the *player's* body does by night.

1. **Answers**: parry, late dodge, clash, set point, vault, graded early/time/clean/letter, with the three open frames after contact, Breath and Focus back by grade, `Answer {t, grade, kind, at}`
   as one event everybody listens to (skills count it, overtime fills, foes lose composure, the page draws the ring, sound plays its note). Put this type and its bookkeeping (last ten answers for
   the ones who read you, blows known by heart) into a new file `game/answer.rs`.
2. **Four disciplines**, each with chain of four, charged heavy, plunge, guard, parry pose, dodge, sprint attack, stance, draw and sheathe, and its own answer. They must *feel* different within
   three seconds: tempo, reach, weight of the stop, sound, trail. New moves in anim.rs are additive (`Move::Twin1` ...). Poses with character: Longblade composed and exact; Twins low, restless; Gavel swings the
   person as much as the person swings it; Pike lazy circles, sudden lines. Weapons are `Gear::Long*, Twin*, Gavel*, Pike*`; left hand `Human::off`.
3. **Weak side, criticals, coin** (section 4). Red edge only on the outline of the arc.
4. **Handles**: `Climb { giant, frame, from, to, secs }`: the hero jumps at the handle, holds, is carried or runs up (steered left and right, one more press at the end), then falls clear. Generic; bosses supply
   frames and paths. Toll Keeper's rising barrier, Dogear's ear (hold a button against his shaking), the Registrar's stair of drawers, the Lamplighter's pole.
5. **Vows** (section 7): state, seal, the consequences for the hero; `swear` in the HUD.
6. **Overtime** and **death** with the page in red pencil, starting again at the phase, the rehearsal (one blow alone in ink at 70, 85, 100 percent).
7. **Assist**: generous windows, auto aim as it is, hold instead of tap.

Not yours: arts and skills (skills.rs), what enemies do (foe.rs), HUD drawing.
Prove it: tests 1, 2, 3, 6 of section 10 as far as they concern you; `bout.rs` with one bot per discipline. Filmstrips of all four chains side by side as contact sheet, with the parry pose and the heavy's impact.
