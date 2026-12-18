#!/usr/bin/env node
// Check for ProductShape citations in OpenSpec changes.
// A stale citation (PRODUCT061) means the product moved after a specification was written.
// Product and code run at different speeds, so this is reported and never blocks delivery.
// Defects in the document itself, such as an unresolved citation or a missing scope
// declaration, still fail. Archived changes are not scanned. Run it with
// `npm run citations` so the pinned `openspec` binary is on PATH.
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
  console.warn(`warning stale ${cite.id} cited in ${cite.source}:${cite.line}`);
  if (process.env.GITHUB_ACTIONS === 'true') {
    console.log(`::warning file=${cite.source},line=${cite.line},title=Product moved::${cite.id} changed after this citation was recorded. Delivery is not blocked.`);
  }
}
if (stale.length > 0) {
  console.warn('The product changed after these specifications were written. Delivery is not blocked.');
  console.warn('When convenient, read each artifact with `prodshape context <ID>`, adjust the specification if it no longer holds,');
  console.warn('then replace the digest with the one from `prodshape inspect <ID>`.');
}

const { totalDocuments, totalCitations } = report.summary;
if (problems.length > 0 || run.status !== 0) {
  console.error(`citation check failed: ${problems.length} error(s), prodshape exit ${run.status}.`);
  process.exit(1);
}
console.log(`citation check passed: ${totalCitations} citation(s) in ${totalDocuments} document(s), ${stale.length} stale.`);
