# First-person view: the contract and the engine

Status: design, 2026-12-20, at the owner's request. Since 2026-12-20 it
lives in its own repository, `nethacked-view`, split from NetHackED with its
history (the owner's answer 4).

- The contract is built: crate `nethacked-scene`, `CONTRACT` 4.
- The engine side is cards W1 to W4 below; W1 to W3 are built and reviewed.
- The game side is card T1: a translator from the engine's state to a
  scene. It lives in NetHackED and depends on this repository's
  `nethacked-scene` by a tag. It comes after v0.10.0.

C references (`display.h:499`, `vision.c:153`) are into NetHack 5.0's
source. Paths under `crates/nethacked-sim` and `scripts/` that this
repository lacks are NetHackED's.

## Intent

The owner wants to walk NetHackED's levels in first person, the way one walks
Doom, Heretic or Hexen. The view is our own engine, in Rust. NetHack's world
has no heights: every square is on one level, with one floor and one ceiling.

The contract comes first. It states what a three-dimensional view needs, in
its own words, and it does not follow today's screen (`screen.rs` cells,
characters, colours). The engine is built against the contract now. The
translator that fills the contract from the game comes later and answers to
it.

## Decisions already made (the owner, 2026-12-20)

1. Our own engine. Not GZDoom, KEX or Doomsday.
   - KEX is closed.
   - GZDoom and Doomsday are GPL C++ real-time engines. Joining them to an
     NGPL game works only as separate processes.
2. It parses the map and draws from the hero's eyes: 2.5D, one height.
3. It does not take today's display as its model. A contract of its own
   comes first.
4. The contract and the engine side come now. The NetHack side, the
   translator, comes later.
5. Sprites will most likely be generated with Gemini.

## Calls made in this design

1. **A grid raycaster.** The engine casts rays over the square grid, column
   by column (DDA, as Wolfenstein 3D did). It casts the floor and the
   ceiling row by row, and draws things and creatures as billboards. With no
   heights and square cells, this is exact for NetHack's world. It is small
   (about 2,000 lines) and deterministic, and it runs on the CPU in wasm. A
   polygon engine would buy nothing without heights. An isometric view can
   later read the same contract.
2. **8-bit colour with light by colour maps.**
   - One palette of 256 colours.
   - 32 light levels, each a table from colour to colour, as Doom's
     COLORMAP is.
   - The engine draws into an indexed buffer at 640 × 400 (the owner's
     answer 3), which the host scales to the window.
   - pixel-ssh's framebuffer is indexed with a 256-colour palette too, so
     the play page can present through it later.
3. **Meaning, not glyphs.**
   - The contract says "a closed door in a wall that runs north to south",
     not glyph 2362.
   - Ground, furniture and traps are enums taken from C's map symbols
     (defsym.h).
   - Things and creatures are *looks*: keys such as `mon:gnome leader`,
     `body:newt`, `statue:newt` or `obj:potion:ruby`, each with a fallback
     symbol and colour.
   - A look keys what the hero sees, never what the thing is. Two objects
     that look alike share a key, so they share a picture by construction.
4. **Knowledge is in the contract.** Each square says:
   - whether its ground is known at all;
   - whether it is in sight now;
   - whether the hero knows it lit.

   Detected objects and traps may sit on unknown ground. The engine draws
   what the scene says and guesses nothing beyond it.
