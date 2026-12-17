import { useState } from "react";
type Reading = [number, number];
const delta = (p: number) => (p > 0 ? "+" : "") + p + " LP";
export function LpChart({ series }: { series: Reading[] }) {
  const [days, filter] = useState(7);
  const [hover, inspect] = useState<number | null>(null);
  const start = Date.now() / 1000 - days * 86400;
  const samples = series.filter(([t]) => t >= start);
  const first = samples[0],
    last = samples.at(-1);
  const values = samples.map(([, p]) => p - (first?.[1] ?? 0));
  const low = Math.min(0, ...values),
    high = Math.max(0, ...values);
  const x = (i: number) =>
    first && last && last[0] > first[0]
      ? 12 + (576 * (samples[i][0] - first[0])) / (last[0] - first[0])
      : 12 + (576 * i) / Math.max(1, values.length - 1);
  const y = (v: number) =>
    high === low ? 64 : 114 - ((v - low) * 100) / (high - low);
  const focus = hover != null && samples[hover] ? hover : samples.length - 1;
  const stamp = (i: number) =>
    new Date(samples[i][0] * 1000).toLocaleString("pt-BR", {
      day: "2-digit",
      month: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
    });
  return (
    <section className="lp">
      <div className="tools">
        <h3>Evolução de LP</h3>
        {[1, 7, 30].map((d) => (
          <button
            key={d}
            className={days === d ? "active" : ""}
            aria-pressed={days === d}
            onClick={() => {
              filter(d);
              inspect(null);
            }}
          >
            {d === 1 ? "24 h" : d + " dias"}
          </button>
        ))}
      </div>
      {samples.length < 2 ? (
        <p>
          Aguardando duas leituras neste período. O gráfico começa a registrar
          na versão 0.4.0.
        </p>
      ) : (
        <>
          <div className="chartValue">
            <b>{delta(values[focus])}</b>
            <small>{stamp(focus)} · desde a primeira leitura do período</small>
          </div>
          <svg
            viewBox="0 0 600 130"
            role="img"
            aria-label={"Saldo no período " + delta(values.at(-1)!)}
            onPointerLeave={() => inspect(null)}
            onPointerMove={(e) => {
              const bounds = e.currentTarget.getBoundingClientRect();
              const px = ((e.clientX - bounds.left) * 600) / bounds.width;
              inspect(
                samples.reduce(
                  (best, _, i) =>
                    Math.abs(x(i) - px) < Math.abs(x(best) - px) ? i : best,
                  0,
                ),
              );
            }}
          >
            <defs>
              <linearGradient id="lpFill" x2="0" y2="1">
                <stop stopColor="#71e3c1" stopOpacity=".25" />
                <stop offset="1" stopColor="#71e3c1" stopOpacity="0" />
              </linearGradient>
            </defs>
            <path
              stroke="#435469"
              strokeDasharray="4 5"
              d={`M12 ${y(0)}H588`}
            />
            <polygon
              fill="url(#lpFill)"
              points={
                "12,128 " +
                values.map((v, i) => x(i) + "," + y(v)).join(" ") +
                " 588,128"
              }
            />
            <polyline
              fill="none"
              stroke="#71e3c1"
              strokeWidth="2.5"
              strokeLinejoin="round"
              points={values.map((v, i) => x(i) + "," + y(v)).join(" ")}
            />
            {values.map((v, i) => (
              <circle
                key={i}
                cx={x(i)}
                cy={y(v)}
                r={focus === i ? 5 : 2}
                fill={focus === i ? "white" : "#71e3c1"}
              >
                <title>
                  {stamp(i)} · {delta(v)}
                </title>
              </circle>
            ))}
          </svg>
          <div className="chartDates">
            <small>{stamp(0)}</small>
            <small>{stamp(samples.length - 1)}</small>
          </div>
        </>
      )}
    </section>
  );
}
