const { test } = require("node:test");
const assert = require("node:assert/strict");
const { errors, describe } = require("../docs/assets/meter.js");

test("reusing outcomes reverses the conclusion", () => {
  assert.deepEqual(errors(0), { a: 6, b: 10, total: 16 });
  assert.deepEqual(errors(35), { a: 2.64, b: 3.56, total: 6.2 });
  assert.deepEqual(errors(75, 25), { a: 18, b: 5, total: 23 });
  assert.deepEqual(errors(50), { a: 6, b: 2, total: 8 });
  assert.deepEqual(errors(100), { a: 38, b: 2, total: 40 });
});

test("derive every point independently and check the graph domain", () => {
  const totals = [];
  for (let i = 0; i <= 100; i++) {
    const t = i / 100;
    const { a, b, total } = errors(i);
    assert(Math.abs(6 - 32*t + 64*t*t - a) < 1e-10);
    assert(Math.abs(10 - 24*t + 16*t*t - b) < 1e-10);
    assert(Math.abs((a + b) - total) < 1e-10);
    const svgY = 120*(1-t)**2 + 520*t*(1-t);
    assert(Math.abs(200 - 5*total - svgY) < 1e-10);
    assert(total >= 6.2 && total <= 40);
    assert(describe(i).includes(total.toFixed(2)));
    assert(describe(i).includes([0, 70].includes(i) ? "matches" : i < 70 ? "saves" : "adds"));
    totals.push(total);
  }
  assert.equal(totals.indexOf(Math.min(...totals)), 35);
});

test("batch scores and optima are independent", () => {
  for (let i = 0; i <= 100; i++) {
    const own = errors(i);
    assert(own.a >= errors(25).a);
    assert(own.b >= errors(75).b);
    for (let j = 0; j <= 100; j++) {
      const test = errors(i, j);
      assert.equal(test.a, own.a);
      assert.equal(test.b, errors(j).b);
    }
  }
});

test("reject invalid slider inputs for both batches", () => {
  for (const t of [-1, 101, "10", NaN, null, 2.4, Infinity]) {
    assert.throws(() => errors(t, 0), RangeError);
    assert.throws(() => errors(50, t), RangeError);
  }
});
