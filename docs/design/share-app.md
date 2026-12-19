# Design: share the game from inside the app

Status: decided, ready to implement (design only, nothing implemented yet). Base: `main` at `0228064`.

## 1. Requirements and goal

### What we want

A player who has Midnight Run on their phone (in the browser or installed as a PWA) can pass it on to someone else from inside the app, without first hunting for its URL.

### Why it is hard today

- The manifest uses `"display": "fullscreen"` (`public/manifest.webmanifest`). Once installed there is no address bar and no browser menu, so on Android the installed app gives no way to see or copy its own URL. On iOS (where `fullscreen` falls back to `standalone`) it is the same: no Safari UI, no Share button
- The page has no share, copy, or "where is this" element anywhere

### Requirements

- R1. From the app, open the OS share sheet with the game's URL (LINE, Messages, mail, AirDrop, Nearby Share, "Copy" … are all provided by the OS)
- R2. Where the browser has no share sheet, copy the URL to the clipboard instead and say so
- R3. The URL shared is the game's top page (the PWA's `start_url`), never the current page's query (`?debug=true`), and has no tracking parameter
- R4. Show a QR code of the URL, so a friend standing next to you can scan it with their camera
- R5. Works offline in the installed app
- R6. The message tells the receiver how to install it when the link opens in an app's built-in browser (LINE, X, Instagram …), where installing is impossible
- R7. Shown only in the touch layout (phones and tablets). Not shown in the desktop layout
- R8. Text in Japanese and English like the rest of the page
- R9. The page UI's spec, sharing included, is written in a new `docs/page.md`

### Out of scope

- Sharing a result (time, stage, FLOW) or a screenshot. That needs new data across the wasm boundary and is a separate feature
- Receiving shares (`share_target` in the manifest)
- Detecting in-app browsers on the receiving side and showing "open in browser" steps (`install.ts`). R6 is handled by wording only
- Analytics or referral tracking

### Decisions taken (2026-12-18)

| Question | Decision |
|---|---|
| QR code | Yes, with a library, after checking its safety (§3.5) |
| Placement | Inside the help dialog |
| Wording | Include the in-app browser countermeasure |
| Spec location | New `docs/page.md` |
| Desktop | Not shown |
| Tracking parameter | None |

## 2. Current implementation

| Area | Where | Relevance |
|---|---|---|
| Page shell | `src/App.tsx` | `isTouch` (`matchMedia('(pointer: coarse)')`, module constant) picks one of two layouts: `touch-layout` (virtual pad, `?` and ♪ buttons) or `desk` (toolbar with Help and Sound). Dialogs come from one `dialogs` fragment used by both |
| Help dialog | `src/components/ControlsHelp.tsx` | Modal shown at startup (unless skipped by cookie) and from `?` / Help. Already carries the install button or iOS steps, so it is the page's one place for things about the app itself. Takes `showKeys?: boolean`, which `App` sets to `!isTouch` |
| Install | `src/game/install.ts`, `src/components/InstallBanner.tsx` | `useInstall()` turns browser capabilities into an `InstallWay` (`'prompt' \| 'ios' \| null`). `needsIOSSteps(nav = navigator)` takes the navigator as an argument: the pattern to copy for testable feature detection |
| Site URL | `scripts/siteUrl.ts`, `index.html` | At build time `__SITE_URL__` becomes `SITE_URL` (the Pages URL, set by `.github/workflows/deploy.yml`) or, without it, the base path. `<meta property="og:url">` therefore already holds the top-page address: absolute in production, `/` (or `BASE_PATH`) on the dev server |
| Link previews | `index.html` | Open Graph / Twitter card tags and `public/og-image.png` exist, so a shared link already unfurls with title, description and image. Nothing to add |
| Receiving side | `InstallBanner`, `ControlsHelp` | Someone who opens the link in a real browser already gets the install banner / iOS steps |
| Offline | `scripts/pwa.ts`, `scripts/service-worker.js` | Every file in the Vite bundle and in `public/` is precached, so a bundled library works offline with no change |
| i18n | `src/i18n/messages/{ja,en}.ts` | `en` is typed as `typeof ja`; on-screen text goes in both |
| Dependencies | `package.json` | Runtime: `react`, `react-dom`, `use-intl` only. Ranges use `^` |
| Tests | `src/i18n/locale.test.ts` | Vitest + jsdom; `@testing-library/react` is installed but there is no component test yet. jsdom has neither `navigator.share` nor `navigator.clipboard` |
| Spec docs | `docs/` | Describe the game (wasm side) only. The page UI (help dialog, install banner, sound toggle, touch layout) is described only in `README.md`, from a developer's angle |

