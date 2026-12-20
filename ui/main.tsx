import { Advisor, preview, type Draft } from "./Advisor";
import { useState, useEffect, useMemo, useRef } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { enable, disable, isEnabled } from "@tauri-apps/plugin-autostart";
import {
  Search,
  Bell,
  UserRound,
  Monitor,
  BookOpen,
  Timer,
  PanelsTopLeft,
  CircleCheck,
  ChevronRight,
  ArrowRight,
  Sparkles,
  Palette,
  LayoutGrid,
  TrendingUp,
  Zap,
  Route,
  Activity,
  Settings,
  Ban,
  Crosshair,
  MapPin,
  ArrowUp,
  Trash2,
  Radio,
  FlaskConical,
} from "lucide-react";
import "./style.css";
import { Updates, appVersion } from "./Updates";
import { Progress, LiveStats, sample, compact, type Stats } from "./Progress";
import { Loadout, demoPages, type Profile } from "./Loadout";
import {
  Customization,
  OverlayWindow,
  defaultOverlay,
  type Options,
} from "./Overlay";
import { PlayerSearch } from "./PlayerSearch";
import { Today } from "./Today";
import "./shell.css";
import crest from "./crest.svg";
const desktop = isTauri(),
  cdn = "https://ddragon.leagueoflegends.com",
  pages = [
    "Dashboard",
    "Script",
    "Progresso",
    "Pesquisa",
    "Personalização",
    "Configurações",
  ],
  icons = [LayoutGrid, Route, TrendingUp, Search, Palette, Settings];
const roles = {
  top: "Top",
  jungle: "Jungle",
  middle: "Mid",
  bottom: "ADC",
  utility: "Sup",
};
const phases: Record<string, string> = {
  None: "Fora da fila",
  Lobby: "No saguão",
  Matchmaking: "Na fila",
  ReadyCheck: "Partida encontrada",
  ChampSelect: "Seleção de campeões",
  InProgress: "Em partida",
  EndOfGame: "Fim de partida",
};
const autos = {
  accept: ["Auto Accept", "Aceitar a partida encontrada"],

  auto_runes: ["Auto Runas", "Ativar a página salva no Script"],
  auto_spells: ["Auto Spells", "Aplicar os feitiços D e F do Script"],
  pre_pick: ["Pré-pick", "Mostrar intenção durante o planejamento"],
  auto_ban: ["Auto Ban", "Banir no seu turno e respeitar intenções aliadas"],
  auto_pick: [
    "Auto Pick",
    "Confirmar o primeiro campeão disponível no seu turno",
  ],
};
const alerts = {
  ready: "Partida encontrada",
  select: "Início da seleção de campeões",
  pick: "Seu turno de pick",
  end: "Fim da partida",
};
type Config = {
  profile_id: number;
  notifications: Record<keyof typeof alerts, boolean>;
  overlay: Options;
  reviewed: string;
  accept: boolean;

  pre_pick: boolean;
  auto_ban: boolean;
  auto_pick: boolean;
  bans: Record<string, number[]>;
  delay: number;
  pick_delay: number;
  ban_delay: number;
  auto_runes: boolean;
  auto_spells: boolean;
  profiles: Record<string, Profile>;
  folder: string;
  roles: Record<string, number[]>;
};
type Champ = {
  id: string;
  key: string;
  name: string;
  title: string;
  tags: string[];
};

