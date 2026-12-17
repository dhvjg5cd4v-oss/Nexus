import { useState, useEffect } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { enable, disable, isEnabled } from "@tauri-apps/plugin-autostart";
import {
  LayoutGrid,
  Users,
  Zap,
  Route,
  Activity,
  Settings,
  ChevronRight,
  ArrowUp,
  Trash2,
  Radio,
  FlaskConical,
} from "lucide-react";
import "./style.css";
import { Updates, appVersion } from "./Updates";
const desktop = isTauri(),
  cdn = "https://ddragon.leagueoflegends.com",
  pages = [
    "Dashboard",
    "Campeões",
    "Automações",
    "Perfis",
    "Diagnósticos",
    "Configurações",
  ],
  icons = [LayoutGrid, Users, Zap, Route, Activity, Settings];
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

  pre_pick: ["Pré-pick", "Mostrar intenção durante o planejamento"],
  auto_ban: ["Auto Ban", "Banir no seu turno e respeitar intenções aliadas"],
  auto_pick: [
    "Auto Pick",
    "Confirmar o primeiro campeão disponível no seu turno",
  ],
};
type Config = {
  reviewed: string;
  accept: boolean;

  pre_pick: boolean;
  auto_ban: boolean;
  auto_pick: boolean;
  bans: Record<string, number[]>;
  delay: number;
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
  reviewed: "",
  accept: false,

  pre_pick: false,
  auto_ban: false,
  auto_pick: false,
  bans: {},
  folder: "",
  delay: 0,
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
  const [page, go] = useState(0),
    [c, set] = useState<Config>(defaults),
    [live, status] = useState(initial),
    [logs, history] = useState<Logs>([]),
    [error, fail] = useState(""),
    [start, boot] = useState(false),
    [ready, loaded] = useState(!desktop);

  const [mode, setMode] = useState<"roles" | "bans">("roles");
  const [sim, simulate] = useState(!desktop),
    [step, next] = useState(0),
    [events, record] = useState<Logs>([]),
    [champions, list] = useState<Champ[]>([]),
    [version, patch] = useState(""),
    [query, search] = useState(""),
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
  function change(delta: Partial<Config>) {
    const config = { ...c, ...delta };
    set(config);
    if (desktop)
      invoke("save", { config }).catch(() =>
        fail("Falha ao salvar. Confira as configurações antes de continuar."),
      );
  }

  const picks = c[mode][role] || [],
    update = (ids: number[]) => change({ [mode]: { ...c[mode], [role]: ids } });
  const profile = (
    <>
      <div className="tools">
        <button
          className={mode === "roles" ? "active" : ""}
          onClick={() => setMode("roles")}
        >
          Pré-pick e escolha
        </button>
        <button
          className={mode === "bans" ? "active" : ""}
          onClick={() => setMode("bans")}
        >
          Banimentos
        </button>
      </div>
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
    </>
  );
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
                    <button aria-label="Configurar" onClick={() => nav(2)}>
                      <ChevronRight size={16} />
                    </button>
                  </h3>
                  {controls}
                </section>
                {logView(6)}
              </div>
            </>
          )}
          {page === 1 && (
            <>
              {profile}
              <p>
                Clique para adicionar à lista de{" "}
                {mode === "roles" ? "escolhas" : "banimentos"} da rota. Ajuste a
                ordem em Perfis.
              </p>
              <div className="tools">
                <input
                  placeholder="Buscar campeão"
                  value={query}
                  onChange={(e) => search(e.target.value)}
                />
                <select value={filter} onChange={(e) => show(e.target.value)}>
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
                    disabled={picks.includes(+x.key)}
                    onClick={() => update([...picks, +x.key])}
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
          {page === 3 && (
            <section>
              {profile}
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
          {page === 4 && (
            <>
              <section>
                {s.diagnostic}
                <p>
                  Instalação {s.installed ? "localizada" : "não detectada"} •
                  Cliente {s.version || "—"} • Data Dragon {version}
                </p>
              </section>
              {logView(100)}
            </>
          )}
          {page === 5 && (
            <Updates
              blocked={
                live.online &&
                !["None", "Lobby", "EndOfGame"].includes(live.phase)
              }
            />
          )}
          {page === 5 && (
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
          {(page === 2 || page === 5 || page === 0) && (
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
