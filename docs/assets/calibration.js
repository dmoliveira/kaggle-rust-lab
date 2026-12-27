'use strict';

// Each forecast and observation is a multiple of a quarter, so all sums are exact.
function deliveryAudit(events) {
  if (!Array.isArray(events) || events.length !== 4 || events.some(x => x !== 0 && x !== 1)) {
    throw new RangeError('Supply four binary outcomes');
  }
  const groups = [0.25, 0.75].map((forecast, i) => {
    const late = events[2 * i] + events[2 * i + 1];
    const rate = late / 2;
    return { forecast, late, rate, gap: Math.abs(rate - forecast) };
  });
  const correct = 2 - groups[0].late + groups[1].late;
  return {
    correct,
    groups,
    confidence: Math.abs(correct / 4 - 0.75),
    positive: (groups[0].gap + groups[1].gap) / 2,
  };
}

// Rows correspond to exactly the two vectors in reproductions/paired_deletion.rs.
// Each pair is ordered good, defective. The units only determine the order.
const runs = [
  [7,  [3, 3], [8, 6]],
  [9,  [3, 2], [3, 5]],
  [16, [7, 1], [7, 3]],
  [21, [2, 7], [7, 4]],
];
function omittedRun(id = 0, item = 'both') {
  if ((id !== 0 && !runs.some(r => r[0] === id)) ||
      !['good', 'defective', 'both'].includes(item)) throw new RangeError('Invalid exclusion');
  const keep = (side) => runs.filter(r => r[0] !== id || (item !== 'both' && item !== side));
  const positives = keep('defective'), negatives = keep('good');
  const pairs = positives.length * negatives.length;
  const wins = (m) => positives.reduce((n, p) => n + negatives.reduce((a, q) => {
    return a + (p[m][1] > q[m][0] ? 1 : p[m][1] === q[m][0] ? 0.5 : 0);
  }, 0), 0);
  const a = wins(1), b = wins(2);
  return { pairs, a, b, delta: (a - b) / pairs };
}

if (typeof module !== 'undefined') module.exports = {deliveryAudit, omittedRun};

if (typeof document !== 'undefined') {
  const el = id => document.getElementById(id);
  const inputs = Array.from(document.querySelectorAll('#deliveries input'));
  function updateDeliveries() {
    const r = deliveryAudit(inputs.map(x => Number(x.checked)));
    r.groups.forEach((g, i) => {
      el('rate' + i).textContent = g.late + '/2 late · ' + (g.rate * 100) + '%';
      el('dot' + i).style.left = (g.rate * 100) + '%';
    });
    el('correct').textContent = r.correct + '/4 correct · ' + (r.correct * 25) + '%';
    el('dot2').style.left = (r.correct * 25) + '%';
    el('event-error').textContent = (r.positive * 100) + ' pp';
    el('winner-error').textContent = (r.confidence * 100) + ' pp';
    el('interpretation').textContent = r.positive === r.confidence
      ? 'The two errors now agree. The groups still answer different questions.'
      : 'Grouping by confidence hides ' + ((r.positive - r.confidence) * 100) + ' percentage points of error.';
  }
  for (const x of inputs) x.addEventListener('change', updateDeliveries);
  el('reset').addEventListener('click', () => {
    inputs.forEach(x => { x.checked = x.defaultChecked; });
    updateDeliveries();
  });
  function updateRuns() {
    const id = Number(el('omit').value);
    el('which').disabled = id === 0;
    const row = omittedRun(id, el('which').value);
    for (const key of ['a', 'b']) {
      el('rank-' + key).textContent = (row[key] / row.pairs).toFixed(6);
      el('credit-' + key).textContent = row[key] + ' / ' + row.pairs + ' points';
    }
    el('difference').textContent = (row.delta > 0 ? '+' : '') + row.delta.toFixed(6);
    el('winner').textContent = row.delta > 0 ? 'A leads' : row.delta < 0 ? 'B leads' : 'Tie';
    el('marker').style.left = (50 + row.delta * 100) + '%';
  }
  for (const id of ['omit', 'which']) el(id).addEventListener('change', updateRuns);
  updateDeliveries();
  updateRuns();
}
