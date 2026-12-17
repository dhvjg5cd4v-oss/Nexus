import { useState, useEffect } from "react";
import { Target } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";

export type Goal = { target: number; gain: number; start: number };
const ranks = [
  "Ferro",
  "Bronze",
  "Prata",
  "Ouro",
  "Platina",
  "Esmeralda",
  "Diamante",
  "Mestre",
];
const divisions = ["IV", "III", "II", "I"];
const rankName = (target: number) =>
  target >= 2800
    ? `Mestre · ${target - 2800} LP`
    : `${ranks[Math.floor(target / 400)]} ${divisions[Math.floor(target / 100) % 4]} · ${target % 100} LP`;
const demos = new Map<number, Goal>();
export function RankGoal({
  saved,
  points,
  name,
  index,
  sim,
}: {
  saved: Goal | null;
  points: number | null;
  name: string;
  index: number;
  sim: boolean;
}) {
  const [goal, setGoal] = useState(() =>
    sim ? (demos.get(index) ?? null) : saved,
  );
  const [editing, edit] = useState(false);
  const [target, setTarget] = useState(0);
  const [gain, setGain] = useState(20);
  const [error, report] = useState("");
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    if (!sim) setGoal(saved);
  }, [sim, saved?.target, saved?.gain, saved?.start]);
  const tier = Math.min(7, Math.floor(target / 400));
  const left =
    goal && points != null ? Math.max(0, goal.target - points) : null;
  const pct =
    goal && points != null
      ? Math.floor(
          100 *
            Math.min(
              1,
              Math.max(
                0,
                (points - goal.start) / Math.max(1, goal.target - goal.start),
              ),
            ),
        )
      : 0;
  function open() {
    setTarget(
      goal?.target ??
        Math.min(12800, (Math.floor((points ?? 0) / 100) + 1) * 100),
    );
    setGain(goal?.gain ?? 20);
    report("");
    edit(true);
  }
  async function save(remove = false) {
    if (
      !remove &&
      (points == null || target <= points || gain < 1 || gain > 100)
    )
      return;
    setBusy(true);
    try {
      let result: Goal | null = null;
      if (sim) {
        if (remove) demos.delete(index);
        else {
          result = {
            target,
            gain,
            start: goal?.target === target ? goal.start : points!,
          };
          demos.set(index, result);
        }
      } else
        result = await invoke<Goal | null>("set_goal", {
          name,
          index,
          target: remove ? null : target,
          gain,
        });
      setGoal(result);
      edit(false);
      report("");
    } catch {
      report("Confira a conta e o elo antes de salvar novamente.");
    } finally {
      setBusy(false);
    }
  }
  return (
    <section className="rankGoal">
      <div className="tools">
        <h3>
          <Target size={18} />
          Meta de elo
        </h3>
        {!editing && (
          <button onClick={open} disabled={points == null && !goal}>
            {goal ? "Editar meta" : "Definir meta"}
          </button>
        )}
      </div>
      {editing ? (
        <form
          onSubmit={(e) => {
            e.preventDefault();
            void save();
          }}
        >
          <div className="tools">
            <label>
              Elo
              <select
                value={tier}
                onChange={(e) => setTarget(+e.target.value * 400)}
              >
                {ranks.map((x, i) => (
                  <option key={x} value={i}>
                    {x}
                  </option>
                ))}
              </select>
            </label>
            {tier < 7 && (
              <label>
                Divisão
                <select
                  value={Math.floor(target / 100) % 4}
                  onChange={(e) =>
                    setTarget(
                      tier * 400 +
                        Number(e.target.value) * 100 +
                        (target % 100),
                    )
                  }
                >
                  {divisions.map((x, i) => (
                    <option key={x} value={i}>
                      {x}
                    </option>
                  ))}
                </select>
              </label>
            )}
            <label>
              LP alvo
              <input
                type="number"
                min={0}
                max={tier === 7 ? 10000 : 99}
                value={tier === 7 ? target - 2800 : target % 100}
                onChange={(e) =>
                  setTarget(
                    (tier === 7 ? 2800 : Math.floor(target / 100) * 100) +
                      Math.min(
                        tier === 7 ? 10000 : 99,
                        Math.max(0, Math.trunc(+e.target.value)),
                      ),
                  )
                }
              />
            </label>
            <label>
              LP por vitória
              <input
                type="number"
                min={1}
                max={100}
                required
                value={gain || ""}
                onChange={(e) => setGain(Number(e.target.value))}
              />
            </label>
          </div>
          <small>
            {points == null
              ? "Elo atual indisponível."
              : target <= points
                ? "Escolha uma meta acima do elo atual."
                : gain > 0 && gain <= 100
                  ? `Faltam ${target - points} LP. Estimativa de ${Math.ceil((target - points) / gain)} ${Math.ceil((target - points) / gain) === 1 ? "vitória" : "vitórias"} sem derrotas.`
                  : "Informe um ganho de 1 a 100 LP."}
          </small>
          {tier === 7 && (
            <small>
              Acima de Mestre, use um alvo de LP. Os cortes de Grão-Mestre e
              Desafiante variam.
            </small>
          )}
          <div className="tools">
            <button
              className="active"
              disabled={
                busy ||
                points == null ||
                target <= points ||
                gain < 1 ||
                gain > 100
              }
            >
              Salvar meta
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={() => {
                edit(false);
                report("");
              }}
            >
              Cancelar
            </button>
            {goal && (
              <button type="button" disabled={busy} onClick={() => save(true)}>
                Remover meta
              </button>
            )}
          </div>
        </form>
      ) : goal ? (
        <>
          <div className="goalSummary">
            <b>{rankName(goal.target)}</b>
            <span>
              {left === null
                ? "Elo indisponível"
                : left === 0
                  ? "Meta alcançada"
                  : `Faltam ${left} LP`}
            </span>
          </div>
          {left !== null && (
            <>
              <progress
                aria-label="Progresso desde a definição da meta"
                value={left === 0 ? 100 : pct}
                max={100}
              />
              {left > 0 && (
                <small>
                  Estimativa de {Math.ceil(left / goal.gain)}{" "}
                  {Math.ceil(left / goal.gain) === 1 ? "vitória" : "vitórias"}{" "}
                  em sequência com +{goal.gain} LP por vitória.
                </small>
              )}
            </>
          )}
        </>
      ) : (
        <small>
          {points == null
            ? "Aguardando classificação nesta fila."
            : "Escolha o elo desejado e seu ganho médio de LP para estimar quantas vitórias faltam."}
        </small>
      )}
      {error && <p role="alert">{error}</p>}
    </section>
  );
}
