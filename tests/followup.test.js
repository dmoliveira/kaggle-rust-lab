'use strict';
const {test} = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const {eventPair, withinSite, tally, combine} = require('../docs/assets/followup.js');
const html = fs.readFileSync(path.join(__dirname, '../docs/followup.html'), 'utf8');
const pumps = [...html.matchAll(/data-pump="([^"]+)"/g)].map(m => {
  const [name, day, failed, a, b] = m[1].split(' ');
  return {name, day: +day, failed: failed === '1', a: +a, b: +b};
});
const north = pumps.slice(0, 5), south = pumps.slice(5);
test('Only order known failures, with half credit for tied risks', () => {
  assert.equal(pumps.length, 8);
  const all = [...withinSite(north), ...withinSite(south)];
  assert.equal(all.length, 13);
  assert.equal(all.filter(r => r.order).length, 9);
  for (const {x, y, order} of all) assert.deepEqual(eventPair(y, x), order);
  assert.equal(eventPair(north[0], north[1]).a, 1);
  assert.equal(eventPair(north[0], north[2]), null);
  assert.deepEqual(tally(north), {n: 7, a: 11, b: 6});
  assert.deepEqual(tally(south), {n: 2, a: 0, b: 4});
  assert.deepEqual(combine(tally(north), tally(south), true), {a: 11/28, b: 5/7});
  assert.deepEqual(combine(tally(north), tally(south), false), {a: 11/18, b: 5/9});
});

function samples(rows) {
  const n = rows.length;
  return Array.from({length: n ** n}, (_, i) =>
    tally(rows.map((_, j) => rows[Math.floor(i / n ** j) % n])));
}

test('The browser reproduces all 84,375 draws for both weighting rules', () => {
  const left = samples(north), right = samples(south);
  for (const sites of [true, false]) {
    const freq = [0, 0, 0, 0];
    for (const n of left) for (const s of right) {
      const t = combine(n, s, sites);
      freq[!t ? 3 : t.b > t.a ? 0 : t.b === t.a ? 1 : 2]++;
    }
    assert.deepEqual(freq, sites ? [46980, 7560, 0, 29835] : [28800, 8640, 46080, 855]);
  }
});
