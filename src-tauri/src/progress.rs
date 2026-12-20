use serde::Serialize;
use serde_json::Value;

pub const QUEUES: [(u64, &str); 2] = [(420, "RANKED_SOLO_5x5"), (440, "RANKED_FLEX_SR")];

#[derive(Default, Serialize)]
pub struct Progress {
    #[serde(skip)]
    pub account: String,
    pub pages: Vec<crate::loadout::Page>,
    pub name: String,
    pub icon: Option<u64>,
    pub queues: Vec<Queue>,
    pub live: Option<Live>,
}
#[derive(Serialize)]
pub struct Queue {
    #[serde(skip)]
    pub results: Vec<Finished>,
    pub days: Vec<Day>,
    pub steps: Vec<RankStep>,
    pub partial_lp: bool,
    pub records: crate::report::Records,
    pub points: Option<i64>,
    pub goal: Option<Goal>,
    pub pool: Vec<Champion>,
    pub tier: String,
    pub division: String,
    pub lp: Option<i64>,
    pub delta: Option<i64>,
    pub wins: Option<u64>,
    pub losses: Option<u64>,
    pub games: Vec<Game>,
    pub streak: usize,
    pub ongoing: bool,
    pub history_ok: bool,
    pub series: Vec<(i64, i64)>,
    pub changes: Vec<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, serde::Deserialize)]
pub struct Goal {
    pub target: i64,
    pub gain: i64,
    pub start: i64,
}

#[derive(Default, Serialize)]
pub struct Champion {
    pub id: u64,
    pub games: usize,
    pub wins: usize,
    pub totals: Option<[u64; 3]>,
}

fn pool(games: &[Game]) -> Vec<Champion> {
    let mut rows = std::collections::BTreeMap::new();
    for g in games {
        let row = rows.entry(g.champion).or_insert(Champion {
            id: g.champion,
            totals: Some([0; 3]),
            ..Default::default()
        });
        row.games += 1;
        row.wins += usize::from(g.win);
        row.totals = row
            .totals
            .zip(g.kda)
            .map(|(old, new)| std::array::from_fn(|i| old[i].saturating_add(new[i])));
    }
    rows.into_values().collect()
}
#[derive(Serialize)]
pub struct Game {
    #[serde(skip)]
    pub(crate) source: crate::performance::Source,
    pub analysis: crate::performance::Details,
    pub date: Option<u64>,
    pub seconds: Option<u64>,
    pub farm: Option<u64>,
    pub damage: Option<u64>,
    pub gold: Option<u64>,
    pub vision: Option<u64>,
    pub comparison: std::collections::BTreeMap<&'static str, crate::report::Comparison>,
    pub champion: u64,
    pub win: bool,
    pub kda: Option<[u64; 3]>,
}
#[derive(Serialize)]
pub struct Live {
    pub champion: String,
    pub seconds: u64,
    pub level: Option<u64>,
    pub gold: Option<u64>,
    pub cs: Option<u64>,
    pub vision: Option<u64>,
    pub kda: Option<[u64; 3]>,
}
pub(crate) fn kda(v: &Value) -> Option<[u64; 3]> {
    Some([
        v["kills"].as_u64()?,
        v["deaths"].as_u64()?,
        v["assists"].as_u64()?,
    ])
}
pub fn live(v: &Value) -> Option<Live> {
    let a = &v["activePlayer"];
    let players = v["allPlayers"].as_array()?;
    let key = if a["riotId"].as_str().is_some_and(|s| !s.is_empty())
        && players.iter().any(|p| p["riotId"].is_string())
    {
        "riotId"
    } else {
        "summonerName"
    };
    let id = a[key].as_str().filter(|s| !s.is_empty())?;
    let mut matches = players.iter().filter(|p| p[key] == id);
    let p = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    let s = &p["scores"];
    Some(Live {
        champion: p["championName"].as_str()?.into(),
        seconds: v["gameData"]["gameTime"].as_f64()?.max(0.) as u64,
        level: p["level"].as_u64(),
        gold: a["currentGold"].as_f64().map(|x| x as u64),
        cs: s["creepScore"].as_u64(),
        vision: s["wardScore"].as_f64().map(|x| x as u64),
        kda: kda(s),
    })
}

