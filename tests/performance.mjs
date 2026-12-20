import test from "node:test";
import assert from "node:assert/strict";
import { breakdown, evaluate, farmAt, opponents } from "../ui/scoring.ts";
test("Nota relativa exige três indicadores com três referências", () => {
  const row = (value, average = 10, count = 3) => ({ value, average, count });
  const score = (v, n = 3) =>
    evaluate({
      comparison: { kda: row(v), gold_min: row(v), cs_min: row(v, 10, n) },
    }).score;
  assert.equal(score(10), 5);
  assert.equal(score(20), 7.5);
  assert.equal(score(0), 0);
  assert.equal(score(5, 2), null);
  assert.equal(score(null), null);
});
test("Não preenche farm ausente com zero", () => {
  const games = [
    { analysis: { farm: [0, 100, null] } },
    { analysis: { farm: [60, null, null] } },
  ];
  assert.deepEqual(farmAt(games, 0), { mean: 30, count: 2 });
  assert.deepEqual(farmAt(games, 1), { mean: 100, count: 1 });
  assert.deepEqual(farmAt(games, 2), { mean: null, count: 0 });
});
test("Horários locais nas bordas de dia e faixa", () => {
  const games = [
    { date: +new Date(2026, 0, 4, 23, 59), win: false },
    { date: +new Date(2026, 0, 5, 0), win: true },
    { date: null, win: false },
  ];
  assert.equal(breakdown(games, true)[0].total, 1);
  assert.equal(breakdown(games, true)[1].wins, 1);
  assert.equal(breakdown(games, false)[5].total, 1);
  assert.equal(breakdown(games, false)[0].total, 1);
});
test("Ordena por derrotas e evita duplicatas", () => {
  const g = (win, enemies) => ({ win, analysis: { enemies } });
  assert.deepEqual(
    opponents([
      g(true, [1, 2]),
      g(false, [2, 2, 3]),
      g(false, [2]),
      { win: false },
    ]),
    [
      { id: 2, wins: 1, losses: 2 },
      { id: 3, wins: 0, losses: 1 },
    ],
  );
});
