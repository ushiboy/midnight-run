---
name: lean-change
description: A procedure for putting changes into the code for feature additions or spec changes small, through unifying or removing existing code rather than adding more. Before starting, search the existing code and decide how to put it in; when done, review the diff with the bloat-hunter agent and fix it. Use when adding a feature, changing behavior, before committing or reviewing, or when the user says "unify this", "simplify this", or "refactor this".
---

# /lean-change

Put new behavior in small by reshaping the existing code. The standard is the "Subtract before you add" section of AGENTS.md.

If the argument includes `review`, do only "Review". Otherwise start from "Before starting", and once implementation is done move on to "Review".

## Before starting

Before writing code, go through the following in order.

1. **Write the goal and the smallest change in one sentence each.** Write "what should become possible" and "the smallest change needed for it".
2. **Search the existing code.** Use Grep and Read to look for things close to the behavior you want to put in (the same data, the same decision, the same shape of processing). For game rules or numbers start from `wasm/src/`, for the course `wasm/course/` and `wasm/src/course.rs`, for screens or input `src/`. List what you find as `path:line`.
3. **Decide how to put it in.** For each thing found, decide which of these it is.
   - **Use**: can be called as is
   - **Extend**: it fits by adding one argument, enum variant, table row, or piece of data
   - **Unify**: together with this change it becomes the third of the same shape, or the same decision appears in a second place, so first unify into one and then put it in
   - **Remove**: no longer needed after this change
   Write new code only for the parts that are none of these.
4. **Choose the shape.** When there is a "Unify", or when a new type or function crosses a module boundary, sketch two shapes (types, function arguments and return values, which module it goes in) before writing code, and choose the one that better satisfies these three:
   - One owner per piece of state
   - One way to do one job
   - The least the caller has to know
   Decide the shape of the data by name first, too. A state enum over scattered flags, a table over branches, a type over repeated assumptions about the same shape.
5. **Pin the behavior.** Check that the parts touched by "Unify" and "Remove" have their current behavior guarded by tests (`pnpm test`) or snapshots (`pnpm snapshot` etc.). If not, first write tests that capture the current behavior. Passing type checks or lint doesn't count as pinning. Don't move structure around without pinning it.
6. **Put the subtraction in first.** With the pinning tests still passing, finish the cleanup that doesn't change behavior (remove, unify, reshape), then add the new behavior. Don't mix cleanup and features in one change; split the commits in the order "remove", "reshape", "add feature". If during cleanup you find a missing feature or a real bug, don't mix it into that cleanup; make it a separate change.
7. **Show what you decided, briefly.** Include the list of use / extend / unify / remove and the chosen shape in your first report to the user or in the task plan.

## During implementation

- Before creating a new function, type, or file, check once more whether "Extend" would do
- When you want to add an arm to an existing `if` / `match`, if the difference is only values, move it into a table or enum associated values. When you want to add a `bool` field, check whether it fits into an existing state enum
- Remove an old path as soon as its callers have moved to the new path. Don't keep both
- When you rename something, Grep the whole repository for the old name and check it doesn't remain outside the code (strings, the specs in `docs/`, the data in `wasm/course/`, `README.md`)
- Don't add arguments, settings, extension points, or guards that aren't used now

## Review

1. **Call the agent.** The criteria and process are in `.agents/agents/bloat-hunter.md`.
   - In Claude Code, launch `subagent_type: "bloat-hunter"` with the Agent tool and pass only the scope. Don't restate the criteria in the prompt.
   - In environments where you can't launch a subagent by name, pass the scope to another agent that has been given that file. If that isn't possible either, judge the diff yourself following that file, and when done, switch roles and move on to the audit below.

2. **Audit the report.** For each finding, read both sides' `path:line` yourself, and reject it if any of these apply:
   - The two sides actually make different decisions (they only look similar)
   - The proposed fix only adds an abstraction with one caller and doesn't reduce duplication
   - It is an improvement to existing code unrelated to the changes in scope
   Record the reason for each rejection in one line.

3. **Fix.** Fix the accepted findings. Small ones (removing leftovers, moving into a table, folding a wrapper) are fixed on the spot. Ones that change the shape of functions or types proceed as in 4 and 5 of "Before starting": sketch two shapes, choose, and pin the behavior first. If the fix doesn't reduce the layers or state some reader has to follow, revert it and record it as rejected. Don't put in cleanup that "might help".

4. **Verify.** Run `pnpm fmt:check`, `pnpm lint`, and `pnpm test`. Confirm with existing tests or `pnpm snapshot` etc. that the fixes didn't change behavior.

5. **Report.** Briefly summarize how it was put in (use / extend / unify / remove), the findings fixed, the findings rejected and why, and the diff's line count (before and after fixing).
