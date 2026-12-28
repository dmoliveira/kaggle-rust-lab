'use strict';

// Board values have exactly five decimal places. Subtract their displayed units.
function units(value) {
  if (typeof value !== 'string' || !/^0\.\d{5}$/.test(value)) throw new Error('Invalid AUC');
  return Number(value.slice(2));
}

function compareFiles(files, candidate, reference) {
  const find = (key) => {
    const hits = files.filter((f) => f.file === key);
    if (hits.length !== 1 || !/^[ABCDF]$/.test(key)) throw new Error('Unknown entry');
    return hits[0];
  };
  const a = find(candidate);
  const b = find(reference);
  const describe = (stage) => {
    const diff = units(a[stage]) - units(b[stage]);
    if (diff === 0) return 'tied';
    return (diff > 0 ? 'gained ' : 'lost ') + (Math.abs(diff) / 100000).toFixed(5);
  };
  if (a === b) return 'Both choices are the same file. Choose a second file to see the difference.';
  return candidate + ' versus ' + reference + ' ' + describe('public') + ' on public rows and ' +
    describe('private') + ' on private rows.';
}

function orderRows(a, b, order) {
  const sign = { order: 0, up: -1, down: 1 }[order];
  if (!Number.isFinite(sign)) throw new Error('Unknown order');
  return sign * (Number(a.shift) - Number(b.shift)) || Number(a.order) - Number(b.order);
}

function showReview() {
  const byId = (id) => document.getElementById(id);
  const candidate = byId('candidate');
  const reference = byId('reference');
  const files = Array.from(document.querySelectorAll('.pair[data-file]'), (row) => row.dataset);
  const redraw = () => {
    byId('difference').textContent = compareFiles(files, candidate.value, reference.value);
  };
  candidate.addEventListener('change', redraw);
  reference.addEventListener('change', redraw);
  byId('swap').addEventListener('click', () => {
    [candidate.value, reference.value] = [reference.value, candidate.value];
    redraw();
  });
  redraw();
  document.querySelector('.versus').hidden = false;
  const body = byId('changes').tBodies[0];
  const rows = Array.from(body.rows);
  const choices = Array.from(document.querySelectorAll('button[data-show]'));
  const sort = byId('sort');
  let view = 'all';
  function render() {
    for (const b of choices) b.setAttribute('aria-pressed', String(b.dataset.show === view));
    rows.sort((a, b) => orderRows(a.dataset, b.dataset, sort.value));
    let count = 0;
    for (const row of rows) {
      row.hidden = view !== 'all' && row.dataset.change !== view;
      if (!row.hidden) count++;
      body.append(row);
    }
    byId('shown').textContent = String(count) + ' shown';
  }
  for (const button of choices) button.addEventListener('click', () => {
    view = button.dataset.show;
    render();
  });
  sort.addEventListener('change', render);
  render();
  document.querySelector('.filters').hidden = false;
}

if (typeof document !== 'undefined') showReview();
if (typeof module !== 'undefined') module.exports = { compareFiles, orderRows };
