import { Grade } from "./Performance";
import { Trophy, ChartNoAxesCombined } from "lucide-react";
const labels = {
  kda: "KDA",
  farm: "Farm total",
  cs_min: "CS/min",
  damage: "Dano a campeões",
  gold: "Ouro obtido",
  vision: "Visão",
};
const highs = { streak: "Vitórias seguidas", ...labels, lp: "Aumento de LP" };
type Metric = keyof typeof labels;
type Field = keyof typeof highs;
type Stat = { value: number | null; average: number | null; count: number };
export type Game = {
  champion: number;
  win: boolean;
  kda: number[] | null;
  date: number | null;
  seconds: number | null;
  comparison: Record<Metric, Stat> &
    Partial<Record<"damage_min" | "gold_min" | "vision_min", Stat>>;
  analysis?: { farm: (number | null)[]; enemies: number[] };
};
export type Records = Partial<
  Record<Field, { value: number; champion: number | null; date: number | null }>
>;
type Catalog = {
  champ: (id: number) => { name: string; id: string } | undefined;
  cdn: string;
};
const format = new Intl.DateTimeFormat("pt-BR", {
  day: "2-digit",
  month: "2-digit",
  year: "numeric",
  hour: "2-digit",
  minute: "2-digit",
  hourCycle: "h23",
});
export const playedAt = (date: number | null) =>
  date && Number.isFinite(new Date(date).getTime())
    ? format.format(new Date(date))
    : "Horário indisponível";
const number = (v: number | null, key: Field) =>
  v == null
    ? "—"
    : v.toLocaleString("pt-BR", {
        maximumFractionDigits: key === "kda" || key === "cs_min" ? 2 : 1,
      });
