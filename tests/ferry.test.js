'use strict';

const {test} = require('node:test');
const assert = require('node:assert/strict');
const {forecast} = require('../docs/assets/ferry.js');

function near(actual, expected) {
  assert.ok(Math.abs(actual - expected) < 1e-12, actual + ' vs ' + expected);
}

const types = ['none', 'timetable', 'weather'];
const timetable = [.10, .50, .90, .50];
const weather = [.50, .10, .50, .90];
const y = [0, 0, 1, 1];

function objective(copy, s, strength) {
  const w = copy === 'none' ? [s, 1 - s] : copy === 'timetable'
    ? [s / 2, 1 - s, s / 2] : [s, (1 - s) / 2, (1 - s) / 2];
  const penalty = w.reduce((a, val) => a + (val - 1 / w.length) ** 2, 0);
  const mse = y.reduce((a, val, i) =>
    a + (s * timetable[i] + (1 - s) * weather[i] - val) ** 2, 0) / y.length;
  return {mse, total: mse + strength * penalty};
}

test('copying either feed shifts the estimate in opposite directions', () => {
  const [base, time, sky] = types.map(k => forecast(k, .16));
  near(base.late, .45);
  near(time.late, .52);
  near(sky.late, .38);
  near(time.brier, .0916);
  assert.deepEqual([base.hold, time.hold, sky.hold], [false, true, false]);
});

test('the 50% boundary belongs to the hold decision', () => {
  near(forecast('timetable', .08).late, .50);
  assert.equal(forecast('timetable', .08).hold, true);
  assert.equal(forecast('timetable', .079999).hold, false);
  assert.equal(forecast('timetable', .080001).hold, true);
  for (const k of types) near(forecast(k, 0).late, .45);
});

test('each of 195 settings minimizes the directly evaluated four-trip objective', () => {
  for (const k of types) {
    for (let point = 0; point <= 64; point++) {
      const strength = point / 100;
      const trial = forecast(k, strength);
      assert.ok(trial.weights.every(w => w >= 0 && w <= 1));
      near(trial.weights.reduce((a, v) => a + v), 1);
      const linked = trial.weights[0] + (k === 'timetable' ? trial.weights[2] : 0);
      near(trial.s, linked);
      near(trial.late, linked * .80 + (1 - linked) * .10);
      const plus = objective(k, trial.s + .01, strength);
      const middle = objective(k, trial.s, strength);
      const minus = objective(k, trial.s - .01, strength);
      near(plus.total, minus.total);
      assert.ok(middle.total < minus.total && middle.total < plus.total);
      near(middle.mse, trial.brier);
      assert.equal(trial.hold, k === 'timetable' && point >= 8);
    }
  }
});

test('bad inputs are rejected', () => {
  for (const bad of [-1, '0.16', null, NaN, Infinity, 1.0001]) {
    assert.throws(() => forecast('timetable', bad), RangeError);
  }
  assert.throws(() => forecast('other', .16), RangeError);
});
