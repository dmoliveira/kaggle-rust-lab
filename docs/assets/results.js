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
    { label: 'Final winner', reference: run.privateWinner, score: model.privateScore },
  ].map((board) => ({ ...board, gap: scoreGap(board.reference, board.score, run.direction) }));
}
async function renderResults() {
  const runs = await (await fetch('data/results.json?v=37517e5f3dc6')).json();
  if (runs.length) document.querySelector('#emptyResults').hidden = true;
  for (const r of runs) {
    const box = tag('article', '');
    const board = tag('a', 'Kaggle standings ↗');
    board.href =
      'https://www.kaggle.com/competitions/' + encodeURIComponent(r.competition) + '/leaderboard';
    box.append(
      tag('h3', r.competition + ' · ' + r.date),
      tag('p', r.metric + ' · ' + r.split),
      board,
    );
    for (const m of r.models) {
      box.append(tag('h4', m.name));
      box.append(
        tag(
          'p',
          'Local validation ' +
            m.mean +
            ' ± ' +
            m.sd +
            ' · ' +
            m.seconds +
            ' s · ' +
            m.peakMiB +
            ' MiB peak',
        ),
      );
      for (const b of standings(r, m)) {
        let gap = 'pending';
        if (b.gap !== null)
          gap = b.gap < 0 ? 'refresh standings' : String(Number(b.gap.toPrecision(8)));
        box.append(
          tag(
            'p',
            b.label +
              ' ' +
              (b.reference ?? 'pending') +
              ' · Our score ' +
              (b.score ?? 'pending') +
              ' · Gap ' +
              gap,
          ),
        );
      }
    }
    if (r.solutionUrl) {
      const source = tag('a', r.solutionLabel + ' ↗');
      source.href = r.solutionUrl;
      box.append(source);
    }
    box.append(tag('p', r.learning));
    document.querySelector('#resultsList').append(box);
  }
}
if (typeof module !== 'undefined') module.exports = { scoreGap, standings };
if (typeof document !== 'undefined') {
  renderTargets().catch(() => {});
  renderResults().catch(() => {
    document.querySelector('#emptyResults').textContent =
      'The run register could not load. Use the JSON link below.';
  });
}