5. **Facing belongs to the view.**
   - The game has no facing. It hears only a compass direction (`Dir8`,
     C's order and keys).
   - The view turns in eighths of a turn, and a turn costs no game time.
   - Relative keys (forward, back, strafe, turn) become a `Dir8` through
     the view's facing.
6. **Unknown ground is darkness that stops sight.** The engine draws a
   square the hero never saw as a black block with no texture. A dark
   corridor then reads as a tunnel, and nothing beyond the known is drawn.
   The translator card may revisit this once dark rooms are seen through it.
7. **Smooth motion only by track.**
   - A creature moves smoothly from square to square only when both scenes
     give it the same `track`.
   - The game never gives a lost creature its track back.
   - So the motion tells nothing the hero did not see. No monster id
     crosses the contract.
8. **Effects travel with the scene.**
   - Rays, flights, explosions, digging, flashes and sparkles that happened
     since the last scene come as a list.
   - The engine plays them in order, then shows the scene.
   - The scene is the state after all of them.
9. **Art by key, with defaults built in.**
   - A manifest maps look keys and texture names to images.
   - With no art at all, the engine still draws everything:
     - walls, floors and ceilings from procedural textures for each theme;
     - looks as their fallback symbol on a billboard.

   Gemini's art replaces the defaults key by key.
10. **Text is the host's.**
    - The engine draws the picture and the graphic HUD: bars, numbers,
      compass and the small map.
    - The page draws messages and status lines in HTML, so every script
      (Ukrainian too) works with no bitmap font of ours.
    - The engine carries one small ASCII bitmap font (public domain), for
      the fallback symbols and the HUD's numbers. A symbol outside ASCII
      is drawn as a plain marker.

## The contract: `nethacked-scene`, version 9

Version 1 is tagged `scene-v1`; version 2, `scene-v2`, added the hero's hands
(`Hero.hands`) and the inventory (`Hud.inventory`); version 3 added
the hero's face (`Hero.face`), and `Hud.hunger`, `Hud.burden` and
`Hud.conditions`; version 4, a blow that lands (`strike`); version 5,
the state of an object (`Look.state`); version 6, the hero's kick
(`kick`); version 7, the hero's blow (`swing`); version 8, a
creature's blow (`lunge`); version 9 (this),
the hero's death (`Hero.dead`). Rings (`uleft`,
`uright`) and the light in hand wait for a later version.

The types live in `crates/nethacked-scene/src/` (`scene.rs`, `look.rs`,
`effect.rs`). The rules live in
`src/check.rs` and `src/item.rs`: `Scene::check` for one scene and `check_pair` for two in a row.
The wire form is serde JSON. Its field names are part of the contract, and
`crates/nethacked-scene/tests/contract.rs` `the_wire_form_is_fixed`
serializes one scene that sets every field and uses every variant, plus the
eight `Dir8` names (`w nw n ne e se s sw`), and compares the bytes with the
committed `tests/wire.json`. A renamed field or variant fails it. Changing the
wire form on purpose means a new `CONTRACT` number and a new `wire.json`.

**The scene as a whole**

| Type | What it says | C source |
|---|---|---|
| `Scene` | `contract`, `seq` (grows), `turn`, `level`, `cells` (row by row), `hero`, `creatures`, `effects`, `hud` | |
| `Level` | `key` (opaque; a new key cuts every tween), `width`, `height`, `theme` | global.h:382-383 (80 × 21) |
| `Theme` | `main`, `mines`, `gehennom`, `knox`, `sokoban` | display.h:515-519 (`GLYPH_CMAP_MAIN_OFF` to `GLYPH_CMAP_SOKO_OFF`) |
| `Hero` | `at`; `engulfed` (a look), `underwater`, `blind`, `hallucinating`, `levitating`, `riding`, `dead`, `hands`, `face` (a look: `hero:<role>:<race>`, or `mon:<name>` when polymorphed) | decl.h:94-96 (`uwep`, `uarms`, `uswapwep`, `uarmg`); role.c `roles[]`, `races[]`; flag.h:34 (`female`); you.h:554 (`Upolyd`) |
| `Hands` | `main` (a look), `off` (a look), `gloves` (a look); each `None` when empty | decl.h:94-96 |
| `Hud` | `messages`, `status` (lines), `vitals` (hp, pw, ac, xl, depth, gold), `hunger`, `burden`, `conditions` (a list), `inventory` (rows) | botl.h:54-56 (`BL_GOLD`, `BL_ENE`, `BL_XP`, `BL_AC`, `BL_HP`); eat.c:70 (`hu_stat`); botl.c:11 (`enc_stat`), :781 (`conditions[]`) |
| `InvItem` | `letter`, `text` (as the game words them), `look` | obj.h:71 (`invlet`) |

