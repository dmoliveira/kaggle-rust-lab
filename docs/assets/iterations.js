'use strict';

function foldReview(pairs, omit = 0) {
  if (!Array.isArray(pairs) || pairs.length !== 15 || ![0, 1, 2, 3].includes(omit)) {
    throw new Error('Expected three repeats with five validation scores each');
  }
  const deltas = pairs.map((pair) => {
    if (!Array.isArray(pair) || pair.length !== 2 ||
        !pair.every((v) => Number.isFinite(v) && v >= 0 && v <= 1)) {
      throw new Error('Both AUC values must be in the unit interval');
    }
    return pair[1] - pair[0];
  });
  const used = deltas.map((_, i) => 1 + Math.floor(i / 5) !== omit);
  const selected = deltas.filter((_, i) => used[i]);
  return {
    deltas, used, count: selected.length, wins: selected.filter((x) => x > 0).length,
    mean: selected.reduce((a, b) => a + b, 0) / selected.length,
    scale: Math.max(0.000001, ...deltas.map(Math.abs)),
  };
}

function element(tagName, content) {
  const node = document.createElement(tagName);
  node.textContent = content;
  return node;
}

// Each synthetic group contains a positive followed by a negative.
// Count tied pairs in half units so the sign is exact.
function groupDraw(draw) {
  if (typeof draw !== 'string' || !/^[ABC]{1,3}$/.test(draw)) throw new RangeError('Choose groups A, B or C');
  const scores = { A: [[1, 4], [1, 1]], B: [[2, 0], [1, 2]], C: [[3, 0], [0, 2]] };
  const twice = [0, 0];
  for (const a of draw) {
    for (const b of draw) {
      for (const j of [0, 1]) {
        const gap = scores[a][0][j] - scores[b][1][j];
        twice[j] += gap > 0 ? 2 : gap === 0 ? 1 : 0;
      }
    }
  }
  const denom = 2 * draw.length ** 2;
  return { first: twice[0] / denom, second: twice[1] / denom, diff: (twice[0] - twice[1]) / denom };
}

function showDraws() {
  const panel = document.querySelector('#group-draws');
  if (!panel) return;
  const grid = panel.querySelector('.draw-grid');
  const readout = panel.querySelector('.draw-result');
  const digits = v => v.toFixed(3);
  const explain = selected => {
    const seq = selected.dataset.sample;
    const { first, second, diff } = groupDraw(seq);
    for (const b of grid.children) b.setAttribute('aria-pressed', String(b === selected));
    const intro = element('strong', [...seq].join(' · ') + '   ');
    const delta = (diff < 0 ? '−' : diff > 0 ? '+' : '') + digits(Math.abs(diff));
    const comment = diff > 0 ? 'The first ranking wins.' : diff < 0 ? 'The second ranking wins.' : 'A tie.';
    readout.replaceChildren(intro, document.createTextNode(' AUC ' + digits(first) + ' − ' +
      digits(second) + ' ≈ ' + delta + '. ' + comment));
  };
  for (const a of 'ABC') {
    for (const b of 'ABC') {
      for (const c of 'ABC') {
        const seq = a + b + c;
        const result = groupDraw(seq).diff;
        const sign = result > 0 ? '+' : result < 0 ? '−' : '=';
        const button = element('button', seq);
        button.type = 'button';
        button.dataset.sample = seq;
        button.className = result > 0 ? 'win' : result < 0 ? 'loss' : 'tie';
        button.setAttribute('aria-label', [...seq].join(', ') + (result > 0 ?
          ', first ranking wins' : result < 0 ? ', second ranking wins' : ', tied'));
        button.append(element('span', sign));
        button.addEventListener('click', () => explain(button));
        grid.append(button);
      }
    }
  }
  explain(grid.querySelector('[data-sample="ABC"]'));
  panel.hidden = false;
}

function fillHistory() {
  const items = [...document.querySelectorAll('#steps .step')];
  if (!items.length) return;
  const select = document.querySelector('#which');
  const checkbox = document.querySelector('#gains');
  const out = document.querySelector('#shown');
  const names = new Map(items.map((item) => [
    item.dataset.event, item.querySelector('.step-top a').textContent,
  ]));
  for (const [event, label] of names) {
    const option = element('option', label);
    option.value = event;
    select.append(option);
  }
  function update() {
    let n = 0;
    for (const item of items) {
      item.hidden = (select.value !== 'all' && item.dataset.event !== select.value) ||
        (checkbox.checked && !item.classList.contains('gain'));
      if (!item.hidden) n++;
    }
    out.textContent = n + ' of ' + items.length + (items.length === 1 ? ' entry' : ' entries');
  }
  select.addEventListener('change', update);
  checkbox.addEventListener('change', update);
  update();
  if (items.length > 1) document.querySelector('#filters').hidden = false;
}

function displayPairs({labels, pairs}) {
  const panel = document.querySelector('#fold-controls');
  const view = document.querySelector('#comparison-bars');
  const message = document.querySelector('#fold-readout');
  const scoreList = document.querySelector('#pair-list');
  const signed = (x) => (x > 0 ? '+' : x < 0 ? '−' : '') + Math.abs(x).toFixed(6);
  function draw() {
    const exclude = Number(panel.querySelector('input:checked').value);
    const review = foldReview(pairs, exclude);
    const bars = review.deltas.map((x, i) => {
      const row = element('div', '');
      row.className = 'cg ' + (x > 0 ? 'gain' : x < 0 ? 'loss' : 'tie');
      if (!review.used[i]) row.classList.add('omitted');
      const col = element('i', '');
      col.style.setProperty('--width', (50 * Math.abs(x) / review.scale).toFixed(3) + '%');
      const label = 'R' + (1 + Math.floor(i / 5)) + ' · F' + (1 + i % 5);
      row.append(element('span', label), col, element('b', signed(x)));
      row.title = 'Repeat ' + (1 + Math.floor(i / 5)) + ', fold ' + (1 + i % 5) +
        (review.used[i] ? '' : ' (omitted)');
      return row;
    });
    view.replaceChildren(...bars);
    const summary = review.wins + ' wins in ' + review.count + ' comparisons. Mean change ' +
      signed(review.mean) + ' AUC.';
    message.textContent = (exclude ? 'Without repeat ' + exclude + ' · ' : 'All repeats · ') + summary;
  }
  draw();
  scoreList.replaceChildren(...pairs.map(([old, next], i) => {
    const p = element('p', '');
    p.append(element('span', labels[i]), element('span', old.toFixed(7) + ' → ' + next.toFixed(7)));
    return p;
  }));
  panel.addEventListener('change', draw);
  panel.hidden = false;
}

if (typeof document !== 'undefined') {
  fillHistory();
  showDraws();
  fetch('data/bank.json?v=497952673193').then((r) => r.json()).then(displayPairs).catch(() => {
    // The static text and downloadable pairs remain available without the chart.
  });
}
if (typeof module !== 'undefined') module.exports = {foldReview, groupDraw};
