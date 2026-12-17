import { useEffect, useRef, useState } from "react";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { isTauri } from "@tauri-apps/api/core";
import { Download } from "lucide-react";
import config from "../src-tauri/tauri.conf.json";

export const appVersion = config.version;

export function Updates({ blocked }: { blocked: boolean }) {
  const [message, describe] = useState(
    "Consulte as versões publicadas no GitHub.",
  );
  const [available, offer] = useState("");
  const [busy, working] = useState(false);
  const pending = useRef<Update | null>(null);
  const mounted = useRef(true);
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      void pending.current?.close().catch(() => {});
    };
  }, []);
  async function checkLatest() {
    if (busy) return;
    working(true);
    describe("Consultando o GitHub…");
    try {
      const update = await check({ timeout: 15000 });
      if (!mounted.current) {
        await update?.close();
        return;
      }
      pending.current = update;
      offer(update?.version || "");
      describe(
        update
          ? "A assinatura será verificada antes da instalação. O Nexus será reiniciado."
          : "Você já tem a versão mais recente.",
      );
    } catch {
      describe(
        "Não foi possível consultar as versões. Verifique sua conexão e tente novamente.",
      );
    } finally {
      working(false);
    }
  }
  async function install() {
    const update = pending.current;
    if (!update || busy || blocked) return;
    working(true);
    describe("Iniciando download…");
    let size = 0,
      done = 0;
    try {
      await update.downloadAndInstall(
        (event) => {
          if (event.event === "Started") size = event.data.contentLength || 0;
          if (event.event === "Progress") {
            done += event.data.chunkLength;
            describe(
              size
                ? "Baixando • " + Math.round((100 * done) / size) + "%"
                : "Baixando atualização…",
            );
          }
          if (event.event === "Finished")
            describe("Verificando assinatura e versão…");
        },
        { timeout: 120000, restartAfterInstall: true },
      );
      describe("Instalador iniciado.");
    } catch {
      describe(
        "Não foi possível baixar, validar ou instalar a atualização. A versão atual foi mantida.",
      );
      working(false);
    }
  }
  return (
    <section>
      <h3>
        <Download size={18} /> Atualizações • Nexus {appVersion}
      </h3>
      <p aria-live="polite">
        {isTauri() ? message : "Disponível no aplicativo para Windows."}
      </p>
      {available && blocked && (
        <p>Aguarde o fim da fila ou partida para instalar.</p>
      )}
      <button
        disabled={!isTauri() || busy || (!!available && blocked)}
        onClick={available ? install : checkLatest}
      >
        {available
          ? "Instalar versão " + available + " e reiniciar"
          : "Verificar atualizações"}
      </button>
    </section>
  );
}