**Squares**

| Type | What it says | C source |
|---|---|---|
| `Cell` | `terrain` (None: never known), `seen`, `lit`, `feature`, `trap`, `objects`, `engraving`, `gas` | defsym.h:112-117, :204 |
| `Terrain` | `rock`, `wall`, `doorway`, `door{open, wall}`, `bars`, `tree`, `floor`, `corridor`, `pool`, `ice`, `lava`, `lava_wall`, `drawbridge{open, wall}`, `air`, `cloud`, `water` | defsym.h:90-152 |
| `Feature` | `stairs{up, branch}`, `ladder{up, branch}`, `altar{align}`, `grave`, `throne`, `sink`, `fountain` | defsym.h:120-137, display.h:346-352 (`altar_types`) |
| `Trap` | the 25 known traps, `arrow_trap` to `trapped_chest` | defsym.h:157-182 |
| `Objects` | `top` (a look), `pile` | |

**Things, creatures and effects**

| Type | What it says | C source |
|---|---|---|
| `Look` | `key` (grammar above), `ch`, `color` (0 to 15), `female` (only `mon:`, `statue:` and `hero:`), `state` (never on `mon:` and `hero:`) | defsym.h:466-484 (object classes); display.h:499-511 and :535-537 (`GLYPH_MON_FEM_OFF`, `GLYPH_STATUE_FEM_OFF`) |
| `ItemState` | what the hero knows of an object, each field left out when there is nothing to tell: `lit`, `used`, `candles`, `wear` (a list of `how`: `rusty`, `burnt`, `cracked`, `corroded`, `rotted`, with `level` 1 to 3), `proof`, `greased`, `poisoned`, `diluted`, `eaten`, `buc`, `lock` (`locked`, `unlocked`, `broken`), `open`, `trapped`, `empty`, `count` (from 2), `shop` (`for_sale`, `unpaid`, `no_charge`) | obj.h `struct obj`; objnam.c:1143-1190, :1231-1680 (`doname`) |
| `Creature` | `at`, `sense`, `look`, `pet`, `ridden`, `track` | |
| `Sense` | `seen`, `detected`, `warning{level 0-5}`, `unseen` ("I") | sym.h:174 |
| `Effect` | `beam{ray, path}`, `flight{look, path}`, `explosion{blast, at}` (3 × 3), `dig{path}`, `flash{path}`, `shield{at}`, `strike{at, lethal}`, `kick{at, boots}`, `swing{at, off}`, `lunge{track, at}` | zap.c:45-52 (`ZT_MAGIC_MISSILE` to `ZT_ACID`), display.h:316-322 (`EXPL_DARK` to `EXPL_FROSTY`), explode.c:214 |
| `Dir8` | W, NW, N, NE, E, SE, S, SW; `delta`, `key`, `turned` | decl.c:77-78, cmd.c:3346 (`sdir`) |

**What `Scene::check` enforces**

- **The scene as a whole:**
  - the version is 5;
  - no condition is told twice;
  - the hero's face keeps the key grammar and is a hero or a monster;
  - the cells fill the level exactly;
  - the hero is on the map;
  - every look of the hands and of an inventory row keeps the key grammar
    and names an object (`obj:`); an inventory row has a letter that is
    not empty and not a control string, and words.
- **Squares:**
  - unknown ground is neither seen nor lit, and carries no furniture and no
    engraving;
  - furniture stands on floor or corridor;
  - every look keeps the key grammar, a colour from 0 to 15, and a fallback
    symbol that is not a control character;
  - a state keeps its bounds: wear of level 1 to 3, one kind from each of
    C's two groups, at most 7 candles, no box both open and locked.
- **Creatures:**
  - at most one per square, and none on the hero's square except the
    steed;
  - a creature has a look exactly when it is seen or detected;
  - a warning's level is 5 at most;
  - a track names one creature.
- **Effects:**
  - every square is on the map;
  - a path never jumps (a bounce may repeat a square).

**What `check_pair` enforces:** `seq` grows; `turn` does not fall; one
level key has one size.

