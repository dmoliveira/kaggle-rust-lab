'use strict';

// Integer hundredths avoid rounding an exact tie away when moving the slider.
const positiveParts = [[7, 10], [19, 0], [19, 60], [19, 50]];
const negativeParts = [[7, 30], [19, 0], [19, -50], [19, -25], [52, 25]];

function pairAudit(offset) {
  if (!Number.isInteger(offset) || Math.abs(offset) > 200) throw new RangeError('Offset out of range');
  const move = ([id, score]) => ({ id, score: score + (id === 19 ? offset : 0) });
  const positives = positiveParts.map(move);
  const negatives = negativeParts.map(move);
  const groups = new Map([7, 19, 52].map((id) => [id, { id, pairs: 0, wins: 0 }]));
  let total = 0;
  const matrix = positives.map((a) => negatives.map((b) => {
    const credit = a.score > b.score ? 1 : a.score === b.score ? 0.5 : 0;
    total += credit;
    const same = a.id === b.id;
    if (same) {
      const row = groups.get(a.id);
      row.pairs++;
      row.wins += credit;
    }
    return { credit, same };
  }));
  const valid = [...groups.values()].filter((r) => r.pairs > 0);
  const mean = (f) => valid.reduce((s, v) => s + f(v), 0) / valid.length;
  const rows = positives.length * negatives.length;
  return {
    positives, negatives, matrix, total, rows,
    groups: [...groups.values()],
    pooled: total / rows,
    equalGroups: mean((r) => r.wins / r.pairs),
    equalPairs: mean((r) => r.wins) / mean((r) => r.pairs),
  };
}

function perClass(kind) {
  const supports = [2, 1, 3, 0];
  const aucs = [6.5 / 8, 3 / 5, 6 / 9, null];
  if (!['equal', 'support'].includes(kind)) throw new RangeError('Unknown averaging rule');
  const weights = aucs.map((s, k) => s === null ? 0 : kind === 'equal' ? 1 : supports[k]);
  const total = weights.reduce((a, b) => a + b, 0);
  return {
    values: aucs,
    weights,
    result: aucs.reduce((sum, a, k) => sum + (a ?? 0) * weights[k], 0) / total,
  };
}

if (typeof module !== 'undefined') module.exports = { pairAudit, perClass };

if (typeof document !== 'undefined') {
  const get = (id) => document.getElementById(id);
  const cell = (tag, text) => {
    const el = document.createElement(tag);
    el.textContent = text;
    return el;
  };
  const ticks = get('offset');
  const part = (item, scope) => {
    const th = cell('th', 'L' + item.id);
    th.scope = scope;
    th.append(cell('span', (item.score / 100).toFixed(2)));
    return th;
  };
  function draw() {
    const value = Number(ticks.value);
    const audit = pairAudit(value);
    get('shift').value = (value > 0 ? '+' : '') + (value / 100).toFixed(2);
    const head = document.createElement('tr');
    head.append(cell('th', '+ / −'), ...audit.negatives.map((r) => part(r, 'col')));
    get('matrix-head').replaceChildren(head);
    get('matrix-body').replaceChildren(...audit.matrix.map((row, i) => {
      const line = document.createElement('tr');
      line.append(part(audit.positives[i], 'row'));
      for (const item of row) {
        const label = item.credit === 0.5 ? '½' : String(item.credit);
        const td = cell('td', label);
        td.className = (item.same ? 'same ' : 'other ') + (item.credit === 1 ? 'win' : item.credit ? 'tie' : 'loss');
        td.setAttribute('aria-label', label + (item.same ? ', same line' : ', different lines'));
        line.append(td);
      }
      return line;
    }));
    get('pooled').textContent = audit.pooled.toFixed(6);
    get('total').textContent = audit.total + ' points from 20 pairs';
    get('same-weight').textContent = audit.equalPairs.toFixed(6);
    get('mean-line').textContent = audit.equalGroups.toFixed(6);
    get('matrix').classList.toggle('dim', get('dim').checked);
  }
  ticks.addEventListener('input', draw);
  get('dim').addEventListener('change', draw);
  for (const b of document.querySelectorAll('[data-shift]')) {
    b.addEventListener('click', () => { ticks.value = b.dataset.shift; draw(); });
  }
  function average() {
    const kind = get('average').value;
    const v = perClass(kind);
    get('macro').textContent = v.result.toFixed(6);
    get('weights').textContent = 'Class weights  ' + v.weights.join('  ·  ');
    document.querySelectorAll('.class-weight').forEach((bar, k) => {
      bar.style.width = (100 * v.weights[k] / Math.max(...v.weights)) + '%';
    });
  }
  get('average').addEventListener('change', average);
  draw();
  average();
}
