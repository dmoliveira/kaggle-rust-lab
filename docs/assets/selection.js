'use strict';

// Each trial is a fair coin on every independent case. A repeated forecast is identical on every case.
function bestOf(n, candidates, threshold = 70) {
  if (!Number.isInteger(n) || n < 1 || n > 200 ||
      !Number.isInteger(candidates) || candidates < 1 || candidates > 100 ||
      !Number.isInteger(threshold) || threshold < 1 || threshold > 100) {
    throw new RangeError('Use 1 to 200 cases, 1 to 100 candidates and a whole percentage.');
  }
  // Sum P(max >= k) for k = 1...n. Start at the upper tail to avoid cancellation.
  let mass = 2 ** -n;
  let upper = 0;
  let hits = 0;
  let chance = 0;
  const cutoff = Math.ceil(n * threshold / 100);
  for (let k = n; k > 0; k--) {
    upper = Math.min(1, upper + mass);
    const any = -Math.expm1(candidates * Math.log1p(-upper));
    hits += any;
    if (k === cutoff) chance = any;
    mass *= k / (n - k + 1);
  }
  return { expected: hits / n, fresh: 0.5, chance, cutoff };
}

const items = [
  { key: 2, before: [6], after: [2] },
  { key: 17, before: [1, 1, 1], after: [2, 2, 2] },
  { key: 42000, before: [2, 3], after: [1.5, 2] },
  { key: 97, before: [1, 1, 1, 1], after: [0, 0, 0, 3] }
];

function compareErrors(draw) {
  if (!Array.isArray(draw) || draw.length === 0 || draw.length > 4) throw new RangeError('Choose one to four items.');
  const sample = draw.map(key => {
    const item = items.find(row => row.key === key);
    if (!item) throw new RangeError('Unknown item');
    return item;
  });
  const losses = name => {
    const series = sample.flatMap(row => row[name]);
    return {
      mae: series.reduce((sum, a) => sum + a, 0) / series.length,
      rmse: Math.sqrt(series.reduce((sum, a) => sum + a * a, 0) / series.length),
      readings: series.length
    };
  };
  const a = losses('before'), b = losses('after');
  return { mae: a.mae - b.mae, rmse: a.rmse - b.rmse, readings: a.readings };
}

function countOutcomes() {
  const counts = Array.from({ length: 3 }, () => [0, 0, 0]);
  for (const a of items) for (const b of items) for (const c of items) for (const d of items) {
    const changes = compareErrors([a.key, b.key, c.key, d.key]);
    counts[1 + Math.sign(changes.mae)][1 + Math.sign(changes.rmse)]++;
  }
  return counts;
}

// Eight item-level reductions in absolute error. The same sign applies to every model on an item.
function signReference(mode) {
  const worse = ['h', 'ab', 'cde'];
  const patterns = { preset: [0], pair: [0, 1], trio: [0, 1, 2], clones: [0, 0, 0] };
  if (!Object.hasOwn(patterns, mode)) throw new RangeError('Unknown candidate set');
  const columns = patterns[mode];
  const vectors = columns.map(col => Array.from('abcdefgh', key => worse[col].includes(key) ? -1 : 1));
  const total = (row, mask) => row.reduce((s, v, j) => s + (mask & (1 << j) ? -v : v), 0);
  const scores = vectors.map(row => total(row, 0));
  const target = Math.max(...scores);
  const original = scores.map(() => 0), family = scores.map(() => 0);
  const hits = [];
  for (let mask = 0; mask < 256; mask++) {
    const sums = vectors.map(row => total(row, mask));
    const best = Math.max(...sums);
    scores.forEach((v, j) => {
      if (sums[j] >= v) original[j]++;
      if (best >= v) family[j]++;
    });
    hits.push(best >= target ? sums[0] >= target ? 1 : 2 : 0);
  }
  return { means: scores.map(s => s / 8), original, family, hits };
}

if (typeof module !== 'undefined' && module.exports) {
  module.exports = { bestOf, compareErrors, countOutcomes, signReference };
}

