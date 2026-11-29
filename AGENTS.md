# midnight-run

## Subtract before you add

When adding a feature, don't pile on more code; reshape the existing code so the new behavior goes in small. After the change, aim for code with the same or a smaller surface that can do a little more than before.

1. **Search first.** Look for similar processing, the same decision, or the same data shape that already exists. If there is one, don't add; use it or extend it
2. **One place per decision.** Don't write the same condition, constant, or calculation in two places. Gather it into a single source and pass the result around
3. **Make it data, not branches.** If the differences between kinds are only differences in values, don't add `if` / `match` arms; move them into a table, enum associated values, or data like `wasm/course/`. Don't represent state with scattered `bool`s; make a state enum
4. **Unify on the third.** When the same shape of code is about to appear a third time, unify before adding (the same decision is unified from the second, per 2)
5. **Subtract first.** Remove branches, arguments, flags, and old paths that become unnecessary before adding the new behavior. Remove an old API once its callers have moved; don't keep both
6. **No pass-through layers.** Don't create a wrapper with a single caller, an abstraction with a single implementation, or a function that just passes its arguments through
7. **Don't get ahead of yourself.** Don't add arguments, settings, extension points, or guards that the current course, modes, or screens don't use
8. **Keep diffs small, but not by duplicating.** A diff that removes duplication may be large

For feature additions and spec changes, follow the [lean-change skill](.agents/skills/lean-change/SKILL.md) before starting and after implementing. The criteria for the post-implementation review follow [.agents/agents/bloat-hunter.md](.agents/agents/bloat-hunter.md).

## Test-driven

The behavior of the app code (Rust in `wasm/src/` and TypeScript in `src/`) is changed with TDD. Follow the [tdd skill](.agents/skills/tdd/SKILL.md) for the steps.

1. **red**: write one behavior you want to change as a failing test, and confirm with `pnpm test` that it fails for the intended reason
2. **green**: write the minimum code to pass the test, and confirm with `pnpm test` that it passes
3. **refactor**: with the tests still passing, tidy the shape according to "Subtract before you add"

- When fixing a bug, also write a test that fails because of that bug first
- Refactoring that doesn't change behavior, and tuning of look and feel (art, colors, sound, fine-tuning numbers), don't need new tests. But confirm `pnpm test` passes before and after the change, and check the look with snapshots or in the browser
- Don't make tests pass by rewriting them to match the implementation, weakening expectations, or skipping them
- Rewrite app code with the Edit / Write tools, not with the shell (`sed` etc.)

`.claude/hooks/tdd-guard.ts` watches this order. It stops you if you try to edit app code before running tests in this session, or after rewriting a test you haven't run yet. It stops once a commit that changes app code without changing tests.

## Comments

As a rule, don't write comments in code. Express what you want to say with names, types, extracted functions, and tests.

Only these 5 may stay:

1. License and copyright headers
2. Explanations of behavior that can't be read from the code and is forced by external constraints (things whose shape we can't change: the browser, wasm-bindgen, Web Audio, the Gamepad API, etc.)
3. Instructions to tools (`prettier-ignore` etc.) and suppressions of lint findings confirmed to be false positives
4. Doc comments defining the contract of a public API (meaning of arguments, units, ranges, preconditions, side effects that types and names alone don't convey)
5. Links to issues, RFCs, or specs explaining constraints that can't be expressed in code

Don't write these: restatements of the code, separator banners, commented-out code, history of changes, TODOs, excuses for workaround code like "just in case" or "for now".

Before committing, go through each comment in the changed range (the diff against `main` and in-progress changes) and remove any that can't be said to fall under the 5 above. The detailed criteria and process follow [.agents/agents/comment-reaper.md](.agents/agents/comment-reaper.md). Agents that can use skills use the [no-comments skill](.agents/skills/no-comments/SKILL.md).

## Coding conventions

Rust follows [.agents/rules/rust.md](.agents/rules/rust.md), TypeScript follows [.agents/rules/typescript.md](.agents/rules/typescript.md). Formatting and conventions a machine can check are left to the tools.

- Format: `pnpm fmt` (rustfmt and Biome). `pnpm fmt:check` to only check
- Check: `pnpm lint` (clippy with `-D warnings`, Biome's linter, `tsc -b`)
- Fix lint findings in code. Suppress only when confirmed to be a false positive (item 3 in "Comments")

`.claude/hooks/style-guard.ts` runs `pnpm fmt:check` and `pnpm lint` before a commit that includes Rust or TypeScript, and stops it if they don't pass.

## Where agent files live

- Skills go in `.agents/skills/`, subagent definitions in `.agents/agents/`, and per-file-type conventions in `.agents/rules/`. Claude Code doesn't read `.agents/`, so `.claude/skills`, `.claude/agents`, and `.claude/rules` are symbolic links to the same-named folders under `../.agents/`. A conventions file is loaded when working on files matching the `paths` at its top
- Things specific to Claude Code (`settings.json`, hooks) go in `.claude/`