type Logs = [string, string][];
const defaults: Config = {
  profile_id: 0,
  notifications: { ready: false, select: false, pick: false, end: false },
  overlay: defaultOverlay,
  reviewed: "",
  accept: false,

  pre_pick: false,
  auto_ban: false,
  auto_pick: false,
  bans: {},
  folder: "",
  delay: 0,
  pick_delay: 0,
  ban_delay: 0,
  auto_runes: false,
  auto_spells: false,
  profiles: {},
  roles: {},
};
const initial = {
  draft: null as Draft | null,
  online: false,
  installed: false,
  detected: false,
  champion: 0,
  phase: "",
  role: "",
  version: "",
  diagnostic: "Aguardando cliente",
};
async function get(url: string) {
  const r = await fetch(url, { signal: AbortSignal.timeout(12000) });
  if (!r.ok) throw Error();
  return r.json();
}
function App() {
  const [stats, setStats] = useState<Stats | null>(null);
  const [page, go] = useState(0),
    [c, set] = useState<Config>(defaults),
    [live, status] = useState(initial),
    [logs, history] = useState<Logs>([]),
    [error, fail] = useState(""),
    [start, boot] = useState(false),
    [ready, loaded] = useState(!desktop);

  const [mode, setMode] = useState<"roles" | "bans" | null>(null);
  const [sim, simulate] = useState(!desktop),
    [step, next] = useState(0),
    [events, record] = useState<Logs>([]),
    [champions, list] = useState<Champ[]>([]),
    [version, patch] = useState(""),
    [query, search] = useState(""),
    [role, route] = useState<keyof typeof roles | null>(null),
    [filter, show] = useState("");
  const currentPage = useRef(0),
    saved = useRef(defaults),
    writes = useRef(Promise.resolve()),
    editNo = useRef(0);
  const [catalogError, catalogFail] = useState(false),
    [attempt, retry] = useState(0);
  const [syncError, syncFail] = useState(false);
  const [hud, setHud] = useState({ visible: false, shortcut: false });
  function nav(i: number) {
    currentPage.current = i;
    go(i);
    window.scrollTo(0, 0);
    search("");
    show("");
    fail("");
  }
  useEffect(() => {
    if (!desktop) return;
    let profile: number | null = null,
      seen: number | null = null,
      logId: number | null = null;
    let stopped = false,
      busy = false,
      priorStatus = "",
      priorLive = "",
      priorHud = "";
    async function sync() {
      if (stopped || busy || document.hidden) return;
      busy = true;
      try {
        const res = await invoke<{
          hud: typeof hud;
          progress: Stats | null;
          revision: number;
          live: Stats["live"];
          paused: boolean;
          config: Config | null;
          status: typeof initial;
          logs: Logs | null;
          logId: number | null;
        }>("snapshot", {
          profile,
          seen,
          logId,
          dashboard: currentPage.current === 0,
        });
        if (stopped) return;
        if (res.config) {
          if (profile === null) simulate(res.paused);
          profile = res.config.profile_id;
          saved.current = res.config;
          editNo.current++;
          route(null);
          setMode(null);
          search("");
          show("");
          set(res.config);
          loaded(true);
        }
        seen = res.revision;
        if (res.logs) {
          history(res.logs);
          logId = res.logId;
        }
        const state = JSON.stringify(res.status),
          now = JSON.stringify(res.live),
          overlay = JSON.stringify(res.hud);
        if (state !== priorStatus) status(res.status);
        if (overlay !== priorHud) setHud(res.hud);
        if (res.progress) setStats(res.progress);
        else if (now !== priorLive)
          setStats((old) => (old ? { ...old, live: res.live } : null));
        priorStatus = state;
        priorLive = now;
        priorHud = overlay;
        syncFail(false);
      } catch {
        if (!stopped) syncFail(true);
      } finally {
        busy = false;
      }
    }
    void sync();
    const timer = setInterval(sync, 2000);
    document.addEventListener("visibilitychange", sync);
    isEnabled()
      .then(boot)
      .catch(() => fail("Inicialização indisponível"));
    return () => {
      stopped = true;
      clearInterval(timer);
      document.removeEventListener("visibilitychange", sync);
    };
  }, []);
  useEffect(() => {
    let active = true;
    catalogFail(false);
    async function catalog() {
      const [v] = await get(cdn + "/api/versions.json");
      if (!active || !/^\d+\.\d+\.\d+$/.test(v)) throw Error();
      patch(v);
      try {
        localStorage.setItem("hud.version", v);
      } catch {}
      let cached: Champ[] = [];
      try {
        const entry = JSON.parse(
          localStorage.getItem("nexus.catalog") || "null",
        );
        if (
          entry?.version === v &&
          Array.isArray(entry.items) &&
          entry.items.every(
            (x: Champ) =>
              typeof x?.name === "string" &&
              typeof x.id === "string" &&
              Array.isArray(x.tags),
          )
        )
          cached = entry.items;
      } catch {}
      if (cached.length) {
        list(cached);
        return;
      }
      const data = await get(cdn + "/cdn/" + v + "/data/pt_BR/champion.json");
      if (!active) return;
      const items = Object.values<Champ>(data.data)
        .map(({ name, key, id, title, tags }) => ({
          name,
          key,
          id,
          title,
          tags,
        }))
        .sort((a, b) => a.name.localeCompare(b.name, "pt-BR"));
      if (!items.length) throw Error();
      list(items);
      try {
        localStorage.setItem(
          "nexus.catalog",
          JSON.stringify({ version: v, items }),
        );
      } catch {}
    }
    catalog().catch(() => {
      if (active) {
        catalogFail(true);
        patch("erro");
      }
    });
    return () => {
      active = false;
    };
  }, [attempt]);
  const s = sim
    ? {
        ...initial,
        phase: [
          "Lobby",
          "Matchmaking",
          "ReadyCheck",
          "ChampSelect",
          "InProgress",
          "EndOfGame",
        ][step],
        champion: step === 3 || step === 4 ? 103 : 0,
        draft: step === 3 ? preview(c.roles.middle ?? []) : null,
        role: step === 3 ? "middle" : "",
        diagnostic: "Simulação local",
      }
    : live;
  useEffect(() => {
    if (desktop) {
      if (sim) void invoke("overlay_demo", { phase: s.phase });
    } else
      localStorage.setItem(
        "hud.preview",
        JSON.stringify({ options: c.overlay, phase: s.phase, sim: true }),
      );
  }, [sim, s.phase, c.overlay]);
  const byId = useMemo(
    () => new Map(champions.map((x) => [+x.key, x])),
    [champions],
  );
  const champ = (id: number) => byId.get(id),
    name = (id: number) => champ(id)?.name || (id ? "#" + id : "—");
  function change(delta: Partial<Config>) {
    const config = { ...c, ...delta };
    set(config);
    if (error.startsWith("Falha ao salvar")) fail("");
    if (!desktop) return;
    const edit = ++editNo.current;
    writes.current = writes.current.then(async () => {
      if (saved.current.profile_id !== config.profile_id) return;
      try {
        await invoke("save", { config });
        if (saved.current.profile_id === config.profile_id)
          saved.current = config;
      } catch {
        if (edit === editNo.current) {
          set(saved.current);
          fail("Falha ao salvar. Os últimos ajustes salvos foram restaurados.");
        }
      }
    });
  }

  const picks = mode && role ? c[mode][role] || [] : [];
  function update(ids: number[]) {
    if (mode && role) change({ [mode]: { ...c[mode], [role]: ids } });
  }
  const results = useMemo(
    () =>
      champions.filter(
        (x) =>
          x.name.toLowerCase().includes(query.trim().toLowerCase()) &&
          (!filter || x.tags.includes(filter)),
      ),
    [query, filter, champions],
  );
  function portrait(x: Champ | undefined) {
    if (!x) return null;
    return (
      <img
        alt=""
        loading="lazy"
        src={cdn + "/cdn/" + version + "/img/champion/" + x.id + ".png"}
        onError={(e) => (e.currentTarget.hidden = true)}
      />
    );
  }
  const autoKeys = [
    "accept",
    "pre_pick",
    "auto_pick",
    "auto_ban",
    "auto_runes",
    "auto_spells",
  ] as const;
  const autoIcons = {
    accept: CircleCheck,
    pre_pick: MapPin,
    auto_pick: Crosshair,
    auto_ban: Ban,
    auto_runes: BookOpen,
    auto_spells: Sparkles,
  };
  const controls = autoKeys.map((k) => {
    const Icon = autoIcons[k];
    return (
      <div className="line autoRow" key={k}>
        <Icon size={17} />
        <div>
          <b>{autos[k][0]}</b>
          <small>{autos[k][1]}</small>
        </div>
        <button
          className="switch"
          role="switch"
          aria-checked={c[k]}
          aria-label={autos[k][0]}
          onClick={() => change({ [k]: !c[k] })}
        />
      </div>
    );
  });
  function logView(n: number) {
    const rows = (sim ? events : logs).slice(0, n);
    return (
      <section className="diagnostic">
        <h3>
          <Activity size={17} /> Diagnósticos
        </h3>
        <div className="checks">
          <div>
            <span>Cliente LoL</span>
            <b>
              {sim
                ? "Simulado"
                : s.online
                  ? s.version || "Conectado"
                  : s.detected
                    ? "Detectado"
                    : s.installed
                      ? "Instalado"
                      : "Não detectado"}
            </b>
          </div>
          <div>
            <span>Data Dragon</span>
            <b>
              {version === "erro" ? "Indisponível" : version || "Carregando…"}
            </b>
          </div>
        </div>
        <p className="reason">{s.diagnostic}</p>
        <b>Eventos recentes</b>
        <div className="events">
          {rows.length ? (
            rows.map(([t, m], i) => (
              <div className="log" key={i}>
                <time>{t}</time>
                {m}
              </div>
            ))
          ) : (
            <p>Nenhum evento registrado.</p>
          )}
        </div>
      </section>
    );
  }
  const profileLabel = c.profile_id
    ? "Perfil " + c.profile_id
    : "Perfil inicial";
  const playing = s.phase === "InProgress";
  const data = useMemo(
    () => (sim ? sample(playing) : stats),
    [sim, playing, stats],
  );
  const player = c.overlay.streamer
    ? c.overlay.alias.trim() || "Jogador"
    : data?.name || "Sem conexão";
  const phaseName =
    phases[s.phase] ||
    s.phase ||
    (s.detected ? "Conectando…" : "Aguardando cliente");
  const draft = s.phase === "ChampSelect" || playing;
  const active = autoKeys.filter((key) => c[key]).length;
  const panel = (
    <Progress
      sim={sim}
      privateName={
        c.overlay.streamer ? c.overlay.alias.trim() || "Jogador" : null
      }
      stats={data}
      playing={playing}
      online={sim || s.online}
      version={version}
      champ={champ}
    />
  );
  return (
    <>
      <aside>
        <h2>
          <img src={crest} alt="" width="38" /> NEXUS
        </h2>
        <label>MENU PRINCIPAL</label>
        {pages.map((p, i) => {
          const Icon = icons[i];
          return (
            <button
              key={p}
              aria-current={page === i ? "page" : undefined}
              className={page === i ? "active" : ""}
              onClick={() => nav(i)}
            >
              <Icon size={18} />
              {p}
            </button>
          );
        })}
        <div className="account">
          <div className="avatar">
            <UserRound size={19} />
            {!c.overlay.streamer &&
              data?.icon != null &&
              version &&
              version !== "erro" && (
                <img
                  key={data.icon}
                  alt=""
                  src={
                    cdn +
                    "/cdn/" +
                    version +
                    "/img/profileicon/" +
                    data.icon +
                    ".png"
                  }
                  onError={(e) => (e.currentTarget.hidden = true)}
                />
              )}
          </div>
          <div>
            <b title={player}>{player}</b>
            <small>{profileLabel}</small>
          </div>
        </div>
        <footer>
          <Radio size={14} />
          Nexus v{appVersion}
        </footer>
      </aside>
      <main>
        <header>
          <h1>{pages[page]}</h1>
          {page !== 2 && page !== 4 && (
            <button
              className="overlayLink"
              title="Ctrl + Shift + F10"
              onClick={() =>
                desktop
                  ? invoke("compact").catch(() => fail("Overlay indisponível."))
                  : window.open(
                      "?compact=1",
                      "progress",
                      "width=540,height=620",
                    )
              }
            >
              <PanelsTopLeft size={16} />
              {hud.visible ? "Ocultar overlay" : "Mostrar overlay"}
            </button>
          )}
          <span className={"badge" + (!sim && !s.online ? " offline" : "")}>
            <i />
            {sim
              ? "Simulação"
              : s.online
                ? "Conectado"
                : s.detected
                  ? "Cliente detectado"
                  : "Desconectado"}
          </span>
        </header>
        {syncError && (
          <p className="notice" role="alert">
            Não foi possível atualizar o estado do Nexus. Tentando reconectar…
          </p>
        )}
        {error && (
          <p className="notice" role="alert">
            {error}
          </p>
        )}
        {catalogError && (page === 1 || page === 2 || page === 3) && (
          <div className="notice line">
            Catálogo de campeões indisponível.
            <button onClick={() => retry((n) => n + 1)}>
              Tentar novamente
            </button>
          </div>
        )}
        {sim && (
          <div className="line notice demo">
            <FlaskConical size={18} />
            {desktop
              ? "Simulação de fases • ajustes persistem"
              : "Prévia web • sem LCU ou persistência"}
            <button
              onClick={() => {
                let n = (step + 1) % 6;
                next(n);
                record([
                  [
                    new Date().toLocaleTimeString(),
                    Object.values(phases)[n + 1],
                  ],
                  ...events.slice(0, 99),
                ]);
              }}
            >
              Avançar fase
            </button>
          </div>
        )}
        <fieldset disabled={!ready || syncError}>
          {!sim && s.online && !!s.version && s.version !== c.reviewed && (
            <section>
              <b>Envio de ações bloqueado • versão {s.version}</b>
              <p>
                Revise as automações e as regras da Riot antes de liberar esta
                versão. A conexão não garante compatibilidade.
              </p>
              <button onClick={() => change({ reviewed: s.version })}>
                Liberar ações para esta versão
              </button>
            </section>
          )}
          {!sim && s.online && !s.version && (
            <p className="notice">{s.diagnostic}. Ações bloqueadas.</p>
          )}
          {page === 0 && (
            <>
              {playing && <LiveStats live={data?.live ?? null} />}
              <div className="homeGrid">
                <article className="phaseCard">
                  <label>
                    <Radio size={15} /> FASE ATUAL
                  </label>
                  <h1>{phaseName}</h1>
                  {draft ? (
                    <div className="draftInfo">
                      {[
                        ["Campeão", name(s.champion)],
                        ["Rota", roles[s.role as keyof typeof roles] || "—"],
                        ["Pick", name(c.roles[s.role]?.[0] || 0)],
                        ["Ban", name(c.bans[s.role]?.[0] || 0)],
                      ].map(([key, val]) => (
                        <div key={key}>
                          <small>{key}</small>
                          <b>{val}</b>
                        </div>
                      ))}
                    </div>
                  ) : (
                    <p>
                      {sim
                        ? "Simulação local"
                        : s.online
                          ? "League of Legends · " +
                            (s.version || "Somente leitura")
                          : "Abra o League of Legends para conectar."}
                    </p>
                  )}
                  <button onClick={() => nav(1)}>
                    Configurar Script <ArrowRight size={15} />
                  </button>
                </article>
                <Today data={data} open={() => nav(2)} />
                {s.phase === "ChampSelect" && (
                  <Advisor
                    draft={s.draft}
                    role={roles[s.role as keyof typeof roles]}
                    configured={!!c.roles[s.role]?.length}
                    simulation={sim}
                    stats={data}
                    name={name}
                    portrait={(id) => portrait(champ(id))}
                    edit={() => {
                      nav(1);
                      route(s.role as keyof typeof roles);
                      setMode("roles");
                    }}
                  />
                )}
                <section className="automation">
                  <h3>
                    <Zap size={18} />
                    Automações{" "}
                    <span className="total">{active} de 6 ativas</span>
                  </h3>
                  {controls}
                  <details className="timers">
                    <summary>
                      <Timer size={16} />
                      Ajustar atrasos <ChevronRight size={16} />
                    </summary>
                    {(["delay", "pick_delay", "ban_delay"] as const).map(
                      (key, i) => (
                        <div className="line" key={key}>
                          <span id={key}>
                            Atraso do Auto {["Accept", "Pick", "Ban"][i]} (ms)
                          </span>
                          <input
                            type="number"
                            aria-labelledby={key}
                            min="0"
                            max="10000"
                            step="100"
                            value={c[key]}
                            onChange={(e) =>
                              change({
                                [key]: Math.floor(
                                  Math.max(
                                    0,
                                    Math.min(
                                      10000,
                                      Number(e.target.value) || 0,
                                    ),
                                  ),
                                ),
                              })
                            }
                          />
                        </div>
                      ),
                    )}
                    <small>
                      Até 10 segundos a partir do início observado de cada
                      turno. O pré-pick continua imediato.
                    </small>
                  </details>
                </section>
                {logView(100)}
              </div>
            </>
          )}
          {page === 1 && (
            <div className="script">
              <section>
                <h3>
                  <MapPin size={18} /> Escolha sua rota
                </h3>
                <div
                  className="rift"
                  role="group"
                  aria-label="Rotas de Summoner’s Rift"
                >
                  {(Object.keys(roles) as (keyof typeof roles)[]).map((key) => (
                    <button
                      key={key}
                      className={key}
                      aria-pressed={role === key}
                      onClick={() => {
                        if (role !== key) {
                          route(key);
                          setMode(null);
                          search("");
                          show("");
                        }
                      }}
                    >
                      {roles[key]}
                    </button>
                  ))}
                </div>
                {role && (
                  <>
                    <div className="modes">
                      <button
                        aria-pressed={mode === "roles"}
                        onClick={() => {
                          setMode("roles");
                          search("");
                          show("");
                        }}
                      >
                        <Crosshair size={17} />
                        Pick
                      </button>
                      <button
                        aria-pressed={mode === "bans"}
                        onClick={() => {
                          setMode("bans");
                          search("");
                          show("");
                        }}
                      >
                        <Ban size={17} />
                        Ban
                      </button>
                    </div>
                    {mode && (
                      <div className="priority">
                        <h3>Prioridade · {roles[role]}</h3>
                        <small>
                          {mode === "roles"
                            ? "Pré-pick e Auto Pick"
                            : "Auto Ban"}{" "}
                          {mode === "roles" ? "usam" : "usa"} a primeira opção
                          disponível.
                        </small>
                        {picks.map((id, i) => (
                          <div key={id}>
                            <div className="line">
                              <span>{i + 1}.</span>
                              {portrait(champ(id))}
                              <b>{name(id)}</b>
                              <div className="tools">
                                <button
                                  disabled={!i}
                                  title="Subir"
                                  aria-label={`Subir ${name(id)}`}
                                  onClick={() => {
                                    let a = [...picks];
                                    a.splice(i, 1);
                                    a.splice(i - 1, 0, id);
                                    update(a);
                                  }}
                                >
                                  <ArrowUp size={16} />
                                </button>
                                <button
                                  title="Remover"
                                  aria-label={`Remover ${name(id)}`}
                                  onClick={() =>
                                    update(picks.filter((x) => x !== id))
                                  }
                                >
                                  <Trash2 size={16} />
                                </button>
                              </div>
                            </div>
                            {mode === "roles" && (
                              <Loadout
                                name={name(id)}
                                role={role}
                                pages={
                                  desktop ? (stats?.pages ?? []) : demoPages
                                }
                                value={c.profiles[role + "/" + id]}
                                save={(profile) =>
                                  change({
                                    profiles: {
                                      ...c.profiles,
                                      [role + "/" + id]: profile,
                                    },
                                  })
                                }
                              />
                            )}
                          </div>
                        ))}
                      </div>
                    )}
                  </>
                )}
              </section>
              <section className="catalog">
                {role && mode ? (
                  <>
                    <h3>
                      {mode === "roles" ? "Pick" : "Ban"} · {roles[role]}{" "}
                      <small>{picks.length} na lista</small>
                    </h3>
                    <div className="tools">
                      <input
                        placeholder="Buscar campeão"
                        value={query}
                        onChange={(e) => search(e.target.value)}
                      />
                      <select
                        aria-label="Classe"
                        value={filter}
                        onChange={(e) => show(e.target.value)}
                      >
                        <option value="">Todos</option>
                        {[
                          "Mage",
                          "Tank",
                          "Assassin",
                          "Marksman",
                          "Fighter",
                          "Support",
                        ].map((x, i) => (
                          <option key={x} value={x}>
                            {
                              [
                                "Mago",
                                "Tanque",
                                "Assassino",
                                "Atirador",
                                "Lutador",
                                "Suporte",
                              ][i]
                            }
                          </option>
                        ))}
                      </select>
                    </div>
                    {!champions.length && (
                      <p>
                        {version === "erro"
                          ? "Data Dragon indisponível"
                          : "Carregando catálogo…"}
                      </p>
                    )}

                    {!!champions.length && !results.length && (
                      <p>Nenhum campeão encontrado.</p>
                    )}
                    <div className="cards">
                      {results.map((x) => {
                        const rank = picks.indexOf(+x.key);
                        return (
                          <button
                            key={x.key}
                            aria-label={x.name}
                            disabled={rank >= 0}
                            onClick={() => update([...picks, +x.key])}
                          >
                            {portrait(x)}
                            {rank >= 0 && <b>{rank + 1}</b>}
                            {x.name}
                          </button>
                        );
                      })}
                    </div>
                  </>
                ) : (
                  <div className="plans">
                    <h3>
                      <Route size={18} />
                      Prioridades por rota
                    </h3>
                    <p>
                      Escolha uma rota no mapa ou edite a primeira opção de cada
                      lista abaixo.
                    </p>
                    <div className="planLine">
                      <small>Rota</small>
                      <small>Primeiro pick</small>
                      <small>Primeiro ban</small>
                    </div>
                    {(Object.keys(roles) as (keyof typeof roles)[]).map(
                      (key) => (
                        <div
                          key={key}
                          className={
                            "planLine" + (role === key ? " selected" : "")
                          }
                        >
                          <b>{roles[key]}</b>
                          {(["roles", "bans"] as const).map((kind) => {
                            const id = c[kind][key]?.[0],
                              item = champ(id),
                              label = kind === "roles" ? "Pick" : "Ban";
                            return (
                              <button
                                key={kind}
                                aria-label={label + " de " + roles[key]}
                                onClick={() => {
                                  route(key);
                                  setMode(kind);
                                  search("");
                                  show("");
                                }}
                              >
                                {id ? (
                                  portrait(item)
                                ) : kind === "roles" ? (
                                  <Crosshair size={14} />
                                ) : (
                                  <Ban size={14} />
                                )}
                                <span>{id ? name(id) : label}</span>
                              </button>
                            );
                          })}
                        </div>
                      ),
                    )}
                  </div>
                )}
              </section>
            </div>
          )}
          {page === 2 && panel}
          {page === 3 && (
            <PlayerSearch
              key={[sim, c.profile_id, s.online, c.overlay.streamer].join("-")}
              sim={sim}
              online={s.online}
              profile={c.profile_id}
              streamer={c.overlay.streamer}
              champ={champ}
              version={version}
            />
          )}
          {page === 4 && (
            <Customization
              options={c.overlay}
              update={(overlay) => change({ overlay })}
              stats={data}
              sim={sim}
              hud={hud}
              version={version}
              fail={fail}
            />
          )}
          {page === 5 && (
            <div className="settingsGrid">
              <Updates
                blocked={
                  live.online &&
                  !["None", "Lobby", "EndOfGame"].includes(live.phase)
                }
              />
              <section>
                <h3>
                  <UserRound size={18} />
                  Perfis por conta
                </h3>
                <b>
                  {profileLabel} ·{" "}
                  {stats?.name && !sim
                    ? c.overlay.streamer
                      ? c.overlay.alias.trim() || "Jogador"
                      : stats.name
                    : "Sem conta conectada"}
                </b>
                <p>
                  O Nexus troca de perfil ao identificar a conta no LoL. Cada
                  perfil guarda o Script, as automações, os atrasos e a
                  liberação de versão. O overlay e os avisos valem para todas as
                  contas.
                </p>
                <small>
                  {c.profile_id
                    ? "Sem conexão, você edita o último perfil carregado."
                    : "A primeira conta conectada receberá os ajustes atuais."}{" "}
                  Novas contas começam com automações desligadas.
                </small>
              </section>
              <section>
                <h3>
                  <Bell size={18} />
                  Notificações do Windows
                </h3>
                {(Object.keys(alerts) as (keyof typeof alerts)[]).map((k) => (
                  <div className="line" key={k}>
                    {alerts[k]}
                    <button
                      className="switch"
                      role="switch"
                      aria-label={alerts[k]}
                      aria-checked={c.notifications[k]}
                      onClick={() =>
                        change({
                          notifications: {
                            ...c.notifications,
                            [k]: !c.notifications[k],
                          },
                        })
                      }
                    />
                  </div>
                ))}
                <button
                  disabled={!desktop}
                  onClick={() =>
                    invoke("test_notification").catch(() =>
                      fail("Não foi possível enviar a notificação de teste."),
                    )
                  }
                >
                  Testar notificação
                </button>
              </section>
              <section>
                <h3>
                  <Monitor size={18} />
                  Aplicativo
                </h3>
                <div className="line">
                  Simulação de fases
                  <button
                    disabled={!desktop}
                    onClick={async () => {
                      try {
                        await invoke("pause", { value: !sim });
                        simulate(!sim);
                      } catch {
                        fail("Não foi possível alterar a simulação.");
                      }
                    }}
                  >
                    {sim ? "Encerrar" : "Iniciar"}
                  </button>
                </div>
                <div className="line">
                  Iniciar com o Windows
                  <button
                    disabled={!desktop}
                    onClick={() =>
                      (start ? disable() : enable())
                        .then(() => boot(!start))
                        .catch(() => fail("Falha ao alterar inicialização"))
                    }
                  >
                    {start ? "Desativar" : "Ativar"}
                  </button>
                </div>
                <p>
                  Pasta do LeagueClient.exe • vazio para detecção automática
                </p>
                <input
                  value={c.folder}
                  onChange={(e) => change({ folder: e.target.value })}
                />
                <p>
                  Fechar a janela mantém o Nexus na bandeja. Use Sair para
                  encerrar.
                </p>
              </section>
            </div>
          )}
          {page !== 1 && (
            <p className="warning">
              A LCU não tem suporte oficial. Automações podem violar as regras
              da Riot e resultar em penalidades.
            </p>
          )}
        </fieldset>
      </main>
    </>
  );
}
if (compact) {
  document.body.style.background = "transparent";
  document.documentElement.style.overflow = "hidden";
}
createRoot(document.getElementById("root")!).render(
  compact ? <OverlayWindow /> : <App />,
);