## 3. Design

### 3.1 Methods considered

| Method | Verdict |
|---|---|
| **Web Share API** `navigator.share({ title, text, url })` | **Primary.** One call gives every app the OS knows, with no per-service code. Available in Safari iOS/iPadOS, Chrome and Samsung Internet on Android, Firefox Android, also inside installed PWAs |
| **Clipboard** `navigator.clipboard.writeText(url)` | **Fallback** when there is no share sheet or it fails for a reason other than the user cancelling |
| **Visible URL text** | **Last resort**, no logic: the URL is shown as selectable text |
| **QR code** (library) | **Adopted.** For recommending face to face |
| Per-service links (LINE / X intents, `mailto:`, `sms:`) | Rejected. The share sheet covers them |
| Share from the game screen (wasm title menu) | Rejected. `navigator.share` and clipboard writes need *transient user activation*, which Gamepad API presses don't give. Browser concerns also belong in TypeScript |
| `share_target` in the manifest | Rejected: it is for receiving shares |

Support facts are from MDN / caniuse as known at design time. Since only the touch layout shows the section, the browsers that matter are mobile ones, where Web Share is nearly universal; the clipboard path stays for the rest. The design is capability-based, so support changes need no code change.

### 3.2 Shape

Follow `install.ts`: a module that turns browser capabilities into values, and a component that renders them.

```
src/game/share.ts             URL, capability, action, QR geometry (no React)
src/components/ShareApp.tsx   the section shown inside ControlsHelp
```

#### `src/game/share.ts`

```ts
export type ShareWay = 'sheet' | 'copy';
export type ShareOutcome = 'shared' | 'copied' | 'cancelled' | 'failed';

export interface ShareTarget {
  title: string;
  text: string;
  url: string;
}

/** The game's top page: og:url resolved against the page's address, so it is the deployed address in production and the dev server's own in development, without query or hash. */
export function appUrl(doc: Document = document): string

/** How this browser can pass the URL on, or null when it can do neither (then only the URL text is shown). */
export function shareWay(nav: Navigator = navigator): ShareWay | null

/** Opens the OS share sheet, or copies the URL where there is none or the sheet fails. Must be called directly from a user gesture. */
export async function shareApp(target: ShareTarget, nav: Navigator = navigator): Promise<ShareOutcome>

/** SVG path data drawing the dark modules of a QR matrix, one unit per module. */
export function qrPath(modules: boolean[][]): string
```

`appUrl`: read `meta[property="og:url"]` and return `new URL(content, doc.baseURI).href`. The site's address is decided in one place already (`SITE_URL` via `siteUrl.ts`); this reuses it (AGENTS.md "one place per decision"). `index.html` always has the meta, so no fallback for it being missing.

`shareWay`: `'sheet'` if `nav.share` is a function, else `'copy'` if `nav.clipboard?.writeText` is, else `null`.

`shareApp`, in order:

1. If `shareWay(nav) === 'sheet'` and `nav.canShare?.(target) !== false`: call `nav.share(target)` **as the first `await` in the function** (Safari drops the user activation after any earlier `await`) → `'shared'`. Rejection with `AbortError` (the user closed the sheet) → `'cancelled'`, no copy. Any other rejection → step 2
2. If `nav.clipboard?.writeText` exists: write `target.url` → `'copied'`; rejection → `'failed'`
3. Otherwise `'failed'`

`shareWay` and `shareApp` must test for `share` / `clipboard` the same way; `shareApp` calls `shareWay` rather than repeating the check.

`qrPath`: for each dark module at (x, y) emit `M{x} {y}h1v1h-1z`; join into one string. Pure, so it is unit-tested without the library.

#### `src/components/ShareApp.tsx`

No props:

```tsx
export function ShareApp()
```

Reads `appUrl()`, `shareWay()` and `useTranslations('share')`. Renders, top to bottom:

1. heading `share.title`
2. the URL as text (`user-select: all`, so one tap selects it)
3. a button labelled `share.sheet` or `share.copy` by `shareWay()`; absent when `null`
4. a status line, `aria-live="polite"`: `share.copied` or `share.failed` after a click; nothing for `'shared'` / `'cancelled'`. It stays until the dialog closes (no timer)
5. a toggle button `share.showQr` / `share.hideQr`; when open, the QR (§3.4) with `share.qrNote` under it
6. `share.inAppNote`: the in-app browser note, always shown (it is for the sharer too: "if your friend opened it in LINE…")

