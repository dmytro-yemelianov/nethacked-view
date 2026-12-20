# RV: review fixes for W1 to W3

> Written in NetHackED, before the move. Its commit hashes are NetHackED's; `HANDOVER.md` maps them to this repository's. Paths under `.reports/` are now `docs/reports/`.

Commits (on feat/view, base 19c58bcd):
- 611c33ea contract: wire form pinned, Dir8 names, trig module, stronger checks (R1-R7, R9 part)
- f045a48f engine and view fixes; goldens moved (R8-R22, libm use)
- 36cd62b0 contract: the wire test moved to tests/wire.rs (500-line rule)
- 779b4245 page: deploy, self-test over the real module, fixtures in sync (R23-R31), spec edits

Findings (test that proves each):
- R1 fixed: wire.rs `the_wire_form_is_fixed` (byte compare with tests/wire.json, read back, every field and variant).
- R2 fixed: Dir8 renamed w nw n ne e se s sw, pinned in wire.json and the same test.
- R3 fixed: contract.rs `sight_blockers_are_cs` (all 16 grounds, both door and bridge states, exhaustive match).
- R4 fixed: `directions_are_cs` (all 8 deltas and keys by name, angles of all 8).
- R5 fixed: `scenes_follow_one_another` (equal seq, falling turn, equal turn).
- R6 fixed: eight new tests (check_reads_every_look_in_a_scene, a_fallback_symbol_is_not_a_control_character, the_hero_and_the_creatures_are_on_the_map, an_engraving_needs_known_ground, a_detected_creature_has_a_look_and_no_more, the_cells_fill_the_level_exactly, there_is_one_steed_and_it_is_seen).
- R7 fixed: `a_huge_turn_does_not_overflow`.
- R8 fixed: review.rs `things_detected_on_unknown_ground_are_drawn`, `a_creature_seen_inside_a_wall_is_drawn`.
- R9 fixed: nethacked_scene::trig (sin cos tan atan2 powf by range reduction and series), Dir8::angle a table; properties.rs `no_drawing_code_calls_libm`; trig unit test against libm; goldens also pass on wasm32-wasip1 under wasmtime.
- R10 fixed: review.rs `a_remembered_square_is_darker_than_the_same_square_seen_at_every_distance` (1 to 20, lit and dark).
- R11 fixed: review.rs `render_does_not_panic_on_short_cells`.
- R12 fixed: properties.rs `the_view_depends_on_no_crate_of_the_game` (cargo metadata, three crates, any kind).
- R13 fixed: review.rs `unknown_ground_is_an_opaque_black_block` (0xAA canvas, creature beyond).
- R14 fixed: review.rs `the_pieces_of_a_picture_are_each_drawn` (bars, gas, warning), `effects_are_drawn_while_they_play`.
- R15 fixed: hud.rs unit test `the_arrow_points_the_way_the_hero_faces` (8 facings, 3 sizes); the arrow is now a head and shaft.
- R16 fixed: view.rs `a_held_key_keeps_the_eye_on_the_hero_s_way` (lit_room and mines, 33/40/60 ms: never in a wall, lag under 4 squares). The eye now walks queued steps, faster the more wait.
- R17 fixed: `a_scene_where_the_hero_stays_keeps_the_glides_running` (hero, kitten).
- R18 fixed: `a_long_effect_list_still_takes_at_most_a_second_and_a_half` (100 to 6000 effects).
- R19 fixed: `a_huge_tick_neither_panics_nor_rewinds` (saturating adds).
- R20 fixed: `a_canvas_too_small_is_left_alone`.
- R21 fixed: `the_hud_draws_bars_a_compass_and_a_map` now checks the minimap area and the arrow, and that a turn changes it.
- R22 fixed: review.rs `an_underwater_fog_hides_a_far_statue`.
- R23 fixed: build-web.sh builds web/view/pkg (pages.yml runs it, plus a `test -s` step); build-cf.sh ships /view/ (the Cloudflare build is in this repo: scripts/build-cf.sh, deployed by hand with wrangler, no workflow). Not exercised here: the CI jobs themselves.
- R24 fixed: view.js `frameMs` (first frame sets the clock, no negative, fraction carried); the self-test checks it and that the first fixture's ray still plays after frame 1.
- R25 fixed: the picker blurs on change and a key from it goes to the walker; self-test checks per fixture.
- R26 fixed: the self-test runs init, fetch, the rAF loop, dispatched KeyboardEvents and the picker; check mutated by hand (picker focus, key code, negative delta: each fails it).
- R27 fixed: black-frame check reads the canvas with getImageData (RGB, 10% lit).
- R28 fixed: W S A D Q E by `code`; self-test sends key 'ц' with code KeyW.
- R29 fixed: --list shows "56: view page"; header order; scripts/tests/test_check_page.py checks it.
- R30 fixed: /.reports/ in .gitignore.
- R31 fixed: crates/nethacked-view/tests/page_fixtures.rs (each sketch vs its committed JSON, index.json, no strays).
- Orchestrator calls: wire form (1, 2), warnings through walls in engine and spec (3), memory (4), deploy (5), self-test (6), fixtures (7), .reports (8) all done; spec sentences updated.

The self-test now drives Chrome over the DevTools protocol (scripts/view-page-drive.mjs, real time, needs node) instead of --dump-dom, because the page's own async loop needs a real clock; check-view-page.sh skips (77) without node.

Frame times, 640x400, lit_room / shop:
- native release (example bench): 1.11 / 1.36 ms
- wasm in headless Chrome (page tick + render): 1.53 / 1.55 ms (earlier runs 1.19 / 1.27)

Goldens that moved (tests/goldens.txt, 16 lines):
- facing 0 (W) of bouncing_ray, dark_room, explosion, gehennom, lit_room, mines, plane_of_water, shop, sokoban, temple: the libm `atan2` gave other bits on macOS than on wasm; the basis now comes from trig and a table.
- dark_room facings 1 3 4 5 6 7: memory is capped under dark sight, and dark sight has a floor of 4 (was 2).
Not run: check-all.sh (the orchestrator does), the CI workflows.
