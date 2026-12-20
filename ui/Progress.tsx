import { Calendar } from "./Calendar";
import { shift, type Day, type Step } from "./calendarMath";
import { Performance } from "./Performance";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useState, useEffect } from "react";
import { Activity, Flame, PanelsTopLeft, Trophy } from "lucide-react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { RankGoal, type Goal } from "./RankGoal";
import { ChampionPool, type Champion } from "./ChampionPool";
import { LpChart } from "./LpChart";
import type { Page } from "./Loadout";
type Kda = number[] | null;
type Live = {
  seconds: number;
  champion: string;
  level: number | null;
  cs: number | null;
  vision: number | null;
  gold: number | null;
  kda: Kda;
};
import {
  MatchReport,
  RecordBook,
  playedAt,
  example,
  exampleRecords,
  type Game,
  type Records,
} from "./MatchReport";
type Queue = {
  days: Day[];
  steps: Step[];
  partial_lp: boolean;
  records: Records;
  goal: Goal | null;
  points: number | null;
  pool: Champion[];
  tier: string;
  division: string;
  lp: number | null;
  delta: number | null;
  wins: number | null;
  losses: number | null;
  games: Game[];
  history_ok: boolean;
  streak: number;
  ongoing: boolean;
  changes: number[];
  series: [number, number][];
};
export type Stats = {
  pages: Page[];
  name: string;
  icon: number | null;
  queues: Queue[];
  live: Live | null;
};
export const compact = isTauri()
  ? getCurrentWindow().label === "progress" ||
    getCurrentWindow().label.startsWith("widget-")
  : new URLSearchParams(location.search).has("compact");
