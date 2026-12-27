'use strict';

// Observations from the locked four-row Rust reproduction in issue #756.
const observedSummary = new Map([
  [0, [2, -3]],
  [-500, [2, -3]],
  [-540, [0, 1]],
  [-600, [0, 1]],
]);
function scaleCheck(exponent) {
  if (!observedSummary.has(exponent)) throw new RangeError('No observation at this exponent');
  const scale = 2 ** exponent;
  const error = 2 * scale;
  const square = error * error;
  const [rmseRatio, r2] = observedSummary.get(exponent);
  return { scale, error, square, root: Math.sqrt(square), rmseRatio, r2 };
}
function weightCheck(exponent) {
  if (!Number.isInteger(exponent) || exponent > 0 || exponent < -340) throw new RangeError('Invalid row weight');
  const weight = 2 ** exponent;
  const error = 2 ** -399;
  const product = weight * error * error;
  return { product, direct: (4 * product) / (4 * weight), reduced: error * error };
}
function forecast(multiplier) {
  if (!Number.isFinite(multiplier) || Math.abs(multiplier) > 3) throw new RangeError('Invalid multiplier');
  const miss = Math.abs(multiplier - 1);
  return {
    mae: (4 / 9) * miss,
    rmse: (2 / 3) * miss,
    r2: 1 - miss * miss,
    correlation: multiplier === 0 ? null : Math.sign(multiplier),
  };
}
function scaleInit() {
  const byId = (s) => document.getElementById(s);
  const show = (s, text) => { byId(s).textContent = text; };
  const sign = (v) => String(v).replace(/^-/, '−');
  const scientific = (n) => (n === 0 || n >= 1 ? String(n) : n.toExponential(3));
  function active(key, value) {
    for (const b of document.querySelectorAll('[data-' + key + ']')) {
      b.setAttribute('aria-pressed', String(Number(b.dataset[key]) === value));
    }
  }
  function units(e) {
    active('power', e);
    const r = scaleCheck(e);
    show('magnitude', scientific(r.error));
    show('squared', scientific(r.square));
    show('root-value', scientific(r.root));
    show('scaled-rmse', r.rmseRatio);
    show('scaled-r2', sign(r.r2));
    byId('scale-demo').classList.toggle('lost', r.square === 0);
    show('scale-note', r.square === 0
      ? 'The squared error rounded to zero. The summary reported a perfect score for reversed predictions.'
      : 'Both checks agree with the exact calculation. Try a smaller unit.');
  }
  function weights(exponent) {
    const out = weightCheck(exponent);
    byId('weight').value = String(exponent);
    active('wexp', exponent);
    show('weight-value', sign(exponent));
    show('weighted-term', scientific(out.product));
    show('weighted-mse', scientific(out.direct));
    show('normalized-mse', scientific(out.reduced));
    byId('weights-demo').classList.toggle('erased', out.product === 0);
    show('weight-note', out.product === 0
      ? 'Every weighted error rounded to zero. Cancelling the equal weights first preserves the mean.'
      : exponent === -276
        ? 'This is the smallest positive product. Halve the weight to find where the result changes.'
        : 'Both methods agree. Try a smaller weight.');
  }
  function change(multiplier) {
    const report = forecast(multiplier);
    byId('factor').value = String(multiplier);
    active('factor', multiplier);
    show('factor-value', sign(multiplier));
    for (const key of ['rmse', 'mae', 'r2']) show(key, sign(report[key].toFixed(3)));
    show('cor', report.correlation === null ? 'Undefined' : report.correlation > 0 ? '+1' : '−1');
    const delta = 30.5 * multiplier;
    byId('point-low').setAttribute('cy', String(113.5 + delta));
    byId('point-high').setAttribute('cy', String(113.5 - delta));
    byId('forecast').setAttribute('d', 'M86 ' + (113.5 + delta) + 'L256 113.5 426 ' + (113.5 - delta));
    const note = multiplier === 0 ? 'Every prediction is zero. With no variation, correlation is undefined.'
      : multiplier === 1 ? 'The forecast is exact. Both error measures are zero.'
      : multiplier < 0 ? 'The forecast moves in the opposite direction. Its correlation is −1.'
      : 'The forecast moves in the right direction. Its magnitude is ' +
          (multiplier > 1 ? 'too large.' : 'too small.');
    show('signal-details', 'Forecast equals ' + multiplier + ' times the actual value. ' + note);
    show('signal-note', note);
  }
  for (const b of document.querySelectorAll('[data-power]')) b.onclick = () => units(Number(b.dataset.power));
  for (const b of document.querySelectorAll('[data-factor]')) b.onclick = () => change(Number(b.dataset.factor));
  byId('factor').oninput = (e) => change(Number(e.target.value));
  for (const b of document.querySelectorAll('[data-wexp]')) b.onclick = () => weights(Number(b.dataset.wexp));
  byId('weight').oninput = (e) => weights(Number(e.target.value));
  weights(-300);
  units(-540);
  change(-1);
}
if (typeof document !== 'undefined') scaleInit();
if (typeof module !== 'undefined') module.exports = { scaleCheck, forecast, weightCheck };
