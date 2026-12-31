'use strict';

const {test} = require('node:test');
const assert = require('node:assert/strict');
const {routes, score, distribution, exact, decimal} = require('../docs/assets/draws.js');

test('every occurrence brings all the stops of a service', () => {
  assert.equal(new Set(routes).size, 27);
  assert.deepEqual(score('ABA').stops, [0, 2, 10, 0, 2]);
  assert.deepEqual(score('CAC').stops, [102, 0, 2, 102]);
  assert.equal(exact(score('ABC').gain), '4/7259');
  assert.equal(decimal(score('ABC').gain), '0.000551');
  assert.equal(exact(score('ABB').gain), '4/83');
  assert.equal(exact(score('AAA', 102, 2).gain), '4');
  assert.equal(exact(score('AAA', 102, 0).gain), '0');
  assert.equal(decimal(score('CCC', 102, 0).gain), 'Undefined');
});

test('the median counts every order and excludes constant draws', () => {
  const {groups, median, defined} = distribution();
  assert.equal(defined, 25);
  assert.equal(exact(median), '4/7259');
  assert.deepEqual(groups.map(g => [g.mixes.join(' '), g.orders.length, exact(g.gain)]), [
    ['ACC', 3, '4/10203'], ['BBC BCC', 6, '9/16928'], ['ABC', 6, '4/7259'],
    ['AAC', 3, '25/40824'], ['ABB', 3, '4/83'], ['AAB', 3, '25/344'],
    ['AAA', 1, '1'], ['BBB CCC', 2, 'Undefined']
  ]);
  assert.equal(distribution(10).defined, 19);
  assert.equal(distribution(10, 0).groups.length, 2);
});

test('explicit row expansion agrees over every selectable combination', () => {
  let missing = 0;
  for (let c = 10; c <= 150; c++) {
    for (let e = 0; e <= 3; e++) {
      const dist = distribution(c, e);
      const labels = dist.groups.flatMap(g => g.orders);
      assert.deepEqual(labels.sort(), [...routes].sort());
      assert.equal(dist.omitted, c === 10 ? 8 : 2);
      missing += dist.omitted;
      const sorted = [];
      for (const g of dist.groups) {
        for (const route of g.orders) {
          const stops = [...route].flatMap(id => ({A: [0, 2], B: [10], C: [c]})[id]);
          const mean = stops.reduce((a, b) => a + b) / stops.length;
          const sst = stops.reduce((s, y) => s + (y - mean) ** 2, 0);
          if (!sst) {
            assert.equal(g.gain, null);
          } else {
            const expected = stops.length * e ** 2 / sst;
            assert.ok(Math.abs(g.gain.num / g.gain.den - expected) < 1e-11);
            sorted.push(g.gain.num / g.gain.den);
          }
        }
      }
      assert.deepEqual(sorted, [...sorted].sort((a, b) => a - b));
      assert.equal(sorted[(sorted.length - 1) / 2], dist.median.num / dist.median.den);
    }
  }
  assert.equal(missing, 1152);
});

test('invalid routes, delays and errors fail before scoring', () => {
  for (const args of [[], [''], [null], ['AAC\n'], ['AAB '], ['abc'], ['ABB', 9], ['ABB', 150.5],
    ['AAA', NaN], ['ABA', '10'], ['BAB', 20, 0.5], ['CCC', 150, -1], ['CCC', 150, 4]]) {
    assert.throws(() => score(...args), RangeError);
  }
});
