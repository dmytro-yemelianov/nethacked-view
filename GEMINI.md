# Agent instructions

Read `HANDOVER.md` first, then the card you were given in `docs/cards/`.
`HANDOVER.md` says why each rule below exists.

## Hard rules

1. **The engine reads only the contract.**
   - The engine reads a `nethacked-scene` scene, never NetHack's glyphs,
     characters or screen cells.
   - A change to the contract raises `CONTRACT` and gets a new tag
     `scene-v<N>`.
2. **Pixels are deterministic.** Anything that draws uses no `rand`, no
   clock, no libm and no `HashMap` order.
3. **Facts come from NetHack's C source,** through `../NetRust/data/` or
   `../NetRust/NetHack-5.0.0/`, never from memory.
   - Everything under `../NetRust` is read-only.
4. **The Gemini key** comes from `GEMINI_API_KEY`, else the Keychain item
   `gemini-api-key`.
   - Never print it, log it, commit it, or put it in a URL or a process's
     arguments. Send it only as the `x-goog-api-key` header.
5. **Spending.** No image run bigger than the twelve-image pilot without
   the owner's word.
6. **Browsers are headless only.** Never open a visible window. Stop
   processes by PID, never by name.
7. **Before each commit,** run CI's checks: `scripts/check-size.sh`,
   `cargo fmt --all --check`,
   `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, and `scripts/check-view-page.sh`.
   - Never weaken a test to pass it.
8. **Size and safety.** Files are at most 500 lines and functions at most
   60. No `unsafe`.
9. **One card, one branch, one pull request into `main`.** The owner
   decides who merges.