`Terrain::blocks_sight` is C's `does_block` (vision.c:153) for the ground.
The view uses it to tell blocks from open ground. A boulder blocks sight
too, but it is an object, so the view draws it as a large billboard.

A change to the contract bumps `CONTRACT`, and both sides change in the
same pull request.

## The engine: `nethacked-view`

A library crate. It depends on `nethacked-scene` and on small pure crates
only; it never depends on the game. A test reads its `Cargo.toml` to hold
that line.

### Interface

```rust
pub struct Canvas<'a> { pub width: usize, pub height: usize, pub pixels: &'a mut [u8] } // indexed
pub struct Assets { /* textures and sprites, indexed; Assets::builtin() needs no files */ }
pub enum Rel { Forward, Back, Left, Right, ForwardLeft, ForwardRight, BackLeft, BackRight }

impl View {
    pub fn new(assets: Assets) -> View;
    pub fn take(&mut self, scene: Scene) -> Result<(), Vec<String>>; // check + check_pair; starts tweens, queues effects
    pub fn facing(&self) -> Dir8;
    pub fn turn(&mut self, eighths: i32);    // starts a turn tween; no game time
    pub fn step(&self, rel: Rel) -> Dir8;    // the compass step the page sends to the game
    pub fn tick(&mut self, ms: u32);         // advances tweens and effects
    pub fn busy(&self) -> bool;              // a tween or an effect still plays
    pub fn render(&self, canvas: &mut Canvas);
    pub fn palette(&self) -> &[[u8; 3]; 256];
}
```

`render` is a pure function of the view's state. Time enters only through
`tick`, and randomness only through hashes of positions, `turn` and the
view's clock. The same calls give the same pixels on every machine.

### Drawing the world

**Walls and floors**

- **Blocks.** A ray stops at ground that blocks sight, and at unknown
  ground (call 6).
  - Walls, rock and raised drawbridges use the theme's wall texture.
  - A tree, a cloud, a wall of water and a wall of lava each have a
    texture of their own.
  - Lava walls are drawn at full brightness.
- **Doors.**
  - A closed door is a thin panel across the middle of its square, lying
    along its wall's axis.
  - An open door is a panel against the doorway's side, at right angles to
    the wall.
  - A door that opens or closes between two scenes swings over about
    150 ms.
- **Bars.** They are seen through: a masked texture. The ray goes on, and
  the masked hits of a column are drawn back to front after the opaque one.
- **Floors and ceilings.**
  - Each floor square takes its ground's texture: floor, corridor, doorway,
    pool, ice, lava, open drawbridge or air.
  - Pools and lava are animated by colour cycling. Air shows sky.
  - Ceilings come from the theme: rooms take the theme's ceiling, corridors
    take rock, and air takes sky.
- **Light.** It comes per square, from the scene:
  - **seen and lit:** bright, fading a little with distance;
  - **seen and dark:** lit only close to the hero, as by a torch;
  - **remembered:** a colour map of its own, dim and cool, so that memory
    reads as memory;
  - **unknown:** black.

  Faces running north to south are a step darker than faces running east
  to west.
- **Cut corners** (`corner.rs`). Where the hero may step on the diagonal
  past the corner of a solid or unknown square (hack.c, `test_move`), the
  corner is cut off, so the way and what is behind it show. Not in Sokoban
  and not by a door, where the hero may not pass. The cut of a built wall is
  of dressed stones (`quoin.rs`), so the way shows from afar.

**Billboards**

Billboards are sorted far to near and clipped against each column's depth.
They stand on the floor at the scale their art gives.

- **Things.** The object on top is drawn, with a second, offset copy for a
  pile.
  - A statue is its monster's art through a stone colour map.
  - A corpse is its monster's art laid on its side, through a dark colour
    map.
- **Creatures.**
  - **Seen:** drawn as they are.
  - **Detected:** drawn through walls, through a sensed colour map, with no
    depth test. The hero knows where they are.
  - **Warning:** a glowing mark, its colour rising with the level. Drawn
    through walls with no depth test, like a detected creature: C shows a
    warning exactly where the hero cannot see the monster
    (display.c:1039-1056).
  - **Things on unknown ground** (a detected object or trap) are drawn the
    same way, through the black blocks in front of them.
  - **Unseen ("I"):** a faint shimmer.
  - **Pets:** a small mark.
  - **The steed:** not drawn.