State: `outcome: ShareOutcome | 'sharing' | null` and `qrOpen: boolean` (two independent things, so two `useState`s, not one enum). The click handler sets `'sharing'` and then calls `shareApp` with no `await` before it; the button is `disabled` while `outcome` is `'sharing'`, since a second `navigator.share()` during a pending one rejects with `InvalidStateError`, which `shareApp` would treat as a failure and copy instead.

`ShareTarget` = `{ title: 'Midnight Run', text: t('text'), url: appUrl() }`. The message text itself carries the in-app browser hint (§3.3), since the share sheet may send only text + URL.

### 3.3 Placement and the desktop rule

`ControlsHelp` already receives one flag that is really "which layout am I in" (`showKeys = !isTouch`). Showing the share section only on touch would add a second flag for the same decision. Instead, **replace** `showKeys?: boolean` with a layout value (AGENTS.md "one place per decision", "subtract first"):

```ts
export type Layout = 'touch' | 'desk';   // in App.tsx, matching the CSS classes touch-layout / desk
```

- `App.tsx`: `const LAYOUT: Layout = matchMedia(...).matches ? 'touch' : 'desk'` replaces `isTouch`; its uses become `LAYOUT === 'touch'` (or a `switch`). Where `Layout` is exported from is the implementer's call, but it must be one place (e.g. `src/components/layout.ts` if `ControlsHelp` importing from `App.tsx` would create a cycle — it would, so use a separate file)
- `ControlsHelp`: prop `layout: Layout` (required). Key names shown when `'desk'` (and the `modal-keyboard` class, as now); `<ShareApp />` rendered when `'touch'`, after the install part and before `modal-actions`
- The dialog already sets `keysHeldByDialog`, so pressing the share button does not move the runner

### 3.4 QR code

- Library: `qr` (§3.5). Import `encodeQR` from `qr` (the package root, i.e. `index.js`, the encoder only; never `qr/decode.js` or `qr/dom.js`) statically: at most about 14 KB gzip before minifying, against a 283 KB main chunk (`"sideEffects": false`, so unused parts can be dropped). A lazy `import()` would add a loading state for no real gain
- `encodeQR(appUrl(), 'raw', { ecc: 'medium', border: 4 })` → `boolean[][]` (`true` = dark), **with the border already included**, so `size = modules.length`. `border: 4` is the quiet zone the QR spec asks for. The deployed URL `https://ushiboy.github.io/midnight-run/` encodes as version 3: 29×29 modules, 37×37 with the border (checked with qr 0.7.2)
- Render in React, not with the `'svg'` output + `dangerouslySetInnerHTML`:

  ```tsx
  <svg viewBox={`0 0 ${size} ${size}`} shapeRendering="crispEdges" role="img" aria-label={t('qrLabel')}>
    <rect width={size} height={size} fill="#fff" />
    <path d={qrPath(modules)} fill="#000" />
  </svg>
  ```

  Dark on white regardless of the dark modal (scanners need it). About 180 CSS px square, centred
- Encode with `useMemo` while the toggle is open; closing drops the matrix and reopening encodes it again (negligible cost)

### 3.5 Library choice and safety check

Checked 2026-12-18 against the npm registry and GitHub's advisory database.

| Package | Version (published) | Deps | Install scripts | Weekly downloads | Advisories | Notes |
|---|---|---|---|---|---|---|
| **`qr`** | 0.7.2 (2026-09-28) | none | none | 0.78 M | 0 | MIT/Apache-2.0, maintainer paulmillr (author of the noble crypto libraries). **npm provenance.** 539 KB unpacked, but the encoder entry `index.js` is 44 KB; the decoder and DOM helpers are separate entries we don't import. Typed. Gives the module matrix (`'raw'`) |
| `uqr` | 0.1.3 (2026-04-03) | none | none | 13.6 M | 0 | MIT, unjs org (pi0, antfu). 79 KB unpacked. **No provenance** (registry signature only) |
| `lean-qr` | 2.7.4 (2026-09-07) | none | none | 0.35 M | 0 | MIT, single maintainer |
| `qrcode-generator` | 2.0.4 (2025-08-07) | none | none | 11 M | 0 | MIT, single maintainer, 555 KB unpacked, older API style |
| `qrcode` | 1.5.4 | 3 (`pngjs`, `yargs`, `dijkstrajs`) | none | — | — | Rejected: runtime dependencies including a CLI parser |

