'use strict';

// Thresholds replay an illustrative decision. A missing Kaggle score stays unknown.
function evaluatePolicy(rows, cut) {
  if (![50, 60, 80, 100].includes(cut)) throw new RangeError('Invalid cutoff');
  const decisions = rows.map(row => {
    const values = row.deltas;
    if (!Array.isArray(values) || !values.length || !values.every(Number.isFinite) ||
        (row.public !== null && !Number.isFinite(row.public))) {
      throw new TypeError('Missing or invalid scores');
    }
    const n = values.length;
    const wins = values.filter(v => v > 0).length;
    const ties = values.filter(v => v === 0).length;
    const needed = cut === 50 ? Math.floor(n / 2) + 1 : Math.ceil(n * cut / 100);
    return { ...row, n, wins, ties, mean: values.reduce((a, b) => a + b, 0) / n,
      needed, selected: wins >= needed };
  });
  const yes = decisions.filter(row => row.selected);
  const known = yes.filter(row => row.public !== null);
  const missed = decisions.filter(row => !row.selected && row.public !== null && row.public > 0);
  return { decisions, total: yes.length, unknown: yes.length - known.length,
    gains: known.filter(row => row.public > 0).length, losses: known.filter(row => row.public < 0).length,
    ties: known.filter(row => row.public === 0).length, missed: missed.map(r => r.title) };
}

if (typeof module !== 'undefined') module.exports = { evaluatePolicy };
if (typeof document !== 'undefined') {
  const byId = id => document.getElementById(id);
  const data = JSON.parse(byId('paired').textContent);
  const make = (tag, text, cls) => {
    const el = document.createElement(tag);
    if (text !== undefined) el.textContent = text;
    if (cls) el.className = cls;
    return el;
  };
  const signed = (value, precision) =>
    (value > 0 ? '+' : value < 0 ? '−' : '') + Math.abs(value).toFixed(precision);
  const colour = v => v > 0 ? 'delta-plus' : v < 0 ? 'delta-minus' : '';
  const cut = byId('cut');
  const target = byId('choices');
  const show = () => {
    const result = evaluatePolicy(data, Number(cut.value));
    const opened = new Set([...target.querySelectorAll('details[open]')].map(el => el.id));
    target.replaceChildren();
    for (const row of result.decisions) {
      const block = make('details');
      block.id = 'folds-' + row.id;
      block.open = opened.has(block.id);
      const summary = make('summary');
      const cells = make('span', undefined, 'cells');
      cells.setAttribute('aria-hidden', 'true');
      const list = make('ol');
      for (const [i, delta] of row.deltas.entries()) {
        const value = signed(delta, 6);
        const tile = make('i', delta > 0 ? '+' : delta < 0 ? '−' : '=',
          delta > 0 ? 'win' : delta < 0 ? 'loss' : 'tie');
        tile.title = row.labels[i] + ' · ' + value;
        cells.append(tile);
        const item = make('li');
        item.append(make('span', row.labels[i]), make('b', value, colour(delta)));
        list.append(item);
      }
      const flag = row.selected ? 'Keep' : 'Skip';
      const count = make('span', row.wins + '/' + row.n, 'count');
      summary.setAttribute('aria-label', row.title + '. ' + row.wins + ' wins and ' + row.ties +
        ' ties in ' + row.n + ' folds. ' + flag + '. Show fold details.');
      summary.append(make('span', row.title, 'title'), cells, count,
        make('span', flag, 'decision' + (row.selected ? ' yes' : '')));
      const line = make('p', 'Needs ' + row.needed + ' wins. Mean change in ' +
        row.metric + ' ' + signed(row.mean, 6) + '. ');
      line.append(make('b', row.public === null ? 'No public blend score.' :
        'Public change ' + signed(row.public, 5) + '.', colour(row.public || 0)));
      const ref = make('a', 'Compare all scores →');
      ref.href = 'journal.html#' + row.id;
      const help = make('p', 'Gain by fold in the original order. Positive values favour the blend. ');
      help.append(ref);
      block.append(summary, line, help, list);
      target.append(block);
    }
    byId('qualified').textContent = 'Keep ' + result.total + ' of ' + data.length + ' blends';
    const parts = [[result.gains, 'public gain'], [result.losses, 'public loss'],
      [result.ties, 'public tie'], [result.unknown, 'unknown outcome']];
    byId('readout').textContent = parts.map(([n, name]) => n + ' ' + name +
      (n === 1 ? '' : name === 'public loss' ? 'es' : 's')).join(' · ') + '.' +
      (result.missed.length ? ' This rule misses a gain in ' + result.missed.join(' and ') + '.' : '');
  };
  show();
  cut.addEventListener('change', show);
  byId('rule-ui').hidden = false;
  byId('fallback').hidden = true;
}
