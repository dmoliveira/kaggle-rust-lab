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

const { checkpoint } = require('../docs/assets/ranking.js');
test('the article reproduces the two Rust checkpoints and the exact tie', () => {
  const first = checkpoint(0);
  const tie = checkpoint(80);
  const second = checkpoint(180);
  assert.deepEqual(first.probabilities, [0.45, 0.46, 0.54, 0.55]);
  assert.deepEqual(second.probabilities, [0.01, 0.55, 0.45, 0.99]);
  assert.equal(first.loss.toFixed(9), '0.607011570');
  assert.equal(second.loss.toFixed(9), '0.404279016');
  assert.equal(first.auc, 1);
  assert.deepEqual(tie.pairs, [1, 0.5, 1, 1]);
  assert.equal(tie.auc, 0.875);
  assert.equal(second.auc, 0.75);
  for (let n = 0; n <= 180; n++) {
    const r = checkpoint(n);
    assert.equal(r.auc, n < 80 ? 1 : n === 80 ? 0.875 : 0.75);
    assert.ok(Number.isFinite(r.loss));
    assert.ok(r.probabilities.every((p) => p > 0 && p < 1));
  }
  for (const invalid of [NaN, -1, 181, 1.5]) assert.throws(() => checkpoint(invalid));
});

test('public gaps respect precision, zero, missing values and board direction', () => {
  const { publicGap, number } = require('../docs/assets/results.js');
  const higher = { publicLeader: 0.9, precision: 5, direction: 'higher' };
  const lower = { publicLeader: 11, precision: 3, direction: 'lower' };
  assert.equal(publicGap(higher, { publicScore: 0.89 }), '0.01000');
  assert.equal(publicGap(higher, { publicScore: 0.9 }), '0.00000');
  assert.equal(publicGap(lower, { publicScore: 13.45 }), '2.450');
  assert.equal(publicGap(lower, { publicScore: 10 }), 'Refresh board');
  assert.equal(publicGap(higher, { publicScore: null, mean: 0.9 }), 'Pending');
  assert.equal(number(0), '0.00000');
  assert.equal(number(undefined), 'Pending');
});
