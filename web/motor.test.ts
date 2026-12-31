import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { type Piece, Engine } from './motor.ts';
import { SAMPLES } from './ornekler.ts';
import { places } from './yerler.ts';

const engine = await Engine.start(async (file) => new Uint8Array(await readFile(places[file]!)));
const text = (pieces: Piece[]) => pieces.map((piece) => (Array.isArray(piece) ? piece[1] : `<${piece.sol}|${piece.sag}>`)).join('');
const conflicts = (pieces: Piece[]) => pieces.filter((piece) => !Array.isArray(piece)).length;

for (const { name, lang, base, left, right } of SAMPLES) {
  test(name, async () => {
    const result = await engine.merge(lang, base, left, right);
    assert.equal(result.yol, 'agac');
    assert.ok(conflicts(result.satir) > 0);
    assert.equal(conflicts(result.agac), name === 'Gerçek çakışma' ? 1 : 0);
    assert.equal(text(result.sol), left);
    assert.equal(text(result.sag), right);
  });
}

test('renkler', async () => {
  const { agac } = await engine.merge('javascript', 'f(ş, 2);\n', 'f(ğ, 2); // 😀\n', 'f(ş, 3); // 😀\n');
  assert.deepEqual(agac, [[0, 'f('], [1, 'ğ'], [0, ', '], [2, '3'], [0, ');'], [3, ' // 😀'], [0, '\n']]);
});

test('eklenen parça kendi parantezini ve virgülünü alır', async () => {
  const base = 'import { a } from "x";\n\nfunction bir() {\n  a();\n}\n';
  const left = base.replace('{ a }', '{ a, b }') + '\nfunction iki() {\n  b();\n}\n';
  const right = base.replace('{ a }', '{ a, c }') + '\nfunction uc() {\n  c();\n}\n';
  const { agac } = await engine.merge('javascript', base, left, right);
  const of = (side: number) => agac.filter((piece) => Array.isArray(piece) && piece[0] === side).map((piece) => (piece as [number, string])[1].trim());
  assert.deepEqual(of(1), [', b', 'function iki() {\n  b();\n}']);
  assert.deepEqual(of(2), [', c', 'function uc() {\n  c();\n}']);
});

test('bozuk sözdizimi', async () => {
  const { yol, neden } = await engine.merge('javascript', 'f(1);\n', 'f(2;\n', 'f(3);\n');
  assert.deepEqual([yol, neden], ['satir', 'Syntax']);
});
