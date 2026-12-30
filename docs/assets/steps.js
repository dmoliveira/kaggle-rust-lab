"use strict";

// A one-column example at zero logits, using summed loss and unit weights.
function geometry(count) {
  if (!Number.isInteger(count) || count < 1 || count > 999) {
    throw new RangeError("Choose a whole number of rows from 1 to 999.");
  }
  const n = 1000;
  const penalty = 24;
  const p = count / n;
  const a = count / 4 + penalty;
  const b = count / 4;
  const c = n / 4;
  const scale = Math.sqrt((c + penalty) / (count * (1 - p) / 4 + penalty));

  // Each ellipse has the same long radius, so only the shape is comparable.
  function contour(xx, xy, yy) {
    const high = (xx + yy + Math.hypot(xx - yy, 2 * xy)) / 2;
    const low = (xx * yy - xy * xy) / high;
    const ratio = high / low;
    // Vertical screen coordinates increase downwards.
    const rotation = -90 * Math.atan2(2 * xy, xx - yy) / Math.PI;
    return { ratio, rotation, short: 82 / Math.sqrt(ratio) };
  }
  return {
    count, p, scale,
    raw: contour(a, b, c),
    // The transformed curvature is diagonal for this illustrative single input.
    centered: contour(c + penalty, 0, c),
  };
}

function mountGeometry(doc) {
  const input = doc.getElementById("frequency");
  const presets = doc.querySelectorAll("[data-frequency]");
  function show(key, shape) {
    const oval = doc.getElementById(key + "-contours");
    oval.setAttribute("transform", "translate(120 104) rotate(" + shape.rotation + ")");
    for (const ring of oval.querySelectorAll("ellipse")) {
      ring.setAttribute("rx", shape.short * Number(ring.dataset.radius));
    }
    doc.getElementById(key + "-ratio").textContent = shape.ratio.toFixed(2) + "×";
  }
  function render() {
    const view = geometry(input.valueAsNumber);
    show("raw", view.raw);
    show("centered", view.centered);
    const pct = (view.p * 100).toFixed(1) + "%";
    doc.getElementById("readout").textContent = view.count + " / 1,000";
    input.setAttribute("aria-valuetext", view.count + " of 1,000 rows, " + pct);
    doc.getElementById("scale-factor").textContent = view.scale.toFixed(3);
    doc.getElementById("description").textContent = view.count +
      " rows share the category. The ratio of steepest to flattest curvature changes from " +
      view.raw.ratio.toFixed(2) + " to " + view.centered.ratio.toFixed(2) + ".";
    for (const preset of presets) {
      preset.setAttribute("aria-pressed", String(Number(preset.dataset.frequency) === view.count));
    }
  }
  input.addEventListener("input", render);
  input.disabled = false;
  for (const preset of presets) {
    preset.addEventListener("click", () => {
      input.value = preset.dataset.frequency;
      render();
    });
    preset.disabled = false;
  }
  render();
}

if (typeof document !== "undefined") mountGeometry(document);
if (typeof module !== "undefined") module.exports = { geometry, mountGeometry };
