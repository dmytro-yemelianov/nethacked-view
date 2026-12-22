# The compass, and a list to pick from

Branch `feat/compass-pick`, asked for by the owner on 2026-12-22. The contract
stays at 4.

- **The compass** (`compass.rs`) is a brass dial at the picture's top. Its card
  turns under a fixed mark: what is at the mark is the way the hero looks. The
  needle's red half points north. It took the place of the strip of letters.
  With a window open (the inventory, a sheet) it is not drawn.
- **A message** starts at the top left beside the compass, or under it where a
  frame is too narrow for 24 letters there.
- **A list to pick from**: `Words::pick` is the line the player is on, and
  `Words::things` the inventory letter of the thing on each line, whose picture
  the engine takes from the scene. `embed.js`: the fourth argument of `words`,
  `{ pick, things }`. A long list scrolls to the picked line; `sheetLine` finds
  the line drawn under a tap. The game keeps the keys and the answer.
- `nethacked-view-snap --pick N` draws such a list from a scene's inventory.

The goldens that moved are the frames with the HUD (`bar ...`); no world
picture did. NetHackED lays its own map under the compass when it is whole:
its style sheet must leave 39 units there, not 20.
