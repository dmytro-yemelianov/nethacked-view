# Sound: design

Approved by the owner in conversation, 2026-12-22.

## Why

The hero's acts should be felt: blows, rays, blasts, doors, steps. Hearing
what the hero does not see (a fountain, a watchman, a fight behind a wall)
comes later: it needs contract 5 and NetHackED's `Soundeffect` calls
(sndprocs.h, about 200 names in seffects.h).

## Goals

- The page and `embed.js` play a sound for what the scene already tells.
- The contract stays at 4. Pixels and goldens do not move.
- The engine says what is heard, how loud and on which side; a host plays it.

Not now: music, ambience, contract 5, a native player.

It fails, even if it works, when it tells more than the hero knows, when it
costs frames, or when it cannot be turned off.

## Approaches

1. **Baked WAVs, like the art (picked).** A tool renders recipes with pfxr;
   the files are committed. No render at play time, no new dependency in the
   workspace. Cost: a fixed number of variants, and a run of the tool after a
   recipe changes.
2. **`rfxr` in the wasm.** Endless variants, but 14 to 47 ms a sound natively,
   mostly wavetables, so it needs a worker, awkward from another origin.
3. **`rfxr`'s own wasm beside the page.** The same, and a second module.

## The parts

### The source of the synthesis

The public repository `dmytro-yemelianov/fxed`, crate `rfxr` (MIT), pinned at
`c6c51efc0beb443886af6c70d590159517f846c1`. Only the tool depends on it.

### The sounds

25 keys, three variants each, mono, 16 bits, 22,050 Hz:

- `step`, `door_open`, `door_close`, `throw`, `dig`, `flash`, `shield`
- `hit`, `kill` (a lethal blow), `hurt` (a blow on the hero, lethal or not)
- `beam_` + `magic_missile`, `fire`, `cold`, `sleep`, `death`, `lightning`,
  `poison_gas`, `acid`
- `blast_` + `dark`, `noxious`, `muddy`, `wet`, `magical`, `fiery`, `frosty`

`assets/sounds.toml` holds a recipe for each: pfxr's `?fx=` value and a peak.
Files are `assets/sounds/<key>-<1..3>.wav`; variant 1 is the recipe itself, 2
and 3 come from `mutate`. All together at most 2 MB. `assets/sounds/NOTICE`
names pfxr's authors.

### The engine

`View::take_sounds()` gives what began since the last call: key, gain, pan.

- An effect sounds when its turn in the queue comes. Skipping the effects
  drops the sounds not begun yet.
- A step to a next square on the same level sounds, unless the hero
  levitates, flies, is under water or engulfed. A jump, a new level and the
  first scene do not.
- A step sounds when the eye begins it, so a run sent all at once is heard
  square by square.
- A door that opens or closes in the hero's sight sounds. One out of sight
  does not: its square is memory. Nor does
  one the hero finds changed on coming back.
- A deaf hero (`Condition::Deaf`) hears nothing, as C's `Soundeffect` does.
- Gain: 1 up to one square away, then `1 / (1 + 0.25 (d - 1))`. Pan: -0.8 to
  0.8 by the side of the facing, 0 on the hero's own square.
- At most 32 sounds wait; more are dropped, so a host that never asks costs
  nothing.

### The page

`web/view/sound.js` loads the files after the first key or click (browsers
allow no sound before), picks a variant at random, shifts its pitch by up to
5 %, and plays at most 8 at once. The page's menu has a switch and a volume;
both are remembered in `localStorage`. `embed.js` gives `setSound({ on, volume })`.
Default: on, 0.6. A file that fails to load is silent and stops nothing.

## Checks

Rust tests for the rules above; a test that every key has its three files;
the page's self-test loads and plays. The owner judges the sounds by ear.
