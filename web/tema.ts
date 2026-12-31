/** Açık/koyu tema düğmesi. Seçim yapılmadıysa sistemin ayarı geçerlidir. */
const button = document.querySelector<HTMLButtonElement>('.tema')!;
const system = matchMedia('(prefers-color-scheme: dark)');
const root = document.documentElement;
/** Adres çubuğunun rengi de seçime uysun diye, her etiketin hangi görünüme ait olduğu. */
const bars = [...document.querySelectorAll<HTMLMetaElement>('meta[name="theme-color"]')].map((meta) => ({ meta, dark: meta.media.includes('dark') }));

const dark = () => (root.dataset['tema'] ? root.dataset['tema'] === 'koyu' : system.matches);

function show() {
  button.textContent = dark() ? button.dataset['acik']! : button.dataset['koyu']!;
  if (root.dataset['tema']) for (const bar of bars) bar.meta.media = bar.dark === dark() ? 'all' : 'not all';
}

button.addEventListener('click', () => {
  root.dataset['tema'] = dark() ? 'acik' : 'koyu';
  try {
    localStorage.setItem(button.dataset['anahtar']!, root.dataset['tema']);
  } catch {
    // Depolama kapalıysa seçim sayfa açık kaldıkça geçerli.
  }
  show();
});
system.addEventListener('change', show);
button.hidden = false;
show();

export {};
