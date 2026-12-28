(() => {
  'use strict';
  // The same 12 invented requests used by scripts/precision.py.
  const names = {N: 'North', E: 'East', S: 'South', W: 'West'};
  const stores = {
    N: [[1,90,90],[0,80,30],[0,70,10]],
    E: [[1,60,80],[0,50,80],[0,45,20]],
    S: [[1,30,70],[0,20,10],[0,10,10]],
    W: [[0,95,50],[0,85,40],[0,65,25]]
  };
  const $ = id => document.getElementById(id);
  const element = (tag, text, cls) => {
    const n = document.createElement(tag);
    if (text !== undefined) n.textContent = text;
    if (cls) n.className = cls;
    return n;
  };
  const all = Object.keys(stores);
  const rank = (picks, model) => picks.flatMap(store =>
    stores[store].map((row, idx) => ({store, item: idx + 1, hit: row[0], score: row[model]}))
  ).sort((a, b) => b.score - a.score);

  function ap(rows) {
    let hits = 0, total = 0;
    for (let i = 0; i < rows.length;) {
      const value = rows[i].score;
      let added = 0;
      while (i < rows.length && rows[i].score === value) added += rows[i++].hit;
      hits += added;
      total += added * hits / i;
    }
    return hits ? total / hits : null;
  }

  const formatted = n => n === null ? 'N/A' : n.toFixed(4);
  function show(merged) {
    $('pooled').setAttribute('aria-pressed', String(merged));
    $('separate').setAttribute('aria-pressed', String(!merged));
    const panels = [1, 2].map(model => {
      const list = merged ? [all] : all.map(store => [store]);
      const values = list.map(pick => ap(rank(pick, model))).filter(v => v !== null);
      const average = values.reduce((s, v) => s + v, 0) / values.length;
      const card = element('div', undefined, 'queue');
      const line = element('div', model === 1 ? 'Model A' : 'Model B', 'rank-label');
      line.append(element('strong', (merged ? 'AP ' : 'Mean AP ') + formatted(average)));
      card.append(line);
      const matrix = element('div', undefined, merged ? 'pool' : 'local');
      list.forEach(pick => {
        const group = element('div', undefined, 'strip');
        const records = rank(pick, model);
        if (!merged) group.append(element('div', names[pick[0]], 'store'));
        const items = element('ol');
        records.forEach(({store, item, hit, score}, j) => {
          const tile = element('li', undefined, hit ? 'urgent' : '');
          const tied = [records[j-1], records[j+1]].some(r => r && score === r.score);
          const title = names[store] + ' item ' + item + ', ' + (hit ? 'shortage' : 'in stock')
            + ', score ' + score + (tied ? ', tied' : '');
          tile.setAttribute('aria-label', title);
          tile.title = title;
          tile.append(element('span', store), element('i', hit ? '◆' : '○'), element('b', score));
          if (tied) tile.classList.add('tied');
          items.append(tile);
        });
        group.append(items);
        if (!merged) group.append(element('span', 'AP ' + formatted(ap(records)), 'rate'));
        matrix.append(group);
      });
      card.append(matrix);
      return card;
    });
    $('queues').replaceChildren(...panels);
    $('reading').textContent = merged
      ? 'The truck has three spaces. B catches two shortages in its first three items. A catches one. Read left to right, highest score first. Underlines mark tied scores.'
      : 'A finds all three shortages first within their stores. B ties a shortage with an in-stock item at East. Neither model receives an AP score at West.';
  }

  const fields = all.map((initial, i) => {
    const label = element('label', 'Pick ' + (i + 1));
    const field = element('select');
    for (const key of all) field.add(new Option(names[key], key));
    field.value = initial;
    field.addEventListener('change', update);
    label.append(field);
    $('choices').append(label);
    return field;
  });
  function update() {
    const picks = fields.map(s => s.value);
    const a = ap(rank(picks, 1)), b = ap(rank(picks, 2));
    $('ap-a').textContent = formatted(a);
    $('ap-b').textContent = formatted(b);
    if (a === null) {
      $('change').textContent = 'N/A';
      $('outcome').textContent = 'No shortages. Set this draw aside for both models.';
      return;
    }
    const gap = Math.abs(b - a) < 1e-12 ? 0 : b - a;
    $('change').textContent = (gap > 0 ? '+' : gap < 0 ? '−' : '') + formatted(Math.abs(gap));
    const call = gap > 0 ? 'B wins.' : gap < 0 ? 'A wins.' : 'The models tie.';
    const count = picks.filter(key => key !== 'W').length;
    $('outcome').textContent = call + ' This draw contains ' + count + (count === 1 ? ' shortage.' : ' shortages.');
  }

  $('pooled').addEventListener('click', () => show(true));
  $('separate').addEventListener('click', () => show(false));
  for (const [id, picks] of [['reset', all], ['east', 'EEEE'], ['west', 'WWWW']]) {
    $(id).addEventListener('click', () => {
      fields.forEach((field, i) => {field.value = picks[i];});
      update();
    });
  }
  show(true);
  update();
  $('views').hidden = false;
  $('chooser').hidden = false;
})();
