// Perfil típico, independente da build. Fonte dos IDs: Data Dragon 16.24.1.
// Dano predominante, tanque, linha de frente e controle forte.
export const traits: Record<
  number,
  ["F" | "M" | "H" | "S", number, number, number]
> = {
  266: ["F", 0, 1, 1], // Aatrox
  103: ["M", 0, 0, 1], // Ahri
  84: ["M", 0, 0, 0], // Akali
  166: ["F", 0, 0, 0], // Akshan
  12: ["S", 1, 1, 1], // Alistar
  799: ["F", 0, 1, 0], // Ambessa
  32: ["M", 1, 1, 1], // Amumu
  34: ["M", 0, 0, 1], // Anivia
  1: ["M", 0, 0, 1], // Annie
  523: ["F", 0, 0, 0], // Aphelios
  22: ["F", 0, 0, 1], // Ashe
  136: ["M", 0, 0, 1], // AurelionSol
  893: ["M", 0, 0, 0], // Aurora
  268: ["M", 0, 0, 1], // Azir
  432: ["S", 0, 0, 1], // Bard
  200: ["F", 0, 0, 1], // Belveth
  53: ["S", 1, 1, 1], // Blitzcrank
  63: ["M", 0, 0, 1], // Brand
  201: ["S", 1, 1, 1], // Braum
  233: ["F", 0, 1, 1], // Briar
  51: ["F", 0, 0, 0], // Caitlyn
  164: ["F", 0, 1, 1], // Camille
  69: ["M", 0, 0, 1], // Cassiopeia
  31: ["M", 1, 1, 1], // Chogath
  42: ["F", 0, 0, 0], // Corki
  122: ["F", 0, 1, 0], // Darius
  131: ["M", 0, 0, 1], // Diana
  119: ["F", 0, 0, 0], // Draven
  36: ["F", 1, 1, 0], // DrMundo
  245: ["M", 0, 0, 1], // Ekko
  60: ["M", 0, 0, 1], // Elise
  28: ["M", 0, 0, 0], // Evelynn
  81: ["H", 0, 0, 0], // Ezreal
  9: ["M", 0, 0, 1], // Fiddlesticks
  114: ["F", 0, 0, 0], // Fiora
  105: ["M", 0, 0, 0], // Fizz
  3: ["M", 1, 1, 1], // Galio
  41: ["F", 0, 0, 0], // Gangplank
  86: ["F", 0, 1, 0], // Garen
  150: ["F", 0, 1, 1], // Gnar
  79: ["M", 1, 1, 1], // Gragas
  104: ["F", 0, 0, 0], // Graves
  887: ["M", 0, 0, 0], // Gwen
  120: ["F", 0, 1, 1], // Hecarim
  74: ["M", 0, 0, 1], // Heimerdinger
  910: ["M", 0, 0, 1], // Hwei
  420: ["F", 0, 1, 0], // Illaoi
  39: ["F", 0, 0, 0], // Irelia
  427: ["S", 0, 0, 1], // Ivern
  40: ["S", 0, 0, 1], // Janna
  59: ["F", 0, 1, 1], // JarvanIV
  24: ["H", 0, 1, 1], // Jax
  126: ["F", 0, 0, 0], // Jayce
  202: ["F", 0, 0, 1], // Jhin
  222: ["F", 0, 0, 0], // Jinx
  145: ["H", 0, 0, 0], // Kaisa
  429: ["F", 0, 0, 0], // Kalista
  43: ["M", 0, 0, 0], // Karma
  30: ["M", 0, 0, 0], // Karthus
  38: ["M", 0, 0, 0], // Kassadin
  55: ["M", 0, 0, 0], // Katarina
  10: ["H", 0, 0, 0], // Kayle
  141: ["F", 0, 0, 0], // Kayn
  85: ["M", 0, 0, 1], // Kennen
  121: ["F", 0, 0, 0], // Khazix
  203: ["F", 0, 0, 0], // Kindred
  240: ["F", 0, 1, 1], // Kled
  96: ["H", 0, 0, 0], // KogMaw
  897: ["F", 1, 1, 1], // KSante
  7: ["M", 0, 0, 0], // Leblanc
  64: ["F", 0, 0, 0], // LeeSin
  89: ["S", 1, 1, 1], // Leona
  876: ["M", 0, 0, 0], // Lillia
  127: ["M", 0, 0, 1], // Lissandra
  236: ["F", 0, 0, 0], // Lucian
  117: ["S", 0, 0, 1], // Lulu
  99: ["M", 0, 0, 1], // Lux
  54: ["M", 1, 1, 1], // Malphite
  90: ["M", 0, 0, 1], // Malzahar
  57: ["S", 1, 1, 1], // Maokai
  11: ["F", 0, 0, 0], // MasterYi
  800: ["M", 0, 0, 0], // Mel
  902: ["S", 0, 0, 1], // Milio
  21: ["F", 0, 0, 0], // MissFortune
  62: ["F", 0, 0, 1], // MonkeyKing
  82: ["M", 0, 1, 0], // Mordekaiser
  25: ["M", 0, 0, 1], // Morgana
  950: ["F", 0, 0, 0], // Naafiri
  267: ["S", 0, 0, 1], // Nami
  75: ["F", 0, 1, 0], // Nasus
  111: ["S", 1, 1, 1], // Nautilus
  518: ["M", 0, 0, 1], // Neeko
  76: ["M", 0, 0, 0], // Nidalee
  895: ["F", 0, 0, 0], // Nilah
  56: ["F", 0, 0, 1], // Nocturne
  20: ["M", 1, 1, 1], // Nunu
  2: ["F", 0, 1, 0], // Olaf
  61: ["M", 0, 0, 1], // Orianna
  516: ["S", 1, 1, 1], // Ornn
  80: ["F", 0, 0, 1], // Pantheon
  78: ["F", 1, 1, 1], // Poppy
  555: ["F", 0, 0, 1], // Pyke
  246: ["F", 0, 0, 1], // Qiyana
  133: ["F", 0, 0, 0], // Quinn
  497: ["S", 0, 0, 1], // Rakan
  33: ["S", 1, 1, 1], // Rammus
  421: ["F", 0, 1, 1], // RekSai
  526: ["S", 1, 1, 1], // Rell
  888: ["S", 0, 0, 1], // Renata
  58: ["F", 0, 1, 1], // Renekton
  107: ["F", 0, 0, 0], // Rengar
  92: ["F", 0, 0, 1], // Riven
  68: ["M", 0, 0, 0], // Rumble
  13: ["M", 0, 0, 1], // Ryze
  360: ["F", 0, 0, 0], // Samira
  113: ["S", 1, 1, 1], // Sejuani
  235: ["F", 0, 0, 1], // Senna
  147: ["M", 0, 0, 1], // Seraphine
  875: ["F", 0, 1, 1], // Sett
  35: ["H", 0, 0, 0], // Shaco
  98: ["S", 1, 1, 1], // Shen
  102: ["H", 0, 1, 0], // Shyvana
  27: ["M", 0, 1, 1], // Singed
  14: ["F", 1, 1, 1], // Sion
  15: ["F", 0, 0, 0], // Sivir
  72: ["F", 1, 1, 1], // Skarner
  901: ["F", 0, 0, 0], // Smolder
  37: ["M", 0, 0, 1], // Sona
  16: ["S", 0, 0, 0], // Soraka
  50: ["M", 0, 1, 1], // Swain
  517: ["M", 0, 0, 0], // Sylas
  134: ["M", 0, 0, 1], // Syndra
  223: ["S", 1, 1, 1], // TahmKench
  163: ["M", 0, 0, 1], // Taliyah
  91: ["F", 0, 0, 0], // Talon
  44: ["S", 1, 1, 1], // Taric
  17: ["M", 0, 0, 0], // Teemo
  412: ["S", 0, 0, 1], // Thresh
  18: ["F", 0, 0, 0], // Tristana
  48: ["F", 0, 1, 0], // Trundle
  23: ["F", 0, 0, 0], // Tryndamere
  4: ["M", 0, 0, 1], // TwistedFate
  29: ["F", 0, 0, 0], // Twitch
  77: ["H", 0, 1, 1], // Udyr
  6: ["F", 0, 1, 0], // Urgot
  110: ["H", 0, 0, 1], // Varus
  67: ["F", 0, 0, 0], // Vayne
  45: ["M", 0, 0, 1], // Veigar
  161: ["M", 0, 0, 0], // Velkoz
  711: ["M", 0, 0, 1], // Vex
  254: ["F", 0, 1, 1], // Vi
  234: ["F", 0, 0, 0], // Viego
  112: ["M", 0, 0, 1], // Viktor
  8: ["M", 0, 0, 0], // Vladimir
  106: ["H", 0, 1, 1], // Volibear
  19: ["H", 0, 1, 1], // Warwick
  498: ["F", 0, 0, 1], // Xayah
  101: ["M", 0, 0, 1], // Xerath
  5: ["F", 0, 1, 0], // XinZhao
  157: ["F", 0, 0, 1], // Yasuo
  777: ["H", 0, 0, 1], // Yone
  83: ["F", 0, 1, 0], // Yorick
  804: ["F", 0, 0, 0], // Yunara
  350: ["S", 0, 0, 0], // Yuumi
  904: ["F", 0, 1, 0], // Zaahen
  154: ["M", 1, 1, 1], // Zac
  238: ["F", 0, 0, 0], // Zed
  221: ["F", 0, 0, 0], // Zeri
  115: ["M", 0, 0, 0], // Ziggs
  26: ["M", 0, 0, 1], // Zilean
  142: ["M", 0, 0, 1], // Zoe
  143: ["M", 0, 0, 1], // Zyra
};

