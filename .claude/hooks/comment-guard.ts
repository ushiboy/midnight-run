import { extname } from 'node:path';
import { addContext, denyCommitOnce, diffLines, pendingCommit, readHookInput } from './shared.ts';

const SLASH: Syntax = { line: /^(\/\/|\/\*|\*\/?(\s|$))/, trailing: true, singleQuoteIsString: true };
const RUST: Syntax = { ...SLASH, singleQuoteIsString: false };
const CSS: Syntax = { line: /^(\/\*|\*\/?(\s|$))/, trailing: false, singleQuoteIsString: true };
const HASH: Syntax = { line: /^#(?![![])/, trailing: false, singleQuoteIsString: true };
const HTML: Syntax = { line: /^<!--/, trailing: false, singleQuoteIsString: true };

const SYNTAX: Record<string, Syntax> = {
  '.ts': SLASH,
  '.tsx': SLASH,
  '.js': SLASH,
  '.mjs': SLASH,
  '.cjs': SLASH,
  '.jsx': SLASH,
  '.rs': RUST,
  '.css': CSS,
  '.toml': HASH,
  '.sh': HASH,
  '.yml': HASH,
  '.yaml': HASH,
  '.html': HTML,
};

const ALWAYS_OK = /prettier-ignore|SPDX-License-Identifier|@license|Copyright/i;
const MAX_LISTED = 15;

const POLICY =
  'As a rule, this repository does not write comments (the "Comments" section of AGENTS.md). ' +
  'Only these may stay: licenses, behavior forced by external constraints, instructions to tools, public API contracts, and links to issues or specs explaining constraints. ' +
  'Remove anything that does not fit, and express what you want to say with names, types, and tests.';

type Syntax = { line: RegExp; trailing: boolean; singleQuoteIsString: boolean };

type EditInput = {
  file_path?: string;
  old_string?: string;
  new_string?: string;
  content?: string;
  edits?: { old_string: string; new_string: string }[];
};

type HookInput = { cwd: string; tool_input: EditInput & { command?: string } };

function postEdit(input: HookInput) {
  const { tool_input: t } = input;
  const path = t.file_path ?? '';
  let found: string[] = [];
  if (t.content !== undefined) found = commentLines(path, t.content);
  else if (t.edits) found = t.edits.flatMap((e) => addedComments(path, e.old_string, e.new_string));
  else if (t.new_string !== undefined) found = addedComments(path, t.old_string ?? '', t.new_string);
  if (found.length === 0) return;
  addContext(
    'PostToolUse',
    `${POLICY}\nThis edit added the following comments. Remove those that are not exceptions:\n${listing(found.map((line) => ({ path, line })))}`,
  );
}

function preCommit(input: HookInput) {
  const commit = pendingCommit(input.tool_input.command ?? '', input.cwd);
  if (!commit) return;
  const found = addedInDiff(commit.diff);
  if (found.length === 0) return;
  denyCommitOnce(
    commit,
    'comment-guard',
    `${POLICY}\nThis commit adds the following comments:\n${listing(found)}\n` +
      'Before committing, judge the scope with /no-comments (the comment-reaper agent). ' +
      'Only if you have confirmed that every one is an exception, committing again with the same content goes through.',
  );
}

function addedComments(path: string, before: string, after: string): string[] {
  const existing = new Set(commentLines(path, before).map((l) => l.trim()));
  return commentLines(path, after).filter((l) => !existing.has(l.trim()));
}

function addedInDiff(diff: string): { path: string; line: string }[] {
  const lines = diffLines(diff);
  const removed = new Set(lines.filter((l) => l.kind === 'removed').map((l) => `${l.path}\n${l.text.trim()}`));
  return lines
    .filter((l) => l.kind === 'added' && !removed.has(`${l.path}\n${l.text.trim()}`))
    .filter((l) => commentLines(l.path, l.text).length > 0)
    .map((l) => ({ path: l.path, line: l.text }));
}

function listing(entries: { path: string; line: string }[]): string {
  const shown = entries.slice(0, MAX_LISTED).map((e) => `  ${e.path}: ${e.line.trim()}`);
  if (entries.length > MAX_LISTED) shown.push(`  ...and ${entries.length - MAX_LISTED} more lines`);
  return shown.join('\n');
}

function commentLines(path: string, text: string): string[] {
  const syntax = SYNTAX[extname(path)];
  if (!syntax) return [];
  return text.split('\n').filter((raw) => {
    const line = raw.trim();
    if (!line || ALWAYS_OK.test(line)) return false;
    return syntax.line.test(line) || (syntax.trailing && hasTrailingComment(line, syntax.singleQuoteIsString));
  });
}

function hasTrailingComment(line: string, singleQuoteIsString: boolean): boolean {
  let quote: string | null = null;
  for (let i = 0; i < line.length; i++) {
    const c = line[i];
    if (quote) {
      if (c === '\\') i++;
      else if (c === quote) quote = null;
      continue;
    }
    if (c === '"' || c === '`' || (c === "'" && singleQuoteIsString)) quote = c;
    else if (c === '/' && line[i + 1] === '/' && i > 0 && /\s/.test(line[i - 1])) return true;
  }
  return false;
}

const mode = process.argv[2];
const input = readHookInput<HookInput>();
if (mode === 'post-edit') postEdit(input);
else if (mode === 'pre-commit') preCommit(input);
