import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { langOf, read, sides, write } from './catisma.ts';

test("git'in diff3 dosyasından üç sürüm geri çıkar", () => {
  const folder = mkdtempSync(join(tmpdir(), 'kaynak-'));
  const versions = { left: 'bir\niki A\nüç\ndört\nbeş\nsol\n', base: 'bir\niki\nüç\ndört\nbeş\n', right: 'bir\niki B\nüç\ndört\nbeş\nsağ\n' };
  const paths = Object.entries(versions).map(([name, text]) => {
    writeFileSync(join(folder, name), text);
    return join(folder, name);
  });
  let conflicted = '';
  try {
    execFileSync('git', ['merge-file', '-p', '--diff3', ...paths], { encoding: 'utf8', stdio: 'pipe' });
  } catch (error) {
    conflicted = (error as { stdout: string }).stdout;
  }
  assert.match(conflicted, /^\|{7}/m);
  assert.deepEqual(sides(conflicted), versions);
  assert.throws(() => sides(conflicted.replace(/^\|{7}[^]*?(?=^={7})/gm, '')), /ortak ata/);
  assert.throws(() => sides(versions.base), /çakışma işareti/);
});

test('sonuç git işaretleriyle yazılır, kayıt dosyası geri okunur', () => {
  assert.equal(write([[0, 'a\n'], { sol: 'b\n', sag: 'c' }]), 'a\n<<<<<<< bizim\nb\n=======\nc\n>>>>>>> onların\n');
  const work = { lang: 'go', left: '1', base: '2', right: '3' } as const;
  assert.deepEqual(read(JSON.stringify(work), 'x.kaynak.json', 'json'), work);
  assert.equal(langOf('a/B.TSX'), 'tsx');
});