**Choice: `qr@0.7.2`.** Zero dependencies, no install scripts, and the only one of the four zero-dependency candidates with npm provenance: a stolen publish token (the pattern of the 2025 npm compromises: chalk/debug, the Shai-Hulud worm) can publish a tarball without provenance, but not one that proves it was built from the repository by its CI. This matches the project's existing supply-chain care (the actions lockfile verified in CI, Dependabot's 7-day cooldown). Accepted costs: a single maintainer, and a somewhat larger bundle than `uqr`.

What was verified:

- The provenance attestation (`https://registry.npmjs.org/-/npm/v1/attestations/qr@0.7.2`) decodes to the SLSA v1 predicate built by `.github/workflows/release.yml` of `https://github.com/paulmillr/qr` at `refs/tags/0.7.2`, commit `951806df842fb7c9214012a73b00e60b259243d3`
- The tarball was unpacked and `index.js` read: no network access (`fetch`, `XMLHttpRequest`), no `eval` / `new Function`, no dynamic `import` / `require`, no `process`, `document`, `window` or `globalThis` access
- `encodeQR(url, 'raw', { ecc: 'medium', border: 4 })` returns a 37×37 `boolean[][]` for the deployed URL

Installation rules for the implementer:

- `pnpm add qr@0.7.2 --save-exact` (exact version, unlike the `^` ranges elsewhere: a 0.x package should not move by itself; Dependabot is not configured for npm, so updates are a deliberate choice)
- Confirm the lockfile records `integrity: sha512-yovYRuacJBJkG9fWSwcB2bKZhr58c04DpOXguDU+rAAoJZdi6/J3DtlomkKqdd1MutIptIK+kigWmT7LKz8y7A==` for `qr@0.7.2`, and that it pulls in no other package
- Run `npm audit signatures` (verifies registry signatures and provenance attestations of the installed packages) and `pnpm audit --prod`; expect no failures or findings
- Add pnpm's trust policy so that a package which had provenance and later appears without it is refused (`trustPolicy: no-downgrade`, in `pnpm-workspace.yaml`, which the repo doesn't have yet). **Verify first** that pnpm 12.6.0 (the version in `mise.toml`) supports this setting under this name and where it is read from; if it doesn't, don't add the file and report it instead. Then check that `pnpm install --frozen-lockfile` still succeeds for every existing dependency (some may never have had provenance, which `no-downgrade` allows; a failure means the policy needs a decision from the owner, not an exception list)
- Re-run all the checks above if a different version is ever installed

### 3.6 Text (i18n)

New `share` namespace in `ja.ts` and `en.ts`:

| Key | ja | en |
|---|---|---|
| `title` | 友だちに紹介 | Tell a friend |
| `text` | 夜の街を走り抜けるパルクール横スクロール。LINE などのアプリ内で開いたら、Safari や Chrome で開き直してホーム画面に追加すると、アプリとしてオフラインでも遊べます。 | A night-city parkour side-scroller. If it opens inside an app like LINE, reopen it in Safari or Chrome and add it to your home screen to play it as an app, even offline. |
| `sheet` | 共有する | Share |
| `copy` | URL をコピー | Copy link |
| `copied` | URL をコピーしました | Link copied |
| `failed` | 共有できませんでした。上の URL を長押ししてコピーしてください | Couldn't share. Press and hold the address above to copy it |
| `showQr` | QR コードを表示 | Show QR code |
| `hideQr` | QR コードを閉じる | Hide QR code |
| `qrLabel` | Midnight Run の URL の QR コード | QR code for the Midnight Run address |
| `qrNote` | 友だちのスマホのカメラで読み取ってもらいましょう。 | Let your friend scan it with their phone's camera. |
| `inAppNote` | LINE などのアプリ内で開くとインストールできません。Safari や Chrome で開き直すよう伝えてください。 | Opened inside an app like LINE, it can't be installed. Tell your friend to reopen it in Safari or Chrome. |

The wording is a draft that satisfies R6; the owner may polish it at review without changing the design.

### 3.7 `docs/page.md`

New spec document for everything on the page outside the 256×224 game screen, listed in `docs/README.md`'s table. Contents:

