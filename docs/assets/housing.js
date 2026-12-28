// Disjoint sets of sales contribute squared errors, each sale with equal weight.
(() => {
  'use strict';
  const field = document.getElementById('sale-years');
  const out = document.getElementById('sale-result');
  if (!field || !out) return;
  function showYears() {
    const rows = [...field.querySelectorAll('input:checked')].map(el => el.dataset);
    const n = rows.reduce((s,r) => s + Number(r.homes), 0);
    if (!n) {
      out.textContent = 'Select a year to compare the two forecasts.';
      return;
    }
    const rmsle = key => Math.sqrt(rows.reduce((s,r) => s + Number(r.homes) * Number(r[key]) ** 2, 0) / n);
    const a = rmsle('before');
    const b = rmsle('after');
    const change = a === b ? 'Unchanged' : (a > b ? 'Lower by ' : 'Higher by ') + Math.abs(a-b).toFixed(6);
    out.textContent = n + ' sales · ' + a.toFixed(6) + ' → ' + b.toFixed(6) + ' RMSLE · ' + change;
  }
  field.addEventListener('change', showYears);
  showYears();
})();
