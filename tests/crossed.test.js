'use strict';
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { partition, compare, triples, study } = require('../docs/assets/crossed.js');

test('the joint test holds both labels out of training', () => {
  for (const site of 'ABC') for (const kind of 'XYZ') {
    const { sizes, rows } = partition(site, kind);
    assert.equal(sizes.reduce((a,b) => a+b), 9);
    assert.equal(rows.length, 9);
    for (const r of rows) {
      assert.equal([1,3].includes(r.role), r.name[0] === site);
      assert.equal([2,3].includes(r.role), r.name[1] === kind);
    }
  }
  assert.deepEqual(partition('B', 'Y').sizes, [4, 2, 2, 1]);
  assert.deepEqual(partition('A', 'Z').sizes, [3, 3, 3, 0]);
  assert.deepEqual(partition('A', 'X').sizes, [5, 1, 1, 2]);
});

test('errors pool across sessions before the square root', () => {
  const d = compare('ABC', 'XYZ');
  assert.deepEqual([d.n, d.pairs, d.absolute, d.squared], [9, 7, 22, 80]);
  assert.equal(d.maeGain, 4 / 9);
  assert.equal(d.rmseGain, Math.sqrt(80 / 9) - 2);
  const alt = compare('AAC', 'YZZ');
  assert.deepEqual([alt.n, alt.absolute, alt.squared], [7, 13, 37]);
  assert.equal(alt.maeGain, -1 / 7);
  assert.equal(alt.rmseGain, Math.sqrt(37 / 7) - 2);
  assert.deepEqual(compare('ACA','ZYZ'), alt);
  assert.equal(compare('AAA', 'XXX').n, 18);
});

test('the sparse design preserves permutations, ties and unobserved draws', () => {
  const a = triples('ABC'), b = triples('XYZ');
  assert.equal(new Set(a).size, 27);
  assert.equal(new Set(b).size, 27);
  let n = 0;
  const empty = [];
  for (const x of a) for (const y of b) {
    const r = compare(x, y);
    n += r.n;
    if (r.n === 0) {
      empty.push(x + y);
      assert.deepEqual([r.mae, r.rmse, r.maeGain, r.rmseGain], ['empty','empty',null,null]);
    }
  }
  assert.deepEqual(empty, ['AAAZZZ','CCCXXX']);
  assert.equal(n, 6561);
  assert.deepEqual(study(), {
    matrix: [[217, 9, 63], [0, 0, 15], [0, 0, 423]],
    empty: 2, accepted: 216,
  });
});

test('axis membership, string type and draw length are explicit', () => {
  for (const bad of [['B', 'YY'], ['X', 'A'], [null, 'X'], [['A'], 'Z']]) {
    assert.throws(() => partition(...bad), /Unknown selection/);
  }
  for (const bad of [['BAD', 'XXX'], ['ABC', 'XYZX'], ['ABC', null], ['ABC', 'X Y']]) {
    assert.throws(() => compare(...bad), /Unknown selection/);
  }
});
