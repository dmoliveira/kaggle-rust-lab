'use strict';

const shifts = (() => {
  const sites = ['North', 'South', 'West'];
  const times = ['Morning', 'Afternoon', 'Evening'];

  // Each represented customer waited 30 minutes. The last columns are
  // the forecasts. Blank intersections carry no customers or predictions.
  function shiftsAt(n) {
    if (!Number.isInteger(n) || n < 0 || n > 16) throw new RangeError('Customer count');
    return [
      [0, 0, n, 37, 32], [0, 1, 4, 32, 36],
      [1, 0, 4, 32, 36], [1, 1, 4, 37, 32], [1, 2, 4, 32, 32],
      [2, 1, 4, 32, 32],
    ].filter(row => row[2] > 0);
  }

  function error(rows) {
    const count = rows.reduce((n, r) => n + r[2], 0);
    if (!count) return null;
    function metric(power) {
      const cost = j => rows.reduce((s, r) => s + r[2] * Math.abs(r[j] - 30) ** power, 0);
      const a = cost(3);
      const b = cost(4);
      const mean = v => power === 1 ? v / count : Math.sqrt(v / count);
      return {old: mean(a), next: mean(b), gain: power === 1 ? (a - b) / count : mean(a) - mean(b), net: a - b};
    }
    return {count, mae: metric(1), rmse: metric(2)};
  }

  function matches(row, key) {
    const [i, j] = row;
    return key === 's' + i || key === 't' + j || key === 'c' + i + j;
  }

  function compare(n) {
    const rows = shiftsAt(n);
    const cases = [{key: 'all', label: 'All customers', score: error(rows)}];
    const add = (key, label) => {
      const rest = rows.filter(r => !matches(r, key));
      if (rows.length !== rest.length) cases.push({key, label, score: error(rest)});
    };
    sites.forEach((name, i) => add('s' + i, name + ' shop'));
    times.forEach((name, j) => add('t' + j, name + ' shift'));
    for (const [i, j] of rows) add('c' + i + j, sites[i] + ' ' + times[j].toLowerCase());
    return cases;
  }

  function describe(score) {
    const a = Math.sign(score.mae.net);
    const b = Math.sign(score.rmse.net);
    if (a === b) return a > 0 ? 'New wins both' : a < 0 ? 'Old wins both' : 'Both tie';
    const name = x => x > 0 ? 'new wins' : x < 0 ? 'old wins' : 'tie';
    return 'MAE ' + name(a) + ' · RMSE ' + name(b);
  }
  return {sites, times, shiftsAt, compare, error, matches, describe};
})();

if (typeof module !== 'undefined') module.exports = shifts;

if (typeof document !== 'undefined') {
  const $ = id => document.getElementById(id);
  const buttons = [...document.querySelectorAll('[data-omit]')];
  let omission = 'all';
  const change = x => (x > 0 ? '+' : x < 0 ? '−' : '') + Math.abs(x).toFixed(2);
  function render() {
    const n = Number($('north-count').value);
    const tests = shifts.compare(n);
    const full = tests[0].score;
    const picked = tests.find(x => x.key === omission) || tests[0];
    omission = picked.key;
    const r = picked.score;
    const keyLabel = omission === 'all' ? picked.label : 'Without ' + picked.label;
    $('count').textContent = n + (n === 1 ? ' customer' : ' customers');
    $('north-am').textContent = n || '—';
    for (const btn of buttons) {
      const k = btn.dataset.omit;
      const row = tests.find(x => x.key === k);
      const cell = k.startsWith('c');
      const removed = omission !== 'all' && cell && shifts.matches([+k[1], +k[2]], omission);
      btn.disabled = !row;
      btn.classList.toggle('removed', removed);
      btn.setAttribute('aria-pressed', String(k === omission));
      if (cell) {
        const name = shifts.sites[+k[1]] + ' ' + shifts.times[+k[2]].toLowerCase();
        const num = row ? full.count - row.score.count : 0;
        btn.setAttribute('aria-label', name + ', ' + num + (num === 1 ? ' customer' : ' customers') +
          (row ? ', old ' + btn.dataset.a + ', new ' + btn.dataset.b + ' minutes' : ', no observations'));
      }
    }
    $('subset').textContent = keyLabel;
    $('included').textContent = r.count + ' of ' + full.count + ' customers';
    $('winner').textContent = shifts.describe(r);
    for (const m of ['mae', 'rmse']) {
      const v = r[m];
      $(m + '-old').textContent = v.old.toFixed(2);
      $(m + '-new').textContent = v.next.toFixed(2);
      $(m + '-gain').textContent = change(v.gain);
      $(m + '-gain').dataset.direction = Math.sign(v.net);
      for (const who of ['old', 'next']) {
        $(m + '-' + who + '-bar').style.width = (100 * v[who] / 7).toFixed(5) + '%';
      }
    }
    const result = m => r[m].net > 0 ? 'new' : r[m].net < 0 ? 'old' : 'tie';
    $('arithmetic').textContent = 'Old minus new totals for these customers give ' +
      change(r.mae.net) + ' min of absolute error and ' + change(r.rmse.net) +
      ' min² of squared error.';
    $('status').textContent = keyLabel + '. ' + r.count + ' customers. MAE ' + result('mae') +
      ', gain ' + change(r.mae.gain) + ' minutes. RMSE ' + result('rmse') +
      ', gain ' + change(r.rmse.gain) + ' minutes.';
  }
  for (const b of buttons) {
    b.addEventListener('click', () => {
      omission = omission === b.dataset.omit ? 'all' : b.dataset.omit;
      render();
    });
  }
  const input = $('north-count');
  input.disabled = false;
  input.addEventListener('input', render);
  for (const preset of document.querySelectorAll('[data-demo]')) {
    preset.disabled = false;
    preset.addEventListener('click', () => {
      const [n, key] = preset.dataset.demo.split(',');
      input.value = n;
      omission = key;
      render();
    });
  }
  render();
}
