// Searches share the active, authenticated loopback connection. Only explicit
// fields from the selected public profile leave this module.
use super::{Client, Result, Shared};
use crate::progress::{kda, ranked, QUEUES};
use futures_util::{stream, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::HashMap, time::Duration};
use tokio::sync::{mpsc, oneshot};

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Query {
    Region,
    Player(String),
    Match(u64),
}
pub struct Request {
    query: Query,
    reply: oneshot::Sender<Result<Value>>,
}
const OFFLINE: &str = "Entre no League of Legends para pesquisar.";
const UNAVAILABLE: &str = "Jogador indisponível. Confira o Riot ID e o servidor do cliente.";
pub async fn request(shared: &Shared, query: Query) -> Result<Value> {
    let tx = {
        let s = shared.lock().unwrap();
        if s.paused || !s.status.online {
            return Err(OFFLINE.into());
        }
        s.search.clone().ok_or(OFFLINE)?
    };
    let (reply, rx) = oneshot::channel();
    tx.try_send(Request { query, reply })
        .map_err(|_| "Pesquisa ocupada. Tente novamente.")?;
    tokio::time::timeout(Duration::from_secs(26), rx)
        .await
        .map_err(|_| "O cliente demorou para responder.")?
        .map_err(|_| OFFLINE)?
}
#[derive(Default)]
struct Selection {
    puuid: String,
    summoner: Option<u64>,
    account: Option<u64>,
    name: String,
    games: HashMap<u64, Option<Value>>,
}
pub(super) async fn serve(client: &Client, shared: &Shared) {
    let (tx, mut rx) = mpsc::channel(1);
    shared.lock().unwrap().search = Some(tx);
    let mut selected = Selection::default();
    while let Some(Request { query, reply }) = rx.recv().await {
        if reply.is_closed() {
            continue;
        }
        let result = match query {
            Query::Region => Ok(client
                .get("/riotclient/region-locale")
                .await
                .and_then(|r| {
                    r["region"]
                        .as_str()
                        .filter(|s| s.len() <= 12 && s.chars().all(|c| c.is_ascii_alphanumeric()))
                        .map(|region| json!(region))
                })
                .unwrap_or(Value::Null)),
            Query::Player(input) => lookup(client, &input, &mut selected).await,
            Query::Match(id) => details(client, id, &selected).await,
        };
        let _ = reply.send(result);
    }
}
fn split(input: &str) -> Result<(&str, &str)> {
    let (name, tag) = input
        .trim()
        .split_once('#')
        .ok_or("Use o formato Nome#TAG.")?;
    let (name, tag) = (name.trim(), tag.trim());
    if !(3..=16).contains(&name.chars().count())
        || !(3..=5).contains(&tag.chars().count())
        || name.chars().any(|c| c.is_control() || c == '#')
        || !tag.chars().all(char::is_alphanumeric)
    {
        return Err("Confira o nome (3 a 16 caracteres) e a tag (3 a 5 letras ou números).".into());
    }
    Ok((name, tag))
}
fn riot_id(p: &Value) -> Option<String> {
    let raw = format!("{}#{}", p["gameName"].as_str()?, p["tagLine"].as_str()?);
    let (name, tag) = split(&raw).ok()?;
    Some(format!("{name}#{tag}"))
}
fn valid_puuid(p: &Value) -> Option<&str> {
    p["puuid"].as_str().filter(|id| {
        !id.is_empty()
            && id.len() <= 128
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    })
}
fn encoded(s: &str) -> String {
    form_urlencoded::byte_serialize(s.as_bytes()).collect()
}
fn verify(p: &Value, expected: &str, uid: &str) -> Result<String> {
    if p["privacy"]
        .as_str()
        .is_some_and(|s| s.eq_ignore_ascii_case("PRIVATE"))
    {
        return Err("O perfil deste jogador é privado.".into());
    }
    let name = riot_id(p).ok_or(UNAVAILABLE)?;
    if valid_puuid(p) != Some(uid) || name.to_lowercase() != expected.to_lowercase() {
        return Err(UNAVAILABLE.into());
    }
    Ok(name)
}
async fn lookup(client: &Client, input: &str, selected: &mut Selection) -> Result<Value> {
    let (name, tag) = split(input)?;
    let expected = format!("{name}#{tag}");
    let alias = client
        .get(&format!(
            "/lol-summoner/v1/alias/lookup?gameName={}&tagLine={}",
            encoded(name),
            encoded(tag)
        ))
        .await
        .unwrap_or_default();
    let player = if let Some(uid) = valid_puuid(&alias) {
        client
            .get(&format!("/lol-summoner/v2/summoners/puuid/{uid}"))
            .await
    } else {
        client
            .get(&format!(
                "/lol-summoner/v1/summoners?name={}",
                encoded(&expected)
            ))
            .await
    }
    .ok_or(UNAVAILABLE)?;
    let uid = valid_puuid(&alias)
        .or_else(|| valid_puuid(&player))
        .ok_or(UNAVAILABLE)?;
    let name = verify(&player, &expected, uid)?;
    let mut target = Selection {
        puuid: uid.into(),
        summoner: positive(&player["summonerId"]),
        account: positive(&player["accountId"]),
        name: name.to_lowercase(),
        games: HashMap::new(),
    };
    let (ranks, (games, note)) =
        tokio::join!(fetch_ranks(client, uid), fetch_history(client, &mut target));
    *selected = target;
    Ok(
        json!({"name":name,"level":player["summonerLevel"].as_u64(),"icon":player["profileIconId"].as_u64(),
        "ranks":ranks,"games":games,"complete":note.is_none(),"historyNote":note}),
    )
}
fn numeric(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str()?.parse().ok())
}
fn positive(v: &Value) -> Option<u64> {
    numeric(v).filter(|x| *x > 0)
}
fn rank_summary(rank: &Value) -> [Value; 2] {
    QUEUES.map(|(_, key)| {
        let r = ranked(rank, key);
        if !r.is_object() {
            return Value::Null;
        }
        let wins = numeric(&r["wins"]);
        // The client may return zero as a placeholder on third-party profiles.
        let losses = positive(&r["losses"]);
        json!({"tier":r["tier"].as_str(),"division":r["division"].as_str(),
               "lp":numeric(&r["leaguePoints"]),"wins":wins,"losses":losses})
    })
}
fn supplement(ranks: &mut [Value; 2], ladders: &Value, uid: &str) {
    for (r, (_, key)) in ranks.iter_mut().zip(QUEUES) {
        if !r.is_object() || !r["losses"].is_null() {
            continue;
        }
        let Some(ladder) = ladders
            .as_array()
            .and_then(|all| all.iter().find(|l| l["queueType"] == key))
        else {
            continue;
        };
        let entry = &ladder["requestedRankedEntry"];
        if entry["puuid"] != uid
            || numeric(&entry["wins"]) != numeric(&r["wins"])
            || entry["tier"].as_str().is_some_and(|tier| r["tier"] != tier)
        {
            continue;
        }
        if let Some(losses) = positive(&entry["losses"]) {
            r["losses"] = json!(losses);
        }
    }
}
async fn fetch_ranks(client: &Client, uid: &str) -> [Value; 2] {
    let rank = client
        .get(&format!("/lol-ranked/v1/ranked-stats/{uid}"))
        .await
        .unwrap_or_default();
    let mut ranks = rank_summary(&rank);
    if ranks
        .iter()
        .any(|r| positive(&r["wins"]).is_some() && r["losses"].is_null())
    {
        if let Some(ladders) = client
            .get(&format!("/lol-ranked/v1/league-ladders/{uid}"))
            .await
        {
            supplement(&mut ranks, &ladders, uid)
        }
    }
    ranks
}

