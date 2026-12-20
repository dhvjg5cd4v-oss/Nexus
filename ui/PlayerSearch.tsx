import { useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Search,
  Star,
  History,
  ChevronDown,
  ArrowLeft,
  Globe,
  UserRound,
  Trophy,
  ChartNoAxesColumn,
  Users,
  Clock3,
} from "lucide-react";
import { tiers } from "./Progress";
import { playedAt } from "./MatchReport";
import "./search.css";

type Score = {
  champion: number | null;
  win: boolean | null;
  role: string | null;
  kda: number[] | null;
  cs: number | null;
  vision: number | null;
  damage: number | null;
  items: (number | null)[];
};
type Match = {
  id: number;
  date: number | null;
  seconds: number | null;
  queue: number | null;
  mode: string | null;
  player: Score;
};
type Member = { team: number | null; name: string | null; player: Score };
type Rank = {
  tier: string | null;
  division: string | null;
  lp: number | null;
  wins: number | null;
  losses: number | null;
};
type Player = {
  name: string;
  level: number | null;
  icon: number | null;
  ranks: (Rank | null)[];
  games: Match[];
  complete: boolean;
  historyNote?: string | null;
};
type Props = {
  sim: boolean;
  online: boolean;
  profile: number;
  streamer: boolean;
  version: string;
  champ: (id: number) => { id: string; name: string } | undefined;
};
const queues: Record<number, string> = {
  420: "Solo/Duo",
  440: "Flex",
  400: "Normal",
  430: "Normal",
  450: "ARAM",
  490: "Partida rápida",
  700: "Clash",
};
const number = (n: number | null | undefined, digits = 0) =>
  n == null
    ? "—"
    : n.toLocaleString("pt-BR", { maximumFractionDigits: digits });
const pct = (w: number | null, l: number | null) =>
  w != null && l != null && w + l ? number((100 * w) / (w + l)) + "%" : "—";
const mean = (vals: (number | null)[]) => {
  const a = vals.filter((v) => v != null);
  return a.length ? a.reduce((s, v) => s + v, 0) / a.length : null;
};
const clock = (s: number | null) =>
  s ? Math.floor(s / 60) + ":" + String(s % 60).padStart(2, "0") : "—";
const mode = (g: Match) => queues[g.queue ?? 0] || g.mode || "Outra fila";
const errorText = (e: unknown) =>
  typeof e === "string" ? e : "O cliente não respondeu. Tente novamente.";
