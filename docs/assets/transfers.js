'use strict';

(() => {
  const calls = [1, 0, 1, 1, 0, 0];
  const a = [90, 40, 80, 45, 75, 35];
  const b = [65, 65, 45, 92, 25, 35];

  // Scan each connected set independently. The Rust routine uses a disjoint-set structure.
  function connections(join, group) {
    const legs = ['AB', 'BC', 'CD', join ? 'DF' : 'EF', 'FG', 'HI'];
    const assigned = new Map();
    let count = 0;
    for (const [left] of legs) {
      if (assigned.has(left)) continue;
      const queue = [left];
      while (queue.length) {
        const stop = queue.pop();
        if (assigned.has(stop)) continue;
        assigned.set(stop, count);
        for (const pair of legs) if (pair.includes(stop)) queue.push(...pair);
      }
      count++;
    }
    const folds = legs.map(([source], i) => group ? assigned.get(source) : i % 3);
    const seen = new Map();
    legs.forEach((leg, i) => {
      for (const stop of leg) {
        if (!seen.has(stop)) seen.set(stop, new Set());
        seen.get(stop).add(folds[i]);
      }
    });
    return { legs, count, folds, shared: [...seen].filter(([, rows]) => rows.size > 1).map(([name]) => name) };
  }

  function precision(y, scores, weights) {
    if (!y.length || y.length !== scores.length || y.length !== weights.length ||
      !y.every(v => v === 0 || v === 1) || !scores.every(Number.isFinite) ||
      !weights.every(v => Number.isSafeInteger(v) && v >= 0)) throw new RangeError('Check labels, scores and row counts');
    const order = scores.map((score, i) => ({ score, w: weights[i], hits: weights[i] * y[i] }))
      .filter(r => r.w).sort((x, z) => z.score - x.score);
    let total = 0;
    let hits = 0;
    let sum = 0;
    const steps = [];
    for (let i = 0; i < order.length;) {
      const score = order[i].score;
      const prev = hits;
      do {
        total += order[i].w;
        hits += order[i++].hits;
      } while (i < order.length && order[i].score === score);
      if (hits > prev) {
        sum += (hits - prev) * (hits / total);
        steps.push({ score, total, hits, added: hits - prev });
      }
    }
    return { value: hits ? sum / hits : null, steps };
  }

  function compare(picks) {
    if (picks.length !== 3 || !picks.every(v => [1, 2, 3].includes(v))) throw new RangeError('Choose three networks');
    const weights = [1, 1, 1, 2, 2, 3].map(n => picks.filter(k => k === n).length);
    const first = precision(calls, a, weights);
    const second = precision(calls, b, weights);
    const delta = first.value === null ? null : first.value - second.value;
    return { first, second, weights, delta };
  }

  if (typeof module === 'object') module.exports = { connections, precision, compare };
  if (typeof document === 'undefined') return;
  const get = id => document.getElementById(id);
  const scheme = get('group-stops');
  const shift = get('new-stop');
  const selects = [get('draw-one'), get('draw-two'), get('draw-three')];
  const chart = get('routes');
  function paint() {
    const { count, shared, legs, folds } = connections(shift.checked, scheme.checked);
    const labels = ['A', 'B', 'C', 'D', shift.checked ? 'D' : 'E', 'F', 'G', 'H', 'I'];
    labels.forEach((key, i) => {
      const point = get('pt-' + i);
      point.querySelector('text').textContent = key;
      point.classList.toggle('shared', shared.includes(key));
    });
    folds.forEach((fold, i) => {
      get('line-' + i).setAttribute('class', 'fold-' + (fold + 1));
      get('fold-' + i).textContent = 'F' + (fold + 1);
    });
    get('transfer-link').setAttribute('visibility', shift.checked ? 'visible' : 'hidden');
    get('map-label').textContent = legs.map(([x, y], i) => x + ' to ' + y + ' in fold ' + (folds[i] + 1)).join('. ');
    get('leaks').textContent = shared.length;
    get('networks').textContent = count;
    get('folds').textContent = new Set(folds).size;
    chart.classList.toggle('clean', !shared.length);
    const base = shared.length ? 'Stops in multiple folds include ' + shared.join(', ') + '.' : 'Every stop belongs to one fold.';
    get('reading').textContent = base + (shift.checked ? ' The transfer leaves only two independent networks. Three isolated folds are impossible.' :
      scheme.checked ? ' The three validation folds hold three, two and one leg respectively.' : ' Separate checks on the two columns each report zero.');
  }

  function redraw() {
    const picks = selects.map(s => Number(s.value));
    const { first, second, weights, delta } = compare(picks);
    for (const [key, r] of [['a', first], ['b', second]]) {
      get('value-' + key).textContent = r.value === null ? 'Undefined' : r.value.toFixed(4);
      get('bar-' + key).style.width = (100 * (r.value || 0)) + '%';
      get('hits-' + key).textContent = r.steps.map(s => (s.added > 1 ? s.added + ' × ' : '') + s.hits + '/' + s.total).join(' + ') || 'No late legs';
    }
    weights.forEach((value, i) => {
      const el = get('copies-' + i);
      el.textContent = value;
      el.parentElement.classList.toggle('skipped', !value);
    });
    const verdict = delta === null ? 'No positive examples. Neither forecast has an average precision for this draw.' :
      (delta === 0 ? 'The forecasts tie.' : (delta > 0 ? 'A' : 'B') + ' leads by ' + Math.abs(delta).toFixed(4) + '.');
    get('verdict').textContent = verdict;
    get('positive-count').textContent = weights.reduce((n, v, i) => n + v * calls[i], 0);
  }
  for (const el of [scheme, shift]) el.addEventListener('change', paint);
  for (const el of selects) el.addEventListener('change', redraw);
  for (const el of document.querySelectorAll('button[data-draw]')) {
    el.addEventListener('click', () => {
      selects.forEach((s, i) => { s.value = el.dataset.draw[i]; });
      redraw();
    });
  }
  paint();
  redraw();
  document.querySelectorAll('.transfers [disabled]').forEach(el => { el.disabled = false; });
})();