const signed = (n: number | null) => (n == null ? "—" : (n > 0 ? "+" : "") + n);
export function sample(playing: boolean): Stats {
  const queue = (flex: boolean): Queue => ({
    records: exampleRecords(flex),
    partial_lp: false,
    steps: [
      {
        stamp: new Date().toLocaleDateString("sv-SE") + " 14:12:00",
        before: flex ? 13 : 23,
        after: flex ? 12 : 24,
      },
    ],
    days: Array.from({ length: 34 }, (_, i) => {
      const date = new Date();
      date.setDate(date.getDate() - i);
      const count = i ? (i % 5) + 2 : flex ? 1 : 20;
      const wins = i ? i % count : flex ? 0 : 17;
      return {
        timed: count,
        seconds: count * 1850,
        date: date.toLocaleDateString("sv-SE"),
        wins,
        losses: count - wins,
        delta: i ? (2 * wins - count) * 20 : flex ? -16 : 242,
        partial_lp: false,
      };
    }),
    goal: null,
    points: flex ? 1234 : 2478,
    pool: [
      { id: 103, games: 5, wins: flex ? 2 : 4, totals: [28, 15, 57] },
      { id: 99, games: 3, wins: flex ? 1 : 2, totals: [17, 9, 34] },
      { id: 50, games: 2, wins: flex ? 2 : 1, totals: [10, 6, 24] },
    ],
    tier: flex ? "GOLD" : "DIAMOND",
    division: "IV",
    lp: flex ? 34 : 78,
    delta: flex ? -16 : 242,
    wins: flex ? 0 : 17,
    losses: flex ? 1 : 3,
    series: (flex ? [0, 12, 4, -16] : [0, 12, 7, 28, 8, 27, 22, 42]).map(
      (v, i, a) => [
        Math.floor(Date.now() / 1000) - (a.length - i - 1) * 9000,
        v,
      ],
    ),
    changes: flex ? [-16] : [22, 19, -20, 21],
    history_ok: true,
    streak: flex ? 0 : 4,
    ongoing: false,
    games: [103, 99, 103, 50, 99, 103, 103, 50, 99, 103].map((champion, i) => ({
      ...example(i),
      analysis: {
        farm: [76 - i, 148 - 3 * i, 210 - 6 * i],
        enemies: [i % 2 ? 86 : 54, 64, i % 3 ? 7 : 134, 222, i % 2 ? 111 : 89],
      },
      champion,
      win: flex ? i % 2 === 1 : ![4, 7, 9].includes(i),
      kda: [10 - i, 3, 7 + i],
    })),
  });
  return {
    name: "Nexus#BR1",
    pages: [],
    icon: 29,
    queues: [queue(false), queue(true)],
    live: playing
      ? {
          champion: "Ahri",
          seconds: 954,
          level: 11,
          cs: 126,
          vision: 13,
          gold: 824,
          kda: [5, 2, 7],
        }
      : null,
  };
}
export function LiveStats({ live }: { live: Live | null }) {
  if (!live)
    return <section>Partida em andamento · aguardando dados do jogo…</section>;
  const clock =
    Math.floor(live.seconds / 60) +
    ":" +
    String(live.seconds % 60).padStart(2, "0");
  return (
    <section className="match">
      <h3>
        <Activity size={17} /> {live.champion} · Nv. {live.level ?? "—"}
        <time>{clock}</time>
      </h3>
      <div className="metrics">
        {[
          ["KDA", live.kda?.join("/")],
          ["Tropas", live.cs],
          [
            "CS/min",
            live.cs != null && live.seconds
              ? ((live.cs * 60) / live.seconds).toFixed(1)
              : null,
          ],
          ["Ouro atual", live.gold],
          ["Visão", live.vision],
        ].map(([k, v]) => (
          <div key={k}>
            <small>{k}</small>
            <b>{v ?? "—"}</b>
          </div>
        ))}
      </div>
    </section>
  );
}
export const tiers: Record<string, string> = {
  IRON: "Ferro",
  BRONZE: "Bronze",
  SILVER: "Prata",
  GOLD: "Ouro",
  PLATINUM: "Platina",
  EMERALD: "Esmeralda",
  DIAMOND: "Diamante",
  MASTER: "Mestre",
  GRANDMASTER: "Grão-Mestre",
  CHALLENGER: "Desafiante",
  NONE: "Sem classificação",
  UNRANKED: "Sem classificação",
};
export function Progress({
  privateName,
  sim,
  stats,
  playing,
  online,
  version,
  champ,
}: {
  privateName: string | null;
  sim: boolean;
  stats: Stats | null;
  playing: boolean;
  online: boolean;
  version: string;
  champ: (id: number) => { id: string; name: string } | undefined;
}) {
  const [tab, show] = useState(0);
  const [selection, setSelection] = useState<{
    name: string;
    queue: number;
    date: number | null;
    index: number;
  } | null>(null);
  const [index, choose] = useState(() =>
      localStorage.getItem("progress.queue") === "1" ? 1 : 0,
    ),
    [error, setError] = useState(false);
  useEffect(() => {
    function sync(e: StorageEvent) {
      if (e.key === "progress.queue") choose(e.newValue === "1" ? 1 : 0);
    }
    window.addEventListener("storage", sync);
    return () => window.removeEventListener("storage", sync);
  }, []);
  const q = stats?.queues[index],
    n = q?.games.length || 0,
    w = q?.games.filter((x) => x.win).length || 0;
  const selected =
    selection &&
    selection.name === stats?.name &&
    selection.queue === index &&
    q
      ? selection.date != null
        ? Math.max(
            0,
            q.games.findIndex((g) => g.date === selection.date),
          )
        : selection.index
      : 0;
  function select(i: number) {
    if (stats && q)
      setSelection(
        i === 0
          ? null
          : { name: stats.name, queue: index, date: q.games[i].date, index: i },
      );
  }
  const cdn = "https://ddragon.leagueoflegends.com/cdn/" + version + "/img/";
  return (
    <div className="progress">
      <div className="tools">
        {["Solo/Duo", "Flex"].map((queue, i) => (
          <button
            key={i}
            aria-pressed={i === index}
            className={i === index ? "active" : ""}
            onClick={() => {
              choose(i);
              localStorage.setItem("progress.queue", String(i));
            }}
          >
            {queue}
          </button>
        ))}
        {!compact && (
          <button
            className="pop"
            onClick={() =>
              isTauri()
                ? invoke("compact").catch(() => setError(true))
                : window.open("?compact=1", "progress", "width=540,height=620")
            }
          >
            <PanelsTopLeft size={17} />
            Alternar overlay
          </button>
        )}
      </div>
      {!compact && (
        <div className="tools reportTabs">
          {[
            "Visão geral",
            "Pós-partida",
            "Recordes",
            "Calendário",
            "Desempenho",
          ].map((label, i) => (
            <button
              key={i}
              className={tab === i ? "active" : ""}
              aria-pressed={tab === i}
              onClick={() => {
                show(i);
                if (i === 1) setSelection(null);
              }}
            >
              {label}
            </button>
          ))}
        </div>
      )}
      {error && <p>Não foi possível abrir a janela.</p>}
      {playing && <LiveStats live={stats?.live ?? null} />}
      {!stats?.name || !q ? (
        <section>
          {online
            ? "Aguardando perfil do jogador…"
            : "Abra o League of Legends e entre na sua conta."}
        </section>
      ) : tab === 4 ? (
        <Performance
          games={q.games}
          champ={champ}
          cdn={cdn}
          partial={!q.history_ok}
          open={(i) => {
            select(i);
            show(1);
            window.scrollTo(0, 0);
          }}
        />
      ) : tab === 1 ? (
        <MatchReport
          games={q.games}
          selected={selected}
          select={select}
          champ={champ}
          cdn={cdn}
        />
      ) : tab === 3 ? (
        <>
          <Calendar
            key={JSON.stringify([stats.name, index])}
            days={q.days}
            steps={q.steps ?? []}
            partial={!q.history_ok}
          />
          <section>
            <details>
              <summary>Resultados diários · últimos 30 dias</summary>
              <div className="dayScroll">
                <table className="dayTable">
                  <thead>
                    <tr>
                      <th>Data</th>
                      <th>Jogos</th>
                      <th>Placar</th>
                      <th>Vitórias</th>
                      <th>Saldo</th>
                    </tr>
                  </thead>
                  <tbody>
                    {q.days
                      .filter((d) => d.date >= shift(q.days[0].date, -29))
                      .map((d, i) => {
                        const n = d.wins + d.losses,
                          missing = !i && q.wins == null;
                        return (
                          <tr key={d.date}>
                            <th>
                              {i === 0
                                ? "Hoje"
                                : d.date.split("-").reverse().join("/")}
                            </th>
                            <td>{missing ? "—" : n}</td>
                            <td>
                              {missing ? "—" : d.wins + "V · " + d.losses + "D"}
                            </td>
                            <td>
                              {n ? Math.round((100 * d.wins) / n) + "%" : "—"}
                            </td>
                            <td
                              className={
                                d.delta && d.delta > 0
                                  ? "gain"
                                  : d.delta && d.delta < 0
                                    ? "drop"
                                    : ""
                              }
                            >
                              {signed(d.delta)} LP{d.partial_lp ? "*" : ""}
                            </td>
                          </tr>
                        );
                      })}
                  </tbody>
                </table>
              </div>
              {!q.history_ok && <p>Histórico parcial ou indisponível.</p>}
              <small>
                O dia é definido pelo fim da partida. * Saldo parcial desde a
                primeira leitura de LP disponível. Um traço indica falta de
                dados.
              </small>
            </details>
          </section>
        </>
      ) : tab === 2 ? (
        <RecordBook records={q.records} champ={champ} cdn={cdn} />
      ) : (
        <>
          <div className="rankSummary">
            <section className="player">
              <div className="identity">
                {!privateName &&
                  stats.icon != null &&
                  version &&
                  version !== "erro" && (
                    <img
                      alt=""
                      src={cdn + "profileicon/" + stats.icon + ".png"}
                      onError={(e) => (e.currentTarget.hidden = true)}
                    />
                  )}
                <div>
                  <b>{privateName ?? stats.name}</b>
                  <small>
                    <Trophy size={14} />
                    {tiers[q.tier] || q.tier || "Elo indisponível"}{" "}
                    {["IV", "III", "II", "I"].includes(q.division) &&
                    !["MASTER", "GRANDMASTER", "CHALLENGER"].includes(q.tier)
                      ? q.division
                      : ""}
                  </small>
                </div>
                <b>{q.lp ?? "—"} LP</b>
              </div>
              {q.lp != null &&
                !["MASTER", "GRANDMASTER", "CHALLENGER"].includes(q.tier) && (
                  <progress
                    aria-label="Pontos na divisão"
                    max={100}
                    value={q.lp}
                  />
                )}
              <div className="metrics">
                <div>
                  <small>Últimos {n || "jogos"}</small>
                  <b>{n ? w + "V · " + (n - w) + "D" : "—"}</b>
                </div>
                <div>
                  <small>Vitórias</small>
                  <b>{n ? Math.round((100 * w) / n) + "%" : "—"}</b>
                </div>
                <div>
                  <small>Winstreak</small>
                  <b>
                    <Flame size={15} />
                    {n ? q.streak + (q.ongoing ? "+" : "") : "—"}
                  </b>
                </div>
              </div>
              <div className="record">
                {q.games.map((g, i) => (
                  <span key={i} className={g.win ? "won" : "lost"}>
                    {g.win ? "V" : "D"}
                  </span>
                ))}
              </div>
              {!q.history_ok ? (
                <small>Histórico parcial ou indisponível.</small>
              ) : (
                !n && (
                  <small>Nenhum jogo desta fila no histórico consultado.</small>
                )
              )}
              <div className="line">
                <span>Hoje</span>
                <b>
                  {q.wins ?? "—"}V · {q.losses ?? "—"}D
                </b>
                <b>
                  {signed(q.delta)} LP{q.partial_lp ? "*" : ""}
                </b>
              </div>
              {q.partial_lp && (
                <small>
                  * Saldo parcial desde a primeira leitura de LP disponível.
                </small>
              )}
            </section>
            <LpChart series={q.series} />
          </div>
          {!compact && (
            <>
              <RankGoal
                key={JSON.stringify([sim, stats.name, index])}
                saved={q.goal}
                points={q.points}
                index={index}
                name={stats.name}
                sim={sim}
              />

              <ChampionPool
                pool={q.pool}
                ok={q.history_ok}
                champ={champ}
                cdn={cdn}
              />
              {!!q.changes.length && (
                <section>
                  <h3>Variações de LP</h3>
                  <div className="tools">
                    {q.changes.map((v, i) => (
                      <b key={i} className={v > 0 ? "won" : "lost"}>
                        {signed(v)}
                      </b>
                    ))}
                  </div>
                  <small>
                    Entre leituras, da mais recente à mais antiga. Uma variação
                    pode incluir mais de uma partida.
                  </small>
                </section>
              )}
              {!!n && (
                <section>
                  <h3>Partidas recentes</h3>
                  <small>
                    Horário local de início · abates / mortes / assistências.
                    Clique para ver o relatório.
                  </small>
                  {q.games.map((g, i) => {
                    const x = champ(g.champion);
                    return (
                      <button
                        className="line result recentGame"
                        key={i}
                        title="Ver relatório"
                        onClick={() => {
                          select(i);
                          show(1);
                          window.scrollTo(0, 0);
                        }}
                      >
                        {x && (
                          <img alt="" src={cdn + "champion/" + x.id + ".png"} />
                        )}
                        <div>
                          <b>{x?.name || "#" + g.champion}</b>
                          <small>{playedAt(g.date)}</small>
                        </div>
                        <span className={g.win ? "won" : "lost"}>
                          {g.win ? "Vitória" : "Derrota"}
                        </span>
                        <b>{g.kda?.join(" / ") ?? "—"}</b>
                      </button>
                    );
                  })}
                </section>
              )}
              <p>
                Até 10 partidas da fila no histórico consultado. O sinal +
                indica uma sequência que pode ser maior. O placar de hoje
                reinicia à meia-noite no horário local.
              </p>
            </>
          )}
        </>
      )}
    </div>
  );
}