export function analyze(ids: number[]) {
  const known = ids.map((id) => traits[id]).filter(Boolean);
  const count = (type: string) => known.filter((t) => t[0] === type).length;
  const physical = count("F"),
    magic = count("M"),
    mixed = count("H");
  const heavy =
    physical >= 3 && physical > magic + mixed
      ? "F"
      : magic >= 3 && magic > physical + mixed
        ? "M"
        : null;
  const gaps = known.length
    ? [1, 2, 3].filter((i) => !known.some((t) => t[i]))
    : [];
  return { physical, magic, mixed, heavy, gaps, known: known.length };
}
export const labels = ["", "Tanque", "Linha de frente", "Controle de grupo"];
export function rank(allies: number[], mine: number, options: number[]) {
  const { gaps, heavy } = analyze(allies.filter((_, i) => i !== mine));
  return options
    .map((id) => {
      const t = traits[id],
        reasons: string[] = [];
      let score = 0;
      if (t) {
        if (heavy && t[0] !== heavy && t[0] !== "S") {
          score += t[0] === "H" ? 1 : 3;
          reasons.push(
            t[0] === "M"
              ? "Dano mágico"
              : t[0] === "F"
                ? "Dano físico"
                : "Dano misto",
          );
        }
        for (const i of gaps)
          if (t[i]) {
            reasons.push(labels[i]);
            score += i === 2 ? 2 : 1;
          }
      }
      return { id, reasons, score };
    })
    .sort((a, b) => b.score - a.score);
}
