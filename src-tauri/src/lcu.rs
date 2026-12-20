use crate::{
    automation::{local, turn, Engine, Kind, ACCEPT},
    loadout::{self, Slot},
    storage::Store,
    Config, Status,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio_tungstenite::{
    tungstenite::{client::IntoClientRequest, Message},
    Connector,
};
const CA: &[u8] = include_bytes!("../riot.pem");
const SESSION: &str = "/lol-champ-select/v1/session";
pub mod search;
pub struct State {
    pub search: Option<tokio::sync::mpsc::Sender<search::Request>>,
    pub revision: u64,
    pub notices: tokio::sync::mpsc::Sender<&'static str>,
    pub paused: bool,
    pub db: Store,
    pub config: Config,
    pub status: Status,
    pub progress: crate::progress::Progress,
}
impl State {
    pub fn replace_progress(&mut self, mut value: crate::progress::Progress) {
        // The rank refresh must not briefly remove already loaded timelines.
        if !value.account.is_empty() && self.progress.account == value.account {
            for (new, old) in value.queues.iter_mut().zip(&self.progress.queues) {
                for g in &mut new.games {
                    if g.source.game != 0 {
                        if let Some(prev) = old.games.iter().find(|row| row.source == g.source) {
                            g.analysis.farm = prev.analysis.farm;
                            if g.analysis.enemies.is_empty() {
                                g.analysis.enemies = prev.analysis.enemies.clone()
                            }
                        }
                    }
                }
            }
        }
        self.progress = value;
        self.revision = self.revision.wrapping_add(1);
    }
    // Live scores change more frequently than the full history and reports.
    pub fn snapshot(
        &self,
        seen: Option<u64>,
        profile: Option<i64>,
        log_id: Option<i64>,
        dashboard: bool,
    ) -> rusqlite::Result<Value> {
        let latest = if dashboard {
            Some(self.db.latest_log()?)
        } else {
            None
        };
        let logs = if dashboard && latest != log_id {
            Some(self.db.recent()?)
        } else {
            None
        };
        Ok(serde_json::json!({
            "progress":(seen!=Some(self.revision)).then_some(&self.progress),
            "revision":self.revision,"live":self.progress.live,
            "config":(profile!=Some(self.config.profile_id)).then_some(&self.config),
            "paused":self.paused,"status":self.status,"logs":logs,"logId":latest
        }))
    }
}
pub type Shared = Arc<Mutex<State>>;
mod discovery;
mod stats;
mod version;
use version::parse as valid_version;
type Result<T> = std::result::Result<T, String>;
type Socket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;
const PHASE: &str = "/lol-gameflow/v1/gameflow-phase";
const VERSION: &str = "/lol-patch/v1/game-version";

fn parse(raw: &str) -> Option<(u16, &str)> {
    let fields: Vec<_> = raw
        .trim()
        .trim_start_matches('\u{feff}')
        .split(':')
        .collect();
    if fields.len() != 5
        || !matches!(
            fields[0].to_ascii_lowercase().as_str(),
            "leagueclient" | "leagueclientux" | "leagueclient.exe" | "leagueclientux.exe"
        )
        || fields[1].parse::<u32>().ok()? == 0
        || !fields[4].eq_ignore_ascii_case("https")
        || fields[3].is_empty()
    {
        return None;
    }
    let port = fields[2].parse().ok()?;
    (port != 0).then_some((port, fields[3]))
}

fn scalar(body: &str) -> Option<String> {
    let body = body.trim().trim_start_matches('\u{feff}').trim();
    let value = serde_json::from_str::<String>(body).unwrap_or_else(|_| body.into());
    (!value.is_empty()
        && value.len() <= 80
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_+".contains(&b)))
    .then_some(value)
}
fn transport_error(e: reqwest::Error) -> String {
    use std::error::Error;
    if e.is_timeout() {
        return "A LCU não respondeu dentro de 3 s".into();
    }
    let mut cause = e.source();
    while let Some(err) = cause {
        if let Some(io) = err.downcast_ref::<std::io::Error>() {
            if io.kind() == std::io::ErrorKind::ConnectionRefused {
                return "Porta local fechada. Aguardando o cliente iniciar".into();
            }
            if let Some(code) = io.raw_os_error() {
                return format!("Conexão local ou certificado TLS recusado (código {code})");
            }
        }
        cause = err.source()
    }
    "Não foi possível estabelecer HTTPS local com o certificado da Riot".into()
}
struct Client {
    http: reqwest::Client,
    url: String,
}
impl Client {
    fn new(port: u16, auth: reqwest::header::HeaderValue, host: &str) -> Result<Self> {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("authorization", auth);
        headers.insert(
            "accept",
            reqwest::header::HeaderValue::from_static("application/json"),
        );
        let http = reqwest::Client::builder()
            .no_proxy()
            .https_only(true)
            .resolve("localhost", ([127, 0, 0, 1], port).into())
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(3))
            .tls_built_in_root_certs(false)
            .add_root_certificate(
                reqwest::Certificate::from_pem(CA).map_err(|_| "Certificado da Riot ilegível")?,
            )
            .default_headers(headers)
            .build()
            .map_err(|_| "Não foi possível inicializar TLS")?;
        Ok(Self {
            http,
            url: format!("https://{host}:{port}"),
        })
    }
    async fn read(&self, path: &str) -> Result<String> {
        self.read_optional(path)
            .await?
            .ok_or_else(|| "LCU respondeu HTTP 404".into())
    }
    async fn read_optional(&self, path: &str) -> Result<Option<String>> {
        let response = self
            .http
            .get(format!("{}{path}", self.url))
            .send()
            .await
            .map_err(transport_error)?;
        let status = response.status();
        if status.as_u16() == 404 {
            return Ok(None);
        }
        if !status.is_success() {
            return Err(match status.as_u16() {
                401 | 403 => format!("Autenticação local recusada (HTTP {status})"),
                _ => format!("LCU respondeu HTTP {status}"),
            });
        }
        response
            .text()
            .await
            .map(Some)
            .map_err(|_| "Resposta local incompleta".into())
    }
    async fn phase(&self) -> Result<String> {
        scalar(&self.read(PHASE).await?).ok_or("Fase da partida em formato desconhecido".into())
    }
    async fn get(&self, path: &str) -> Option<Value> {
        serde_json::from_str(&self.read(path).await.ok()?).ok()
    }
    async fn write(&self, path: &str, data: Value) -> Result<()> {
        let url = format!("{}{path}", self.url);
        let req = if path == ACCEPT {
            self.http.post(url)
        } else if path == loadout::CURRENT {
            self.http.put(url).json(&data)
        } else {
            self.http.patch(url).json(&data)
        };
        let status = req.send().await.map_err(transport_error)?.status();
        if status.is_success() {
            Ok(())
        } else {
            Err(format!("HTTP {}", status.as_u16()))
        }
    }
}
fn publish(shared: &Shared, s: Status) {
    let mut state = shared.lock().unwrap();
    let old = &state.status;
    if old.phase != s.phase || old.diagnostic != s.diagnostic || old.champion != s.champion {
        let msg = format!("{} {} · campeão {}", s.diagnostic, s.phase, s.champion);
        let _ = state.db.log(&msg);
    }
    if !state.paused {
        if let Some(message) = state.config.notifications.notice(old, &s) {
            let _ = state.notices.try_send(message);
        }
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
        let dir = shared.lock().unwrap().config.folder.clone();
        let found = discovery::discover(&dir);
        let mut s = Status {
            installed: found.path.is_some(),
            detected: found.running,
            ..Default::default()
        };
        s.diagnostic = match found.path {
            None => "Pasta não localizada. Informe a instalação em Configurações".into(),
            Some(p) => match std::fs::read_to_string(p.join("lockfile")) {
                Ok(raw) => {
                    s.detected = true;
                    run(&shared, &raw, &mut engine, &dir, &p)
                        .await
                        .err()
                        .unwrap_or_else(|| "Atualizando conexão".into())
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => if found.running {
                    "Cliente iniciando. Aguardando arquivo de conexão"
                } else {
                    "Abra o League of Legends para conectar"
                }
                .into(),
                Err(_) => "Sem acesso ao arquivo de conexão. Confira as permissões da pasta".into(),
            },
        };
        {
            let mut state = shared.lock().unwrap();
            state.search = None;
            if !state.progress.account.is_empty() || state.progress.live.is_some() {
                state.replace_progress(Default::default());
            }
        }
        publish(&shared, s);
        tokio::time::sleep(Duration::from_secs(4)).await
    }
}

async fn subscribe(port: u16, host: &str, auth: reqwest::header::HeaderValue) -> Option<Socket> {
    // Even with the localhost certificate name, never resolve the target via DNS.
    let tcp = tokio::net::TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port))
        .await
        .ok()?;
    let mut req = format!("wss://{host}:{port}/").into_client_request().ok()?;
    req.headers_mut().insert("authorization", auth);
    let tls = native_tls::TlsConnector::builder()
        .disable_built_in_roots(true)
        .add_root_certificate(native_tls::Certificate::from_pem(CA).ok()?)
        .build()
        .ok()?;
    let (mut ws, _) = tokio_tungstenite::client_async_tls_with_config(
        req,
        tcp,
        None,
        Some(Connector::NativeTls(tls)),
    )
    .await
    .ok()?;
    ws.send(Message::Text(r#"[5,"OnJsonApiEvent"]"#.into()))
        .await
        .ok()?;
    Some(ws)
}

async fn run(
    shared: &Shared,
    raw: &str,
    engine: &mut Engine,
    dir: &str,
    installation: &std::path::Path,
) -> Result<()> {
    let (port, key) = parse(raw).ok_or("Arquivo de conexão vazio ou incompatível")?;
    let mut auth: reqwest::header::HeaderValue =
        format!("Basic {}", STANDARD.encode(format!("riot:{key}")))
            .parse()
            .map_err(|_| "Credencial local inválida")?;
    auth.set_sensitive(true);
    let mut host = "127.0.0.1";
    let mut client = Client::new(port, auth.clone(), host)?;
    let mut phase = match client.phase().await {
        Ok(v) => v,
        Err(e) if e.contains("TLS") || e.contains("HTTPS") => {
            host = "localhost";
            client = Client::new(port, auth.clone(), host)?;
            client.phase().await.map_err(|_| e)?
        }
        Err(e) => return Err(e),
    };
    let cache: Mutex<Option<Availability>> = Mutex::new(None);
    let monitor = async {
        let mut version = String::new();
        let mut last_pick = None;
        let mut ws = None;
        let mut retry_ws = Instant::now();
        let mut retry_version = Instant::now();
        let mut version_issue = String::new();
        let mut from_file = false;
        loop {
            let (c, account) = {
                let state = shared.lock().unwrap();
                (state.config.clone(), state.progress.account.clone())
            };
            if engine.profile_id != c.profile_id {
                *engine = Engine::default();
                last_pick = None;
                engine.profile_id = c.profile_id;
            }
            if shared.lock().unwrap().paused || c.folder != dir {
                return Ok(());
            }
            if version.is_empty() && Instant::now() >= retry_version {
                match client.read(VERSION).await {
                    Ok(body) => match valid_version(&body) {
                        Some(v) => version = v,
                        None => version_issue = "Formato de versão desconhecido".into(),
                    },
                    Err(e) => version_issue = e,
                }
                if version.is_empty() {
                    if let Some(build) = version::installed(installation) {
                        version = build;
                        from_file = true;
                    }
                }
                retry_version = Instant::now() + Duration::from_secs(15);
            }
            let allowed = !account.is_empty()
                && c.profile_id > 0
                && !version.is_empty()
                && c.reviewed == version;
            let mut s = Status {
                installed: true,
                detected: true,
                online: true,
                version: version.clone(),
                phase: phase.clone(),
                diagnostic: if version.is_empty() {
                    format!("Somente leitura • versão indisponível • {version_issue}")
                } else if account.is_empty() {
                    "Aguardando perfil da conta".into()
                } else if !allowed {
                    "Versão pendente de revisão".into()
                } else {
                    "LCU conectada".into()
                },
                ..Default::default()
            };
            if from_file {
                s.diagnostic.push_str(" • versão do executável local")
            }
            if ws.is_none() {
                s.diagnostic.push_str(" • monitoramento por HTTPS")
            }
            // Verify ownership before evaluating the action, so an unavailable
            // profile cannot consume a turn or delay the final session recheck.
            let allowed = allowed
                && matches!(phase.as_str(), "ReadyCheck" | "ChampSelect")
                && client
                    .get("/lol-summoner/v1/current-summoner")
                    .await
                    .is_some_and(|p| p["puuid"] == account);
            let pending = allowed
                && c.accept
                && phase == "ReadyCheck"
                && client
                    .get("/lol-matchmaking/v1/ready-check")
                    .await
                    .is_some_and(|v| v["playerResponse"] == "None" && v["state"] == "InProgress");
            let mut command = None;
            let mut is_ban = false;
            if allowed && engine.accept(&c, &phase, pending, Instant::now()) {
                command = Some((ACCEPT.into(), Value::Null))
            }
            if phase == "ChampSelect" {
                if let Some((kind, cmd)) = draft(&client, engine, &c, &mut s, allowed).await {
                    is_ban = kind == Some(Kind::Ban);
                    command = Some(cmd);
                }
                if let (Some(d), Some(picks), Some((game, profile, at, ids))) = (
                    &mut s.draft,
                    c.roles.get(&s.role),
                    cache.lock().unwrap().as_ref(),
                ) {
                    if Some(*game) == s.game
                        && *profile == c.profile_id
                        && at.elapsed() < Duration::from_secs(4)
                    {
                        d.filter(picks, ids)
                    }
                }
                if s.game.is_some() {
                    last_pick = Some((s.champion, s.role.clone()));
                }
            } else if matches!(phase.as_str(), "GameStart" | "InProgress" | "Reconnect") {
                if let Some((champ, role)) = &last_pick {
                    s.champion = *champ;
                    s.role = role.clone();
                }
            } else {
                last_pick = None;
            }
            if let Some((path, data)) = command {
                let valid = {
                    let state = shared.lock().unwrap();
                    state.progress.account == account
                        && !state.paused
                        && state.config == c
                        && allowed
                };
                if valid {
                    let label = if path == loadout::CURRENT {
                        "Auto Runas".into()
                    } else if path == loadout::SELECTION {
                        "Auto Spells".into()
                    } else if is_ban {
                        format!("Auto Ban · campeão #{}", data["championId"])
                    } else {
                        path.clone()
                    };
                    let result = client.write(&path, data).await;
                    let _ = shared.lock().unwrap().db.log(&format!(
                        "{} · {}",
                        label,
                        result.err().unwrap_or_else(|| "aceito".into())
                    ));
                }
            }
            publish(shared, s);
            if ws.is_none()
                && Instant::now() >= retry_ws
                && phase != "ReadyCheck"
                && phase != "ChampSelect"
            {
                ws = tokio::time::timeout(
                    Duration::from_secs(2),
                    subscribe(port, host, auth.clone()),
                )
                .await
                .ok()
                .flatten();
                retry_ws = Instant::now() + Duration::from_secs(30);
                if ws.is_some() {
                    phase = client.phase().await?;
                    continue;
                }
            }
            let ms = match phase.as_str() {
                "ReadyCheck" => 250,
                "ChampSelect" if c.pick_delay > 0 || c.ban_delay > 0 => 400,
                "ChampSelect" => 1200,
                "Matchmaking" => 1500,
                _ if ws.is_none() => 3000,
                _ => 15000,
            };
            if let Some(socket) = ws.as_mut() {
                let deadline = tokio::time::sleep(Duration::from_millis(ms));
                tokio::pin!(deadline);
                loop {
                    tokio::select! {
                        _=&mut deadline=>break,
                        msg=socket.next()=>match msg{
                            None|Some(Err(_))|Some(Ok(Message::Close(_)))=>{ws=None;break},
                            Some(Ok(Message::Text(t))) if t.contains("gameflow-phase")||t.contains("champ-select/v1/session")||t.contains("ready-check")=>{tokio::time::sleep(Duration::from_millis(120)).await;break},
                            _=>{}
                        }
                    }
                }
            } else {
                tokio::time::sleep(Duration::from_millis(ms)).await
            }
            phase = client.phase().await?;
        }
    };
    tokio::select! {
        _=search::serve(&client,shared)=>Ok(()),
        _=availability(&client,shared,&cache)=>Ok(()),
        _=stats::poll(&client,shared)=>Ok(()),
        result=monitor=>result,
    }
}

type Availability = (u64, i64, Instant, Vec<u32>);

// Recommendations never delay the monitor or supply IDs to automation.
async fn availability(client: &Client, shared: &Shared, cache: &Mutex<Option<Availability>>) {
    loop {
        tokio::time::sleep(Duration::from_millis(600)).await;
        let request = {
            let state = shared.lock().unwrap();
            let s = &state.status;
            s.game
                .filter(|&game| {
                    game != 0
                        && s.phase == "ChampSelect"
                        && s.draft.as_ref().is_some_and(|d| !d.locked)
                        && state
                            .config
                            .roles
                            .get(&s.role)
                            .is_some_and(|p| !p.is_empty())
                })
                .map(|game| (game, state.config.profile_id))
        };
        let Some((game, profile)) = request else {
            *cache.lock().unwrap() = None;
            continue;
        };
        if cache.lock().unwrap().as_ref().is_some_and(|(g, p, t, _)| {
            (*g, *p) == (game, profile) && t.elapsed() < Duration::from_secs(2)
        }) {
            continue;
        }
        let ids = client
            .get("/lol-champ-select/v1/pickable-champion-ids")
            .await
            .and_then(|v| serde_json::from_value(v).ok());
        *cache.lock().unwrap() = ids.map(|v| (game, profile, Instant::now(), v));
    }
}

async fn draft(
    client: &Client,
    engine: &mut Engine,
    c: &Config,
    s: &mut Status,
    allowed: bool,
) -> Option<(Option<Kind>, (String, Value))> {
    let session = client.get(SESSION).await?;
    let me = local(&session)?;
    s.draft = crate::advisor::Draft::read(&session);
    s.game = session["gameId"].as_u64();
    s.pick_turn = session["actions"]
        .as_array()?
        .iter()
        .filter_map(Value::as_array)
        .flatten()
        .any(|a| {
            a["actorCellId"] == me["cellId"]
                && a["type"] == "pick"
                && a["isInProgress"] == true
                && a["completed"] == false
        });
    s.role = me["assignedPosition"].as_str().unwrap_or_default().into();
    s.champion = u32::try_from(me["championId"].as_u64()?).ok()?;

    if !allowed {
        return None;
    }
    let Some(current) = turn(c, &session) else {
        if c.auto_ban {
            if let Some(action) = session["actions"]
                .as_array()?
                .iter()
                .filter_map(Value::as_array)
                .flatten()
                .find(|a| {
                    a["actorCellId"] == me["cellId"]
                        && a["type"] == "ban"
                        && a["completed"] == false
                        && a["isInProgress"] == true
                })
            {
                s.diagnostic
                    .push_str(if action["championId"].as_i64().is_some_and(|id| id != 0) {
                        " • Auto Ban · seleção já iniciada"
                    } else {
                        " • Auto Ban · fase incompatível ou dados incompletos"
                    });
            }
        }
        if c.auto_runes || c.auto_spells {
            return prepare(client, engine, c, s, &session)
                .await
                .map(|cmd| (None, cmd));
        }
        return None;
    };
    if !engine.turn_ready(c, current.0, current.1, current.2, Instant::now()) {
        return None;
    }
    let ban = current.2 == Kind::Ban;
    if ban && engine.ban_sent(current.0, current.1) {
        return None;
    }
    let ids = if ban {
        match ban_ids(client).await {
            Ok(ids) => ids,
            Err(reason) => {
                s.diagnostic.push_str(&format!(" • Auto Ban · {reason}"));
                return None;
            }
        }
    } else {
        serde_json::from_value::<Vec<u32>>(
            client
                .get("/lol-champ-select/v1/pickable-champion-ids")
                .await?,
        )
        .ok()?
    };
    let fresh = client.get(SESSION).await?;
    let updated = local(&fresh)?;
    if turn(c, &fresh)? != current
        || ["assignedPosition", "cellId", "summonerId", "puuid"]
            .iter()
            .any(|&field| updated[field] != me[field])
    {
        return None;
    }
    let command = engine.draft(c, &fresh, &ids);
    if ban && command.is_none() {
        let reason = match c.bans.get(&s.role) {
            None => "rota sem lista de banimentos",
            Some(list) if list.is_empty() => "lista de banimentos vazia",
            Some(list) if !list.iter().any(|x| ids.contains(x)) => {
                "nenhum campeão da lista disponível"
            }
            _ => "escolha protegida ou dados da equipe incompletos",
        };
        s.diagnostic.push_str(" • Auto Ban · ");
        s.diagnostic.push_str(reason);
    }
    command.map(|cmd| (Some(current.2), cmd))
}

// The LCU ban list is an array of signed int32s. Only positive IDs
// represent champions. Reject malformed payloads instead of guessing.
fn parse_bans(body: &str) -> Result<Vec<u32>> {
    let raw: Vec<i32> =
        serde_json::from_str(body).map_err(|_| "formato de lista inválido".to_string())?;
    Ok(raw
        .into_iter()
        .filter(|&id| id > 0)
        .map(|id| id as u32)
        .collect())
}

async fn ban_ids(client: &Client) -> Result<Vec<u32>> {
    const PRIMARY: &str = "/lol-champ-select/v1/bannable-champion-ids";
    const ALTERNATE: &str = "/lol-lobby-team-builder/champ-select/v1/bannable-champion-ids";
    if let Some(body) = client.read_optional(PRIMARY).await? {
        let ids = parse_bans(&body)?;
        if !ids.is_empty() {
            return Ok(ids);
        }
    }
    if let Some(body) = client.read_optional(ALTERNATE).await? {
        let ids = parse_bans(&body)?;
        if !ids.is_empty() {
            return Ok(ids);
        }
    }
    let grid = client
        .get("/lol-champ-select/v1/all-grid-champions")
        .await
        .ok_or("grade de campeões indisponível")?;
    let ids = crate::automation::grid_bans(&grid);
    if ids.is_empty() {
        return Err("nenhuma opção válida na grade do cliente".into());
    }
    Ok(ids)
}

#[test]
fn signed_ban_ids() {
    assert_eq!(parse_bans("[-1,0,103,22]").unwrap(), vec![103, 22]);
    assert!(parse_bans("[-1,0]").unwrap().is_empty());
    assert!(parse_bans("[22,null]").is_err());
    assert!(parse_bans("{}").is_err());
}
#[test]
fn lock_formats() {
    assert_eq!(
        parse("\u{feff}LeagueClientUx.exe:2:9000:test:https\r\n"),
        Some((9000, "test"))
    );
    assert!(parse("LeagueClient:1:0:x:https").is_none());
    assert!(parse("LeagueClient:1:8888:x:http").is_none());
    assert!(parse("LeagueClient:1:8888::https").is_none());
    assert_eq!(parse("LeagueClient:1:123:x:https"), Some((123, "x")))
}
#[test]
fn scalar_formats() {
    assert_eq!(scalar("None").unwrap(), "None");
    assert_eq!(scalar("\"Lobby\"").unwrap(), "Lobby");
    assert_eq!(valid_version("\"16.24.123.456\"").unwrap(), "16.24.123.456");
    assert_eq!(valid_version(" 16.24.123.456\n").unwrap(), "16.24.123.456");
    for bad in ["", "null", "0", "{}", "internal error"] {
        assert!(valid_version(bad).is_none())
    }
}

async fn prepare(
    client: &Client,
    engine: &mut Engine,
    c: &Config,
    s: &mut Status,
    session: &Value,
) -> Option<(String, Value)> {
    let (game, champion, profile) = loadout::locked(c, session)?;
    let me = local(session)?;
    let (path, body) = if let Some(page) = profile
        .page
        .as_ref()
        .filter(|_| c.auto_runes && engine.loadouts.claim(game, champion, Slot::Runes))
    {
        let pages = client.get(loadout::PAGES).await.unwrap_or_default();
        if !loadout::pages(&pages).contains(page) {
            s.diagnostic
                .push_str(" • Auto Runas · página ausente ou inválida");
            return None;
        }
        if pages.as_array()?.iter().find(|v| v["id"] == page.id)?["current"] != false {
            return None;
        }
        (loadout::CURRENT, Value::from(page.id))
    } else if let Some(pair) = profile
        .spells
        .filter(|_| c.auto_spells && engine.loadouts.claim(game, champion, Slot::Spells))
    {
        let old = loadout::pair(me)?;
        if pair == old {
            return None;
        }
        let id = match me["summonerId"].as_u64().filter(|n| *n > 0) {
            Some(id) => id,
            None => client.get("/lol-summoner/v1/current-summoner").await?["summonerId"]
                .as_u64()
                .filter(|n| *n > 0)?,
        };
        let inventory = client
            .get(&format!("/lol-collections/v1/inventories/{id}/spells"))
            .await
            .unwrap_or_default();
        if inventory["summonerId"] != id || !loadout::valid_spells(pair, &s.role, &inventory) {
            s.diagnostic
                .push_str(" • Auto Spells · feitiços indisponíveis ou incompatíveis");
            return None;
        }
        (
            loadout::SELECTION,
            serde_json::json!({"spell1Id":pair[0],"spell2Id":pair[1]}),
        )
    } else {
        return None;
    };
    let fresh = client.get(SESSION).await?;
    let player = local(&fresh)?;
    if loadout::locked(c, &fresh)? != (game, champion, profile)
        || player["assignedPosition"] != me["assignedPosition"]
        || player["cellId"] != me["cellId"]
        || player["summonerId"] != me["summonerId"]
        || (path == loadout::SELECTION && loadout::pair(player) != loadout::pair(me))
    {
        return None;
    }
    Some((path.to_string(), body))
}
