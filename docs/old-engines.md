# How Wolfenstein 3D and DOOM move, and what we take from it

Read from the two games' programs, checked against the sources id published.
Only rules and numbers are taken: no code, no picture, no sound.

**What was checked in the programs.** `DOOM.EXE`: the table of states is at
0x9da3c, 967 records of 28 bytes; sprite, frame, time and next state are the
same as in the published `info.c` in all 967. `WOLF3D.EXE`: records of 16
bytes; from the guard's first state on, all 295 of `WL_ACT2.C` (without the
Spear of Destiny ones) are there in the same order with the same times. The
rest below is from the sources.

## The clock

| | Wolf3D | DOOM | Ours |
|---|---|---|---|
| Step of the world | 70 a second, as many as passed since the last picture | 35 a second, fixed | a turn |
| Positions | constant speed, no easing | constant speed; the hero has inertia and friction | eased, 180 ms a step |
| Pictures | change every 3 to 25 tics, 45 to 350 ms | every 2 to 10 tics, 57 to 285 ms | **one, for ever** |

## A thing is always in a state

Both have the same small machine: a state is *a picture, how long, what it
does, which is next*. Nothing asks "which animation plays"; the thing is in a
state and its time runs out. Walking, a blow, pain and death are rows of one
table, and a shot simply puts the thing into another row.

| | Wolf3D guard (70 a second) | DOOM zombie (35 a second) | DOOM imp |
|---|---|---|---|
| Stands | 1 picture | A 10, B 10 | A 10, B 10 |
| Walks (hunting) | 4 pictures, 13 8 13 8 | A B C D, 8 each | A B C D, 6 each |
| Strikes | 20, **20**, 20 | E 10, **F 8**, E 8 | E 8, F 8, **G 6** |
| Pain | 10 | G 6 | H 4 |
| Dies | 15 15 15, stays | 5 5 5 5, stays | 8 8 6 6, stays |

What follows from the table:

- **A walk is four pictures**: a contact, a passing, the other contact, the
  other passing. The feet change while the body goes on evenly. A picture that
  only glides is a board on wheels.
- **A blow has a wind-up.** The hit comes with the second or third picture, 290 to
  570 ms in (Wolf3D acts when a picture ends); the hero sees it come. After it the thing stands open.
- **Pain interrupts.** DOOM's zombie goes into it 200 times of 256, a baron 50:
  that is how weight is told.
- **Death is drawn**, four or five pictures in 0.6 to 0.8 s, and the last one
  stays on the floor.
- **No two are in step.** DOOM takes a random 0 to 3 tics off a thing's first
  state. Two of a kind never move as one.
- Eight sides are drawn (Wolf3D 8, DOOM 5 and three mirrored) while a thing
  walks; death has one. In both a thing turns by 45 degrees at once.

## The hand

DOOM's weapon is a thing with states too. The fist: 4, **4**, 5, 4, 5 tics,
the hit on the second. It bobs on a half circle, up to 16 pixels, as wide as
the hero is fast; once in 64 tics. The eye bobs with it, half as much, once in
20 tics. A weapon goes down and comes up by 6 pixels a tic, 16 tics each way.
Wolf3D has no bob: four pictures of 6 tics, the hit on the second or third.

## The world lives without the hero

- A torch has four pictures, 4 tics each, always lit whatever the room's light.
- What can be picked up blinks: armour 6 tics plain, 7 bright; a bonus goes
  through four pictures there and back.
- Lights flicker: 5 tics bright, 15 or 35 dark; others glow up and down.
- A door takes 64 tics: 0.9 s in Wolf3D, 1.8 s in DOOM. Ours takes 0.15 s.

## Light and colour

- DOOM has 32 maps of the 256 colours, from full to black, 16 levels for a
  room, and goes through them by distance, in visible steps. Wolf3D has none.
- Walls along one axis are a step lighter than along the other (in Wolf3D a
  second, darker picture of each wall). That alone makes corners readable.
- Some pictures are at full light in the dark: fire, a shot, eyes.
- A hit tints the whole palette: DOOM has 8 reds, more for a harder hit, and it
  fades by itself.
- Columns and pixels are taken as they are: nothing is smoothed.

## What we took

1. One pixel, true sizes, few paints (`paint.rs`).
2. A creature is always in a state (`acts.rs`): it stands in two pictures,
   290 ms each, steps in four, two to a square, draws itself together for
   100 ms, strikes, and is thrown aside for 170 ms when it is hit, which cuts
   its blow short. When it breathes depends on its track, so no two are in
   step and the same scene still gives the same pixels.
3. A picture of the blow where one is drawn (`mon:<name>#blow` in the
   manifest). The others are made from the one picture, pixel by pixel.
4. A blow takes 400 ms, not 260, and lands at 140: still sooner than in the
   old games, as here a turn waits for it. A door takes 300 ms, not 150.
5. The hands swing with a step, to one side and then to the other.

## What we did not

- The way between two squares stays eased: a turn is one jerk, not a run.
- Eight sides. C does not tell which way a monster faces; it could be the way
  of its last step.
- Drawn deaths, lights that flicker, a torch that burns on the wall.