const metrics = Object.keys(labels) as Metric[];
const demoStart = Date.now() - 3600000;
function exampleMetrics(i: number) {
  const seconds = 1860 + 60 * i;
  return [
    17 / 3,
    218 - i * 6,
    ((218 - i * 6) * 60) / seconds,
    28600 - 530 * i,
    12840 - 200 * i,
    24 + i,
  ];
}
export function example(
  i: number,
): Pick<Game, "date" | "seconds" | "comparison"> {
  const seconds = 1860 + 60 * i;
  const values = exampleMetrics(i);
  const previous = Array.from({ length: 9 - i }, (_, offset) =>
    exampleMetrics(i + 1 + offset),
  );
  const comparison = {} as Game["comparison"];
  metrics.forEach((key, j) => {
    comparison[key] = {
      value: values[j],
      average: previous.length
        ? previous.reduce((sum, row) => sum + row[j], 0) / previous.length
        : null,
      count: 9 - i,
    };
  });
  for (const [j, key] of (
    ["damage_min", "gold_min", "vision_min"] as const
  ).entries()) {
    const rates = previous.map((row, k) => row[j + 3] / (32 + i + k));
    comparison[key] = {
      value: values[j + 3] / (31 + i),
      average: rates.length
        ? rates.reduce((a, b) => a + b, 0) / rates.length
        : null,
      count: rates.length,
    };
  }
  return { date: demoStart - i * 5400000, seconds, comparison };
}
export function exampleRecords(flex: boolean): Records {
  const record = (value: number, champion: number | null = 103) => ({
    value,
    champion,
    date: demoStart,
  });
  return {
    streak: flex ? { ...record(1, 99), date: example(1).date } : record(4),
    kda: record(17 / 3),
    farm: record(218),
    cs_min: record(218 / 31),
    damage: record(28600),
    gold: record(12840),
    vision: { ...record(33), date: example(9).date },
    lp: record(flex ? 12 : 22, null),
  };
}
export function MatchReport({
  games,
  selected,
  select,
  champ,
  cdn,
}: { games: Game[]; selected: number; select: (n: number) => void } & Catalog) {
  const g = games[selected] ?? games[0];
  const title = (row: Game) => champ(row.champion)?.name ?? "#" + row.champion;
  if (!g)
    return (
      <section>
        O relatório aparecerá quando o cliente disponibilizar partidas desta
        fila.
      </section>
    );
  const x = champ(g.champion);
  return (
    <section className="matchReport">
      <div className="tools">
        <h3>
          <ChartNoAxesCombined size={18} />
          Pós-partida
        </h3>
        <select
          aria-label="Partida do relatório"
          value={games.indexOf(g)}
          onChange={(e) => select(+e.target.value)}
        >
          {games.map((row, i) => (
            <option key={i} value={i}>
              {i === 0 ? "Última · " : ""}
              {title(row)} · {playedAt(row.date)}
            </option>
          ))}
        </select>
      </div>
      <div className="reportHead">
        {x && <img alt="" src={cdn + "champion/" + x.id + ".png"} />}
        <div>
          <b>{title(g)}</b>
          <small>
            {playedAt(g.date)}
            {g.seconds != null &&
              ` · ${Math.floor(g.seconds / 60)}:${String(g.seconds % 60).padStart(2, "0")}`}
          </small>
        </div>
        <span className={g.win ? "won" : "lost"}>
          {g.win ? "Vitória" : "Derrota"}
        </span>
        <div>
          <b>{g.kda?.join(" / ") ?? "—"}</b>
          <small>Abates / Mortes / Assist.</small>
        </div>
      </div>
      <Grade game={g} />
      <small>
        Comparação com até 10 partidas anteriores da mesma fila. A média usa
        apenas os jogos com dados para cada indicador.
      </small>
      <div className="reportGrid">
        <small>Indicador</small>
        <small>Partida</small>
        <small>Média</small>
        <small>Diferença</small>
      </div>
      {metrics.map((key) => {
        const { value, average, count } = g.comparison[key];
        const diff =
          value == null || average == null
            ? null
            : Number(
                (value - average).toFixed(
                  key === "kda" || key === "cs_min" ? 2 : 1,
                ),
              );
        return (
          <div className="reportGrid" key={key}>
            <span>{labels[key]}</span>
            <b>{number(value, key)}</b>
            <span>
              {number(average, key)}
              {count > 0 && (
                <small>
                  {count} {count === 1 ? "jogo" : "jogos"}
                </small>
              )}
            </span>
            <b className={!diff ? "" : diff > 0 ? "up" : "down"}>
              {diff != null && diff > 0 ? "+" : ""}
              {number(diff, key)}
            </b>
          </div>
        );
      })}
      <small>
        KDA = (abates + assistências) ÷ mortes. Sem mortes, o divisor é 1. Farm
        inclui tropas e monstros.
      </small>
    </section>
  );
}
export function RecordBook({
  records,
  champ,
  cdn,
}: { records: Records } & Catalog) {
  return (
    <section className="recordBook">
      <h3>
        <Trophy size={18} />
        Recordes pessoais
      </h3>
      <p>Melhores marcas observadas pelo Nexus nesta conta e fila.</p>
      <div className="bestGrid">
        {(Object.keys(highs) as Field[]).map((key) => {
          const best = records[key],
            x = best?.champion ? champ(best.champion) : undefined;
          return (
            <div className="best" key={key}>
              <span>{highs[key]}</span>
              <div>
                {x && <img src={cdn + "champion/" + x.id + ".png"} alt="" />}
                <b>
                  {best
                    ? (key === "lp" ? "+" : "") + number(best.value, key)
                    : "—"}
                </b>
              </div>
              <small>
                {best?.champion ? (x?.name ?? "#" + best.champion) + " · " : ""}
                {best ? playedAt(best.date) : "Sem dados"}
              </small>
            </div>
          );
        })}
      </div>
      <small>
        O aumento de LP é a maior diferença positiva entre leituras e pode
        incluir várias partidas. Os demais horários indicam o início do jogo.
      </small>
    </section>
  );
}
