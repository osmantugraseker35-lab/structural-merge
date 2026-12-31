import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

import { words } from './metin.ts';

const pages = ['./index.html'].map((path) => readFileSync(new URL(path, import.meta.url), 'utf8'));

test('iki dilin anahtarları aynı ve boş yazı yok', () => {
  assert.deepEqual(Object.keys(words.tr).sort(), Object.keys(words.en).sort());
  for (const set of [words.en, words.tr]) for (const [key, value] of Object.entries(set)) assert.ok(value !== '', key);
});

test('sayfadaki her anahtarın çevirisi var, İngilizce sayfada Türkçe yazı yok', () => {
  for (const page of pages) {
    const keys = [...page.matchAll(/data-t(?:-html)?="([^"]+)"/g)].map((m) => m[1]!);
    for (const [, list] of page.matchAll(/data-t-attr="([^"]+)"/g)) keys.push(...list!.split(';').map((pair) => pair.split(':')[1]!));
    for (const key of keys) assert.ok(key in words.en, key);
    const shown = page.replace(/<(script|style)[\s\S]*?<\/\1>|<button[^>]*class="dil"[^>]*>[^<]*<\/button>|data:image[^"]*|https:[^"]*/g, '');
    assert.doesNotMatch(shown.replace(/<h1[\s\S]*?<\/h1>|<title[^>]*>[^<]*<\/title>/g, ''), /[çğışöüÇĞİŞÖÜ]/);
  }
});

// Sözlüğe girmeden koda yazılmış Türkçe yazı kalmasın.
test('arayüz kodunda Türkçe yazı yalnızca sözlükte', () => {
  for (const path of ['./sayfa.ts', './kayitlar.ts', './catisma.ts', './motor.ts', './tema.ts']) {
    const code = readFileSync(new URL(path, import.meta.url), 'utf8').replace(/\/\*[\s\S]*?\*\/|(^|\s)\/\/.*$/gm, '$1');
    const found = code.match(/(['"`])(?:(?!\1)[^\\\n]|\\.)*?[çğışöüÇĞİŞÖÜ](?:(?!\1)[^\\\n]|\\.)*\1/g);
    assert.equal(found, null, `${path}: ${found?.join(' ')}`);
  }
});
