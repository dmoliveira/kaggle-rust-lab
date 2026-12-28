'use strict';

// Local indices follow the Rust fixture, while the page numbers readings from one.
function shopSplit(mask) {
  if (!Number.isInteger(mask) || mask < 0 || mask > 3) throw new RangeError('Invalid mask');
  return [0, 0, 1, 2, 3, 3, 4, 5].map((item, i) => {
    const kind = Math.floor(i / 4);
    const role = item % 3 !== 1 ? 'Query' : (mask & (1 << kind)) ? 'Visible' : 'Hidden';
    return { i, item, kind, role };
  });
}

function shopVote(p, labels, hits, weight, preserve) {
  if (!Array.isArray(p) || p.length !== 3 || p.some(x => !Number.isFinite(x) || x < 0) ||
      Math.abs(p.reduce((a, b) => a + b, 0) - 1) > 1e-12 ||
      !Number.isFinite(weight) || weight < 0 || weight > 1 ||
      labels.some(v => !Number.isInteger(v) || v < 0 || v >= p.length) ||
      hits.some(i => !Number.isInteger(i) || i < 0 || i >= labels.length) ||
      new Set(hits).size !== hits.length) {
    throw new RangeError('Check vote inputs');
  }
  if (hits.length === 0 || weight === 0) return p.slice();
  const available = new Set(labels);
  const mass = preserve ? p.reduce((s, v, i) => s + (available.has(i) ? v : 0), 0) : 1;
  return p.map((v, i) => {
    if (preserve && !available.has(i)) return v;
    const votes = hits.filter(j => labels[j] === i).length;
    return (1 - weight) * v + weight * mass * votes / hits.length;
  });
}

function shopExample(fourth, weight) {
  if (fourth !== 'B' && fourth !== 'C') throw new RangeError('Unknown part');
  return [false, true].map(preserve =>
    shopVote([.2, .3, .5], [0, 0, 1, fourth === 'B' ? 1 : 2], [0, 1, 2], weight, preserve));
}

function renderShop() {
  const get = id => document.getElementById(id);
  const el = (tag, text, cls) => {
    const node = document.createElement(tag);
    if (text) node.textContent = text;
    if (cls) node.className = cls;
    return node;
  };
  const fourth = document.querySelector('input[name=fourth]:checked').value;
  const weight = Number(get('strength').value);
  const percent = x => (100 * x).toFixed(1).replace(/\.0$/, '') + '%';
  get('share').textContent = weight + '%';
  get('strength').setAttribute('aria-valuetext', weight + '% local votes');
  get('far').textContent = fourth;
  const pair = shopExample(fourth, weight / 100);
  const winners = pair.map(values => values.map((v, i) =>
    Math.abs(Math.max(...values) - v) < 1e-12 ? 'ABC'[i] : '').filter(Boolean).join(' + '));
  get('probabilities').replaceChildren(...pair.map((values, k) => {
    const card = el('div', '', 'rule');
    card.append(el('strong', k ? 'Preserve missing classes' : 'Ordinary vote'));
    values.forEach((v, i) => {
      const row = el('div', '', 'prob');
      const line = el('div');
      const bar = el('i');
      bar.style.width = percent(v);
      line.append(bar);
      row.append(el('b', 'ABC'[i]), line, el('span', percent(v)));
      card.append(row);
    });
    card.append(el('span', 'Highest probability · ' + winners[k], 'winner'));
    return card;
  }));
  get('story').textContent = 'Class C gets ' + percent(pair[0][2]) + ' under the ordinary vote and ' +
    percent(pair[1][2]) + ' under the second policy. ' +
    (weight === 0 ? 'The model alone decides.' : fourth === 'C' ?
      'The catalog includes C. Neither policy reserves any probability for it.' :
      'The catalog has no example of C. The second policy keeps its original probability.');
}

function renderShopSplit() {
  const get = id => document.getElementById(id);
  const mask = Number(get('keep-a').checked) + 2 * Number(get('keep-b').checked);
  const rows = shopSplit(mask);
  get('readings').replaceChildren(...rows.map(({ i, item, kind, role }) => {
    const card = document.createElement('div');
    card.className = 'reading ' + role.toLowerCase();
    for (const [tag, text] of [['small', 'Reading ' + (i + 1)], ['b', 'Part ' + (item + 1)],
      ['span', (role === 'Query' ? 'Query' : role + ' ' + 'AB'[kind])]]) {
      const part = document.createElement(tag);
      part.textContent = text;
      card.append(part);
    }
    return card;
  }));
  const count = rows.filter(r => r.role === 'Visible').length;
  const query = rows.filter(r => r.role === 'Query');
  const items = new Set(query.map(r => r.item));
  const overlap = rows.filter(r => r.role !== 'Query' && items.has(r.item)).length;
  get('tally').textContent = count + (count === 1 ? ' reference' : ' references') +
    ' visible · ' + query.length + ' queries · ' + items.size + ' distinct query parts · ' + overlap + ' shared';
}

if (typeof document !== 'undefined') {
  document.querySelectorAll('[name=fourth]').forEach(o => o.addEventListener('change', renderShop));
  document.getElementById('strength').addEventListener('input', renderShop);
  document.getElementById('reset').addEventListener('click', () => {
    document.getElementById('strength').value = '60';
    document.querySelector('[name=fourth][value=B]').checked = true;
    renderShop();
  });
  for (const id of ['keep-a', 'keep-b']) document.getElementById(id).addEventListener('change', renderShopSplit);
  renderShop();
  renderShopSplit();
  document.querySelectorAll('.interaction').forEach(node => { node.hidden = false; });
}
if (typeof module !== 'undefined') module.exports = { shopVote, shopExample, shopSplit };
