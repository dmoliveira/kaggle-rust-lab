const assert = require("node:assert/strict");
const test = require("node:test");
const { inspect, route, estimate, logbook } = require("../docs/assets/tickets.js");
const near = (x, y) => assert.ok(Math.abs(x - y) < 1e-10, x + " vs " + y);

test("A mixed visit and a mixed ticket are both excluded, even after reordering", () => {
  const held = new Set([5, 6]);
  for (const scans of [[[5, 2]], [[1], [6]], [[5], [6, 6], [2]]]) {
    assert.equal(route(scans, held), "Exclude");
    assert.equal(route(scans.slice().reverse(), held), "Exclude");
  }
  assert.equal(route([[6, 5, 6]], held), "Test");
  assert.equal(route([[2], [2]], held), "Train");
  for (const bad of [[], [[]], [[1], []]]) assert.throws(() => route(bad, held), RangeError);
});

test("Every slider combination matches a calculation from ticket totals", () => {
  for (const move of [true, false]) {
    for (let a = 0; a <= 4; ++a) {
      for (let n = 1; n <= 9; ++n) {
        const { cases, rows, tickets } = inspect(n, move, a);
        const group = side => cases.filter(ticket => ticket.side === side);
        const ids = side => group(side).map(t => t.id);
        assert.deepEqual(ids("Train"), move ? [15, 17] : [11, 15, 17]);
        assert.deepEqual(ids("Test"), move ? [12, 13, 16] : [12, 16]);
        assert.deepEqual(ids("Exclude"), move ? [11, 14] : [13, 14]);
        const members = side => new Set(group(side).flatMap(t => t.scans.flat()));
        assert.ok([...members("Train")].every(x => !members("Test").has(x)));
        for (const [scans, outcomes] of [[n, rows], [1, tickets]]) {
          const k = move ? 0 : scans;
          const prior = (170 + k * 10) / (2 + k);
          near(outcomes[0].prior, prior);
          near(outcomes[0].mean, (70 + k * 10 + a * prior) / (1 + k + a));
          near(outcomes[1].mean, prior);
          near(outcomes[0].total, 2 + k);
        }
      }
    }
  }
});

test("A held-out response or excluded ticket cannot change training statistics", () => {
  const s = inspect(3, true, 2);
  const altered = s.cases.map(t => t.side === "Train" ? t : { ...t, time: 400 });
  const train = altered.filter(t => t.side === "Train");
  assert.deepEqual(estimate(train, "A", 2, false), s.rows[0]);
  assert.deepEqual(estimate(train, "C", 2, true), s.tickets[1]);
  assert.throws(() => estimate([], "C", 2, true));
  assert.throws(() => estimate(logbook(3), "A", 2, true));
  for (const x of [0, 1.5, 10]) assert.throws(() => logbook(x));
  for (const a of [-1, 5, NaN]) assert.throws(() => inspect(3, false, a));
});
