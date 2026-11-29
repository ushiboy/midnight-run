import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

export type Commit = { diff: string; gitDir: string };

export type DiffLine = { path: string; kind: 'added' | 'removed'; text: string; fileIsNew: boolean; line: number };

export function readHookInput<T>(): T {
  return JSON.parse(readFileSync(process.stdin.fd, 'utf8'));
}

export function pendingCommit(command: string, cwd: string): Commit | null {
  if (!/\bgit\b[^|;&]*\bcommit\b/.test(command)) return null;
  const all = /\scommit\b[^|;&]*\s(-a|--all|-[a-zA-Z]*a[a-zA-Z]*)\b/.test(command);
  try {
    return {
      diff: git(all ? ['diff', 'HEAD', '-U0'] : ['diff', '--cached', '-U0'], cwd),
      gitDir: gitDir(cwd),
    };
  } catch {
    return null;
  }
}

export function gitDir(cwd: string): string {
  return git(['rev-parse', '--absolute-git-dir'], cwd).trim();
}

export function repoRoot(cwd: string): string {
  return git(['rev-parse', '--show-toplevel'], cwd).trim();
}

export function git(args: string[], cwd: string): string {
  return execFileSync('git', args, { cwd, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
}

export function diffLines(diff: string): DiffLine[] {
  const lines: DiffLine[] = [];
  let path = '';
  let oldPath = '';
  let fileIsNew = false;
  let inHeader = false;
  let line = 0;
  for (const raw of diff.split('\n')) {
    if (raw.startsWith('diff --git ')) {
      inHeader = true;
    } else if (inHeader && raw.startsWith('--- ')) {
      oldPath = raw.slice(4).replace(/^a\//, '');
      fileIsNew = oldPath === '/dev/null';
    } else if (inHeader && raw.startsWith('+++ ')) {
      const newPath = raw.slice(4).replace(/^b\//, '');
      path = newPath === '/dev/null' ? oldPath : newPath;
      inHeader = false;
    } else if (raw.startsWith('@@ ')) {
      line = Number(/\+(\d+)/.exec(raw)?.[1] ?? 0);
    } else if (!inHeader && raw.startsWith('+')) {
      lines.push({ path, kind: 'added', text: raw.slice(1), fileIsNew, line: line++ });
    } else if (!inHeader && raw.startsWith('-')) {
      lines.push({ path, kind: 'removed', text: raw.slice(1), fileIsNew, line });
    }
  }
  return lines;
}

export function denyCommitOnce(commit: Commit, guard: string, reason: string) {
  const hash = createHash('sha256').update(commit.diff).digest('hex');
  const ack = join(commit.gitDir, `${guard}-reviewed`);
  if (existsSync(ack) && readFileSync(ack, 'utf8').trim() === hash) return;
  writeFileSync(ack, hash);
  deny(reason);
}

export function deny(reason: string) {
  process.stdout.write(
    JSON.stringify({
      hookSpecificOutput: { hookEventName: 'PreToolUse', permissionDecision: 'deny', permissionDecisionReason: reason },
    }),
  );
}

export function addContext(hookEventName: 'PreToolUse' | 'PostToolUse', additionalContext: string) {
  process.stdout.write(JSON.stringify({ hookSpecificOutput: { hookEventName, additionalContext } }));
}