- **Furniture and traps.**
  - Altars, fountains, thrones, sinks, graves and up ladders are
    billboards.
  - Stairs have a volume (`stairs.rs`). Up stairs are a flight of steps
    into a lit hole in the ceiling; down stairs are steps into the floor
    with a rail on three sides. The contract does not say which way a
    flight runs, so the squares about it do (`flight.rs`): its foot is at
    an open side, across from a wall if there is one. What stands on up stairs stands
    halfway up. A branch staircase's steps have yellow edges. A ladder
    has a hole in the ceiling or in the floor. The hero's own square is
    not in the picture ahead, so over stairs or a ladder the eye leans by
    itself (`gaze.rs`), most of the way it goes to look down: the hero
    sees the very flight that stands there, and it turns as the world does.
    A flight up is sunk when the hero does not look up it, or when there is
    open ground beyond it (`stairs.rs`), so
    that it hides nobody. An open box is drawn along the picture's foot
    (`underfoot.rs`).
- **Looking down and pointing (`gaze.rs`).** `look_down` takes the eye a
  step back, up and down, till the hero's own square and the next one fill
  the picture; the hands go out of it. `set_mark` frames a square and looks
  at it, down if it is near, and `square_at` says which square is under a
  pointer. The facing stays, no game time goes by, and a step looks ahead
  again.
  - Holes, trap doors and pits are floor decals.
  - Other known traps are floor decals. A web and a magic portal are
    billboards.
  - Engravings and gas are a floor decal and a drifting tint.

### Motion and effects

- **The hero.**
  - A step to a neighbouring square glides over about 180 ms. Any other
    change of square cuts.
  - A turn glides over about 180 ms. The field of view is about 66°.
  - A glide starts at the speed the eye already has (`tween.rs`). A held
    key repeats faster than that, so each step takes over from the last in
    motion, and a walk or a turn is one motion.
  - The eye sits at half the wall's height, a little higher when
    levitating (with a slow bob) or riding.
  - When the hero dies (`death.rs`) the hands drop, the eye falls to the
    floor in 500 ms from the last blow, and the picture goes dark, with
    blood at its edges, by 1.1 s. The game's words wait for that, and
    `View::dying` tells a host to take no key meanwhile. It stays so while
    the scenes say `dead`.
