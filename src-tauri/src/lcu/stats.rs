use super::{Client, Shared, CA};
use crate::progress::{self, QUEUES};
use serde_json::Value;
use std::time::{Duration, Instant};

async fn history(client: &Client, account: &str) -> Option<(Vec<Value>, bool)> {
    let mut rows = vec![];
    let mut complete = true;
    let mut target = "current-summoner";
    // Extend the normal three pages when even the oldest result could
    // belong to today. Stop on repeated pages or a broken paginator.
    let cutoff = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs()
        .saturating_sub(26 * 3600);
    for start in (0..300).step_by(20) {
        let path = |target: &str| {
            format!(
                "/lol-match-history/v1/products/lol/{target}/matches?begIndex={start}&endIndex={}",
                start + 20
            )
        };
        let page = match client.get(&path(target)).await {
            Some(v) if v["games"]["games"].is_array() => v,
            _ if start == 0
                && account
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')) =>
            {
                target = account;
                client.get(&path(target)).await?
            }
            _ if start == 0 => return None,
            _ => {
                complete = false;
                break;
            }
        };
        let games = page["games"]["games"].as_array()?;
        if games.is_empty() {
            break;
        }
        let before = rows.len();
        for game in games {
            let Some(id) = game["gameId"].as_u64().filter(|id| *id > 0) else {
                complete = false;
                continue;
            };
            if !rows.iter().any(|g: &Value| g["gameId"] == id) {
                rows.push(game.clone());
            }
        }
        if start >= 40
            && games.iter().any(|g| {
                g["gameCreation"].as_u64().is_some_and(|ms| {
                    ms > 0
                        && (ms / 1000)
                            .saturating_add(g["gameDuration"].as_u64().unwrap_or_default())
                            < cutoff
                })
            })
        {
            break;
        }
        if rows.len() == before || start == 280 {
            complete = false;
            break;
        }
    }
    rows.sort_by_key(|g| std::cmp::Reverse(g["gameCreation"].as_u64().unwrap_or(0)));

    Some((rows, complete))
}

