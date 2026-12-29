'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { accepts, compare } = require('../docs/assets/standings.js');

const entries = [
  { place: '10', field: '21', soon: '1', deadline: '2026-12-31T16:00:00Z' },
  { place: '1', field: '2', soon: '0', deadline: '' },
  { place: '10', field: '101', soon: '1', deadline: '2026-12-30T15:00:00Z' },
  { place: '2', field: '20', soon: '1', deadline: '2026-12-30T16:00:00Z' },
  { place: '11', field: '100', soon: '0', deadline: '2027-01-06T23:59:00Z' }
];

test('Field sizes and top ten cutoffs include their endpoints', () => {
  for (const [choice, expected] of Object.entries({
    top: [0, 1, 2, 3], all: [0, 1, 2, 3, 4], big: [2, 4], soon: [0, 2, 3]
  })) {
    const actual = entries.flatMap((r, i) => accepts(r, choice) ? [i] : []);
    assert.deepEqual(actual, expected);
  }
});

test('Order by team counts, relative position, absolute rank and UTC time', () => {
  for (const [mode, expected] of Object.entries({
    place: [1, 3, 2, 0, 4], ratio: [2, 3, 4, 0, 1], field: [2, 4, 0, 3, 1],
    deadline: [2, 3, 0, 4, 1]
  })) {
    const actual = entries.slice().sort((a, b) => compare(a, b, mode)).map(r => entries.indexOf(r));
    assert.deepEqual(actual, expected);
    for (const a of entries) for (const b of entries) {
      assert.equal(compare(a, b, mode) + compare(b, a, mode), 0);
    }
  }
});
