'use strict';
const el = (id) => document.getElementById(id);
const GiB = 1024 ** 3;
const fields = ['query', 'fit', 'access', 'category', 'order', 'budget', 'tier', 'prize', 'open', 'kind', 'goal', 'source', 'new'];
const kinds = ['All', 'Within budget', 'Fits', 'Stage', 'Over budget', 'Unknown'];
const pageSize = 20;
let surveyDate,
  rows = [],
  subset = [],
  page = 0,
  selected = 'All';
const sizes = ['B', 'KiB', 'MiB', 'GiB', 'TiB'];
function bytes(n) {
  if (!n) return 'Unknown';
  const i = Math.max(0, Math.min(4, Math.floor(Math.log(n) / Math.log(1024))));
  return +(n / 1024 ** i).toFixed(2) + ' ' + sizes[i];
}
const kg = (r) => 'https://www.kaggle.com/competitions/' + encodeURIComponent(r.slug);
const escapeText = (s) =>
  String(s).replace(
    /[&<>"']/g,
    (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c],
  );
const cutoff = (r) => (r.entry && r.entry < r.deadline ? r.entry : r.deadline);
const compact = (d) => d.slice(0, 10);
const longDate = (d) =>
  d ? d.slice(0, 19).replace('T', ' ') + ' UTC' : 'No separate date in the index';
const cash = (r) => r.reward === 'USD';
const money = (r) =>
  cash(r) ? '$' + r.amount.toLocaleString('en-US') : r.reward || 'No listed prize';
function storage(r) {
  const b = Number(el('budget').value) * GiB;
  return !r.working
    ? 'Unknown'
    : r.working > b
      ? 'Over budget'
      : r.working > b / 2
        ? 'Stage'
        : 'Fits';
}
const needsReview = (r) => ['Check formula', 'Check conflict'].includes(r.metricSource);
const metric = (r) => {
  if (r.direction === 'Judged') return 'Judged';
  const arrow = { Maximise: '↑', Minimise: '↓' }[r.direction] || '?';
  return r.metric + ' ' + arrow;
};
function record(r) {
  const s = storage(r),
    tier = r.tier ? ' · Tier qualifying' : '',
    url = kg(r);
  const end = r.category === 'Getting Started' ? 'Ongoing' : compact(r.deadline);
  const expired = Date.parse(cutoff(r)) <= Date.now();
  const when = r.entry && r.entry < r.deadline ? 'Enter ' + compact(r.entry) : end;
  const limit =
    r.maxTeam === 1 ? 'Solo' : r.maxTeam ? 'Team limit ' + r.maxTeam : 'Team limit unlisted';
  const entryNote =
    r.entry && r.entry < r.deadline
      ? 'Final ' + end
      : r.entry
        ? 'Entry by final'
        : 'Check entry date';
  return (
    '<details class="record"><summary class="row">' +
    '<span><b class="title">' +
    (r.priority ? '<span class="rank">#' + r.priority + ' </span>' : '') +
    (r.new ? '<span class="rank">NEW</span> ' : '') +
    escapeText(r.title) +
    '</b><small>' +
    escapeText(r.category) +
    ' · ' +
    r.teams.toLocaleString('en-US') +
    (r.teams === 1 ? ' team · ' : ' teams · ') +
    escapeText(money(r)) +
    '</small><small class="objective">' +
    escapeText(r.kind) +
    ' · ' +
    escapeText(metric(r)) +
    (needsReview(r) ? ' <b>Verify metric</b>' : '') +
    '</small></span>' +
    '<span data-hint="UTC CUTOFF">' +
    when +
    '<small>' +
    (expired ? 'Cutoff passed' : entryNote) +
    '</small></span>' +
    '<span data-hint="WORKING SPACE"><b class="size">' +
    bytes(r.working) +
    '</b><small><b class="' +
    s.toLowerCase().split(' ')[0] +
    '">' +
    s +
    '</b></small></span>' +
    '<span data-hint="RUST FIT"><span class="flag ' +
    r.fit.toLowerCase() +
    '">' +
    r.fit +
    '</span></span>' +
    '<span data-hint="ENTRY REVIEW"><span class="flag ' +
    r.access.toLowerCase().split(' ')[0] +
    '">' +
    r.access +
    '</span></span></summary>' +
    '<div class="detail"><p><strong>' +
    escapeText(r.direction === 'Judged' ? 'Judged submission' : r.direction + ' · ' + r.metric) +
    '</strong> · ' +
    escapeText(r.metricSource) +
    ' · ' +
    escapeText(r.format) +
    tier +
    ' · ' +
    limit +
    ' · ' +
    (r.daily ? r.daily + ' submissions/day' : 'Check daily limit') +
    '</p>' +
    '<p>Archive ' +
    bytes(r.archive) +
    ' · Extracted ' +
    bytes(r.extracted) +
    ' · Working estimate ' +
    bytes(r.working) +
    '</p>' +
    '<p>Entry: ' +
    longDate(r.entry) +
    ' · Final: ' +
    (r.category === 'Getting Started'
      ? 'Ongoing (index date ' + compact(r.deadline) + ')'
      : longDate(r.deadline)) +
    '</p>' +
    '<p>' +
    escapeText(
      r.note ||
        {
          Hold: 'Verify whether entry is allowed before starting.',
          'Course check': 'Look for enrollment, cohort or training requirements in the host rules.',
        }[r.access] ||
        'Screened from public metadata. Verify the current rules and data before allocating resources.',
    ) +
    '</p>' +
    '<a href="' +
    url +
    '">Overview ↗</a><a href="' +
    url +
    '/data">Data ↗</a><a href="' +
    url +
    '/rules">Rules ↗</a>' +
    (r.format === 'Hackathon' ? '' : '<a href="' + url + '/leaderboard">Leaderboard ↗</a>') +
    '</div></details>'
  );
}
function display() {
  const start = page * pageSize;
  const pages = Math.max(1, Math.ceil(subset.length / pageSize));
  el('count').textContent = subset.length
    ? start +
      1 +
      '–' +
      Math.min(start + pageSize, subset.length) +
      ' of ' +
      subset.length +
      ' listings'
    : 'No matching listings';
  el('rows').innerHTML =
    subset
      .slice(start, start + pageSize)
      .map(record)
      .join('') || '<p class="empty">No matches. Try a different budget or clear some filters.</p>';
  el('page').textContent = page + 1 + ' / ' + pages;
  el('prev').disabled = !page;
  el('next').disabled = page + 1 >= pages;
  el('save').disabled = !subset.length;
}
function update() {
  const q = el('query').value.trim().toLowerCase(),
    c = el('category').value,
    a = el('access').value,
    f = el('fit').value,
    kind = el('kind').value,
    source = el('source').value,
    goal = el('goal').value;
  const now = Date.now();
  let filtered = rows.filter(
    (r) =>
      (!q || [r.title, r.slug, r.kind, r.metric, r.format, r.note].join(' ').toLowerCase().includes(q)) &&
      (!c || (c === 'Main' ? r.category !== 'Community' : r.category === c)) &&
      (!f || r.fit === f) &&
      (!kind || r.kind === kind) &&
      (!goal || r.direction === goal) &&
      (!source || (source === 'verify' ? needsReview(r) : r.metricSource === source)) &&
      (!el('new').checked || r.new) &&
      (!a ||
        (a === 'candidates'
          ? ['Conditions', 'Review rules'].includes(r.access)
          : r.access === a)) &&
      (!el('tier').checked || r.tier) &&
      (!el('prize').checked || cash(r)) &&
      (!el('open').checked || Date.parse(cutoff(r)) > now),
  );
  const matches = (r, kind) =>
    kind === 'All' ||
    (kind === 'Within budget' ? ['Fits', 'Stage'].includes(storage(r)) : storage(r) === kind);
  const count = (kind) => filtered.filter((r) => matches(r, kind)).length;
  el('capacity').value = el('budget').value + ' GiB';
  for (const b of el('summary').children) {
    b.setAttribute('aria-pressed', String(selected === b.dataset.kind));
    b.firstElementChild.textContent = count(b.dataset.kind);
  }
  const rank = (r) =>
    r.priority ??
    100 +
      ['Fits', 'Stage', 'Unknown', 'Over budget'].indexOf(storage(r)) * 100 +
      ['Review rules', 'Conditions', 'Course check', 'Hold'].indexOf(r.access) * 10 +
      ['Direct', 'Adapt', 'Review', 'Specialist'].indexOf(r.fit);
  const order = {
    rank: (a, b) => rank(a) - rank(b),
    entry: (a, b) => cutoff(a).localeCompare(cutoff(b)),
    large: (a, b) => (b.working ?? -1) - (a.working ?? -1),
    small: (a, b) => (a.working ?? Infinity) - (b.working ?? Infinity),
    teams: (a, b) => a.teams - b.teams,
    money: (a, b) => (cash(b) ? b.amount : 0) - (cash(a) ? a.amount : 0),
    title: (a, b) => a.title.localeCompare(b.title),
  }[el('order').value];
  subset = filtered
    .filter((r) => matches(r, selected))
    .sort(
      (a, b) => order(a, b) || cutoff(a).localeCompare(cutoff(b)) || a.slug.localeCompare(b.slug),
    );
  page = 0;
  display();
  const params = new URLSearchParams();
  for (const id of fields) {
    const field = el(id);
    if (field.type === 'checkbox') {
      if (field.checked) params.set(id, '1');
    } else if (field.value && field.value !== ({ budget: '48', order: 'rank' }[id] || ''))
      params.set(id, field.value);
  }
  if (selected !== 'All') params.set('storage', selected);
  const url = location.pathname + (params.size ? '?' + params : '') + location.hash;
  if (url !== location.pathname + location.search + location.hash)
    history.replaceState(null, '', url);
}
function reset(params) {
  for (const id of fields) {
    const field = el(id);
    let v = params.get(id) || { budget: '48', order: 'rank' }[id] || '';
    if (field.type === 'checkbox') field.checked = v === '1';
    else {
      field.value = v;
      if (field.selectedIndex === -1) field.selectedIndex = 0;
    }
  }
  selected = kinds.includes(params.get('storage')) ? params.get('storage') : 'All';
  update();
}
function exportCsv() {
  const quote = (v) => {
    let s = String(v ?? '');
    if (/^[\s]*[=+@-]/.test(s)) s = "'" + s;
    return '"' + s.replaceAll('"', '""') + '"';
  };
  const data = subset.map((r) => ({
    ...r,
    asOf: surveyDate,
    storage: storage(r),
    budgetGiB: Number(el('budget').value),
    url: kg(r),
  }));
  const keys = [...new Set(data.flatMap((r) => Object.keys(r)))];
  const csv = [keys.join(','), ...data.map((r) => keys.map((k) => quote(r[k])).join(','))].join(
    '\r\n',
  );
  const link = document.createElement('a');
  link.href = URL.createObjectURL(new Blob(['\ufeff', csv], { type: 'text/csv;charset=utf-8' }));
  link.download = 'kaggle-rust-lab-' + compact(surveyDate) + '.csv';
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 10000);
}
async function init() {
  const res = await fetch('data/competitions.json?v=229937cac405');
  if (!res.ok) throw Error(String(res.status));
  const data = await res.json();
  rows = data.rows;
  surveyDate = data.asOf;
  for (const kind of [...new Set(rows.map((r) => r.kind))].sort()) {
    el('kind').add(new Option(kind, kind));
  }
  for (const kind of kinds) {
    const b = document.createElement('button');
    b.dataset.kind = kind;
    b.innerHTML = '<strong></strong>' + kind;
    b.onclick = () => {
      selected = kind;
      if (kind === 'Over budget') el('order').value = 'large';
      if (kind === 'All' || kind === 'Within budget') el('order').value = 'rank';
      update();
    };
    el('summary').appendChild(b);
  }
  for (const id of fields) el(id).addEventListener('input', update);
  el('prev').onclick = () => {
    page--;
    display();
    el('table').scrollIntoView();
  };
  el('next').onclick = () => {
    page++;
    display();
    el('table').scrollIntoView();
  };
  el('reset').onclick = () => reset(new URLSearchParams());
  el('save').onclick = exportCsv;
  reset(new URLSearchParams(location.search));
}
init().catch(() => {
  el('count').innerHTML =
    'Snapshot unavailable. <a href="https://github.com/dmoliveira/kaggle-rust-lab/blob/main/CATALOG.md">Open the ordered catalog on GitHub</a>.';
});
