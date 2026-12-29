const { test } = require("node:test");
const assert = require("node:assert/strict");
const { forecast } = require("../docs/assets/depots.js");

test("leave out the query depot, including both East readings", () => {
  const got = [0, 1, 2, 3].map(i => forecast(i));
  assert.deepEqual(got.map(r => r.count), [1, 3, 1, 1]);
  assert.deepEqual(got.map(r => r.all), [6, 9, 8, 9]);
  assert.deepEqual(got.map(r => r.eligible), [12, 9, 14, 15]);
  assert.deepEqual(got.map(r => r.models.filter(m => m.use).map(m => m.omitted)),
    [["East"], ["East", "North", "West"], ["North"], ["East"]]);
});

test("the 76 control states change only estimates from trained depots", () => {
  for (const i of [0, 1, 2, 3]) {
    for (let n = 0; n <= 18; n++) {
      const v = forecast(i, n);
      assert.equal(v.eligible, [12, 9, 14, 15][i]);
      assert.equal(v.all * 3, [18, 27, 24, 27][i] + (i === 1 ? 0 : 2 * n));
      for (const x of v.models) assert(x.delay >= 0 && x.delay <= 24);
    }
  }
});

test("identical means can conceal different sets of contributors", () => {
  const r = forecast(0, 9);
  assert.equal(r.all, r.eligible);
  assert.equal(r.count, 1);
});

test("bad keys and out-of-range controls are rejected", () => {
  for (const i of ["1", NaN, 2.5, 4, -1, null]) assert.throws(() => forecast(i), RangeError);
  for (const n of [0.1, 19, -1, "2", NaN, Infinity, null]) assert.throws(() => forecast(0, n), RangeError);
});
