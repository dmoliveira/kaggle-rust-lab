'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const {shiftsAt, compare, error, describe} = require('../docs/assets/shifts.js');

const close = (u, v) => assert.ok(Math.abs(u - v) < 1e-12, u + ' vs ' + v);
function expanded(n) {
  const customers = [];
  const repeat = (i, j, size, a, b) => {
    for (let q = 0; q < size; q++) customers.push({i, j, a, b});
  };
  repeat(0, 0, n, 7, 2);
  repeat(0, 1, 4, 2, 6);
  repeat(1, 0, 4, 2, 6);
  repeat(1, 1, 4, 7, 2);
  repeat(1, 2, 4, 2, 2);
  repeat(2, 1, 4, 2, 2);
  return customers;
}
test('all 203 omissions match direct per-customer error, even with an empty morning', () => {
  let checks = 0;
  for (let n = 0; n <= 16; n++) {
    const rows = expanded(n);
    const items = compare(n);
    const keys = new Set(['all']);
    for (const {i,j} of rows) {
      keys.add('s' + i); keys.add('t' + j); keys.add('c' + i + j);
    }
    assert.equal(keys.size, items.length);
    for (const {key,score} of items) {
      assert.equal(keys.delete(key), true);
      const subset = rows.filter(({i,j}) => !['s'+i,'t'+j,'c'+i+j].includes(key));
      assert.equal(subset.length, score.count);
      for (const [m,p] of [['mae',1], ['rmse',2]]) {
        const sum = k => subset.reduce((s,x) => s + x[k]**p, 0);
        const avg = k => (sum(k)/subset.length)**(1/p);
        close(avg('a'),score[m].old);
        close(avg('b'),score[m].next);
        close(avg('a')-avg('b'),score[m].gain);
        assert.equal(sum('a')-sum('b'),score[m].net);
      }
      if (key !== 'all') checks++;
    }
    assert.deepEqual(error(shiftsAt(n).reverse()), items[0].score);
  }
  assert.equal(checks,203);
});
test('a single intersection reverses both headline results', () => {
  const rows = compare(8);
  const item = key => rows.find(x=>x.key===key).score;
  assert.equal(item('all').mae.gain,1);
  close(item('all').rmse.gain,Math.sqrt(163/7)-Math.sqrt(92/7));
  assert.equal(item('s0').mae.net,4);
  assert.equal(item('t0').mae.net,4);
  close(item('c00').mae.gain,-.6);
  assert.equal(item('c00').rmse.net,-76);
  for (const {key,score} of rows) {
    assert.equal(describe(score),key==='c00'?'Old wins both':'New wins both');
  }
});
test('only two customers split the full-sample verdict', () => {
  for (let n=0;n<=16;n++) {
    const all=compare(n)[0].score;
    assert.equal(all.mae.net, 5*n-12);
    assert.equal(all.rmse.net,45*n-76);
    assert.equal(describe(all), n===2?'MAE old wins · RMSE new wins':n>2?'New wins both':'Old wins both');
  }
  assert.equal(describe(error([[0,0,5,31,29]])), 'Both tie');
  assert.equal(error([]),null);
  for(const v of [-1,17,1.5,null,NaN,'2']) assert.throws(()=>compare(v),RangeError);
});
