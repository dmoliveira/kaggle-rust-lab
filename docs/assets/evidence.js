"use strict";

// Compare five matched folds within a study. Never pool changes across units.
function foldView(changes, limit) {
  if (!Array.isArray(changes) || changes.length !== 5 ||
      !Number.isFinite(limit) || limit <= 0 ||
      !Array.from(changes).every(x => Number.isFinite(x) && Math.abs(x) <= limit)) {
    throw new RangeError("Expected five finite changes within this scale");
  }
  const ordered = [...changes].sort((a, b) => a - b);
  const wins = ordered.filter(v => v > 0).length;
  const median = ordered[2];
  // This is the equal-fold mean after dropping the largest gain, not a refit.
  const remaining = ordered.slice(0, 4).reduce((sum, n) => sum + n / 4, 0);
  const bars = changes.map(v => ({
    width: Math.abs(v) / limit * 50,
    side: v < 0 ? "loss" : v > 0 ? "gain" : "level",
  }));
  return { wins, median, remaining, bars };
}

if (typeof module !== "undefined") module.exports = { foldView };

if (typeof document !== "undefined") {
  const panel = document.querySelector("#fold-contrast");
  if (panel) {
    const selects = panel.querySelector("select");
    const table = panel.querySelector("tbody");
    const views = Array.from(table.rows, row => ({
      label: row.cells[0].textContent,
      unit: row.dataset.unit,
      limit: Number(row.dataset.limit),
      changes: Array.from(row.cells).slice(1).map(c => Number(c.textContent)),
    }));
    const render = () => {
      const { label, changes, limit, unit } = views[selects.selectedIndex];
      const { wins, median, remaining, bars } = foldView(changes, limit);
      const signed = x => (x < 0 ? "−" : x > 0 ? "+" : "") + Math.abs(x).toFixed(unit === "MSE" ? 4 : 5);
      const put = (key, text) => { panel.querySelector("[data-value=" + key + "]").textContent = text; };
      put("wins", wins + " of 5");
      put("median", signed(median));
      put("other", signed(remaining));
      put("unit", unit + " reduction per fold");
      put("lo", "−" + limit);
      put("hi", "+" + limit);
      panel.querySelectorAll(".fold-lane").forEach((row, i) => {
        const mark = row.querySelector("i");
        mark.style.width = bars[i].width + "%";
        row.dataset.side = bars[i].side;
        row.querySelector("b").textContent = signed(changes[i]);
      });
      put("report", label + ". Error fell on " + wins + " of five folds. Median " +
        unit + " reduction " + signed(median) + ". Mean without the best fold " + signed(remaining) + ".");
    };
    views.forEach((v, i) => selects.add(new Option(v.label, String(i))));
    selects.selectedIndex = 0;
    selects.addEventListener("change", render);
    render();
    panel.querySelector(".fold-control").hidden = false;
    panel.querySelector(".fold-board").hidden = false;
  }
}