fn history_rows(h: &Value) -> Option<&Vec<Value>> {
    h["games"]["games"]
        .as_array()
        .or_else(|| h["games"].as_array())
        .or_else(|| h.as_array())
}
fn game_id(g: &Value) -> Option<u64> {
    positive(&g["gameId"]).filter(|n| *n <= 9007199254740991)
}
fn playable(g: &Value) -> bool {
    !g["endOfGameResult"]
        .as_str()
        .is_some_and(|s| s == "Remake" || s.starts_with("Abort_"))
}
async fn fetch_history(
    client: &Client,
    target: &mut Selection,
) -> (Vec<Value>, Option<&'static str>) {
    let path = format!(
        "{}/lol-match-history/v1/products/lol/{}/matches",
        client.url, target.puuid
    );
    let mut limited = false;
    let mut attempts = [(20, 7), (10, 4)].into_iter();
    let page = loop {
        let Some((count, secs)) = attempts.next() else {
            return (vec![], Some("O histórico não respondeu a tempo."));
        };
        let response = client
            .http
            .get(&path)
            .query(&[("begIndex", 0), ("endIndex", count)])
            .timeout(Duration::from_secs(secs))
            .send()
            .await;
        let response = match response {
            Ok(r) => r,
            Err(e) if !limited && e.is_timeout() => {
                limited = true;
                continue;
            }
            Err(_) => {
                return (
                    vec![],
                    Some("Falha de comunicação com o histórico do cliente."),
                )
            }
        };
        match response.status().as_u16() {
            200 => match response.json::<Value>().await {
                Ok(v) => break v,
                Err(_) => return (vec![], Some("O cliente enviou um histórico incompleto.")),
            },
            401 | 403 => {
                return (
                    vec![],
                    Some("O cliente não autorizou a leitura deste histórico."),
                )
            }
            429 => {
                return (
                    vec![],
                    Some("Limite de consultas atingido. Aguarde antes de tentar novamente."),
                )
            }
            400 | 500..=599 if !limited => {
                limited = true;
                continue;
            }
            _ => {
                return (
                    vec![],
                    Some("O cliente não disponibilizou o histórico deste jogador."),
                )
            }
        }
    };
    let Some(rows) = history_rows(&page) else {
        return (vec![], Some("O formato do histórico não foi reconhecido."));
    };
    let mut rows: Vec<_> = rows.iter().filter(|g| playable(g)).cloned().collect();
    rows.sort_by_key(|g| std::cmp::Reverse(numeric(&g["gameCreation"]).unwrap_or_default()));
    let mut seen = std::collections::HashSet::new();
    rows.retain(|g| game_id(g).is_none_or(|id| seen.insert(id)));
    rows.truncate(20);
    // Some summaries omit the identity or result. Only look up games from
    // this verified profile, and require a matching participant in the detail.
    let missing: Vec<_> = rows
        .iter()
        .enumerate()
        .filter(|(_, g)| subject(g, target, true).is_none_or(|p| outcome(p).is_none()))
        .filter_map(|(i, g)| Some((i, game_id(g)?)))
        .collect();
    let mut requests = stream::iter(missing)
        .map(|(i, id)| async move {
            let game = client
                .get(&format!("/lol-match-history/v1/games/{id}"))
                .await;
            (i, id, game)
        })
        .buffer_unordered(3);
    let budget = tokio::time::sleep(Duration::from_secs(4));
    tokio::pin!(budget);
    loop {
        tokio::select! {
            _=&mut budget=>break,
            next=requests.next()=>match next{
                None=>break,
                Some((i,id,Some(g))) if game_id(&g)==Some(id)&&subject(&g,target,false).is_some()=>rows[i]=g,
                _=>{}
            }
        }
    }
    let (games, complete) = history(&Value::Array(rows), target);
    let note = if !complete && games.is_empty() {
        Some("O cliente retornou partidas, mas não confirmou o jogador ou o resultado.")
    } else if !complete {
        Some("Histórico parcial. Algumas partidas não puderam ser confirmadas.")
    } else if limited {
        Some("O cliente respondeu à consulta reduzida de até 10 partidas.")
    } else {
        None
    };
    (games, note)
}
fn outcome(p: &Value) -> Option<bool> {
    let win = &p["stats"]["win"];
    win.as_bool()
        .or_else(|| match win.as_str()?.to_ascii_lowercase().as_str() {
            "win" | "true" => Some(true),
            "fail" | "loss" | "false" => Some(false),
            _ => None,
        })
}
fn lane(p: &Value) -> Option<&'static str> {
    let t = &p["timeline"];
    match t["lane"].as_str()? {
        "MIDDLE" | "MID" => Some("Mid"),
        "TOP" => Some("Top"),
        "JUNGLE" => Some("Jungle"),
        "BOTTOM" | "BOT" => match t["role"].as_str()? {
            "DUO_SUPPORT" | "SUPPORT" => Some("Sup"),
            "DUO_CARRY" | "CARRY" => Some("ADC"),
            _ => None,
        },
        _ => None,
    }
}
fn stats(p: &Value) -> Value {
    let s = &p["stats"];
    let cs = s["totalMinionsKilled"]
        .as_u64()
        .zip(s["neutralMinionsKilled"].as_u64())
        .and_then(|(a, b)| a.checked_add(b));
    let items: Vec<_> = (0..7)
        .map(|i| s[format!("item{i}")].as_u64().filter(|v| *v > 0))
        .collect();
    json!({"champion":p["championId"].as_u64(),"kda":kda(s),"win":outcome(p),"cs":cs,
        "damage":s["totalDamageDealtToChampions"].as_u64(),"vision":s["visionScore"].as_u64(),"items":items,"role":lane(p)})
}
// Use the strongest identifier actually present. Never replace a conflicting
// PUUID with a display-name match. All-zero identifiers are placeholders.
fn identifies(p: &Value, t: &Selection) -> Option<bool> {
    if let Some(uid) = p["puuid"]
        .as_str()
        .filter(|id| id.chars().any(|c| c != '0' && c != '-'))
    {
        return Some(uid == t.puuid);
    }
    if let (Some(a), Some(b)) = (positive(&p["summonerId"]), t.summoner) {
        return Some(a == b);
    }
    if let (Some(a), Some(b)) = (
        positive(&p["currentAccountId"]).or_else(|| positive(&p["accountId"])),
        t.account,
    ) {
        return Some(a == b);
    }
    riot_id(p).map(|name| name.to_lowercase() == t.name)
}
fn subject<'a>(g: &'a Value, target: &Selection, allow_single: bool) -> Option<&'a Value> {
    let rows = g["participants"].as_array()?;
    let ids = g["participantIdentities"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if rows.len() == 1 && ids.len() <= 1 && allow_single {
        let row = &rows[0];
        if identifies(row, target) == Some(false)
            || ids
                .first()
                .is_some_and(|i| identifies(&i["player"], target) == Some(false))
        {
            return None;
        }
        return Some(row);
    }
    let mut found = ids
        .iter()
        .filter(|i| identifies(&i["player"], target) == Some(true));
    let participant_id = if let Some(who) = found.next() {
        if found.next().is_some() {
            return None;
        }
        Some(numeric(&who["participantId"])?)
    } else if ids.is_empty() {
        None
    } else {
        return None;
    };
    let mut matching = rows.iter().filter(|row| match participant_id {
        Some(id) => numeric(&row["participantId"]) == Some(id),
        None => identifies(row, target) == Some(true),
    });
    let row = matching.next()?;
    (matching.next().is_none() && identifies(row, target) != Some(false)).then_some(row)
}
fn history(h: &Value, target: &mut Selection) -> (Vec<Value>, bool) {
    let Some(rows) = history_rows(h) else {
        return (vec![], false);
    };
    let mut rows: Vec<_> = rows.iter().collect();
    rows.sort_by_key(|g| std::cmp::Reverse(numeric(&g["gameCreation"]).unwrap_or_default()));
    let mut games = Vec::new();
    let mut complete = true;
    for g in rows {
        if games.len() == 20 {
            break;
        }
        if !playable(g) {
            continue;
        }
        let Some(id) = game_id(g) else {
            complete = false;
            continue;
        };
        let Some(p) = subject(g, target, true) else {
            complete = false;
            continue;
        };
        if outcome(p).is_none() {
            complete = false;
            continue;
        }
        if target.games.contains_key(&id) {
            continue;
        }
        // Some client versions include the full scoreboard in the list.
        let board = if g["participants"].as_array().is_some_and(|v| v.len() >= 10) {
            scoreboard(g, id, target).ok()
        } else {
            None
        };
        target.games.insert(id, board);
        games.push(json!({"id":id,"date":numeric(&g["gameCreation"]),"seconds":numeric(&g["gameDuration"]),"queue":numeric(&g["queueId"]),"mode":g["gameMode"].as_str(),"player":stats(p)}));
    }
    (games, complete)
}
async fn details(client: &Client, id: u64, target: &Selection) -> Result<Value> {
    if let Some(board) = target
        .games
        .get(&id)
        .ok_or("Pesquise o jogador novamente.")?
    {
        return Ok(board.clone());
    }
    let g = client
        .get(&format!("/lol-match-history/v1/games/{id}"))
        .await
        .ok_or("O cliente não disponibilizou esta partida.")?;
    scoreboard(&g, id, target)
}
fn scoreboard(g: &Value, id: u64, target: &Selection) -> Result<Value> {
    let err = "Não foi possível confirmar os participantes desta partida.";
    if game_id(g) != Some(id) || subject(g, target, false).is_none() {
        return Err(err.into());
    }
    let ids = g["participantIdentities"].as_array().ok_or(err)?;
    let mut rows = vec![];
    for p in g["participants"].as_array().ok_or(err)?.iter().take(16) {
        let Some(pid) = numeric(&p["participantId"]) else {
            continue;
        };
        let name = ids
            .iter()
            .find(|i| numeric(&i["participantId"]) == Some(pid))
            .and_then(|i| riot_id(&i["player"]));
        rows.push(json!({"team":p["teamId"].as_u64(),"name":name,"player":stats(p)}));
    }
    Ok(Value::Array(rows))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn selected() -> Selection {
        Selection {
            puuid: "target".into(),
            summoner: Some(45),
            ..Default::default()
        }
    }
    fn game(id: u64) -> Value {
        json!({"gameId":id,"gameCreation":id*1000,"gameDuration":1530,"queueId":420,
        "participantIdentities":[{"participantId":1,"player":{"puuid":"other","gameName":"Other","tagLine":"ABC"}},
        {"participantId":2,"player":{"puuid":"target","gameName":"Sombra","tagLine":"BR1","accountId":789}}],
        "participants":[{"participantId":1,"championId":22,"teamId":100,"stats":{"win":false}},
            {"participantId":2,"championId":103,"teamId":200,"timeline":{"lane":"MIDDLE"},"stats":{"win":true,"kills":6,"deaths":2,"assists":8,
            "totalMinionsKilled":110,"neutralMinionsKilled":4,"item0":3001,"item1":0,"visionScore":19,"totalDamageDealtToChampions":18100}}]})
    }
    #[test]
    fn query_contract_and_encoding() {
        assert!(matches!(
            serde_json::from_value::<Query>(json!({"player":"Lótus Azul#BR1"})),
            Ok(Query::Player(_))
        ));
        assert!(matches!(
            serde_json::from_value::<Query>(json!({"match":123})),
            Ok(Query::Match(123))
        ));
        assert!(matches!(
            serde_json::from_value::<Query>(json!("region")),
            Ok(Query::Region)
        ));
        assert!(serde_json::from_value::<Query>(json!({"url":"invalid"})).is_err());
        assert_eq!(split(" Lótus Azul #BR1 ").unwrap(), ("Lótus Azul", "BR1"));
        assert_eq!(encoded("Lótus Azul#BR1"), "L%C3%B3tus+Azul%23BR1");
        assert_eq!(encoded("&?=/"), "%26%3F%3D%2F");
        for id in ["abc", "a#b", "abc#BR1#na", "abc#BR!", "abc#", "abc#abcdef"] {
            assert!(split(id).is_err())
        }
        assert!(valid_puuid(&json!({"puuid":"x/y"})).is_none());
    }
    #[test]
    fn private_or_wrong_profile_stops_lookup() {
        let mut p =
            json!({"puuid":"target","gameName":"Sombra","tagLine":"BR1","privacy":"PRIVATE"});
        assert!(verify(&p, "Sombra#BR1", "target").is_err());
        p["privacy"] = json!("PUBLIC");
        assert!(verify(&p, "Sombra#NA1", "target").is_err());
        assert!(verify(&p, "Sombra#BR1", "other").is_err());
        assert_eq!(verify(&p, "sombra#br1", "target").unwrap(), "Sombra#BR1");
    }
    #[test]
    fn ranks_accept_both_shapes_and_preserve_missing_values() {
        let r = rank_summary(
            &json!({"queueMap":{"RANKED_SOLO_5x5":{"tier":"GOLD","leaguePoints":43,"wins":8}},"queues":[{"queueType":"RANKED_FLEX_SR","tier":"DIAMOND","losses":1}]}),
        );
        assert_eq!(r[0]["lp"], 43);
        assert!(r[0]["losses"].is_null());
        assert_eq!(r[1]["tier"], "DIAMOND");
        assert!(rank_summary(&json!({}))[0].is_null());
    }
    #[test]
    fn history_deduplicates_sorts_and_caps_at_twenty() {
        let mut rows: Vec<_> = (1..=25).map(game).collect();
        rows.push(game(25));
        let mut remake = game(26);
        remake["endOfGameResult"] = json!("Remake");
        rows.push(remake);
        let mut target = selected();
        let (games, complete) = history(&json!({"games":{"games":rows}}), &mut target);
        assert!(complete);
        assert_eq!(games.len(), 20);
        assert_eq!(games[0]["id"], 25);
        assert_eq!(games[19]["id"], 6);
        assert_eq!(games[0]["player"]["cs"], 114);
        assert_eq!(games[0]["player"]["role"], "Mid");
        assert_eq!(games[0]["player"]["kda"], json!([6, 2, 8]));
        assert!(target.games.contains_key(&25) && !target.games.contains_key(&26));
        assert!(!json!(games).to_string().contains("puuid"));
    }
    #[test]
    fn scoreboard_checks_membership_and_removes_identifiers() {
        let mut g = game(4);
        let board = scoreboard(&g, 4, &selected()).unwrap();
        assert_eq!(board[1]["name"], "Sombra#BR1");
        assert_eq!(board[1]["player"]["items"][0], 3001);
        assert!(board[1]["player"]["items"][1].is_null());
        assert!(!board.to_string().contains("accountId") && !board.to_string().contains("target"));
        assert!(scoreboard(&g, 5, &selected()).is_err());
        g["participantIdentities"][1]["player"]["puuid"] = json!("another");
        assert!(scoreboard(&g, 4, &selected()).is_err());
        g["participantIdentities"][1]["player"] = json!({"summonerId":45});
        assert!(scoreboard(&g, 4, &selected()).unwrap()[1]["name"].is_null());
    }
    #[test]
    fn missing_or_ambiguous_results_are_not_losses() {
        let mut g = game(3);
        g["participants"][1]["stats"]["win"] = Value::Null;
        let mut duplicate = game(4);
        duplicate["participantIdentities"][0]["player"]["puuid"] = json!("target");
        let mut t = selected();
        let (rows, ok) = history(&json!({"games":{"games":[g,duplicate,game(2)]}}), &mut t);
        assert!(!ok);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["id"], 2);
        assert!(!history(&Value::Null, &mut t).1);
        assert_eq!(
            lane(&json!({"timeline":{"lane":"BOTTOM","role":"DUO_SUPPORT"}})),
            Some("Sup")
        );
        assert_eq!(
            lane(&json!({"timeline":{"lane":"BOTTOM","role":"DUO_CARRY"}})),
            Some("ADC")
        );
    }

    #[test]
    fn compact_profiles_with_blank_ids_and_string_numbers() {
        let mut target = selected();
        let row = json!({"gameId":"54","queueId":"420","gameCreation":"1700000000000","gameDuration":"1600",
        "participants":[{"participantId":0,"championId":24,"stats":{"win":"Win"}}],
        "participantIdentities":[{"participantId":0,"player":{"puuid":"00000000-0000-0000-0000-000000000000","summonerId":0}}]});
        let (games, complete) = history(&json!({"games":[row]}), &mut target);
        assert!(complete);
        assert_eq!(games[0]["player"]["win"], true);
        assert_eq!(games[0]["id"], 54);
        assert_eq!(games[0]["queue"], 420);
        assert_eq!(games[0]["seconds"], 1600);
        let mut wrong = row.clone();
        wrong["participantIdentities"][0]["player"]["puuid"] = json!("someone-else");
        assert!(subject(&wrong, &target, true).is_none());
    }

    #[test]
    fn matching_requires_a_unique_identity_and_rejects_conflicts() {
        let mut target = selected();
        target.account = Some(789);
        target.name = "sombra#br1".into();
        let mut g = game(4);
        for identity in [
            json!({"puuid":"0000","summonerId":"45"}),
            json!({"currentAccountId":"789"}),
            json!({"gameName":"Sombra","tagLine":"BR1"}),
        ] {
            g["participantIdentities"][1]["player"] = identity;
            assert_eq!(subject(&g, &target, false).unwrap()["championId"], 103);
        }
        g["participantIdentities"][1]["player"]["puuid"] = json!("not-the-target");
        assert!(subject(&g, &target, false).is_none());
    }

    #[test]
    fn ladder_loss_count_must_be_confirmed_for_same_queue_and_player() {
        let mut ranks = rank_summary(
            &json!({"queueMap":{"RANKED_SOLO_5x5":{"tier":"PLATINUM","division":"II","leaguePoints":25,"wins":233,"losses":0}}}),
        );
        assert!(ranks[0]["losses"].is_null());
        let mut response = json!([{"queueType":"RANKED_SOLO_5x5","requestedRankedEntry":{"puuid":"other","tier":"PLATINUM","wins":233,"losses":232}}]);
        supplement(&mut ranks, &response, "target");
        assert!(ranks[0]["losses"].is_null());
        response[0]["requestedRankedEntry"]["puuid"] = json!("target");
        response[0]["requestedRankedEntry"]["wins"] = json!(232);
        supplement(&mut ranks, &response, "target");
        assert!(ranks[0]["losses"].is_null());
        response[0]["requestedRankedEntry"]["wins"] = json!(233);
        supplement(&mut ranks, &response, "target");
        assert_eq!(ranks[0]["losses"], 232);
        assert!(ranks[1].is_null());
    }

    // Local fixture with no LCU credentials or real network services.
    async fn fixture(
        responses: Vec<(u16, Value)>,
    ) -> (Client, tokio::task::JoinHandle<Vec<String>>) {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            let mut paths = vec![];
            for (code, body) in responses {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                reader.read_line(&mut line).await.unwrap();
                paths.push(line.split_whitespace().nth(1).unwrap().to_owned());
                loop {
                    line.clear();
                    if reader.read_line(&mut line).await.unwrap() == 0 || line == "\r\n" {
                        break;
                    }
                }
                let reply = format!(
                    "HTTP/1.1 {code} Test\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
                    body.to_string().len()
                );
                stream.write_all(reply.as_bytes()).await.unwrap();
            }
            paths
        });
        let http = reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(1))
            .build()
            .unwrap();
        (Client { url, http }, task)
    }
    #[tokio::test]
    async fn recovers_a_missing_summary_from_verified_game_details() {
        let (client, task) = fixture(vec![
            (500, json!({})),
            (200, json!({"games":{"games":[{"gameId":42}]}})),
            (200, game(42)),
        ])
        .await;
        let (games, note) = fetch_history(&client, &mut selected()).await;
        assert_eq!(games.len(), 1);
        assert_eq!(games[0]["player"]["champion"], 103);
        assert!(note.unwrap().contains("10 partidas"));
        let paths = task.await.unwrap();
        assert!(paths[0].ends_with("endIndex=20") && paths[1].ends_with("endIndex=10"));
        assert!(paths[2].ends_with("/games/42"));
    }
    #[tokio::test]
    async fn denied_history_is_distinct_from_empty_history() {
        for (code, expected) in [(403, true), (200, false)] {
            let (client, task) = fixture(vec![(code, json!({"games":{"games":[]}}))]).await;
            let (games, note) = fetch_history(&client, &mut selected()).await;
            assert!(games.is_empty());
            assert_eq!(note.is_some(), expected);
            if expected {
                assert!(note.unwrap().contains("não autorizou"))
            }
            assert_eq!(task.await.unwrap().len(), 1);
        }
    }
}
