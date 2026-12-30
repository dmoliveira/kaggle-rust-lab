'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const {mix, explanation} = require('../docs/assets/takes.js');

// Start from individual recording logs, independently of the page's fractions.
function recordings(extra, repeats, take) {
  const isA = take === 'A';
  const log = [{id: '01', variance: 9}, {id: '02', variance: 1}];
  for (let i = 1; i < repeats; i++) log.push(log[isA ? 0 : 1]);
  for (let i = 0; i < extra; i++) log.push({id: take + i, variance: isA ? 9 : 1});
  return log;
}
const distinct = clips => Array.from(new Map(clips.map(r => [r.id, r])).values());
const mean = clips => clips.reduce((total, r) => total + r.variance, 0) / clips.length;
function share(a, b) { return mean(a) / (mean(a) + mean(b)); }
function near(actual, target) { assert(Math.abs(actual - target) < 1e-14); }

test('count clips, recorders and the shared set in 81 sound checks', () => {
  for (let e = 0; e <= 8; e++) for (let r = 1; r <= 9; r++) {
    const result = mix(e, r);
    const a = recordings(e, r, 'A'), b = recordings(e, r, 'B');
    const x = distinct(a), y = distinct(b);
    const common = z => x.some(t => t.id === z.id) && y.some(t => t.id === z.id);
    assert.equal(result.total, distinct([...a, ...b]).length);
    assert.equal(result.perTake, a.length);
    assert.equal(result.recorders, x.length);
    assert.equal(result.overlap, x.filter(common).length / x.length);
    near(result.weighted, share(a, b));
    near(result.equal, share(x, y));
    near(result.paired, share(x.filter(common), y.filter(common)));
    near(result.paired, 0.5);
    assert(result.weighted >= result.equal && result.equal >= result.paired);
    assert.equal(result.weighted === result.equal, r === 1);
    assert.equal(result.equal === result.paired, e === 0);
  }
});

test('identical clip averages may have different causes', () => {
  const repeats = mix(0, 9), newDevices = mix(8, 1);
  assert.equal(repeats.weighted, 0.82);
  assert.equal(newDevices.weighted, repeats.weighted);
  assert.equal(repeats.equal, 0.5);
  assert.equal(newDevices.equal, 0.82);
  const explanations = [repeats, newDevices, mix(0, 1), mix(4, 3)].map(explanation);
  assert.equal(new Set(explanations).size, 4);
  assert(explanations.every(s => typeof s === 'string' && s.length > 10));
});

test('the public controls only accept whole settings within the grid', () => {
  for (const [e, r] of [[-1, 1], [9, 1], [1.5, 1], [0, 0], [1, 10], [1, 2.1],
    [NaN, 1], [1, Infinity], ['1', 1], [0, null], []]) {
    assert.throws(() => mix(e, r), RangeError);
  }
});
