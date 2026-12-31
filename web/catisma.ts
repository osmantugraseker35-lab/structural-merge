import { LANGS, type LangName } from './motor.ts';

export interface Work {
  lang: LangName;
  left: string;
  base: string;
  right: string;
}

const ENDINGS: Record<string, LangName> = {
  ts: 'typescript', mts: 'typescript', cts: 'typescript', tsx: 'tsx', js: 'javascript', mjs: 'javascript', cjs: 'javascript', jsx: 'javascript',
  py: 'python', java: 'java', cs: 'csharp', go: 'go', rs: 'rust', json: 'json',
};

export const langOf = (name: string): LangName | undefined => ENDINGS[name.split('.').at(-1)!.toLowerCase()];

/** Git'in çakışma işaretleriyle bıraktığı dosyayı üç sürüme ayırır. */
export function sides(text: string): Omit<Work, 'lang'> {
  const out = { left: '', base: '', right: '' };
  let part: keyof typeof out | null = null;
  let [count, bases] = [0, 0];
  for (const line of text.match(/[^\n]*\n|[^\n]+$/g) ?? []) {
    if (part === null && /^<{7}(?: |\r?\n)/.test(line)) [part, count] = ['left', count + 1];
    else if (part === 'left' && /^\|{7}(?: |\r?\n)/.test(line)) [part, bases] = ['base', bases + 1];
    else if ((part === 'left' || part === 'base') && /^={7}\r?\n/.test(line)) part = 'right';
    else if (part === 'right' && /^>{7}(?: |\r?\n|$)/.test(line)) part = null;
    else if (part) out[part] += line;
    else for (const side of ['left', 'base', 'right'] as const) out[side] += line;
  }
  if (count === 0) throw new Error('Dosyada çakışma işareti (<<<<<<<) yok. Üç sürümü ayrı ayrı açmak için başlıklarının yanındaki “Dosya aç” düğmelerini kullan.');
  if (part) throw new Error('Dosyadaki son çakışma kapanmıyor, >>>>>>> satırı eksik.');
  if (bases < count) throw new Error('Dosyada ortak ata yok. Önce “git checkout --conflict=diff3 dosya” çalıştır, sonra dosyayı yeniden aç.');
  return out;
}

export function read(text: string, name: string, lang: LangName): Work {
  if (name.endsWith('.kaynak.json')) {
    const work = JSON.parse(text) as Work;
    if (!(work.lang in LANGS) || [work.left, work.base, work.right].some((each) => typeof each !== 'string')) throw new Error('Bu dosya kaynak kaydı değil.');
    return work;
  }
  return { lang: langOf(name) ?? lang, ...sides(text) };
}

export function write(pieces: ([number, string] | { sol: string; sag: string })[]): string {
  const closed = (text: string) => (text && !text.endsWith('\n') ? `${text}\n` : text);
  return pieces.map((piece) => (Array.isArray(piece) ? piece[1] : `<<<<<<< bizim\n${closed(piece.sol)}=======\n${closed(piece.sag)}>>>>>>> onların\n`)).join('');
}
