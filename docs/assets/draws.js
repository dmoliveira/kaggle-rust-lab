'use strict';

// Repeating a service brings along every stop, including duplicate rows.
const routes = Array.from({length: 27}, (_, index) =>
  [Math.floor(index / 9), Math.floor(index / 3) % 3, index % 3].map(i => 'ABC'[i]).join('')
);

function fraction(numerator, denominator) {
  if (!denominator) return null;
  let a = numerator, b = denominator;
  while (b) [a, b] = [b, a % b];
  return {num: numerator / a, den: denominator / a};
}

function score(route, late = 102, error = 1) {
  if (typeof route !== 'string' || route.length !== 3 || /[^ABC]/.test(route) ||
      !Number.isInteger(late) || late < 10 || late > 150 ||
      !Number.isInteger(error) || error < 0 || error > 3) {
    throw new RangeError('Choose three services, a delay of 10–150 and an error of 0–3.');
  }
  const timetable = {A: [0, 2], B: [10], C: [late]};
  const stops = Array.from(route).flatMap(ticket => timetable[ticket]);
  const n = stops.length;
  const total = stops.reduce((s, v) => s + v, 0);
  const squares = stops.reduce((s, v) => s + v * v, 0);
  // n times the within-draw sum of squares. All intermediates are small integers here.
  const spread = n * squares - total * total;
  return {route, stops, total, spread, gain: fraction((n * error) ** 2, spread)};
}

function exact(gain) {
  return gain === null ? 'Undefined' : gain.den === 1 ? String(gain.num) : gain.num + '/' + gain.den;
}

function decimal(gain) {
  if (!gain) return 'Undefined';
  return (gain.num / gain.den).toFixed(6).replace(/\.?0+$/, '') || '0';
}

function distribution(late = 102, error = 1) {
  const sets = new Map();
  for (const route of routes) {
    const {gain} = score(route, late, error);
    const key = exact(gain);
    if (!sets.has(key)) sets.set(key, {gain, orders: [], mixes: []});
    const group = sets.get(key);
    const label = [...route].sort().join('');
    if (!group.mixes.includes(label)) group.mixes.push(label);
    group.orders.push(route);
  }
  const groups = Array.from(sets.values()).sort((a, b) => {
    if (!a.gain || !b.gain) return Number(!a.gain) - Number(!b.gain);
    return a.gain.num * b.gain.den - b.gain.num * a.gain.den;
  });
  const values = groups.filter(g => g.gain).flatMap(g => g.orders.map(() => g.gain));
  const middle = values.length >> 1;
  // Inverse empirical CDF at 0.5. Here the valid count is always odd.
  return {groups, defined: values.length, omitted: 27 - values.length, median: values[middle]};
}

if (typeof module !== 'undefined') module.exports = {routes, score, distribution, exact, decimal};

if (typeof document !== 'undefined') {
  const byId = id => document.getElementById(id);
  const write = (id, text) => { byId(id).textContent = text; };
  const picks = [...document.querySelectorAll('.tickets select')];
  const presets = [...document.querySelectorAll('[data-route]')];
  const delay = byId('delay');
  const offset = byId('offset');

  function render() {
    const late = Number(delay.value), error = Number(offset.value);
    const route = picks.map(p => p.value).join('');
    const row = score(route, late, error);
    const dist = distribution(late, error);
    const selected = dist.groups.find(g => g.orders.includes(route));
    const n = row.stops.length;
    write('time-c', late);
    write('minutes', late + ' min');
    write('bias', error + ' min');
    write('chosen', route);
    write('stop-count', n + ' stops');
    write('stops', row.stops.join(' · ') + ' min');
    write('unit-gain', error + ' min');
    write('mse-gain', error ** 2 + ' min²');
    write('gain', decimal(row.gain));
    write('divide', row.gain
      ? n * error ** 2 + ' ÷ ' + exact(fraction(row.spread, n)).replace(/(.+\/.+)/, '($1)') + ' = ' + exact(row.gain)
      : 'All stops have the same delay. The denominator is zero.');
    write('varied', dist.groups.length - 1);
    write('count-label', dist.groups.length === 2 ? 'distinct gain' : 'distinct gains');
    write('defined', dist.defined);
    write('omitted', dist.omitted);
    write('median', exact(dist.median));
    write('location', dist.defined === 25 ? '13th of 25' : '10th of 19');
    write('route-note', row.gain === null
      ? 'A constant target makes R² undefined, even with perfect forecasts.'
      : error === 0
        ? 'Both forecasts are exact. Every draw with a spread in delays now has zero gain.'
        : route === 'AAA'
          ? 'Service A has two different delays. Repeating A keeps both of them.'
          : 'The current gain occurs in ' + selected.orders.length + ' of the 27 equally likely draws.');
    const body = byId('groups');
    body.replaceChildren();
    for (const group of dist.groups) {
      const tr = document.createElement('tr');
      if (group === selected) tr.className = 'selected';
      if (!group.gain) tr.classList.add('constant');
      const name = document.createElement('th');
      name.scope = 'row';
      name.textContent = group.mixes.join(' · ');
      if (group === selected) {
        const flag = document.createElement('small');
        flag.textContent = 'Selected';
        name.append(flag);
      }
      const frequency = document.createElement('td');
      const count = document.createElement('strong');
      count.textContent = group.orders.length;
      const dots = document.createElement('span');
      dots.className = 'dots';
      dots.setAttribute('aria-hidden', 'true');
      for (const key of group.orders) {
        const dot = document.createElement('i');
        if (route === key) dot.className = 'current';
        dots.append(dot);
      }
      frequency.append(count, dots);
      const result = document.createElement('td');
      result.textContent = exact(group.gain);
      if (group.gain && group.gain.den !== 1) {
        const rounded = document.createElement('small');
        rounded.textContent = '≈ ' + decimal(group.gain);
        result.append(rounded);
      }
      tr.append(name, frequency, result);
      body.append(tr);
    }
    for (const element of presets) element.setAttribute('aria-pressed', String(element.dataset.route === route));
    write('spoken', route + ', ' + n + ' stops. Error reduction ' + error + (error === 1 ? ' minute.' : ' minutes.') + ' R squared gain ' +
      decimal(row.gain) + '. ' + dist.omitted + ' of 27 draws undefined.');
  }

  function choose(route) {
    picks.forEach((p, i) => { p.value = route[i]; });
    render();
  }
  delay.addEventListener('input', render);
  offset.addEventListener('input', render);
  for (const pick of picks) pick.addEventListener('change', render);
  for (const btn of presets) btn.addEventListener('click', () => choose(btn.dataset.route));
  byId('reset').addEventListener('click', () => {
    delay.value = 102;
    offset.value = 1;
    choose('ABC');
  });
  render();
  byId('controls').hidden = false;
}
