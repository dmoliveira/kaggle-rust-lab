'use strict';

function twins(mode) {
  if (!['items', 'rows'].includes(mode)) throw new RangeError('Use rows or items');
  const rows = Array.from({ length: 8 }, (_, i) => {
    const item = i % 4;
    return {
      object: 'ABCD'[item], reading: (item + .5) / 4, y: [-1, 1, 1, -1][item],
      fold: mode === 'items' ? item % 2 : Math.floor(i / 4)
    };
  });
  const predictions = rows.map(r => {
    const match = rows.find(x => x.fold !== r.fold && x.reading === r.reading);
    return { ...r, prediction: match ? match.y : 0, found: Boolean(match) };
  });
  const error = predictions.reduce((s, r) => s + (r.y - r.prediction) ** 2, 0);
  return { predictions, matches: predictions.filter(r => r.found).length, rmse: Math.sqrt(error / rows.length) };
}

function traceLabels(change) {
  if (!Number.isInteger(change) || Math.abs(change) > 10) throw new RangeError('Invalid label shift');
  const original = [0, 1, 2, 3, 4, 5];
  const labels = original.map((v, i) => i < 4 ? v : v + change);
  const mean = values => values.reduce((s, n) => s + n, 0) / values.length;
  const build = size => original.slice(0, 4).map((_, j) => {
    const include = original.slice(0, size).filter(i => i !== j);
    const before = mean(include);
    const values = include.map(i => labels[i]);
    const after = mean(values);
    return { include, values, before, after, delta: after - before };
  });
  const global = build(6);
  const nested = build(4);
  const crossings = views => views.flatMap(v => v.include.filter(i => i >= 4)).length;
  return {
    labels, global, nested, links: [crossings(global), crossings(nested)],
    testFeature: mean(labels.slice(0, 4))
  };
}

function bindExamples() {
  const node = (tag, text, cls) => {
    const item = document.createElement(tag);
    if (text !== undefined) item.textContent = text;
    if (cls) item.className = cls;
    return item;
  };
  const byId = id => document.getElementById(id);
  const active = name => document.querySelector('input[name=' + name + ']:checked').value;
  const rounded = x => String(Number(x.toFixed(3))).replace('-', '−');
  const signed = x => (x > 1e-12 ? '+' : '') + rounded(x);
  function split() {
    const d = twins(active('split'));
    byId('twins-folds').replaceChildren(...[0, 1].map(fold => {
      const line = node('div', undefined, 'fold');
      line.append(node('strong', 'Fold ' + (fold + 1)));
      for (const row of d.predictions.filter(r => r.fold === fold)) {
        const card = node('div', undefined, 'object');
        card.append(node('strong', row.object), node('span', row.reading.toFixed(3)),
          node('span', 'y ' + signed(row.y)), node('span', 'ŷ ' + signed(row.prediction)));
        line.append(card);
      }
      return line;
    }));
    byId('twins-numbers').replaceChildren(node('span', d.matches + ' of 8 have a training twin'),
      node('strong', 'RMSE ' + d.rmse));
    byId('twins-why').textContent = 'y is the label. ŷ is the prediction. ' +
      (d.matches ? 'Every prediction copies a reading in the other fold.' :
        'Both copies stay together. The predictor falls back to zero every time.');
  }

  function trace() {
    const index = Number(active('machine'));
    const shift = Number(byId('change').value);
    const d = traceLabels(shift);
    byId('delta').textContent = signed(shift);
    byId('machines').replaceChildren(...d.labels.map((v, i) => {
      const card = node('div', undefined, i === index ? 'self' : i >= 4 ? 'reserved' : 'inside');
      card.append(node('span', 'ABCDEF'[i]), node('b', rounded(v)));
      return card;
    }));
    const chosen = 'ABCD'[index];
    byId('paths').replaceChildren(...[d.global, d.nested].map((values, k) => {
      const row = values[index];
      const card = node('div', undefined, k ? 'clean' : 'reuse');
      const list = row.include.map(i => 'ABCDEF'[i]).join(', ');
      const sum = row.values.reduce((s, n) => s + n, 0);
      card.append(node('b', k ? 'Split first' : 'One global export'),
        node('span', chosen + ' uses ' + list),
        node('strong', rounded(sum) + ' ÷ ' + row.values.length + (Math.abs(row.after * 1000 - Math.round(row.after * 1000)) < 1e-9 ? ' = ' : ' ≈ ') + rounded(row.after)),
        node('span', 'Change ' + signed(row.delta)));
      return card;
    }));
    const table = node('table');
    table.append(node('caption', 'Inputs to the second model'));
    const head = table.createTHead().insertRow();
    for (const text of ['Machine', 'One export', 'Split first']) {
      const label = node('th', text);
      label.scope = 'col';
      head.append(label);
    }
    const body = table.createTBody();
    d.global.forEach((r, i) => {
      const tr = body.insertRow();
      if (i === index) tr.className = 'chosen';
      const label = node('th', 'ABCD'[i]);
      label.scope = 'row';
      tr.append(label);
      for (const cell of [r, d.nested[i]]) {
        const td = tr.insertCell();
        td.textContent = rounded(cell.before) + ' → ' + rounded(cell.after);
      }
    });
    byId('matrix').replaceChildren(table);
    byId('impact').textContent = 'For ' + chosen + ', a single export changes the input by ' +
      signed(d.global[index].delta) + '. Splitting first changes it by ' + signed(d.nested[index].delta) +
      '. Connections from held-out labels to training inputs total ' + d.links[0] + ' for one export and ' +
      d.links[1] + ' for the nested split.';
  }
  for (const input of document.querySelectorAll('input[type=radio]')) {
    input.addEventListener('change', input.name === 'machine' ? trace : split);
  }
  byId('change').addEventListener('input', trace);
  for (const [key, value] of [['repeat', 10], ['unchanged', 0]]) {
    byId(key).addEventListener('click', () => {
      byId('change').value = value;
      trace();
    });
  }
  split();
  trace();
  for (const area of document.querySelectorAll('.work')) area.hidden = false;
}
if (typeof document !== 'undefined') bindExamples();
if (typeof module !== 'undefined') module.exports = { twins, traceLabels };
