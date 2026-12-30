'use strict';

// Recorder 01 contributes 9/10 of its variance on channel 1.
// Recorder 02 contributes 1/10. Each extra records one take once.
function mix(extra, repeats) {
  if (!Number.isInteger(extra) || extra < 0 || extra > 8 ||
      !Number.isInteger(repeats) || repeats < 1 || repeats > 9) {
    throw new RangeError('Use 0–8 extra recorders and 1–9 repeats.');
  }
  const perTake = repeats + 1 + extra;
  const recorders = extra + 2;
  const weighted = (9 * (repeats + extra) + 1) / (10 * perTake);
  const equal = (9 * (1 + extra) + 1) / (10 * recorders);
  return {
    extra, repeats, perTake, recorders, total: 2 + 2 * extra,
    weighted, equal, paired: 0.5, overlap: 2 / recorders
  };
}

function explanation({extra, repeats}) {
  if (!extra && repeats === 1) return 'Both takes use the same two recorders once each. All three comparisons agree.';
  if (!extra) return 'The recorders match, but the clip counts differ. Giving each recorder one vote per take restores the tie.';
  if (repeats === 1) return 'Each recorder contributes once. Equal weighting leaves the difference intact because the sets of recorders differ.';
  return 'Equal weighting removes the effect of extra clips. Only the comparison on shared recorders also removes the change in equipment.';
}

if (typeof module !== 'undefined') module.exports = {mix, explanation};

if (typeof document !== 'undefined') {
  const get = id => document.getElementById(id);
  const extra = get('extra');
  const repeats = get('repeats');
  const presets = [...document.querySelectorAll('[data-mix]')];
  const format = n => n.toFixed(3);
  const show = (id, value) => { get(id).textContent = String(value); };

  function render() {
    const m = mix(extra.valueAsNumber, repeats.valueAsNumber);
    show('extra-n', m.extra);
    show('repeat-n', m.repeats);
    show('all-n', m.total);
    show('per-n', m.perTake);
    show('rec-n', m.recorders);
    show('overlap', Math.round(m.overlap * 100) + '%');
    show('a-recorder', 'A × ' + m.repeats + '   B × 1');
    show('b-recorder', 'A × 1   B × ' + m.repeats);
    show('extra-a', m.extra + ' only in A');
    show('extra-b', m.extra + ' only in B');
    for (const el of document.querySelectorAll('[data-slot]')) {
      el.classList.toggle('present', Number(el.dataset.slot) <= m.extra);
    }
    for (const key of ['weighted', 'equal', 'paired']) {
      show(key + '-share', format(m[key]));
      get(key + '-bar').style.setProperty('--position', (100 * m[key]) + '%');
    }
    show('part-a', (9 * (m.extra + 1) + 1) + ' / ' + 10 * m.recorders);
    show('part-b', (m.extra + 1 + 9) + ' / ' + 10 * m.recorders);
    show('equal-answer', format(m.equal));
    show('finding', explanation(m));
    show('spoken', 'Take A share. Per clip ' + format(m.weighted) +
         ', per recorder ' + format(m.equal) + ', shared only 0.500.');
    for (const btn of presets) {
      btn.setAttribute('aria-pressed', String(btn.dataset.mix === [m.extra, m.repeats].join(',')));
    }
  }
  for (const e of [extra, repeats]) e.addEventListener('input', render);
  for (const button of presets) {
    button.addEventListener('click', () => {
      [extra.value, repeats.value] = button.dataset.mix.split(',');
      render();
    });
  }
  render();
  get('take-controls').hidden = false;
}
