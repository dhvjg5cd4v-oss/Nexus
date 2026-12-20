export type Day = {
  date: string;
  wins: number;
  losses: number;
  delta: number | null;
  partial_lp: boolean;
  seconds: number | null;
  timed: number;
};
export type Step = { stamp: string; before: number; after: number };
// Dates from SQLite already represent local days. UTC arithmetic avoids DST shifts.
const iso = (d: Date) => d.toISOString().slice(0, 10);
export function shift(date: string, days: number) {
  const d = new Date(date);
  d.setUTCDate(d.getUTCDate() + days);
  return iso(d);
}
export function monthStart(date: string, offset = 0) {
  const d = new Date(date.slice(0, 7) + "-01");
  d.setUTCMonth(d.getUTCMonth() + offset);
  return iso(d);
}
export function weekStart(date: string) {
  return shift(date, -((new Date(date).getUTCDay() + 6) % 7));
}
export function calendarDays(date: string) {
  const first = monthStart(date),
    next = monthStart(date, 1);
  return Array.from({ length: Number(shift(next, -1).slice(-2)) }, (_, i) =>
    shift(first, i),
  );
}
export const active = (d: Day) => !!(d.wins + d.losses || d.delta);
export function sumDays(rows: Day[]) {
  let wins = 0,
    losses = 0,
    seconds = 0,
    timed = 0,
    points = 0,
    known = 0,
    partial = false;
  for (const d of rows.filter(active)) {
    wins += d.wins;
    losses += d.losses;
    seconds += d.seconds ?? 0;
    timed += d.timed;
    if (d.delta != null) {
      points += d.delta;
      known++;
    }
    partial ||= d.partial_lp || d.delta == null;
  }
  return {
    wins,
    losses,
    seconds: timed ? seconds : null,
    partialTime: timed < wins + losses,
    delta: known ? points : null,
    partial,
  };
}
export function sessions(rows: Day[]) {
  const sorted = rows
    .filter((d) => d.wins + d.losses > 0 && d.delta != null && !d.partial_lp)
    .sort((a, b) => b.delta! - a.delta!);
  return [sorted[0], sorted.at(-1)];
}
export function rankName(n: number) {
  if (n >= 28) return ["Mestre", "Grão-Mestre", "Desafiante"][n - 28];
  return (
    ["Ferro", "Bronze", "Prata", "Ouro", "Platina", "Esmeralda", "Diamante"][
      Math.floor(n / 4)
    ] +
    " " +
    ["IV", "III", "II", "I"][n % 4]
  );
}
