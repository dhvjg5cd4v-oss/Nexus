export const widgets = {
  profile: "Perfil",
  rank: "Elo e LP",
  history: "Últimos 10",
  streak: "Winstreak",
  session: "Sessão diária",
  goal: "Meta",
  live: "Partida ao vivo",
  chart: "Evolução de LP",
  daily: "Metas diárias",
};
export const defaultOverlay = {
  mode: "manual",
  detached: [] as string[],
  daily_wins: 3,
  daily_lp: 50,
  period: 7,
  background: "#0c111b",
  foreground: "#f5f8ff",
  width: 360,
  font: 14,
  opacity: 94,
  color: "#71e3c1",
  transparent: false,
  locked: false,
  passthrough: false,
  streamer: false,
  alias: "",
  widgets: Object.keys(widgets),
};
export type Options = typeof defaultOverlay;
export type Layout = {
  format: string;
  options: Options;
  positions: ([number, number] | null)[];
};
export function parseLayout(raw: string): Layout {
  const x = JSON.parse(raw);
  const o = x?.options;
  const inRange = (v: number, lo: number, hi: number) =>
    Number.isInteger(v) && v >= lo && v <= hi;
  const ids = (v: unknown) =>
    Array.isArray(v) &&
    v.length <= 9 &&
    new Set(v).size === v.length &&
    v.every((id) => typeof id === "string" && Object.hasOwn(widgets, id));
  if (
    x?.format !== "nexus-overlay-1" ||
    !o ||
    Object.keys(o).length !== Object.keys(defaultOverlay).length ||
    !Object.keys(defaultOverlay).every(
      (k) =>
        Object.hasOwn(o, k) &&
        typeof o[k] === typeof defaultOverlay[k as keyof Options],
    ) ||
    !ids(o.widgets) ||
    !o.widgets.length ||
    !ids(o.detached) ||
    ![o.color, o.background, o.foreground].every((v) =>
      /^#[0-9a-f]{6}$/i.test(v),
    ) ||
    !inRange(o.width, 280, 520) ||
    !inRange(o.font, 12, 19) ||
    !inRange(o.opacity, 0, 100) ||
    !inRange(o.daily_wins, 1, 100) ||
    !inRange(o.daily_lp, 1, 2000) ||
    ![1, 7, 30].includes(o.period) ||
    !["manual", "always", "game", "outside", "selection"].includes(o.mode) ||
    o.alias.length > 28 ||
    !Array.isArray(x.positions) ||
    x.positions.length > 10 ||
    !x.positions.every(
      (p: unknown) =>
        p === null ||
        (Array.isArray(p) &&
          p.length === 2 &&
          p.every((n) => inRange(n, -2147483648, 2147483647))),
    )
  )
    throw Error("Arquivo de overlay inválido.");
  return { format: x.format, options: o, positions: x.positions };
}
export function trend(
  series: [number, number][],
  period: number,
  now = Date.now() / 1000,
) {
  const rows = series.filter(([t]) => t >= now - period * 86400 && t <= now);
  if (rows.length < 2) return null;
  const [start, base] = rows[0],
    [end, last] = rows.at(-1)!;
  const values = rows.map((r) => r[1]);
  const min = Math.min(...values),
    max = Math.max(...values);
  const y = (p: number) =>
    min === max ? 24 : 44 - (40 * (p - min)) / (max - min);
  return {
    delta: last - base,
    baseline: y(base),
    points: rows
      .map(
        ([t, p], i) =>
          (end === start
            ? i / (rows.length - 1)
            : (t - start) / (end - start)) *
            300 +
          "," +
          y(p),
      )
      .join(" "),
  };
}
