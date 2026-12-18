use super::{Client, Shared, CA};
use crate::progress::{self, Session, QUEUES};
use serde_json::Value;
use std::time::{Duration, Instant};

async fn history(client: &Client, account: &str) -> Option<(Vec<Value>, bool)> {
    let mut rows = vec![];
    let mut complete = true;
    let mut target = "current-summoner";
    for start in [0, 20, 40] {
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
            let id = game["gameId"].as_u64()?;
            if !rows.iter().any(|g: &Value| g["gameId"] == id) {
                rows.push(game.clone());
            }
        }
        if rows.len() == before {
            break;
        }
    }
    rows.sort_by_key(|g| std::cmp::Reverse(g["gameCreation"].as_u64().unwrap_or(0)));
    rows.truncate(60);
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
pub(super) async fn poll(client: &Client, shared: &Shared, session: &mut Session) {
    tokio::join!(poll_scores(shared), poll_rank(client, shared, session));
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
async fn poll_rank(client: &Client, shared: &Shared, session: &mut Session) {
    let mut next = Instant::now();
    let mut previous = String::new();
    let profile = "/lol-summoner/v1/current-summoner";
    loop {
        let phase = shared.lock().unwrap().status.phase.clone();
        if !phase.is_empty()
            && (Instant::now() >= next
                || (phase != previous && matches!(phase.as_str(), "EndOfGame" | "Lobby" | "None")))
        {
            next = Instant::now() + Duration::from_secs(if phase == "EndOfGame" { 10 } else { 45 });
            let me = client.get(profile).await.unwrap_or_default();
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
                    data = session.build(
                        &me,
                        &rank.unwrap_or_default(),
                        h.as_ref().map(|(rows, _)| rows.as_slice()),
                    );
                    if let Some(p) = data.as_mut() {
                        p.pages = crate::loadout::pages(&pages.unwrap_or_default());
                        let state = shared.lock().unwrap();
                        for (q, (id, _)) in p.queues.iter_mut().zip(QUEUES) {
                            q.history_ok &= h.as_ref().is_some_and(|(_, complete)| *complete);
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
            for (q, (id, _)) in new.queues.iter_mut().zip(QUEUES) {
                q.goal = state.db.goal(&new.account, id).unwrap_or_default();
            }
            new.live = state.progress.live.take();
            state.progress = new;
        }
        previous = phase;
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}
