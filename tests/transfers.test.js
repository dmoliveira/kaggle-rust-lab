'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { connections, precision, compare } = require('../docs/assets/transfers.js');

const close = (x, y) => assert.ok(Math.abs(x - y) < 1e-13, [x, y].join(' vs '));

test('A shared stop can switch columns', () => {
  for (const joined of [false, true]) {
    const loose = connections(joined, false);
    for (const role of [0, 1]) assert.equal(new Set(loose.legs.map(e => e[role])).size, 6);
    assert.deepEqual(loose.shared, joined ? ['B', 'C', 'D', 'F'] : ['B', 'C', 'F']);
    assert.equal(new Set(loose.folds).size, 3);
    const safe = connections(joined, true);
    assert.equal(safe.count, joined ? 2 : 3);
    assert.deepEqual(safe.shared, []);
    assert.deepEqual(safe.folds, joined ? [0, 0, 0, 0, 0, 1] : [0, 0, 0, 1, 1, 2]);
  }
});

test('A mixed tie is independent of row order', () => {
  for (const y of [[1, 0], [0, 1]]) {
    for (const s of [[20, 20], [-0, 0]]) close(precision(y, s, [1, 1]).value, 0.5);
  }
  close(precision([1, 0], [20, 20], [3, 2]).value, 0.6);
  assert.equal(precision([1, 0], [20, 20], [0, 2]).value, null);
  assert.throws(() => precision([1], [NaN], [1]), RangeError);
  assert.throws(() => precision([1], [1], [-1]), RangeError);
  assert.throws(() => precision([0, 1], [0], [1]), RangeError);
  assert.throws(() => compare([0, 1, 2]), RangeError);
});

test('A complete draw and a doubled network reverse the ranking', () => {
  const original = compare([1, 2, 3]);
  close(original.first.value, 11 / 12);
  close(original.second.value, 29 / 36);
  assert.deepEqual(original.second.steps[1], { score: 65, total: 3, hits: 2, added: 1 });
  const again = compare([1, 2, 2]);
  close(again.first.value, 5 / 6);
  close(again.second.value, 71 / 80);
  assert.equal(compare([3, 3, 3]).delta, null);
});

test('Check all 27 ordered draws against explicit row copies', () => {
  const blocks = [[], [[1, 90, 65], [0, 40, 65], [1, 80, 45]], [[1, 45, 92], [0, 75, 25]], [[0, 35, 35]]];
  function exact(rows, col) {
    const hits = rows.filter(r => r[0]);
    if (!hits.length) return null;
    const ratios = hits.map(r => {
      const kept = rows.filter(t => t[col] >= r[col]);
      return kept.filter(t => t[0]).length / kept.length;
    });
    return ratios.reduce((a, b) => a + b, 0) / hits.length;
  }
  const tally = { first: 0, second: 0, undefined: 0 };
  for (let i = 0; i < 27; i++) {
    const ids = [i % 3 + 1, Math.floor(i / 3) % 3 + 1, Math.floor(i / 9) + 1];
    const r = compare(ids);
    const copies = ids.flatMap(j => blocks[j]);
    const first = exact(copies, 1);
    const second = exact(copies, 2);
    if (first === null) {
      assert.deepEqual(ids, [3, 3, 3]);
      assert.equal(r.first.value, null);
      assert.equal(r.second.value, null);
      tally.undefined++;
    } else {
      close(r.first.value, first);
      close(r.second.value, second);
      close(r.delta, first - second);
      tally[first > second ? 'first' : 'second']++;
    }
  }
  assert.deepEqual(tally, { first: 16, second: 10, undefined: 1 });
});
