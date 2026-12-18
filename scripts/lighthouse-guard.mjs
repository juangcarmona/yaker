#!/usr/bin/env node
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';

const mode = process.argv[2];
const branchPattern = new RegExp("^(feat|fix|docs|refactor|test|chore|build|ci|perf|revert)/[1-9]\\d*-[a-z0-9]+(?:-[a-z0-9]+)*$", 'u');
function fail(message) { console.error(message); process.exit(1); }
function branch() {
  try { return execFileSync('git', ['branch', '--show-current'], { encoding: 'utf8' }).trim(); }
  catch { return ''; }
}
const harnesses = 'claude|anthropic|openai|codex|chatgpt|copilot|cursor|gemini|devin|aider|windsurf|codeium|jules';
const signatures = [
  new RegExp('^\\s*co-authored-by:[^\\n]*(?:' + harnesses + ')', 'imu'),
  new RegExp('generated\\s+(?:with|by|using)\\s+\\[?(?:' + harnesses + ')', 'iu'),
  /🤖[^\n]*(?:generated|claude|codex|copilot)/iu,
];
function signature(text) {
  for (const pattern of signatures) {
    const match = text.match(pattern);
    if (match) return match[0].trim();
  }
  return null;
}
function rejectSignature(text, where) {
  const found = signature(text);
  if (found) fail(where + ' contains an agent harness signature: "' + found + '". Remove it; authorship belongs to the human who submits the change.');
}
if (mode === 'commit-msg') {
  const file = process.argv[3];
  if (!file) fail('Usage: lighthouse-guard commit-msg <message-file>');
  const raw = readFileSync(file, 'utf8');
  const scissors = raw.search(/^# -+ >8 -+$/mu);
  const lines = (scissors === -1 ? raw : raw.slice(0, scissors)).split('\n').filter((line) => !line.startsWith('#'));
  const message = lines.find((line) => line.trim())?.trim() ?? '';
  if (!/^(?:feat|fix|docs|refactor|test|chore|build|ci|perf|revert)(?:\([^)]+\))?!?: .+/u.test(message)) fail('Commit message must follow Conventional Commits.');
  rejectSignature(lines.join('\n'), 'Commit message');
} else if (mode === 'signature') {
  const file = process.argv[3];
  rejectSignature(file ? readFileSync(file, 'utf8') : process.env.LIGHTHOUSE_TEXT ?? '', file ?? 'Text');
} else if (mode === 'branch' || mode === 'verify') {
  const current = branch();
  if (current && !['main', 'master'].includes(current) && !branchPattern.test(current)) fail('Branch ' + current + ' does not match ' + branchPattern.source + '.');
} else fail('Usage: lighthouse-guard <commit-msg|signature|branch|verify>');
