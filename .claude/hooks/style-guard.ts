import { execFileSync } from 'node:child_process';
import { extname } from 'node:path';
import { deny, diffLines, pendingCommit, readHookInput } from './shared.ts';

const CHECKED = new Set(['.rs', '.ts', '.tsx']);
const SHOWN_LINES = 40;

function preCommit(input: { tool_input: { command?: string }; cwd: string }) {
  const commit = pendingCommit(input.tool_input.command ?? '', input.cwd);
  if (!commit) return;
  if (!diffLines(commit.diff).some((l) => CHECKED.has(extname(l.path)))) return;
  const failures = ['fmt:check', 'lint'].map((s) => failure(s, input.cwd)).filter((f) => f !== null);
  if (failures.length === 0) return;
  deny(
    'The mechanical checks of the coding conventions (the "Coding conventions" section of AGENTS.md, .agents/rules/) do not pass. ' +
      'Format with `pnpm fmt`, fix the `pnpm lint` findings in code, and then commit.\n' +
      failures.join('\n\n'),
  );
}

function failure(script: string, cwd: string): string | null {
  try {
    execFileSync('pnpm', ['run', script], { cwd, encoding: 'utf8', stdio: 'pipe', maxBuffer: 64 * 1024 * 1024 });
    return null;
  } catch (e) {
    const { stdout = '', stderr = '' } = e as { stdout?: string; stderr?: string };
    const lines = `${stdout}${stderr}`.trim().split('\n');
    return `pnpm ${script}:\n${lines.slice(-SHOWN_LINES).join('\n')}`;
  }
}

preCommit(readHookInput());
