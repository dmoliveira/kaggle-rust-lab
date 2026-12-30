'use strict';

// The four labels and predictions are fully specified on the page.
// s is total timetable weight, including any copies of that feed.
function forecast(copy, penalty) {
  if (!['none', 'timetable', 'weather'].includes(copy) ||
      !Number.isFinite(penalty) || penalty < 0 || penalty > 1) {
    throw new RangeError('Choose a displayed feed and a penalty from zero to one.');
  }
  const duplicated = (0.08 + penalty) / (0.16 + 1.5 * penalty);
  const s = copy === 'none' ? 0.5 : copy === 'timetable' ? duplicated : 1 - duplicated;
  const weights = copy === 'none' ? [s, 1 - s]
    : copy === 'timetable' ? [s / 2, 1 - s, s / 2] : [s, (1 - s) / 2, (1 - s) / 2];
  const brier = 0.09 + 0.16 * (s - 0.5) ** 2;
  const late = 0.1 + 0.7 * s;
  return {s, late, weights, brier, hold: late >= 0.5 - 1e-12};
}

function setupFerry(root) {
  const get = id => root.getElementById(id);
  const form = get('feed-controls');
  const slider = get('strength');
  const percent = value => (100 * value).toFixed(1) + '%';
  const write = (id, text) => { get(id).textContent = text; };
  const totals = [
    ['original', 'none'],
    ['extra-time', 'timetable'],
    ['extra-sky', 'weather'],
  ];
  function render() {
    const feed = form.elements.feed.value;
    const lambda = Number(slider.value) / 100;
    const run = forecast(feed, lambda);
    const choice = run.hold ? 'Hold the bus' : 'Depart on time';
    const difference = (run.late - 0.45) * 100;
    const magnitude = Math.abs(difference).toFixed(1);
    const change = Math.abs(difference) < 1e-9 ? 'No change'
      : magnitude + (magnitude === '1.0' ? ' point' : ' points') + (difference > 0 ? ' higher' : ' lower');
    const names = ['Timetable', 'Weather'];
    if (feed !== 'none') names.push(feed === 'timetable' ? 'Timetable copy' : 'Weather copy');
    write('penalty-value', lambda.toFixed(2));
    slider.setAttribute('aria-valuetext', lambda.toFixed(2));
    write('trip-score', percent(run.late));
    write('trip-call', choice);
    write('trip-gap', change === 'No change'
      ? 'No change from the original 45% forecast.'
      : change + ' than the original forecast.');
    get('trip-summary').classList.toggle('waiting', run.hold);
    write('total-time', percent(run.s));
    write('total-sky', percent(1 - run.s));
    write('learning-loss', run.brier.toFixed(4));
    write('column-count', run.weights.length + ' columns');
    const bar = get('shares');
    const spans = run.weights.map((weight, i) => {
      const span = root.createElement('span');
      span.className = (names[i].startsWith('Timetable') ? 'timetable' : 'weather') + (i === 2 ? ' duplicate' : '');
      span.style.width = (100 * weight) + '%';
      span.textContent = percent(weight);
      return span;
    });
    bar.replaceChildren(...spans);
    bar.setAttribute('aria-label', names.map((name, i) => name + ' ' + percent(run.weights[i])).join(', '));
    const namesRow = get('share-names');
    namesRow.replaceChildren(...names.map((name, i) => {
      const text = root.createElement('span');
      text.style.width = (100 * run.weights[i]) + '%';
      text.textContent = name;
      return text;
    }));
    for (const [id, option] of totals) {
      const result = forecast(option, lambda);
      get(id + '-bar').style.width = (100 * result.late) + '%';
      write(id + '-value', percent(result.late));
      write(id + '-decision', result.hold ? 'Hold' : 'Depart');
      get(id).classList.toggle('chosen', feed === option);
      get(id).classList.toggle('crossed', result.hold);
    }
    const explanation = lambda === 0
      ? 'With no pull toward equal columns, each source retains half the total weight. We split the duplicate pair evenly for display.'
      : feed === 'none'
        ? 'With one column per source, equal shares also minimize the error on the four trips.'
        : 'The equal-weight penalty pulls the two ' + feed + ' columns toward a combined two thirds. The four trips pull them back toward one half.';
    write('why-now', explanation);
    write('spoken-summary', names.join(', ') + '. Penalty ' + lambda.toFixed(2) + '. ' + percent(run.late)
      + ' chance of a late ferry. ' + choice + '. ' + change + '.');
  }
  form.addEventListener('input', render);
  form.addEventListener('reset', event => {
    event.preventDefault();
    slider.value = slider.defaultValue;
    form.elements.feed.value = form.querySelector('input[checked]').value;
    render();
  });
  get('threshold-demo').addEventListener('click', () => {
    slider.value = '8';
    form.elements.feed.value = 'timetable';
    render();
  });
  get('distinct-demo').addEventListener('click', () => {
    form.elements.feed.value = 'none';
    render();
  });
  render();
  form.hidden = false;
}

if (typeof module !== 'undefined' && module.exports) module.exports = {forecast};
if (typeof document !== 'undefined') setupFerry(document);
