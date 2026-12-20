// Searches share the active, authenticated loopback connection. Only explicit
// fields from the selected public profile leave this module.
use super::{Client, Result, Shared};
use crate::progress::{kda, ranked, QUEUES};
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
    tokio::time::timeout(Duration::from_secs(18), rx)
        .await
        .map_err(|_| "O cliente demorou para responder.")?
        .map_err(|_| OFFLINE)?
}
#[derive(Default)]
struct Selection {
    puuid: String,
    summoner: Option<u64>,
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
        summoner: player["summonerId"].as_u64().filter(|x| *x > 0),
        games: HashMap::new(),
    };
    let rank_path = format!("/lol-ranked/v1/ranked-stats/{uid}");
    let history_path =
        format!("/lol-match-history/v1/products/lol/{uid}/matches?begIndex=0&endIndex=20");
    let (rank, h) = tokio::join!(client.get(&rank_path), client.get(&history_path));
    let ranks = rank_summary(&rank.unwrap_or_default());
    let (games, complete) = history(&h.unwrap_or_default(), &mut target);
    *selected = target;
    Ok(
        json!({"name":name,"level":player["summonerLevel"].as_u64(),"icon":player["profileIconId"].as_u64(),
        "ranks":ranks,"games":games,"complete":complete}),
    )
}
fn rank_summary(rank: &Value) -> [Value; 2] {
    QUEUES.map(|(_,key)|{
        let r=ranked(rank,key);
        if !r.is_object(){return Value::Null}
        json!({"tier":r["tier"].as_str(),"division":r["division"].as_str(),"lp":r["leaguePoints"].as_u64(),"wins":r["wins"].as_u64(),"losses":r["losses"].as_u64()})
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
    json!({"champion":p["championId"].as_u64(),"kda":kda(s),"win":s["win"].as_bool(),"cs":cs,
        "damage":s["totalDamageDealtToChampions"].as_u64(),"vision":s["visionScore"].as_u64(),"items":items,"role":lane(p)})
}
fn subject<'a>(g: &'a Value, target: &Selection, allow_single: bool) -> Option<&'a Value> {
    let rows = g["participants"].as_array()?;
    let ids = g["participantIdentities"].as_array();
    if allow_single && rows.len() == 1 && ids.is_none_or(Vec::is_empty) {
        return rows.first();
    }
    let mut found = ids?.iter().filter(|i| {
        let p = &i["player"];
        if p["puuid"].as_str().is_some_and(|v| !v.is_empty()) {
            p["puuid"] == target.puuid
        } else {
            target.summoner.is_some() && p["summonerId"].as_u64() == target.summoner
        }
    });
    let id = found.next()?["participantId"].as_u64()?;
    if found.next().is_some() {
        return None;
    }
    let mut matching = rows.iter().filter(|p| p["participantId"] == id);
    let row = matching.next()?;
    matching.next().is_none().then_some(row)
}
fn history(h: &Value, target: &mut Selection) -> (Vec<Value>, bool) {
    let Some(rows) = h["games"]["games"].as_array() else {
        return (vec![], false);
    };
    let mut rows: Vec<_> = rows.iter().collect();
    rows.sort_by_key(|g| std::cmp::Reverse(g["gameCreation"].as_u64().unwrap_or_default()));
    let mut games = Vec::new();
    let mut complete = true;
    for g in rows {
        if games.len() == 20 {
            break;
        }
        if g["endOfGameResult"]
            .as_str()
            .is_some_and(|v| v == "Remake" || v.starts_with("Abort_"))
        {
            continue;
        }
        let Some(id) = g["gameId"]
            .as_u64()
            .filter(|id| *id > 0 && *id <= 9007199254740991)
        else {
            complete = false;
            continue;
        };
        let Some(p) = subject(g, target, true) else {
            complete = false;
            continue;
        };
        if !p["stats"]["win"].is_boolean() {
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
        games.push(json!({"id":id,"date":g["gameCreation"].as_u64(),"seconds":g["gameDuration"].as_u64(),"queue":g["queueId"].as_u64(),"mode":g["gameMode"].as_str(),"player":stats(p)}));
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
    if g["gameId"] != id || subject(g, target, false).is_none() {
        return Err(err.into());
    }
    let ids = g["participantIdentities"].as_array().ok_or(err)?;
    let mut rows = vec![];
    for p in g["participants"].as_array().ok_or(err)?.iter().take(16) {
        let Some(pid) = p["participantId"].as_u64() else {
            continue;
        };
        let name = ids
            .iter()
            .find(|i| i["participantId"] == pid)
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
}
