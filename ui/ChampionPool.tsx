import { useState } from "react";
import { Users } from "lucide-react";
export type Champion = {
  id: number;
  games: number;
  wins: number;
  totals: number[] | null;
};
const rate = (x: Champion) => x.wins / x.games;
const kda = (x: Champion) =>
  x.totals ? (x.totals[0] + x.totals[2]) / Math.max(1, x.totals[1]) : -1;
export function ChampionPool({
  pool,
  ok,
  champ,
  cdn,
}: {
  pool: Champion[];
  ok: boolean;
  champ: (id: number) => { name: string; id: string } | undefined;
  cdn: string;
}) {
  const [sort, order] = useState("games"),
    [min, minimum] = useState(1);
  const value = (x: Champion) =>
    sort === "rate" ? rate(x) : sort === "kda" ? kda(x) : x.games;
  const rows = pool
    .filter((x) => x.games >= min)
    .sort(
      (a, b) =>
        value(b) - value(a) ||
        b.games - a.games ||
        rate(b) - rate(a) ||
        a.id - b.id,
    );
  const count = pool.reduce((sum, row) => sum + row.games, 0);
  return (
    <section className="pool">
      <div className="tools">
        <h3>
          <Users size={18} />
          Champion Pool
        </h3>
        <select
          aria-label="Ordenar campeões"
          value={sort}
          onChange={(e) => order(e.target.value)}
        >
          <option value="games">Mais jogados</option>
          <option value="rate">Taxa de vitória</option>
          <option value="kda">Maior KDA</option>
        </select>
        <select
          aria-label="Mínimo de jogos"
          value={min}
          onChange={(e) => minimum(+e.target.value)}
        >
          {[1, 3, 5, 10].map((n) => (
            <option key={n} value={n}>
              {n === 1 ? "Todos" : n + "+ jogos"}
            </option>
          ))}
        </select>
      </div>
      <small>
        {count} {count === 1 ? "partida analisada" : "partidas analisadas"}{" "}
        nesta fila ·{" "}
        {ok
          ? "até 60 jogos recentes de todos os modos"
          : "histórico parcial ou indisponível"}
      </small>
      {rows.length ? (
        <div className="poolTable">
          <table>
            <thead>
              <tr>
                <th>Campeão</th>
                <th>Jogos</th>
                <th>V / D</th>
                <th>Vitórias</th>
                <th>KDA</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((x) => {
                const character = champ(x.id);
                return (
                  <tr key={x.id}>
                    <th scope="row">
                      <div>
                        {character && (
                          <img
                            src={cdn + "champion/" + character.id + ".png"}
                            loading="lazy"
                            alt=""
                          />
                        )}
                        {character?.name ?? "#" + x.id}
                      </div>
                    </th>
                    <td>{x.games}</td>
                    <td>
                      {x.wins} / {x.games - x.wins}
                    </td>
                    <td>
                      <span className={rate(x) >= 0.5 ? "won" : "lost"}>
                        {(100 * rate(x)).toLocaleString("pt-BR", {
                          maximumFractionDigits: 1,
                        })}
                        %
                      </span>
                    </td>
                    <td title={x.totals?.join(" / ")}>
                      {!x.totals
                        ? "—"
                        : x.totals[1] === 0
                          ? "Sem mortes"
                          : kda(x).toFixed(2).replace(".", ",")}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      ) : (
        <p>
          {count
            ? "Nenhum campeão atingiu o mínimo de jogos."
            : "Sem partidas identificadas nesta fila."}
        </p>
      )}
      {!!rows.length && (
        <small>
          KDA acumulado = (abates + assistências) ÷ mortes. Para ordenar, zero
          mortes conta como uma.
        </small>
      )}
    </section>
  );
}
