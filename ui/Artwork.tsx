import { useState } from "react";

export type Skin = {
  id: number;
  name: string;
  chromas?: Skin[];
  colors?: string[];
  splashPath?: string;
  tilePath?: string;
  chromaPath?: string;
  loadScreenPath?: string;
};

const assets =
  "https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/default/";
function asset(path?: string) {
  const relative = path?.toLowerCase().split("/lol-game-data/assets/")[1];
  return relative?.startsWith("assets/") && !relative.includes("..")
    ? assets + relative
    : "";
}

export function Artwork({ skin, alias }: { skin: Skin; alias?: string }) {
  const [index, retry] = useState(0);
  const [zoom, expand] = useState(false);
  const chroma = !!skin.colors;
  const splash =
    alias && !chroma
      ? "https://ddragon.leagueoflegends.com/cdn/img/champion/splash/" +
        encodeURIComponent(alias) +
        "_" +
        (skin.id % 1000) +
        ".jpg"
      : "";
  const sources = Array.from(
    new Set(
      (chroma
        ? [asset(skin.chromaPath), asset(skin.tilePath)]
        : [
            asset(skin.splashPath),
            splash,
            asset(skin.tilePath),
            asset(skin.loadScreenPath),
          ]
      ).filter(Boolean),
    ),
  );
  if (!sources[index])
    return <div className="art unavailable">Imagem indisponível</div>;
  return (
    <>
      <button
        type="button"
        className={"art" + (chroma ? " chroma" : "")}
        title={"Ampliar " + skin.name}
        onClick={() => expand(true)}
      >
        <img
          loading="lazy"
          decoding="async"
          referrerPolicy="no-referrer"
          alt={skin.name}
          src={sources[index]}
          onError={() => retry(index + 1)}
        />
      </button>
      {zoom && (
        <dialog
          ref={(node) => {
            if (node && !node.open) node.showModal();
          }}
          onClose={() => expand(false)}
          onClick={() => expand(false)}
        >
          <img
            src={sources[index]}
            alt={skin.name}
            referrerPolicy="no-referrer"
          />
          <div className="line">
            <b>{skin.name}</b>
            <button>Fechar</button>
          </div>
        </dialog>
      )}
    </>
  );
}
