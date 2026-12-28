'use strict';

// The values are absolute errors in minutes. Each candidate error is 2.
const depots = 'ABC';
const families = 'XYZ';
const grid = [[[5, 5], [4], []], [[1], [1], [3]], [[], [1], [1, 1]]];
const times = (axis, x) => Array.from(x).filter((k) => k === axis).length;
const triples = (axis) => Array.from({ length: 27 }, (_, i) =>
  axis[Math.floor(i / 9)] + axis[Math.floor(i / 3) % 3] + axis[i % 3]);

function cells(sites, models, size) {
  if (typeof sites !== 'string' || typeof models !== 'string' ||
      sites.length !== size || models.length !== size ||
      !/^[ABC]+$/.test(sites) || !/^[XYZ]+$/.test(models)) throw new Error('Unknown selection');
  return grid.flatMap((row, i) => row.map((errors, j) => {
    const left = times(depots[i], sites);
    const right = times(families[j], models);
    return {
      name: depots[i] + families[j], errors,
      role: Number(left > 0) + 2 * Number(right > 0),
      count: left * right,
    };
  }));
}

function partition(site, family) {
  const rows = cells(site, family, 1);
  const sizes = [0, 0, 0, 0];
  for (const r of rows) sizes[r.role] += r.errors.length;
  return { rows, sizes };
}

function compare(sites, models) {
  const rows = cells(sites, models, 3);
  let n = 0, absolute = 0, squared = 0, pairs = 0;
  for (const cell of rows) {
    if (cell.errors.length === 0) continue;
    pairs += cell.count;
    for (const a of cell.errors) {
      n += cell.count;
      absolute += cell.count * a;
      squared += cell.count * a * a;
    }
  }
  const outcome = (value) => value > 0 ? 'better' : value < 0 ? 'worse' : 'tie';
  return {
    rows, n, pairs, absolute, squared,
    mae: n ? outcome(absolute - 2 * n) : 'empty',
    rmse: n ? outcome(squared - 4 * n) : 'empty',
    maeGain: n ? (absolute - 2 * n) / n : null,
    rmseGain: n ? Math.sqrt(squared / n) - 2 : null,
  };
}

function study() {
  const matrix = Array.from({ length: 3 }, () => [0, 0, 0]);
  let empty = 0, accepted = 0;
  const index = ['worse', 'tie', 'better'];
  for (const a of triples(depots)) for (const b of triples(families)) {
    const r = compare(a, b);
    if (r.n === 0) empty++;
    else matrix[index.indexOf(r.mae)][index.indexOf(r.rmse)]++;
    if (r.pairs === 7) accepted++;
  }
  return { matrix, empty, accepted };
}

function run() {
  const id = (k) => document.getElementById(k);
  const buttons = Array.from(document.querySelectorAll('[data-cell]'));
  const roles = ['Train', 'Depot only', 'Family only', 'Both new'];
  function select(key) {
    const { rows, sizes } = partition(key[0], key[1]);
    for (let i = 0; i < buttons.length; i++) {
      const b = buttons[i], row = rows[i];
      b.dataset.role = String(row.role);
      b.setAttribute('aria-pressed', String(row.name === key));
      b.querySelector('small').textContent = row.errors.length ? roles[row.role] : 'No sessions';
    }
    sizes.forEach((count, i) => { id('n' + i).textContent = count; });
    id('split-answer').textContent = sizes[3] === 0
      ? 'No session used ' + key[1] + ' at ' + key[0] + '. We can make this split, but there is no error to measure for the two new groups together.'
      : 'Keep ' + sizes[0] + ' training sessions. Set aside ' + (sizes[1] + sizes[2]) +
        ' that share exactly one group with ' + key + '. That leaves ' +
        sizes[3] + (sizes[3] === 1 ? ' session' : ' sessions') + ' to test both at once.';
  }
  for (const b of buttons) {
    b.disabled = false;
    b.addEventListener('click', () => select(b.dataset.cell));
  }
  select('BY');
  const sites = id('row-draw'), types = id('col-draw');
  for (const [selectBox, axis] of [[sites, depots], [types, families]]) {
    for (const value of triples(axis)) selectBox.add(new Option(value, value));
    selectBox.addEventListener('change', () => refresh());
  }
  const pretty = (v) => v == null ? '—' : (v > 0 ? '+' : '') + v.toFixed(3).replace('-', '−');
  function refresh() {
    const d = compare(sites.value, types.value);
    d.rows.forEach((r, i) => {
      const col = id('weight-' + i);
      col.textContent = r.errors.length ? String(r.count * r.errors.length) : '—';
      col.dataset.used = String(r.count > 0 && r.errors.length > 0);
      col.setAttribute('aria-label', r.name + (r.errors.length ? ', sessions ' + col.textContent : ', no data'));
    });
    id('observed').textContent = d.n;
    id('mae').textContent = pretty(d.maeGain);
    id('rmse').textContent = pretty(d.rmseGain);
    const meaning = (name, word) => name + ({ better: ' falls', worse: ' rises', tie: ' ties' }[word]);
    id('explain').textContent = d.n
      ? meaning('MAE', d.mae) + ' and ' + meaning('RMSE', d.rmse) +
        '. For the old forecast, MAE is ' + d.absolute + ' ÷ ' + d.n +
        ' and RMSE is √(' + d.squared + ' ÷ ' + d.n +
        '). Both errors are two minutes for the new forecast.'
      : 'This draw has no readings. Neither score is defined. Count the draw separately.';
    for (const b of document.querySelectorAll('[data-draw]')) {
      b.setAttribute('aria-pressed', String(b.dataset.draw === sites.value + types.value));
    }
  }
  function preset(key) {
    sites.value = key.slice(0, 3);
    types.value = key.slice(3);
    refresh();
  }
  for (const b of document.querySelectorAll('[data-draw]')) {
    b.addEventListener('click', () => preset(b.dataset.draw));
  }
  preset('ABCXYZ');
  const s = study();
  for (const [i, td] of Array.from(document.querySelectorAll('#outcomes tbody td')).entries()) {
    td.textContent = String(s.matrix.flat()[i]);
  }
  id('empty-count').textContent = String(s.empty);
  for (const panel of document.querySelectorAll('.requires-script')) panel.hidden = false;
}

if (typeof document !== 'undefined') run();
if (typeof module !== 'undefined') module.exports = { partition, compare, triples, study };
