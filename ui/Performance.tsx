import { useState } from "react";
import { ChartNoAxesCombined, Clock3, Swords, Wheat } from "lucide-react";
import type { Game } from "./MatchReport";
import { evaluate, decimal, farmAt, opponents, breakdown } from "./scoring";
import "./performance.css";

export function Grade({ game: g }: { game: Game }) {
  const { score, measures } = evaluate(g);
  return (
    <div className="gradeBox">
      <div className="perfScore">
        <div>
          <small>Nota Nexus</small>
          <strong>{score == null ? "—" : decimal(score)}</strong> / 10
        </div>
        <div>
          {score == null ? (
            <b>Sem base suficiente para a nota</b>
          ) : (
            <>
              {[true, false].map((up) => (
                <div className="perfHint" key={+up}>
                  <b className={up ? "pGood" : "pBad"}>
                    {up ? "Pontos fortes" : "A melhorar"}
                  </b>{" "}
                  {measures
                    .filter((m) => (up ? m.diff >= 0.1 : m.diff <= -0.1))
                    .map((m) => m.label)
                    .join(" · ") || "Sem destaque"}
                </div>
              ))}
            </>
          )}
          <small>5,0 indica sua média recente nesta fila.</small>
        </div>
      </div>
      <details>
        <summary>Como a nota é calculada</summary>
        <p>
          Até 10 jogos anteriores, incluindo outras rotas. Cada indicador
          precisa de 3 referências. Com pelo menos 3 indicadores, a nota parte
          de 5 e soma 5 vezes a média das diferenças divididas pelo maior valor
          de cada par. Diferenças de 10% ou mais nessa escala geram destaques. O
          resultado da partida não entra na nota.
        </p>
        {measures.map((m) => (
          <div key={m.label} className="factor">
            <b>{m.label}</b>
            <span>
              {decimal(m.value)} · média {decimal(m.average)}
            </span>
          </div>
        ))}
      </details>
    </div>
  );
}
export function Performance({
  games,
  champ,
  cdn,
  open,
  partial,
}: {
  games: Game[];
  champ: (id: number) => { name: string; id: string } | undefined;
  cdn: string;
  open: (i: number) => void;
  partial: boolean;
}) {
  const [days, toggle] = useState(false);
  const rivals = opponents(games);
  const covered = games.filter((g) => g.analysis?.enemies.length).length;
  const times = breakdown(games, days);
  if (!games.length) return <section>Aguardando partidas desta fila.</section>;
  return (
    <div className="performance">
      <section className="perfWide">
        <h3>
          <ChartNoAxesCombined size={18} />
          Notas recentes
        </h3>
        <small>
          {games.length} {games.length === 1 ? "partida" : "partidas"} · mais
          recente primeiro{partial ? " · Histórico parcial" : ""}. Selecione uma
          partida para ver seus pontos fortes e o que melhorar.
        </small>
        <div className="gradeStrip">
          {games.map((g, i) => {
            const score = evaluate(g).score,
              x = champ(g.champion);
            return (
              <button
                key={i}
                onClick={() => open(i)}
                title={
                  (x?.name ?? "#" + g.champion) +
                  " · " +
                  (g.win ? "Vitória" : "Derrota")
                }
              >
                <b>{score == null ? "—" : decimal(score)}</b>
                <div className="gradeTrack">
                  <div style={{ height: (score ?? 0) * 10 + "%" }} />
                </div>
                <span>{x?.name ?? "#" + g.champion}</span>
                <b className={g.win ? "pGood" : "pBad"}>{g.win ? "V" : "D"}</b>
              </button>
            );
          })}
        </div>
        <small>
          5,0 representa sua média. Um traço indica dados insuficientes.
        </small>
      </section>
      <section>
        <h3>
          <Wheat size={18} />
          Farm médio
        </h3>
        <small>Tropas e monstros da selva · CS acumulado</small>
        <div className="csStages">
          {[10, 20, 30].map((minute, i) => {
            const { count, mean } = farmAt(games, i);
            return (
              <div key={i}>
                <b>{minute} min</b>
                <strong>{mean == null ? "—" : decimal(mean)}</strong>
                <small>
                  {count} {count === 1 ? "jogo" : "jogos"}
                </small>
              </div>
            );
          })}
        </div>
        <small>
          Apenas partidas com registro naquele minuto. Os dados podem chegar aos
          poucos.
        </small>
      </section>
      <section>
        <h3>
          <Clock3 size={18} />
          Taxa de vitória
        </h3>
        <div className="perfToggle">
          {["Horário", "Dia da semana"].map((label, i) => (
            <button
              key={label}
              aria-pressed={days === !!i}
              onClick={() => toggle(!!i)}
            >
              {label}
            </button>
          ))}
        </div>
        {times.map(({ wins, total, label }) => {
          const pct = total ? Math.round((100 * wins) / total) : null;
          return (
            <div className="timeSlot" key={label}>
              <span>{label}</span>
              <div>
                <div style={{ width: (pct ?? 0) + "%" }} />
              </div>
              <b>{pct == null ? "—" : pct + "%"}</b>
              <span>{total ? wins + "V · " + (total - wins) + "D" : "—"}</span>
            </div>
          );
        })}
        <small>Início da partida no horário local.</small>
      </section>
      <section className="perfWide">
        <h3>
          <Swords size={18} />
          Mais derrotas contra
        </h3>
        <small>
          Equipe adversária completa em {covered} de {games.length} jogos.
          Inclui todas as rotas. Cada derrota conta uma vez por campeão.
        </small>
        {!covered ? (
          <p>Sem equipes disponíveis até agora.</p>
        ) : !rivals.length ? (
          <p>Nenhuma derrota nos jogos com equipe identificada.</p>
        ) : (
          <div className="rivalList">
            {rivals.map(({ id, wins, losses }) => {
              const x = champ(id);
              return (
                <div key={id}>
                  {x && (
                    <img
                      alt=""
                      loading="lazy"
                      src={cdn + "champion/" + x.id + ".png"}
                      onError={(e) => (e.currentTarget.hidden = true)}
                    />
                  )}
                  <b>{x?.name ?? "#" + id}</b>
                  <span>
                    {wins}V · <b className="pBad">{losses}D</b>
                  </span>
                </div>
              );
            })}
          </div>
        )}
      </section>
    </div>
  );
}
