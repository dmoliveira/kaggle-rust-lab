'use strict';
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { contrasts, coordinates, spectral, sandwich } = require('../docs/assets/references.js');
const near = (a, b) => assert.ok(Math.abs(a - b) < 2e-12, a + ' versus ' + b);
const same = (a, b) => { assert.equal(a.length, b.length); a.forEach((v, i) => near(v, b[i])); };

test('the two endpoints reproduce both Rust kernel centerers', () => {
  const a = contrasts(7), b = contrasts(12);
  same(a.global, [-9, -5, -6, 12, 8]);
  same(a.within, [-2, 2, -9, 9, 0]);
  same(b.within, [-1, 1, -7, 7, 0]);
  same(a.origin, [3, 3]);
  same(b.origin, [4, 3]);
  same(b.global, [-8, -6, -4, 10, 8]);
  assert.deepEqual(a.gram, b.gram);
  assert.deepEqual(a.centered, [[-1, 0], [1, 0], [-2, -1], [2, 1], [0, 0]]);
});

test('raw kernel subtraction agrees at every displayed position', () => {
  const kernel = ([a, b], [x, y]) => a * x + b * y;
  const gram = contrasts(7).gram;
  for (let i = 5; i <= 12; i++) {
    const m = contrasts(i);
    assert.deepEqual(gram, m.gram);
    const rel = m.rows.map(r => kernel(r, [5, 8]) - m.rows.reduce((s, row) => s + kernel(r, row), 0) / 5);
    const avg = rel.reduce((a, b) => a + b) / 5;
    same(m.global, rel.map(v => v - avg));
    same(m.within, rel.map((v, j) => j === 4 ? 0 : (v - rel[j ^ 1]) / 2));
    assert.ok(m.within.every(x => Math.abs(x) <= 10));
  }
  for (const x of [4, 13, 7.5, NaN, '5']) assert.throws(() => contrasts(x), RangeError);
});

test('calibration, square and rotated axes agree with independent Rust outputs', () => {
  const a = Math.log(3);
  for (const factor of [1e-12, 1, 1e12]) {
    const base = coordinates('unchanged', factor);
    same(base.whitened, [1, 0, 1]);
    same(base.vector, [0, 0, 0]);
    const aligned = coordinates('aligned', factor);
    same(aligned.whitened, [2, 1, 2]);
    same(aligned.vector, [a / 2, a / Math.SQRT2, a / 2]);
    near(aligned.length, a);
    const turned = coordinates('turned', factor);
    same(turned.vector, [0.799532800060, -0.892283472188, -0.511850727608]);
    near(turned.log[0] + turned.log[2], Math.log(4 / 3));
    const [x, y, z] = turned.log;
    near(turned.length, Math.hypot(x, y, y, z));
    const sqrt = spectral(turned.reference, Math.sqrt);
    same(sandwich(sqrt, turned.whitened).map(v => v / factor), [4, 0, 1]);
  }
});

test('reject invalid positions and positive-semidefinite boundary cases', () => {
  for (const a of [[1, 1, 1], [1, 2, 1], [0, 0, 0], [0, Infinity, 0], [NaN, 0, 1]]) {
    assert.throws(() => spectral(a, Math.log), RangeError);
  }
  for (const k of ['unknown', '__proto__', 'toString']) assert.throws(() => coordinates(k), RangeError);
  for (const x of [NaN, 0, -1, 3]) assert.throws(() => coordinates('turned', x), RangeError);
  same(spectral([4, 0, 4], Math.sqrt), [2, 0, 2]);
});
