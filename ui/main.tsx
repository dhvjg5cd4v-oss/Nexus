import { useState, useEffect } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { enable, disable, isEnabled } from "@tauri-apps/plugin-autostart";
import {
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
import crest from "./crest.svg";
const desktop = isTauri(),
  cdn = "https://ddragon.leagueoflegends.com",
  pages = [
    "Dashboard",
    "Script",
    "Progresso",
    "Personalização",
    "Configurações",
  ],
  icons = [LayoutGrid, Route, TrendingUp, Palette, Settings];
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
  const r = await fetch(url);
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
  const [hud, setHud] = useState({ visible: false, shortcut: false });
  function nav(i: number) {
    go(i);
    search("");
    show("");
    fail("");
  }
  useEffect(() => {
    if (!desktop) return;
    let profile = -1;
    async function sync(first = false) {
      try {
        const res = await invoke<{
          hud: typeof hud;
          progress: Stats;
          paused: boolean;
          config: Config;
          status: typeof initial;
          logs: Logs;
        }>("snapshot");
        if (profile !== res.config.profile_id) {
          profile = res.config.profile_id;
          route(null);
          setMode(null);
          search("");
          set(res.config);
          loaded(true);
        }
        status(res.status);
        setStats(res.progress);
        setHud(res.hud);
        if (first) simulate(res.paused);
        history(res.logs);
      } catch {
        fail("Não foi possível ler o estado local.");
      }
    }
    sync(true);
    const timer = setInterval(() => {
      if (!document.hidden) sync();
    }, 2000);
    isEnabled()
      .then(boot)
      .catch(() => fail("Inicialização indisponível"));
    return () => clearInterval(timer);
  }, []);
  useEffect(() => {
    get(cdn + "/api/versions.json")
      .then(async ([v]) => {
        patch(v);
        localStorage.setItem("hud.version", v);
        const data = await get(cdn + "/cdn/" + v + "/data/pt_BR/champion.json");
        list(
          Object.values<Champ>(data.data).sort((a, b) =>
            a.name.localeCompare(b.name),
          ),
        );
      })
      .catch(() => patch("erro"));
  }, []);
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
  const champ = (id: number) => champions.find((x) => +x.key === id),
    name = (id: number) => champ(id)?.name || (id ? "#" + id : "—");
  function change(delta: Partial<Config>) {
    const config = { ...c, ...delta };
    set(config);
    if (desktop)
      invoke("save", { config }).catch(() =>
        fail("Falha ao salvar. Confira as configurações antes de continuar."),
      );
  }

  const picks = mode && role ? c[mode][role] || [] : [];
  function update(ids: number[]) {
    if (mode && role) change({ [mode]: { ...c[mode], [role]: ids } });
  }
  const results = champions.filter(
    (x) =>
      x.name.toLowerCase().includes(query.trim().toLowerCase()) &&
      (!filter || x.tags.includes(filter)),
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
  const controls = (Object.keys(autos) as (keyof typeof autos)[]).map((k) => (
    <div className="line" key={k}>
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
  ));
  function logView(n: number) {
    const rows = (sim ? events : logs).slice(0, n);
    return (
      <section className="diagnostic">
        <h3>
          <Activity size={17} /> Diagnósticos
        </h3>
        {s.diagnostic}
        <p>
          Instalação {s.installed ? "localizada" : "não detectada"} • Cliente{" "}
          {s.version || "—"} • Data Dragon {version}
        </p>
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
  const data = sim ? sample(playing) : stats;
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
        <label>ESPAÇO DE JOGO</label>
        {pages.map((p, i) => {
          const Icon = icons[i];
          return (
            <button
              key={p}
              className={page === i ? "active" : ""}
              onClick={() => nav(i)}
            >
              <Icon size={18} />
              {p}
            </button>
          );
        })}
        <footer>
          <Radio size={18} /> Nexus • v{appVersion}
        </footer>
      </aside>
      <main>
        <header>
          <h1>{pages[page]}</h1>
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
        {error && <p className="notice">{error}</p>}
        {sim && (
          <div className="line notice">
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
                  ...events,
                ]);
              }}
            >
              Avançar fase
            </button>
          </div>
        )}
        <fieldset disabled={!ready}>
          {(page === 0 || page === 1) && desktop && (
            <div className="profileTag">
              {profileLabel} ·{" "}
              {stats?.name && !sim
                ? c.overlay.streamer
                  ? c.overlay.alias.trim() || "Jogador"
                  : stats.name
                : "Sem conta conectada"}
            </div>
          )}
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
              <article>
                <label>FASE ATUAL</label>
                <h1>
                  {phases[s.phase] ||
                    s.phase ||
                    (s.detected
                      ? "Conectando ao cliente"
                      : "Aguardando cliente")}
                </h1>
                <span>
                  {sim
                    ? "Cenário de teste"
                    : s.online
                      ? "League of Legends • " +
                        (s.version || "Somente leitura")
                      : s.diagnostic}
                </span>
                <div className="stats">
                  {[
                    ["Campeão", name(s.champion)],

                    ["Primeiro pick", name(c.roles[s.role]?.[0] || 0)],
                    ["Primeiro ban", name(c.bans[s.role]?.[0] || 0)],
                    ["Rota", roles[s.role as keyof typeof roles] || "—"],
                  ].map(([t, v]) => (
                    <div key={t}>
                      <small>{t}</small>
                      <b>{v}</b>
                    </div>
                  ))}
                </div>
              </article>
              <div className="cols">
                <section>
                  <h3>
                    <Zap size={17} /> Automações{" "}
                  </h3>
                  {controls}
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
                                  Math.min(10000, Number(e.target.value) || 0),
                                ),
                              ),
                            })
                          }
                        />
                      </div>
                    ),
                  )}
                  <small>
                    Até 10 segundos a partir do início observado de cada turno.
                    O pré-pick continua imediato.
                  </small>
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
                  <div className="empty">
                    {role ? <Crosshair size={36} /> : <Route size={36} />}
                    <h3>{role ? roles[role] : "Summoner’s Rift"}</h3>
                    <p>
                      {role
                        ? "Escolha Pick ou Ban para montar a lista desta rota."
                        : "Selecione uma rota no mapa para configurar suas escolhas e banimentos."}
                    </p>
                  </div>
                )}
              </section>
            </div>
          )}
          {page === 2 && panel}
          {page === 3 && (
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
          {page === 4 && (
            <Updates
              blocked={
                live.online &&
                !["None", "Lobby", "EndOfGame"].includes(live.phase)
              }
            />
          )}
          {page === 4 && (
            <>
              <section>
                <h3>Perfis por conta</h3>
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
                <h3>Notificações do Windows</h3>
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
            </>
          )}
          {page === 4 && (
            <section>
              <div className="line">
                Simulação de fases
                <button
                  disabled={!desktop}
                  onClick={async () => {
                    await invoke("pause", { value: !sim });
                    simulate(!sim);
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
              <p>Pasta do LeagueClient.exe • vazio para detecção automática</p>
              <input
                value={c.folder}
                onChange={(e) => change({ folder: e.target.value })}
              />
              <p>
                Fechar a janela mantém o Nexus na bandeja. Use Sair para
                encerrar.
              </p>
            </section>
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
