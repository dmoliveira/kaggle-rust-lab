'use strict';
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { compareFiles, orderRows } = require('../docs/assets/progress.js');
const events = require('../docs/data/results.json');
const dal = events.find((r) => r.id === 'dal-06');
const files = [...dal.models, ...dal.blends, ...dal.otherEntries]
  .filter((m) => m.publicScore != null)
  .map((m, i) => ({
    file: 'ABCDF'[i],
    public: m.publicScore.toFixed(5),
    private: m.privateScore.toFixed(5),
  }));

test('all 25 pairs use the same five-decimal display units in both directions', () => {
  for (const a of files) for (const b of files) {
    const result = compareFiles(files, a.file, b.file);
    if (a.file === b.file) {
      assert.match(result, /same file/);
      continue;
    }
    const both = result.match(/(lost|gained) [0-9.]{7}/g);
    assert.equal(both.length, 2);
    for (const [i, key] of ['public', 'private'].entries()) {
      const gap = Number(a[key]) - Number(b[key]);
      assert.equal(both[i], (gap > 0 ? 'gained ' : 'lost ') + Math.abs(gap).toFixed(5));
    }
  }
  assert.match(compareFiles(files, 'D', 'C'), /0\.00095.*0\.00135/);
  assert.match(compareFiles(files, 'D', 'A'), /0\.01134.*0\.01082/);
});
test('a missing or duplicated entry cannot be compared', () => {
  assert.throws(() => compareFiles(files, 'E', 'B'));
  assert.throws(() => compareFiles([...files, files[0]], 'A', 'C'));
  assert.throws(() => compareFiles([{...files[0], private: '0.869'}, files[1]], 'A', 'B'));
});
test('rank movement sorts numerically with the original order as a tiebreaker', () => {
  const rows = ['-6', '133', '4', '-69', '4'].map((shift, i) => ({ shift, order: String(i) }));
  const sorted = (k) => [...rows].sort((a, b) => orderRows(a, b, k)).map((a) => a.order).join('');
  assert.equal(sorted('up'), '12403');
  assert.equal(sorted('down'), '30241');
  assert.equal(sorted('order'), '01234');
  assert.throws(() => sorted('missing'));
});
