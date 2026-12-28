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

test('both class-aware Rust methods cover five groups with positives for every seed', () => {
  for (const plan of ['tr', 'sk']) {
    for (let seed = 0; seed < 64; seed++) {
      const folds = batchFolds(plan, seed, true);
      assert.deepEqual(folds.map((x) => x.positive), [1, 1, 1, 1, 1]);
      assert.ok(folds.every((x) => x.batches.length === 4));
      assert.deepEqual(folds.flatMap((x) => x.batches).sort((a, b) => a - b),
        Array.from({ length: 20 }, (_, i) => i));
    }
  }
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

const { midpoints, compareMisses } = require('../docs/assets/prices.js');

test('the price example minimizes expected loss on each scale', () => {
  const midpoint = midpoints(0.5);
  assert.equal(midpoint.amount, 54);
  assert.ok(Math.abs(midpoint.logarithmic - Math.sqrt(1000) + 1) < 1e-13);
  for (const s of [0, 0.01, 0.3, 0.5, 0.95, 1]) {
    const { amount, logarithmic, ordinary, spread } = midpoints(s);
    const loss = (guess, fn) =>
      Math.hypot(Math.sqrt(1 - s) * (fn(guess) - fn(9)), Math.sqrt(s) * (fn(guess) - fn(99)));
    assert.ok(logarithmic <= amount);
    assert.ok(loss(amount, Number) <= loss(logarithmic, Number));
    assert.ok(Math.abs(loss(amount, Math.log1p) - ordinary) < 1e-14);
    assert.ok(Math.abs(loss(logarithmic, Math.log1p) - spread) < 1e-14);
    assert.ok(spread <= ordinary);
  }
  for (const invalid of [-0.1, NaN, Infinity, 1.001]) assert.throws(() => midpoints(invalid));
});

test('different price metrics reverse the ranking and tie at different amounts', () => {
  for (const [miss, winner, logWinner] of [
    [0, 'B', 'B'], [1, 'Tie', 'B'], [50, 'A', 'B'], [10000, 'A', 'Tie'], [12000, 'A', 'A'],
  ]) {
    const d = compareMisses(miss);
    assert.equal(d.rawWinner, winner);
    assert.equal(d.logWinner, logWinner);
    assert.ok(Math.abs(d.log[1] - (Math.log1p(9999 + miss) - Math.log1p(9999)) / 2) < 1e-14);
  }
  assert.throws(() => compareMisses(-1));
  assert.throws(() => compareMisses(NaN));
});

const { overlap, cutoff } = require('../docs/assets/splits.js');

test('all four plans balance rows but only one keeps both keys together at seed 42', () => {
  for (const [plan, a, b] of [['lab',0,4],['instrument',4,0],['pair',7,5],['component',0,0]]) {
    const result = overlap(plan);
    assert.equal(result.labs, a);
    assert.equal(result.tools, b);
    for (let k = 0; k < 4; k++) assert.equal(result.folds.filter((f) => f === k).length, 4);
  }
  assert.throws(() => overlap('toString'));
});

test('the small fold changes the preferred cutoff at exactly 37.5 percent weight', () => {
  assert.equal(cutoff(0.5).winner, '0.5');
  assert.equal(cutoff(0.375).winner, 'Tie');
  const row = cutoff(2 / 12);
  assert.equal(row.winner, '0.7');
  assert.ok(Math.abs(row.low - 9 / 12) < 1e-13);
  assert.ok(Math.abs(row.high - 11 / 12) < 1e-13);
  for (const bad of [-0.01, 1.01, NaN, Infinity]) assert.throws(() => cutoff(bad));
});

const { pairAudit, perClass } = require('../docs/assets/auc.js');

test('line-specific shifts keep all ten within-line comparisons fixed', () => {
  const a = pairAudit(0);
  assert.equal(a.pooled, 0.775);
  assert.equal(pairAudit(200).pooled, 0.725);
  assert.equal(a.equalPairs, 0.85);
  assert.equal(a.equalGroups, 17 / 36);
  assert.deepEqual(a.groups, [
    { id: 7, pairs: 1, wins: 0 },
    { id: 19, pairs: 9, wins: 8.5 },
    { id: 52, pairs: 0, wins: 0 },
  ]);
  for (let offset = -200; offset <= 200; offset += 5) {
    const b = pairAudit(offset);
    assert.equal(b.rows, 20);
    assert.equal(b.equalPairs, a.equalPairs);
    assert.equal(b.equalGroups, a.equalGroups);
    assert.deepEqual(b.groups, a.groups);
    assert.equal(b.matrix.flat().filter((v) => v.same).length, 10);
    assert.equal(b.matrix[1][1].credit, 0.5);
  }
  assert.throws(() => pairAudit(201), RangeError);
  assert.throws(() => pairAudit(0.5), RangeError);
});

test('an absent class has zero weight under both averaging schemes', () => {
  const mean = perClass('equal'), weighted = perClass('support');
  assert.deepEqual(mean.weights, [1, 1, 1, 0]);
  assert.deepEqual(weighted.weights, [2, 1, 3, 0]);
  assert.equal(mean.values[3], null);
  assert.equal(mean.result.toFixed(6), '0.693056');
  assert.equal(weighted.result.toFixed(6), '0.704167');
  assert.throws(() => perClass('zero'));
});

const {deliveryAudit, omittedRun} = require('../docs/assets/calibration.js');

test('the winning confidence pools both directions of a forecast', () => {
  const defaults = deliveryAudit([1, 0, 1, 1]);
  assert.equal(defaults.confidence, 0);
  assert.equal(defaults.positive, 0.25);
  for (let bits = 0; bits < 16; bits++) {
    const data = [0, 1, 2, 3].map(i => (bits >> i) & 1);
    const r = deliveryAudit(data);
    assert.ok(r.positive >= r.confidence);
    assert.equal(r.correct, data.filter((v, i) => v === Number(i >= 2)).length);
    const alternate = deliveryAudit(data.reverse().map(x => 1 - x));
    assert.equal(r.confidence, alternate.confidence);
    assert.equal(r.positive, alternate.positive);
  }
  assert.throws(() => deliveryAudit([1, 2, 1, 1]));
  assert.throws(() => deliveryAudit([]));
});

test('one omitted group reverses AUC ordering while all single omissions preserve it or tie', () => {
  assert.deepEqual(omittedRun(), {a: 6, b: 3.5, pairs: 16, delta: 0.15625});
  for (const [run, delta] of [[7, 1/18], [9, 4/9], [16, 5/18], [21, -1/6]]) {
    assert.equal(omittedRun(run).delta, delta);
    for (const part of ['good', 'defective']) {
      const record = omittedRun(run, part);
      assert.equal(record.pairs, 12);
      assert.ok(record.delta >= 0);
      assert.equal(record.delta === 0, run === 21);
    }
  }
  assert.throws(() => omittedRun(11));
  assert.throws(() => omittedRun(7, 'positive'));
});

const { interval, meterScore, ridgeOrigin } = require('../docs/assets/offset.js');

test('Ridge centering agrees with the three Rust examples and input rounding at 2^53', () => {
  const registry = require('../reproductions/manifest.json');
  const item = registry.examples.find(item => item.id === 'SK-762');
  for (const [i, k] of [0, 51, 52].entries()) {
    const result = ridgeOrigin(k, 0.5);
    assert.equal(result.span, 1);
    assert.ok(item.expected[i].includes('batch=' + result.batch.toFixed(9)));
    assert.ok(item.expected[i].includes('merged=' + result.corrected.toFixed(9)));
  }
  for (const alpha of [0.125, 0.5, 2]) {
    for (let k = 0; k <= 53; k++) {
      const value = ridgeOrigin(k, alpha);
      assert.equal(value.corrected, k === 53 ? 0 : 0.5 / (0.5 + alpha));
      assert.equal(value.batch, k === 52 ? 0.5 / (1 + alpha) : value.corrected);
    }
  }
  for (const bad of [[-1, 1], [54, 1], [1.5, 1], [1, 0], [1, NaN], [1, Infinity]]) {
    assert.throws(() => ridgeOrigin(...bad));
  }
});

test('the five disjoint paired windows cover the two training intervals', () => {
  const minutes = [];
  let observations = 0;
  for (let i = 0; i < 5; i++) {
    const f = interval(i, 'histogram');
    for (const [start, n] of [[f.morning, 50], [f.evening, 60]]) {
      for (let j = 0; j < n; j++) minutes.push(start + j);
    }
    observations += f.n;
    assert.ok(f.delay < f.clock);
    assert.ok(interval(i, 'tabrivet').delay < interval(i, 'tabrivet').clock);
    const ridge = interval(i, 'ridge');
    assert.ok(Math.abs(ridge.delay - ridge.clock) < 0.001);
  }
  assert.equal(observations, 6000);
  assert.equal(new Set(minutes).size, 550);
  assert.ok(minutes.every(t => (t >= 360 && t < 610) || (t >= 960 && t < 1260)));
  assert.equal(interval(0, 'histogram').label, '09:20–10:09 and 16:00–16:59');
  assert.equal(interval(0, 'histogram').n, 1198);
  assert.equal(interval(0, 'histogram').clock.toFixed(2), '235.77');
  assert.equal(interval(0, 'histogram').delay.toFixed(2), '1.43');
  assert.throws(() => interval(5, 'tabrivet'));
  assert.throws(() => interval(1.5, 'ridge'));
  assert.throws(() => interval(2, 'unknown'));
});

test('all four meter settings agree with the pinned Rust scorer', () => {
  const registry = require('../reproductions/manifest.json');
  const expected = registry.examples.find(x => x.id === 'TR-19').expected;
  for (const line of expected) {
    const [mode, rmse, , r2] = line.split(' ');
    const m = meterScore(mode);
    assert.equal('RMSE=' + m.rmse.toFixed(6), rmse);
    assert.equal('R2=' + m.r2.toFixed(6), r2);
  }
  assert.deepEqual(meterScore('restored').estimate, [11, 21, 31, 41]);
  assert.deepEqual(meterScore('reversed').estimate, [41, 31, 21, 11]);
  assert.throws(() => meterScore('invalid'));
});

test('a second individual submission is scored separately from combined entries', () => {
  const { bestOnBoard } = require('../docs/assets/results.js');
  const comparison = {
    direction: 'lower', metric: 'RMSE', publicLeader: 1,
    models: [{name: 'A', publicScore: null}, {name: 'B', publicScore: 3}],
    otherEntries: [{name: 'B second run', publicScore: 1.25}],
    blends: [{name: 'Mix', publicScore: 2}],
  };
  const best = bestOnBoard(comparison);
  assert.equal(best.gap, 0.25);
  assert.deepEqual(best.names, ['B second run']);
  assert.equal(comparison.blends.length, 1);
});

test('group error contributions match the synthetic report even with zero-weight rows', () => {
  const { errorParts } = require('../docs/assets/devices.js');
  const registry = require('../reproductions/manifest.json');
  for (const line of registry.examples.find(e => e.id === 'TR-20').expected) {
    const mode = line.split(' ')[0], r = errorParts(mode);
    assert.equal(mode + ' RMSE=' + r.rmse.toFixed(3) + ' MAE=' + r.mae.toFixed(3) +
      ' R2=' + r.r2.toFixed(6) + ' bias=' + r.bias.toFixed(3) +
      ' variation=' + r.variation.toFixed(3), line);
    for (let weight = 0; weight <= 8; weight++) {
      const item = errorParts(mode, weight);
      assert.equal(item.rmse, 2);
      assert.ok(Math.abs(Math.hypot(item.bias, item.variation) - item.rmse) < 1e-12);
      assert.equal(item.share, mode === 'mixed' ? 1 / (1 + weight) : Number(mode === 'fixed'));
    }
  }
  assert.throws(() => errorParts('unknown'));
  assert.throws(() => errorParts('mixed', -1));
});

test('the time filter preserves original keys, elapsed time and independent histories', () => {
  const { filterReadings } = require('../docs/assets/devices.js');
  const registry = require('../reproductions/manifest.json');
  const expected = registry.examples.find(e => e.id === 'SK-763').expected;
  const lines = filterReadings().map(r => 'id=' + r.id + ' t=' + r.time +
    ' global=' + r.global.toFixed(3) + ' grouped=' + r.grouped.toFixed(3));
  assert.deepEqual(lines, expected);
  for (const half of [0.5, 1, 1.5, 2, 3, 4]) {
    const a = filterReadings(0, half), b = filterReadings(100, half);
    assert.ok(b[1].global > a[1].global);
    assert.equal(b[1].grouped, 0);
    assert.deepEqual(a.slice(1).map(r => r.grouped), b.slice(1).map(r => r.grouped));
    assert.ok(Math.abs(b[0].grouped - 100 * (1 - 2 ** (-2 / half))) < 1e-13);
  }
  assert.throws(() => filterReadings(0, 0));
  assert.throws(() => filterReadings(NaN));
});

const { evaluatePolicy } = require('../docs/assets/blends.js');
const { readFileSync: readBlendPage } = require('node:fs');
const pathBlend = require('node:path');
const blendPage = readBlendPage(pathBlend.join(__dirname, '../docs/blends.html'), 'utf8');
const foldData = JSON.parse(blendPage.split('id="paired" type="application/json">')[1].split('</script>')[0]);

test('public comparison uses only pairs from different libraries', () => {
  const rows = require('../docs/data/results.json').slice(0, 10);
  const pairs = rows.filter(row => row.models.every(m => m.publicScore !== null));
  assert.equal(pairs.length, 8);
  const leading = pairs.map(row => {
    const [a, b] = row.models;
    assert.notEqual(a.publicScore, b.publicScore);
    return ((row.direction === 'higher') === (a.publicScore > b.publicScore)) ? a.name : b.name;
  });
  assert.equal(leading.filter(name => name === 'Scikit-learn in Rust').length, 7);
  assert.equal(leading.filter(name => name === 'TabRivet').length, 1);
  const combined = pairs.filter(row => row.blends?.some(m => m.publicScore !== null));
  assert.deepEqual(combined.map(row => row.id), ['attrition-01', 'secom-02', 'strela-03', 'space-05']);
  const deltas = combined.map(row =>
    (row.blends[0].publicScore - Math.max(...row.models.map(m => m.publicScore))).toFixed(5));
  assert.deepEqual(deltas, ['0.00032', '-0.02117', '0.00129', '0.00094']);
  for (const d of deltas) assert.ok(blendPage.includes('>' + (Number(d) > 0 ? '+' : '') + d + '</span>'));
  const possible = score => Array.from({ length: 4278 }, (_, n) => n)
    // A single unit of the displayed precision covers both rounding and truncation.
    .filter(n => Math.abs(n / 4277 - score) < 1e-5);
  const [stronger, joint] = [combined[3].models[1], combined[3].blends[0]]
    .map(entry => possible(entry.publicScore));
  assert.equal(stronger.length, 1);
  assert.equal(joint.length, 1);
  assert.deepEqual([stronger[0], joint[0]], [3460, 3464]);
  assert.equal(joint[0] - stronger[0], 28 - 24);
  assert.equal(28 + 24, 52);
});

test('blend wins keep ties in the denominator and missing outcomes out of losses', () => {
  const reference = require('../docs/data/results.json');
  const base = evaluatePolicy(foldData, 50);
  assert.equal(base.decisions.length, 6);
  assert.deepEqual(base.decisions.map(r => [r.wins,r.ties,r.n]),
    [[5,0,5],[12,0,15],[9,0,15],[8,1,15],[7,0,15],[1,0,5]]);
  for (const row of base.decisions) {
    const source = reference.find(r => r.id === row.id);
    assert.equal(!!source.publicScoresOnly, false);
    const sign = source.direction === 'lower' ? -1 : 1;
    const [a, b] = source.models;
    assert.equal(b.name, 'Scikit-learn in Rust');
    assert.ok(sign * (b.mean - a.mean) > 0);
    assert.ok(Math.abs(row.mean - sign * (source.blends[0].mean - b.mean)) < 2e-9);
    for (const [i, delta] of row.deltas.entries()) {
      assert.ok(Math.abs(delta - sign * (source.blends[0].scores[i] - b.scores[i])) < 2e-12);
    }
  }
  for (const [cut, total, gains, losses, unknown, missed] of [
    [50,4,2,1,1,[]], [60,3,1,1,1,['Spaceship Titanic']],
    [80,2,1,1,0,['Spaceship Titanic']], [100,1,1,0,0,['Spaceship Titanic']],
  ]) {
    const r = evaluatePolicy(foldData, cut);
    assert.deepEqual([r.total,r.gains,r.losses,r.unknown,r.missed],[total,gains,losses,unknown,missed]);
  }
  assert.equal(evaluatePolicy([{deltas: [1,-1], public: 0}], 50).total, 0);
  assert.equal(evaluatePolicy([{deltas: [1], public: 0}], 50).ties, 1);
  assert.throws(() => evaluatePolicy(foldData, 55));
  assert.throws(() => evaluatePolicy([{deltas: [NaN], public: 0}], 60));
  assert.throws(() => evaluatePolicy([{deltas: [1], public: Infinity}], 60));
});

const { foldReview, groupDraw } = require('../docs/assets/iterations.js');

test('paired AUC agrees with all 27 ordered resamples in the Rust reference', () => {
  assert.deepEqual(groupDraw('ABC'), {first: 8 / 9, second: 3 / 9, diff: 5 / 9});
  assert.deepEqual(groupDraw('AAA'), {first: 0.5, second: 1, diff: -0.5});
  assert.deepEqual(['BC', 'AC', 'AB'].map(s => groupDraw(s).diff), [1, 3 / 8, 1 / 4]);
  const hist = {};
  for (const a of 'ABC') {
    for (const b of 'ABC') {
      for (const c of 'ABC') {
        const s = groupDraw(a + b + c);
        assert.deepEqual(s, groupDraw(c + b + a));
        const key = Math.round(s.diff * 18);
        hist[key] = (hist[key] || 0) + 1;
      }
    }
  }
  assert.deepEqual(hist, {'-9': 1, 0: 3, 2: 3, 9: 3, 10: 6, 11: 3, 18: 8});
  for (const invalid of ['', 'X', 'AX', '123', 'AAAB', null, []]) assert.throws(() => groupDraw(invalid));
});

const { pairs } = require('../docs/data/bank.json');

test('repeated fold comparisons hold the plotting scale constant when leaving a repeat out', () => {
  const all = foldReview(pairs);
  assert.equal(all.count, 15);
  assert.equal(all.wins, 11);
  assert.equal(all.mean.toFixed(7), '0.0001587');
  assert.equal(Math.min(...all.deltas).toFixed(6), '-0.000596');
  const partial = [1, 2, 3].map((omit) => foldReview(pairs, omit));
  for (const [i, review] of partial.entries()) {
    assert.equal(review.count, 10);
    assert.equal(review.scale, all.scale);
    assert.equal(review.used.slice(i * 5, i * 5 + 5).filter(Boolean).length, 0);
  }
  assert.ok(Math.abs(partial.reduce((s, r) => s + r.mean, 0) / 3 - all.mean) < 1e-12);
  assert.throws(() => foldReview(pairs.slice(1)));
  assert.throws(() => foldReview(pairs, 4));
  assert.throws(() => foldReview([...pairs.slice(1), [1.2, 0.1]]));
});


const { classifyReadings, pooledRisk } = require('../docs/assets/source.js');

test('source prediction keeps all 16 queries and excludes the right items', () => {
  for (const mode of ['self', 'row', 'item']) {
    const { matches, auc, shared, correct } = classifyReadings(mode);
    assert.equal(matches.length, 16);
    assert.equal(auc, mode === 'item' ? 0 : 1);
    assert.equal(shared, mode === 'item' ? 0 : 16);
    assert.equal(correct, mode === 'item' ? 0 : 16);
    matches.forEach(({ query, train, nearest, sibling }, i) => {
      assert.equal(i, query.i);
      assert.equal(train.length, mode === 'self' ? 16 : 8);
      assert.equal(train.some((r) => r.i === i), mode === 'self');
      assert.equal(train.some((r) => r.item === query.item), mode !== 'item');
      assert.equal(sibling, mode !== 'item');
      const distance = Math.abs(query.position - nearest.position);
      assert.equal(distance, Math.min(...train.map((r) => Math.abs(r.position - query.position))));
      if (mode === 'row') assert.equal(nearest.i, i ^ 1);
      if (mode === 'item') assert.equal(nearest.item, query.item ^ 1);
    });
  }
  assert.throws(() => classifyReadings('other'), RangeError);
});

test('a single logical batch preserves the supervised oracle across all three partitions', () => {
  const oracle = [-1, -3, -2, -4].reduce((s, z) => s + Math.log1p(Math.exp(z)), 0) / 4;
  const settings = [['separate', 0.5680014875009387, 0], ['balanced', oracle, -1], ['swap', 0.5873903858384605, 1]];
  for (const [mode, expected, negative] of settings) {
    const { pooled, apart, excess, workers } = pooledRisk(mode);
    assert.deepEqual(workers.flatMap((w) => w.mixed).sort((a, b) => a - b), [-3, -1, 2, 4]);
    assert.deepEqual(workers.map((w) => w.certified), [2, 4]);
    assert.equal(workers.findIndex((w) => w.correction < 0), negative);
    assert.ok(Math.abs(pooled - oracle) < 1e-12);
    assert.ok(Math.abs(apart - expected) < 1e-12);
    assert.ok(Math.abs(excess - expected + oracle) < 1e-12 && excess >= 0);
    assert.ok(workers.every((w) => Math.abs(w.correction) < 2));
  }
  assert.throws(() => pooledRisk('other'), RangeError);
});

const { benchTrend, observeSensors } = require('../docs/assets/outcomes.js');

test('cumulative loss agrees with the Rust observation mask', () => {
  const data = observeSensors();
  assert.equal(data.countKnown, 15);
  assert.deepEqual(data.known, [6, 5, 4]);
  assert.deepEqual(data.positive, [1, 2, 3]);
  assert.equal(data.masked.toFixed(9), '0.569265440');
  assert.equal(data.filled.toFixed(9), '0.604577150');
  assert.deepEqual(data.rows[0].by, [1, 1, 1]);
  assert.deepEqual(data.rows[3].by, [0, null, null]);
  assert.deepEqual(data.rows[4].by, [0, 0, null]);
});

test('intervals respect failure and censoring on opposite sides of a boundary', () => {
  const { rows, intervals } = observeSensors();
  assert.deepEqual(rows[0].interval, [1, 'out', 'out']);
  assert.deepEqual(rows[1].interval, [0, 1, 'out']);
  assert.deepEqual(rows[3].interval, [0, null, 'out']);
  assert.deepEqual(rows[4].interval, [0, 0, 'out']);
  assert.deepEqual(intervals.map(x => x.observed), [6, 4, 2]);
  assert.deepEqual(intervals.map(x => x.failures), [1, 1, 1]);
  assert.deepEqual(intervals.map(x => x.survival), [5 / 6, 5 / 8, 5 / 16]);
  for (let t = 1; t <= 9; t++) {
    const v = observeSensors(t);
    assert.equal(v.countKnown, 14 + [2, 5, 9].filter(end => t >= end).length);
    assert.equal(v.filled, observeSensors().filled);
    assert.deepEqual(v.intervals.map(x => x.observed), [
      5 + Number(t >= 2), 4 + Number(t >= 5), 2 + Number(t >= 9),
    ]);
    assert.ok(v.intervals[0].survival > v.intervals[1].survival);
    assert.ok(v.intervals[1].survival > v.intervals[2].survival);
  }
  for (const invalid of [-1, 0, 10, 3.2, NaN]) assert.throws(() => observeSensors(invalid));
});

test('generalized ridge solves both normal equations for every slider position', () => {
  const eq = (a, b) => assert.ok(Math.abs(a - b) < 1e-12);
  eq(benchTrend(0).slope, 11 / 6);
  eq(benchTrend().slope, 1.30);
  eq(benchTrend().intercept, 1.05);
  for (let i = 0; i <= 50; i++) {
    const s = i / 10;
    const { slope, intercept } = benchTrend(s);
    const e = [0, 1, 5, 6].map((y, x) => y - intercept - x * slope);
    const z = e.map((v, j) => ((1 + s) * v - s * e[j ^ 1]) / (1 + 2 * s));
    eq(z.reduce((a, v) => a + v, 0), 0);
    eq(z.reduce((a, v, x) => a + v * x, 0), slope);
  }
  for (const invalid of [-1, 6, NaN, Infinity]) assert.throws(() => benchTrend(invalid));
});

const { shopVote, shopExample, shopSplit } = require('../docs/assets/support.js');

test('all four label masks preserve the same queries and keep repeated items apart', () => {
  for (let mask = 0; mask < 4; mask++) {
    const rows = shopSplit(mask);
    const queries = rows.filter(r => r.role === 'Query');
    const taken = new Set(queries.map(r => r.item));
    assert.deepEqual(queries.map(r => r.i), [0, 1, 3, 4, 5, 7]);
    assert.deepEqual(queries.map(r => r.kind), [0, 0, 0, 1, 1, 1]);
    assert.equal(taken.size, 4);
    assert.deepEqual(rows.filter(r => r.role === 'Visible').map(r => r.i),
      [2, 6].filter((_, j) => mask & (1 << j)));
    assert.ok(rows.filter(r => r.role !== 'Query').every(r => !taken.has(r.item)));
  }
  for (const invalid of [-1, 4, 1.5, NaN]) assert.throws(() => shopSplit(invalid));
});

test('the fourth catalog entry changes availability while all three votes stay fixed', () => {
  const rounded = v => v.map(x => +x.toFixed(10));
  const [a, b] = shopExample('B', .6);
  assert.deepEqual(rounded(a), [.48, .32, .20]);
  assert.deepEqual(rounded(b), [.28, .22, .50]);
  for (let j = 0; j <= 100; j++) {
    const [plain, kept] = shopExample('B', j / 100);
    const [c, d] = shopExample('C', j / 100);
    assert.deepEqual(c, plain);
    assert.deepEqual(c, d);
    assert.equal(kept[2], .5);
    for (const row of [plain, kept]) {
      assert.ok(row.every(x => x >= 0 && x <= 1));
      assert.ok(Math.abs(row.reduce((s, v) => s + v) - 1) < 1e-12);
    }
  }
});

test('empty hits, single-class references and zero available mass retain the input', () => {
  const p = [.2, .3, .5];
  const y = [0, 0, 1, 1];
  const top = [0, 1, 2];
  assert.deepEqual(shopVote(p, y, [], .6, true), p);
  assert.deepEqual(shopVote(p, y, top, 0, true), p);
  assert.deepEqual(shopVote(p, [0, 0, 0, 0], top, .6, true), p);
  assert.deepEqual(shopVote([0, 0, 1], y, top, .6, true), [0, 0, 1]);
  assert.deepEqual(shopVote(p, [0, 1, 0, 1], [2, 0, 1], .6, true), shopExample('B', .6)[1]);
  assert.deepEqual(shopVote(p, y, top, 1, true), [1 / 3, 1 / 6, .5]);
  for (const v of [-.1, 1.1, NaN]) assert.throws(() => shopExample('B', v));
  assert.throws(() => shopExample('D', .5));
  assert.throws(() => shopVote(p, y, [0, 0], .5, true));
  assert.throws(() => shopVote(p, y, [4], .5, true));
  assert.throws(() => shopVote(p, [3], [], .5, true));
  assert.throws(() => shopVote([.9, .2, .1], y, [], .5, true));
});

const { twins, traceLabels } = require('../docs/assets/nested.js');

test('repeat readings expose a perfect training feature under row splits only', () => {
  const rows = twins('rows');
  const items = twins('items');
  assert.equal(rows.rmse, 0);
  assert.equal(rows.matches, 8);
  assert.equal(items.rmse, 1);
  assert.equal(items.matches, 0);
  assert.deepEqual(rows.predictions.map(r => r.prediction), [-1, 1, 1, -1, -1, 1, 1, -1]);
  assert.deepEqual(items.predictions.map(r => r.prediction), Array(8).fill(0));
  for (const p of items.predictions) {
    assert.ok(items.predictions.filter(q => q.object === p.object).every(q => q.fold === p.fold));
  }
  assert.throws(() => twins('unknown'));
});

test('altering outer labels moves global second-stage inputs while inner features stay fixed', () => {
  for (let shift = -10; shift <= 10; shift++) {
    const d = traceLabels(shift);
    assert.deepEqual(d.labels, [0, 1, 2, 3, 4 + shift, 5 + shift]);
    assert.deepEqual(d.global.map(v => v.before), [3, 2.8, 2.6, 2.4]);
    assert.deepEqual(d.nested.map(v => v.after), [2, 5 / 3, 4 / 3, 1]);
    assert.deepEqual(d.links, [8, 0]);
    assert.equal(d.testFeature, 1.5);
    for (let j = 0; j < 4; j++) {
      assert.ok(!d.global[j].include.includes(j));
      assert.ok(!d.nested[j].include.includes(j));
      assert.ok(!d.nested[j].include.some(g => g >= 4));
      assert.equal(d.nested[j].delta, 0);
      assert.ok(Math.abs(d.global[j].delta - 2 * shift / 5) < 1e-12);
    }
  }
  for (const v of [11, -11, 3.1, NaN]) assert.throws(() => traceLabels(v));
});

const {bestOf, compareErrors, countOutcomes} = require('../docs/assets/selection.js');

test('best-of accuracy matches every combination of two three-question forecasts', () => {
  const ones = n => n.toString(2).split('').filter(v => v === '1').length;
  const max = [];
  for (let a=0; a<8; ++a) for (let b=0; b<8; ++b) max.push(Math.max(ones(a), ones(b)));
  const s=bestOf(3,2,60);
  assert.equal(s.cutoff,2);
  assert.ok(Math.abs(s.expected-max.reduce((a,b) => a+b, 0) / 192)<1e-14);
  assert.ok(Math.abs(s.chance-max.filter(v => v>=2).length / 64)<1e-14);
  assert.equal(s.fresh,0.5);
});

test('selection inflates the reused score while expected fresh accuracy stays fixed', () => {
  for(const n of [20,40,100,200]) {
    let a=bestOf(n,1);
    assert.ok(Math.abs(a.expected-0.5)<1e-13);
    for(let m=2; m<=100; m++) {
      const b=bestOf(n,m);
      assert.ok(b.expected>=a.expected && b.expected<0.8);
      assert.ok(b.chance>=a.chance && b.chance<=1);
      assert.equal(b.fresh,0.5);
      a=b;
    }
  }
  assert.equal((100*bestOf(40,25).expected).toFixed(1),'65.4');
  assert.equal((100*bestOf(40,25).chance).toFixed(1),'18.8');
  assert.equal((100*bestOf(40,100).chance).toFixed(1),'56.5');
  assert.equal((100*bestOf(40,1).chance).toFixed(2),'0.83');
  assert.ok(bestOf(200,1,100).chance>0);
  for (const v of [[0,2],[10,0],[Infinity,1],[2,NaN],[3.2,2],[201,1],[2,101],[4,1,0]]) {
    assert.throws(()=>bestOf(...v), RangeError);
  }
});

test('paired regression outcomes agree with the independent Rust enumeration', () => {
  assert.deepEqual(countOutcomes(),[[33,0,28],[4,0,0],[29,0,162]]);
  const old=compareErrors([2,17,42000,97]), removed=compareErrors([17,42000,97]);
  assert.equal(old.readings,10);
  assert.equal(removed.readings,9);
  assert.ok(Math.abs(old.mae-0.35)<1e-14 && Math.abs(old.rmse-0.5986649602734775)<1e-14);
  assert.ok(Math.abs(removed.mae+1/18)<1e-14 && Math.abs(removed.rmse+0.24933909981856517)<1e-14);
  assert.deepEqual(compareErrors([97,2,97]),compareErrors([2,97,97]));
  assert.equal(compareErrors([97,97,97,97]).readings,16);
  for(const draw of [[],[1],[97,97,97,97,97],null])assert.throws(()=>compareErrors(draw), RangeError);
});

test('shared signs count joint alternatives and never add evidence for copies', () => {
  const {signReference} = require('../docs/assets/selection.js');
  const trio = signReference('trio');
  assert.deepEqual(trio.means, [.75,.5,.25]);
  assert.deepEqual(trio.original, [9,37,93]);
  assert.deepEqual(trio.family, [27,99,193]);
  assert.deepEqual(signReference('preset').hits, signReference('clones').hits);
  for (const [mode,count] of [['preset',9], ['pair',18], ['trio',27], ['clones',9]]) {
    const r = signReference(mode);
    assert.equal(r.hits.length, 256);
    assert.equal(r.hits.filter(x => x === 1).length, 9);
    assert.equal(r.hits.filter(x => x === 2).length, count-9);
    assert.equal(r.family[0], count);
    assert.equal(r.hits[0], 1);
  }
  for (const invalid of ['wrong','__proto__','',null]) assert.throws(() => signReference(invalid), RangeError);
});

test('a candidate wins whenever its sign pattern is one bit away or closer', () => {
  const {signReference} = require('../docs/assets/selection.js');
  const trio = signReference('trio');
  const distance = (a,b) => ((a^b).toString(2).match(/1/g)||[]).length;
  for(let i = 0; i < 256; i++) {
    const expected = distance(i,128) <= 1 ? 1 : Math.min(distance(i,3),distance(i,28)) <= 1 ? 2 : 0;
    assert.equal(trio.hits[i], expected);
  }
});

const balancedStudy = require('../docs/assets/balanced.js');

test('sparse checkpoint replay distinguishes accuracy, log loss and mean recall', () => {
  const {checkpoint} = balancedStudy;
  const records = Array.from({length:8},(_,i)=>checkpoint(i+1));
  assert.deepEqual(records[0].hits, [80,12,4]);
  assert.deepEqual(records[7].hits, [80,22,0]);
  assert.equal(records[0].accuracy, 96/106);
  assert.equal(records[7].accuracy, 102/106);
  assert.equal(records[7].balanced, 2/3);
  assert.equal(records[0].balanced.toFixed(6),'0.848485');
  assert.deepEqual(records.map(r=>r.loss),[0.382761,0.265483,0.215363,0.186998,0.169119,0.156219,0.146551,0.139208]);
  for(let i=1;i<8;i++) {
    assert.ok(records[i-1].loss>records[i].loss);
    assert.ok(records[0].balanced>records[i].balanced);
  }
  for(const invalid of [0,9,1.5,NaN,'2']) assert.throws(()=>checkpoint(invalid),RangeError);
});

test('each grouped draw uses one denominator per fixed label and literal row copies', () => {
  const {pairedDraw,decodeDraw} = balancedStudy;
  // Literal data, independent of the grouped sufficient statistics in the page.
  const groups = [
    [[4,4,4],[4,4,4],[4,4,17],[4,4,17],[4,4,17],[4,4,17],[17,4,17]],
    [[4,4,17],[4,4,17],[4,17,17],[17,17,17],[17,17,4]],
    [[4,4,4],[4,4,17],[4,17,17],[91,4,91]],
    [[17,4,17],[91,91,91],[91,4,91]],
  ];
  const original=pairedDraw(decodeDraw(27));
  assert.equal(original.accuracy,-4/19);
  assert.equal(original.balanced,1/9);
  const counts={win:0,tie:0,loss:0,missing:0};
  const seen=new Set();
  for(let i=0;i<256;i++){
    const sequence=decodeDraw(i);
    seen.add(sequence.join(''));
    const rows=sequence.flatMap(g=>groups[g]);
    const result=pairedDraw(sequence);
    const delta=([y,a,b])=>Number(y===b)-Number(y===a);
    const sum=items=>items.reduce((s,r)=>s+delta(r),0);
    assert.equal(result.n,rows.length);
    assert.equal(result.accuracy,sum(rows)/rows.length);
    const split=[4,17,91].map(c=>rows.filter(([y])=>c===y));
    assert.deepEqual(result.totals,split.map(v=>v.length));
    if(split.some(g=>!g.length)) {
      assert.equal(result.balanced,null);
      assert.equal(result.state,'missing');
    } else {
      const diff=split.reduce((s,g)=>s+sum(g)/g.length,0)/3;
      assert.ok(Math.abs(result.balanced-diff)<1e-14);
      assert.equal(result.state,Math.abs(diff)<1e-14?'tie':diff>0?'win':'loss');
    }
    counts[result.state]++;
  }
  assert.equal(seen.size,256);
  assert.deepEqual(counts,{win:194,tie:6,loss:38,missing:18});
  for(const v of [-1,256,1.5,NaN]) assert.throws(()=>decodeDraw(v),RangeError);
  for(const v of [[],null,[0,1,2,4],[0,0,0,-1],[1,2,3.1,3]]) assert.throws(()=>pairedDraw(v),RangeError);
});
