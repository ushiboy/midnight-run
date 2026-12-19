# Design: ghost of your best run

Status: implemented. Base: `main` at `b3d72a1`.

## 1. Goal

Let the player feel themselves getting better. For each stage and mode, the run that set the best time is kept, and on the next attempt it plays back as a ghost the player chases.

### Requirements

- R1. A ghost is kept per stage × mode (up to 4 × 3 = 12). EASY / NORMAL / HARD allow different routes (high drops), so they are not mixed
- R2. The ghost is the run that cleared the stage in the best time for that stage and mode
- R3. The ghost starts moving at GO, on the same frame count as TIME, and again on every restart after going down
- R4. The ghost survives reloads and app updates (kept in `localStorage`)
- R5. A ghost recorded on a different layout of the stage is not shown. A change of physics alone keeps it (it may then show a time that can no longer be reached; accepted)
- R6. The ghost is shown during the countdown and the run (`Phase::Countdown`, `Phase::Running`) whenever there is one. Not on the title, STAGE CLEAR, GAME OVER or ALL CLEAR (there `time` stops while the runner keeps idling)
- R7. After its last frame (it reached the goal) the ghost is no longer drawn
- R8. The look is the blue-tinted half blend chosen from candidates (§6)

### Out of scope

- Showing the best time, the difference to it, or NEW RECORD (next change)
- The on/off switch (later change)
- Sharing or exporting ghosts

## 2. What is recorded: the pose, not the input

`Player::update(&world, &input)` is pure, so recording the joypad word and re-simulating would give the smallest data. But the numbers in `wasm/src/player.rs` are tuned often; an input ghost would drift with every tuning, and a second `Player` would need its side effects (sounds, moves, FLOW) silenced. Recording the pose keeps showing what the player actually did.

- `Figure { anim: AnimId, frame: u8, x: i16, y: i16, flip: bool }` in `wasm/src/figure.rs`: the pose as the runner's sprite is drawn from it. The choice once inlined in `Game::render` (`pick_frame` → anchor at grip or feet → `flip`) is `Figure::of(&Player)`, used both to draw the runner and to record the ghost; `pick_frame` lives there too. (Not `Pose`: `anim::pose::Pose` is the skeleton the sprite sheet is drawn from)
- Recorded in `Game::step`, not in `render` (`render` runs once per animation frame after up to 4 steps)
- Indexing: `figures[0]` is the figure at GO, `figures[t]` the figure when `time == t`. A step that does not advance `time` (the step the runner goes down on) does not push. So a cleared run has `figures.len() == clear time + 1`, and there is no separate time field
- The recording starts over at GO (the end of every countdown: a new stage, or the restart after going down), where `figures[0]` is taken
- On STAGE CLEAR, if the time beats the kept ghost of this stage and mode (or there is none), the recording replaces it and the save is handed to the page

## 3. Saving

The versioned save of the lemoned boilerplate (`wasm/src/save.rs`, `save_samples/`, the `save-version` skill) is brought over. Its frequent-save machinery is not.

- `SaveData { version, ghosts: Vec<SavedGhost> }`, `SavedGhost { key: GhostKey, figures }` with `GhostKey { stage, mode, course }` flattened into the ghost's JSON. `figures` is the packed figures (7 bytes each) in base64. `GhostKey` is the one way a ghost is named: the game holds the key of the stage it is on (set in `enter_stage`, so the fingerprint is taken once per stage), looks the ghost up with it each frame and records the run under it
- `GameHandle::new(save: Option<String>)`; `GameHandle::take_save() -> Option<String>` gives the JSON once after a ghost is replaced
- Storage keys go in one table in `src/game/storage.ts` (`STORAGE_KEYS`): the new `midnight-run.save`, and `midnight-run.muted` moved there from `sound.ts` (same key, so players keep their setting)
- The page reads `midnight-run.save` when it creates the core and, when `take_save` gives something, writes it with `writeStored` right away (once per new best, on the STAGE CLEAR screen). No `saveWriter`, no `flushSave`, no erase: the data changes only at STAGE CLEAR
- `SaveData::from_json` gives `None`, and the save is never written over, when a newer build wrote it or when a save of this version or older holds ghosts this build cannot read (an unknown `AnimId` index or `Mode`, broken base64). Only text that is not a save at all (not JSON, no version of 1 or more) reads as an empty save
- **Newer save, older build**: a cached older build (service worker) that cannot read a save with content does not write at all for that session, so it cannot replace 12 ghosts with 1
- Any change to `AnimId::ALL` or to the names of `Mode`, adding at the end included, raises `SAVE_VERSION`: tests in `figure.rs` and `save.rs` pin both as the saves were written, so the change fails until the version is raised (the skill says how). Without the raise an older build would read such a save as one it cannot read; with it, as a newer save. Either way it plays without ghosts and writes nothing
- A save of this version that is damaged also stops writes for good (accepted: `localStorage` writes whole strings, so this needs a hand-edited save)
- New wasm dependencies: `serde`, `serde_json`, `base64`. The release wasm grew from 308,003 to 399,563 bytes (+91 KB, about 30%), almost all `serde_json`
- Size: 7 bytes × 60 frames/s ≈ 25 KB/min raw, ≈ 34 KB in base64, ≈ 68 KB of `localStorage` (UTF-16). 12 ghosts of a few minutes fit
- A test checks every stage's `World.width` fits in `i16`

