/** Sayfanın dili. İlk açılışta İngilizce; seçim değişince sayfa yeniden yüklenir. */
export type Lang = 'en' | 'tr';

const page = typeof document === 'undefined' ? null : document;

// Sayfa dışında (testlerde) Türkçe.
export const lang: Lang = page && page.documentElement.lang !== 'tr' ? 'en' : 'tr';

const savers: (() => void)[] = [];

/** Dil değişince açık iş kaybolmasın: ayrılırken saklanır, dönüşte geri verilir. */
export function carry<T>(key: string, current: () => T): T | null {
  savers.push(() => sessionStorage.setItem(key, JSON.stringify(current())));
  try {
    const kept = sessionStorage.getItem(key);
    sessionStorage.removeItem(key);
    return kept === null ? null : (JSON.parse(kept) as T);
  } catch {
    return null;
  }
}

function change(storage: string): void {
  const next: Lang = lang === 'en' ? 'tr' : 'en';
  const url = new URL(location.href);
  url.searchParams.delete('lang');
  try {
    for (const save of savers) save();
  } catch {
    // Saklanamazsa dil yine değişir.
  }
  try {
    localStorage.setItem(storage, next);
  } catch {
    url.searchParams.set('lang', next);
  }
  if (url.href === location.href) location.reload();
  else location.replace(url);
}

/** `data-t` yazıyı, `data-t-html` içeriği, `data-t-attr="ad:anahtar;..."` nitelikleri doldurur. */
export function translate(words: object): void {
  if (!page) return;
  const get = (key: string) => (words as Record<string, string>)[key]!;
  for (const el of page.querySelectorAll<HTMLElement>('[data-t]')) el.textContent = get(el.dataset['t']!);
  for (const el of page.querySelectorAll<HTMLElement>('[data-t-html]')) el.innerHTML = get(el.dataset['tHtml']!);
  for (const el of page.querySelectorAll<HTMLElement>('[data-t-attr]')) {
    for (const pair of el.dataset['tAttr']!.split(';')) {
      const [name, key] = pair.split(':');
      el.setAttribute(name!, get(key!));
    }
  }
  const button = page.querySelector<HTMLButtonElement>('.dil');
  if (button) {
    button.textContent = lang === 'en' ? 'Türkçe' : 'English';
    button.lang = lang === 'en' ? 'tr' : 'en';
    button.addEventListener('click', () => change(button.dataset['anahtar']!));
    button.hidden = false;
  }
  page.documentElement.classList.add('hazir');
}
