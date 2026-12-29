"use strict";

function countKits(westUnits = 3) {
  if (!Number.isInteger(westUnits) || westUnits < 0 || westUnits > 9) {
    throw new RangeError("West A must be a whole number from 0 to 9");
  }

  const visits = [
    ["North", [["A", 2], ["A", 1]]],
    ["East", []],
    ["South", [["B", 1]]],
    ["West", [["A", westUnits], ["C", 0]]],
  ];
  const lookup = { A: 0, B: 0, C: 0, D: 0 };
  const lines = [];
  const offsets = [0];
  for (const [kit, parts] of visits) {
    for (const [part, units] of parts) {
      lookup[part] += units;
      lines.push({ kit, part, units });
    }
    offsets.push(lines.length);
  }

  const summaries = visits.map(([kit, parts], index) => {
    const own = { A: 0, B: 0, C: 0, D: 0 };
    for (const [part, units] of parts) own[part] += units;

    const features = lines.slice(offsets[index], offsets[index + 1]).map(line => {
      const { part, units } = line;
      line.otherKits = lookup[part] - own[part];
      line.otherLines = lookup[part] - units;
      return line.otherKits;
    });
    const count = features.length;
    const sum = features.reduce((total, value) => total + value, 0);
    return {
      kit,
      count,
      min: count ? Math.min(...features) : 0,
      mean: count ? sum / count : 0,
      max: count ? Math.max(...features) : 0,
    };
  });
  return { lines, offsets, summaries, lookup };
}

if (typeof module !== "undefined") module.exports = { countKits };

if (typeof document !== "undefined") {
  const byId = id => document.getElementById(id);
  const slider = byId("west-units");
  const reset = byId("reset");
  const rows = byId("lines").rows;
  const kits = byId("kit-results").rows;

  function paint(units) {
    const { lines, summaries, lookup } = countKits(units);
    const part = units === 1 ? " adapter" : " adapters";
    slider.value = String(units);
    slider.setAttribute("aria-valuetext", units + part);
    byId("amount").textContent = units;
    lines.forEach((line, i) => {
      rows[i].cells[2].textContent = line.units;
      rows[i].cells[3].textContent = line.otherKits;
      rows[i].cells[4].textContent = line.otherLines;
    });
    summaries.forEach((kit, i) => {
      kits[i].cells[2].textContent = kit.min;
      kits[i].cells[3].textContent = kit.mean;
      kits[i].cells[4].textContent = kit.max;
    });
    byId("lookup-a").textContent = lookup.A;

    // Each adapter occupies one 18-unit slot in the chart.
    const width = 18 * lines[0].otherKits;
    for (const bar of document.querySelectorAll(".outside")) bar.setAttribute("width", width);
    for (const bar of document.querySelectorAll(".extra")) bar.setAttribute("x", width);
    byId("north-first").textContent = lines[0].otherLines;
    byId("north-second").textContent = lines[1].otherLines;
    for (const label of document.querySelectorAll(".north-count")) label.textContent = units;

    byId("message").textContent =
      "Both North lines see " + lines[0].otherKits + part + " in other kits. " +
      "Hiding one line gives " + lines[0].otherLines + " and " + lines[1].otherLines + ". " +
      "West still sees " + lines[3].otherKits + " adapters, all from North.";
  }

  slider.disabled = false;
  reset.disabled = false;
  slider.addEventListener("input", () => paint(slider.valueAsNumber));
  reset.addEventListener("click", () => paint(3));
  paint(slider.valueAsNumber);
}