const keyOf = (s: string) => s.toLowerCase();
const demos = [
  "Lótus Azul",
  "Aurora",
  "Neblina",
  "Vento Sul",
  "Prisma",
  "Orvalho",
  "Trovão",
  "Luar",
  "Ametista",
  "Boreal",
].map((x) => x + "#BR1");
function demoScore(i: number): Score {
  return {
    champion: [103, 99, 22, 64, 86, 12, 67, 157, 89, 81][i % 10],
    win: i % 4 !== 1,
    role: ["Mid", "Sup", "ADC", "Jungle", "Top"][i % 5],
    kda: [5 + (i % 8), 2 + (i % 4), 9 + (i % 6)],
    damage: 16780 + i * 1105,
    cs: 120 + i * 5,
    vision: 12 + i,
    items: [1056, 3020, 3089, 3157, 3135, null, 3340],
  };
}
function demoPlayer(id: string): Player {
  const offset = demos.findIndex((x) => keyOf(x) === keyOf(id));
  if (offset < 0)
    throw "Na simulação, use o exemplo Lótus Azul#BR1 ou um dos participantes da partida.";
  return {
    name: demos[offset],
    icon: 29 + offset,
    level: 262 + offset,
    complete: true,
    ranks: [
      { tier: "DIAMOND", division: "II", lp: 64, wins: 89, losses: 72 },
      { tier: "PLATINUM", division: "I", lp: 37, wins: 12, losses: 9 },
    ],
    games: Array.from({ length: 20 }, (_, i) => ({
      id: i + 1,
      queue: [420, 420, 440, 450][i % 4],
      mode: null,
      date: Date.now() - (i + 1) * 5400000,
      seconds: 1534 + 24 * i,
      player: demoScore(i + offset),
    })),
  };
}
function demoTeams(g: Match, name: string) {
  const others = demos.filter((n) => n !== name);
  return [name, ...others].map((n, i) => ({
    name: n,
    team: i < 5 ? 100 : 200,
    player: i
      ? { ...demoScore(i), win: i < 5 ? g.player.win : !g.player.win }
      : g.player,
  }));
}
function useNames(key: string, sim: boolean) {
  const [names, set] = useState<string[]>(() => {
    if (!sim)
      try {
        const value = JSON.parse(localStorage.getItem(key) || "[]");
        if (Array.isArray(value))
          return value.filter((n) => typeof n === "string");
      } catch {}
    return [];
  });
  return [
    names,
    (values: string[]) => {
      set(values);
      if (!sim)
        try {
          localStorage.setItem(key, JSON.stringify(values));
        } catch {}
    },
  ] as const;
}
export function PlayerSearch({
  sim,
  online,
  profile,
  streamer,
  version,
  champ,
}: Props) {
  const [input, type] = useState(""),
    [region, setRegion] = useState(sim ? "BR" : ""),
    [result, set] = useState<Player | null>(null);
  const [busy, wait] = useState(false),
    [error, fail] = useState(""),
    [filter, choose] = useState("all");
  const [open, expand] = useState<number | null>(null),
    [boards, cache] = useState<Record<number, Member[]>>({}),
    [detailError, problem] = useState("");
  const [itemNames, setItemNames] = useState<Record<number, string>>({});
  const [previous, back] = useState<string[]>([]);
  const [recent, saveRecent] = useNames(
      "nexus.recent." + profile,
      sim || streamer,
    ),
    [favorites, saveStars] = useNames(
      "nexus.favorites." + profile,
      sim || streamer,
    );
  const serial = useRef(0);
  const connected = online || sim;
  const cdn =
    version && version !== "erro"
      ? "https://ddragon.leagueoflegends.com/cdn/" + version + "/img/"
      : "";
  useEffect(() => {
    let mounted = true;
    if (online && !sim)
      invoke<string | null>("player_search", { query: "region" })
        .then((r) => {
          if (mounted) setRegion(r || "");
        })
        .catch(() => {});
    return () => {
      serial.current++;
      mounted = false;
    };
  }, []);
  const loadItems =
    open !== null && !!cdn && Object.keys(itemNames).length === 0;
  useEffect(() => {
    if (!loadItems) return;
    const controller = new AbortController();
    fetch(
      "https://ddragon.leagueoflegends.com/cdn/" +
        version +
        "/data/pt_BR/item.json",
      { signal: controller.signal },
    )
      .then((r) => r.json())
      .then(({ data }) => {
        const names: Record<number, string> = {};
        for (const [id, item] of Object.entries<{ name: string }>(data)) {
          if (typeof item.name === "string") names[+id] = item.name;
        }
        if (!controller.signal.aborted) setItemNames(names);
      })
      .catch(() => {});
    return () => controller.abort();
  }, [loadItems, version]);
  async function lookup(value: string, returning = false) {
    const id = value.trim().replace(/\s*#\s*/u, "#");
    if (!connected || busy) return;
    if (!/^[^#]{3,16}#[\p{L}\p{N}]{3,5}$/u.test(id)) {
      fail("Informe o Riot ID completo, por exemplo Lótus Azul#BR1.");
      return;
    }
    const token = ++serial.current;
    wait(true);
    fail("");
    type(id);
    expand(null);
    try {
      const player = sim
        ? demoPlayer(id)
        : await invoke<Player>("player_search", { query: { player: id } });
      if (token !== serial.current) return;
      if (returning) back(previous.slice(0, -1));
      else if (result && result.name !== player.name)
        back([...previous.slice(-9), result.name]);
      set(player);
      type(player.name);
      choose("all");
      cache({});
      if (!streamer)
        saveRecent(
          [
            player.name,
            ...recent.filter((x) => keyOf(x) !== keyOf(player.name)),
          ].slice(0, 8),
        );
      window.scrollTo(0, 0);
    } catch (e) {
      if (token === serial.current) fail(errorText(e));
    } finally {
      if (token === serial.current) wait(false);
    }
  }
  async function details(g: Match) {
    const token = ++serial.current;
    problem("");
    if (open === g.id) {
      expand(null);
      return;
    }
    expand(g.id);
    if (boards[g.id]) return;
    try {
      const members = sim
        ? demoTeams(g, result!.name)
        : await invoke<Member[]>("player_search", { query: { match: g.id } });
      if (token === serial.current)
        cache((old) => ({ ...old, [g.id]: members }));
    } catch (e) {
      if (token === serial.current) problem(errorText(e));
    }
  }
  function icon(id: number | null) {
    const c = id ? champ(id) : null;
    return (
      <span className="champIcon" title={c?.name}>
        {id ? "#" + id : "—"}
        {c && cdn && (
          <img
            key={c.id + cdn}
            alt={c.name}
            src={cdn + "champion/" + c.id + ".png"}
            onError={(e) => (e.currentTarget.hidden = true)}
          />
        )}
      </span>
    );
  }
  function items(p: Score) {
    return (
      <div className="itemStrip">
        {p.items.map((id, i) =>
          id && cdn ? (
            <span key={i + "-" + id} title={itemNames[id] || "Item " + id}>
              <img
                alt={itemNames[id] || "Item " + id}
                title={itemNames[id] || "Item " + id}
                src={cdn + "item/" + id + ".png"}
                onError={(e) => (e.currentTarget.hidden = true)}
              />
              {id}
            </span>
          ) : (
            <span key={i}>{id || ""}</span>
          ),
        )}
      </div>
    );
  }
  const games =
    result?.games.filter(
      (g) => filter === "all" || String(g.queue) === filter,
    ) ?? [];
  const wins = games.filter((g) => g.player.win).length;
  const streak = games.findIndex((g) => g.player.win !== games[0]?.player.win);
  const byChampion = new Map<number, { n: number; w: number }>(),
    byRole = new Map<string, number>();
  for (const { player: p } of games) {
    if (p.champion) {
      const a = byChampion.get(p.champion) ?? { n: 0, w: 0 };
      a.n++;
      a.w += Number(p.win);
      byChampion.set(p.champion, a);
    }
    if (p.role) byRole.set(p.role, (byRole.get(p.role) ?? 0) + 1);
  }
  const kdas = games.flatMap((g) => (g.player.kda ? [g.player.kda] : []));
  const kda = mean(kdas.map(([k, d, a]) => (k + a) / Math.max(d, 1)));
  const cs = mean(
    games.map((g) =>
      g.seconds && g.player.cs != null ? (g.player.cs * 60) / g.seconds : null,
    ),
  );
  const starred =
    result && favorites.some((x) => keyOf(x) === keyOf(result.name));
  const buttons = (names: string[]) =>
    names.map((n) => (
      <button key={n} disabled={!connected || busy} onClick={() => lookup(n)}>
        {n}
      </button>
    ));
  return (
    <div className="lookup">
      <section className="finder">
        <form
          onSubmit={(e) => {
            e.preventDefault();
            lookup(input);
          }}
        >
          <span title="Servidor da conta conectada">
            <Globe size={16} />
            {region || "Servidor do cliente"}
          </span>
          <input
            aria-label="Riot ID"
            placeholder="Nome#TAG"
            value={input}
            maxLength={32}
            autoComplete="off"
            onChange={(e) => type(e.target.value)}
          />
          <button disabled={!connected || busy} className="find">
            <Search size={16} />
            {busy ? "Buscando…" : "Buscar"}
          </button>
        </form>
        {!connected && (
          <p>Abra o League of Legends e entre na sua conta para pesquisar.</p>
        )}
        {sim && (
          <div className="suggest">Dados simulados · {buttons([demos[0]])}</div>
        )}
        {streamer && (
          <small>
            Modo Streamer ativo. As listas estão ocultas. A pesquisa mostra os
            nomes públicos na tela.
          </small>
        )}
        {error && <p role="alert">{error}</p>}
        {!streamer && !!favorites.length && (
          <div className="suggest">
            <Star size={15} />
            Favoritos {buttons(favorites)}
          </div>
        )}
        {!streamer && !!recent.length && (
          <div className="suggest">
            <History size={15} />
            Recentes {buttons(recent)}
            <button onClick={() => saveRecent([])}>Limpar</button>
          </div>
        )}
      </section>
      {!result && !busy && (
        <section className="searchWelcome">
          <Users size={30} />
          <h3>Encontre um jogador</h3>
          <p>
            Digite o nome e a tag para consultar o perfil, as ranqueadas e até
            20 partidas no servidor do seu cliente.
          </p>
        </section>
      )}
      {result && !busy && (
        <>
          {!!previous.length && (
            <button
              className="backPlayer"
              onClick={() => lookup(previous.at(-1)!, true)}
            >
              <ArrowLeft size={15} />
              Voltar para {previous.at(-1)}
            </button>
          )}
          <section className="searchProfile">
            <div className="foundName">
              {result.icon != null && cdn ? (
                <img
                  alt=""
                  src={cdn + "profileicon/" + result.icon + ".png"}
                  onError={(e) => (e.currentTarget.hidden = true)}
                />
              ) : (
                <UserRound />
              )}
              <div>
                <b>{result.name}</b>
                <small>
                  Nível {result.level ?? "—"} ·{" "}
                  {region || "Servidor do cliente"}
                </small>
              </div>
              {!streamer && (
                <button
                  aria-label={
                    starred
                      ? "Remover dos favoritos"
                      : "Adicionar aos favoritos"
                  }
                  aria-pressed={!!starred}
                  onClick={() =>
                    saveStars(
                      starred
                        ? favorites.filter(
                            (x) => keyOf(x) !== keyOf(result.name),
                          )
                        : [result.name, ...favorites],
                    )
                  }
                >
                  <Star size={17} fill={starred ? "currentColor" : "none"} />
                </button>
              )}
            </div>
            {result.ranks.map((r, i) => (
              <div className="foundRank" key={i}>
                <small>
                  <Trophy size={14} />
                  {i ? "Flex" : "Solo/Duo"}
                </small>
                <b>
                  {r?.tier ? tiers[r.tier] || r.tier : "Indisponível"}{" "}
                  {r?.division && ["IV", "III", "II", "I"].includes(r.division)
                    ? r.division
                    : ""}{" "}
                  {r?.lp != null &&
                  r.tier &&
                  !["NONE", "UNRANKED"].includes(r.tier)
                    ? "· " + r.lp + " LP"
                    : ""}
                </b>
                {r && r.tier && !["NONE", "UNRANKED"].includes(r.tier) && (
                  <small>
                    {r.wins ?? "—"}V ·{" "}
                    {r.losses == null
                      ? "Derrotas não confirmadas"
                      : r.losses + "D · " + pct(r.wins, r.losses)}
                  </small>
                )}
              </div>
            ))}
          </section>
          <section>
            <h3>
              <ChartNoAxesColumn size={18} />
              Desempenho recente
              <select
                aria-label="Filtrar partidas"
                value={filter}
                onChange={(e) => {
                  choose(e.target.value);
                  expand(null);
                }}
              >
                <option value="all">Todas as filas</option>
                {Array.from(new Set(result.games.map((g) => g.queue))).map(
                  (id) => (
                    <option key={String(id)} value={String(id)}>
                      {mode(result.games.find((g) => g.queue === id)!)}
                    </option>
                  ),
                )}
              </select>
            </h3>
            {!result.complete && (
              <div className="historyNotice" role="status">
                {result.historyNote ||
                  "Histórico parcial ou indisponível no cliente."}
                <button disabled={busy} onClick={() => lookup(result.name)}>
                  Tentar novamente
                </button>
              </div>
            )}
            {!games.length ? (
              result.complete && (
                <small>O cliente não retornou partidas nesta seleção.</small>
              )
            ) : (
              <>
                <div className="searchMetrics">
                  {[
                    ["Placar", wins + "V · " + (games.length - wins) + "D"],
                    ["Vitórias", pct(wins, games.length - wins)],
                    [
                      "Sequência",
                      (streak < 0 ? games.length : streak) +
                        (games[0].player.win ? "V" : "D"),
                    ],
                    ["KDA médio", number(kda, 2)],
                    ["CS/min", number(cs, 1)],
                    [
                      "Dano médio",
                      number(mean(games.map((g) => g.player.damage))),
                    ],
                  ].map(([k, v]) => (
                    <div key={k}>
                      <small>{k}</small>
                      <b>{v}</b>
                    </div>
                  ))}
                </div>
                <div className="searchTrends">
                  <div>
                    <small>Mais jogados</small>
                    {Array.from(byChampion)
                      .sort((a, b) => b[1].n - a[1].n)
                      .slice(0, 5)
                      .map(([id, { w, n }]) => (
                        <div key={id}>
                          {icon(id)}
                          <b>{champ(id)?.name || "#" + id}</b>
                          <span>
                            {w}V · {n - w}D
                          </span>
                          {pct(w, n - w)}
                        </div>
                      ))}
                  </div>
                  <div>
                    <small>Rotas identificadas</small>
                    {byRole.size === 0 && (
                      <p>Rota não informada pelo cliente.</p>
                    )}
                    {Array.from(byRole)
                      .sort((a, b) => b[1] - a[1])
                      .map(([role, n]) => (
                        <div key={role}>
                          {role}
                          <meter min="0" max={games.length} value={n} />
                          {n}
                        </div>
                      ))}
                  </div>
                </div>
              </>
            )}
          </section>
          {!!games.length && (
            <section>
              <h3>
                <Clock3 size={17} />
                Partidas recentes · {games.length}
              </h3>
              {games.map((g) => {
                const p = g.player;
                const members = boards[g.id];
                return (
                  <div className="lookupGame" key={g.id}>
                    <button
                      disabled={busy}
                      aria-expanded={open === g.id}
                      onClick={() => details(g)}
                    >
                      {icon(p.champion)}
                      <div>
                        <b>{champ(p.champion ?? 0)?.name || mode(g)}</b>
                        <small>
                          {mode(g)} · {clock(g.seconds)}
                        </small>
                      </div>
                      <span className={p.win ? "won" : "lost"}>
                        {p.win ? "Vitória" : "Derrota"}
                      </span>
                      <b>{p.kda?.join(" / ") ?? "—"}</b>
                      <time>{playedAt(g.date)}</time>
                      <ChevronDown size={15} />
                    </button>
                    {open === g.id && (
                      <div className="board">
                        <div className="ownBuild">Itens finais {items(p)}</div>
                        {detailError ? (
                          <p role="alert">{detailError}</p>
                        ) : !members ? (
                          <p>Carregando participantes…</p>
                        ) : (
                          <>
                            {members.length < 10 && (
                              <small>
                                O cliente retornou {members.length}{" "}
                                {members.length === 1
                                  ? "participante"
                                  : "participantes"}
                                .
                              </small>
                            )}
                            {Array.from(new Set(members.map((m) => m.team)))
                              .sort()
                              .map((team) => (
                                <div key={String(team)} className="team">
                                  <b>
                                    {team === 100
                                      ? "Equipe azul"
                                      : team === 200
                                        ? "Equipe vermelha"
                                        : "Equipe " + (team ?? "—")}
                                  </b>
                                  {members
                                    .filter((m) => m.team === team)
                                    .map(({ name, player: r }, i) => (
                                      <div key={i} className="member">
                                        {icon(r.champion)}
                                        <button
                                          disabled={
                                            !name || result.name === name
                                          }
                                          onClick={() => name && lookup(name)}
                                        >
                                          <span>
                                            {name || "Nome indisponível"}
                                            <small>
                                              {champ(r.champion ?? 0)?.name ||
                                                "#" + (r.champion ?? "—")}
                                            </small>
                                          </span>
                                        </button>
                                        <span>{r.kda?.join("/") ?? "—"}</span>
                                        {items(r)}
                                        <span>{number(r.damage)} dano</span>
                                        <span>{r.cs ?? "—"} CS</span>
                                        <span>{r.vision ?? "—"} visão</span>
                                      </div>
                                    ))}
                                </div>
                              ))}
                          </>
                        )}
                      </div>
                    )}
                  </div>
                );
              })}
            </section>
          )}
        </>
      )}
    </div>
  );
}
