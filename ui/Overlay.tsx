import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type CSSProperties,
} from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Crosshair, PanelsTopLeft, X, Flame } from "lucide-react";
import { sample, tiers, type Stats } from "./Progress";
import "./overlay.css";

const widgets = {
  profile: "Perfil",
  rank: "Elo e LP",
  history: "Últimos 10",
  streak: "Winstreak",
  session: "Sessão diária",
  goal: "Meta",
  live: "Partida ao vivo",
};
export const defaultOverlay = {
  mode: "manual",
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
type Queue = Pick<
  Stats["queues"][number],
  | "tier"
  | "division"
  | "lp"
  | "wins"
  | "losses"
  | "delta"
  | "partial_lp"
  | "goal"
  | "points"
  | "streak"
  | "ongoing"
> & { games: { win: boolean }[] };
type Data = Pick<Stats, "name" | "icon" | "live"> & { queues: Queue[] };
type Frame = { options: Options; sim: boolean; phase: string; data: Data };
const desktop = isTauri();
function useStored(key: string) {
  const read = () => localStorage.getItem(key) || "";
  const [value, set] = useState(read);
  useEffect(() => {
    const sync = () => set(localStorage.getItem(key) || "");
    window.addEventListener("storage", sync);
    sync();
    return () => window.removeEventListener("storage", sync);
  }, [key]);
  return value;
}
function Panel({
  options: o,
  data,
  marker,
  version,
  preview = false,
}: {
  options: Options;
  data: Data;
  marker: string;
  version: string;
  preview?: boolean;
}) {
  const index = useStored("progress.queue") === "1" ? 1 : 0;
  const q = data.queues[index],
    live = data.live;
  const games = q?.games.slice(0, 10) || [],
    w = games.filter((g) => g.win).length;
  const has = (id: keyof typeof widgets) => o.widgets.includes(id);
  const movable = !preview && !o.locked && !o.passthrough;
  return (
    <div
      className="hud"
      style={
        {
          width: o.width,
          fontSize: o.font,
          "--accent": o.color,
          background: o.transparent
            ? "transparent"
            : "rgba(12,17,27," + o.opacity / 100 + ")",
          cursor: movable ? "grab" : "default",
        } as CSSProperties
      }
      onMouseDown={(e) => {
        if (movable && desktop && e.button === 0) {
          e.preventDefault();
          void invoke("drag_overlay");
        }
      }}
    >
      <div className="hudBrand">
        <span>NEXUS</span>
        {index ? "FLEX" : "SOLO/DUO"}
        {marker && <strong>{marker}</strong>}
        {!preview && !o.passthrough && (
          <button
            title="Ocultar overlay"
            onMouseDown={(e) => e.stopPropagation()}
            onClick={() => (desktop ? invoke("compact") : window.close())}
          >
            <X size={14} />
          </button>
        )}
      </div>
      {has("profile") && (
        <div className="hudPerson">
          {!o.streamer &&
            data.icon != null &&
            version &&
            version !== "erro" && (
              <img
                alt=""
                src={
                  "https://ddragon.leagueoflegends.com/cdn/" +
                  version +
                  "/img/profileicon/" +
                  data.icon +
                  ".png"
                }
                onError={(e) => (e.currentTarget.hidden = true)}
              />
            )}
          <b>
            {o.streamer
              ? o.alias.trim() || "Jogador"
              : data.name || "Aguardando perfil"}
          </b>
        </div>
      )}
      {q ? (
        <>
          {has("rank") && (
            <div className="hudRow">
              <b>
                {tiers[q.tier] || q.tier || "Elo indisponível"} {q.division}
              </b>
              <strong>{q.lp ?? "—"} LP</strong>
            </div>
          )}
          {has("history") && (
            <>
              <div className="hudRow">
                Últimos {games.length || "jogos"}
                <b>
                  {games.length
                    ? w +
                      "V · " +
                      (games.length - w) +
                      "D · " +
                      Math.round((100 * w) / games.length) +
                      "%"
                    : "—"}
                </b>
              </div>
              {!!games.length && (
                <div className="hudRecord">
                  {games.map((g, i) => (
                    <span key={i} className={g.win ? "" : "defeat"}>
                      {g.win ? "V" : "D"}
                    </span>
                  ))}
                </div>
              )}
            </>
          )}
          {has("streak") && (
            <div className="hudRow">
              Winstreak
              <strong>
                <Flame size={15} />{" "}
                {games.length ? q.streak + (q.ongoing ? "+" : "") : "—"}
              </strong>
            </div>
          )}
          {has("session") && (
            <div className="hudRow">
              Hoje
              <b>
                {q.wins ?? "—"}V · {q.losses ?? "—"}D ·{" "}
                {(q.delta ?? 0) > 0 ? "+" : ""}
                {q.delta ?? "—"} LP{q.partial_lp ? " (parcial)" : ""}
              </b>
            </div>
          )}
          {has("goal") && (
            <div className="hudRow">
              Meta
              <b>
                {!q.goal
                  ? "Sem meta"
                  : q.points == null
                    ? "—"
                    : q.points >= q.goal.target
                      ? "Concluída"
                      : "Faltam " + (q.goal.target - q.points) + " LP"}
              </b>
            </div>
          )}
        </>
      ) : (
        !has("profile") && <div>Aguardando perfil</div>
      )}
      {has("live") &&
        (live ? (
          <div className="hudLive">
            <div className="hudRow">
              <strong>
                {live.champion} · Nv. {live.level ?? "—"}
              </strong>
              <b>
                {Math.floor(live.seconds / 60)}:
                {String(live.seconds % 60).padStart(2, "0")}
              </b>
            </div>
            <div className="hudRow">
              <span>KDA {live.kda?.join("/") ?? "—"}</span>
              <span>CS {live.cs ?? "—"}</span>
              <span>Visão {live.vision ?? "—"}</span>
            </div>
          </div>
        ) : (
          <div className="hudRow">Aguardando partida</div>
        ))}
    </div>
  );
}
export function OverlayWindow() {
  const [frame, set] = useState<Frame | null>(null);
  const version = useStored("hud.version"),
    demo = useStored("hud.preview");
  const root = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!desktop) {
      if (demo) set(JSON.parse(demo));
      return;
    }
    const off = listen<Frame>("hud-update", (event) => set(event.payload), {
      target: "progress",
    });
    return () => {
      void off.then((fn) => fn());
    };
  }, [demo]);
  useLayoutEffect(() => {
    if (!desktop || !frame || !root.current) return;
    const el = root.current;
    const fit = () =>
      void invoke("fit_overlay", {
        height: Math.ceil(el.getBoundingClientRect().height),
        streamer: frame.options.streamer,
      });
    fit();
    const observer = new ResizeObserver(fit);
    observer.observe(el);
    return () => observer.disconnect();
  }, [frame]);
  if (!frame) return null;
  return (
    <div ref={root}>
      <Panel
        options={frame.options}
        data={frame.sim ? sample(frame.phase === "InProgress") : frame.data}
        marker={frame.sim ? "Simulação" : ""}
        version={version}
      />
    </div>
  );
}
export function Customization({
  options: o,
  update,
  stats,
  sim,
  hud,
  version,
  fail,
}: {
  options: Options;
  update: (o: Options) => void;
  stats: Stats | null;
  sim: boolean;
  hud: { visible: boolean; shortcut: boolean };
  version: string;
  fail: (s: string) => void;
}) {
  const edit = (delta: Partial<Options>) => update({ ...o, ...delta });
  const action = (cmd: string) =>
    invoke(cmd).catch(() => fail("Não foi possível controlar o overlay."));
  const check = (
    key: "streamer" | "passthrough" | "locked" | "transparent",
    title: string,
  ) => (
    <label>
      <input
        type="checkbox"
        checked={o[key]}
        onChange={(e) => edit({ [key]: e.target.checked })}
      />
      {title}
    </label>
  );
  const slider = (
    key: "width" | "font" | "opacity",
    text: string,
    min: number,
    max: number,
  ) => (
    <label>
      {text}
      <input
        type="range"
        min={min}
        max={max}
        value={o[key]}
        disabled={key === "opacity" && o.transparent}
        onChange={(e) => edit({ [key]: +e.target.value })}
      />
      <b>
        {o[key]}
        {key === "opacity" ? "%" : " px"}
      </b>
    </label>
  );
  const example = !stats?.name && !stats?.live;
  return (
    <div className="customize">
      <div className="hudPreview">
        <section>
          <h3>Prévia do overlay</h3>
          <div className="hudStage">
            <Panel
              preview
              options={o}
              data={example ? sample(true) : stats!}
              version={version}
              marker={example ? "Exemplo" : sim ? "Simulação" : ""}
            />
          </div>
          <div className="hudButtons">
            <button
              className="active"
              onClick={() =>
                desktop
                  ? action("compact")
                  : window.open(
                      "?compact=1",
                      "progress",
                      "width=540,height=620",
                    )
              }
            >
              <PanelsTopLeft size={17} />
              {desktop && hud.visible ? "Ocultar" : "Mostrar"} overlay
            </button>
            {desktop && (
              <button onClick={() => action("center_overlay")}>
                <Crosshair size={16} />
                Centralizar
              </button>
            )}
          </div>
          <p>
            {desktop && !hud.shortcut
              ? "Atalho indisponível. Use o menu da bandeja."
              : "Ctrl + Shift + F10 alterna o overlay no Windows."}{" "}
            A fila acompanha a seleção em Progresso.
          </p>
          <label>
            Exibição
            <select
              value={o.mode}
              onChange={(e) => edit({ mode: e.target.value })}
            >
              {Object.entries({
                manual: "Manual",
                always: "Sempre",
                game: "Em partida",
                outside: "Fora da partida",
                selection: "Seleção de campeões",
              }).map(([k, v]) => (
                <option key={k} value={k}>
                  {v}
                </option>
              ))}
            </select>
          </label>
          {check("locked", "Travar posição")}
          {check("passthrough", "Passar cliques para o jogo")}
          <p>
            {o.passthrough || o.locked
              ? "Desative a trava e a passagem de cliques para mover."
              : "Arraste a janela do overlay para reposicioná-la."}{" "}
            Use o LoL em janela sem bordas.
          </p>
        </section>
      </div>
      <div>
        <section>
          <h3>Modelos</h3>
          <div className="hudButtons">
            <button
              onClick={() =>
                edit({
                  width: 300,
                  font: 13,
                  color: "#71e3c1",
                  opacity: 85,
                  transparent: false,
                  widgets: ["rank", "session"],
                })
              }
            >
              Minimalista
            </button>
            <button
              onClick={() =>
                edit({
                  ...defaultOverlay,
                  streamer: o.streamer,
                  alias: o.alias,
                  mode: o.mode,
                  locked: o.locked,
                  passthrough: o.passthrough,
                })
              }
            >
              Completo
            </button>
            <button
              onClick={() =>
                edit({
                  width: 360,
                  font: 16,
                  opacity: 86,
                  transparent: false,
                  color: "#b9a1ff",
                  streamer: true,
                  widgets: ["profile", "rank", "history", "session", "live"],
                })
              }
            >
              Streamer
            </button>
          </div>
          <h3>Informações</h3>
          <div className="hudChoices">
            {Object.entries(widgets).map(([k, v]) => (
              <label key={k}>
                <input
                  type="checkbox"
                  checked={o.widgets.includes(k)}
                  disabled={o.widgets.length === 1 && o.widgets.includes(k)}
                  onChange={(e) =>
                    edit({
                      widgets: e.target.checked
                        ? [...o.widgets, k]
                        : o.widgets.filter((x) => x !== k),
                    })
                  }
                />
                {v}
              </label>
            ))}
          </div>
        </section>
        <section>
          <h3>Aparência</h3>
          {slider("width", "Largura", 280, 520)}
          {slider("font", "Fonte", 12, 19)}
          {slider("opacity", "Opacidade", 0, 100)}
          <label>
            Cor de destaque
            <input
              type="color"
              value={o.color}
              onChange={(e) => edit({ color: e.target.value })}
            />
            {o.color}
          </label>
          {check("transparent", "Fundo transparente")}
        </section>
        <section>
          <h3>Privacidade</h3>
          {check("streamer", "Modo Streamer")}
          {o.streamer && (
            <label>
              Apelido
              <input
                type="text"
                maxLength={28}
                placeholder="Jogador"
                value={o.alias}
                onChange={(e) => edit({ alias: e.target.value })}
              />
            </label>
          )}
          <p>
            Oculta nick, tag e ícone no overlay e no perfil de Progresso. Para
            transmitir, capture a janela Nexus • Overlay no OBS.
          </p>
        </section>
      </div>
    </div>
  );
}
