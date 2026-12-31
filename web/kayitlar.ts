/** Adıyla kaydetme, listeden ve dosyadan açma. Kayıtlar tarayıcıda durur. */

export interface KeeperOptions<T> {
  /** Depodaki anahtarların başı, sayfanın adı. */
  key: string;
  /** İnen dosyanın uzantısı ve açılabilen dosyalar. */
  extension: string;
  accept: string;
  suggest: string;
  current: () => T;
  open: (value: T, name: string) => void;
  toFile: (value: T) => string;
  /** Dosya uygun değilse nedenini söyleyen bir hata atar. */
  fromFile: (text: string, name: string) => T;
}

interface Kept<T> {
  name: string;
  time: number;
  value: T;
}

export interface Keeper {
  /** Sayfanın çubuğuna konacak Kaydet ve Aç düğmeleri. */
  buttons: HTMLButtonElement[];
  /** Başka bir şey açılmadan önce çağrılır, kaydedilmemiş iş varsa sorar. */
  leave: (next: () => void) => void;
  /** Bilgisayardan dosya seçtirir. */
  pick: () => void;
  /** Ekrandaki artık bir kayıt değil: örnek ya da yeni sayfa açıldı. */
  forget: () => void;
}

function button(text: string, run: () => void, className = ''): HTMLButtonElement {
  const element = document.createElement('button');
  element.type = 'button';
  element.textContent = text;
  element.className = className;
  element.addEventListener('click', run);
  return element;
}

function make<K extends keyof HTMLElementTagNameMap>(tag: K, ...children: (Node | string)[]): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  element.append(...children);
  return element;
}

const row = (...children: Node[]) => {
  const element = make('div', ...children);
  element.className = 'kayit-dugmeleri';
  return element;
};

