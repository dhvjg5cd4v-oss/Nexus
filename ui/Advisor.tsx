import { ScanEye } from "lucide-react";
import type { ReactNode } from "react";
import type { Stats } from "./Progress";
import { analyze, labels, rank } from "./traits";
import "./advisor.css";

export type Draft = {
  allies: number[];
  enemies: number[];
  mine: number;
  locked: boolean;
  available: number[] | null;
};
const example = [103, 99, 50, 3, 157];
export function preview(picks: number[]): Draft {
  const allies = [86, 64, 103, 222, 555],
    enemies = [54, 0, 7, 51, 0];
  return {
    allies,
    enemies,
    mine: 2,
    locked: false,
    available: (picks.length ? picks : example).filter(
      (id) =>
        !enemies.includes(id) && !allies.some((a, i) => i !== 2 && a === id),
    ),
  };
}
function performance(stats: Stats | null, id: number) {
  if (!stats?.queues.length) return "Histórico indisponível";
  let games = 0,
    wins = 0;
  for (const q of stats.queues) {
    const c = q.pool.find((c) => c.id === id);
    if (c) {
      games += c.games;
      wins += c.wins;
    }
  }
  return games
    ? wins +
        "V · " +
        (games - wins) +
        "D  (" +
        Math.round((100 * wins) / games) +
        "%)"
    : "Sem jogos registrados";
}
export function Advisor({
  draft: d,
  role,
  configured,
  simulation,
  stats,
  name,
  portrait,
  edit,
}: {
  draft: Draft | null;
  role?: string;
  configured: boolean;
  simulation: boolean;
  stats: Stats | null;
  name: (id: number) => string;
  portrait: (id: number) => ReactNode;
  edit: () => void;
}) {
  if (!d)
    return <section className="advisor">Aguardando dados da seleção…</section>;
  function team(ids: number[], ours: boolean) {
    const a = analyze(ids);
    return (
      <div className={ours ? "friendly" : "opposing"}>
        <strong>{ours ? "Aliados" : "Adversários"}</strong>
        <span className="mix">
          {a.physical} físico · {a.magic} mágico · {a.mixed} misto
        </span>
        <div className="lineup">
          {Array.from({ length: 5 }, (_, i) => {
            const id = ids[i],
              me = ours && i === d?.mine;
            return (
              <div
                key={i}
                className={me ? "self" : ""}
                title={id ? name(id) : "Não revelado"}
              >
                <div>
                  {id ? (
                    <>
                      {name(id).slice(0, 2)}
                      {portrait(id)}
                    </>
                  ) : (
                    "?"
                  )}
                </div>
                {me ? "Você" : id ? name(id) : "—"}
              </div>
            );
          })}
        </div>
        <div className="readout">
          {a.heavy && (
            <b>Excesso de dano {a.heavy === "F" ? "físico" : "mágico"} · </b>
          )}
          {!a.known
            ? "Aguardando escolhas"
            : a.gaps.length
              ? "Falta até agora — " +
                a.gaps.map((i) => labels[i].toLowerCase()).join(", ")
              : "Tanque, linha de frente e controle presentes"}
        </div>
      </div>
    );
  }
  const message = d.locked
    ? "Escolha confirmada"
    : !role
      ? "Aguardando definição da rota"
      : !configured && !simulation
        ? "Adicione picks para esta rota no Script."
        : !d.available
          ? "Disponibilidade ainda não confirmada pelo cliente."
          : !d.available.length
            ? "Nenhum pick da lista disponível sem conflito."
            : "";
  return (
    <section className="advisor">
      <h3>
        <ScanEye size={18} />
        Assistente de seleção
      </h3>
      <div className="teams">
        {team(d.allies, true)}
        {team(d.enemies, false)}
      </div>
      <div className="suggestTitle">
        <b>
          {simulation && !configured ? "Picks de exemplo" : "Seus picks"}
          {role && " · " + role}
        </b>
        {role && <button onClick={edit}>Editar lista</button>}
      </div>
      {message ? (
        <p>{message}</p>
      ) : (
        rank(d.allies, d.mine, d.available ?? []).map(
          ({ id, reasons, score }, i) => (
            <div
              className={"draftPick" + (i === 0 && score ? " draftBest" : "")}
              key={id}
            >
              <div>
                {portrait(id)}
                <b>{name(id)}</b>
              </div>
              <span>{reasons.join(" · ") || "Na sua lista"}</span>
              <div>{performance(stats, id)}</div>
            </div>
          ),
        )
      )}
      <small>
        Estimativa com intenções aliadas e escolhas visíveis. Dano por perfil
        típico, sem contar utilitários. A ordem do Auto Pick não muda.
      </small>
      {!message && (
        <small>
          Histórico recente · Solo/Duo + Flex
          {stats?.queues.some((q) => !q.history_ok) ? " · Dados parciais" : ""}
        </small>
      )}
    </section>
  );
}
