'use strict';

// Independent synthetic fixtures from TR-20 and SK-763. No contest files are used.
function errorParts(mode, secondWeight = 3) {
  const variants = {
    fixed: [6, 10, 38, 78, 999],
    moving: [6, 6, 42, 78, 999],
    mixed: [6, 10, 42, 78, 999],
  };
  if (!Object.hasOwn(variants, mode) || !Number.isInteger(secondWeight) ||
      secondWeight < 0 || secondWeight > 8) throw new RangeError('Unknown pattern or weight');
  const actual = [4, 8, 40, 80, 9];
  const weight = [1, 1, secondWeight, secondWeight, 0];
  const errors = variants[mode].map((p, i) => p - actual[i]);
  const mass = weight.reduce((a, b) => a + b, 0);
  const average = actual.reduce((s, y, i) => s + weight[i] * y, 0) / mass;
  let between = 0, within = 0, squared = 0, absolute = 0, variance = 0;
  for (let j = 0; j < actual.length; j += 2) {
    // In this toy dataset adjacent pairs belong to the same instrument.
    const rows = j + 1 === actual.length ? [j] : [j, j + 1];
    const total = rows.reduce((s, i) => s + weight[i], 0);
    if (!total) continue;
    const bias = rows.reduce((s, i) => s + weight[i] * errors[i], 0) / total;
    between += total * bias ** 2;
    for (const i of rows) {
      within += weight[i] * (errors[i] - bias) ** 2;
      squared += weight[i] * errors[i] ** 2;
      absolute += weight[i] * Math.abs(errors[i]);
      variance += weight[i] * (actual[i] - average) ** 2;
    }
  }
  return {
    errors: errors.slice(0, 4), rmse: Math.sqrt(squared / mass), mae: absolute / mass,
    r2: 1 - squared / variance, bias: Math.sqrt(between / mass),
    variation: Math.sqrt(within / mass), share: between / squared,
  };
}

function filterReadings(later = 8, halfLife = 1) {
  if (!Number.isFinite(later) || later < 0 || later > 100 ||
      !Number.isFinite(halfLife) || halfLife < 0.5 || halfLife > 4) {
    throw new RangeError('Invalid measurement or half-life');
  }
  const rows = [
    [111, 'A', 0, 100], [222, 'A', 1, 80], [333, 'B', 4, later],
    [444, 'B', 2, 0], [555, 'C', 2, 20], [666, 'C', 3, 12],
  ].map(([id, group, time, x]) => ({ id, group, time, x }));
  const update = (prev, x, dt) => x + (prev - x) * 2 ** (-dt / halfLife);
  let prev = rows[0].x;
  for (const row of rows) {
    // Deliberately flawed reference. Treats file position as a single, regular series.
    row.global = prev = update(prev, row.x, 1);
  }
  const test = rows.slice(2);
  const state = new Map();
  for (const row of [...test].sort((a, b) => a.time - b.time)) {
    const last = state.get(row.group);
    row.grouped = last ? update(last.grouped, row.x, row.time - last.time) : row.x;
    state.set(row.group, row);
  }
  return test;
}

if (typeof module !== 'undefined') module.exports = { errorParts, filterReadings };
if (typeof document !== 'undefined') {
  const get = id => document.getElementById(id);
  const show = (id, text) => { get(id).textContent = text; };
  function compare() {
    const weight = Number(get('weight').value);
    const r = errorParts(get('pattern').value, weight);
    show('mass', String(weight));
    show('common', 'RMSE ' + r.rmse.toFixed(2) + '  ·  MAE ' + r.mae.toFixed(2) +
      '  ·  R² ' + r.r2.toFixed(6));
    r.errors.forEach((val, i) => {
      const point = get('e' + i);
      point.textContent = (val < 0 ? '−' : '+') + Math.abs(val);
      point.className = val < 0 ? 'negative' : 'positive';
    });
    get('instrument-b').classList.toggle('unused', weight === 0);
    show('b-mass', weight === 0 ? 'Excluded' : 'Weight ' + weight + ' each');
    const pct = (100 * r.share).toFixed(1);
    const rest = (100 - Number(pct)).toFixed(1);
    get('share').style.width = pct + '%';
    show('bias', pct + '%');
    show('variation', rest + '%');
    show('identity', r.bias.toFixed(3) + '² + ' + r.variation.toFixed(3) + '² ≈ ' +
      r.rmse.toFixed(3) + '²');
    show('diagnosis', r.share === 1 ? 'Each included instrument misses by a constant amount.' :
      r.share === 0 ? 'Each instrument is right on average, despite missing every reading.' :
        'A has a fixed offset. B is right on average. The weight determines how much each contributes.');
  }
  function recalculate() {
    const later = Number(get('later').value);
    const half = Number(get('half').value);
    const rows = filterReadings(later, half);
    show('level', String(later));
    show('half-label', String(half));
    for (const row of rows) {
      show('v' + row.id, String(row.x));
      for (const key of ['global', 'grouped']) show(key + row.id, row[key].toFixed(3));
    }
    show('explain', 'At time 2 the file-order estimate for B is ' + rows[1].global.toFixed(3) +
      '. Its time-ordered estimate stays at zero. At time 4, B’s own history gives ' +
      rows[0].grouped.toFixed(3) + '.');
  }
  for (const id of ['weight', 'pattern']) get(id).addEventListener('input', compare);
  for (const id of ['half', 'later']) get(id).addEventListener('input', recalculate);
  get('restore').addEventListener('click', () => {
    for (const [id, value] of [['later', 8], ['half', 1]]) get(id).value = value;
    recalculate();
  });
  compare();
  recalculate();
}
