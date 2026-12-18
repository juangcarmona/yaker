#!/usr/bin/env node
// Gate for ProductShape citations in OpenSpec changes.
// ProductShape reports a stale citation (PRODUCT061) as a warning. This gate makes it
// blocking for current changes without turning every other warning into an error, which
// `validation.warnings-as-errors: true` would do. Archived changes are not scanned:
// their history cannot be edited. Run it with `npm run citations` so the pinned
// `openspec` binary is on PATH.
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const packageDir = join(root, 'node_modules', '@prodshape', 'cli');
const { bin } = JSON.parse(readFileSync(join(packageDir, 'package.json'), 'utf8'));
const entry = join(packageDir, typeof bin === 'string' ? bin : bin.prodshape);

const run = spawnSync(
  process.execPath,
  [entry, 'citations', 'verify', '--provider', 'openspec', '--format', 'json'],
  { cwd: root, encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 },
);

let report;
try {
  report = JSON.parse(run.stdout);
} catch {
  console.error('prodshape did not return a citation report.');
  console.error(run.stderr || run.stdout);
  process.exit(2);
}

const problems = report.diagnostics.filter((item) => item.severity === 'error');
for (const item of problems) {
  console.error(`error ${item.code} ${item.file ?? ''}${item.line ? `:${item.line}` : ''}: ${item.message}`);
}

const stale = report.citations.filter((cite) => cite.status === 'stale');
for (const cite of stale) {
  console.error(`stale ${cite.id} cited in ${cite.source}:${cite.line}`);
}
if (stale.length > 0) {
  console.error('The canonical text changed after these citations were recorded.');
  console.error('Re-read each artifact with `prodshape context <ID>`, update the downstream text if it no longer holds,');
  console.error('then replace the digest with the one from `prodshape inspect <ID>`.');
}

const { totalDocuments, totalCitations } = report.summary;
if (problems.length > 0 || stale.length > 0 || run.status !== 0) {
  console.error(`citation gate failed: ${problems.length} error(s), ${stale.length} stale citation(s) in current changes.`);
  process.exit(1);
}
console.log(`citation gate passed: ${totalCitations} citation(s) in ${totalDocuments} document(s).`);
