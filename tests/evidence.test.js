"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const { foldView } = require("../docs/assets/evidence.js");

test("a large reduction cannot conceal lost folds", () => {
  const data = Object.freeze([-2, 10, -1, 2, 0.5]);
  const s = foldView(data, 10);
  assert.equal(s.wins, 3);
  assert.equal(s.median, 0.5);
  assert.equal(s.remaining, -0.125);
  assert.deepEqual(s.bars[0], { side: "loss", width: 10 });
  assert.deepEqual(s.bars[1], { side: "gain", width: 50 });
  assert.deepEqual(s.bars.map(x => x.side), ["loss", "gain", "loss", "gain", "gain"]);
});

test("exact ties, shared maxima, reversal and rescaling", () => {
  const zero = foldView([0, 0, 0, 0, 0], 1);
  assert.equal(zero.wins, 0);
  assert.equal(zero.median, 0);
  assert.equal(zero.remaining, 0);
  assert(zero.bars.every(b => b.side === "level" && b.width === 0));
  const s = foldView([2, 2, -1, -1, 0], 2);
  assert.equal(s.remaining, 0);
  assert.equal(s.median, 0);
  assert.deepEqual(s.bars, foldView([4, 4, -2, -2, 0], 4).bars);
  const losses = foldView([-1, -2, -3, -4, -5], 5);
  assert.equal(losses.wins, 0);
  assert.equal(losses.remaining, -3.5);
});

test("reject missing values, unknown scales and incomplete comparisons", () => {
  for (const xs of [[1,2,3], null, [0,0,0,0,0,0], [0,0,,1,2], [0,1,2,3,NaN],
                    [1,2,3,4,"5"], [1,-6,0,0,0], [-Infinity,0,0,0,0]]) {
    assert.throws(() => foldView(xs, 5), RangeError);
  }
  for (const limit of [0, -1, NaN, Infinity, null]) {
    assert.throws(() => foldView([0, 0, 0, 0, 0], limit), RangeError);
  }
});

test("the published fold changes preserve units, win counts and conditional sensitivity", () => {
  const path = require("node:path");
  const html = require("node:fs").readFileSync(path.join(__dirname, "../docs/journal.html"), "utf8");
  const rows = [...html.matchAll(/<tr data-unit="(MSE|RMSE)" data-limit="([.\d]+)">(.+?)<\/tr>/g)];
  assert.equal(rows.length, 7);
  for (const [i, [, unit, limit, cells]] of rows.entries()) {
    assert(cells.startsWith('<th scope="row">') && cells.includes('(' + unit + ')</th>'));
    const changes = [...cells.matchAll(/<td>([+.\d-]+)<\/td>/g)].map(m => Number(m[1]));
    const stats = foldView(changes, Number(limit));
    assert.equal(unit, i < 4 ? "MSE" : "RMSE");
    assert.equal(Number(limit), i < 4 ? 12 : 0.1);
    assert.equal(stats.wins, i === 0 ? 3 : i < 4 ? 4 : 5);
    assert(stats.remaining > 0 && stats.median > 0);
    if (i === 0) {
      assert.equal(stats.median.toFixed(5), "0.53465");
      assert.equal(stats.remaining.toFixed(5), "0.25134");
    }
  }
});
