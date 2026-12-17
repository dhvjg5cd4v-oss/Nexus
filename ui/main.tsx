import { useState, useEffect } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { enable, disable, isEnabled } from "@tauri-apps/plugin-autostart";
import {
  LayoutGrid,
  Users,
  Layers,
  Zap,
  Route,
  Activity,
  Settings,
  Star,
  ChevronRight,
  Palette,
  X,
  ArrowUp,
  Trash2,
  Radio,
  FlaskConical,
} from "lucide-react";
import "./style.css";
import { Updates, appVersion } from "./Updates";
import { Artwork, type Skin } from "./Artwork";
const desktop = isTauri(),
  cdn = "https://ddragon.leagueoflegends.com",
  pages = [
    "Dashboard",
    "Campeões",
    "Skins",
    "Automações",
    "Perfis",
    "Diagnósticos",
    "Configurações",
  ],
  icons = [LayoutGrid, Users, Layers, Zap, Route, Activity, Settings];
const roles = {
  top: "Top",
  jungle: "Jungle",
  middle: "Mid",
  bottom: "ADC",
  utility: "Support",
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
  pick: ["Auto Pick", "Pré-selecionar conforme a rota"],
  auto_skin: [
    "Aplicar skin preferida",
    "Para skins da conta ou com aluguel ativo",
  ],
  lock: ["Auto Lock", "Confirmar a seleção, inclusive a manual"],
};
type Config = {
  reviewed: string;
  accept: boolean;
  pick: boolean;
  lock: boolean;
  auto_skin: boolean;
  delay: number;
  folder: string;
  preferred: Record<number, number>;
  favorites: number[];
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
  reviewed: "",
  accept: false,
  pick: false,
  lock: false,
  auto_skin: false,
  folder: "",
  delay: 0,
  preferred: {},
  favorites: [],
  roles: {},
};
const initial = {
  online: false,
  installed: false,
  detected: false,
  champion: 0,
  skin: 0,
  skin_note: "",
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
  const [page, go] = useState(0),
    [c, set] = useState<Config>(defaults),
    [live, status] = useState(initial),
    [logs, history] = useState<Logs>([]),
    [error, fail] = useState(""),
    [start, boot] = useState(false),
    [ready, loaded] = useState(!desktop);
  const [palette, openPalette] = useState<Skin | null>(null);
  const [sim, simulate] = useState(!desktop),
    [step, next] = useState(0),
    [events, record] = useState<Logs>([]),
    [champions, list] = useState<Champ[]>([]),
    [version, patch] = useState(""),
    [query, search] = useState(""),
    [target, select] = useState(103),
    [cache, cacheSkins] = useState<Record<number, Skin[]>>({}),
    [role, route] = useState("middle"),
    [filter, show] = useState("");
  function nav(i: number) {
    go(i);
    search("");
    show("");
    fail("");
  }
  useEffect(() => {
    if (!desktop) return;
    async function sync(first = false) {
      try {
        const res = await invoke<{
          config: Config;
          status: typeof initial;
          logs: Logs;
        }>("snapshot");
        if (first) {
          set(res.config);
          loaded(true);
        }
        status(res.status);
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
  const champ = (id: number) => champions.find((x) => +x.key === id),
    name = (id: number) => champ(id)?.name || (id ? "#" + id : "—");
  const preferred = c.preferred[s.champion];
  useEffect(() => {
    const id = page === 2 ? target : s.champion;
    if (!id || cache[id]) return;
    get(
      "https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/pt_br/v1/champions/" +
        id +
        ".json",
    )
      .then((x) => cacheSkins((prev) => ({ ...prev, [id]: x.skins })))
      .catch(() =>
        fail("Catálogo de skins indisponível. Verifique a conexão."),
      );
  }, [target, page, s.champion]);
  const skin = (id: number) =>
    cache[s.champion]
      ?.flatMap((x) => [x, ...(x.chromas || [])])
      .find((x) => x.id === id)?.name || (id ? "#" + id : "—");
  function change(delta: Partial<Config>) {
    const config = { ...c, ...delta };
    set(config);
    if (desktop)
      invoke("save", { config }).catch(() =>
        fail("Falha ao salvar. Confira as configurações antes de continuar."),
      );
  }
  const picks = c.roles[role] || [],
    update = (ids: number[]) => change({ roles: { ...c.roles, [role]: ids } });
  const match = (x: string) => x.toLowerCase().includes(query.toLowerCase());
  const options = champions.map((x) => (
    <option key={x.key} value={x.key}>
      {x.name}
    </option>
  ));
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
      <section>
        <h3>
          <Activity size={17} /> Eventos recentes
        </h3>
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
      </section>
    );
  }
  function favorite(x: Skin) {
    const on = c.favorites.includes(x.id);
    return (
      <button
        title="Favorito"
        onClick={() =>
          change({
            favorites: on
              ? c.favorites.filter((i) => i !== x.id)
              : [...c.favorites, x.id],
          })
        }
      >
        <Star size={16} fill={on ? "gold" : "none"} />
      </button>
    );
  }
  const canApply =
    !sim &&
    s.online &&
    !!s.version &&
    c.reviewed === s.version &&
    s.phase === "ChampSelect" &&
    !!s.champion;
  const [applyError, setApplyError] = useState("");
  useEffect(() => {
    setApplyError("");
  }, [s.phase, s.champion, s.skin, sim, page]);
  async function applySkin(id: number) {
    try {
      await invoke("apply", { champ: s.champion, id });
      openPalette(null);
      setApplyError("");
    } catch {
      setApplyError(
        "Pedido pendente ou seleção indisponível. Confira a fase e a versão do cliente.",
      );
    }
  }
  function item(x: Skin, parent?: Skin) {
    return (
      <div key={x.id} className="skinRow">
        <Artwork key={x.id} skin={x} alias={champ(target)?.id} />
        <span>
          {x.colors && <i style={{ background: x.colors[0] }} />}
          {parent && x.name.startsWith(parent.name + " (")
            ? x.name.slice(parent.name.length + 2, -1)
            : x.name}
          {!parent && <small>#{x.id}</small>}
        </span>
        <div className="tools">
          {favorite(x)}
          <button
            className={c.preferred[target] === x.id ? "active" : ""}
            onClick={() =>
              change({ preferred: { ...c.preferred, [target]: x.id } })
            }
          >
            {c.preferred[target] === x.id ? "Preferida" : "Preferir"}
          </button>
          {canApply && s.champion === target && (
            <button disabled={s.skin === x.id} onClick={() => applySkin(x.id)}>
              {s.skin === x.id ? "No cliente" : "Verificar e aplicar"}
            </button>
          )}
        </div>
      </div>
    );
  }
  return (
    <>
      <aside>
        <h2>
          <strong>N</strong>NEXUS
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
        {canApply && applyError && (
          <p role="alert" className="notice">
            {applyError}
          </p>
        )}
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
                    ["Skin preferida", skin(preferred)],
                    [
                      s.phase === "ChampSelect"
                        ? "Skin no cliente"
                        : "Última skin",
                      skin(s.skin),
                    ],
                    ["Rota", roles[s.role as keyof typeof roles] || "—"],
                  ].map(([t, v]) => (
                    <div key={t}>
                      <small>{t}</small>
                      <b>{v}</b>
                    </div>
                  ))}
                </div>
              </article>
              {!sim && !!s.champion && (
                <section className="skinState">
                  <span role="status">
                    {s.skin_note ||
                      (s.phase === "ChampSelect" &&
                      preferred &&
                      s.skin === preferred
                        ? "Sua preferida está selecionada no LoL."
                        : !preferred
                          ? "Nenhuma preferência salva para este campeão."
                          : !canApply
                            ? "Aguarde a liberação das ações."
                            : c.auto_skin
                              ? "Aguardando confirmação do campeão e disponibilidade da skin."
                              : "Preferência salva. A aplicação automática está desligada.")}
                  </span>
                  {canApply && !!preferred && preferred !== s.skin && (
                    <button onClick={() => applySkin(preferred)}>
                      Aplicar preferida agora
                    </button>
                  )}
                </section>
              )}
              <div className="cols">
                <section>
                  <h3>
                    <Zap size={17} /> Automações{" "}
                    <button aria-label="Configurar" onClick={() => nav(3)}>
                      <ChevronRight size={16} />
                    </button>
                  </h3>
                  {controls}
                </section>
                {logView(6)}
              </div>
            </>
          )}
          {(page === 1 || page === 2) && (
            <>
              <div className="tools">
                {page === 2 && (
                  <select
                    value={target}
                    onChange={(e) => select(+e.target.value)}
                  >
                    {options}
                  </select>
                )}
                <input
                  placeholder={
                    page === 1 ? "Buscar campeão" : "Buscar skin ou croma"
                  }
                  value={query}
                  onChange={(e) => search(e.target.value)}
                />
                <select value={filter} onChange={(e) => show(e.target.value)}>
                  <option value="">Todos</option>
                  {(page === 1
                    ? [
                        "Mage",
                        "Tank",
                        "Assassin",
                        "Marksman",
                        "Fighter",
                        "Support",
                      ]
                    : ["Favoritos", "Com cromas"]
                  ).map((x, i) => (
                    <option key={x} value={x}>
                      {page === 1
                        ? [
                            "Mago",
                            "Tanque",
                            "Assassino",
                            "Atirador",
                            "Lutador",
                            "Suporte",
                          ][i]
                        : x}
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
            </>
          )}
          {page === 1 && (
            <div className="cards">
              {champions
                .filter(
                  (x) => match(x.name) && (!filter || x.tags.includes(filter)),
                )
                .map((x) => (
                  <button
                    key={x.key}
                    onClick={() => {
                      select(+x.key);
                      nav(2);
                    }}
                  >
                    <img
                      loading="lazy"
                      src={
                        cdn +
                        "/cdn/" +
                        version +
                        "/img/champion/" +
                        x.id +
                        ".png"
                      }
                    />
                    {x.name}
                  </button>
                ))}
            </div>
          )}
          {page === 2 && (
            <>
              <p>
                Preferir salva sua escolha.{" "}
                {c.auto_skin
                  ? "Aplicação automática ativada."
                  : "Ative “Aplicar skin preferida” em Automações ou aplique manualmente."}{" "}
                O LoL precisa liberar a skin na sua conta ou confirmar um
                aluguel ativo. O Nexus não compra skins nem consome fragmentos.
                {s.skin_note && (
                  <strong className="skinFeedback" role="status">
                    {s.skin_note}
                  </strong>
                )}
              </p>
              {cache[target] && (
                <div className="gallery">
                  {cache[target].map((x) => {
                    const variations = x.chromas || [];
                    const visible = [x, ...variations].filter(
                      (y) =>
                        match(y.name) &&
                        (filter !== "Favoritos" || c.favorites.includes(y.id)),
                    );
                    if (
                      !visible.length ||
                      (filter === "Com cromas" && !variations.length)
                    )
                      return null;
                    const chosen = variations.find(
                      (y) => y.id === c.preferred[target],
                    );
                    return (
                      <section className="skinCard" key={x.id}>
                        {item(visible[0])}
                        {variations.length > 0 && (
                          <button
                            className="paletteButton"
                            onClick={() => openPalette(x)}
                            aria-label={"Abrir cromas de " + x.name}
                          >
                            <Palette size={14} />
                            {variations.length}{" "}
                            {variations.length === 1 ? "croma" : "cromas"}
                            {chosen && (
                              <i
                                title={chosen.name}
                                style={{ background: chosen.colors?.[0] }}
                              />
                            )}
                            <ChevronRight size={14} />
                          </button>
                        )}
                      </section>
                    );
                  })}
                  {palette && (
                    <dialog
                      aria-labelledby="paletteTitle"
                      className="paletteDialog"
                      ref={(node) => {
                        if (node && !node.open) node.showModal();
                      }}
                      onClose={(e) => {
                        if (e.target === e.currentTarget) openPalette(null);
                      }}
                      onClick={(e) => {
                        if (e.target === e.currentTarget)
                          e.currentTarget.close();
                      }}
                    >
                      <div>
                        <header>
                          <div>
                            <label>CROMAS</label>
                            <h2 id="paletteTitle">{palette.name}</h2>
                          </div>
                          <button
                            aria-label="Fechar cromas"
                            onClick={(e) =>
                              e.currentTarget.closest("dialog")?.close()
                            }
                          >
                            <X size={18} />
                          </button>
                        </header>
                        <div className="swatches">
                          {palette.chromas?.map((x) => item(x, palette))}
                        </div>
                      </div>
                    </dialog>
                  )}
                </div>
              )}
            </>
          )}
          {page === 3 && (
            <section>
              {controls}
              <p>Atraso do Auto Accept em ms</p>
              <input
                type="number"
                min="0"
                max="10000"
                value={c.delay}
                onChange={(e) =>
                  change({
                    delay: Math.floor(
                      Math.max(0, Math.min(10000, +e.target.value)),
                    ),
                  })
                }
              />
            </section>
          )}
          {page === 4 && (
            <section>
              <div className="tools">
                {Object.entries(roles).map(([k, v]) => (
                  <button
                    key={k}
                    className={role === k ? "active" : ""}
                    onClick={() => route(k)}
                  >
                    {v}
                  </button>
                ))}
              </div>
              <p>A primeira opção disponível tem prioridade.</p>
              <select
                value=""
                onChange={(e) => update([...picks, +e.target.value])}
              >
                <option value="" disabled>
                  Adicionar campeão
                </option>
                {options.filter((x) => !picks.includes(+x.props.value))}
              </select>
              {picks.map((id, i) => (
                <div className="line" key={id}>
                  {i + 1}. {name(id)}
                  <div className="tools">
                    <button
                      disabled={!i}
                      title="Subir"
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
                      onClick={() => update(picks.filter((x) => x !== id))}
                    >
                      <Trash2 size={16} />
                    </button>
                  </div>
                </div>
              ))}
            </section>
          )}
          {page === 5 && (
            <>
              <section>
                {s.diagnostic}
                <p>
                  Instalação {s.installed ? "localizada" : "não detectada"} •
                  Cliente {s.version || "—"} • Data Dragon {version} • Skin
                  atual {skin(s.skin)}
                </p>
              </section>
              {s.skin_note && <p>{s.skin_note}</p>}
              {logView(100)}
            </>
          )}
          {page === 6 && (
            <Updates
              blocked={
                live.online &&
                !["None", "Lobby", "EndOfGame"].includes(live.phase)
              }
            />
          )}
          {page === 6 && (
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
          {(page === 3 || page === 6 || page === 0) && (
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
createRoot(document.getElementById("root")!).render(<App />);
