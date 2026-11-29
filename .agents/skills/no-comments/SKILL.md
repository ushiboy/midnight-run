---
name: no-comments
description: Sweeps out unnecessary comments in the changed range with the comment-reaper agent, audits the result, and fixes the workaround code it names. Use before committing, before review, or when the user says "remove the comments" or "clean up the comments".
---

# /no-comments

Have comment-reaper judge the comments in scope, audit its work, and fix the remaining problems in the shape of the code.

## Scope

- If files or a diff are passed as arguments, use them
- If not, the diff against `main` and the working tree changes (including untracked files)

## Steps

1. **Call the agent.** The criteria and process are in `.agents/agents/comment-reaper.md`.
   - In Claude Code, launch `subagent_type: "comment-reaper"` with the Agent tool and pass only the scope. Don't restate the criteria in the prompt.
   - In environments where you can't launch a subagent by name, pass the scope to another agent that has been given that file. If that isn't possible either, judge the comments yourself following that file, and when done, switch roles and move on to the audit below.

2. **Audit the report and the diff.** Check comment-reaper's changes with `git diff`, and reject if any of these appear:
   - It rewrote code other than comments
   - It touched things outside the scope
   - It removed a comment that falls under one of the 5 allowed exceptions
   - A MUST KILL reason is factually wrong
   - The grounds for a kept comment are "our own code's constraints"

   Also check yourself that no lint or type-check suppressions in scope (`eslint-disable`, `@ts-expect-error`, `#[allow(...)]`) were overlooked.

   Restore a removed comment only when you can name the applicable exception number and the evidence checked within scope. Don't restore removals you are unsure about. Remove "keeps" with thin grounds.

   If you reject, revert comment-reaper's changes with `git checkout -p` or similar, and rerun it once with the reasons for rejection. If the second run is also rejected, report it as unresolved and stop.

3. **Fix the MUST KILLs.** Small ones (removing a dead branch, dropping an unused argument, using the proper API, renaming) are fixed on the spot. Ones that require changing the shape of a function or type: sketch the shape once before proceeding.

4. **Fix at the root.** Don't add guards that hide symptoms. Remove all the named workaround code. If the root cause is outside the scope, make the smallest fix possible within scope, then report the rest as unresolved.

5. **Handle comments stating constraints.** Comments like "don't remove", "don't change the wording", or "consult X before changing" stay only if they point to external circumstances we can't change. For the others, propose to the user writing the constraint into code with whichever is cheapest: types, runtime checks, or tests (`pnpm test`). If approved, write it in and then remove the comment. If not approved, remove the comment and report the constraint as a "constraint not guarded by code".

6. **Verify.** Run `pnpm fmt:check`, `pnpm lint`, and `pnpm test`.

7. **Report.** Briefly summarize the number removed, comments restored and their grounds, whether there was a rerun, the MUST KILLs fixed, how constraints were handled (made into code, not guarded), and anything unresolved.
