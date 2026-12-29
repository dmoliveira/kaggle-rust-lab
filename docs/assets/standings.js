'use strict';

// The reviewed HTML contains every result. Filtering only reorders or hides rows.
function accepts(row, view) {
  switch (view) {
    case 'top': return Number(row.place) <= 10;
    case 'big': return Number(row.field) >= 100;
    case 'soon': return row.soon === '1';
    default: return true;
  }
}

function compare(a, b, mode) {
  const rank = () => a.place - b.place || b.field - a.field;
  switch (mode) {
    case 'field': return b.field - a.field || rank();
    case 'ratio': return a.place * b.field - b.place * a.field || rank();
    case 'deadline': return (a.deadline || 'z').localeCompare(b.deadline || 'z') || rank();
    default: return rank();
  }
}

function mount() {
  const options = document.querySelector('.options');
  const sort = document.querySelector('#sort');
  const table = document.querySelector('tbody');
  const count = document.querySelector('#count');
  const empty = document.querySelector('#empty');
  const rows = Array.from(table.rows);
  const filters = options.querySelectorAll('button');
  let view = 'all';
  function render() {
    let total = 0;
    for (const row of rows.slice().sort((a, b) => compare(a.dataset, b.dataset, sort.value))) {
      row.hidden = !accepts(row.dataset, view);
      if (!row.hidden) total++;
      table.appendChild(row);
    }
    count.textContent = total + ' of ' + rows.length;
    empty.hidden = total > 0;
    for (const b of filters) b.setAttribute('aria-pressed', String(b.dataset.show === view));
  }
  for (const button of filters) {
    button.addEventListener('click', () => {
      view = button.dataset.show;
      render();
    });
  }
  sort.addEventListener('change', render);
  render();
  options.hidden = false;
}

if (typeof module !== 'undefined') module.exports = { accepts, compare };
if (typeof document !== 'undefined') mount();
