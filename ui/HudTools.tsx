import { useState, useRef } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { trend, parseLayout, type Layout, type Options } from "./hudSettings";

export function HudChart({
  series,
  period,
}: {
  series: [number, number][];
  period: number;
}) {
  const c = trend(series, period);
  return (
    <div className="hudTrend">
      <div className="hudRow">
        Evolução · {period === 1 ? "24 h" : period + " dias"}
        {c && (
          <strong>
            {c.delta > 0 ? "+" : ""}
            {c.delta} LP
          </strong>
        )}
      </div>
      {c ? (
        <svg
          role="img"
          aria-label="Evolução de LP"
          viewBox="0 0 300 48"
          preserveAspectRatio="none"
        >
          <line
            x1="0"
            x2="300"
            y1={c.baseline}
            y2={c.baseline}
            stroke="currentColor"
            strokeDasharray="4 4"
            opacity=".45"
          />
          <polyline
            points={c.points}
            fill="none"
            stroke="var(--accent)"
            strokeWidth="2.5"
            strokeLinejoin="round"
          />
        </svg>
      ) : (
        <span>Aguardando duas leituras de LP</span>
      )}
    </div>
  );
}

export function DailyGoals({
  wins,
  lp,
  partial,
  options: o,
}: {
  wins: number | null;
  lp: number | null;
  partial: boolean;
  options: Options;
}) {
  function bar(
    label: string,
    value: number | null,
    goal: number,
    incomplete = false,
  ) {
    return (
      <div>
        <div className="hudRow">
          {label}
          <b>
            {value ?? "—"} / {goal}
            {incomplete
              ? " (parcial)"
              : value != null && value >= goal
                ? " ✓"
                : ""}
          </b>
        </div>
        <div className="dailyBar">
          <div
            style={{
              width:
                Math.min(100, Math.max(0, ((value ?? 0) / goal) * 100)) + "%",
            }}
          />
        </div>
      </div>
    );
  }
  return (
    <div className="hudDaily">
      {bar("Vitórias hoje", wins, o.daily_wins)}
      {bar("LP hoje", lp, o.daily_lp, partial)}
    </div>
  );
}

const themes = [
  ["Oceano", "#0c111b", "#f5f8ff", "#71e3c1"],
  ["Nebulosa", "#201633", "#fff2ff", "#d6a5ff"],
  ["Âmbar", "#271b15", "#fff4de", "#ffbc64"],
  ["Neve", "#edf4fc", "#162844", "#0058a6"],
];
export function Appearance({
  o,
  edit,
}: {
  o: Options;
  edit: (delta: Partial<Options>) => void;
}) {
  return (
    <>
      <section>
        <h3>Metas diárias e gráfico</h3>
        {(["daily_wins", "daily_lp"] as const).map((k) => {
          const max = k === "daily_wins" ? 100 : 2000;
          return (
            <label key={k}>
              {k === "daily_wins" ? "Vitórias por dia" : "LP por dia"}
              <input
                className="hudTarget"
                type="number"
                min={1}
                max={max}
                value={o[k]}
                onChange={(e) =>
                  edit({
                    [k]: Math.min(
                      max,
                      Math.max(1, Math.trunc(+e.target.value)),
                    ),
                  })
                }
                onFocus={(e) => e.target.select()}
              />
            </label>
          );
        })}
        <label>
          Período do gráfico
          <select
            value={o.period}
            onChange={(e) => edit({ period: +e.target.value })}
          >
            <option value={1}>24 horas</option>
            <option value={7}>7 dias</option>
            <option value={30}>30 dias</option>
          </select>
        </label>
        <p>
          Ative os widgets Metas diárias e Evolução de LP acima. As metas usam o
          saldo da fila selecionada e reiniciam à meia-noite.
        </p>
      </section>
      <section>
        <h3>Temas</h3>
        <div className="hudButtons">
          {themes.map(([label, background, foreground, color]) => (
            <button
              key={label}
              onClick={() =>
                edit({ background, foreground, color, transparent: false })
              }
              style={{ background, color: foreground, borderColor: color }}
            >
              <span
                style={{
                  background: color,
                  width: 9,
                  height: 9,
                  borderRadius: 9,
                }}
              />
              {label}
            </button>
          ))}
        </div>
        {(["background", "foreground"] as const).map((k) => (
          <label key={k}>
            {k === "background" ? "Cor de fundo" : "Cor do texto"}
            <input
              type="color"
              value={o[k]}
              onChange={(e) => edit({ [k]: e.target.value })}
            />
            {o[k]}
          </label>
        ))}
      </section>
    </>
  );
}
export function Transfer({
  o,
  update,
}: {
  o: Options;
  update: (o: Options) => void;
}) {
  const [status, report] = useState("");
  const [pending, stage] = useState<Layout | null>(null);
  const file = useRef<HTMLInputElement>(null);
  async function save() {
    try {
      if (isTauri()) {
        const name = await invoke<string>("export_overlay", { options: o });
        report("Salvo em Downloads • " + name);
      } else {
        const link = document.createElement("a");
        link.href = URL.createObjectURL(
          new Blob(
            [
              JSON.stringify({
                format: "nexus-overlay-1",
                options: o,
                positions: [],
              }),
            ],
            { type: "application/json" },
          ),
        );
        link.download = "Nexus-overlay.json";
        link.click();
        setTimeout(() => URL.revokeObjectURL(link.href), 1000);
        report("Download solicitado.");
      }
    } catch {
      report("Não foi possível salvar em Downloads.");
    }
  }
  async function load(f: File) {
    stage(null);
    try {
      if (f.size > 32768) throw Error();
      stage(parseLayout(await f.text()));
      report("");
    } catch {
      report("Arquivo de overlay inválido ou incompatível.");
    }
  }
  async function apply() {
    if (!pending) return;
    try {
      if (isTauri())
        await invoke("restore_layout", { positions: pending.positions });
      update({
        ...pending.options,
        streamer: o.streamer || pending.options.streamer,
        alias: o.streamer ? o.alias : pending.options.alias,
      });
      report("Configurações aplicadas.");
      stage(null);
    } catch {
      report("Não foi possível restaurar o layout.");
    }
  }
  return (
    <section>
      <h3>Transferir overlay</h3>
      <p>
        O arquivo JSON inclui widgets, posições, aparência, metas, exibição e
        apelido de transmissão. A importação preserva o modo Streamer se já
        estiver ativo.
      </p>
      <div className="hudButtons">
        <button onClick={save}>Exportar JSON</button>
        <button onClick={() => file.current?.click()}>Importar JSON</button>
      </div>
      <input
        ref={file}
        hidden
        type="file"
        accept=".json"
        onChange={(e) => {
          const f = e.target.files?.[0];
          e.target.value = "";
          if (f) void load(f);
        }}
      />
      {pending && (
        <>
          <p>
            Substituir os ajustes atuais por {pending.options.widgets.length}{" "}
            widgets com largura de {pending.options.width} px?
          </p>
          <div className="hudButtons">
            <button onClick={apply}>Aplicar layout</button>
            <button onClick={() => stage(null)}>Cancelar</button>
          </div>
        </>
      )}
      <small role="status">{status}</small>
    </section>
  );
}
