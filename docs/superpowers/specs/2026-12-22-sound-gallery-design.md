# The sound gallery: hear and change every sound

**Why.** The 25 sounds were set by numbers. To judge and mend them by ear a
person needs them side by side, as `gallery.html` shows the art.

**What.** `web/view/sounds.html`: a card per recipe of `assets/sounds.toml`
with its wave, length and the three variants the game plays. `Edit` opens
pfxr's 22 parameters and `peak`; a change is heard when the control is let go.
`Was` plays the shipped file, `Mutate` a near sound, `Undo`, `Reset`; a pfxr
link can be pasted, and the sound opened there. Changes stay in the browser as
drafts. `Export` downloads `sounds.toml` with only the changed lines changed.

**Constraints.** What is heard is byte for byte what the tool bakes: one crate,
`tools/sounds`, is both the tool and a wasm module (`web/view/pkg-sounds`, not
committed). The view and `embed.js` never load it. No change to the contract,
the engine, the goldens or the WAVs.

**Approaches.** (1) Chosen: static page, own wasm, export. Works on Pages and a
phone; the file is put in place by hand. (2) A viewer with links to pfxr:
simpler, but without our variants, peak and noise cut. (3) A local server that
writes the repository: no hand step, but not on Pages.

**My calls.** The tool refuses, and the page marks, a sound that
`tests/sound_files.rs` would refuse (too long, next to silent). CI and Pages
build the synthesizer from the public `fxed`, at the pinned commit.
