import test from "node:test";
import assert from "node:assert/strict";
import {
  calendarDays,
  shift,
  weekStart,
  monthStart,
  rankName,
  sumDays,
  sessions,
} from "../ui/calendarMath.ts";
test("Meses e semanas atravessam o ano e o ano bissexto", () => {
  assert.equal(calendarDays("2024-02-18").length, 29);
  assert.equal(calendarDays("2025-02-28").length, 28);
  assert.equal(monthStart("2026-01-31", -1), "2025-12-01");
  assert.equal(weekStart("2026-01-04"), "2025-12-29");
  assert.equal(shift(weekStart("2026-01-04"), 6), "2026-01-04");
  assert.equal(weekStart("2026-01-05"), "2026-01-05");
});
const day = (delta, partial_lp = false) => ({
  delta,
  partial_lp,
  wins: 1,
  losses: 0,
  seconds: 1820,
  timed: 1,
});
test("Saldo e tempo parciais sem preencher ausências", () => {
  const unknown = { ...day(null), seconds: null, timed: 0 };
  assert.equal(sumDays([unknown]).delta, null);
  assert.equal(sumDays([unknown]).seconds, null);
  assert.deepEqual(sumDays([day(-22), day(30), unknown]), {
    wins: 3,
    losses: 0,
    seconds: 3640,
    partialTime: true,
    delta: 8,
    partial: true,
  });
  assert.equal(sumDays([day(0)]).delta, 0);
});
test("Sessões ignoram saldos parciais e dias sem partidas", () => {
  const rows = [
    day(100, true),
    day(-10),
    day(20),
    day(null),
    { ...day(200), wins: 0 },
  ];
  assert.deepEqual(
    sessions(rows).map((d) => d.delta),
    [20, -10],
  );
  assert.deepEqual(sessions([]), [undefined, undefined]);
});
test("Divisões e elos superiores", () => {
  assert.deepEqual([0, 15, 16, 27, 28, 29, 30].map(rankName), [
    "Ferro IV",
    "Ouro I",
    "Platina IV",
    "Diamante I",
    "Mestre",
    "Grão-Mestre",
    "Desafiante",
  ]);
});
