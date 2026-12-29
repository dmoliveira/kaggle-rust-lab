"use strict";

// Each list is one scan. A ticket can involve different people at each scan.
function logbook(copies) {
  if (!Number.isInteger(copies) || copies < 1 || copies > 9) throw RangeError("Select 1 to 9 scans");
  return [
    { id: 11, kind: "A", time: 10, scans: [[1, 2], ...Array.from({ length: copies - 1 }, () => [2])] },
    { id: 12, kind: "A", scans: [[5, 6], [6]] },
    { id: 13, kind: "A", scans: [[2, 5], [2]] },
    { id: 14, kind: "C", scans: [[1], [6]] },
    { id: 15, kind: "A", time: 70, scans: [[3]] },
    { id: 16, kind: "C", scans: [[5]] },
    { id: 17, kind: "B", time: 100, scans: [[4]] },
  ];
}

function route(scans, held) {
  if (!scans.length || scans.some(a => !a.length)) throw RangeError("Missing technician");
  const sides = new Set(scans.flat().map(id => held.has(id)));
  if (sides.size === 2) return "Exclude";
  return sides.has(true) ? "Test" : "Train";
}

function estimate(tickets, category, alpha, equal) {
  // First choose the unit of observation. Use the same unit for both averages.
  const rows = tickets.flatMap(t => t.scans.map(() => ({
    value: t.time, weight: equal ? 1 / t.scans.length : 1, category: t.kind,
  })));
  const mass = a => a.reduce((s, r) => s + r.weight, 0);
  const sum = a => a.reduce((s, r) => s + r.weight * r.value, 0);
  if (!rows.length || !rows.every(r => Number.isFinite(r.value))) throw RangeError("Check training rows");
  const prior = sum(rows) / mass(rows);
  const local = rows.filter(r => r.category === category);
  const mean = mass(local) ? (sum(local) + alpha * prior) / (mass(local) + alpha) : prior;
  return { prior, mean, total: mass(rows), count: mass(local), sum: sum(local) };
}

function inspect(copies, move, alpha) {
  if (!Number.isInteger(alpha) || alpha < 0 || alpha > 4) throw RangeError("Select 0 to 4");
  const held = new Set(move ? [2, 5, 6] : [5, 6]);
  const cases = logbook(copies).map(t => ({ ...t, side: route(t.scans, held) }));
  const keep = cases.filter(t => t.side === "Train");
  const forecasts = equal => ["A", "C"].map(k => estimate(keep, k, alpha, equal));
  return { cases, rows: forecasts(false), tickets: forecasts(true) };
}

if (typeof module !== "undefined") module.exports = { logbook, route, estimate, inspect };

if (typeof document !== "undefined") {
  const find = id => document.getElementById(id);
  const put = (id, value) => { find(id).textContent = value; };
  const fmt = n => Number(n.toFixed(1)).toString();
  const controls = ["copies", "crew", "alpha", "reset"].map(find);
  function plot() {
    const copies = Number(find("copies").value);
    const move = find("crew").checked;
    const alpha = Number(find("alpha").value);
    const { cases, rows, tickets } = inspect(copies, move, alpha);
    put("scans", copies);
    put("mass", alpha);
    put("visits", copies === 1 ? "1 + 2" : "1 + 2, then 2 × " + (copies - 1));
    for (const { id, side } of cases) {
      put("role" + id, side);
      find("role" + id).dataset.side = side;
    }
    put("count", ["Train", "Test", "Exclude"].map(side =>
      side + " " + cases.filter(t => t.side === side).length).join(" · "));
    put("reason", move
      ? "Ticket 11 now crosses the boundary, so all its scans leave training. Everyone on ticket 13 is now held out. Ticket 14 still crosses the boundary."
      : "Ticket 13 mixes technicians in one scan. Ticket 14 mixes them across visits. Exclude both tickets in full, including the scans that look safe alone.");
    for (const [key, group] of [["r", rows], ["t", tickets]]) {
      for (let i = 0; i < 2; i++) {
        const id = key + i;
        put(id, fmt(group[i].mean));
        find(id + "bar").style.width = fmt(group[i].mean) + "%";
      }
      const m = group[0];
      put(key + "prior", fmt(m.prior));
      put(key + "equation", "(" + fmt(m.sum) + " + " + alpha + " × " + fmt(m.prior) +
        ") ÷ (" + fmt(m.count) + " + " + alpha + ")");
    }
    const diff = tickets[0].mean - rows[0].mean;
    const explain = move ? "Ticket 11 is excluded. Moving the scan slider cannot change either estimate."
      : copies === 1 ? "Each training ticket has a single scan. Both methods give identical estimates."
      : "Counting scans gives ticket 11 extra influence. The estimate for A falls by " + fmt(diff) + " minutes.";
    put("effect", explain);
    put("reader", "A estimates in minutes. Per scan " + fmt(rows[0].mean) +
      ", per ticket " + fmt(tickets[0].mean) + ". " + find("count").textContent + ". " + explain);
  }
  controls.forEach(control => { control.disabled = false; });
  controls.slice(0, 3).forEach(control => control.addEventListener("input", plot));
  find("reset").onclick = () => {
    find("crew").checked = false;
    find("copies").value = 3;
    find("alpha").value = 2;
    plot();
  };
  plot();
}
