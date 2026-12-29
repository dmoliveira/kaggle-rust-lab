'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const {parcels, mix, probabilities, score, expand, compare, groups} = require('../docs/assets/parcels.js');

const close = (u, v) => assert.ok(Math.abs(u - v) < 1e-12, u + ' vs ' + v);
test('each pair of retained weights sums to one after rescaling', () => {
  assert.deepEqual(mix,[10,7,3]);
  for (let k=0;k<3;k++) {
    probabilities(k).forEach((p,i) => {
      const [,,a,b,c] = parcels[i];
      close(p, [(7*b+3*c)/10,(10*a+3*c)/13,(10*a+7*b)/17][k]);
      close(probabilities()[i], .5*a+.35*b+.15*c);
    });
  }
  assert.throws(()=>probabilities(3), RangeError);
});

test('only one positive–negative pair changes order when C returns', () => {
  const {before,after,left,right} = compare(2);
  const flipped = [];
  for (const [i,x] of parcels.entries()) for (const [j,y] of parcels.entries()) {
    if (x[1] && !y[1] && (before[i]>before[j]) !== (after[i]>after[j])) flipped.push([i+1,j+1]);
  }
  assert.deepEqual(flipped, [[6,5]]);
  assert.equal(left.auc,15/16);
  assert.equal(right.auc,1);
  close(left.brier,.08741868512110729);
  close(left.loss,.30457068259254566);
  close(right.brier,.080956);
  close(right.loss,.3096300122507707);
  assert.ok(left.loss<right.loss && left.brier>right.brier);
});

test('each route repeats in full, AUC excludes one-class draws and counts tied pairs by halves', () => {
  assert.deepEqual(groups,[4,9,20,31]);
  assert.deepEqual(expand([9,4,9]),[1,4,5,6,1,4,5]);
  for (const route of [4,31]) {
    const part=score(probabilities(),expand([route,route,route,route]));
    assert.equal(part.auc,null);
    assert.ok(Number.isFinite(part.brier) && Number.isFinite(part.loss));
  }
  assert.equal(score(parcels.map(()=>.5)).auc,.5);
  assert.throws(()=>expand([3]),RangeError);
  assert.throws(()=>score(probabilities(),[]),RangeError);
});

test('all three exact route distributions agree with the Rust check', () => {
  for(const [k,auc,brier,loss,both] of [[0,0,149,189,149],[1,0,85,121,85],[2,175,175,95,95]]) {
    const result=compare(k);
    assert.deepEqual(result.stats.auc,{win:auc,tie:254-auc,lose:0,missing:2});
    assert.deepEqual(result.stats.brier,{win:brier,tie:0,lose:256-brier,missing:0});
    assert.deepEqual(result.stats.loss,{win:loss,tie:0,lose:256-loss,missing:0});
    assert.equal(result.both,both);
  }
});
