import type { Game } from "./MatchReport";
const factors = {
  kda: "KDA",
  cs_min: "CS/min",
  damage_min: "Dano/min",
  gold_min: "Ouro/min",
  vision_min: "Visão/min",
};
export function evaluate(game: Game) {
  const measures = (Object.keys(factors) as (keyof typeof factors)[])
    .flatMap((key) => {
      const stat = game.comparison[key];
      if (!stat || stat.count < 3 || stat.average == null || stat.value == null)
        return [];
      const { value, average } = stat;
      const diff = (value - average) / (Math.max(value, average) || 1);
      return [{ label: factors[key], diff, value, average }];
    })
    .sort((a, b) => b.diff - a.diff);
  const score =
    measures.length >= 3
      ? 5 + (5 * measures.reduce((sum, m) => sum + m.diff, 0)) / measures.length
      : null;
  return { score, measures };
}
export const decimal = (n: number) =>
  n.toLocaleString("pt-BR", {
    maximumFractionDigits: 1,
    minimumFractionDigits: 1,
  });
export function breakdown(games: Game[], weekday: boolean) {
  const labels = weekday
    ? ["Dom", "Seg", "Ter", "Qua", "Qui", "Sex", "Sáb"]
    : ["00–04h", "04–08h", "08–12h", "12–16h", "16–20h", "20–24h"];
  const rows = labels.map((label) => ({ label, wins: 0, total: 0 }));
  for (const g of games) {
    if (!g.date) continue;
    const d = new Date(g.date);
    const row = rows[weekday ? d.getDay() : Math.floor(d.getHours() / 4)];
    if (row) {
      row.total++;
      row.wins += Number(g.win);
    }
  }
  return rows;
}
export function opponents(games: Game[]) {
  const byId = new Map<number, { id: number; wins: number; losses: number }>();
  for (const g of games) {
    for (const id of new Set(g.analysis?.enemies)) {
      const record = byId.get(id) ?? { id, wins: 0, losses: 0 };
      record[g.win ? "wins" : "losses"]++;
      byId.set(id, record);
    }
  }
  return [...byId.values()]
    .filter((r) => r.losses)
    .sort((a, b) => b.losses - a.losses || a.wins - b.wins);
}
export function farmAt(games: Game[], index: number) {
  const samples = games.flatMap((g) => g.analysis?.farm[index] ?? []);
  return {
    count: samples.length,
    mean: samples.length
      ? samples.reduce((a, b) => a + b, 0) / samples.length
      : null,
  };
}
