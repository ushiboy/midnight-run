import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { extname, join, relative } from 'node:path';
import { addContext, denyCommitOnce, diffLines, gitDir, pendingCommit, readHookInput, repoRoot } from './shared.ts';

const CODE = new Set(['.rs', '.ts', '.tsx', '.js', '.mjs', '.css']);
const GROWTH_LIMIT = 30;

const PRINCIPLES =
  'When adding a feature, this repository aims to put it in small by reshaping the existing code before adding more (the "Subtract before you add" section of AGENTS.md). ' +
  'Look for similar processing or the same decision that already exists; if there is one, use it or extend it instead of adding. Move differences between kinds into tables, enums, or data instead of adding branches. ' +
  'Remove branches, arguments, and old paths that become unnecessary first. Do not create extension points with no planned use, wrappers with a single caller, or guards written ahead of need.';

type HookInput = { session_id: string; cwd: string; tool_input: { file_path?: string; command?: string } };

function preEdit(input: HookInput) {
  const path = relative(repoRoot(input.cwd), input.tool_input.file_path ?? '');
  if (!isAppCode(path)) return;
  const marker = join(gitDir(input.cwd), 'lean-guard-session');
  if (existsSync(marker) && readFileSync(marker, 'utf8').trim() === input.session_id) return;
  writeFileSync(marker, input.session_id);
  addContext(
    'PreToolUse',
    `${PRINCIPLES}\nThis is the first edit to app code in this session. If you have not yet, finish "Before starting" in /lean-change ` +
      'and decide which existing code to use, extend, or remove before editing.',
  );
}

function preCommit(input: HookInput) {
  const commit = pendingCommit(input.tool_input.command ?? '', input.cwd);
  if (!commit) return;
  const { added, removed, newFiles } = growthOf(commit.diff);
  if (added - removed < GROWTH_LIMIT && newFiles.length === 0) return;
  const created = newFiles.length > 0 ? `New files: ${newFiles.join(', ')}\n` : '';
  denyCommitOnce(
    commit,
    'lean-guard',
    `${PRINCIPLES}\nThis commit grows the app code by +${added} -${removed} lines.\n${created}` +
      'Before committing, check with "Review" in /lean-change (the bloat-hunter agent) whether it can be made smaller by unifying or removing. ' +
      'Only if, after reviewing, you can say the current shape is the smallest, committing again with the same content goes through.',
  );
}

function growthOf(diff: string) {
  const code = diffLines(diff).filter((l) => isAppCode(l.path));
  return {
    added: code.filter((l) => l.kind === 'added').length,
    removed: code.filter((l) => l.kind === 'removed').length,
    newFiles: [...new Set(code.filter((l) => l.fileIsNew).map((l) => l.path))],
  };
}

function isAppCode(path: string): boolean {
  return CODE.has(extname(path)) && !path.startsWith('.claude/') && !path.startsWith('.agents/');
}

const mode = process.argv[2];
const input = readHookInput<HookInput>();
if (mode === 'pre-edit') preEdit(input);
else if (mode === 'pre-commit') preCommit(input);