// This API has no LCU authentication and must never receive its headers.
fn game_client() -> Option<reqwest::Client> {
    reqwest::Client::builder()
        .no_proxy()
        .https_only(true)
        .resolve("localhost", ([127, 0, 0, 1], 2999).into())
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(2))
        .tls_built_in_root_certs(false)
        .add_root_certificate(reqwest::Certificate::from_pem(CA).ok()?)
        .build()
        .ok()
}
async fn scores(client: &reqwest::Client) -> Option<progress::Live> {
    let response = match client
        .get("https://127.0.0.1:2999/liveclientdata/allgamedata")
        .send()
        .await
    {
        Ok(r) => r,
        Err(_) => client
            .get("https://localhost:2999/liveclientdata/allgamedata")
            .send()
            .await
            .ok()?,
    };
    let data = response
        .error_for_status()
        .ok()?
        .json::<Value>()
        .await
        .ok()?;
    progress::live(&data)
}
pub(super) async fn poll(client: &Client, shared: &Shared) {
    tokio::join!(
        poll_scores(shared),
        poll_rank(client, shared),
        poll_details(client, shared)
    );
}
async fn poll_scores(shared: &Shared) {
    let game = game_client();
    loop {
        let playing = shared.lock().unwrap().status.phase == "InProgress";
        let data = match &game {
            Some(api) if playing => scores(api).await,
            _ => None,
        };
        shared.lock().unwrap().progress.live = data;
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}
async fn poll_rank(client: &Client, shared: &Shared) {
    let mut next = Instant::now();
    let mut previous = String::new();
    let mut profile_due = Instant::now();
    let mut last_day = String::new();
    let profile = "/lol-summoner/v1/current-summoner";
    loop {
        let (phase, day) = {
            let state = shared.lock().unwrap();
            (
                state.status.phase.clone(),
                state.db.local_day().unwrap_or_default(),
            )
        };
        let refresh = day != last_day
            || Instant::now() >= next
            || (phase != previous && matches!(phase.as_str(), "EndOfGame" | "Lobby" | "None"));
        let check = refresh || phase != previous || Instant::now() >= profile_due;
        let me = if !phase.is_empty() && check {
            profile_due = Instant::now()
                + Duration::from_secs(match phase.as_str() {
                    "InProgress" | "GameStart" | "Reconnect" => 45,
                    "ReadyCheck" | "ChampSelect" => 15,
                    _ => 6,
                });
            client.get(profile).await.unwrap_or_default()
        } else {
            Value::Null
        };
        let changed = me["puuid"]
            .as_str()
            .is_some_and(|id| !id.is_empty() && id != shared.lock().unwrap().progress.account);
        if !phase.is_empty() && (changed || refresh) {
            last_day = day;
            next = Instant::now()
                + Duration::from_secs(match phase.as_str() {
                    "EndOfGame" => 10,
                    "InProgress" => 180,
                    _ => 45,
                });

            let mut data = None;
            if let Some(account) = me["puuid"].as_str().filter(|s| !s.is_empty()) {
                let (pages, rank, h) = tokio::join!(
                    client.get(crate::loadout::PAGES),
                    client.get("/lol-ranked/v1/current-ranked-stats"),
                    history(client, account)
                );
                if client
                    .get(profile)
                    .await
                    .is_some_and(|p| p["puuid"] == account)
                {
                    data = progress::build(
                        &me,
                        &rank.unwrap_or_default(),
                        h.as_ref().map(|(rows, _)| rows.as_slice()),
                    );
                    if let Some(p) = data.as_mut() {
                        p.pages = crate::loadout::pages(&pages.unwrap_or_default());
                        let state = shared.lock().unwrap();
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs() as i64;
                        for (q, (id, _)) in p.queues.iter_mut().zip(QUEUES) {
                            q.history_ok &= h.as_ref().is_some_and(|(_, complete)| *complete);
                            if state.db.daily(account, id, q, now).is_err() {
                                q.history_ok = false;
                            }
                            if let Some(total) =
                                q.lp.and_then(|lp| progress::points(&q.tier, &q.division, lp))
                            {
                                q.changes =
                                    state.db.changes(account, id, total).unwrap_or_default();
                                q.series = state.db.series(account, id).unwrap_or_default();
                                for w in q.series.windows(2) {
                                    let gain = w[1].1 - w[0].1;
                                    if gain > 0 {
                                        crate::report::improve(
                                            &mut q.records,
                                            "lp",
                                            crate::report::Best {
                                                value: gain as f64,
                                                champion: None,
                                                date: Some(w[1].0 as u64 * 1000),
                                            },
                                        );
                                    }
                                }
                            }
                            if let Ok(saved) = state.db.personal_bests(account, id, &q.records) {
                                q.records = saved;
                            }
                        }
                    }
                }
            }
            let mut state = shared.lock().unwrap();
            if data.is_none() {
                next = Instant::now() + Duration::from_secs(8);
            }
            let mut new = data.unwrap_or_default();
            if !new.account.is_empty() && new.account != state.progress.account {
                match state.db.activate(&new.account, &state.config) {
                    Ok(config) => state.config = config,
                    Err(_) => {
                        new = Default::default();
                        let _ = state.db.log("Falha ao carregar o perfil da conta");
                    }
                }
            }
            for (q, (id, _)) in new.queues.iter_mut().zip(QUEUES) {
                q.goal = state.db.goal(&new.account, id).unwrap_or_default();
            }
            new.live = state.progress.live.take();
            state.replace_progress(new);
        }
        previous = phase;
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}

// Keep only the sanitized breakdown of the current account's recent games.
async fn poll_details(client: &Client, shared: &Shared) {
    use crate::performance::{Details, Source};
    use std::collections::HashMap;
    let mut owner = String::new();
    let mut cache: HashMap<Source, (Instant, Details)> = HashMap::new();
    loop {
        tokio::time::sleep(Duration::from_millis(900)).await;
        let pending = {
            let mut state = shared.lock().unwrap();
            if owner != state.progress.account {
                owner = state.progress.account.clone();
                cache.clear()
            }
            if owner.is_empty() {
                continue;
            }
            let idle = matches!(
                state.status.phase.as_str(),
                "Lobby" | "None" | "EndOfGame" | "Matchmaking"
            );
            let mut dirty = false;
            let mut work = None;
            let mut keep = vec![];
            for game in state
                .progress
                .queues
                .iter_mut()
                .flat_map(|q| q.games.iter_mut())
            {
                let key = game.source;
                if key.game == 0 {
                    continue;
                }
                keep.push(key);
                if let Some((at, details)) = cache.get_mut(&key) {
                    if details.enemies.is_empty() && !game.analysis.enemies.is_empty() {
                        details.enemies = game.analysis.enemies.clone()
                    }
                    if &game.analysis != details {
                        game.analysis = details.clone();
                        dirty = true
                    }
                    if at.elapsed() < Duration::from_secs(600)
                        || (details.enemies.len() == 5 && details.farm[0].is_some())
                    {
                        continue;
                    }
                }
                if idle && work.is_none() {
                    work = Some((key, game.analysis.clone()))
                }
            }
            cache.retain(|key, _| keep.contains(key));
            if dirty {
                state.revision = state.revision.wrapping_add(1)
            }
            work
        };
        let Some((source, mut result)) = pending else {
            continue;
        };
        let mut player = source.player;
        if result.enemies.is_empty() || player.is_none() {
            if let Some(g) = client
                .get(&format!("/lol-match-history/v1/games/{}", source.game))
                .await
            {
                if let Some((id, details)) = source.resolve(&g, &owner) {
                    player = Some(id);
                    if !details.enemies.is_empty() {
                        result.enemies = details.enemies
                    }
                } else {
                    player = None
                }
            }
        }
        if let Some(id) = player {
            if let Some(t) = client
                .get(&format!(
                    "/lol-match-history/v1/game-timelines/{}",
                    source.game
                ))
                .await
            {
                result.timeline(&t, id)
            }
        }
        cache.insert(source, (Instant::now(), result));
    }
}
