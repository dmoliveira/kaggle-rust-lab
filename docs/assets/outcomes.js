'use strict';

// An independent calculation on the six instruments from module_replay.rs.
function observeSensors(through = 4) {
  if (!Number.isInteger(through) || through < 1 || through > 9) throw new RangeError('Choose a week from 1 to 9');
  const ends = [2, 5, 9];
  const expected = [0.2, 0.4, 0.6];
  const records = [[2, true], [3, true], [9, true], [through, false], [5, false], [9, false]];
  const rows = records.map(([time, failed], i) => {
    const by = ends.map(end => failed && time <= end ? 1 : time >= end ? 0 : null);
    const interval = ends.map((end, j) => time <= (ends[j - 1] || 0) ? 'out' : by[j]);
    return { label: 'ABCDEF'[i], time, failed, by, interval };
  });
  const count = a => a.reduce((total, cell) => total + Number(cell === 0 || cell === 1), 0);
  const columns = field => ends.map((_, j) => rows.map(row => row[field][j]));
  const known = columns('by').map(count);
  const positive = columns('by').map(v => v.filter(n => n === 1).length);
  let survival = 1;
  const intervals = columns('interval').map(column => {
    const observed = count(column);
    const failures = column.filter(n => n === 1).length;
    survival *= 1 - failures / observed;
    return { failures, observed, survival };
  });
  let loss = 0, filled = 0, countKnown = 0;
  for (const row of rows) {
    row.by.forEach((label, j) => {
      const term = label === 1 ? -Math.log(expected[j]) : -Math.log1p(-expected[j]);
      filled += term;
      if (label !== null) {
        countKnown++;
        loss += term;
      }
    });
  }
  return { ends, rows, known, positive, intervals, countKnown, masked: loss / countKnown, filled: filled / 18 };
}

function benchTrend(shared = 1) {
  if (!Number.isFinite(shared) || shared < 0 || shared > 5) throw new RangeError('Expected shared variance in [0, 5]');
  const weight = 1 / (1 + 2 * shared);
  const slope = (1 + 10 * weight) / (2 + 4 * weight);
  return { weight, slope, intercept: 3 - 1.5 * slope };
}

if (typeof module !== 'undefined') module.exports = { observeSensors, benchTrend };

if (typeof document !== 'undefined') {
  const el = id => document.getElementById(id);
  const write = (id, value) => { el(id).textContent = value; };
  const percent = x => (100 * x).toFixed(2) + '%';
  function drawSensors() {
    const through = Number(el('through').value);
    const d = observeSensors(through);
    const interval = el('intervals').checked;
    const heading = interval ? ['(0, 2]', '(2, 5]', '(5, 9]'] : d.ends.map(x => 'By ' + x);
    write('current-week', 'Week ' + through);
    el('through').setAttribute('aria-valuetext', 'Week ' + through);
    const row = (heading, values) => {
      const tr = document.createElement('tr');
      const th = document.createElement('th');
      th.scope = 'row';
      th.textContent = heading;
      tr.append(th);
      for (const item of values) {
        const td = document.createElement('td');
        td.textContent = item;
        tr.append(td);
      }
      return tr;
    };
    for (let i = 0; i < 3; i++) write('col-' + i, heading[i]);
    const meaning = interval ? 'Failure during each interval' : 'Failure by each week';
    write('readings-title', meaning);
    const names = new Map([[1, ['yes', 'Yes']], [0, ['no', 'No']], [null, ['unknown', '?']], ['out', ['out', 'Out']]]);
    const records = d.rows.map(item => {
      const cells = (interval ? item.interval : item.by).map(n => names.get(n));
      const tr = row(item.label + ' · ' + (item.failed ? 'failed ' : 'seen ') + item.time, cells.map(pair => pair[1]));
      if (item.label === 'D') tr.className = 'selected-sensor';
      cells.forEach(([cl], j) => { tr.children[j + 1].className = 'cell-' + cl; });
      return tr;
    });
    el('record-rows').replaceChildren(...records);
    const count = interval ? d.intervals.map(p => p.observed) : d.known;
    const yes = interval ? d.intervals.map(p => p.failures) : d.positive;
    el('record-summary').replaceChildren(
      row('Usable', count),
      row('Failures', yes),
      row(interval ? 'Survival' : 'Fixed risk', interval ? d.intervals.map(p => percent(p.survival)) : ['20%', '40%', '60%'])
    );
    el('metrics-label').hidden = interval;
    el('metrics-risk').hidden = !interval;
    write('known-count', d.countKnown + ' of 18');
    write('masked-loss', d.masked.toFixed(5));
    write('filled-loss', d.filled.toFixed(5));
    d.intervals.forEach((p, j) => write('rate-' + j, p.failures + ' of ' + p.observed));
    const effect = through < 2 ? 'D leaves before the first checkpoint.' :
      through < 5 ? 'D is known to be working at week 2. Its status at week 5 is unknown.' :
      through < 9 ? 'D is known to be working through week 5. Its week 9 status is unknown.' :
      'D is known to be working at all three checkpoints.';
    write('readings-note', effect + (interval ?
      ' Estimated survival at week 9 is ' + percent(d.intervals[2].survival) + '.' :
      ' We can score ' + d.countKnown + ' outcomes.'));
  }
  function drawTrend() {
    const shared = Number(el('variance').value);
    const fit = benchTrend(shared);
    write('variance-value', shared.toFixed(1));
    write('slope', fit.slope.toFixed(3));
    write('intercept', fit.intercept.toFixed(3));
    write('weight', percent(fit.weight));
    const y = v => 208 - v * 30;
    const line = el('group-fit');
    line.setAttribute('y1', y(fit.intercept));
    line.setAttribute('y2', y(fit.intercept + 3 * fit.slope));
    write('trend-title', 'With shared variance ' + shared.toFixed(1) + ', slope ' + fit.slope.toFixed(3) +
      ' and intercept ' + fit.intercept.toFixed(3) + '. Ordinary ridge has slope 1.833.');
  }
  for (const id of ['through', 'intervals', 'cumulative']) el(id).addEventListener('input', drawSensors);
  el('variance').addEventListener('input', drawTrend);
  el('reset-sensors').addEventListener('click', () => {
    el('cumulative').checked = true;
    el('through').value = 4;
    drawSensors();
  });
  el('reset-bench').addEventListener('click', () => {
    el('variance').value = 1;
    drawTrend();
  });
  drawSensors();
  drawTrend();
}
