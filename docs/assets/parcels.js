"use strict";

// Eight synthetic deliveries. Model columns are probabilities of being late.
const parcels = [
  [20, 0, .09, .12, .44], [9, 1, .92, .86, .60],
  [20, 1, .82, .79, .54], [31, 0, .21, .20, .48],
  [9, 0, .54, .52, .15], [9, 1, .47, .45, .97],
  [4, 1, .90, .87, .62], [31, 0, .12, .11, .40],
];
const mix = [10, 7, 3];
const indices = parcels.map((_, i) => i);
const actual = i => parcels[i][1];
const groups = [...new Set(parcels.map(row => row[0]))].sort((a,b) => a-b);
const names = ["A", "B", "C"];

function probabilities(skip = -1) {
  if (![-1,0,1,2].includes(skip)) throw new RangeError("Unknown member");
  const keep = [0,1,2].filter(k => k !== skip);
  const total = keep.reduce((sum,k) => sum + mix[k], 0);
  return parcels.map(row => keep.reduce((s,k) => s + row[k+2]*mix[k], 0)/total);
}

function score(p, rows = indices) {
  if (!rows.length) throw new RangeError("No rows");
  const positive = rows.filter(actual);
  const negative = rows.filter(i => !actual(i));
  let hit = 0;
  for (const i of positive) {
    for (const j of negative) hit += p[i] === p[j] ? .5 : +(p[i] > p[j]);
  }
  const count = positive.length * negative.length;
  const brier = rows.reduce((s,i) => s + (actual(i)-p[i])**2, 0) / rows.length;
  const loss = rows.reduce((s,i) => s - Math.log(actual(i) ? p[i] : 1-p[i]), 0) / rows.length;
  return { hit, count, auc: count ? hit/count : null, brier, loss };
}

function expand(ids) {
  if (ids.some(id => !groups.includes(id))) throw new RangeError("Unknown route");
  return ids.flatMap(id => indices.filter(i => parcels[i][0] === id));
}

// Every ordered draw of four routes with replacement has the same probability.
function enumerate(skip) {
  const p = probabilities(skip), q = probabilities();
  const stats = {};
  for (const k of ["auc", "brier", "loss"]) stats[k] = { win:0, tie:0, lose:0, missing:0 };
  let both = 0;
  for (const a of groups) for (const b of groups) for (const c of groups) for (const d of groups) {
    const rows = expand([a,b,c,d]);
    const left = score(p,rows), right = score(q,rows);
    for (const key of Object.keys(stats)) {
      const diff = key === "auc" ? right[key]-left[key] : left[key]-right[key];
      const result = left[key] == null ? "missing" : Math.abs(diff)<1e-13 ? "tie" : diff>0 ? "win" : "lose";
      stats[key][result]++;
    }
    if (left.brier > right.brier && left.loss > right.loss) both++;
  }
  return {stats, both};
}

function compare(skip) {
  const before = probabilities(skip), after = probabilities();
  return {skip, before, after, left:score(before), right:score(after), ...enumerate(skip)};
}

if (typeof module !== "undefined") module.exports = {parcels, mix, probabilities, score, expand, compare, groups};
if (typeof document !== "undefined") {
  const el = id => document.getElementById(id);
  const put = (id,text) => { el(id).textContent = text; };
  const controls = [...document.querySelectorAll("[data-skip]")];
  let current, selected = 5;
  const short = p => (Math.round(1000 * p + 1e-10) / 10).toFixed(1) + "%";
  const fmt = x => x.toFixed(4);
  const metric = {auc:"ROC AUC", brier:"Brier score", loss:"Log loss"};

  function inspect(i) {
    selected = i;
    const {before, after} = current;
    const observed = p => actual(i) ? p[i] : 1-p[i];
    const p = observed(before), q = observed(after);
    for (const b of document.querySelectorAll("[data-parcel]")) b.setAttribute("aria-pressed", String(+b.dataset.parcel===i));
    put("explain", "Parcel "+(i+1)+" arrived "+(actual(i) ? "late" : "on time")+
      ". The probability assigned to that outcome went from "+short(p)+" to "+short(q)+
      ". Its log loss "+(q>p?"fell":q<p?"rose":"stayed level")+
      " from "+fmt(-Math.log(p))+" to "+fmt(-Math.log(q))+".");
  }

  function redraw(skip) {
    current = compare(skip);
    const {before, after, left, right, stats, both} = current;
    const retained = names.filter((_,i)=>i!==skip);
    const w = mix.filter((_,i)=>i!==skip);
    for (const b of controls) b.setAttribute("aria-pressed",String(skip===+b.dataset.skip));
    put("base", retained.join(" + "));
    put("ratio", "The two remaining weights are "+w[0]+"/"+(w[0]+w[1])+" and "+w[1]+"/"+(w[0]+w[1])+".");
    for (const key of Object.keys(metric)) {
      put("base-"+key, fmt(left[key]));
      const gain = key==="auc" ? right[key]-left[key] : left[key]-right[key];
      const state = gain===0 ? "even" : gain>0 ? "better" : "worse";
      el("sign-"+key).className = state;
      put("sign-"+key, state==="even" ? "No change" : (gain>0?"Better":"Worse")+" by "+fmt(Math.abs(gain)));
      const s = stats[key];
      put("wins-"+key,s.win+" / "+(256-s.missing));
      el("strip-"+key).style.width = (100*s.win/(256-s.missing))+"%";
      put("counts-"+key,s.lose+" worse · "+s.tie+" tied");
    }
    for (const i of indices) {
      const b = el("parcel-"+i);
      b.setAttribute("aria-label", "Parcel "+(i+1)+", "+(actual(i)?"late":"on time")+
        ". Predicted late "+short(before[i])+" then "+short(after[i]));
      b.querySelector(".start").textContent=short(before[i]);
      b.style.setProperty("--from",short(before[i]));
      b.style.setProperty("--to",short(after[i]));
    }
    put("joint",both+" of 256");
    put("story", [
      "Adding A leaves the order intact and lowers both losses. A model can improve the probabilities without changing a single pair.",
      "Adding B leaves every pair in order but makes both probability scores worse. The leaner blend wins on both losses.",
      "Adding C fixes the last pair. It lowers the Brier score but raises log loss. Inspect parcels 5 and 6, then try parcel 1.",
    ][skip]);
    inspect(selected);
  }

  for (const b of controls) {
    b.onclick = () => redraw(+b.dataset.skip);
    b.disabled = false;
  }
  for (const b of document.querySelectorAll("[data-parcel]")) {
    b.onclick = () => inspect(+b.dataset.parcel);
    b.disabled = false;
  }
  redraw(2);
}