export function keeper<T>({ key, extension, accept, suggest, current, open, toFile, fromFile }: KeeperOptions<T>): Keeper {
  const english = document.documentElement.lang === 'en';
  const prefix = `${key}-kayit:`;
  let name: string | null = null;
  /** Açılan ya da kaydedilen son hâl. Ekrandaki bundan farklıysa kaydedilmemiştir. */
  let settled: string | null = null;
  const now = () => JSON.stringify(current());

  const list = (): Kept<T>[] => {
    const found: Kept<T>[] = [];
    try {
      for (const entry of Object.keys(localStorage).filter((item) => item.startsWith(prefix))) {
        const { time, value } = JSON.parse(localStorage.getItem(entry)!) as Kept<T>;
        found.push({ name: entry.slice(prefix.length), time, value });
      }
    } catch {
      // Depolama kapalıysa liste boş kalır, dosyalar yine açılır.
    }
    return found.sort((a, b) => b.time - a.time);
  };
  const put = (as: string) => {
    try {
      localStorage.setItem(prefix + as, JSON.stringify({ time: Date.now(), value: current() }));
    } catch {
      throw new Error((english ? 'Your browser could not save this item. You can download it as a file.' : 'Tarayıcı kaydedemedi. Dosya olarak indirebilirsin.'));
    }
    name = as;
    settled = now();
    saveButton.textContent = (english ? 'Saved' : 'Kaydedildi');
    setTimeout(() => (saveButton.textContent = (english ? 'Save' : 'Kaydet')), 1500);
  };
  const free = () => {
    const taken = new Set(list().map((item) => item.name));
    let result = suggest;
    for (let at = 2; taken.has(result); at++) result = `${suggest} ${at}`;
    return result;
  };

  const show = (title: string, ...children: Node[]) => {
    document.querySelector('dialog.kayitlar')?.remove();
    const dialog = make('dialog', make('h2', title), ...children);
    dialog.className = 'kayitlar';
    dialog.addEventListener('close', () => dialog.remove());
    document.body.append(dialog);
    dialog.showModal();
    return () => dialog.close();
  };
  const download = () => {
    const link = document.createElement('a');
    link.href = URL.createObjectURL(new Blob([toFile(current())], { type: 'text/plain' }));
    link.download = `${(name ?? suggest).replaceAll(/[\\/:*?"<>|]/g, '-')}${extension}`;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  };

  const askName = (after?: () => void) => {
    const input = make('input');
    input.value = name ?? free();
    input.required = true;
    input.maxLength = 80;
    const problem = make('p');
    problem.setAttribute('role', 'alert');
    const submit = button((english ? 'Save' : 'Kaydet'), () => {}, 'asil');
    submit.type = 'submit';
    const taken = new Set(list().map((item) => item.name));
    const look = () => {
      problem.textContent = taken.has(input.value.trim()) && input.value.trim() !== name ? (english ? 'Saving will overwrite the existing item with this name.' : 'Bu adda bir kayıt var, onun yerine geçer.') : '';
    };
    input.addEventListener('input', look);
    const form = make('form', make('label', (english ? 'Name ' : 'Adı '), input), problem, row(submit, button((english ? 'Cancel' : 'Vazgeç'), () => close()), button((english ? 'Download as a file' : 'Dosya olarak indir'), download)));
    form.addEventListener('submit', (event) => {
      event.preventDefault();
      if (!input.value.trim()) return;
      try {
        put(input.value.trim());
        close();
        after?.();
      } catch (error) {
        problem.textContent = (error as Error).message;
      }
    });
    const close = show((english ? 'Save' : 'Kaydet'), form, make('p', (english ? 'Saved in this browser only. Nothing is uploaded.' : 'Bu tarayıcıda saklanır, hiçbir yere gönderilmez.')));
    input.select();
  };
  const save = (after?: () => void) => {
    if (name === null) return askName(after);
    try {
      put(name);
      after?.();
    } catch {
      askName(after);
    }
  };

  const leave = (next: () => void) => {
    if (now() === settled) return next();
    const close = show(
      (english ? 'Save changes?' : 'Yazdığını kaydedelim mi?'),
      make('p', (english ? 'Unsaved changes will be lost.' : 'Kaydetmezsen geri gelmez.')),
      row(
        button((english ? 'Save' : 'Kaydet'), () => (close(), save(next)), 'asil'),
        button((english ? 'Discard changes' : 'Kaydetme'), () => (close(), next())),
        button((english ? 'Cancel' : 'Vazgeç'), () => close()),
      ),
    );
  };
  const settle = (as: string | null) => {
    name = as;
    settled = now();
  };

  const picker = make('input');
  picker.type = 'file';
  picker.accept = accept;
  picker.hidden = true;
  const openFile = async (file: File | undefined) => {
    if (!file) return;
    let value: T;
    try {
      value = fromFile(await file.text(), file.name);
    } catch (error) {
      const close = show((english ? 'Could not open file' : 'Dosya açılamadı'), make('p', (error as Error).message), row(button((english ? 'Close' : 'Kapat'), () => close())));
      return;
    }
    leave(() => {
      open(value, file.name);
      settle(null);
    });
  };
  picker.addEventListener('change', () => {
    void openFile(picker.files?.[0]);
    picker.value = '';
  });
  document.body.append(picker);
  document.addEventListener('dragover', (event) => event.dataTransfer?.types.includes('Files') && event.preventDefault());
  document.addEventListener('drop', (event) => {
    if (!event.dataTransfer?.files.length) return;
    event.preventDefault();
    void openFile(event.dataTransfer.files[0]);
  });

  const askOpen = () => {
    const items = list();
    const lines = items.map((item) => {
      const when = new Date(item.time).toLocaleString(english ? 'en' : 'tr', { dateStyle: 'medium', timeStyle: 'short', ...(english ? {} : { timeZone: 'Europe/Istanbul' }) });
      const remove = button((english ? 'Delete' : 'Sil'), () => {
        if (remove.textContent === (english ? 'Delete' : 'Sil')) {
          remove.textContent = (english ? 'Confirm deletion' : 'Silinsin mi?');
          return;
        }
        localStorage.removeItem(prefix + item.name);
        if (item.name === name) name = null;
        close();
        askOpen();
      });
      const choose = button((english ? 'Open' : 'Aç'), () => {
        close();
        leave(() => {
          open(item.value, item.name);
          settle(item.name);
        });
      }, 'asil');
      return make('li', make('span', make('b', item.name), make('small', when)), row(choose, remove));
    });
    const close = show(
      (english ? 'Open' : 'Aç'),
      lines.length > 0 ? make('ul', ...lines) : make('p', (english ? 'No saved items yet. Select Save to keep your work here.' : 'Daha kaydettiğin bir şey yok. “Kaydet” ile sakladıkların burada durur.')),
      row(
        button((english ? 'Open a local file' : 'Bilgisayardan dosya aç'), () => (close(), picker.click())),
        button((english ? 'Close' : 'Kapat'), () => close()),
      ),
    );
  };

  const saveButton = button((english ? 'Save' : 'Kaydet'), () => save());
  saveButton.title = 'Ctrl+S';
  document.addEventListener('keydown', (event) => {
    if (!(event.ctrlKey || event.metaKey) || event.altKey || event.key.toLowerCase() !== 's') return;
    event.preventDefault();
    if (!document.querySelector('dialog[open]')) save();
  });
  return { buttons: [saveButton, button((english ? 'Open' : 'Aç'), askOpen)], leave, pick: () => picker.click(), forget: () => settle(null) };
}
