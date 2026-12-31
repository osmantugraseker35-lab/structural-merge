import { Engine, LANGS, type LangName, type Piece, type Result, type Span } from './motor.ts';
import { langOf, read, type Work, write } from './catisma.ts';
import { keeper } from './kayitlar.ts';
import { SAMPLES } from './ornekler.ts';
import './tema.ts';

const find = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const editors = { left: find<HTMLTextAreaElement>('sol'), base: find<HTMLTextAreaElement>('ata'), right: find<HTMLTextAreaElement>('sag') };
const lang = find<HTMLSelectElement>('dil');
const samples = find('ornekler');

const LABELS: Record<LangName, string> = {
  typescript: 'TypeScript',
  tsx: 'TSX',
  javascript: 'JavaScript',
  python: 'Python',
  java: 'Java',
  csharp: 'C#',
  go: 'Go',
  rust: 'Rust',
  json: 'JSON',
};

for (const name of Object.keys(LANGS) as LangName[]) lang.add(new Option(LABELS[name], name));

const engine = Engine.start(async (file) => {
  const response = await fetch(file);
  if (!response.ok) throw new Error(`${file}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
});

function span([side, text]: Span): Node {
  if (!side) return document.createTextNode(text);
  const mark = document.createElement('mark');
  mark.className = `s${side}`;
  mark.textContent = text;
  return mark;
}

function part(side: 1 | 2, name: string, text: string): HTMLElement {
  const box = document.createElement('div');
  box.className = `taraf s${side}`;
  const label = document.createElement('span');
  label.textContent = name;
  box.append(label, text.replace(/\n$/, '') || ' ');
  return box;
}

function paint(target: HTMLElement, pieces: Piece[]) {
  target.replaceChildren(
    ...pieces.map((piece) => {
      if (Array.isArray(piece)) return span(piece);
      const box = document.createElement('div');
      box.className = 'cakisma';
      box.append(part(1, 'bizim', piece.sol), part(2, 'onların', piece.sag));
      return box;
    }),
  );
}

const count = (pieces: Piece[]) => pieces.filter((piece) => !Array.isArray(piece)).length;
const left = (n: number) => (n ? `${n} çakışma kaldı` : (document.documentElement.lang === "en" ? "No conflicts" : 'Çakışma yok'));

function tell({ agac, neden }: Result): string {
  if (neden === 'Syntax') return `${left(count(agac))}. Sürümlerden birinin sözdizimi bozuk, satır satır birleştirildi.`;
  if (neden === 'Check' || neden === 'Larger') return `${left(count(agac))}. Ağaç daha iyisini bulamadı, satır satır sonuç bırakıldı.`;
  return left(count(agac));
}

function backdrop(area: HTMLTextAreaElement, spans: Span[]) {
  // Sondaki boş satır `pre` içinde yer tutmaz.
  area.previousElementSibling?.replaceChildren(...spans.map(span), ' ');
}

let turn = 0;
/** Ekrandaki sonuç, dosyaya yazılacak hâliyle. */
let merged = '';
let fileName = 'birlesmis.txt';

async function run() {
  const mine = ++turn;
  const { left: ours, base, right: theirs } = editors;
  const texts = [base.value, ours.value, theirs.value] as const;
  backdrop(base, [[0, base.value]]);
  try {
    const result = await (await engine).merge(lang.value as LangName, ...texts);
    if (mine !== turn) return;
    backdrop(ours, result.sol);
    backdrop(theirs, result.sag);
    merged = write(result.agac);
    paint(find('agac'), result.agac);
    paint(find('satir'), result.satir);
    find('agac-durum').textContent = tell(result);
    find('satir-durum').textContent = left(count(result.satir));
  } catch (error) {
    if (mine !== turn) return;
    find('agac-durum').textContent = `Çalışmadı: ${error instanceof Error ? error.message : error}. Sayfayı yenileyin.`;
  }
}

for (const sample of SAMPLES) {
  const button = document.createElement('button');
  button.type = 'button';
  button.textContent = sample.name;
  button.addEventListener('click', () => kept.leave(() => {
    open(sample);
    kept.forget();
  }));
  samples.append(button);
}

function choose(name: string | undefined) {
  for (const button of samples.children) button.setAttribute('aria-pressed', String(button.textContent === name));
}

function open(sample: Work & { name?: string }) {
  editors.left.value = sample.left;
  editors.base.value = sample.base;
  editors.right.value = sample.right;
  lang.value = sample.lang;
  choose(sample.name);
  void run();
}

let waiting: ReturnType<typeof setTimeout> | undefined;
for (const area of Object.values(editors)) {
  area.addEventListener('input', () => {
    choose(undefined);
    // Yazılan harf beklemeden görünsün, renkler hesapla gelsin.
    backdrop(area, [[0, area.value]]);
    clearTimeout(waiting);
    waiting = setTimeout(run, 120);
  });
}
lang.addEventListener('change', run);

const work = (): Work => ({ lang: lang.value as LangName, left: editors.left.value, base: editors.base.value, right: editors.right.value });
const kept = keeper<Work>({
  key: 'kaynak',
  extension: '.kaynak.json',
  accept: '',
  suggest: document.documentElement.lang === 'en' ? 'conflict' : 'çakışma',
  current: work,
  open: (opened, name) => {
    fileName = name.includes('.') && !name.endsWith('.kaynak.json') ? name : 'birlesmis.txt';
    open(opened);
  },
  toFile: (value) => JSON.stringify(value),
  fromFile: (text, name) => read(text, name, lang.value as LangName),
});

const picker = find<HTMLInputElement>('tek-dosya');
let wanted: keyof typeof editors = 'left';
const conflicted = document.createElement('button');
conflicted.type = 'button';
conflicted.textContent = (document.documentElement.lang === "en" ? "Open conflicted file" : 'Çakışmalı dosyayı aç');
conflicted.addEventListener('click', () => kept.pick());
find('dosyalar').append(conflicted, ...kept.buttons);
for (const button of find('dosyalar').children) button.classList.add('kutu');

const sideOf = { sol: 'left', ata: 'base', sag: 'right' } as const;
for (const button of document.querySelectorAll<HTMLButtonElement>('[data-ac]')) {
  button.addEventListener('click', () => {
    wanted = sideOf[button.dataset.ac as keyof typeof sideOf];
    picker.click();
  });
}
picker.addEventListener('change', async () => {
  const file = picker.files?.[0];
  picker.value = '';
  if (!file) return;
  editors[wanted].value = await file.text();
  lang.value = langOf(file.name) ?? lang.value;
  fileName = file.name;
  choose(undefined);
  void run();
});

const copy = find<HTMLButtonElement>('kopyala');
copy.addEventListener('click', async () => {
  try {
    await navigator.clipboard.writeText(merged);
    copy.textContent = (document.documentElement.lang === "en" ? "Copied" : 'Kopyalandı');
  } catch {
    copy.textContent = (document.documentElement.lang === "en" ? "Copy failed" : 'Kopyalanamadı');
  }
  setTimeout(() => (copy.textContent = 'Sonucu kopyala'), 1500);
});
find('indir').addEventListener('click', () => {
  const link = document.createElement('a');
  link.href = URL.createObjectURL(new Blob([merged], { type: 'text/plain' }));
  link.download = fileName;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
});

open(SAMPLES[0]!);
kept.forget();
