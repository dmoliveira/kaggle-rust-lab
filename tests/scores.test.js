const { test } = require('node:test');
const assert = require('node:assert/strict');
const { scoreGap, standings } = require('../docs/assets/results.js');

test('gap is measured in the direction of improvement', () => {
  assert.equal(scoreGap(0.875, 0.75, 'higher'), 0.125);
  assert.equal(scoreGap(2, 3, 'lower'), 1);
  assert.equal(scoreGap(2, 2, 'lower'), 0);
  assert.equal(scoreGap(2, 1, 'lower'), -1);
  assert.throws(() => scoreGap(2, 3, 'invalid'));
});

test('local validation and missing scores never fill a leaderboard gap', () => {
  const run = { publicLeader: 0.8, direction: 'higher' };
  assert.deepEqual(
    standings(run, { mean: 0.79, privateScore: 0.74 }).map((x) => x.gap),
    [null, null],
  );
  assert.equal(scoreGap(null, 0.8, 'higher'), null);
  assert.equal(scoreGap(1, 0, 'higher'), 1);
});

test('each library uses its own submission and the matching board', () => {
  const run = { publicLeader: 5, privateWinner: 10, direction: 'lower' };
  const a = standings(run, { publicScore: 8, privateScore: 12 });
  const b = standings(run, { publicScore: 6 });
  assert.deepEqual(
    a.map((x) => x.gap),
    [3, 2],
  );
  assert.deepEqual(
    b.map((x) => x.gap),
    [1, null],
  );
});
