# The audit's leftovers

Branch `feat/audit`, asked for by the owner on 2026-12-23. The contract stays
at 4, and no golden moved.

- **A creature on stairs** climbs with its step. Its height and the share of a
  lit square's light on it glide as its place does (`motion.rs`, `Gliding`);
  before, both changed at once when the step began. A step that takes over
  from another starts from where the creature is shown.
- **The bar** is kept as it was drawn (`bar.rs`, `Kept`) until the flames'
  next step, seven times a second, or another scene, size, layout or art. A
  frame of the `hands` fixture, natively on an M5: 1.60 to 1.42 ms at
  1512 x 945, 3.98 to 3.31 ms at 2560 x 1440. The pixels are the same: a test
  compares a kept bar with one drawn anew.
- **Dead textures**: `StairsUp` and `DecalStairs`, which nothing has drawn
  since the stairs got a volume, are gone, with the sprite
  `tex-stairs-up.png`, its ledger rows and its prompt. The sprite tools' test
  counts 13 pieces of furniture, not 14.

For a host in Rust: `Camera::glide` holds `Gliding`, not a tuple.
