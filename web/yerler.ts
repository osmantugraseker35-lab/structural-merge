import { fileURLToPath } from 'node:url';

const here = (path: string) => fileURLToPath(new URL(path, import.meta.url));
const grammar = (folder: string, file = folder) => [`tree-sitter-${file}.wasm`, here(`node_modules/tree-sitter-${folder}/tree-sitter-${file}.wasm`)];

/** Sayfanın istediği wasm dosyaları ve diskteki yerleri. */
export const places: Record<string, string> = Object.fromEntries([
  ['kaynak_tarayici.wasm', here('../target/wasm32-unknown-unknown/tarayici/kaynak_tarayici.wasm')],
  ['web-tree-sitter.wasm', here('node_modules/web-tree-sitter/web-tree-sitter.wasm')],
  grammar('typescript'),
  grammar('typescript', 'tsx'),
  grammar('javascript'),
  grammar('python'),
  grammar('java'),
  grammar('c-sharp', 'c_sharp'),
  grammar('go'),
  grammar('rust'),
  grammar('json'),
]);
