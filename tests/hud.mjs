import { parseLayout, trend, defaultOverlay } from "../ui/hudSettings.ts";
import assert from "node:assert/strict";
import test from "node:test";
const portable = (extra = {}, positions = [[-850, 33], null]) =>
  JSON.stringify({
    format: "nexus-overlay-1",
    positions,
    options: { ...defaultOverlay, ...extra },
  });
test("Layout preserva tema, metas e monitores à esquerda", () => {
  const config = {
    detached: ["daily", "rank"],
    daily_lp: 75,
    foreground: "#fafafa",
  };
  const result = parseLayout(portable(config));
  assert.deepEqual(result.options, { ...defaultOverlay, ...config });
  assert.deepEqual(result.positions[0], [-850, 33]);
});
test("Rejeita combinações inválidas e campos estranhos", () => {
  for (const extra of [
    { widgets: [] },
    { width: 4 },
    { detached: ["rank", "rank"] },
    { widgets: ["main"] },
    { daily_wins: -3 },
    { period: 99 },
    { streamer: "false" },
    { background: "url()" },
    { auto_pick: true },
  ])
    assert.throws(() => parseLayout(portable(extra)));
  assert.throws(() => parseLayout(portable({}, [[0, 1.2]])));
});
test("Períodos, saldo negativo, amostra insuficiente e empate", () => {
  const series = [
    [100, 100],
    [100000, 120],
    [110000, 110],
  ];
  assert.equal(trend(series, 1, 110000).delta, -10);
  assert.equal(trend(series, 7, 110000).delta, 10);
  assert.equal(trend(series, 1, 195000), null);
  assert.equal(
    trend(
      [
        [1, 12],
        [1, 12],
      ],
      1,
      2,
    ).points,
    "0,24 300,24",
  );
});
