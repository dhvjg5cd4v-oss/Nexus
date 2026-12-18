import { ArrowUpRight, ChartNoAxesColumn } from "lucide-react";
import { useState } from "react";
import type { Stats } from "./Progress";

export function Today({
  data,
  open,
}: {
  data: Stats | null;
  open: () => void;
}) {
  const [index, choose] = useState(() =>
    localStorage.getItem("progress.queue") === "1" ? 1 : 0,
  );
  const q = data?.queues[index],
    wins = q?.wins,
    losses = q?.losses,
    lp = q?.delta;
  const count = (wins ?? 0) + (losses ?? 0),
    rate = count ? Math.round((100 * (wins ?? 0)) / count) : 0;
  return (
    <section className="today">
      <h3>
        <ChartNoAxesColumn size={19} />
        Hoje
        <select
          aria-label="Fila de hoje"
          value={index}
          onChange={(e) => {
            choose(+e.target.value);
            localStorage.setItem("progress.queue", e.target.value);
          }}
        >
          <option value={0}>Solo/Duo</option>
          <option value={1}>Flex</option>
        </select>
      </h3>
      <div className="dayBody">
        <div
          className="ring"
          style={{
            background: count
              ? "conic-gradient(var(--mint) " + rate + "%,#ff879a 0)"
              : undefined,
          }}
        >
          <div>
            <b>{count ? rate + "%" : "—"}</b>
            <span>
              {count} {count === 1 ? "jogo" : "jogos"}
            </span>
          </div>
        </div>
        <div className="score">
          <div>
            Vitórias<b>{wins ?? "—"}</b>
          </div>
          <div>
            Derrotas<b>{losses ?? "—"}</b>
          </div>
          <div>
            Saldo{q?.partial_lp ? " parcial" : ""}
            <b
              style={{
                color: lp ? (lp > 0 ? "var(--mint)" : "#ff98ab") : undefined,
              }}
            >
              {lp == null ? "—" : (lp > 0 ? "+" : "") + lp} LP
            </b>
          </div>
        </div>
      </div>
      <button className="openProgress" onClick={open}>
        Ver progresso <ArrowUpRight size={16} />
      </button>
    </section>
  );
}