fn game(g: &Value, me: &Value) -> Option<Game> {
    let players = g["participants"].as_array()?;
    let identities = g["participantIdentities"].as_array();
    let p = if players.len() == 1 && identities.is_none_or(|i| i.is_empty()) {
        players.first()?
    } else {
        let who = identities?.iter().find(|i| {
            let p = &i["player"];
            if p["puuid"].as_str().is_some_and(|s| !s.is_empty()) {
                p["puuid"] == me["puuid"]
            } else {
                p["summonerId"].as_u64().is_some_and(|id| id > 0)
                    && p["summonerId"] == me["summonerId"]
            }
        })?;
        let id = who["participantId"].as_u64()?;
        players.iter().find(|p| p["participantId"] == id)?
    };
    let stats = &p["stats"];
    Some(Game {
        source: crate::performance::Source::new(g, p),
        analysis: crate::performance::Details::new(g, p),
        date: g["gameCreation"].as_u64().filter(|n| *n > 0),
        seconds: g["gameDuration"].as_u64().filter(|n| *n > 0),
        farm: stats["totalMinionsKilled"]
            .as_u64()
            .zip(stats["neutralMinionsKilled"].as_u64())
            .and_then(|(a, b)| a.checked_add(b)),
        damage: stats["totalDamageDealtToChampions"].as_u64(),
        gold: stats["goldEarned"].as_u64(),
        vision: stats["visionScore"].as_u64(),
        comparison: Default::default(),
        champion: p["championId"].as_u64()?,
        win: stats["win"].as_bool()?,
        kda: kda(stats),
    })
}
pub(crate) fn points(tier: &str, division: &str, lp: i64) -> Option<i64> {
    if matches!(tier, "MASTER" | "GRANDMASTER" | "CHALLENGER") {
        return Some(2800 + lp);
    }
    let tier = [
        "IRON", "BRONZE", "SILVER", "GOLD", "PLATINUM", "EMERALD", "DIAMOND",
    ]
    .iter()
    .position(|x| *x == tier)?;
    let div = ["IV", "III", "II", "I"]
        .iter()
        .position(|x| *x == division)?;
    Some((tier * 400 + div * 100) as i64 + lp)
}
// IV through I for each tier, then the three undivided ranks.
pub(crate) fn grade(tier: &str, division: &str) -> Option<i64> {
    match tier {
        "MASTER" => Some(28),
        "GRANDMASTER" => Some(29),
        "CHALLENGER" => Some(30),
        _ => points(tier, division, 0).map(|p| p / 100),
    }
}
pub struct Finished {
    pub id: i64,
    pub ended: i64,
    pub duration: Option<u64>,
    pub win: bool,
}
#[derive(Serialize)]
pub struct RankStep {
    pub stamp: String,
    pub before: i64,
    pub after: i64,
}
#[derive(Serialize)]
pub struct Day {
    pub seconds: Option<u64>,
    pub timed: u64,
    pub date: String,
    pub wins: u64,
    pub losses: u64,
    pub delta: Option<i64>,
    pub partial_lp: bool,
}

pub(crate) fn ranked<'a>(rank: &'a Value, key: &str) -> &'a Value {
    rank["queueMap"]
        .get(key)
        .or_else(|| {
            rank["queues"]
                .as_array()?
                .iter()
                .find(|q| q["queueType"] == key)
        })
        .unwrap_or(&Value::Null)
}
pub fn build(me: &Value, rank: &Value, history: Option<&[Value]>) -> Option<Progress> {
    let account = me["puuid"].as_str().filter(|s| !s.is_empty())?;
    let mut name = me["gameName"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| me["displayName"].as_str())?
        .to_owned();
    if let Some(tag) = me["tagLine"].as_str().filter(|s| !s.is_empty()) {
        name.push('#');
        name.push_str(tag);
    }
    let mut result = Progress {
        account: account.into(),
        name,
        icon: me["profileIconId"].as_u64(),
        ..Default::default()
    };
    for (qid, key) in QUEUES {
        let r = ranked(rank, key);
        let tier = r["tier"].as_str().unwrap_or("");
        let div = r["division"]
            .as_str()
            .or_else(|| r["rank"].as_str())
            .unwrap_or("");
        let lp = r["leaguePoints"].as_i64().filter(|x| {
            (0..=100000).contains(x) && !tier.is_empty() && tier != "NONE" && tier != "UNRANKED"
        });
        let mut results = Vec::new();
        let mut games = Vec::new();
        let mut history_ok = history.is_some();
        for g in history.unwrap_or_default().iter().filter(|g| {
            g["queueId"] == qid
                && g["endOfGameResult"] != "Abort_AntiCheatExit"
                && g["endOfGameResult"] != "Abort_TooFewPlayers"
                && g["endOfGameResult"] != "Remake"
        }) {
            if let Some(row) = game(g, me) {
                let ended = row
                    .date
                    .and_then(|ms| (ms / 1000).checked_add(row.seconds.unwrap_or(0)))
                    .and_then(|t| i64::try_from(t).ok());
                if let (Some(id), Some(ended)) = (g["gameId"].as_i64().filter(|id| *id > 0), ended)
                {
                    results.push(Finished {
                        id,
                        ended,
                        duration: row.seconds,
                        win: row.win,
                    });
                }
                games.push(row)
            } else {
                history_ok = false;
            }
        }
        let streak = games.iter().take_while(|g| g.win).count();
        let ongoing = streak > 0 && streak == games.len();
        let pool = pool(&games);
        let records = crate::report::records(&games);
        crate::report::compare(&mut games);
        games.truncate(10);
        result.queues.push(Queue {
            records,
            pool,
            goal: None,
            points: lp.and_then(|n| points(tier, div, n)),
            tier: tier.into(),
            division: div.into(),
            lp,
            results,
            days: vec![],
            steps: vec![],
            partial_lp: false,
            delta: None,
            wins: None,
            losses: None,
            games,
            streak,
            ongoing,
            history_ok,
            series: Vec::new(),
            changes: vec![],
        });
    }
    Some(result)
}
