'use strict';

// Integer slider positions make the crossing exact.
function checkpoint(position) {
  if (!Number.isInteger(position) || position < 0 || position > 180) {
    throw new RangeError('Use an integer between 0 and 180.');
  }
  const points = [45 * 180 - 44 * position, 46 * 180 + 9 * position, 54 * 180 - 9 * position,
    55 * 180 + 44 * position];
  const probabilities = points.map((value) => value / 18000);
  const pairs = [[2, 0], [2, 1], [3, 0], [3, 1]].map(([yes, no]) =>
    points[yes] > points[no] ? 1 : points[yes] < points[no] ? 0 : 0.5);
  const loss = -probabilities.reduce(
    (acc, value, i) => acc + (i < 2 ? Math.log1p(-value) : Math.log(value)), 0) / 4;
  return { probabilities, pairs, loss, auc: pairs.reduce((a, b) => a + b, 0) / 4 };
}
function mountRanking(root) {
  const pick = (q) => root.querySelector(q);
  const all = (q) => Array.from(root.querySelectorAll(q));
  const slider = pick('input');
  function draw() {
    const step = Number(slider.value);
    const result = checkpoint(step);
    pick('[data-position]').textContent = (step / 1.8).toFixed(1) + '%';
    pick('[data-loss]').textContent = result.loss.toFixed(4);
    pick('[data-auc]').textContent = result.auc.toFixed(3);
    all('[data-point]').forEach((el, i) => {
      el.querySelector('b').textContent = result.probabilities[i].toFixed(4);
      el.querySelector('i').style.width = result.probabilities[i] * 100 + '%';
    });
    all('[data-pair]').forEach((el, i) => {
      const value = result.pairs[i];
      el.dataset.pair = value === 1 ? 'win' : value === 0 ? 'loss' : 'tie';
      el.querySelector('b').textContent = value === 1 ? 'Win' : value === 0 ? 'Loss' : 'Tie';
    });
    all('[data-step]').forEach((el) => el.setAttribute('aria-pressed', Number(el.dataset.step) === step));
    pick('[data-reading]').textContent = result.pairs[1] === 1
      ? 'C ranks above B. Both positives beat both negatives.'
      : result.pairs[1] === 0
        ? 'B now outranks C. The two confident correct predictions lower loss, but one pair is reversed.'
        : 'B and C are tied. The pair earns half a point.';
  }
  slider.addEventListener('input', draw);
  all('[data-step]').forEach((el) => el.addEventListener('click', () => {
    slider.value = el.dataset.step;
    draw();
  }));
  draw();
}
if (typeof module !== 'undefined') module.exports = { checkpoint };
if (typeof document !== 'undefined') mountRanking(document.querySelector('#rank-demo'));
