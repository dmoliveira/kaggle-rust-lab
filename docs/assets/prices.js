'use strict';

// Both answers minimize an expected squared error, expressed on different scales.
function midpoints(share) {
  if (!Number.isFinite(share) || share < 0 || share > 1) throw RangeError('Invalid share');
  const amount = 9 + 90 * share;
  const center = Math.log1p(9) + share * Math.log(10);
  const logarithmic = share === 0 ? 9 : share === 1 ? 99 : Math.expm1(center);
  const spread = Math.sqrt(share * (1 - share)) * Math.log(10);
  return { amount, logarithmic, spread, ordinary: Math.hypot(spread, Math.log1p(amount) - center) };
}

// Each candidate has one non-zero error among four equally weighted predictions.
function compareMisses(miss) {
  if (!Number.isFinite(miss) || miss < 0) throw RangeError('Invalid miss');
  const label = (x, y) => x === y ? 'Tie' : x < y ? 'A' : 'B';
  const raw = [0.5, miss / 2];
  const log = [Math.log(2) / 2, Math.log1p(miss / 10000) / 2];
  return { raw, log, rawWinner: label(...raw), logWinner: label(...log) };
}

if (typeof module !== 'undefined') module.exports = { midpoints, compareMisses };
if (typeof document !== 'undefined') {
  const id = (name) => document.getElementById(name);
  const set = (name, value) => { id(name).textContent = value; };
  function update() {
    const share = Number(id('share').value);
    const item = midpoints(share / 100);
    set('chance', share + '%');
    for (const key of ['amount', 'logarithmic']) {
      set(key, item[key].toFixed(4));
      id(key + '-mark').style.left = (100 * (item[key] - 9) / 90) + '%';
    }
    set('ordinary-error', item.ordinary.toFixed(6));
    set('log-error', item.spread.toFixed(6));
  }
  function changeMiss() {
    const v = Number(id('miss').value);
    const scoring = compareMisses(v);
    set('distance', v.toLocaleString('en-US'));
    for (const key of ['raw', 'log']) {
      set(key + '-value', scoring[key][1].toFixed(6));
      set(key + '-choice', scoring[key + 'Winner']);
    }
    for (const btn of document.querySelectorAll('[data-miss]')) {
      btn.setAttribute('aria-pressed', String(Number(btn.dataset.miss) === v));
    }
  }
  id('share').addEventListener('input', update);
  id('miss').addEventListener('input', changeMiss);
  for (const btn of document.querySelectorAll('[data-miss]')) {
    btn.addEventListener('click', () => {
      id('miss').value = btn.dataset.miss;
      changeMiss();
    });
  }
  update();
  changeMiss();
  for (const box of document.querySelectorAll('.price-controls')) box.hidden = false;
}
