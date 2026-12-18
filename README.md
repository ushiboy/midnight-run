# Midnight Run

A side-scrolling action game about free-running through a city at night. Keep running without losing speed: vault low steps, roll out of drops, climb walls, swing across pipes, and kick up shafts. The game logic and rendering are written in Rust and compiled to WebAssembly, drawn at 256×224 within the limits of a 16-bit console. The page is built with Vite, React and TypeScript.

![A hooded runner on a rooftop at night, with lit skyscrapers behind and a gap to the next roof ahead](public/og-image.png)

**[Demo Site](https://ushiboy.github.io/midnight-run/)** (it can also be installed as a PWA and played offline).

> [!NOTE]
> This game is under development. Everything about it is a beta: the rules, the course and the numbers may change without notice.

The game's concept, controls and full specification live in [docs/](docs/README.md). This file covers only what you need to develop it.

The page UI specification, including sharing, is in [docs/page.md](docs/page.md).

## Requirements

- [mise](https://mise.jdx.dev/) and [rustup](https://rustup.rs/)

Tool versions are pinned: Node, pnpm and wasm-pack in `mise.toml`, and Rust (with the `wasm32-unknown-unknown` target, clippy and rustfmt) in `rust-toolchain.toml`.

```bash
mise install         # installs Node, pnpm and wasm-pack (rustup installs Rust the first time cargo runs in this directory)
```

To upgrade a tool, edit those files.

## Commands

```bash
pnpm install
pnpm dev             # build the wasm (debug) and start Vite
pnpm build           # build the wasm (release), type-check, and make the production build
pnpm preview         # serve the production build
pnpm test            # Rust and TypeScript tests (pnpm test:rust / pnpm test:web for just one)
pnpm fmt             # format Rust (rustfmt) and TypeScript (Biome); pnpm fmt:check only checks
pnpm lint            # clippy, Biome's linter, tsc -b
```

## Tests

- The Rust tests run natively (no browser needed). Unit tests sit in a `#[cfg(test)] mod tests` at the end of each file; scenario tests that drive a `Game` from outside are in `wasm/src/game.rs`. The course tests have a bot run the whole stage to the goal and check that every pit, pipe and shaft can be cleared (see [docs/course.md](docs/course.md)).
- TypeScript tests sit next to the file they test as `*.test.ts(x)` (Vitest + Testing Library, jsdom) and run without building the wasm. Components that use the wasm replace `src/game/wasmCore` with `vi.mock`.
- Tests also check that the images in `wasm/assets/` match what the code draws (see [Game images](#game-images-pnpm-art)).

## Checking in the browser

- **Debugging**: add `?debug=true` to the URL (e.g. `http://localhost:5173/?debug=true`) to show, under the screen on PC, the state, speed, fall height, last fall and breakfall.
- **Touch layout**: devices with `pointer: coarse` get the virtual gamepad. To open the dev server from a phone on the same LAN, start it with `pnpm dev --host`.
- **Sharing**: browser sharing and clipboard access require a secure context; check on the deployed HTTPS site or through an HTTPS tunnel. On plain LAN HTTP, the URL and QR remain available.
- **Link previews**: `index.html` carries the Open Graph tags (title, description, `og-image.png`). They need absolute URLs, so `scripts/siteUrl.ts` (a Vite plugin) writes `SITE_URL` in place of `__SITE_URL__`; the deploy workflow sets it. To check a build locally: `SITE_URL=https://example.com/midnight-run BASE_PATH=/midnight-run/ pnpm build`, then read `dist/index.html`. `public/og-image.png` (1200×630) is the `pnpm snapshot --scale 1` screen cropped to 240×126 from (0, 98) and scaled up ×5.
- **PWA**: the dev server (`pnpm dev`) doesn't register the service worker, so check installing and offline play with `pnpm build` followed by `pnpm preview`. The manifest is `public/manifest.webmanifest`. The page's own install banner (`src/components/InstallBanner.tsx`, `src/game/install.ts`) shows when the browser sends `beforeinstallprompt`, which Chrome does only for an installable page (so not on the dev server), or with the steps on iOS. The service worker comes from `scripts/service-worker.js`: during `vite build`, `scripts/pwa.ts` (a Vite plugin) writes in the list of the page's and build's files to make `dist/sw.js`.

## Development tools

The tools are in `wasm/examples/` and are built with the `tools` profile.

```bash
pnpm snapshot     # write one screen of the course to wasm/target/snapshot.png (options below)
pnpm coursemap    # write a scaled-down picture of the whole course to wasm/target/coursemap.png
pnpm motion vault # replay a movement on a small stage and write it frame by frame to wasm/target/motion/
pnpm charsheet    # lay out every animation frame in wasm/target/charsheet.png (--scale N, filter by animation name)
pnpm art          # write the game's images (wasm/assets/) from code
pnpm sfx          # write every sound effect to wasm/target/sfx/*.wav (step-run.wav is a run of running footsteps)
pnpm icons        # redraw the app icons (the PNGs in public/ and favicon.ico)
```

### Snapshot (`pnpm snapshot`)

Draws one screen of the course. Options: `--at X Y` to stand the player there, `--swing PIPE ANGLE` to hang them on a pipe, `--hud FRAMES DISTANCE_M LIVES` to set the display, `--over` for GAME OVER, `--count N` for the pre-start countdown, `--go` for the GO! display, `--clear` for STAGE CLEAR, `--title` for the title, `--mode easy|normal|hard` for the mode, `--pause` for pause, `--scale N`.

### Course map (`pnpm coursemap`)

Draws the whole course in one picture, each section with its number and name, a tick every 50m, green for the start and yellow for the goal. Lets you point at places like "the 2nd pipe in 14 PIPES". How to write the stage is in [docs/course.md](docs/course.md#writing-the-stage).

### Motion (`pnpm motion`)

A tool for looking at a movement frame by frame and sorting out ideas before tuning how it looks. It replays button input on a small stage and draws the frames by choosing pictures the same way the game does.

```bash
pnpm motion --list                   # list scenes (vault, climb, fastclimb, pop, roll, perfect, swing, wallkick, etc.) and animation names
pnpm motion vault                    # every frame of the vault
pnpm motion vault climb --every 2    # several scenes, every 2nd frame
pnpm motion roll --from 20 --to 40   # only some frames
pnpm motion --anim climb             # the animation's own frames (narrow with --frames 2-5)
pnpm motion swing --fx --gif         # also draw the aura and top-speed lines, and write a GIF (--slow 4 for 4x slower)
```

What it writes (`wasm/target/motion/`):

- `<scene>.png` a frame list. Under each frame: its number (game frames from the start of the scene), and the animation showing at that moment with its frame number. Every frame is cut from the same place on the stage, so you can also see the body move. It has a bright line through the feet (for hanging, the corner of the edge) and faint ticks every 8px from there (remove with `--no-grid`). Lets you point at things like "the elbow in frame 12, about 32px above the feet"
- `<scene>-strobe.png` an overlay. Poses every few frames stacked in one image, older ones darker, with numbers above the heads. Shows the path and how tightly the poses are spaced
- `<scene>.gif` (`--gif`) plays at game speed
- the terminal gets a list of each frame's state, animation, position, speed, and last landing

Also `--scale N` (zoom, default 2) and `--cols N` (columns in the list).

### Game images (`pnpm art`)

The source of the art is code; what goes into the game are the images in `wasm/assets/`.

1. When you change the code that draws the art (the player's key poses, platforms and pipes, the city backdrop), write the images out again with `pnpm art`
2. Check how it looks with the written images (`pnpm motion`, `pnpm charsheet`, and `pnpm snapshot` also draw with these images)
3. At build time `wasm/build.rs` reads the images and embeds them in the wasm

| File | Contents | Source code |
|---|---|---|
| `runner.png`, `runner.json` | The player's sprite sheet. A 16-color palette image (color index 0 is transparent), one animation per row in 96×96 cells. Colors are stored as indices; the actual colors come from the palette in code (`render::PLAYER_PAL`). The JSON has each row's animation name, frame count, and anchor (the feet; for hanging, climbing, and pipes, the corner of the edge). Keep the rows in the same order as the game's animations | key poses in `anim/` |
| `tiles.png`, `tiles.json` | The tileset for platforms and pipes. Platforms are concrete-panel rooftops, 9-sliced from 32×32 (corners and sides as they are, the middle repeated; 8px from the edge). A pipe is two parts, front and back, each placed by its anchor (the center of the mouth). The top row of the back part is stretched up to the top of the screen (a pipe coming down from above). The danger-edge markers are overlaid by code | `block_tile` and `pipe_shape` in `render.rs` |
| `sky.png`, `far.png`, `near.png`, `backdrop.json` | The backdrop. The sky and moon (fixed to the screen), and the far and near buildings (color index 0 is transparent). The JSON has each layer's scroll speed and position on screen, the blinking red lights, and the stars' positions, sizes, and twinkle | `Backdrop::bake` in `backdrop.rs` |

- The tileset and backdrop are palette images, and the palette colors are the screen colors as they are
- Tests check that the images match what the code draws (`the_sprite_sheet_is_what_the_poses_draw`, `the_tileset_draws_blocks_and_pipes_as_the_code_does`, `the_backdrop_images_are_what_the_code_makes`). They fail if you change the code and forget to write the images out

## Development rules

Code and specification (docs) are updated in the same change. How to write tests, keep changes small, and the rules for comments and commits are in [AGENTS.md](AGENTS.md).

## License

[MIT](LICENSE)
