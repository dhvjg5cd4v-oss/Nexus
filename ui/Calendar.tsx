import { useState } from "react";
import {
  ChevronLeft,
  ChevronRight,
  ArrowUpRight,
  ArrowDownRight,
  CalendarDays,
} from "lucide-react";
import {
  active,
  calendarDays,
  monthStart,
  shift,
  weekStart,
  rankName,
  sessions,
  sumDays,
  type Day,
  type Step,
} from "./calendarMath";
import "./calendar.css";

const short = (date: string) => date.slice(5).split("-").reverse().join("/");
const color = (n: number | null) =>
  n == null || !n ? "" : n > 0 ? "calPlus" : "calMinus";
const lp = (n: number | null, partial: boolean) =>
  n == null ? "—" : (n > 0 ? "+" : "") + n + " LP" + (partial ? "*" : "");
function duration(seconds: number | null, partial: boolean) {
  if (seconds == null) return "—";
  const minutes = Math.floor(seconds / 60);
  return (
    (minutes >= 60 ? Math.floor(minutes / 60) + "h " : "") +
    (minutes % 60) +
    "min" +
    (partial ? "*" : "")
  );
}
const score = (d: { wins: number; losses: number }) =>
  d.wins + "V · " + d.losses + "D";
export function Calendar({
  days,
  steps,
  partial,
}: {
  days: Day[];
  steps: Step[];
  partial: boolean;
}) {
  const today = days[0]?.date ?? new Date().toLocaleDateString("sv-SE");
  const [choice, choose] = useState<string | null>(null);
  const date = choice ?? today,
    first = monthStart(date),
    month = first.slice(0, 7);
  const start = weekStart(date),
    end = shift(start, 6);
  const rows = days.filter((d) => d.date.startsWith(month) && active(d));
  const changes = steps.filter((s) => s.stamp.startsWith(month));
  const totals = sumDays(rows),
    week = sumDays(days.filter((d) => d.date >= start && d.date <= end));
  const selected = rows.find((d) => d.date === date);
  const title = new Date(first).toLocaleDateString("pt-BR", {
    month: "long",
    year: "numeric",
    timeZone: "UTC",
  });
  function move(n: number) {
    const target = monthStart(first, n);
    choose(
      target === monthStart(today)
        ? null
        : (days.find((d) => d.date.startsWith(target.slice(0, 7)) && active(d))
            ?.date ?? target),
    );
  }
  return (
    <section className="cal">
      <div className="calHead">
        <h3>
          <CalendarDays size={18} />
          {title[0].toUpperCase() + title.slice(1)}
        </h3>
        <button onClick={() => choose(null)}>Hoje</button>
        <button
          aria-label="Mês anterior"
          disabled={first <= monthStart(today, -11)}
          onClick={() => move(-1)}
        >
          <ChevronLeft size={16} />
        </button>
        <button
          aria-label="Próximo mês"
          disabled={first >= monthStart(today)}
          onClick={() => move(1)}
        >
          <ChevronRight size={16} />
        </button>
      </div>
      <div className="calSummary">
        <div>
          <small>Saldo do mês</small>
          <strong className={color(totals.delta)}>
            {lp(totals.delta, totals.partial)}
          </strong>
          <small>{score(totals)}</small>
        </div>
        <div>
          <small>Semana selecionada</small>
          <strong className={color(week.delta)}>
            {lp(week.delta, week.partial)}
          </strong>
          <small>
            {short(start)} a {short(end)} · {score(week)} ·{" "}
            {duration(week.seconds, week.partialTime)}
          </small>
        </div>
        <div>
          <small>Tempo no mês</small>
          <strong>{duration(totals.seconds, totals.partialTime)}</strong>
          <small>{totals.wins + totals.losses} partidas</small>
        </div>
      </div>
      <div className="calGrid">
        {["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"].map((d) => (
          <small key={d}>{d}</small>
        ))}
        {calendarDays(date).map((key, i) => {
          const d = rows.find((x) => x.date === key);
          return (
            <button
              key={key}
              style={
                !i
                  ? {
                      gridColumnStart:
                        ((new Date(first).getUTCDay() + 6) % 7) + 1,
                    }
                  : undefined
              }
              disabled={key > today}
              aria-pressed={key === date}
              aria-current={key === today ? "date" : undefined}
              className={color(d?.delta ?? null)}
              onClick={() => choose(key)}
            >
              <span>{+key.slice(-2)}</span>
              {d && (
                <>
                  <b>{lp(d.delta, d.partial_lp)}</b>
                  <small>{score(d)}</small>
                </>
              )}
            </button>
          );
        })}
      </div>
      <div className="calFocus">
        <b>
          {short(date)}
          {date === today ? " · Hoje" : ""}
        </b>
        {selected ? (
          <>
            <b className={color(selected.delta)}>
              {lp(selected.delta, selected.partial_lp)}
            </b>
            <span>{score(selected)}</span>
            {!!(selected.wins + selected.losses) && (
              <span>
                {Math.round(
                  (100 * selected.wins) / (selected.wins + selected.losses),
                )}
                % de vitórias
              </span>
            )}
            <span>
              {duration(
                selected.seconds,
                selected.timed < selected.wins + selected.losses,
              )}
            </span>
          </>
        ) : (
          <span>Sem registros neste dia</span>
        )}
      </div>
      <small>
        Dia local de término · Verde indica ganho de LP e vermelho indica perda.
        * Total parcial. Um traço indica dados ausentes.
      </small>
      {partial && <small>Histórico parcial ou indisponível no cliente.</small>}
      <div className="calSessions">
        {sessions(rows).map((d, i) => (
          <div key={i}>
            <small>{i ? "Pior sessão do mês" : "Melhor sessão do mês"}</small>
            {d ? (
              <button onClick={() => choose(d.date)}>
                <b>{short(d.date)}</b>
                <span>{score(d)}</span>
                <b className={color(d.delta)}>{lp(d.delta, false)}</b>
              </button>
            ) : (
              <span>Sem saldo completo</span>
            )}
          </div>
        ))}
      </div>
      <small>
        Cada sessão reúne as partidas de um dia. Só entram na comparação dias
        com saldo completo.
      </small>
      <h3>Mudanças de elo</h3>
      {changes.length ? (
        changes.map(({ stamp, before, after }, i) => (
          <div key={i} className="calStep">
            <span>
              {short(stamp.slice(0, 10))} · {stamp.slice(11, 16)}
            </span>
            {after > before ? (
              <b className="calPlus">
                <ArrowUpRight size={16} />
                Promoção
              </b>
            ) : (
              <b className="calMinus">
                <ArrowDownRight size={16} />
                Rebaixamento
              </b>
            )}
            <span>
              {rankName(before)} → {rankName(after)}
            </span>
          </div>
        ))
      ) : (
        <small>Nenhuma mudança registrada neste mês.</small>
      )}
      <small>
        Horário da leitura do elo pelo Nexus. O registro começa na versão 1.4.0.
      </small>
    </section>
  );
}
