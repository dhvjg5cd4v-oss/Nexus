import test from "node:test";
import assert from "node:assert/strict";
import { analyze, rank } from "../ui/traits.ts";

test("Recomenda dano mágico e tanque sem mudar o Script ou somar o próprio pick", () => {
  const picks = Object.freeze([157, 103, 3]);
  assert.deepEqual(
    rank([86, 64, 103, 222, 555], 2, picks).map((x) => x.id),
    [3, 103, 157],
  );
  assert.equal(
    rank([86, 64, 222], 2, picks)[0].reasons.includes("Dano mágico"),
    false,
  );
});
test("Recomenda dano físico para composição mágica", () => {
  assert.equal(rank([103, 99, 63, 0], 3, [1, 157])[0].id, 157);
});
test("Sem dados não inventa lacunas nem reordena empates", () => {
  assert.deepEqual(analyze([0, 999999]).gaps, []);
  assert.deepEqual(
    rank([], 0, [157, 3]).map((x) => x.id),
    [157, 3],
  );
  assert.deepEqual(analyze([111]).gaps, []);
});