if (typeof document !== 'undefined') {
  const get = id => document.getElementById(id);
  const ns = 'http://www.w3.org/2000/svg';
  const pct = x => (100 * x).toFixed(1) + '%';
  const signed = d => (d < 0 ? '−' : d > 0 ? '+' : '') + Math.abs(d).toFixed(3);
  function renderChart(n, m, independent) {
    const svg = get('chart');
    const w = Math.max(220, Math.floor(svg.getBoundingClientRect().width));
    const h = 226, left = 39, right = w - 12, top = 17, bottom = h - 29;
    svg.setAttribute('viewBox', [0, 0, w, h].join(' '));
    svg.replaceChildren();
    function add(tag, attrs, label = null) {
      const el = document.createElementNS(ns, tag);
      for (const [key, value] of Object.entries(attrs)) el.setAttribute(key, value);
      if (label !== null) el.textContent = label;
      svg.append(el);
    }
    const x = k => left + (right - left) * (k - 1) / 99;
    const y = accuracy => bottom - 13 - (bottom - top - 13) * (accuracy - 0.5) / 0.3;
    const values = Array.from({ length: 100 }, (_, i) => bestOf(n, independent ? i + 1 : 1).expected);
    add('title', {}, independent ? 'Selection raises expected accuracy on the reused sample.' : 'Identical copies give no selection advantage.');
    add('desc', {}, 'One guesser starts at 50%. With ' + m + ' trials, the best expected score is ' + pct(values[m-1]) + '. Fresh accuracy remains 50%.');
    for (const tick of [50, 60, 70, 80]) {
      const pos = y(tick / 100);
      add('line', { x1: left, x2: right, y1: pos, y2: pos, class: 'gridline' });
      add('text', { x: left - 7, y: pos + 4, 'text-anchor': 'end' }, tick + '%');
    }
    for (const k of [1, 25, 50, 75, 100]) {
      add('text', { x: x(k), y: bottom + 15, 'text-anchor': 'middle' }, k);
    }
    const line = values.map((v, i) => (i ? 'L' : 'M') + x(i+1) + ' ' + y(v)).join(' ');
    add('path', { d: line + ' L' + right + ' ' + y(0.5) + ' Z', class: 'fill-area' });
    add('path', { d: line, class: 'best-line' });
    add('line', { x1: left, x2: right, y1: y(0.5), y2: y(0.5), class: 'fresh-line' });
    add('line', { x1: x(m), x2: x(m), y1: top, y2: bottom-4, class: 'cursor-line' });
    add('circle', { cx: x(m), cy: y(values[m-1]), r: 5.5, class: 'marker' });
  }
  function update() {
    const n = Number(get('cases').value), m = Number(get('trials').value);
    const independent = !get('copies').checked;
    const d = bestOf(n, independent ? m : 1);
    get('count').textContent = m;
    get('selected').textContent = pct(d.expected);
    get('optimism').textContent = ((d.expected - d.fresh) * 100).toFixed(1) + ' points';
    get('probability').textContent = d.chance < 0.0005 ? 'under 0.05%' : pct(d.chance);
    get('nneeded').textContent = d.cutoff + ' of ' + n;
    get('chance-info').textContent = !independent && m > 1 ?
      'Every trial repeats the first set of guesses. You still have only one distinct forecast.' :
      m === 1 ? 'There is no selection step when you have one forecast.' :
      'The score rises because you are reporting the best of ' + m + ' random attempts.';
    renderChart(n,m,independent);
  }
  function sensitivity() {
    const excluded = Number(get('excluded').value);
    const draw = items.map(row => row.key).filter(key => key !== excluded);
    const d = compareErrors(draw);
    for (const key of ['mae','rmse']) {
      get(key).textContent = signed(d[key]);
      get(key).classList.toggle('down', d[key] < 0);
    }
    get('verdict').textContent = 'On ' + d.readings + ' readings, ' +
      (d.mae > 0 && d.rmse > 0 ? 'the candidate lowers both errors.' :
        d.mae < 0 && d.rmse < 0 ? 'the incumbent has lower errors on both measures.' : 'the two measures disagree or tie.');
    for (const row of document.querySelectorAll('[data-item]')) {
      const off = Number(row.dataset.item) === excluded;
      row.classList.toggle('excluded', off);
      row.querySelector('.status').textContent = off ? 'Left out' : 'Included';
    }
  }
  function showFamily() {
    const mode = get('candidate-set').value;
    const data = signReference(mode);
    const marks = data.hits.map(value => {
      const dot = document.createElement('i');
      dot.className = ['quiet', 'planned', 'extra'][value];
      return dot;
    });
    get('signs').replaceChildren(...marks);
    const count = data.family[0], more = count - data.original[0];
    get('reached').textContent = count + ' / 256';
    get('rate').textContent = (100 * count / 256).toFixed(2) + '%';
    get('additional').textContent =
      mode === 'preset' ? 'Only A can qualify. Nine sign patterns give A seven or eight wins.' :
      mode === 'clones' ? 'Each copy succeeds on the same nine patterns. There are no additional hits.' :
      'A qualifies on nine patterns. The other ' + (mode === 'trio' ? 'models add ' : 'model adds ') + more + ' more.';
  }
  get('candidate-set').addEventListener('change', showFamily);
  showFamily();
  get('sign-control').hidden = false;
  get('trials').addEventListener('input', update);
  get('cases').addEventListener('change', update);
  get('copies').addEventListener('change', update);
  get('excluded').addEventListener('change', sensitivity);
  get('restore').addEventListener('click', () => {
    get('cases').value = '40';
    get('trials').value = '25';
    get('copies').checked = false;
    update();
  });
  for (const id of ['try-control','item-control']) get(id).hidden = false;
  window.addEventListener('resize', update);
  update();
  sensitivity();
}
