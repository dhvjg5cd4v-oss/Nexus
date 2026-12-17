use crate::{
    automation::{local, Engine, ACCEPT},
    skins,
    storage::Store,
    Config, Status,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio_tungstenite::{
    connect_async_tls_with_config,
    tungstenite::{client::IntoClientRequest, Message},
    Connector,
};
const CA: &[u8] = include_bytes!("../riot.pem");
const SESSION: &str = "/lol-champ-select/v1/session";
pub struct State {
    pub paused: bool,
    pub db: Store,
    pub config: Config,
    pub status: Status,
    pub apply: Option<(u32, u32)>,
}
pub type Shared = Arc<Mutex<State>>;
fn folder(custom: &str) -> Option<PathBuf> {
    let mut paths = vec![];
    if !custom.is_empty() {
        paths.push(PathBuf::from(custom))
    } else {
        if let Some(root) = std::env::var_os("ProgramData") {
            if let Ok(data) =
                std::fs::read(PathBuf::from(root).join("Riot Games/RiotClientInstalls.json"))
            {
                if let Ok(v) = serde_json::from_slice::<Value>(&data) {
                    if let Some(map) = v["associated_client"].as_object() {
                        paths.extend(map.keys().map(PathBuf::from))
                    }
                }
            }
        }
        for disk in 'C'..='Z' {
            paths.push(format!("{disk}:/Riot Games/League of Legends").into())
        }
    }
    paths
        .into_iter()
        .find(|p| p.is_absolute() && p.join("LeagueClient.exe").is_file())
}
fn parse(raw: &str) -> Option<(u16, &str)> {
    let fields: Vec<_> = raw.trim().split(':').collect();
    if fields.len() != 5
        || fields[0] != "LeagueClient"
        || fields[4] != "https"
        || fields[3].is_empty()
    {
        return None;
    }
    Some((fields[2].parse().ok()?, fields[3]))
}
struct Client {
    http: reqwest::Client,
    url: String,
}
impl Client {
    async fn get(&self, path: &str) -> Option<Value> {
        self.http
            .get(format!("{}{path}", self.url))
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?
            .json()
            .await
            .ok()
    }
    async fn write(&self, path: &str, data: Value) -> bool {
        let url = format!("{}{path}", self.url);
        let req = if path == ACCEPT {
            self.http.post(url)
        } else {
            self.http.patch(url).json(&data)
        };
        req.send().await.is_ok_and(|r| r.status().is_success())
    }
}
fn publish(shared: &Shared, s: Status) {
    let mut state = shared.lock().unwrap();
    let old = &state.status;
    if old.phase != s.phase
        || old.diagnostic != s.diagnostic
        || old.champion != s.champion
        || old.skin != s.skin
    {
        let msg = format!(
            "{} {} · campeão {} · skin {}",
            s.diagnostic, s.phase, s.champion, s.skin
        );
        let _ = state.db.log(&msg);
    }
    state.status = s;
}
pub async fn monitor(shared: Shared) {
    let mut engine = Engine::default();
    loop {
        if shared.lock().unwrap().paused {
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        let config = shared.lock().unwrap().config.clone();
        let path = folder(&config.folder);
        let mut s = Status {
            installed: path.is_some(),
            diagnostic: "Aguardando cliente".into(),
            ..Default::default()
        };
        if let Some(raw) = path.and_then(|p| std::fs::read_to_string(p.join("lockfile")).ok()) {
            s.diagnostic = "Falha de conexão ou versão incompatível".into();
            let _ = run(&shared, &raw, &mut engine, &config.folder).await;
        }
        shared.lock().unwrap().apply = None;
        publish(&shared, s);
        tokio::time::sleep(Duration::from_secs(4)).await
    }
}
async fn run(shared: &Shared, raw: &str, engine: &mut Engine, dir: &str) -> Option<()> {
    let (port, key) = parse(raw)?;
    let mut auth: reqwest::header::HeaderValue =
        format!("Basic {}", STANDARD.encode(format!("riot:{key}")))
            .parse()
            .ok()?;
    auth.set_sensitive(true);
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("authorization", auth.clone());
    let client = Client {
        url: format!("https://127.0.0.1:{port}"),
        http: reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(3))
            .tls_built_in_root_certs(false)
            .add_root_certificate(reqwest::Certificate::from_pem(CA).ok()?)
            .default_headers(headers)
            .build()
            .ok()?,
    };
    let version = client
        .get("/lol-patch/v1/game-version")
        .await?
        .as_str()?
        .to_owned();
    if version.is_empty() || version.len() > 80 {
        return None;
    }
    let mut req = format!("wss://127.0.0.1:{port}/")
        .into_client_request()
        .ok()?;
    req.headers_mut().insert("authorization", auth);
    let tls = native_tls::TlsConnector::builder()
        .disable_built_in_roots(true)
        .add_root_certificate(native_tls::Certificate::from_pem(CA).ok()?)
        .build()
        .ok()?;
    let (mut ws, _) = tokio::time::timeout(
        Duration::from_secs(5),
        connect_async_tls_with_config(req, None, false, Some(Connector::NativeTls(tls))),
    )
    .await
    .ok()?
    .ok()?;
    ws.send(Message::Text(r#"[5,"OnJsonApiEvent"]"#.into()))
        .await
        .ok()?;
    loop {
        let phase = client
            .get("/lol-gameflow/v1/gameflow-phase")
            .await?
            .as_str()?
            .to_owned();
        let mut s = Status {
            installed: true,
            online: true,
            version: version.clone(),
            phase: phase.clone(),
            diagnostic: "LCU conectada".into(),
            ..Default::default()
        };
        if phase.len() > 50 || !phase.chars().all(|x| x.is_ascii_alphanumeric()) {
            return None;
        }
        let pending = phase == "ReadyCheck"
            && client
                .get("/lol-matchmaking/v1/ready-check")
                .await
                .is_some_and(|v| v["playerResponse"] == "None" && v["state"] == "InProgress");
        let c = shared.lock().unwrap().config.clone();
        if shared.lock().unwrap().paused || c.folder != dir {
            return None;
        }
        let mut command = None;
        if c.reviewed != version {
            s.diagnostic = "Versão pendente de revisão".into();
        }
        if c.reviewed == version && engine.accept(&c, &phase, pending, Instant::now()) {
            command = Some((ACCEPT.to_string(), Value::Null))
        }
        let apply = shared.lock().unwrap().apply.take();
        if phase == "ChampSelect" {
            let session = client.get(SESSION).await?;
            let me = local(&session)?;
            s.role = me["assignedPosition"].as_str().unwrap_or_default().into();
            s.champion = me["championId"].as_u64()? as u32;
            s.skin = me["selectedSkinId"].as_u64().unwrap_or_default() as u32;
            if let Some((champ, id)) = apply.filter(|_| c.reviewed == version) {
                let list = client
                    .get("/lol-champ-select/v1/skin-carousel-skins")
                    .await?;
                if champ == s.champion {
                    command = skins::selection(&list, champ, id)
                        .map(|body| ("/lol-champ-select/v1/session/my-selection".into(), body));
                }
                if command.is_none() {
                    let _ = shared
                        .lock()
                        .unwrap()
                        .db
                        .log("Skin sem posse confirmada ou campeão alterado");
                }
            } else if c.reviewed == version && (c.pick || c.lock) {
                let ids = client
                    .get("/lol-champ-select/v1/pickable-champion-ids")
                    .await?;
                let ids: Vec<u32> = serde_json::from_value(ids).ok()?;
                let fresh = client.get(SESSION).await?;
                command = engine.draft(&c, &fresh, &ids)
            }
        }
        publish(shared, s);
        if let Some((path, data)) = command {
            if {
                let state = shared.lock().unwrap();
                !state.paused && state.config == c && c.reviewed == version
            } {
                let ok = client.write(&path, data).await;
                let _ = shared.lock().unwrap().db.log(&format!(
                    "{} · {}",
                    path,
                    if ok { "aceito" } else { "falhou" }
                ));
            }
        }
        let ms = match phase.as_str() {
            "ReadyCheck" => 250,
            "ChampSelect" => 1200,
            _ => 15000,
        };
        let deadline = tokio::time::sleep(Duration::from_millis(ms));
        tokio::pin!(deadline);
        loop {
            tokio::select! {
            _=&mut deadline=>break,
            msg=ws.next()=>match msg?.ok()?{
            Message::Close(_)=>return None,
            Message::Text(t) if t.contains("gameflow-phase")||t.contains("champ-select/v1/session")||t.contains("ready-check")=>{tokio::time::sleep(Duration::from_millis(120)).await;break},
            _=>{}
            }
            }
        }
    }
}
#[test]
fn invalid_lock() {
    assert!(parse("LeagueClient:1:123:x:http").is_none());
    assert_eq!(parse("LeagueClient:1:123:x:https"), Some((123, "x")))
}
