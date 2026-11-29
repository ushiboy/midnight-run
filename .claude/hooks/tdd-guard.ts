import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { deny, denyCommitOnce, diffLines, gitDir, pendingCommit, readHookInput, repoRoot } from './shared.ts';

const TEST_COMMAND = /\b(pnpm\s+(run\s+)?test(:rust|:web)?|cargo\s+test|vitest)\b/;
const FAILED = /test result: FAILED|^error(\[E\d+\])?:|\bFAIL\b|\b[1-9]\d* failed/m;
const RUST_TESTS = /^#\[cfg\(test\)\]/m;

const POLICY =
  'This repository changes behavior with TDD (the "Test-driven" section of AGENTS.md, /tdd). ' +
  'First write and run a failing test (red), write the minimum code that passes (green), and tidy while the tests keep passing (refactor).';

const BLOCKED: Partial<Record<Phase, string>> = {
  idle:
    'No tests have been run in this session yet. If you are changing behavior, first write a failing test and confirm with `pnpm test` that it fails for the intended reason (red), then implement. ' +
    'If this is cleanup that does not change behavior or a look-and-feel tweak, confirm with `pnpm test` that it passes (green) before making changes.',
  untested:
    'You rewrote tests and have not run them yet. Confirm with `pnpm test` that they fail for the intended reason (red) before starting the implementation.',
};

type Phase = 'idle' | 'untested' | 'red' | 'green';
type Region = 'production' | 'test' | 'other';

type Edit = { old_string: string; new_string: string };
type EditInput = { file_path?: string; content?: string; old_string?: string; new_string?: string; edits?: Edit[] };

type HookInput = {
  session_id: string;
  cwd: string;
  tool_input: EditInput & { command?: string };
  tool_response?: unknown;
  error?: unknown;
};

function preEdit(input: HookInput) {
  const root = repoRoot(input.cwd);
  const path = relative(root, input.tool_input.file_path ?? '');
  const region = editRegion(root, path, input.tool_input);
  if (region === 'test') return writePhase(input.cwd, input.session_id, 'untested');
  if (region === 'other') return;
  const reason = BLOCKED[readPhase(input.cwd, input.session_id)];
  if (reason) deny(`${POLICY}\n${reason}`);
}

function testRun(input: HookInput, failed: boolean) {
  if (!TEST_COMMAND.test(input.tool_input.command ?? '')) return;
  const output = JSON.stringify(input.tool_response ?? input.error ?? '').replaceAll('\\n', '\n');
  writePhase(input.cwd, input.session_id, failed || FAILED.test(output) ? 'red' : 'green');
}

function preCommit(input: HookInput) {
  const commit = pendingCommit(input.tool_input.command ?? '', input.cwd);
  if (!commit) return;
  const root = repoRoot(input.cwd);
  const cache = new Map<string, number>();
  const regions = diffLines(commit.diff).map((l) => ({
    path: l.path,
    region: lineRegion(root, l.path, l.line, cache),
  }));
  const production = [...new Set(regions.filter((r) => r.region === 'production').map((r) => r.path))];
  if (production.length === 0 || regions.some((r) => r.region === 'test')) return;
  denyCommitOnce(
    commit,
    'tdd-guard',
    `${POLICY}\nThis commit changes app code (${production.join(', ')}) but has no changes to tests.\n` +
      'If you changed behavior, first add a test that checks that behavior. ' +
      'Only for cleanup that does not change behavior, or a look-and-feel tweak checked with snapshots or in the browser, committing again with the same content goes through.',
  );
}

function editRegion(root: string, path: string, input: EditInput): Region {
  const region = fileRegion(path);
  if (region !== 'production' || !path.endsWith('.rs')) return region;
  const file = join(root, path);
  if (input.content !== undefined || !existsSync(file)) return 'production';
  const text = readFileSync(file, 'utf8');
  const start = rustTestsStart(text);
  const edits = input.edits ?? [{ old_string: input.old_string ?? '', new_string: input.new_string ?? '' }];
  const inTests = (e: Edit) => {
    const at = text.indexOf(e.old_string);
    const appendsTests =
      e.new_string.startsWith(e.old_string) && RUST_TESTS.test(e.new_string.slice(e.old_string.length).trimStart());
    return (at >= 0 && at >= start) || appendsTests;
  };
  return edits.every(inTests) ? 'test' : 'production';
}

function lineRegion(root: string, path: string, line: number, cache: Map<string, number>): Region {
  const region = fileRegion(path);
  if (region !== 'production' || !path.endsWith('.rs')) return region;
  if (!cache.has(path)) {
    const file = join(root, path);
    cache.set(path, existsSync(file) ? rustTestsStartLine(readFileSync(file, 'utf8')) : Infinity);
  }
  return line >= (cache.get(path) ?? Infinity) ? 'test' : 'production';
}

function fileRegion(path: string): Region {
  if (/\.test\.tsx?$/.test(path)) return 'test';
  if (/^wasm\/src\/.*\.rs$/.test(path) || /^src\/.*\.tsx?$/.test(path)) return 'production';
  return 'other';
}

function rustTestsStartLine(text: string): number {
  const at = rustTestsStart(text);
  return at === Infinity ? Infinity : text.slice(0, at).split('\n').length;
}

function rustTestsStart(text: string): number {
  return RUST_TESTS.exec(text)?.index ?? Infinity;
}

function readPhase(cwd: string, session: string): Phase {
  const file = stateFile(cwd);
  if (!existsSync(file)) return 'idle';
  const [owner, phase] = readFileSync(file, 'utf8').trim().split(' ');
  return owner === session ? (phase as Phase) : 'idle';
}

function writePhase(cwd: string, session: string, phase: Phase) {
  writeFileSync(stateFile(cwd), `${session} ${phase}`);
}

function stateFile(cwd: string): string {
  return join(gitDir(cwd), 'tdd-guard-state');
}

const mode = process.argv[2];
const input = readHookInput<HookInput>();
if (mode === 'pre-edit') preEdit(input);
else if (mode === 'test-passed') testRun(input, false);
else if (mode === 'test-failed') testRun(input, true);
else if (mode === 'pre-commit') preCommit(input);
