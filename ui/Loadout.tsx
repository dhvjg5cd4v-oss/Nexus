export type Page = { id: number; name: string };
export type Profile = { page: Page | null; spells: [number, number] | null };
export const demoPages = [
  { id: 1, name: "Precisão • exemplo" },
  { id: 2, name: "Feitiçaria • exemplo" },
];
const spells: Record<number, string> = {
  1: "Purificar",
  3: "Exaustão",
  4: "Flash",
  6: "Fantasma",
  7: "Curar",
  11: "Golpear",
  12: "Teleporte",
  14: "Incendiar",
  21: "Barreira",
};
export function Loadout({
  name,
  role,
  pages,
  value = { page: null, spells: null },
  save,
}: {
  name: string;
  role: string;
  pages: Page[];
  value?: Profile;
  save: (p: Profile) => void;
}) {
  const page = value.page;
  const pair = value.spells ?? [0, 0];
  const missing =
    page && !pages.some((p) => p.id === page.id && p.name === page.name);
  const incomplete = pair.includes(0) && pair.some(Boolean);
  return (
    <details className="loadout">
      <summary aria-label={"Runas e feitiços de " + name}>
        {page?.name || "Runas"} ·{" "}
        {value.spells && !incomplete
          ? pair.map((x) => spells[x]).join(" / ")
          : "Feitiços"}
      </summary>
      <small>Página de runas do LoL</small>
      <select
        aria-label={"Runas de " + name}
        value={missing ? "missing" : (page?.id ?? "")}
        onChange={(e) =>
          save({
            ...value,
            page: pages.find((p) => p.id === Number(e.target.value)) ?? null,
          })
        }
      >
        <option value="">Manter página atual</option>
        {missing && (
          <option disabled value="missing">
            {page.name} (indisponível)
          </option>
        )}
        {pages.map((p) => (
          <option key={p.id} value={p.id}>
            {p.name}
          </option>
        ))}
      </select>
      {!pages.length && (
        <small>Abra o LoL para carregar as páginas salvas e válidas.</small>
      )}
      <div className="pair">
        {["D", "F"].map((key, i) => (
          <div key={key}>
            <small>Feitiço {key}</small>
            <select
              aria-label={key + " de " + name}
              value={pair[i]}
              onChange={(e) => {
                const next: [number, number] = [pair[0], pair[1]];
                const id = +e.target.value;
                if (id && next[1 - i] === id) next[1 - i] = next[i];
                next[i] = id;
                save({ ...value, spells: next.some(Boolean) ? next : null });
              }}
            >
              <option value={0}>—</option>
              {Object.entries(spells).map(([id, label]) => (
                <option key={id} value={id}>
                  {label}
                </option>
              ))}
            </select>
          </div>
        ))}
      </div>
      {incomplete ? (
        <small>Escolha D e F para aplicar o par.</small>
      ) : role === "jungle" && value.spells && !pair.includes(11) ? (
        <small>Jungle exige Golpear. O par não será aplicado.</small>
      ) : null}
      <small>
        Ative Auto Runas e Auto Spells no Dashboard para usar as escolhas após
        confirmar {name}.
      </small>
    </details>
  );
}
