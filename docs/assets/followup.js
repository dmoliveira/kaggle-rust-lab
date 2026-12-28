'use strict';

// Scores are counts of half-points. Keep denominators explicit until display.
function eventPair(a, b) {
  if (a.day === b.day && a.failed === b.failed) return null;
  const left = a.day < b.day || (a.day === b.day && a.failed);
  const first = left ? a : b;
  const second = left ? b : a;
  if (!first.failed) return null;
  const credit = k => first[k] === second[k] ? 1 : first[k] > second[k] ? 2 : 0;
  return {first, second, a: credit('a'), b: credit('b')};
}

function withinSite(rows) {
  const out = [];
  for (let i = 0; i < rows.length; i++) {
    for (let j = i + 1; j < rows.length; j++) {
      out.push({x: rows[i], y: rows[j], order: eventPair(rows[i], rows[j])});
    }
  }
  return out;
}

function tally(rows) {
  const t = {n: 0, a: 0, b: 0};
  for (const {order} of withinSite(rows)) {
    if (!order) continue;
    t.n++;
    t.a += order.a;
    t.b += order.b;
  }
  return t;
}

function combine(n, s, sites) {
  const divisor = sites ? 4 * n.n * s.n : 2 * (n.n + s.n);
  if (!divisor) return null;
  const score = k => (sites ? n[k] * s.n + s[k] * n.n : n[k] + s[k]) / divisor;
  return {a: score('a'), b: score('b')};
}

function initPumps() {
  const get = id => document.getElementById(id);
  const set = (id, text) => { get(id).textContent = text; };
  const records = [...document.querySelectorAll('[data-pump]')].map(element => {
    const [name, day, failed, a, b] = element.dataset.pump.split(' ');
    return {name, day: +day, failed: failed === '1', a: +a, b: +b, element};
  });
  const north = records.filter(v => v.name.startsWith('N'));
  const south = records.filter(v => v.name.startsWith('S'));
  const pairs = [...withinSite(north), ...withinSite(south)];
  const menu = get('comparison');
  pairs.forEach(({x, y}, i) => {
    menu.add(new Option(x.name + ' and ' + y.name, String(i)));
  });
  function inspect() {
    const {x, y, order} = pairs[menu.selectedIndex];
    records.forEach(r => r.element.classList.toggle('selected', r === x || r === y));
    if (!order) {
      if (x.day === y.day) {
        set('verdict', 'Same failure day · no credit assigned');
        set('reason', 'Both pumps failed on day ' + x.day + '. The log gives no way to tell which failed first.');
      } else {
        const cut = x.day < y.day ? x : y;
        set('verdict', 'Follow-up ended too early · no credit assigned');
        set('reason', cut.name + ' was still working on day ' + cut.day +
          '. We lost contact before the other pump’s last report. Either pump could have failed first.');
      }
      return;
    }
    const {first, second} = order;
    set('verdict', first.name + ' failed first · A earns ' + order.a / 2 + ', B earns ' + order.b / 2);
    const why = first.day === second.day
      ? second.name + ' still worked at the end of day ' + first.day + ', after failures were logged.'
      : first.name + ' failed on day ' + first.day + '. ' + second.name + ' lasted until at least day ' + second.day + '.';
    const risk = k => k.toUpperCase() + ' gives ' + first.name + ' a ' + first[k] +
      ' and ' + second.name + ' a ' + second[k] + '.';
    set('reason', [why, risk('a'), risk('b')].join(' '));
  }
  menu.onchange = inspect;
  for (const [button, name] of [['same', 'N1 and N2'], ['together', 'N1 and N3'], ['unknown', 'N2 and N4']]) {
    get(button).onclick = () => {
      menu.selectedIndex = [...menu.options].findIndex(opt => opt.text === name);
      inspect();
    };
  }
  const left = tally(north);
  const right = tally(south);
  function weight(sites) {
    const share = sites ? 0.5 : left.n / (left.n + right.n);
    get('sites').setAttribute('aria-pressed', String(sites));
    get('pairs').setAttribute('aria-pressed', String(!sites));
    set('north-share', 'North ' + (100 * share).toFixed(1) + '%');
    set('south-share', 'South ' + (100 * (1 - share)).toFixed(1) + '%');
    get('stripe').style.width = 100 * share + '%';
    const scores = combine(left, right, sites);
    const lead = Math.abs(scores.a - scores.b).toFixed(4);
    for (const k of ['a', 'b']) {
      set('score-' + k, scores[k].toFixed(4));
      const n = left[k] / 2, s = right[k] / 2;
      set('math-' + k, sites ? '(' + n + '/7 + ' + s + '/2) ÷ 2' : '(' + n + ' + ' + s + ') ÷ 9');
    }
    set('decision', sites
      ? 'B leads by ' + lead + '. South now gets half the weight. B orders both of its pairs correctly.'
      : 'A leads by ' + lead + '. Seven of the nine known orders come from North, where A does better.');
  }
  get('pairs').onclick = () => weight(false);
  get('sites').onclick = () => weight(true);

  function choices(site, rows) {
    return rows.map((r, i) => {
      const label = document.createElement('label');
      label.textContent = site + ' ' + (i + 1);
      const sel = document.createElement('select');
      rows.forEach(row => sel.add(new Option(row.name, row.name)));
      sel.selectedIndex = i;
      sel.onchange = update;
      label.append(sel);
      get(site.toLowerCase() + '-choices').append(label);
      return sel;
    });
  }
  const a = choices('North', north);
  const b = choices('South', south);
  function update() {
    const n = tally(a.map(sel => north[sel.selectedIndex]));
    const s = tally(b.map(sel => south[sel.selectedIndex]));
    const total = n.n + s.n;
    const desc = t => t ? 'A ' + t.a.toFixed(4) + ' · B ' + t.b.toFixed(4) : 'undefined';
    set('counts', total + ' comparable ' + (total === 1 ? 'pair' : 'pairs') + ' · North ' + n.n + ' · South ' + s.n);
    set('weighted', 'Equal pairs · ' + desc(combine(n, s, false)) + (total ? '' : ' (no comparable pairs)'));
    set('balanced', 'Equal sites · ' + desc(combine(n, s, true)) +
      (n.n && s.n ? '' : ' (each site needs a pair)'));
  }
  function preset(l, r) {
    a.forEach((sel, i) => { sel.selectedIndex = l ?? i; });
    b.forEach((sel, i) => { sel.selectedIndex = r ?? i; });
    update();
  }
  get('original').onclick = () => preset();
  get('only').onclick = () => preset(1);
  get('none').onclick = () => preset(1, 1);
  inspect();
  weight(false);
  update();
  for (const id of ['inspect', 'weighting', 'draw-controls']) get(id).hidden = false;
}
if (typeof document !== 'undefined') initPumps();
if (typeof module !== 'undefined') module.exports = {eventPair, withinSite, tally, combine};
