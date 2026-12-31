'use strict';

// Pipe the complete standard output of draws.rs into this check.
const assert = require('node:assert/strict');
const {readFileSync} = require('node:fs');
const {score} = require('../../docs/assets/draws.js');

const [header, ...lines] = readFileSync(0, 'utf8').trim().split(/\r?\n/);
assert.equal(header, 'late,error,draw,stops,total,spread,numerator,denominator');
assert.equal(lines.length, 15228);
const seen = new Set();
let undefinedCount = 0;
for (const line of lines) {
  const parts = line.split(',');
  assert.equal(parts.length, 8);
  const [late, error, route, n, total, spread, num, den] = parts;
  const key = [late, error, route].join('-');
  assert.ok(!seen.has(key));
  seen.add(key);
  const row = score(route, Number(late), Number(error));
  assert.deepEqual(
    [late, error, n, total, spread, num, den],
    [Number(late), Number(error), row.stops.length, row.total, row.spread,
      row.gain?.num ?? 0, row.gain?.den ?? 0].map(String)
  );
  if (!row.gain) undefinedCount++;
}
assert.equal(undefinedCount, 1152);
console.log('Matched', seen.size, 'Rust and JS draws, including', undefinedCount, 'undefined gains.');
