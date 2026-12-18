#!/usr/bin/env node
// Check for ProductShape citations in OpenSpec changes.
// Product and code run at different speeds, so divergence is reported and never blocks
// delivery. A stale citation (PRODUCT061) means the product changed after a specification
// was written. An unresolved one (PRODUCT060) means the product no longer defines the ID,
// or the ID is mistyped. Other defects in the document itself, such as a missing scope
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

const unresolvedCode = 'PRODUCT060';
const problems = report.diagnostics.filter((item) => item.severity === 'error' && item.code !== unresolvedCode);
for (const item of problems) {
  console.error(`error ${item.code} ${item.file ?? ''}${item.line ? `:${item.line}` : ''}: ${item.message}`);
}

function warn(cite, title, text) {
  console.warn(`warning ${title.toLowerCase()} ${cite.id} cited in ${cite.source}:${cite.line}`);
  if (process.env.GITHUB_ACTIONS === 'true') {
    console.log(`::warning file=${cite.source},line=${cite.line},title=${title}::${cite.id} ${text} Delivery is not blocked.`);
  }
}

const stale = report.citations.filter((cite) => cite.status === 'stale');
for (const cite of stale) warn(cite, 'Stale', 'changed after this citation was recorded.');
if (stale.length > 0) {
  console.warn('The product changed after these specifications were written. Delivery is not blocked.');
  console.warn('When convenient, read each artifact with `prodshape context <ID>`, adjust the specification if it no longer holds,');
  console.warn('then replace the digest with the one from `prodshape inspect <ID>`.');
}

const unresolved = report.citations.filter((cite) => cite.status === 'unresolved');
for (const cite of unresolved) warn(cite, 'Unresolved', 'is not defined in the product, or its ID is mistyped.');
if (unresolved.length > 0) {
  console.warn('The product may have removed these artifacts. Check the spelling, then decide with the product owner');
  console.warn('whether the specification still has a basis. Delivery is not blocked.');
}

const { totalDocuments, totalCitations } = report.summary;
if (problems.length > 0) {
  console.error(`citation check failed: ${problems.length} error(s).`);
  process.exit(1);
}
console.log(`citation check passed: ${totalCitations} citation(s) in ${totalDocuments} document(s), ${stale.length} stale.`);
