'use strict';

// Feed the CSV printed by takes.rs on stdin.
const assert = require('node:assert/strict');
const {readFileSync} = require('node:fs');
const {mix} = require('../../docs/assets/takes.js');
const [header,...lines] = readFileSync(0,'utf8').trim().split(/\r?\n/);
assert.equal(header, 'extra,repeats,clips_per_take,shared_clips_per_take,weighted,equal,paired');
assert.equal(lines.length,81);
const seen = new Set();
let largest = 0;
for (const line of lines) {
  const parts = line.split(',');
  assert.equal(parts.length,7);
  assert.ok(parts.every(n => n.trim() && Number.isFinite(Number(n))));
  const [extra,repeats,clips,shared,...scores] = parts.map(Number);
  const state = mix(extra,repeats);
  const key = [extra,repeats].join('/');
  assert.ok(!seen.has(key));
  seen.add(key);
  assert.equal(clips,state.perTake);
  assert.equal(shared,1+repeats);
  for (const [i,k] of ['weighted','equal','paired'].entries()) {
    const err = Math.abs(state[k]-scores[i]);
    assert.ok(err < 1e-12, key+' '+k+' has error '+err);
    largest = Math.max(largest,err);
  }
}
console.log(seen.size+' settings, '+(seen.size*3)+' comparisons, largest absolute difference '+largest);
