// An invented dispatch desk. A model's name is the depot it never saw.
(function (root) {
  "use strict";
  const depots = Object.freeze(["East", "North", "West"]);
  const jobs = Object.freeze(["East", "New", "North", "East"]);

  function forecast(index, addition = 0) {
    if (!Number.isInteger(index) || index < 0 || index >= jobs.length)
      throw new RangeError("Choose one of the four readings");
    if (!Number.isInteger(addition) || addition < 0 || addition > 18)
      throw new RangeError("Choose a whole number from 0 to 18");
    const depot = jobs[index];
    const models = depots.map((omitted, i) => {
      const use = depot === "New" || depot === omitted;
      const delay = depot === "New" ? [6, 9, 12][i] : use ? 12 + index : 3 + index + addition;
      return { omitted, delay, use };
    });
    const votes = models.filter(m => m.use);
    const average = list => list.reduce((s, m) => s + m.delay, 0) / list.length;
    return { depot, models, count: votes.length, all: average(models), eligible: average(votes) };
  }

  if (typeof module !== "undefined" && module.exports) module.exports = { forecast };
  if (!root) return;
  const find = id => root.getElementById(id);
  const job = find("reading");
  const input = find("shift");
  const reset = find("default");
  const fmt = n => String(Number(n.toFixed(2)));
  const show = (id, value) => { find(id).textContent = value; };
  function bar(id, value) {
    show(id, fmt(value) + " min");
    find(id + "-bar").style.width = (100 * value / 24) + "%";
  }
  function render() {
    const addition = Number(input.value);
    const r = forecast(Number(job.value), addition);
    r.models.forEach((m, i) => {
      show("value-" + i, m.delay + " min");
      show("decision-" + i, m.use ? "Use" : "Skip");
      find("voter-" + i).dataset.use = String(m.use);
    });
    const novel = r.depot === "New";
    show("details", novel ? "All three models are unfamiliar with the new depot. Changing the slider leaves all three forecasts alone."
      : "Only model " + (depots.indexOf(r.depot) + 1) + " left " + r.depot + " out. The slider changes the other two forecasts.");
    show("added", "+" + addition + " min");
    input.setAttribute("aria-valuetext", addition + (addition === 1 ? " minute" : " minutes"));
    show("votes", r.count === 1 ? "1 of 3 votes" : "3 of 3 votes");
    show("sum", "(" + r.models.map(m => m.delay).join(" + ") + ") ÷ 3");
    bar("mean", r.all);
    bar("eligible", r.eligible);
    show("announce", r.depot + " depot. All models give " + fmt(r.all) + " minutes. " +
      r.count + (novel ? " eligible models give " : " eligible model gives ") + fmt(r.eligible) + " minutes.");
  }
  job.addEventListener("change", render);
  input.addEventListener("input", render);
  reset.addEventListener("click", () => {
    job.value = "0";
    input.value = "0";
    render();
  });
  render();
  for (const control of [job, input, reset]) control.disabled = false;
})(typeof document === "undefined" ? null : document);
