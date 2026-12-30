"use strict";

const { test } = require("node:test");
const assert = require("node:assert/strict");
const { geometry } = require("../docs/assets/steps.js");

function near(actual, expected, tolerance = 1e-10) {
  assert.ok(Math.abs(actual - expected) < tolerance, actual + " vs " + expected);
}

test("the diagram is defined only for an integral, nonconstant binary column", () => {
  for (const m of [-1, 0, 1000, 0.01, null, NaN, 1.9, Infinity, "900"]) {
    assert.throws(() => geometry(m), RangeError);
  }
  assert.equal(geometry(900).raw.ratio.toFixed(2), "19.37");
  assert.equal(geometry(10).scale.toFixed(3), geometry(990).scale.toFixed(3));
});

test("all slider settings match the Hessian from two separate row types", () => {
  for (let m = 1; m < 1000; m++) {
    const { raw, centered, scale, p } = geometry(m);
    // Curvature along (w,b) from the m ones and 1000-m zeros, plus L2.
    const q = (w, b) => m * (w + b) ** 2 / 4 + (1000 - m) * b ** 2 / 4 + 24 * w ** 2;
    const mapped = (u, a) => q(u * scale, a - p * scale * u);
    near(mapped(1, 0), 274);
    near(mapped(0, 1), 250);
    near(mapped(1, -1), 524);
    near(mapped(1, 1), 524);
    near(centered.ratio, 274 / 250);

    for (const [ellipse, curvature] of [[raw, q], [centered, mapped]]) {
      const angle = -ellipse.rotation * Math.PI / 180;
      const x = Math.cos(angle);
      const y = Math.sin(angle);
      const steep = curvature(x, y);
      const flat = curvature(-y, x);
      assert.ok(steep >= flat && flat > 0);
      near(ellipse.ratio, steep / flat);
      near(steep * (ellipse.short / 82) ** 2, flat);
      near(curvature(x - y, y + x), steep + flat);
    }
  }
});
