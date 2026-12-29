"use strict";

const { test } = require("node:test");
const assert = require("node:assert/strict");
const { countKits } = require("../docs/assets/kits.js");

test("the starting visits preserve both North lines and the checked zero", () => {
  const { lines, offsets, summaries, lookup } = countKits();
  assert.deepEqual(lines.map(({ kit, part, units }) => [kit, part, units]), [
    ["North", "A", 2],
    ["North", "A", 1],
    ["South", "B", 1],
    ["West", "A", 3],
    ["West", "C", 0],
  ]);
  assert.deepEqual(offsets, [0, 2, 2, 3, 5]);
  assert.deepEqual(lines.map(line => line.otherKits), [3, 3, 0, 3, 0]);
  assert.deepEqual(lines.map(line => line.otherLines), [4, 5, 0, 3, 0]);
  assert.deepEqual(summaries, [
    { kit: "North", count: 2, min: 3, mean: 3, max: 3 },
    { kit: "East", count: 0, min: 0, mean: 0, max: 0 },
    { kit: "South", count: 1, min: 0, mean: 0, max: 0 },
    { kit: "West", count: 2, min: 0, mean: 1.5, max: 3 },
  ]);
  assert.deepEqual(lookup, { A: 6, B: 1, C: 0, D: 0 });
});

test("changing West shifts North and the training lookup but never West's own features", () => {
  const starting = countKits();
  for (let units = 0; units <= 9; units++) {
    const { lines, offsets, summaries, lookup } = countKits(units);
    assert.equal(lines[3].units, units);
    assert.deepEqual(offsets, starting.offsets);
    assert.deepEqual(lines.map(line => line.otherKits), [units, units, 0, 3, 0]);
    assert.deepEqual(lines.map(line => line.otherLines), [units + 1, units + 2, 0, 3, 0]);
    assert.deepEqual(summaries[0], { kit: "North", count: 2, min: units, mean: units, max: units });
    assert.deepEqual(summaries.slice(1), starting.summaries.slice(1));
    assert.deepEqual(lookup, { A: units + 3, B: 1, C: 0, D: 0 });
  }
  assert.deepEqual(countKits(3), starting);
});

test("reject quantities outside the slider's integer domain", () => {
  for (const units of [-1, 10, 2.5, "3", null, NaN, Infinity]) {
    assert.throws(() => countKits(units), RangeError);
  }
});
