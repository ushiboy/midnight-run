---
name: save-version
description: How to change what the save holds without losing the players' ghosts - raising SAVE_VERSION, writing the migration from the version before, and adding a sample save. Use when adding, removing, renaming, or changing the meaning of a field of SaveData or anything under it in wasm/src/save.rs, when changing how figures are packed in wasm/src/figure.rs, or when changing AnimId::ALL or the variants of Mode in any way.
---

# /save-version

Players keep their saves (the ghosts of their best runs) across updates. A save says the version it was written by, and `SaveData::from_json` brings an older one up to `SAVE_VERSION` through `MIGRATIONS` before reading it. The page keeps the save as it is; only the Rust core reads it.

## When the version goes up

Any change to what the JSON of a save means:

- A field of `SaveData` or `SavedGhost` added, removed, renamed, or given a new meaning or unit
- The packing of a figure (`figure::pack` / `figure::unpack`) changed
- `AnimId::ALL` changed in any way, adding at the end included (a figure keeps the animation as its index there, and an older build cannot read an index it does not have). `saved_ghosts_name_the_animations_they_were_saved_with` in `wasm/src/figure.rs` fails; after the migration, update its `SAVED_ANIM_ORDER`
- A `Mode` variant added, removed or renamed (a ghost keeps its mode by name). `saved_ghosts_name_the_modes_they_were_saved_with` in `wasm/src/save.rs` fails, or does not build; after the migration, update its names

A version that is not raised for these is worse than a lost ghost: an older build cached by the service worker would find ghosts it cannot read. With the version raised it sees a newer save and leaves it alone.

Not for changes that leave the JSON meaning the same. A changed course layout needs no new version: `World::fingerprint` already drops ghosts run on another layout.

## Steps

1. **Red.** Copy the newest sample, `wasm/src/save_samples/vN.json`, to `vN+1.json` and change it to the new shape. Add it to `SAMPLES` in the tests of `wasm/src/save.rs`. Add a test that loads the old sample and checks what the migration should make of it. Run `pnpm test:rust` and see it fail.
2. **Raise `SAVE_VERSION`** by one and change `SaveData` and the types under it.
3. **Add the migration** as the last entry of `MIGRATIONS`: a `fn(&mut serde_json::Value)` that turns a version N save into a version N+1 one. It works on the JSON, not on the types, since the types are already the new version. The build fails with "one migration for each version before the current one" until the count matches.
4. **Green.** `pnpm test:rust`: every sample loads as the current version, and the migration test passes.

## Don't

- Change or delete an old sample or an old migration. They are how saves from players who haven't played since still load
- Read the save in TypeScript. The page only stores and hands over the string (`src/components/GameScreen.tsx`, `src/game/storage.ts`)
- Lower `SAVE_VERSION`, or reuse a number. A save from a newer build is left untouched rather than read wrongly or written over
