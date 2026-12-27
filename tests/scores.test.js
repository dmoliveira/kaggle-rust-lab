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

const { batchFolds, ordered } = require('../docs/assets/groups.js');
test('each Rust splitter keeps batches intact and can still lose a class', () => {
  for (const plan of ['tr', 'sk', 'example']) {
    let invalid = 0;
    for (let seed = 0; seed < 64; seed++) {
      const folds = batchFolds(plan, seed);
      assert.equal(folds.length, 5);
      assert.ok(folds.every((x) => x.batches.length === 4));
      assert.equal(folds.reduce((total, x) => total + x.positive, 0), 5);
      assert.deepEqual(
        folds.flatMap((x) => x.batches).sort((a, b) => a - b),
        Array.from({ length: 20 }, (_, i) => i),
      );
      if (folds.some((x) => !x.positive)) invalid++;
    }
    assert.equal(invalid, plan === 'example' ? 0 : 58);
  }
  const counts = (plan, seed) => batchFolds(plan, seed).map((x) => x.positive);
  assert.deepEqual(counts('tr', 42), [1, 0, 2, 1, 1]);
  assert.deepEqual(counts('sk', 42), [1, 1, 1, 1, 1]);
  assert.deepEqual(counts('sk', 0), [0, 2, 1, 1, 1]);
  for (const bad of [-1, NaN, 64, 0.5]) assert.throws(() => counts('tr', bad));
});

test('the article displays the same ranks and AUC values as the run register', () => {
  const record = require('../docs/data/results.json').find((r) => r.id === 'secom-02');
  const entries = [...record.models, ...record.blends];
  for (const [sample, field] of [['public', 'publicScore'], ['validation', 'mean']]) {
    const values = ordered(sample);
    assert.equal(values.length, 3);
    for (const [rank, { name, score, i }] of values.entries()) {
      assert.equal(entries[i].name, name);
      assert.equal(score.toFixed(5), entries[i][field].toFixed(5));
      if (rank) assert.ok(values[rank - 1].score > score);
    }
  }
  assert.equal(ordered('public')[0].i, 1);
  assert.equal(ordered('validation')[0].i, 2);
  assert.deepEqual(ordered('days').map((m) => m.score), [0.67186, 0.66283, 0.65726]);
});

test('the results index distinguishes winners, ties, blends and missing scores', () => {
  const { bestOnBoard } = require('../docs/assets/results.js');
  const record = { metric: 'RMSE', direction: 'lower', publicLeader: 0.25,
    models: [{ name: 'A', publicScore: 0.75 }, { name: 'B', publicScore: null, mean: 0.1 }],
    blends: [{ name: 'Both', publicScore: 0.5 }] };
  assert.deepEqual(bestOnBoard(record), {
    best: 0.5, names: ['Both'], metric: 'RMSE', direction: 'lower', gap: 0.25,
  });
  record.models[1].publicScore = 0.5;
  assert.deepEqual(bestOnBoard(record).names, ['B', 'Both']);
  record.direction = 'higher';
  assert.deepEqual(bestOnBoard(record).names, ['A']);
  assert.equal(bestOnBoard({ models: [{}] }), null);
});

const { scaleCheck, forecast, weightCheck } = require('../docs/assets/scale.js');
test('the four measured scales separate a representable error from its rounded square', () => {
  for (const power of [0, -500, -540, -600]) {
    const r = scaleCheck(power);
    assert.ok(r.error > 0);
    assert.equal(r.error / r.scale, 2);
    assert.equal(r.root / r.scale, r.rmseRatio);
    assert.equal(r.rmseRatio, power >= -500 ? 2 : 0);
    assert.equal(r.r2, power >= -500 ? -3 : 1);
  }
  for (const x of [1, NaN, -538]) assert.throws(() => scaleCheck(x));
});

test('weighted alignment reproduces every point of the simulated slider', () => {
  assert.equal(forecast(0).correlation, null);
  const signal = [-1, -1, 0, 0, 0, 0, 0, 1, 1];
  for (let tick = -30; tick <= 30; tick++) {
    const multiplier = tick / 10;
    const out = forecast(multiplier);
    const residual = signal.map((y) => y - multiplier * y);
    const squared = residual.reduce((a, x) => a + x * x, 0);
    const absolute = residual.reduce((a, x) => a + Math.abs(x), 0);
    assert.ok(Math.abs(out.rmse - Math.sqrt(squared / 9)) < 1e-12);
    assert.ok(Math.abs(out.mae - absolute / 9) < 1e-12);
    assert.ok(Math.abs(out.r2 - (1 - squared / 4)) < 1e-12);
    assert.equal(out.correlation, tick ? Math.sign(tick) : null);
  }
  for (const point of [-1, 3]) {
    const f = forecast(point);
    assert.deepEqual([f.rmse.toFixed(6), f.mae.toFixed(6), f.r2], ['1.333333', '0.888889', -3]);
  }
  assert.equal(forecast(-1).correlation, -1);
  assert.equal(forecast(3).correlation, 1);
  for (const x of [Infinity, 4, NaN, '1']) assert.throws(() => forecast(x));
});

test('weight cancellation survives the exact binary64 rounding boundary', () => {
  for (let e = -340; e <= 0; ++e) {
    const c = weightCheck(e);
    assert.equal(c.product, e >= -276 ? 2 ** (e - 798) : 0);
    assert.equal(c.direct, e >= -276 ? 2 ** -798 : 0);
    assert.equal(c.reduced, 2 ** -798);
  }
  assert.equal(weightCheck(-276).product, Number.MIN_VALUE);
  for (const x of [NaN, -341, 1, -200.5, '5']) assert.throws(() => weightCheck(x));
});
