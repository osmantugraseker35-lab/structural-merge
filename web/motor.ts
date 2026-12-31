import { Language, Parser, type TreeCursor } from 'web-tree-sitter';

/** 0 ortak atada da var, 1 bizim, 2 onların, 3 ikisinin. */
export type Span = [side: number, text: string];
export type Piece = Span | { sol: string; sag: string };

export interface Result {
  satir: Piece[];
  agac: Piece[];
  yol: 'agac' | 'satir';
  neden: 'Clean' | 'Syntax' | 'Check' | 'Larger' | null;
  sol: Span[];
  sag: Span[];
}

export const LANGS = {
  typescript: 'tree-sitter-typescript.wasm',
  tsx: 'tree-sitter-tsx.wasm',
  javascript: 'tree-sitter-javascript.wasm',
  python: 'tree-sitter-python.wasm',
  java: 'tree-sitter-java.wasm',
  csharp: 'tree-sitter-c_sharp.wasm',
  go: 'tree-sitter-go.wasm',
  rust: 'tree-sitter-rust.wasm',
  json: 'tree-sitter-json.wasm',
} as const;

export type LangName = keyof typeof LANGS;

interface Core {
  memory: WebAssembly.Memory;
  girdi(length: number): number;
  cikti(): number;
  cikti_boyu(): number;
  turler(): void;
  alanlar(): void;
  birlestir(): void;
}

type Load = (file: string) => Promise<Uint8Array<ArrayBuffer>>;

/** Birleştirme Rust'ta, ayrıştırma web-tree-sitter'da. İkisi birbirinin belleğine yazar. */
export class Engine {
  #core: Core;
  #parser: Parser;
  #load: Load;
  #langs = new Map<LangName, Promise<Language>>();
  #current: LangName | undefined;

  private constructor(core: Core, parser: Parser, load: Load) {
    this.#core = core;
    this.#parser = parser;
    this.#load = load;
  }

  static async start(load: Load): Promise<Engine> {
    const [core, runtime] = await Promise.all([load('kaynak_tarayici.wasm'), load('web-tree-sitter.wasm')]);
    await Parser.init({ wasmBinary: runtime });
    let engine: Engine | undefined;
    const ayristir = (at: number, length: number) => (engine ? engine.#parse(at, length) : 0);
    const { instance } = await WebAssembly.instantiate(core, { sayfa: { ayristir } });
    engine = new Engine(instance.exports as unknown as Core, new Parser(), load);
    return engine;
  }

  async merge(lang: LangName, base: string, left: string, right: string): Promise<Result> {
    await this.#use(lang);
    this.#send([lang, base, left, right]);
    this.#core.birlestir();
    const bytes = new Uint8Array(this.#core.memory.buffer, this.#core.cikti(), this.#core.cikti_boyu());
    return JSON.parse(new TextDecoder().decode(bytes));
  }

  async #use(name: LangName) {
    let loading = this.#langs.get(name);
    if (!loading) {
      loading = this.#load(LANGS[name]).then((bytes) => Language.load(bytes));
      loading.catch(() => this.#langs.delete(name));
      this.#langs.set(name, loading);
    }
    const lang = await loading;
    if (this.#current === name) return;
    this.#parser.setLanguage(lang);
    this.#send(Array.from({ length: lang.nodeTypeCount }, (_, id) => lang.nodeTypeForId(id) ?? ''));
    this.#core.turler();
    this.#send(Array.from({ length: lang.fieldCount + 1 }, (_, id) => (id && lang.fieldNameForId(id)) || ''));
    this.#core.alanlar();
    this.#current = name;
  }

  #send(texts: string[]) {
    const bytes = new TextEncoder().encode(texts.map((text) => text.replaceAll('\0', '\ufffd')).join('\0'));
    // Yer ayrılırken bellek büyürse eski `buffer` boşa düşer.
    const place = this.#core.girdi(bytes.length);
    new Uint8Array(this.#core.memory.buffer, place, bytes.length).set(bytes);
  }

  #parse(at: number, length: number): number {
    const text = new TextDecoder('utf-8', { ignoreBOM: true }).decode(new Uint8Array(this.#core.memory.buffer, at, length));
    const tree = this.#parser.parse(text);
    if (!tree) return 0;
    try {
      if (tree.rootNode.hasError) return 0;
      const numbers: number[] = [];
      const cursor = tree.walk();
      write(cursor, numbers);
      cursor.delete();
      const place = this.#core.girdi(numbers.length * 4);
      new Uint8Array(this.#core.memory.buffer, place, numbers.length * 4).set(new Uint8Array(new Uint32Array(numbers).buffer));
      return 1;
    } finally {
      tree.delete();
    }
  }
}

function write(cursor: TreeCursor, out: number[]) {
  const flags = (cursor.nodeIsNamed ? 1 : 0) | (cursor.currentNode.isExtra ? 2 : 0);
  out.push(cursor.nodeTypeId, cursor.currentFieldId, cursor.startIndex, cursor.endIndex, flags, 0);
  const count = out.length - 1;
  if (!cursor.gotoFirstChild()) return;
  do {
    out[count]! += 1;
    write(cursor, out);
  } while (cursor.gotoNextSibling());
  cursor.gotoParent();
}