### Course fingerprint (R5)

FNV-1a over the laid-out `World` (`width`, `height`, `solids`, `pipes`, `start_feet`, `goal_x`, as f32 bits), not the stage text: section files change the layout too, and comments in a stage file do not. Not `DefaultHasher` (not stable across Rust versions). Tests: moving a block or a pipe by 1px changes it, and the fingerprint of one fixed layout is pinned to a number computed apart from the code, so a change to the hash itself (which would hide every kept ghost) fails. Ghosts are looked up by stage as well, so stages need not differ.

## 4. Playback

- The ghost of the current stage and mode is looked up by `time` (`figures[time]`); nothing is simulated. Pause and countdown follow by themselves, and while the runner is down `time` keeps going, so the ghost keeps running
- Drawn behind the runner, before the runner's sprite, with no sound, aura or speed lines
- Whether it is drawn is one decision on `Phase` (R6)

## 5. Tests (TDD, one behaviour each)

1. `save.rs`: a save reads back as written; the version 1 sample reads as exactly the ghosts written in it (every mode, the last `AnimId`, `flip`, negative coordinates); a newer version, or ghosts this build cannot read, give `None`; not-a-save reads as empty; the names of `Mode` are pinned
2. A clear with no ghost yet hands over a save; a faster clear replaces the ghost; an equal or slower one hands over nothing
3. Ghosts of different stages and of different modes are kept apart, and looked up by stage, mode and course
4. Played back with the same inputs, the ghost's figure equals the runner's recorded figure on every frame (the strongest check of the indexing)
5. Recording happens with `step` alone (no `render`)
6. Going down and restarting starts a new recording
7. A ghost whose fingerprint differs from the stage is not shown; figures with an unknown `AnimId` do not unpack; `AnimId::ALL` is pinned
8. An older build that cannot read the save hands over nothing
9. No ghost on the title, STAGE CLEAR or GAME OVER
10. Course: fingerprint changes on a 1px move and is pinned for one layout; widths fit `i16`
11. Page (`GameScreen.test.tsx`, core mocked): the stored save goes to the core; the save the core hands over is written, and nothing on other steps

## 6. Look

Chosen from candidate images rendered with a throwaway example: **half blend, blue tint**. Each ghost pixel is the runner's own colour mixed halfway toward a blue (`to_snes15(110, 140, 220)`), then blended halfway with what is behind it (like SNES colour math). It stays visible against the dark buildings and against the runner's FLOW speed lines, and does not read as the runner.

## 7. Docs

`docs/screens.md` (the ghost, next to TIME), the save kept by the browser (as `docs/sound.md` says for mute), `docs/README.md`.

## 8. Decisions taken (2026-12-19)

| Question | Decision |
|---|---|
| Screens with the ghost | Countdown and run only (R6) |
| Older build and newer save | Plays without ghosts and saves nothing that session |
| When a ghost is dropped | Layout changes (any 1px); physics changes keep it |
| Encoding of figures | base64 with the `base64` crate |
| Ghost at its goal | Disappears |
| `muted` key | Moved into `STORAGE_KEYS` in this change |
| Look | Half blend, blue tint (candidate F) |
