'use strict';

// Integer hundredths make every nearest-neighbor decision exact.
const tray = [0, 1, 0, 1, 1, 0, 1, 0];
function classifyReadings(mode) {
  if (!['self', 'row', 'item'].includes(mode)) throw new RangeError('Unknown split');
  const rows = Array.from({ length: 16 }, (_, i) => {
    const item = Math.floor(i / 2);
    return {
      i, item, label: 'ABCDEFGH'[item] + (i % 2 + 1), origin: tray[item],
      position: 1000 * Math.floor(item / 2) + 20 * (item % 2) + i % 2,
      fold: mode === 'item' ? item % 2 : i % 2
    };
  });
  const matches = rows.map((query) => {
    const train = rows.filter((r) => mode === 'self' || r.fold !== query.fold);
    const distance = (r) => Math.abs(r.position - query.position);
    const nearest = train.reduce((a, b) => distance(b) < distance(a) ? b : a);
    const sibling = train.some((r) => r.i !== query.i && r.item === query.item);
    return { query, train, nearest, sibling, correct: query.origin === nearest.origin };
  });
  const pos = matches.filter((r) => r.query.origin === 1);
  const neg = matches.filter((r) => r.query.origin === 0);
  let wins = 0;
  for (const p of pos) {
    for (const n of neg) {
      const delta = p.nearest.origin - n.nearest.origin;
      wins += delta > 0 ? 1 : delta === 0 ? 0.5 : 0;
    }
  }
  return {
    matches, auc: wins / (pos.length * neg.length),
    correct: matches.filter((r) => r.correct).length, shared: matches.filter((r) => r.sibling).length
  };
}

function pooledRisk(mode) {
  const groups = new Map([
    ['separate', [[-1, -3], [2, 4]]],
    ['balanced', [[-1, 2], [-3, 4]]],
    ['swap', [[-1, 4], [-3, 2]]]
  ]);
  if (!groups.has(mode)) throw new RangeError('Unknown pairing');
  const negative = (z) => Math.max(0, z) + Math.log1p(Math.exp(-Math.abs(z)));
  const mean = (a) => a.reduce((s, v) => s + v, 0) / a.length;
  const workers = groups.get(mode).map((mixed, i) => {
    const certified = [2, 4][i];
    const base = 0.5 * negative(-certified);
    const correction = mean(mixed.map(negative)) - 0.5 * negative(certified);
    return { certified, mixed, base, correction, local: base + Math.max(0, correction) };
  });
  const pooled = mean(workers.map((w) => w.base)) + Math.max(0, mean(workers.map((w) => w.correction)));
  const apart = mean(workers.map((w) => w.local));
  return { workers, pooled, apart, excess: Math.max(0, apart - pooled) };
}

function mountSource() {
  const byId = (id) => document.getElementById(id);
  let active = 0;
  const container = byId('readings');
  const buttons = [];
  const description = (row) => row.label + ' · ' + (row.position / 100).toFixed(2);
  const sourceName = (row) => row.origin ? 'Reference' : 'Mixed';
  function render() {
    const split = document.querySelector('input[name="split"]:checked').value;
    const stats = classifyReadings(split);
    const { query, nearest, correct, train } = stats.matches[active];
    buttons.forEach((button, i) => {
      const row = stats.matches[i].query;
      const used = train.some((r) => r.i === i);
      const neighbor = nearest.i === i;
      button.setAttribute('aria-pressed', String(i === active));
      button.classList.toggle('nearest', neighbor);
      const status = (neighbor ? 'Nearest' : used ? 'In training' : 'Held out');
      button.lastChild.textContent = status;
      button.setAttribute('aria-label', [description(row), sourceName(row), status].join(', '));
    });
    const dist = Math.abs(query.position - nearest.position) / 100;
    byId('match').textContent = query.label + ' → ' + nearest.label + ' · Distance ' + dist.toFixed(2)
      + '. The model predicts ' + sourceName(nearest) + (correct ? ', which is correct.' : '. This item came from the other tray.');
    byId('source-auc').textContent = stats.auc.toFixed(2);
    byId('shared').textContent = stats.shared + ' / 16';
    byId('correct').textContent = stats.correct + ' / 16';
  }
  const rows = classifyReadings('row').matches.map((m) => m.query);
  for (let item = 0; item < 8; item++) {
    const group = document.createElement('div');
    group.className = 'item';
    const text = document.createElement('strong');
    text.textContent = 'ABCDEFGH'[item] + ' · ' + sourceName(rows[item * 2]);
    group.append(text);
    for (const row of rows.slice(2 * item, 2 * item + 2)) {
      const b = document.createElement('button');
      b.type = 'button';
      b.append(document.createTextNode(description(row)), document.createElement('small'));
      b.addEventListener('click', () => { active = row.i; render(); });
      buttons.push(b);
      group.append(b);
    }
    container.append(group);
  }
  const signed = (n) => (n < 0 ? '−' : '+') + Math.abs(n);
  function renderShards() {
    const mode = document.querySelector('input[name="shard"]:checked').value;
    const { workers, pooled, apart, excess } = pooledRisk(mode);
    document.querySelectorAll('.worker').forEach((node, index) => {
      const { mixed, correction } = workers[index];
      node.querySelector('.unseen').textContent = 'Mixed ' + mixed.map(signed).join(', ');
      const bar = node.querySelector('i');
      // Both bars have fixed endpoints at -2 and +2.
      bar.style.left = (50 + Math.min(0, 25 * correction)) + '%';
      bar.style.width = Math.abs(25 * correction) + '%';
      node.classList.toggle('negative', correction < 0);
      node.querySelector('.raw').textContent = 'Correction ' + (correction < 0 ? '−' : '+') + Math.abs(correction).toFixed(4);
    });
    byId('pooled').textContent = pooled.toFixed(6);
    byId('apart').textContent = apart.toFixed(6);
    byId('excess').textContent = (excess > 1e-12 ? '+' : '') + excess.toFixed(6);
    byId('loss-note').textContent = excess > 1e-12
      ? 'Worker ' + (workers.findIndex((w) => w.correction < 0) + 1) + ' has a negative correction. Clipping it before pooling prevents it from offsetting part of the other worker’s correction.'
      : 'Both corrections are positive. Clipping has no effect, so both calculations agree.';
  }
  byId('split-experiment').addEventListener('change', render);
  byId('shard-controls').addEventListener('change', renderShards);
  render();
  renderShards();
  byId('shard-controls').hidden = false;
  byId('split-experiment').hidden = false;
  document.documentElement.classList.add('source-ready');
}

if (typeof module !== 'undefined') module.exports = { classifyReadings, pooledRisk };
if (typeof document !== 'undefined' && document.getElementById('split-experiment')) mountSource();
