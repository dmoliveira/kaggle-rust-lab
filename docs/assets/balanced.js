'use strict';

const losses = [0.382761,0.265483,0.215363,0.186998,0.169119,0.156219,0.146551,0.139208];
const support = [80,22,4];

function checkpoint(epoch) {
  if (!Number.isInteger(epoch) || epoch < 1 || epoch > losses.length) throw new RangeError('Choose a saved epoch.');
  const hits = epoch === 1 ? [80,12,4] : [80,22,0];
  const recall = hits.map((v,i) => v / support[i]);
  const correct = hits.reduce((a,b) => a+b);
  return { hits, correct, recall, accuracy: correct / 106,
    balanced: recall.reduce((a,b) => a+b) / 3, loss: losses[epoch-1] };
}

// One block is [class, observations, correct for A, correct for B].
// Classes and group names are deliberately nonconsecutive in the Rust example.
const cards = [
  [[0,6,6,2],[1,1,0,1]],
  [[0,3,2,0],[1,2,2,1]],
  [[0,3,2,1],[2,1,0,1]],
  [[1,1,0,1],[2,2,1,2]],
];
const groupNames = [7,23,91,105];
const labels = [4,17,91];

function pairedDraw(order) {
  if (!Array.isArray(order) || order.length !== 4 ||
      !order.every(v => Number.isInteger(v) && v >= 0 && v < cards.length)) {
    throw new RangeError('Choose four groups.');
  }
  const totals = [0,0,0], hitsA = [0,0,0], hitsB = [0,0,0];
  for (const g of order) {
    for (const [label,n,a,b] of cards[g]) {
      totals[label] += n;
      hitsA[label] += a;
      hitsB[label] += b;
    }
  }
  const n = totals.reduce((a,b) => a+b);
  const accuracy = hitsB.reduce((delta,x,i) => delta+x-hitsA[i],0) / n;
  const denominator = totals.reduce((a,b) => a*b);
  const result = { n, totals, hitsA, hitsB, accuracy, balanced: null, state: 'missing' };
  if (!denominator) return result;
  // At most 28 records, so these integer products also classify ties exactly.
  const points = hitsB.reduce((net,v,i) => net+(v-hitsA[i])*(denominator/totals[i]),0);
  result.balanced = points / (3 * denominator);
  result.state = points > 0 ? 'win' : points < 0 ? 'loss' : 'tie';
  return result;
}

function decodeDraw(code) {
  if (!Number.isInteger(code) || code < 0 || code > 255) throw new RangeError('Choose a draw from 0 to 255.');
  return [6,4,2,0].map(s => (code >> s) & 3);
}

if (typeof module !== 'undefined') module.exports = { checkpoint, pairedDraw, decodeDraw };

if (typeof document !== 'undefined') {
  const byId = id => document.getElementById(id);
  const pct = value => (100*value).toFixed(1)+'%';
  const change = value => value === null ? 'Undefined' :
    (value>0 ? '+' : value<0 ? '−' : '')+(Math.abs(value)*100).toFixed(2)+' pts';
  const set = (id, value) => { byId(id).textContent = value; };
  function train(epoch) {
    const s = checkpoint(epoch);
    byId('epoch').value = String(epoch);
    set('step', epoch+' of 8');
    set('total', s.correct+' / 106');
    set('accuracy', pct(s.accuracy));
    set('balanced', pct(s.balanced));
    set('logloss', s.loss.toFixed(6));
    for (let i=0;i<3;i++) {
      set('hit'+i, s.hits[i]+' / '+support[i]);
      set('ratio'+i, pct(s.recall[i]));
      byId('ink'+i).style.width = (s.recall[i]*100)+'%';
    }
    set('detail', epoch===1 ? 'All four examples in the smallest class are correct. This checkpoint wins on balanced accuracy.' :
      'The middle class gains ten correct predictions. The smallest class loses all four.'+
      (epoch===8 ? ' This checkpoint wins on log loss.' : ' Further training improves log loss but leaves these counts unchanged.'));
    for (const id of ['earlier','later']) {
      byId(id).setAttribute('aria-pressed',String(epoch===(id==='earlier' ? 1 : 8)));
    }
  }
  byId('epoch').addEventListener('input',e=>train(Number(e.target.value)));
  byId('earlier').addEventListener('click',()=>train(1));
  byId('later').addEventListener('click',()=>train(8));
  train(8);
  byId('check-controls').hidden=false;

  const cells=[], controls=[], examples = {};
  for (let i=0;i<4;i++) {
    const label = document.createElement('label');
    label.append('Pick '+(i+1));
    const select = document.createElement('select');
    groupNames.forEach((value,j) => select.add(new Option('G'+value,String(j))));
    label.append(select);
    controls.push(select);
    byId('picks').append(label);
    select.addEventListener('change', () => show(controls.reduce((v,s)=>4*v+Number(s.value),0)));
  }
  for (let code=0;code<256;code++) {
    const cell = document.createElement('i');
    const key = decodeDraw(code);
    const result = pairedDraw(key);
    cell.className = result.state;
    cell.title = key.map(x=>'G'+groupNames[x]).join(' · ')+' → '+change(result.balanced);
    if (examples[result.state]===undefined) examples[result.state]=code;
    cells.push(cell);
    byId('space').append(cell);
  }
  let selected = 27;
  function show(code) {
    const key = decodeDraw(code), s = pairedDraw(key);
    cells[selected].classList.remove('picked');
    cells[code].classList.add('picked');
    selected = code;
    controls.forEach((item,i)=>{ item.value=String(key[i]); });
    byId('draw').value=String(code);
    set('position',(code+1)+' / 256');
    set('accuracy-gap',change(s.accuracy));
    set('balanced-gap',change(s.balanced));
    for (let i=0;i<3;i++) {
      set('a'+i, s.totals[i] ? s.hitsA[i]+' / '+s.totals[i] : '—');
      set('b'+i, s.totals[i] ? s.hitsB[i]+' / '+s.totals[i] : '—');
    }
    const missing = labels.filter((_,i)=>!s.totals[i]);
    set('compare',s.n+' records. '+(missing.length ?
      'No examples of class '+missing.join(' or ')+'. Its recall is undefined. Exclude this draw from the fixed three-class comparison.' :
      s.state==='tie' ? 'The two models tie on balanced accuracy.' :
      'Model '+(s.state==='win'?'B':'A')+' wins on balanced accuracy.'));
  }
  byId('draw').addEventListener('input',e=>show(Number(e.target.value)));
  byId('space').addEventListener('click',e=>{
    const index=cells.indexOf(e.target);
    if (index>=0) show(index);
  });
  for (const key of ['tie','loss','missing']) byId(key).addEventListener('click',()=>show(examples[key]));
  byId('restore').addEventListener('click',()=>show(27));
  show(27);
  byId('draw-controls').hidden=false;
}
