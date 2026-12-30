'use strict';

// Read the fixed-format CSV from the standard-library Rust example on stdin.
const assert = require('node:assert/strict');
const {readFileSync} = require('node:fs');
const {forecast} = require('../../docs/assets/ferry.js');

const [header, ...lines] = readFileSync(0, 'utf8').trimEnd().split(/\r?\n/);
assert.equal(header, 'penalty,copy,timetable_share,late_probability,training_brier,bus');
const feeds = new Map([['Neither', 'none'], ['Timetable', 'timetable'], ['Weather', 'weather']]);
const expected = new Set();
for (let i = 0; i <= 64; i++) {
  for (const feed of feeds.keys()) expected.add((i / 100).toFixed(2) + ',' + feed);
}
for (const line of lines) {
  const fields = line.split(',');
  assert.equal(fields.length, 6);
  const [penalty, copy, share, chance, brier, action] = fields;
  const key = penalty + ',' + copy;
  assert.ok(expected.delete(key), 'Unknown or repeated setting ' + key);
  const js = forecast(feeds.get(copy), Number(penalty));
  for (const [value, observed] of [[js.s, share], [js.late, chance], [js.brier, brier]]) {
    assert.match(observed, /^[01]\.\d{12}$/);
    assert.ok(Math.abs(value - Number(observed)) < 1e-12, key + ' ' + observed);
  }
  assert.equal(js.hold ? 'hold' : 'depart', action, key);
}
assert.equal(expected.size, 0, 'Missing settings');
console.log('Rust and JavaScript agree on all 195 settings.');
