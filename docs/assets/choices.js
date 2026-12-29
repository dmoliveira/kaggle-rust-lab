'use strict';

(() => {
  // Rows are files. Columns are codecs A, B and C. Higher predictions rank first.
  const ranks = [[3, 1, 2], [1, 3, 2], [1, 2, 3], [2, 2, 1], [1, 3, 2]];
  const labels = 'ABC';
  const sum = xs => xs.reduce((a, b) => a + b, 0);

  function pack(k, size) {
    if (![1, 2, 3].includes(k) || !Number.isInteger(size) || size < 19 || size > 120) {
      throw new RangeError('Choose 1 to 3 attempts and 19 to 120 KiB.');
    }
    const sizes = [[10, 11, 17], [6, 5, 12], [8, 9, 3], [4, 4, 8], [20, size, 19]];
    const ideal = sizes.map(row => Math.min(...row));
    function run(fixed) {
      const rows = sizes.map((cost, i) => {
        const choices = [0, 1, 2];
        if (!fixed) choices.sort((a, b) => ranks[i][b] - ranks[i][a] || a - b);
        const picked = choices.slice(0, k);
        const value = Math.min(...picked.map(j => cost[j]));
        return { tried: picked.map(j => labels[j]).join(''), value, extra: value - ideal[i] };
      });
      return { rows, total: sum(rows.map(r => r.value)), hits: rows.filter(r => !r.extra).length };
    }
    const fixed = run(true), ranked = run(false);
    return { sizes, fixed, ranked, ideal: sum(ideal), attempts: k * sizes.length, delta: ranked.total - fixed.total };
  }

  // Two positives, then two negatives per fold. Integer half-credits preserve ties.
  function pairs(shift) {
    if (!Number.isInteger(shift) || shift < 0 || shift > 4) throw new RangeError('Shift must be 0 to 4.');
    const before = [[4, 3, 2, 1], [8, 7, 6, 5], [12, 11, 10, 9]];
    const after = [[4, 3, 2, 1], [4, 2, 3, 1], [4, 2, 3, 1]].map(
      (row, i) => row.map(x => x + i * shift)
    );
    const credits = groups => groups.map(p => groups.map(n =>
      sum(p.slice(0, 2).flatMap(x => n.slice(2).map(y => 1 + Math.sign(x - y))))
    ));
    const old = credits(before), next = credits(after);
    const delta = next.map((row, i) => row.map((v, j) => v - old[i][j]));
    const diagonal = grid => sum(grid.map((row, i) => row[i]));
    const within = diagonal(delta), total = sum(delta.flat());
    return {
      before, after, delta, within, between: total - within, total,
      old: sum(old.flat()), next: sum(next.flat()),
      oldWithin: diagonal(old), nextWithin: diagonal(next),
    };
  }

  if (typeof module !== 'undefined') module.exports = { pack, pairs };
  if (typeof document === 'undefined') return;
  const id = key => document.getElementById(key);
  const put = (key, value) => { id(key).textContent = value; };
  const signed = n => (n > 0 ? '+' : n < 0 ? '−' : '') + Math.abs(n);

  function update() {
    const size = Number(id('fifth').value);
    const k = Number(id('limit').value);
    const { fixed, ranked, ideal, attempts, delta } = pack(k, size);
    put('file-size', size + ' KiB');
    put('runs', attempts + ' attempts per policy');
    for (const [key, result] of [['fixed', fixed], ['ranked', ranked]]) {
      put(key + '-total', result.total + ' KiB');
      put(key + '-hits', result.hits + ' of 5 smallest');
      put(key + '-extra', (result.total - ideal) + ' extra');
      const bar = id(key + '-bar');
      result.rows.forEach((r, i) => {
        bar.children[i].style.width = (100 * r.value / 150) + '%';
        const cell = id('kept-' + i).children[key === 'fixed' ? 2 : 3];
        cell.children[0].textContent = r.tried;
        cell.children[1].textContent = r.value;
        cell.classList.toggle('miss', r.extra > 0);
      });
    }
    put('verdict', delta ? 'The ranker keeps ' + Math.abs(delta) + ' KiB ' +
      (delta > 0 ? 'more.' : 'less.') : 'The two archives are the same size.');
    put('last-size', size);
  }

  function compare() {
    const shift = Number(id('shift').value);
    const p = pairs(shift);
    put('shift-value', [0, shift, 2 * shift].map(signed).join(' / '));
    p.delta.forEach((row, i) => {
      row.forEach((x, j) => {
        const el = id('cell-' + i + j);
        el.textContent = signed(x / 2);
        el.dataset.sign = Math.sign(x);
      });
      put('new-' + i, p.after[i].join(' · '));
    });
    put('all-pairs', (p.next / 72).toFixed(4));
    put('change', signed(p.total / 2));
    put('across', signed(p.between / 2));
    put('summary', p.total > 0 ? 'Pooled AUC rises.' : p.total < 0 ? 'Pooled AUC falls.' : 'Pooled AUC ties.');
  }

  for (const key of ['limit', 'fifth']) id(key).addEventListener('input', update);
  id('shift').addEventListener('input', compare);
  document.querySelectorAll('[data-recipe]').forEach(btn => {
    btn.addEventListener('click', () => {
      const [k, size] = btn.dataset.recipe.split(',');
      id('limit').value = k;
      id('fifth').value = size;
      update();
    });
  });
  update();
  compare();
  document.querySelectorAll('.choices [disabled]').forEach(el => { el.disabled = false; });
})();
