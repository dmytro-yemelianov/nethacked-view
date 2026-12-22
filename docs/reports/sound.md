# Sound: blows, rays, blasts, doors, steps

Branch `feat/sound`. Asked for by the owner on 2026-12-22. The contract stays
at 4, and no golden moved.

## What there is

- `View::take_sounds` names what began since the last call, with gain and pan
  (`crates/nethacked-view/src/sounds.rs`): 25 keys.
- `assets/sounds.toml` has a pfxr recipe for each; `tools/sounds` bakes three
  variants of each into `assets/sounds/`, 75 files, 1.6 MB.
- `web/view/sound.js` plays them, for the page (a switch and a volume in the
  menu) and for `embed.js` (`setSound`).

- `web/view/sounds.html` shows, plays and changes each sound, and exports
  `sounds.toml`. It bakes with `tools/sounds` as wasm, and its self-test finds
  all 75 files byte for byte the same.

## Measured

- Frame times are those of `origin/main` within the noise: `lit_room` at
  1280 × 800 took 3.60 ms against 3.79, `shop` 3.85 against 3.93.
- `tools/sounds -- --check` finds every file as baked, on the Mac that baked
  them. No other machine has tried.

## The review

One fresh review of the branch. Fixed, each with a test that failed first: a
door found open on coming back sounded; a run's steps sounded all at once; the
first tap on a touch screen did not start the sound (`--tap` in
`view-page-drive.mjs`, by the browser's own rules); the keyboard could not
work the switch.

## Known gaps

- A game that embeds the view cannot turn the sound off before `firstPerson`
  returns, so a player who wants silence may still fetch the files.
- Turning the sound off or down does not touch what already plays (a second
  at most).
- Files that failed to load are not asked for again until the page reloads.
- iOS Safari has not been tried.
- **Nobody has judged the sounds by ear yet.** The recipes were set by
  numbers: length, loudness, brightness.
- **Deafness comes from the status conditions**, which leave out what the
  player's options hide. C shows `deaf` and `fly` unless told otherwise
  (botl.c:824, :826). A player who hides them hears while deaf, and hears
  steps while flying.
- Sounds of what the hero does not see are not in the scene (contract 5).