- **Creatures** glide by track, as call 7 says.
- **Effects** play in order before the scene settles:
  - **beam:** runs along the path, about 25 ms a square, and what it leaves
    fades in 240 ms. Each kind has its own shape: tongues of fire,
    splinters of cold, a jagged bolt, waves of sleep, drops of acid;
  - **flight:** the look glides along the path in a low arc, about 40 ms a
    square;
  - **explosion:** a ball over the 3 × 3 squares, about 450 ms, with smoke;
  - **dig:** chips of rock;
  - **flash:** a white flare;
  - **shield:** two rings of sparkles;
  - **swing:** the hand strikes (`swing.rs`): a blade goes round, a point
    goes in, a fist goes out; the second weapon's or punch's is the left
    hand. It lands after 100 ms, and then the scene shows and what it did
    begins, while the hand goes back. With no blow after it, it missed.
  - **lunge:** a creature strikes at the hero or at another: it leaps up to
    0.38 of a square towards its target in 90 ms and goes back, over the
    scene that brought it. Blows that overlap do not add up. The `strike`
    after it begins as it lands; with none, it missed.
  - **kick:** the hero's leg comes from the lower right, the sole ahead
    (`foot.rs`): bare, in leather or in steel, by what is worn. It is there
    after 130 ms, and what it does (a flight, a blow) begins then. The hands
    make way. A kick aside is looked at while it plays; the facing stays.
  - **strike:** sparks off what was hit, and dust when it died. On the hero:
    red at the picture's edge the blow came from (`hurt.rs`): the top is
    ahead, the bottom behind, two edges for a slanting one. The side is that
    of the lunge, the flight or the ray told before it; with none, all four.
    Blows overlap and hold nothing up: they play over the scene that brought
    them.
  - **fall** (`fall.rs`, not an effect of the contract): a creature that a
    `lethal` strike took from the scene stands 50 ms, falls on its side by
    330 ms, and only then what it leaves lies there. With no body it fades by
    520 ms. A fall goes on over the next scene; a new level ends it.
    Blobs, jellies, puddings, fungi and water elementals run out into a
    puddle instead; ghosts, vortices, lights and the elementals of air and
    fire thin into the air where they stand. The class tells which (the
    look's `ch`), so a rule pack's own creatures go as their class does.

  Effects are worked out, not drawn by hand (`particles.rs`): blocks on a
  grid of 1/64 of a square, a texel of the walls, in the palette's own
  colours. Where a block is follows from its number and the time alone, so
  the same moment gives the same picture.

  All effects together are capped at 1.5 s, and the next key skips the
  rest.

### Sound

The engine names what the hero hears (`View::take_sounds`: key, gain, pan);
a host plays the files. The whole design:
`docs/superpowers/specs/2026-12-22-sound-design.md`.

- An effect sounds when its turn in the queue comes; what is skipped before
  that is not heard.
- A step sounds with feet on the ground, a door only in the hero's sight.
- A deaf hero hears nothing.
- What the hero hears and does not see (C's `Soundeffect`, sndprocs.h)
  is not in the scene. It would be contract 6.

### A game's words

A game that embeds the view gives it its message line and the lines of a
menu, a text or the list of keys (`sheet.rs`, `View::set_words`). The engine
draws them with its own font on its own pixels, so nothing over the picture
is of another grain. The game keeps the keys and the pages; `sheet_line`
says which line is under a tap.

### The hall of heroes

A game that embeds the view can begin in it (`hall.rs`, `View::set_hall`): a
stone hall with a portrait of each hero on its wall. The eye goes along the
wall on a spring, always square to it, so portraits are upright squares that
keep their place on the stone. The hero's gear hangs beside the portrait and
the pet waits on the floor. `hall_enter` takes the eye into the picture; the
game comes out of the dark when the hall closes. The game says who the
heroes are, in its own words; the hall is no part of the scene contract.
On a frame narrower than 8 to 5 (a phone held upright) the hall is a window on
the middle of a wider one: the portrait takes half of the width, and the
panel breaks its lines and takes the rows it needs (`hall_panel.rs`).

### States of the hero

- **Blind.** No square is seen, so the world comes from memory, with a dark
  vignette.
- **Engulfed.** Nothing of the map is drawn: only a pulsing inside, tinted
  by the engulfer's colour or drawn with its art.
- **Underwater.** A blue fog closes in after one square, and the picture
  wobbles.
- **Hallucinating.** The looks already come hallucinated. The palette's
  hues cycle.

### The HUD

The engine draws:

- the bars and numbers from `vitals`, in its ASCII font;
- a compass with the facing (since 2026-12-22 a round one, `docs/reports/compass.md`); in the bar since 2026-12-23, over the picture without it;
- a small map in a corner, drawn from the scene's known squares, with the
  hero as an arrow.

A page that draws its own map there turns the engine's off
(`View::set_map`).

The page draws `messages` and `status` over the canvas.

There are two layouts (`View::set_hud`). `Bar`, the default,
gives the bars and numbers the frame's bottom 32 units of 200, with the
hero's portrait, the `status` lines and the conditions, and draws the
picture above. `Overlay` puts the bars and numbers over the picture's
bottom corners; a frame under 96 rows uses it too.
A scene that says nothing of the hero (the example maps) has no bar.

### Test fixtures

`nethacked_view::sketch` reads a short text notation into a `Scene`: a map
legend, a theme, the hero, and lines for creatures, things and effects. It
is a test notation, not part of the contract. `fixtures/` holds the
following sketches:

- a lit room;
- a dark room and its corridor;
- a shop full of things;
- a temple with its priest;
- a stretch of the Mines;
- Gehennom with lava;
- Sokoban;
- the Plane of Water;
- an engulfing;
- a ray that bounces;
- an explosion.

### Tools

- `nethacked-view-snap <sketch|json> [--facing N] [--size 640x400]
  [--scale 2] --out a.png` renders a scene headless. It also writes the
  sketch's JSON for the page.
- The new crate `crates/nethacked-view-web` (wasm-bindgen) and the new
  page `web/view/` walk the fixtures in first person.
  - A walker inside the page moves the hero onto open ground; there is no
    game behind it.
  - The keys are W and S (forward and back), A and D (strafe), Q and E
    (turn), the arrows, and NetHack's own `hjklyubn`.

## Art

- **The manifest.** `assets/view/manifest.toml` maps a texture name or a
  look key to an image. Each entry carries:
  - its anchor;
  - its scale (1.0 is a square's height);
  - its float above the floor;
  - its mode: billboard, decal or block;
  - where it came from.
- **The looks table.** `assets/view/looks.toml` is generated from the
  game's data: each monster's size (permonst.h:70 `msize`) and whether it
  flies; each object's class and appearances. The engine reads it, so the
  engine itself needs no game data.
- **Loading.** Images are PNG. They are matched to the palette once, at
  load.
- **Sizes.**
  - Sprites are 64 × 64 (the owner's answer 2; smaller is always a
    downscale away). C's 16 × 16 tiles are too small to stand a square
    high.
  - A species C draws as both sexes gets two pictures (answer 5). From
    NetHackED's extraction of `monsters.h`: 383 species, of which 41 are
    neuter (`M2_NEUTER`), 50 of one sex (36 `M2_MALE`, 14 `M2_FEMALE`) and
    292 of both, so 292 female pictures come on top. (`glyphs/looks.toml`
    has 380 monster rows and 289 `both` because the three were-creatures
    each merge two species under one name.) Statues reuse them; a view
    with no female picture draws the male one.
  - Wall, floor and ceiling textures are 64 × 64.
- **The Gemini pipeline** (W4, run by the owner with their own key),
  new under `scripts/sprites/`:
  - **Prompts** come from the C data: name, class, size, colour, flags,
    and `dat/data.base` as a hint.
  - **Generation** reads the key from the environment and never logs it.
    The model's id is recorded with each image.
  - **Post-processing** keys out the background, trims, matches the
    palette and sets the anchor.
  - **Order.** A style sheet comes first: the owner approves about ten
    samples. A gallery page for review follows.
- **Rules for prompts and art.**
  - No prompt names Doom, Heretic, Hexen, id Software, Raven or a living
    artist.
  - No asset of theirs is used.
  - Designs come from NetHack's own words.
  - Every creature is drawn non-sexually.
  - C's tiles (`win/share/*.txt`) stay as the plain fallback set.
- **Counts.**
  - Monsters: 383. Their corpses and statues reuse them.
  - Object appearances: about 460.
  - Textures: about 45.
  - Furniture and traps: about 45.

## Cards

| Card | Lane | Model | What | Size |
|---|---|---|---|---|
| W1 | `view` | Sonnet | `nethacked-view` core: palette and colour maps, procedural textures for each theme, raycaster, floors and ceilings, doors, bars, billboards, light, `sketch`, fixtures, `nethacked-view-snap` | ~1,800 lines |
| W2 | `view` | Sonnet | `View`: facing, `Rel` to `Dir8`, tweens by track, effect queue, hero states, HUD (bars, digits, compass, small map) | ~800 lines |
| W3 | `view` | Sonnet | new: `nethacked-view-web` and `web/view/`: fixture walker, keys, HTML text over the canvas, `scripts/check-view-page.sh` (headless Chrome), a step in `check-all.sh` | ~600 lines |
| G1, M1 | this repository | Sonnet | the glyph catalogue (`glyphs/`: every look key, C's tiles as PNG) and example maps (`maps/`: C's special levels as scenes); card `docs/cards/G1-M1.md` | ~1,000 lines |
| W4 | this repository | any agent | the manifest with C's tiles first, PNG loading, the `tools/sprites/` pipeline and a twelve-image pilot; the full run after the owner approves the pilot; card `docs/cards/W4.md` | ~700 lines |
| W5 | this repository | any agent | the hero's hands in the first-person view, drawn by the engine; card `docs/cards/W5.md` | ~400 lines |
| W6 | this repository | any agent | the inventory modal, drawn by the engine in pixels; card `docs/cards/W6.md` | ~500 lines |
| T1 | NetHackED, after its v0.10.0 | Opus | translator: engine state to `Scene` (vision, `lastseentyp`, remembered glyphs, tracks, effects); an oracle record of C's glyphs for each square to check it | priced when planned |
| T2 | NetHackED, after T1 | Sonnet | play page: Map or First person; MCP `nethacked_render_view` (PNG for agents that see) | |

W1 to W3 run as one batch, in order, with a commit after each. A review
Workflow (find, then refute, on Opus) reads the branch's diff before the
merge.

## Exit

- `cargo test --workspace` passes, and so does this repository's CI.
- Each fixture renders at the eight facings, against golden hashes.
- The page walks the fixtures. A headless Chrome shot of it is not blank,
  and the console shows no errors.
- `nethacked-view` depends on no crate of the game. The test of call 1 in
  "The engine" holds this.
- A 640 × 400 frame renders in under 8 ms natively (release) and under
  16 ms in wasm.

## Done when

The exit holds and the review's confirmed findings are fixed. The page
is live on this repository's GitHub Pages, walking fixtures and example
maps. The game is not behind it until T1.

## Risks

- **The contract may miss what the translator needs.** Then `CONTRACT`
  goes to 2.
  - The contract changes here first, under a new tag.
  - NetHackED moves its pin to that tag in one pull request with the
    translator's change.
  - T1 lists the gaps first.
- **Darkness may look wrong in dark rooms.** Call 6 may not survive real
  scenes. It is one function in the raycaster.
- **Generated art drifts.** About 930 images in one style is the hard
  part of W4. The style sheet and the gallery are the guard, and C's tiles
  are the floor under it.
- **wasm may be too slow.** Floor casting is the cost. The engine can
  halve its resolution vertically.
- **Gliding may make people sick.** The tween times and the field of view
  are settings.

## The owner's answers (2026-12-20)

1. **The art: the owner's key, read from the environment.**
   - The generator reads the key from the environment at run time.
   - If `GEMINI_API_KEY` is unset, it falls back to the macOS Keychain
     item `gemini-api-key`, which holds the owner's key since 2026-12-20.
   - The model is chosen in W4 from Gemini's current documentation, and
     its id is recorded with each image.
2. **Sprites are 64 × 64.**
3. **The engine draws at 640 × 400.**
   - The exit's times are set for it.
   - The wasm fallback is to halve the floor casting's rows.
4. **A repository of its own** (the owner, 2026-12-20, after W3 and the
   review).
   - It holds the contract, the engine and the page, with their history.
   - It also holds the glyph catalogue (every look key, from NetHack's
     data, with C's tiles as the fallback art) and example maps.
   - NetHackED keeps the translator (T1) and pins this repository's
     contract by a tag.
5. **Two pictures where C has two:** the contract's `Look.female`.
6. **Hands and inventory are contract 2; rings and the lantern's light
   wait** (the owner, 2026-12-21). The hero's main and off hand and the
   gloves are in the scene; rings (`uleft`, `uright`) and the light a
   lantern throws come later.
7. **The modals are the engine's pixels, not HTML** (the owner,
   2026-12-21). The view draws its inventory and other modals in the
   640 × 400 buffer, in the palette, with its own font: the view also
   runs outside a browser (a CLI, its own window), and they must show
   there all the same.

## Left to the builder

- The palette itself, and the shape of the colour maps.
- The procedural textures.
- The sketch notation.
- The exact glide and effect timings within the figures above.
- The layout of the HUD.
