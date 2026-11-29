---
paths:
  - "src/**/*.ts"
  - "src/**/*.tsx"
  - "scripts/**/*.ts"
  - ".claude/hooks/**/*.ts"
  - "vite.config.ts"
---

# TypeScript coding conventions

Applies to the TypeScript in `src/`, `scripts/`, and `.claude/hooks/`. Formatting and conventions a machine can check are left to Biome (`biome.json`) and `tsc` (`strict` in `tsconfig.json`); keep `pnpm fmt`, `pnpm lint`, and `pnpm exec tsc -b` passing. This file records the judgments a machine can't check. "Subtract before you add" and "Comments" in AGENTS.md also apply as they are.

## Division of roles

- The game's rules, numbers, drawing, and the content of sound effects live in Rust (`wasm/`). TypeScript is only the bridge to the browser: page display, input, sound playback, saving, etc.
- Only `src/game/wasmCore.ts` calls wasm; other files use the types defined there (`CoreStatus` etc.)
- Don't write on-screen text directly in code; write it in both `src/i18n/messages/ja.ts` and `en.ts`, and show it with `useTranslations`

## Names

- Types, interfaces, and React components are `UpperCamelCase`; functions and variables are `lowerCamelCase`; module constants are `SCREAMING_SNAKE_CASE`
- Component files have the same name as the component (`GameScreen.tsx`); others are `lowerCamelCase.ts`
- Numbers with units put the unit in the name (`MAX_AGE_S`, `stepMs`)
- Booleans start with `is` / `has` / `can`, or have a name that reads as a predicate (`fellTooFarBehind`)

## Types

- Don't use `any`. Receive data from outside (`JSON.parse`, `localStorage`, events, wasm memory) as `unknown` or the narrowest type you can verify, check it once at the boundary, and turn it into a named type
- Don't assert types with `as`. It is allowed only when the browser's or wasm-bindgen's type definitions are wider than the runtime facts, and only where the fact can be checked on the spot. `!` (non-null assertion) is treated the same way
- Represent state with a discriminated union that has a discriminant such as `kind`; don't line up `boolean`s or optional fields that can't be true at the same time
- `switch` over a discriminated union is exhaustive, and in `default`, `const unreachable: never = x` turns a gap into a type error
- To only check a value's shape, use `satisfies`, not `as`
- Derive the type of a fixed set of values from an `as const` array (`LOCALES` and `Locale`). Don't use TypeScript `enum`s. Use enums emitted by wasm-bindgen as they are
- Before writing a new type, check whether it can be derived from existing types with `Pick`, `Omit`, `ReturnType`, or `typeof`
- Write type-only imports with `import type` or the `type` modifier

## Functions and components

- Think first of functions that take values and return values, and push side effects (DOM, timers, saving) to the caller or into `useEffect`
- On paths called every frame (`step`, `draw`, reading input), don't create objects or arrays each frame
- For things you attach (events, timers, `requestAnimationFrame`, wasm resources), return a function that detaches them, and always detach them in the `useEffect` cleanup
- Write React components as functions, and define props with `interface Props`. Give defaults via destructuring
- When a calculation inside a component becomes needed by other components too, move it out to a function outside the component and test it
- Don't leave `console.log` in shipping code

## File layout

Arrange it so that reading from the top tells you, in order, what the file is, what can be tuned, and how processing flows.

- From the top: imports, module constants, types (`type` / `interface`), exported functions, classes, and components, non-exported helper functions, values evaluated on load (`export const soundBoard = new SoundBoard()` etc.)
- Put callers before callees. So that helpers placed later can be called from earlier, write helper functions as `function` declarations
- A component's `interface Props` goes right before that component
- Inside a class: fields, `constructor`, public methods, private methods
- Constants used by several functions, and numbers that tune the feel, are gathered at the top of the file; don't put module constants in the middle of the file
- If you are unsure how to order things, don't force it; question whether the function belongs to this file's concern. If the concern is different, split it into another file

### Test files

Test files (`*.test.ts(x)`) are an exception to the order above, so that the `describe`s read without interruption as a list of the spec.

- From the top: imports, `vi.mock`, constants used by the tests, helper functions used by the tests (functions that build up situations, wasm mocks, drawing helpers, etc.), `describe`
- Helper functions may go before the `describe`s. The rule of putting callers first doesn't apply
- A helper used by only one `describe` may go at the top of that `describe`
- Write `vi.mock` right after the imports. Vitest hoists `vi.mock` to the top of the file before running, so make the written order match the execution order

## Tests

- Tests use Vitest and sit next to the target file as `*.test.ts(x)`. For the process, see the [tdd skill](../skills/tdd/SKILL.md)
- Tests run on jsdom (`test` in `vite.config.ts`). Render components with Testing Library and find things by the roles and text visible to users (`getByRole`, `getByText`)
- Mock only what can't run for real inside a test, like wasm or browser APIs. Components that use wasm replace `src/game/wasmCore` with `vi.mock`
- Freeze time and animation frames with `vi.useFakeTimers` etc. so results are deterministic
