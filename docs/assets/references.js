'use strict';

(() => {
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
  const minus = (a, b) => [a[0] - b[0], a[1] - b[1]];
  const mean = rows => rows.reduce((v, a) => [v[0] + a[0], v[1] + a[1]], [0, 0]).map(x => x / rows.length);

  function contrasts(position) {
    if (!Number.isInteger(position) || position < 5 || position > 12) throw new RangeError('Choose an integer from 5 to 12');
    const rows = [[1, 2], [3, 2], [0, 3], [4, 5], [position, 3]];
    const groups = [8, 8, 4, 4, 9];
    const origin = mean(rows);
    const query = minus([5, 8], origin);
    const centered = rows.map((r, i) => minus(r, mean(rows.filter((_, j) => groups[j] === groups[i]))));
    return {
      rows, origin, query, centered,
      gram: centered.map(r => centered.map(t => dot(r, t))),
      global: rows.map(r => dot(query, minus(r, origin))),
      within: centered.map(r => dot(query, r)),
    };
  }

  // A symmetric matrix is represented by [top left, off diagonal, bottom right].
  // For f(A), interpolate f on A's two eigenvalues. A scalar matrix needs no interpolation.
  function spectral([a, b, d], fn) {
    const middle = (a + d) / 2;
    const radius = Math.hypot((a - d) / 2, b);
    const hi = middle + radius;
    const lo = middle - radius;
    if (!(lo > 0) || !Number.isFinite(hi)) throw new RangeError('Expected a positive definite matrix');
    if (radius === 0) return [fn(middle), 0, fn(middle)];
    const slope = (fn(hi) - fn(lo)) / (2 * radius);
    const avg = (fn(lo) + fn(hi)) / 2;
    return [avg + (a - middle) * slope, b * slope, avg + (d - middle) * slope];
  }
  function sandwich([a, b, d], [u, v, w]) {
    return [
      a * a * u + 2 * a * b * v + b * b * w,
      a * b * u + (a * d + b * b) * v + b * d * w,
      b * b * u + 2 * b * d * v + d * d * w,
    ];
  }
  const matrices = Object.freeze({
    unchanged: [2, 1, 2],
    aligned: [5, 4, 5],
    turned: [4, 0, 1],
  });
  function coordinates(choice, factor = 1) {
    if (!Object.hasOwn(matrices, choice) || ![1e-12, 1, 1e12].includes(factor)) throw new RangeError('Unknown example');
    const reference = matrices.unchanged.map(x => factor * x);
    const input = matrices[choice].map(x => factor * x);
    const inverse = spectral(reference, x => 1 / Math.sqrt(x));
    const whitened = sandwich(inverse, input);
    const log = spectral(whitened, Math.log);
    const vector = [log[0], Math.SQRT2 * log[1], log[2]];
    return {reference, input, inverse, whitened, log, vector, length: Math.hypot(...vector)};
  }

  if (typeof module !== 'undefined' && module.exports) {
    module.exports = {contrasts, coordinates, spectral, sandwich};
    return;
  }
  const get = id => document.getElementById(id);
  const fmt = (x, n = 2) => {
    const y = (Math.abs(x) < 1e-10 ? 0 : x).toFixed(n);
    return (n > 0 ? y.replace(/\.?0+$/, '') : y).replace('-', '−');
  };
  const vectorText = (xs, digits) => xs.map(v => fmt(v, digits)).join(', ');
  const training = get('station');
  const plotX = x => 30 + 29 * x;
  const plotY = y => 226 - 25 * y;
  function move(value) {
    const {origin, query, global, within} = contrasts(value);
    training.value = String(value);
    get('single-coordinate').textContent = '(' + value + ', 3)';
    get('singleton').setAttribute('transform', 'translate(' + plotX(value) + ',151)');
    const cx = plotX(origin[0]), cy = plotY(origin[1]);
    get('centroid').setAttribute('transform', 'translate(' + cx + ',' + cy + ')');
    get('query-arrow').setAttribute('x1', cx);
    get('query-arrow').setAttribute('y1', cy);
    get('origin').textContent = '(' + vectorText(origin, 1) + ')';
    get('displacement').textContent = '(' + vectorText(query, 1) + ')';
    for (const [i, item] of within.entries()) {
      get('wg' + i).textContent = fmt(item, 1);
      get('gg' + i).textContent = fmt(global[i]);
      const bar = get('bar' + i);
      bar.style.setProperty('--start', Math.min(50, 50 + item * 5) + '%');
      bar.style.setProperty('--span', Math.abs(item * 5) + '%');
    }
    get('kernel-status').textContent = 'The five within-group scores are ' + vectorText(within, 1) + '. Their sum is zero.';
  }
  training.addEventListener('input', () => move(Number(training.value)));
  document.querySelectorAll('[data-move]').forEach(button => {
    button.addEventListener('click', () => move(Number(button.dataset.move)));
    button.disabled = false;
  });
  training.disabled = false;
  move(Number(training.value));

  let choice = 'turned';
  const units = get('units');
  const examples = document.querySelectorAll('[data-choice]');
  const captions = {
    unchanged: 'The reference maps to the identity. Both eigenvalues become 1, so both logarithms are zero.',
    aligned: 'The long axis stretches. After whitening, the two eigenvalues are 3 and 1. The vector length is ln(3).',
    turned: 'The axes differ. Multiplying the inverse square root on both sides keeps the whitened matrix symmetric.',
  };
  function showMatrix(id, values) {
    const [a, b, d] = values;
    const cells = get(id).children;
    [a, b, b, d].forEach((v, i) => { cells[i].textContent = fmt(v, 3); });
  }
  function describe() {
    const factor = Number(units.value);
    const out = coordinates(choice, factor);
    examples.forEach(b => b.setAttribute('aria-pressed', String(b.dataset.choice === choice)));
    showMatrix('input-matrix', out.input.map(v => v / factor));
    showMatrix('relative-matrix', out.whitened);
    showMatrix('log-matrix', out.log);
    get('multiplier').textContent = units.options[units.selectedIndex].text;
    get('log-vector').textContent = '[' + vectorText(out.vector, 6) + ']';
    get('log-length').textContent = fmt(out.length, 6);
    get('matrix-caption').textContent = captions[choice];
  }
  for (const b of examples) {
    b.disabled = false;
    b.addEventListener('click', () => { choice = b.dataset.choice; describe(); });
  }
  units.disabled = false;
  units.addEventListener('change', describe);
  describe();
})();
