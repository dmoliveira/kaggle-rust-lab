'use strict';

// Group-level local validation summaries in minutes. Each pair shares input columns,
// training rows, seed and hyperparameters within the pair. Column sets differ across pairs.
const timetable = {
  sizes: [1198, 1232, 1184, 1191, 1195],
  histogram: [
    [235.77451421, 18.18886151, 17.59756968, 23.61176260, 33.81924190],
    [1.42954574, 1.43324050, 1.38496509, 1.39698131, 1.37489896],
  ],
  tabrivet: [
    [1.92836973, 1.93986665, 1.84958958, 1.69452558, 2.19165471],
    [1.52776663, 1.63453577, 1.54501216, 1.54022267, 1.52671848],
  ],
  ridge: [
    [1.34250380, 1.31525255, 1.28264419, 1.29877002, 1.26067911],
    [1.34250873, 1.31524241, 1.28262012, 1.29880989, 1.26067124],
  ],
};

function clockLabel(minute) {
  const digits = (n) => String(n).padStart(2, '0');
  return digits(Math.floor(minute / 60)) + ':' + digits(minute % 60);
}

function interval(k, model) {
  if (!Number.isInteger(k) || k < 0 || k >= 5 ||
      !['histogram', 'tabrivet', 'ridge'].includes(model)) {
    throw new RangeError('Invalid interval or model');
  }
  const morning = 560 - k * 50;
  const evening = 960 + k * 60;
  const [clock, delay] = timetable[model].map((values) => values[k]);
  const span = (m, length) => clockLabel(m) + '–' + clockLabel(m + length - 1);
  return {
    clock, delay, morning, evening, n: timetable.sizes[k],
    label: span(morning, 50) + ' and ' + span(evening, 60),
  };
}

// This is the synthetic TR-19 example. The four starting readings are public toy values.
function meterScore(mode) {
  const base = [10, 20, 30, 40];
  const truth = base.map((v, i) => mode === 'change' ? i : v + i);
  const estimate = base.map((v, i) => {
    if (mode === 'restored') return v + 1;
    if (mode === 'reversed') return base[3 - i] + 1;
    if (mode === 'forgotten' || mode === 'change') return 1;
    throw new RangeError('Invalid meter setting');
  });
  const average = truth.reduce((sum, x) => sum + x, 0) / truth.length;
  const variation = truth.reduce((sum, y) => sum + (y - average) ** 2, 0);
  const squared = truth.reduce((sum, y, i) => sum + (y - estimate[i]) ** 2, 0);
  return { truth, estimate, rmse: Math.sqrt(squared / truth.length), r2: 1 - squared / variation };
}

// Two rows, one feature, y = [0, 1]. Use the same binary64 operations as the
// two centering paths. The full Rust experiment also covers streaming merges.
function ridgeOrigin(k, alpha) {
  if (!Number.isInteger(k) || k < 0 || k > 53 || !Number.isFinite(alpha) || alpha <= 0) {
    throw new RangeError('Invalid feature origin or penalty');
  }
  const base = 2 ** k;
  const last = base + 1;
  const span = last - base;
  const offset = span / 2;
  const rounded = base + offset;
  const centered = [base - rounded, last - rounded];
  const retained = [-offset, span - offset];
  const slope = ([x, y]) => (y - x) * 0.5 / (x * x + y * y + alpha);
  return { span, centered, retained, batch: slope(centered), corrected: slope(retained) };
}

if (typeof module !== 'undefined') module.exports = { interval, meterScore, ridgeOrigin };
if (typeof document !== 'undefined') {
  const el = id => document.getElementById(id);
  const show = (id, value) => { el(id).textContent = value; };
  const paint = () => {
    const k = Number(el('window').value);
    const model = el('estimator').value;
    const fold = interval(k, model);
    const direct = fold.clock, delay = fold.delay;
    show('pair', fold.label);
    show('n', fold.n.toLocaleString('en-US') + ' trips · ' +
      (k === 0 ? 'Reserved before model selection' : 'Also used during development'));
    for (const name of ['morning', 'evening']) {
      el(name).style.left = (fold[name] - 360) / 9 + '%';
    }
    const digits = model === 'ridge' ? 6 : 3;
    const max = Math.max(direct, delay);
    for (const [id, value] of [['clock', direct], ['delay', delay]]) {
      show(id + '-score', value.toFixed(digits) + ' min');
      el(id + '-bar').style.width = (100 * value / max) + '%';
    }
    const delta = direct - delay;
    const difference = Math.abs(delta) < 0.001
      ? 'The two Ridge errors differ by less than 0.001 minute.'
      : 'Learning the delay lowered RMSE by ' + delta.toFixed(3) + ' minutes.';
    show('observed', difference);
    show('columns', model === 'ridge'
      ? 'Both Ridge runs also use nonlinear features.'
      : 'Both runs use the six original inputs.');
  };
  for (const key of ['window', 'estimator']) el(key).addEventListener('change', paint);
  paint();
  const paintMeter = () => {
    const result = meterScore(el('meter').value);
    show('measured', result.truth.join(' · '));
    show('estimated', result.estimate.join(' · '));
    show('rmse', result.rmse.toFixed(6));
    show('r2', result.r2.toFixed(6));
  };
  el('meter').addEventListener('change', paintMeter);
  paintMeter();
  const paintRidge = () => {
    const r = ridgeOrigin(Number(el('ridge-power').value), Number(el('ridge-alpha').value));
    const pair = a => a.map(v => String(v).replace('-', '−')).join(' · ');
    show('ridge-original', pair(r.centered));
    show('ridge-candidate', pair(r.retained));
    show('ridge-batch', r.batch.toFixed(6));
    show('ridge-retained', r.corrected.toFixed(6));
    show('ridge-detail', r.span === 0
      ? 'The two inputs now round to the same number. Neither method can recover the missing difference.'
      : r.batch !== r.corrected
        ? 'The inputs are still one unit apart. The absolute mean lost a half when rounded. Keeping that half restores the slope.'
        : 'The inputs and their midpoint are exactly representable. Both methods give the same slope.');
  };
  for (const id of ['ridge-power', 'ridge-alpha']) el(id).addEventListener('change', paintRidge);
  paintRidge();
}