- Layouts: touch (`pointer: coarse`: virtual pad, `?`, ♪) and desk (toolbar: Help, Sound)
- Help dialog: when it opens, "Don't show on start", what it contains per layout (keys on desk; install; **Tell a friend** on touch)
- Install: banner and iOS steps (as now)
- **Tell a friend**: the share sheet / copy / URL text behaviour, the outcomes and their messages, the QR code, the URL shared (top page, no query, no tracking), the in-app browser note, touch only
- Sound toggle

Existing page behaviour is described as it is (no change), so the share section has its context. `README.md` keeps its developer notes and links to `docs/page.md` for the spec.

## 4. Files and components to change

| File | Change |
|---|---|
| `package.json`, `pnpm-lock.yaml` | `qr` 0.7.2, exact |
| `pnpm-workspace.yaml` | New, only if verified (§3.5): `trustPolicy: no-downgrade` |
| `src/game/share.ts` | New: `appUrl`, `shareWay`, `shareApp`, `qrPath`, types |
| `src/game/share.test.ts` | New |
| `src/components/layout.ts` | New: `Layout` type (and the constant, if it moves out of `App.tsx`) |
| `src/components/ShareApp.tsx` | New |
| `src/components/ShareApp.test.tsx` | New (the first component test) |
| `src/components/ControlsHelp.tsx` | `showKeys` → `layout`; render `<ShareApp />` on touch |
| `src/App.tsx` | `isTouch` → `Layout`; pass `layout` to `ControlsHelp` |
| `src/i18n/messages/ja.ts`, `en.ts` | `share` namespace |
| `src/styles.css` | Section, URL line, QR box; reuse the `.modal-install` button look |
| `docs/page.md` | New (§3.7) |
| `docs/README.md` | Add `page.md` to the table |
| `README.md` | Link to `docs/page.md`; one line on checking sharing (below) |

Unchanged: `wasm/`, `public/manifest.webmanifest`, `index.html`, `scripts/*`.

Checking on a real phone: `navigator.share` and `navigator.clipboard` exist only in secure contexts (HTTPS, localhost). `http://<LAN IP>:5173` from `pnpm dev --host` is not one, so there the section shows only the URL text and the QR. Check share / copy on the deployed site or through an HTTPS tunnel. Write this in README's "Checking in the browser".

## 5. Implementation steps and dependencies

Follow `lean-change` before starting and `tdd` for every behaviour. One commit per step, in this order ("remove / reshape" before "add feature").

1. **Reshape: `showKeys` → `layout`** (no behaviour change). Pin first: a `ControlsHelp` test that key names show on desk and not on touch, then replace the prop and `isTouch`. Depends on nothing
2. **`share.ts`: `appUrl`** — tests, then code
3. **`share.ts`: `shareWay`, `shareApp`** — tests, then code
4. **Dependency** — add `qr` and the trust policy per §3.5, and record the checks and their results in the commit message
5. **`share.ts`: `qrPath`** — tests, then code (no library needed; independent of 4)
6. **i18n** — `share` keys in both files
7. **`ShareApp`** — component tests, then component and CSS (depends on 3, 4, 5, 6)
8. **Place it** — `ControlsHelp` renders `<ShareApp />` for `'touch'` (test first: shown on touch, absent on desk) (depends on 1, 7)
9. **Docs** — `docs/page.md`, `docs/README.md`, `README.md` (same commit as 8 or right after, before merging: code and spec in the same change)
10. **Review** — `/lean-change review` (bloat-hunter), `/no-comments`, `pnpm fmt:check`, `pnpm lint`, `pnpm test`, `pnpm build`; manual checks in §7 on the deployed site

## 6. Test plan

Vitest + jsdom. For `share.ts`, pass a fake navigator / document as the argument (as `needsIOSSteps` does) instead of patching globals. Assert what reaches the browser boundary (URL and text shared, outcome, what is on screen), not internal calls.

`src/game/share.test.ts`

- `appUrl`
  - returns an absolute og:url as is (`https://example.com/midnight-run/`)
  - resolves a relative og:url (`/`) against the page address, dropping query and hash (`http://localhost:5173/?debug=true#x` → `http://localhost:5173/`)
- `shareWay`
  - `'sheet'` with `share`; `'copy'` with only `clipboard.writeText`; `null` with neither
- `shareApp`
  - with a share sheet, hands it the title, text and top-page URL and reports `'shared'`
  - when the user closes the sheet (`AbortError`), reports `'cancelled'` and copies nothing
  - when the sheet fails otherwise (`NotAllowedError`), copies the URL and reports `'copied'`
  - when `canShare` refuses the data, copies instead
  - without a share sheet, copies the URL and reports `'copied'`
  - when copying is refused, reports `'failed'`
