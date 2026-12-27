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
async function renderResults() {
  const runs = await (await fetch('data/results.json?v=37517e5f3dc6')).json();
  if (runs.length) document.querySelector('#emptyResults').hidden = true;
  for (const r of runs) {
    const box = tag('article', '');
    box.append(tag('h3', r.competition + ' · ' + r.date), tag('p', r.metric + ' · ' + r.split));
    for (const m of r.models)
      box.append(
        tag(
          'p',
          m.name +
            ' · CV ' +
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
    box.append(
      tag(
        'p',
        'Public score ' +
          (r.publicScore ?? 'pending') +
          ' · Private score ' +
          (r.privateScore ?? 'pending'),
      ),
      tag('p', r.learning),
    );
    document.querySelector('#resultsList').append(box);
  }
}
renderTargets().catch(() => {});
renderResults().catch(() => {
  document.querySelector('#emptyResults').textContent =
    'The run register could not load. Use the JSON link below.';
});
