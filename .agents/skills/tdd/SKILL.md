---
name: tdd
description: A procedure for adding or changing behavior or fixing bugs by writing a failing test first and confirming red, making it green with the minimum code that passes, and tidying while it stays passing. Use before touching app code, whether Rust (wasm/) or TypeScript (src/). Also use when the user says "with TDD", "start from the tests", or "a regression test".
---

# /tdd

Changes in behavior are first expressed as tests, then put in. The standard is the "Test-driven" section of AGENTS.md. `.claude/hooks/tdd-guard.ts` watches whether the order below is kept, and stops edits and commits that don't keep it.

## Steps for one cycle

1. **Write the behavior in one sentence.** Put "what happening means it's correct" into one sentence in the vocabulary of the spec in [docs/](../../../docs/). Handle only one behavior per cycle.
2. **Decide where the test goes.**
   - Rust unit tests: `#[cfg(test)] mod tests` at the end of the target file. Add it if it doesn't exist yet
   - Scenarios driving `Game` from outside: alongside the existing scenario tests (`mod tests` in `wasm/src/game.rs`)
   - TypeScript: `*.test.ts(x)` next to the target file (Vitest, running on jsdom)
   - Components that depend on wasm replace `src/game/wasmCore` with `vi.mock`
3. **Write a failing test (red).** Write one smallest test. Check behavior visible from outside, not the internals of the implementation.
4. **Run it and read why it fails.** Run `pnpm test` (`pnpm test:rust` for just Rust, `pnpm test:web` for just TS) and confirm it fails for the intended reason. Type errors and compile errors from calling functions or types that don't exist yet also count as red. If it passes from the start, either the test doesn't capture the behavior or the behavior already exists. Fix the test or revisit the spec.
5. **Write the minimum code that passes (green).** Write only what's needed to pass the test. Don't write the next behavior ahead of time. Confirm it passes with `pnpm test`.
6. **Tidy while it stays passing (refactor).** Remove duplication, fix names, tidy the shape. Confirm `pnpm test` passes after each tidying step. Don't add behavior while tidying. The standard for tidying is the [lean-change skill](../lean-change/SKILL.md) and the "Subtract before you add" section of AGENTS.md.
7. **On to the next behavior.** Go back to 1.

## Good tests

- **Check relationships.** Check relationships rather than easily tuned numbers themselves ("with a breakfall you start running faster than without"). So tests don't break every time a number is tuned
- **Names are spec sentences.** Write what holds, like `fn a_longer_run_up_jumps_higher()` in Rust or `it('picks Japanese for ja-JP')` in TS. Not `test1` or `works`
- **One behavior per test.** So that when it fails, the name tells you what broke
- **Run what can run for real.** Mock only what can't run for real inside a test, like wasm or browser APIs. Don't write tests that only check how a mock was called
- **Produce deterministic results.** Pass in time, randomness, and `requestAnimationFrame` as arguments, or freeze them with `vi.useFakeTimers` etc.
- **Build situations in code.** Don't rely on course coordinates or current numbers; build up `World` and state inside the test

## Don't

- Rewrite tests to match the implementation. Fix a test only when the behavior has really changed and you can say why
- Make it pass by weakening expectations (removing an `assert!`, widening a range, making it `#[ignore]` or `it.skip`)
- Go into implementation without seeing red. A test written without seeing it fail passes even if it catches nothing
- Fix, on the spot, another bug found while writing a test. Report it to the user and make it a separate cycle

## Changes that don't need tests

The following changes may proceed without adding tests. But confirm green with `pnpm test` before touching anything, and confirm it is still green afterward.

- Cleanup that doesn't change behavior (assuming existing tests guard the behavior. If they don't, first write tests that capture the current behavior)
- Tuning of look and feel (art, animation, colors, sound, fine-tuning numbers). Check with `pnpm snapshot`, `pnpm motion`, `pnpm charsheet`, or the browser, and write what you checked in the report

In this case tdd-guard stops the commit once. After confirming it falls under one of the above, committing again with the same content goes through.

## Report

For each cycle, write briefly:

- The name of the test written, and how it failed when red (one line of the error or assertion)
- The change that made it green, and that `pnpm test` passed
- If you couldn't see red, or didn't add tests, the reason and what you checked instead
