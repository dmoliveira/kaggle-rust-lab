'use strict';
const tag = (name, text) => {
  const element = document.createElement(name);
  element.textContent = text;
  return element;
};
async function renderTargets() {
  const { boards } = await (await fetch('data/targets.json?v=b1a7c9db4afe')).json();
  const table = document.createElement('table');
  const head = table.createTHead().insertRow();
  for (const text of ['Public board', 'Teams', 'Public', '1st', '3rd', '10th'])
    head.append(tag('th', text));
  const body = table.createTBody();
  for (const row of boards) {
    const tr = body.insertRow();
    const link = tag('a', row.label);
    link.href =
      'https://www.kaggle.com/competitions/' + encodeURIComponent(row.slug) + '/leaderboard';
    tr.insertCell().append(link, tag('small', row.metric));
    for (const v of [
      row.teams.toLocaleString('en-US'),
      row.publicPercent + '%',
      row.first,
      row.third,
      row.tenth,
    ])
      tr.insertCell().textContent = v;
  }
  document.querySelector('#targets').replaceChildren(table);
}
function scoreGap(reference, score, direction) {
  if (!Number.isFinite(reference) || !Number.isFinite(score)) return null;
  if (direction === 'higher') return reference - score;
  if (direction === 'lower') return score - reference;
  throw new Error('Missing metric direction');
}
function standings(run, model) {
  return [
    { label: 'Public leader', reference: run.publicLeader, score: model.publicScore },
    { label: 'Private leader', reference: run.privateWinner, score: model.privateScore },
  ].map((board) => ({ ...board, gap: scoreGap(board.reference, board.score, run.direction) }));
}
function number(value, digits = 5) {
  return Number.isFinite(value) ? value.toFixed(digits) : 'Pending';
}
function publicGap(run, model) {
  const value = scoreGap(run.publicLeader, model.publicScore, run.direction);
  if (value === null) return 'Pending';
  return value < 0 ? 'Refresh board' : number(value, run.precision);
}
function modelPanel(run, m, blend = false) {
  const div = tag('section', '');
  div.className = 'entry-model' + (blend ? ' entry-blend' : '');
  const heading = tag('h4', m.name);
  const description = tag('p', m.method || '');
  const numbers = tag('dl', '');
  const field = (label, value) => {
    const row = tag('div', '');
    row.append(tag('dt', label), tag('dd', value));
    numbers.append(row);
  };
  if (run.unsubmitted?.includes(m.name)) {
    field('Kaggle entry', 'Local test only');
  } else if (m.validationOnly) {
    field('Kaggle entry', 'Withheld');
  } else {
    field('Public score', number(m.publicScore, run.precision));
    field('Gap to first', publicGap(run, m));
  }
  if (Number.isFinite(m.mean)) {
    const spread = Number.isFinite(m.sd) ? ' ± ' + number(m.sd, run.precision) : '';
    field('Local validation', number(m.mean, run.precision) + spread);
  }
  if (Number.isFinite(m.seconds)) field('Rust wall time', number(m.seconds, 1) + ' s');
  if (Number.isFinite(m.peakMiB)) field('Peak Rust RSS', number(m.peakMiB, 1) + ' MiB');
  const final = standings(run, m)[1];
  if (Number.isFinite(final.reference) && Number.isFinite(final.score)) {
    field('Private leader', number(final.reference, run.precision));
    field('Our private score', number(final.score, run.precision));
    field('Private gap', final.gap < 0 ? 'Refresh board' : number(final.gap, run.precision));
  }
  div.append(heading);
  if (m.method) div.append(description);
  div.append(numbers);
  return div;
}
function resultCard(r) {
  const box = tag('article', '');
  box.className = 'entry-card';
  if (r.id) box.id = r.id;
  const board = tag('a', 'Kaggle standings ↗');
  board.href = 'https://www.kaggle.com/competitions/' + encodeURIComponent(r.competition) + '/leaderboard';
  const info = tag('p', r.metric + (r.direction === 'higher' ? ' ↑' : ' ↓') + '   ·   ' + r.date);
  info.className = 'eyebrow';
  const lead = tag('div', '');
  lead.className = 'entry-lead';
  lead.append(tag('b', 'Public leader  ' + number(r.publicLeader, r.precision)), board);
  box.append(info, tag('h3', r.title || r.competition), lead);
  if (r.boardAt) {
    const time = r.boardAt.replace('T', ' ').replace('Z', ' UTC');
    const position = Number.isInteger(r.place) && Number.isInteger(r.teams)
      ? 'Public rank ' + r.place.toLocaleString('en-US') + ' of ' + r.teams.toLocaleString('en-US') + ' · '
      : '';
    const counted = r.teamsAt ? ' · Team count at ' + r.teamsAt.replace('T', ' ').replace('Z', ' UTC') : '';
    const date = tag('p', position + time + counted);
    date.className = 'entry-date';
    box.append(date);
  }
  if (Number.isInteger(r.privatePlace) && Number.isInteger(r.privateTeams)) {
    const outcome = tag('p', 'Private rank ' + r.privatePlace.toLocaleString('en-US') + ' of ' +
      r.privateTeams.toLocaleString('en-US') + ' · ' + r.privateEntry + ' · ' +
      r.privateAt.replace('T', ' ').replace('Z', ' UTC'));
    outcome.className = 'entry-date';
    box.append(outcome);
  }
  if (r.publicScoresOnly) {
    const label = tag('span', r.privateWinner == null ? 'Public scores only' : 'Public and private standings');
    label.className = 'public-only';
    box.append(label);
  }
  const models = tag('div', '');
  models.className = 'entry-grid';
  for (const m of r.models) models.append(modelPanel(r, m));
  box.append(models);
  for (const m of r.blends || []) box.append(modelPanel(r, m, true));
  for (const m of r.otherEntries || []) {
    const extra = modelPanel(r, m);
    extra.classList.add('entry-other');
    box.append(extra);
  }
  const protocol = tag('p', r.split);
  protocol.className = 'entry-protocol';
  box.append(protocol, tag('p', r.learning));
  if (r.models.every((m) => Array.isArray(m.scores) && m.scores.length)) {
    const details = tag('details', '');
    details.append(tag('summary', 'Compare validation folds'));
    const evaluated = [
      ...r.models,
      ...(r.blends || []).filter((m) => m.scores?.length === r.models[0].scores.length),
    ];
    const table = tag('table', '');
    const head = table.createTHead().insertRow();
    for (const text of [r.foldHeading || (r.foldLabels ? 'Seed/fold' : 'Fold'), ...evaluated.map((m) => m.name)]) head.append(tag('th', text));
    const body = table.createTBody();
    r.models[0].scores.forEach((_, i) => {
      const row = body.insertRow();
      row.append(tag('th', r.foldLabels?.[i] || String(i + 1)));
      for (const m of evaluated) row.insertCell().textContent = number(m.scores[i], r.precision);
    });
    details.append(table);
    box.append(details);
  }
  const links = tag('div', '');
  links.className = 'entry-links';
  const sources = [...(r.references || [])];
  if (r.solutionUrl) sources.unshift({ url: r.solutionUrl, label: r.solutionLabel });
  for (const ref of sources) {
    const source = tag('a', ref.label + ' ↗');
    source.href = ref.url;
    links.append(source);
  }
  if (sources.length) box.append(links);
  if (r.privateWinner == null) {
    const pending = tag('small', r.ongoing ? 'Ongoing practice leaderboard' : 'Final standings pending');
    pending.className = 'entry-status';
    box.append(pending);
  }
  return box;
}
function bestOnBoard(r) {
  const scored = [...r.models, ...(r.blends || []), ...(r.otherEntries || [])].filter((m) => Number.isFinite(m.publicScore));
  const sign = r.direction === 'higher' ? 1 : -1;
  if (!scored.length) return null;
  const best = Math.max(...scored.map((m) => m.publicScore * sign)) * sign;
  return {
    best, metric: r.metric, direction: r.direction,
    names: scored.filter((m) => m.publicScore === best).map((m) => m.name),
    gap: scoreGap(r.publicLeader, best, r.direction),
  };
}
function resultLink(r) {
  const link = tag('a', '');
  link.href = '#' + r.id;
  const best = bestOnBoard(r);
  const rank = Number.isInteger(r.place) && Number.isInteger(r.teams)
    ? '#' + r.place.toLocaleString('en-US') + ' / ' + r.teams.toLocaleString('en-US')
    : 'See results';
  const text = tag('div', '');
  text.append(tag('b', r.title), tag('span', best ? best.names.join(' + ') : 'Pending'));
  const score = tag('div', '');
  if (best) {
    score.append(tag('b', number(best.best, r.precision)),
      tag('span', best.metric + (best.direction === 'higher' ? ' ↑' : ' ↓')));
  }
  const position = tag('strong', rank);
  link.append(text, score, position);
  return link;
}
async function renderResults() {
  const response = await fetch('data/results.json?v=d87bd1bc6f1c');
  if (!response.ok) throw new Error('Could not load results');
  const runs = await response.json();
  const cards = runs.map(resultCard);
  const menu = document.querySelector('#resultIndex');
  menu.replaceChildren(...runs.map(resultLink));
  menu.hidden = !runs.length;
  document.querySelector('#resultsList').replaceChildren(...cards);
  const empty = document.querySelector('#emptyResults');
  empty.hidden = Boolean(cards.length);
  if (!cards.length) empty.textContent = 'No comparisons have been published yet.';
  const target = cards.find((card) => '#' + card.id === window.location.hash);
  if (target) target.scrollIntoView({ block: 'start' });
}
if (typeof module !== 'undefined') module.exports = { scoreGap, standings, publicGap, number, bestOnBoard };
if (typeof document !== 'undefined') {
  // Let the survey table above the results take its final height before navigating.
  renderTargets().catch(() => {}).then(renderResults).catch(() => {
    const error = document.querySelector('#emptyResults');
    error.hidden = false;
    error.textContent = 'Detailed cards could not load. The public score summaries appear below.';
  });
}
