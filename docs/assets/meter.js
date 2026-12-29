"use strict";

// The station can be offline even when the main forecast exists.
const readings = [
  ["A", 10, 14, 11, 1],
  ["B", 7, 9, 8.5, 2],
  ["A", 16, 12, 15, 3],
  ["B", 10, 12, 11.5, 2],
  ["A", 7, null, 8, 2],
  ["B", 5, 5, 6, 1],
  ["B", 0, 1000, 1000, 0],
];

function errors(a, b = a) {
  for (const t of [a, b]) {
    if (!Number.isInteger(t) || t < 0 || t > 100) throw new RangeError("Whole percentages only");
  }
  // Hundredths of a kWh are integers for every control setting and reading here.
  const sums = { A: 0, B: 0 };
  for (const [key, main, station, y, weight] of readings) {
    const t = key === "A" ? a : b;
    const scaled = main * 100 + ((station ?? main) - main) * t;
    sums[key] += weight * (scaled - y * 100) ** 2;
  }
  return { a: sums.A / 10000, b: sums.B / 10000, total: (sums.A + sums.B) / 10000 };
}

function describe(pct) {
  const { total } = errors(pct);
  const lead = "At " + pct + "%, the total is " + total.toFixed(2) + ". ";
  const gap = Math.abs(total - 16).toFixed(2);
  if (total === 16) return lead + "That matches the main forecast.";
  if (total < 16) return lead + "That saves " + gap + " compared with the main forecast.";
  return lead + "That adds " + gap + " compared with the main forecast.";
}

if (typeof module !== "undefined") module.exports = { errors, describe };

if (typeof document !== "undefined") {
  const byId = id => document.getElementById(id);
  const control = byId("fraction");
  const buttons = [...document.querySelectorAll("[data-pick]")];
  function paint(pct) {
    const { a, b, total } = errors(pct);
    control.value = String(pct);
    control.setAttribute("aria-valuetext", pct + "% station");
    byId("amount").textContent = pct + "%";
    byId("batch-a").textContent = a.toFixed(2);
    byId("batch-b").textContent = b.toFixed(2);
    byId("total").textContent = total.toFixed(2);
    byId("selected").setAttribute("cx", String(4 * pct));
    byId("selected").setAttribute("cy", String(200 - 5 * total));
    for (const x of buttons) x.setAttribute("aria-pressed", String(+x.dataset.pick === pct));
    byId("message").textContent = describe(pct);
  }
  for (const x of buttons) {
    x.disabled = false;
    x.addEventListener("click", () => paint(Number(x.dataset.pick)));
  }
  control.disabled = false;
  control.addEventListener("input", () => paint(control.valueAsNumber));
  paint(control.valueAsNumber);
}