- `qrPath`
  - draws one unit square per dark module at its position (`[[true,false],[false,true]]` → squares at (0,0) and (1,1))
  - draws nothing for an all-light matrix

`src/components/ControlsHelp.test.tsx` (step 1 and 8)

- shows key names in the desk layout and not in the touch layout
- shows "Tell a friend" in the touch layout and not in the desk layout

`src/components/ShareApp.test.tsx` (wrap in `I18nProvider locale="en"`; stub `navigator.share` / `navigator.clipboard` with `Object.defineProperty` and restore after each test, since the component reads the real navigator; put an `og:url` meta in `document.head`)

- shows the game's URL
- labels the button "Share" with a share sheet, "Copy link" with only the clipboard, and shows no button with neither
- shows "Link copied" after copying
- shows the failure text when copying is refused
- shows the in-app browser note
- shows a QR code image only after "Show QR code" is pressed

Not unit-tested: the OS share sheet, real clipboard permission, that the QR scans, layout. Those are §7 manual checks.

## 7. Acceptance criteria

1. On Android Chrome and iOS Safari, both in the browser and in the installed app, the help dialog has a "Tell a friend" section; its button opens the OS share sheet with the message and the top-page URL; sent through LINE or Messages, the link unfurls with the existing OG card
2. Closing the share sheet without choosing shows nothing and copies nothing
3. Where there is no share sheet but a clipboard, the button reads "Copy link", copies the URL, and shows "Link copied"
4. The shared / copied / QR URL on the deployed site is exactly the Pages top URL, with no query even when the app was opened with `?debug=true`, and no tracking parameter
5. "Show QR code" shows a QR that the stock camera app on iOS and on Android reads as that URL
6. With the device offline (installed app, airplane mode), the share sheet opens / the URL is copied, and the QR shows
7. The message and the section both tell the receiver to reopen the link in Safari or Chrome if it opened inside an app
8. In the desktop layout (mouse / trackpad), the help dialog has no "Tell a friend" section
9. Japanese on a Japanese device, English otherwise
10. Pressing the buttons in the section doesn't move the runner
11. `qr@0.7.2` is the only new package in the lockfile, pinned exactly, with the integrity in §3.5; `npm audit signatures` and `pnpm audit --prod` pass; the trust policy is in place, or its absence is reported with the reason
12. `pnpm test`, `pnpm lint`, `pnpm fmt:check`, `pnpm build` pass; no comments outside the five allowed kinds; the bloat-hunter review has no open findings
13. `docs/page.md` exists, is listed in `docs/README.md`, and describes the share section as built

## 8. Open points and risks

### Left to the implementer (within this design)

- Where `Layout` lives (`src/components/layout.ts` suggested) and whether the `matchMedia` constant moves with it
- Final CSS sizes (QR about 180 px; the dialog must still fit a small landscape phone, scrolling if needed)

### Risks

- **In-app browsers.** Wording mitigates it (R6), but a receiver who ignores it can play and not install. Detecting in-app browsers in `install.ts` is a possible later feature
- **User activation.** If anything is awaited before `nav.share`, Safari rejects with `NotAllowedError`, which would fall through to copying every time. The `shareApp` rule in §3.2 and acceptance 1 on iOS guard this. The clipboard fallback after a failed share may also lose activation and end in `'failed'`; the visible URL and QR cover that
- **Help dialog size.** It now holds controls, install, share and a QR on phones. Check it in portrait and landscape on a small phone; the QR is collapsed by default for this reason
- **Library maintenance.** `qr` is 0.x with a single maintainer. Provenance shows where a version was built, not that its code is safe: a compromised repository would still produce attested releases. Pinned exactly; any upgrade repeats §3.5's checks, including reading the diff of `index.js`
- **Trust policy side effects.** `no-downgrade` applies to every dependency, not only `qr`. If an existing dev dependency fails it, that is a decision for the owner (§3.5)
- **First component tests.** `ControlsHelp.test.tsx` and `ShareApp.test.tsx` set the pattern (provider wrapper, navigator stubbing). Keep them small so they are good examples
- **Tablets.** iPad reports `pointer: coarse`, so it gets the touch layout and the section, which is intended. A touch-screen laptop with a mouse reports `fine` and gets none
