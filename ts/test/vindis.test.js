// The shared examples in `testdata/vectors.json`, as the Rust and Go tests read them.
const { test } = require("node:test");
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const v = require("../..");
const vectors = JSON.parse(readFileSync(join(__dirname, "../../testdata/vectors.json"), "utf8"));

const keys = v.readKeys(
  Object.entries(vectors.publicKeys)
    .map(([number, key]) => `# test\r\n${number} ${key}\r\n`)
    .join(""),
);
const product = (refused = vectors.refused.map(v.numberOf)) =>
  new v.Product({ id: vectors.product, prefix: vectors.prefix, keys, refused });
const day = (text) => (text ? v.parseDay(text) : null);

test("keys", () => {
  assert.ok(vectors.cases.length);
  for (const c of vectors.cases) {
    if (!c.licence) {
      assert.throws(() => product().read(c.key), { code: c.error }, c.name);
      continue;
    }
    const l = c.licence;
    const got = product().read(c.key);
    assert.deepEqual(
      { ...got },
      {
        kind: l.kind,
        number: v.numberOf(l.number),
        issued: day(l.issued),
        updatesUntil: day(l.updatesUntil),
        ends: day(l.ends),
        people: l.people,
        owner: l.owner,
        features: l.features.map((g) => ({ feature: g.feature, ends: day(g.ends) })),
      },
      c.name,
    );
  }
});

test("lists", () => {
  assert.ok(vectors.lists.length);
  for (const c of vectors.lists) {
    if (!c.list) {
      assert.throws(() => product().readList(c.text, keys), { code: c.error }, c.name);
      continue;
    }
    const want = {
      number: c.list.number,
      issued: day(c.list.issued),
      refused: c.list.refused.map(v.numberOf),
    };
    assert.deepEqual(product().readList(c.text, keys), want, c.name);
  }
});

// The same starts as in the Rust tests, with the same text kept after each.
test("runs", () => {
  assert.ok(vectors.runs.length);
  let text = "";
  for (const r of vectors.runs) {
    const p = product([]);
    const kept = v.Kept.read(text);
    if (r.fetched) {
      try {
        p.takeList(kept, r.fetched, keys);
      } catch (error) {
        assert.ok(error instanceof v.ListError, r.name);
      }
    }
    const check = () => p.check(kept, r.key, keys, day(r.clock));
    if (r.error) {
      assert.throws(check, { code: r.error }, r.name);
    } else {
      const got = check();
      assert.deepEqual([got.today, got.stops], [day(r.today), day(r.stops)], r.name);
    }
    text = kept.toString();
    assert.equal(text, r.kept, r.name);
    const crlf = v.Kept.read(text.replaceAll("\n", "\r\n")).toString();
    assert.equal(crlf.replaceAll("\r\n", "\n"), text, `${r.name}: other line ends`);
  }
});

test("days", () => {
  assert.equal(v.newDay(2020, 1, 1), 1);
  for (let d = 1; d <= 60000; d++) assert.equal(v.parseDay(v.formatDay(d)), d);
  for (const text of ["", "2027", "2027-02-29", "2027-13-01", "2027-04-31", "2019-12-31", "a-b-c", "2027-1-0"]) {
    assert.equal(v.parseDay(text), null, text);
  }
  assert.equal(v.formatDay(v.nextYear(day("2027-01-05"))), "2028-01-05");
  assert.equal(v.formatDay(v.nextYear(day("2028-02-29"))), "2029-02-28");
  assert.ok(v.today() > day("2026-12-01"));
});

test("rules", () => {
  const l = new v.Licence(1, 1, 1, 10, 20, 1, "x", [{ feature: "beta", ends: 15 }]);
  assert.ok(l.opens("x", 10, 20) && !l.opens("x", 11, 20) && !l.opens("x", 1, 21));
  assert.ok(l.opens("beta", 11, 15) && !l.opens("beta", 11, 16));
  assert.deepEqual(v.standing(100, 113), { stops: 114, refused: false });
  assert.equal(v.standing(100, 114).refused, true);
});

test("a key of small order is not trusted", () => {
  const weak = new Map([...keys.keys()].map((n) => [n, Buffer.from("01" + "00".repeat(31), "hex")]));
  const p = new v.Product({ id: vectors.product, prefix: vectors.prefix, keys: weak });
  const good = vectors.cases.find((c) => c.licence);
  assert.throws(() => p.read(good.key), { code: "Wrong" });
});
