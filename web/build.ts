import { copyFileSync, mkdirSync } from 'node:fs';
import { type BuildOptions, build, context } from 'esbuild';
import { places } from './yerler.ts';

const watch = process.argv.includes('--izle');
const options: BuildOptions = {
  entryPoints: ['sayfa.ts', 'sayfa.css'],
  outdir: 'dist',
  bundle: true,
  minify: !watch,
  format: 'esm',
  platform: 'browser',
  target: 'es2023',
  // web-tree-sitter Node'da çalışırken bunları ister.
  external: ['fs/promises', 'module'],
  loader: { '.woff2': 'file' },
};

mkdirSync('dist', { recursive: true });
copyFileSync('index.html', 'dist/index.html');
for (const [name, path] of Object.entries(places)) copyFileSync(path, `dist/${name}`);
await build(options);
if (watch) {
  const { serve } = await context(options);
  const { port } = await serve({ servedir: 'dist', port: 5199, host: '127.0.0.1' });
  console.log(`http://localhost:${port}`);
}
