# The page fills the window

**Size** (`web/view/size.js`). The picture takes the window's own shape between 8:5 and 12:5; outside
that range the rest is black. One engine pixel is a whole square of device pixels, so nothing is
stretched or blurred. `Lines` in the menu asks for a height (200 to 1200). `Auto` aims at 800 or more
and goes down to 600, then 400, when frames cost over 12 ms on average.

**Field of view** (`render::half_fov`). A frame wider than 8:5 sees more at its sides; heights and
shapes stay. At 8:5 and narrower nothing changed, and no golden moved. `tests/wide.rs` compares the
middle of a wide frame with the 8:5 one.

**Resizing** goes through `ViewPage::resize`: the scene, facing, art and HUD stay. The page used to
build a new `ViewPage` and load all art again.

**Controls** (`web/view/keys.js`), what was wrong:

- `hjklyubn` and `i` did nothing on a Ukrainian layout; now a key with no Latin letter counts by its place.
- The number pad did nothing; now it walks eight ways, relative to the facing.
- A held key acted on every repeat, some thirty a second, and a held `i` made the inventory flicker.
- Any key at all, Shift too, cut the running effects short.
- The walker went aslant through doors, into creatures, and left its steed behind.

The menu (top left) holds the selects and the help; a double click or its button asks for full screen.

**Cost** in wasm, headless Chrome on the development Mac, lit_room: 1.3 ms at 640x400, 4.7 ms at
1280x800, 10.2 ms at 1920x1200. Drawing is on the CPU, so the cost grows with the pixels.

**Checked**: the self-test (`selftest.js`: sizes, keys, held keys, doors, steed), and by hand real key
events and six window shapes, 390x844 to 2560x1080. The full screen request itself was not tried:
headless Chrome has no screen to fill. Touch control does not exist.
