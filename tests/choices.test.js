'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { pack, pairs } = require('../docs/assets/choices.js');

test('the expensive miss erases three small savings', () => {
  const a = pack(1, 100);
  assert.deepEqual(a.fixed.rows.map(r => r.extra), [0, 1, 5, 0, 1]);
  assert.deepEqual(a.ranked.rows.map(r => r.extra), [0, 0, 0, 0, 81]);
  assert.deepEqual([a.fixed.hits, a.ranked.hits, a.delta], [2, 4, 74]);
  assert.equal(pack(1, 26).delta, 0);
  assert.equal(pack(1, 19).ranked.hits, 5);
  assert.equal(pack(1, 19).fixed.hits, 2);
  assert.equal(pack(1, 100).ranked.rows[3].tried, 'A');
});

test('closed form costs agree at all 306 equal budgets', () => {
  for (let size = 19; size <= 120; size++) {
    for (const k of [1, 2, 3]) {
      const result = pack(k, size);
      const fixed = [0, 48, 27 + Math.min(size, 20), 41][k];
      const ranking = k === 1 ? 22 + size : 41;
      assert.equal(result.fixed.total, fixed);
      assert.equal(result.ranked.total, ranking);
      assert.equal(result.ideal, 41);
      assert.equal(result.attempts, 5 * k);
      assert.equal(result.delta, ranking - fixed);
      assert.equal(result.fixed.hits, [0, 2, size === 19 ? 4 : 3, 5][k]);
      assert.equal(result.ranked.hits, (k === 1 && size > 19) ? 4 : 5);
      for (const [i, order] of ['ACB', 'BCA', 'CBA', 'ABC', 'BCA'].entries()) {
        assert.equal(result.ranked.rows[i].tried, order.slice(0, k));
        assert.equal(result.fixed.rows[i].tried, 'ABC'.slice(0, k));
      }
    }
  }
});

// Reference via average ranks. No per-pair differences enter this calculation.
function twiceAucNumerator(groups) {
  const xs = groups.flatMap(row => row.map((v, j) => ({ v, positive: j < 2 })));
  xs.sort((a, b) => a.v - b.v);
  let twiceSum = 0;
  for (let i = 0; i < xs.length; i++) {
    if (!xs[i].positive) continue;
    const rank = xs.findIndex(p => p.v === xs[i].v) + 1;
    const ties = xs.filter(p => p.v === xs[i].v).length;
    twiceSum += 2 * rank + ties - 1;
  }
  const pos = xs.filter(p => p.positive).length;
  return twiceSum - pos * (pos + 1);
}

test('changes in cross-fold comparisons reconcile to rank sums under all shifts', () => {
  assert.deepEqual(pairs(0).delta, [[0, 7, 7], [-1, -2, 6], [-1, -2, -2]]);
  for (let offset = 0; offset <= 4; offset++) {
    const q = pairs(offset);
    assert.equal(q.old, 48);
    assert.equal(q.next, [60, 55, 49, 46, 44][offset]);
    assert.equal(q.old, twiceAucNumerator(q.before));
    assert.equal(q.next, twiceAucNumerator(q.after));
    assert.equal(q.oldWithin, 24);
    assert.equal(q.nextWithin, 20);
    assert.equal(q.within, -4);
    assert.equal(q.total, q.next - q.old);
    assert.equal(q.total, q.within + q.between);
    assert.deepEqual(q.delta.map((row, i) => row[i]), [0, -2, -2]);
  }
});

test('invalid budgets, sizes and shifts fail explicitly', () => {
  for (const k of [0, 4, 1.5, '1', NaN]) assert.throws(() => pack(k, 100), RangeError);
  for (const size of [18, 121, 20.5, null, Infinity]) assert.throws(() => pack(1, size), RangeError);
  for (const n of [-1, 5, 0.25, '0', NaN]) assert.throws(() => pairs(n), RangeError);
});
