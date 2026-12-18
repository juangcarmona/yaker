import { execFileSync } from 'node:child_process';
import { copyFile, mkdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

const output = join('target', 'pages', 'yaker');
const product = join(output, 'product');
const architecture = join(output, 'architecture');
const brand = join('src', 'brand');
const assets = join(output, 'assets');
const lighthouse = join(assets, 'lighthouse');
const ui = join('node_modules', '@juangcarmona', 'lighthouse-ui');

const revision = execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
execFileSync(process.execPath, [
  join('node_modules', '@prodshape', 'cli', 'dist', 'bin.js'),
  'graph', '--format', 'html', '--product-name', 'YAKER',
], { stdio: 'inherit' });
execFileSync(process.execPath, [
  join('node_modules', '@arcshape', 'cli', 'src', 'bin', 'arcshape.mjs'),
  'site', 'build', '--format', 'interactive', '--out', architecture,
  '--title', 'YAKER Architecture', '--source-ref', revision,
  '--site-base', '/yaker/architecture/',
], { stdio: 'inherit' });

await mkdir(product, { recursive: true });
await mkdir(lighthouse, { recursive: true });
for (const file of ['index.html', 'site.css']) {
  await copyFile(join('src', 'site', file), join(output, file));
}
for (const file of ['favicon.svg', 'yaker-64.png', 'yaker-512.png']) {
  await copyFile(join(brand, file), join(assets, file));
}
for (const file of ['index.css', 'tokens.css', 'components.css', 'LICENSE', 'NOTICE']) {
  await copyFile(join(ui, file), join(lighthouse, file));
}

const theme = await readFile(join(brand, 'theme.css'), 'utf8');
const packageImport = '@import "@juangcarmona/lighthouse-ui";';
if (!theme.includes(packageImport)) {
  throw new Error('Expected the YAKER theme to import Lighthouse UI');
}
await writeFile(join(assets, 'theme.css'), theme.replace(packageImport, '@import "./lighthouse/index.css";'));
await copyFile(join('.product', 'generated', 'explorer.html'), join(product, 'index.html'));
console.log(`GitHub Pages site built in ${output}`);
