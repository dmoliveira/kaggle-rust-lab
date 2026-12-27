'use strict';

// Actual assignments from the synthetic TR-15 example at seed 42.
// Each site contributes four observations in row-major order.
const assignments = {
  lab:        [1,1,1,1, 3,3,0,0, 0,0,3,3, 2,2,2,2],
  instrument: [1,1,1,1, 3,0,3,0, 0,3,0,3, 2,2,2,2],
  pair:       [1,1,1,3, 0,3,0,2, 2,3,3,0, 1,2,0,2],
  component:  [3,3,3,3, 0,0,0,0, 1,1,1,1, 2,2,2,2],
};
function overlap(name) {
  if (!Object.hasOwn(assignments, name)) throw RangeError('Unknown grouping');
  const folds = assignments[name];
  const groups = Array.from({ length: 8 }, (_, k) => Math.floor(k / 2) * 4);
  const labs = groups.map((i, k) => i + (k % 2) * 2);
  const tools = groups.map((i, k) => i + k % 2);
  return {
    labs: labs.filter((i) => folds[i] !== folds[i + 1]).length,
    tools: tools.filter((i) => folds[i] !== folds[i + 2]).length,
    folds: Array.from(folds),
  };
}
function cutoff(weight) {
  if (!Number.isFinite(weight) || weight < 0 || weight > 1) throw RangeError('Invalid weight');
  const low = weight + 0.7 * (1 - weight);
  const high = 0.5 * weight + 1 - weight;
  const winner = Math.abs(low - high) < 1e-14 ? 'Tie' : low > high ? '0.5' : '0.7';
  return { low, high, winner };
}

if (typeof module !== 'undefined') module.exports = { overlap, cutoff };
if (typeof document !== 'undefined') {
  const id = (name) => document.getElementById(name);
  function draw(plan) {
    const result = overlap(plan);
    id('split-count').textContent = 'Split across folds · ' + result.labs + ' of 8 labs and ' +
      result.tools + ' of 8 instruments';
    for (const btn of document.querySelectorAll('[data-grouping]')) {
      btn.setAttribute('aria-pressed', String(btn.dataset.grouping === plan));
    }
    const sites = [];
    for (let i = 0; i < 4; i++) {
      const site = document.createElement('div');
      site.className = 'site';
      const head = document.createElement('b');
      head.textContent = 'Site ' + (i + 1);
      site.append(head);
      for (let j = 0; j < 4; j++) {
        const cell = document.createElement('span');
        const fold = result.folds[4 * i + j];
        cell.dataset.fold = fold;
        cell.textContent = String.fromCharCode(65 + fold);
        cell.setAttribute('role', 'img');
        cell.setAttribute('aria-label', 'Lab ' + (2*i + Math.floor(j/2) + 1) +
          ', instrument ' + (2*i + j%2 + 1) + ', fold ' + cell.textContent);
        site.append(cell);
      }
      sites.push(site);
    }
    id('campus').replaceChildren(...sites);
  }
  function recalculate() {
    const w = Number(id('influence').value) / 120;
    const score = cutoff(w);
    id('small-weight').textContent = (100*w).toFixed(1) + '%';
    for (const key of ['low', 'high']) {
      id(key + '-score').textContent = score[key].toFixed(4);
      id(key + '-bar').style.width = (score[key]*100) + '%';
    }
    id('best-cut').textContent = score.winner === 'Tie' ? 'Both cutoffs tie' : 'Choose ' + score.winner;
    for (const btn of document.querySelectorAll('[data-influence]')) {
      btn.setAttribute('aria-pressed', String(btn.dataset.influence === id('influence').value));
    }
  }
  for (const btn of document.querySelectorAll('[data-grouping]')) {
    btn.addEventListener('click', () => draw(btn.dataset.grouping));
  }
  for (const btn of document.querySelectorAll('[data-influence]')) {
    btn.addEventListener('click', () => { id('influence').value = btn.dataset.influence; recalculate(); });
  }
  id('influence').addEventListener('input', recalculate);
  draw('pair');
  recalculate();
  for (const demo of document.querySelectorAll('.split-demo')) demo.hidden = false;
}
